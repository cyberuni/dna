//! Taking back what one person recorded in a view, or only telling it (capture#R1339 to capture#R1342).

use super::{names::Names, request::AskedRemove, shape, Answer, Failure};
use crate::{
    ask::{moment, person, Made, Reader, Refusal, Settings},
    capture::{
        taking_back::{Asked, Change, Kind, Stay, TakingBack, There, Told, What, Why},
        Capture,
    },
    datum::{vocabulary as v, Content, Datum, Id},
    store::Store,
};
use serde_json::{json, Value};

/// An answer names so many at most, and gives the number of all.
pub(super) const MOST_NAMED: usize = 100;

type Reads<'s> = Reader<'s, dyn Store + 's>;

/// What the request asks. A person is named in the place of a datum, together with a view.
fn asked(store: &dyn Store, asked: &AskedRemove, by_whom: &str, now: i64) -> Result<Asked, Failure> {
    let names = Names::of(store)?;
    let by = person(names.id(asked.by.as_deref().ok_or_else(Failure::no_author)?)?)?;
    let held = |id: Id| store.find(id)?.map(|_| id).ok_or(Refusal::NotHeld(id));
    let view = asked.view.as_deref().or(asked.fixed_view.as_deref());
    Ok(Asked {
        person: held(person(names.id(by_whom)?)?)?,
        view: names.view(view)?.ok_or(Refusal::NoView)?,
        by: held(by)?,
        why: asked
            .why
            .as_deref()
            .map(|why| held(names.id(why)?).map_err(Failure::from))
            .transpose()?,
        now,
    })
}

/// What would go, what stays, and what else would change. Nothing is recorded.
pub(super) fn tell(store: &dyn Store, request: &AskedRemove, by_whom: &str, now: i64) -> Answer {
    let taking = TakingBack::of(store, asked(store, request, by_whom, now)?)?;
    let told = taking.tell(store)?;
    let telling = Telling::of(store, &taking, now)?;
    let mut answer = telling.goes_and_stays(&told)?;
    answer["only_told"] = true.into();
    let gone: Vec<Value> = told
        .also_gone_from
        .iter()
        .take(MOST_NAMED)
        .map(|(view, count)| json!({ "view": telling.names.text(*view), "count": count }))
        .collect();
    answer["also_gone_from"] = gone.into();
    answer["also_gone_count"] = told.in_another_view.into();
    let changes = told
        .changes
        .iter()
        .take(MOST_NAMED)
        .map(|change| telling.change(change));
    answer["changes"] = changes.collect::<Result<Vec<_>, Failure>>()?.into();
    answer["changes_count"] = told.changes.len().into();
    answer["left_in_doubt"] = told.left_in_doubt.into();
    telling.names.with_names(answer, Some(&telling.reader), false)
}

/// Takes it back, and tells what went and what stays.
pub(super) fn take_back(store: &mut dyn Store, request: &AskedRemove, by_whom: &str, now: i64) -> Answer {
    let mut planned = None;
    store.at_one_state(&mut || planned = Some(plan(&*store, request, by_whom, now)))?;
    let planned = planned.ok_or_else(|| Refusal::Trouble("what was recorded was not looked at".into()))?;
    let (mut answer, capture) = planned?;
    answer["only_told"] = false.into();
    let Some(capture) = capture else {
        answer["removal"] = Value::Null;
        return Ok(answer);
    };
    let written = store.capture(&capture, now)?;
    let names = Names::of(store)?;
    answer["removal"] = names.text(written.ids()[0]).into();
    answer["point"] = names.text(written.recording.id).into();
    answer["at"] = moment::format(written.recording.at).into();
    Ok(answer)
}

fn plan(
    store: &dyn Store,
    request: &AskedRemove,
    by_whom: &str,
    now: i64,
) -> Result<(Value, Option<Capture>), Failure> {
    let taking = TakingBack::of(store, asked(store, request, by_whom, now)?)?;
    let told = taking.count(store)?;
    let telling = Telling::of(store, &taking, now)?;
    let answer = telling.goes_and_stays(&told)?;
    let answer = telling.names.with_names(answer, Some(&telling.reader), false)?;
    Ok((answer, taking.capture(store)?))
}

struct Telling<'a, 's> {
    store: &'s dyn Store,
    names: Names<'s>,
    taking: &'a TakingBack,
    /// The whole store as it is before, so that what goes still has its name.
    reader: Reads<'s>,
}

impl<'a, 's> Telling<'a, 's> {
    fn of(store: &'s dyn Store, taking: &'a TakingBack, now: i64) -> Result<Self, Failure> {
        Ok(Telling {
            store,
            names: Names::of(store)?,
            taking,
            reader: Reader::new(store, &Settings::of_all(now))?,
        })
    }

    fn goes_and_stays(&self, told: &Told) -> Answer {
        let taking = self.taking;
        let mut goes = vec![];
        for (id, what) in told.goes.iter().take(MOST_NAMED) {
            goes.push(json!({ "datum": self.names.text(*id), "what": word_of(*what), "says": self.says(*id)? }));
        }
        let mut stays = vec![];
        for stay in taking.stays.iter().take(MOST_NAMED) {
            stays.push(self.stay(stay)?);
        }
        let count = |what: What| told.counts.get(&what).copied().unwrap_or_default();
        Ok(json!({
            "recorded_by": self.names.text(taking.asked.person),
            "view": self.names.text(taking.asked.view),
            "counts": {
                "things": count(What::Thing), "facts": count(What::Fact),
                "places": count(What::Place), "others": count(What::Other),
            },
            "goes": goes,
            "goes_count": told.goes.len(),
            "more": taking.is_more,
            "stays": stays,
            "stays_count": taking.stays.len(),
        }))
    }

    /// What it is called, or its identity.
    fn called(&self, id: Id) -> Result<String, Failure> {
        if id.is_vocabulary() {
            return Ok(v::plain(id).into());
        }
        let called = self.names.called(&self.reader, id)?;
        Ok(called.unwrap_or_else(|| self.names.text(id)))
    }

    fn all_called(&self, datum: &Datum, role: Id) -> Result<String, Failure> {
        let all: Vec<String> = datum.all(role).map(|id| self.called(id)).collect::<Result<_, _>>()?;
        Ok(all.join(" and "))
    }

    /// What a saying says, in words. `None` for a thing and for a note, which have a name or a text.
    fn says(&self, id: Id) -> Result<Option<String>, Failure> {
        let datum = self.reader.held(id)?;
        let of = |role: Id| self.all_called(&datum, role);
        let has = |role: Id| datum.one(role).is_some();
        Ok(Some(match Made::of_datum(&datum) {
            Made::Fact => {
                let thing = of(v::SUBJECT)?;
                let known = datum.one(v::SUBJECT).map(|id| self.names.text(id)).unwrap_or_default();
                let thing = if thing == known {
                    thing
                } else {
                    format!("{thing} ({known})")
                };
                format!("{} of {thing} is {}", of(v::FIELD)?, self.value(&datum)?)
            }
            Made::Membership => format!("{} on {}", of(v::MEMBER)?, of(v::SET)?),
            Made::Held if has(v::ALIAS) => format!("{} is an alias of {}", of(v::ALIAS)?, of(v::OF)?),
            Made::Held if has(v::DUPLICATE) => format!("{} is merged with {}", of(v::DUPLICATE)?, of(v::OF)?),
            Made::Held if has(v::INCLUDES) => format!("{} is included in {}", of(v::INCLUDES)?, of(v::VIEW)?),
            Made::Held if has(v::EXCLUDES) => format!("{} is taken out of {}", of(v::EXCLUDES)?, of(v::VIEW)?),
            Made::Held if has(v::READS) => {
                format!("{} reads {} by {}", of(v::VIEW)?, of(v::READS)?, of(v::BY_RULE)?)
            }
            Made::Held if has(v::EDITS_AS) => {
                format!(
                    "an edit of {} in {} means {}",
                    of(v::FIELD)?,
                    of(v::VIEW)?,
                    of(v::EDITS_AS)?
                )
            }
            Made::Held if has(v::VIEW) => format!("a part of the view {}", of(v::VIEW)?),
            // A command calls a set a list (store#K86).
            Made::Held if has(v::TYPED) && datum.one(v::TYPE) == Some(v::SET) => format!("{} is a list", of(v::TYPED)?),
            Made::Held if has(v::TYPED) => format!("{} is a {}", of(v::TYPED)?, of(v::TYPE)?),
            Made::Held if has(v::REMOVES) => self.ends(&datum, v::REMOVES, "a removal")?,
            Made::Held if has(v::WITHDRAWS) => self.ends(&datum, v::WITHDRAWS, "a withdrawal")?,
            _ => return Ok(None),
        }))
    }

    /// One removal can name a hundred thousand.
    fn ends(&self, datum: &Datum, role: Id, word: &str) -> Result<String, Failure> {
        let all: Vec<Id> = datum.all(role).collect();
        match all.as_slice() {
            [one] => match self.says(*one)? {
                Some(says) => Ok(format!("{word} of: {says}")),
                None => Ok(format!("{word} of {}", self.called(*one)?)),
            },
            all => Ok(format!("{word} of {} datums", all.len())),
        }
    }

    fn value(&self, datum: &Datum) -> Result<String, Failure> {
        match (datum.one(v::VALUE), datum.content()) {
            (Some(value), _) => self.called(value),
            (None, Some(Content::Text(_))) => Ok(super::names::short(datum.content()).unwrap_or_default()),
            (None, content) => Ok(shape::content(content).to_string()),
        }
    }

    fn stay(&self, stay: &Stay) -> Answer {
        let (by, why) = match stay.why {
            Why::View => (None, "it is the view".into()),
            Why::Recorded => (
                Some(stay.datum),
                format!("{} recorded something", self.called(stay.datum)?),
            ),
            Why::Request => (Some(self.taking.asked.by), "the request names it".into()),
            Why::Named { by, role } => {
                let who = self.store.recording(by)?.map(|recording| recording.by);
                let called = who.map(|who| self.called(who)).transpose()?.unwrap_or_default();
                (who, self.why(by, role, &called)?)
            }
        };
        let by = by.map(|by| self.names.text(by));
        Ok(json!({ "datum": self.names.text(stay.datum), "by": by, "why": why }))
    }

    /// What `who` did, by which something in this role stays.
    fn why(&self, by: Id, role: Id, who: &str) -> Result<String, Failure> {
        let datum = self.reader.held(by)?;
        Ok(match (role, Made::of_datum(&datum)) {
            (v::FROM, _) => format!("{who} recorded something from it"),
            (v::WHY, _) => format!("{who} gave it as a reason"),
            (v::RECORDED_IN, _) => format!("{who} recorded something in it"),
            (v::SUBJECT, Made::Fact) => format!("a fact by {who} is about it"),
            (v::FIELD, Made::Fact) => format!("a fact by {who} is in it"),
            (v::CLAIMED_IN, Made::Fact) => format!("a fact by {who} holds in it"),
            (_, Made::Fact) => format!("a fact by {who} links to it"),
            (v::SET, Made::Membership) => format!("{who} put something on it"),
            (v::MEMBER, Made::Membership) => format!("{who} put it on a list"),
            (v::DUPLICATE | v::OF, Made::Held) if datum.one(v::DUPLICATE).is_some() => format!("{who} merged it"),
            (v::OF, Made::Held) if datum.one(v::ALIAS).is_some() => format!("{who} gave it an alias"),
            (v::TYPED, Made::Held) => format!("{who} said what it is"),
            (v::VIEW, Made::Held) => format!("{who} said something of the view"),
            (v::REMOVES, Made::Held) => format!("a removal by {who} names it"),
            (_, Made::Other) => format!("a note by {who} links to it"),
            _ => format!("{who} said something about it"),
        })
    }

    fn change(&self, change: &Change) -> Answer {
        let all = |there: &[There]| {
            there
                .iter()
                .map(|one| self.there(one))
                .collect::<Result<Vec<_>, Failure>>()
        };
        let mut told = json!({
            "kind": word_of_kind(change.kind),
            "about": self.names.text(change.about),
            "now": all(&change.now)?,
            "then": all(&change.then)?,
        });
        if let Some(field) = change.field {
            told["field"] = self.names.text(field).into();
        }
        if let Some(scope) = change.scope {
            told["scope"] = self.names.text(scope).into();
        }
        if let Some((things, is_all)) = change.things {
            told["things"] = things.into();
            told["things_counted_all"] = is_all.into();
        }
        Ok(told)
    }

    fn there(&self, there: &There) -> Answer {
        Ok(match there {
            There::Said(id) => {
                let datum = self.reader.held(*id)?;
                match (datum.one(v::ALIAS), datum.one(v::VALUE)) {
                    (Some(text), _) => json!({ "said_by": self.names.text(*id), "text": self.called(text)? }),
                    (None, Some(value)) => {
                        json!({ "said_by": self.names.text(*id), "datum": self.names.text(value) })
                    }
                    (None, None) => {
                        let gone = datum.is_gone().then_some("erased");
                        let content = gone.map_or_else(|| shape::content(datum.content()), Value::from);
                        json!({ "said_by": self.names.text(*id), "content": content })
                    }
                }
            }
            There::Datum(id) => json!({ "datum": self.names.text(*id) }),
            There::On { list, membership } => {
                let datum = self.reader.held(*membership)?;
                json!({
                    "said_by": self.names.text(*membership), "datum": self.names.text(*list),
                    "at": shape::content(datum.content()),
                })
            }
            There::Removed => json!({ "text": "removed" }),
            There::Itself => json!({ "text": "there" }),
            There::Reads(rule) => json!({ "text": self.names.role_text(*rule) }),
            There::EditsAs(meaning) => {
                json!({ "text": format!("an edit means {}", self.names.role_text(*meaning)) })
            }
        })
    }
}

fn word_of(what: What) -> &'static str {
    match what {
        What::Thing => "thing",
        What::Fact => "fact",
        What::Place => "place",
        What::Other => "other",
    }
}

fn word_of_kind(kind: Kind) -> &'static str {
    match kind {
        Kind::Value => "value",
        Kind::Alias => "alias",
        Kind::Place => "place",
        Kind::Thing => "thing",
        Kind::Inclusion => "inclusion",
        Kind::Exclusion => "exclusion",
        Kind::Merge => "merge",
        Kind::Rule => "rule",
    }
}
