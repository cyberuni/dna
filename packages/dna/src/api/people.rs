//! What a view includes: found by name (store#R31), changed (store#R30), and shown (store#R33).

use super::{
    do_not_exist, held_or_named,
    names::Names,
    request::{AskedChange, AskedView, AskedViews},
    shape, to_meaning, Answer, Failure,
};
use crate::{
    ask::{
        moment, newest::is_named_by_its_text, said_by_view, words::caseless, Including, Reader, Refusal, Settings,
        Toward, Turn, Words,
    },
    capture::{
        is_removed_view, views_there, Capture, CaptureRefusal, ChangeRefusal, ChangeView, Changing, NewDatum, NewView,
        Ref, Who, Written,
    },
    datum::{vocabulary as v, Content, Id},
    store::Store,
};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

fn in_order(all: impl IntoIterator<Item = Id>) -> Vec<Id> {
    let mut all: Vec<Id> = all.into_iter().collect();
    all.sort_unstable();
    all.dedup();
    all
}

type Whole<'a> = Reader<'a, dyn Store + 'a>;

/// How many datums whose text holds the words of a name are read at once.
const AT_ONCE: usize = 256;

/// Where a request looks for what a text names.
struct Looking<'a> {
    store: &'a dyn Store,
    names: Names<'a>,
    /// A text that nothing has exactly is looked for again without regard to letter case.
    any_case: bool,
    /// The view that is changed, when there is one.
    here: Option<Whole<'a>>,
    whole: Whole<'a>,
}

impl<'a> Looking<'a> {
    fn of(store: &'a dyn Store, view: Option<Id>, any_case: bool, now: i64) -> Result<Self, Failure> {
        let here = view.map(|view| Reader::new(store, &Settings::of(view, now)));
        Ok(Looking {
            store,
            names: Names::of(store)?,
            any_case,
            here: here.transpose()?,
            whole: Reader::new(store, &Settings::of_all(now))?,
        })
    }

    /// Each datum that a text names there: by an alias, by its name, or by its own content when it is a thing without a name.
    fn named_in(&self, reader: &Whole<'a>, text: &str, any_case: bool) -> Result<Vec<Id>, Failure> {
        let mut found = reader.by_name_as(text, any_case)?;
        for of in reader.by_alias_as(text, any_case)? {
            if !of.is_vocabulary() {
                found.push(reader.merged_into(of)?);
            }
        }
        found.extend(things_saying(self.store, reader, &self.whole, text, any_case)?);
        Ok(in_order(found))
    }

    /// The first place in which the text names something, exactly before without regard to letter case.
    fn named(&self, text: &str) -> Result<Vec<Id>, Failure> {
        for any_case in [false, true] {
            if any_case && !self.any_case {
                break;
            }
            for reader in self.here.iter().chain([&self.whole]) {
                let found = self.named_in(reader, text, any_case)?;
                if !found.is_empty() {
                    return Ok(found);
                }
            }
        }
        Ok(vec![])
    }

    /// The views that are there and have this name.
    fn views_named(&self, text: &str, any_case: bool) -> Result<Vec<Id>, Failure> {
        let mut found = vec![];
        if !any_case {
            found.extend(self.store.view_called(text)?);
        } else if self.any_case {
            for view in views_there(self.store)? {
                if self
                    .names
                    .said(view)?
                    .is_some_and(|name| caseless(&name) == caseless(text))
                {
                    found.push(view);
                }
            }
        }
        let mut there = vec![];
        for view in found {
            if view != v::ERASURES && !is_removed_view(self.store, view)? {
                there.push(view);
            }
        }
        Ok(there)
    }

    /// The one that a text names, or `None` when nothing has it. An identity stands for itself.
    fn find(&self, text: &str) -> Result<Option<Id>, Failure> {
        if let Some(id) = held_or_named(&self.names, text)? {
            return Ok(Some(id));
        }
        self.only(text, self.named(text)?)
    }

    /// The same for what is included or taken out, which can be a view (reach#{R1240, R1241}).
    fn find_with_views(&self, text: &str) -> Result<Option<Id>, Failure> {
        if text == v::named_as(v::ERASURES) {
            return Ok(Some(v::ERASURES));
        }
        if let Some(id) = held_or_named(&self.names, text)? {
            return Ok(Some(id));
        }
        let mut found = self.named(text)?;
        let exactly = self.views_named(text, false)?;
        let views = match exactly.is_empty() {
            true => self.views_named(text, true)?,
            false => exactly.clone(),
        };
        let is_exact = |id: &Id| -> Result<bool, Failure> {
            let all = self.here.iter().chain([&self.whole]);
            for reader in all {
                if self.named_in(reader, text, false)?.contains(id) {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        let is_an_alias = || -> Result<bool, Failure> { Ok(!self.whole.by_alias_as(text, false)?.is_empty()) };
        let is_taken = match found.as_slice() {
            [one] => is_an_alias()? || (exactly.is_empty() && is_exact(one)?),
            _ => false,
        };
        if !is_taken {
            found.extend(views);
        }
        self.only(text, in_order(found))
    }

    fn only(&self, text: &str, found: Vec<Id>) -> Result<Option<Id>, Failure> {
        if found.len() < 2 {
            return Ok(found.first().copied());
        }
        let mut each = self.names.texts(&found[..found.len().min(MOST_TOLD)]);
        if found.len() > MOST_TOLD {
            each.push(format!("{} others", found.len() - MOST_TOLD));
        }
        let message = format!(
            "{text:?} stands for {} datums: {}. Give the identity of the one you mean",
            found.len(),
            each.join(", and ")
        );
        Err(Failure::found("several-named", message, self.names.texts(&found)))
    }

    fn who(&self, text: &str) -> Result<Who, Failure> {
        if let Some(id) = self.find(text)? {
            return Ok(Who::Held(id));
        }
        Failure::unless_free(text)?;
        if text.starts_with('#') {
            let why = format!(
                "{text:?} begins with #, which names a part of the same request, so it is no name for somebody new"
            );
            return Err(Failure::new("not-a-name", why));
        }
        Ok(Who::Named(text.into()))
    }

    /// What is to be included or taken out, and each text that leads to nothing. None of them makes a datum, but the text of
    /// the new author of a view is that author (reach#R1316). The name of a removed view is refused, because that view can
    /// come back (commands#R1242).
    fn all(&self, texts: &[String], by: Option<&Who>, missing: &mut Vec<String>) -> Result<Vec<Who>, Failure> {
        let mut all = vec![];
        for text in texts {
            let is_author = |by: &&Who| match by {
                Who::Named(name) => name == text || self.any_case && caseless(name) == caseless(text),
                Who::Held(_) => false,
            };
            match self.find_with_views(text)? {
                Some(id) if id.is_vocabulary() || self.store.find(id)?.is_some() => all.push(Who::Held(id)),
                Some(_) => missing.push(text.clone()),
                None => match by.filter(is_author) {
                    Some(by) => all.push(by.clone()),
                    None => {
                        if self.store.view_called(text)?.is_some() {
                            self.names.view_to_record_in(Some(text))?;
                        }
                        Failure::unless_free(text)?;
                        missing.push(text.clone());
                    }
                },
            }
        }
        Ok(all)
    }
}

/// The author that a text names, or the name of a new one, looked for as the author of a new view is (capture#R1403).
pub(super) fn author(store: &dyn Store, text: &str, now: i64) -> Result<Who, Failure> {
    Looking::of(store, None, false, now)?.who(text)
}

/// Each text once, in the order in which it came.
fn once(texts: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    texts.into_iter().filter(|text| seen.insert(text.clone())).collect()
}

/// The things that have no name, and whose own content is this text (store#R31).
pub(super) fn things_saying(
    store: &dyn Store,
    reader: &Whole<'_>,
    whole: &Whole<'_>,
    text: &str,
    any_case: bool,
) -> Result<Vec<Id>, Failure> {
    let Some(words) = Words::of(text) else {
        return Ok(vec![]);
    };
    let (folded, mut after, mut found) = (caseless(text), None, vec![]);
    loop {
        let part = store.holding(&words, after, Toward::End, AT_ONCE)?;
        for one in &part {
            let Some(datum) = store.find(one.datum)?.filter(|datum| datum.links.is_empty()) else {
                continue;
            };
            let is_it = |said: &str| said == text || any_case && caseless(said) == folded;
            if !matches!(datum.content(), Some(Content::Text(said)) if is_it(said)) || !reader.is_shown(datum.id)? {
                continue;
            }
            // A reason, a date and a text that was recorded only for an alias are no things, and neither is a view here.
            if is_named_by_its_text(store, datum.id)?
                && !crate::capture::is_view(store, datum.id)?
                && whole.stands(datum.id)?
                && !whole.is_away(datum.id)?
                && super::names::names_of(whole, datum.id).is_empty()
            {
                found.push(whole.merged_into(datum.id)?);
            }
        }
        match part.last() {
            Some(last) if part.len() == AT_ONCE => after = Some(last.datum),
            _ => return Ok(found),
        }
    }
}

/// How many datums a refusal tells of.
const MOST_TOLD: usize = 5;

/// Refuses to include a view that was removed, by its identity as by its name (store#R32, reach#R1242).
fn no_removed_view(store: &dyn Store, include: &[Who]) -> Result<(), Failure> {
    for who in include {
        if let Who::Held(id) = who {
            if crate::capture::is_view(store, *id)? && is_removed_view(store, *id)? {
                return Err(Names::of(store)?.removed_view(*id, None));
            }
        }
    }
    Ok(())
}

/// A new view, with each person that a name stands for.
pub fn to_new_view(store: &dyn Store, asked: &AskedView, now: i64) -> Result<Vec<Capture>, Failure> {
    if asked.name.trim().is_empty() {
        return Err(Failure::new(
            "not-a-name",
            "a view needs a name, and an empty text is none",
        ));
    }
    Failure::unless_free(&asked.name)?;
    // The view in use has to be there, and changes nothing: the new one is recorded in itself.
    let names = Names::of(store)?;
    names.view_to_record_in(asked.view.as_deref())?;
    let looking = Looking::of(store, None, asked.any_case, now)?;
    let by = asked.by.as_ref().map(|text| looking.who(text)).transpose()?;
    let mut missing = vec![];
    let mut new = NewView {
        name: asked.name.clone(),
        include: looking.all(&asked.include, by.as_ref(), &mut missing)?,
        by,
        ..Default::default()
    };
    for (field, rule) in &asked.reads {
        new.reads.push((names.id(field)?, names.role(rule)?));
    }
    for (field, meaning) in &asked.edits {
        new.edits.push((names.id(field)?, to_meaning(meaning)?));
    }
    let may_drop = asked.may_drop.iter().map(|field| names.id(field));
    new.may_drop = may_drop.collect::<Result<_, _>>()?;
    let part_of = names.view_to_record_in(asked.part_of.as_deref())?;
    let new = no_removed_view(store, &new.include)
        .and_then(|()| new.capture(store).map_err(|refusal| name_taken(store, refusal)));
    if !missing.is_empty() {
        return Err(Failure::missing(once(missing), new.is_ok()));
    }
    let new = new?;
    let beside = beside_new_view(store, asked, &new, part_of)?;
    Ok([vec![new], beside].concat())
}

/// The names of what a new view made, said in it, and that another view includes it.
fn beside_new_view(
    store: &dyn Store,
    asked: &AskedView,
    new: &Capture,
    part_of: Option<Id>,
) -> Result<Vec<Capture>, Failure> {
    let first = store.last()?.map_or(Id::FIRST_MINTED, |last| last.id.later(1));
    let held = |of: Ref| match of {
        Ref::New(at) => Ref::Held(first.later(at)),
        held => held,
    };
    let by = new.by.map(held);
    let mut all = vec![];
    let named = |(at, datum): (usize, &NewDatum)| match &datum.content {
        Some(name) if at > 0 => Some(NewDatum {
            content: Some(name.clone()),
            ..NewDatum::fact(first.later(at), v::NAME)
        }),
        _ => None,
    };
    let datums: Vec<NewDatum> = new.datums.iter().enumerate().filter_map(named).collect();
    if asked.name_new && !datums.is_empty() {
        all.push(Capture {
            datums,
            by,
            view: Some(first),
            ..Default::default()
        });
    }
    if let Some(whole) = part_of {
        all.push(Capture {
            datums: vec![NewDatum::new().link(v::VIEW, whole).link(v::INCLUDES, first)],
            by,
            view: Some(whole),
            ..Default::default()
        });
    }
    Ok(all)
}

/// Why a view was not set up. A name that a removed view keeps is told apart, because that view can come back.
pub fn name_taken(store: &dyn Store, refusal: CaptureRefusal) -> Failure {
    let CaptureRefusal::NameInUse(view) = refusal else {
        return refusal.into();
    };
    match (is_removed_view(store, view), Names::of(store)) {
        (Ok(true), Ok(names)) => {
            let id = names.text(view);
            let message = format!("the view {id} had this name when it was removed, and the name stays taken");
            Failure::found("name-in-use", message, vec![id])
        }
        _ => refusal.into(),
    }
}

/// The persons that setting up a view made: what it captured that has content, but for the view itself.
pub fn new_ones(written: &Written, capture: &Capture) -> Vec<Id> {
    let datums = capture.datums.iter().zip(written.ids()).skip(1);
    datums
        .filter(|(datum, _)| datum.content.is_some())
        .map(|(_, id)| id)
        .collect()
}

/// Whether a text that names no view leads to something else (reach#R881).
pub fn is_something_else(store: &dyn Store, text: &str) -> Result<bool, Failure> {
    let now = store.last()?.map_or(0, |last| last.at);
    let looking = Looking::of(store, None, true, now)?;
    let is_a_view = |id: Id| crate::capture::is_view(store, id);
    Ok(match looking.find(text) {
        Ok(Some(id)) => (id.is_vocabulary() || store.find(id)?.is_some()) && !is_a_view(id)?,
        Ok(None) => false,
        Err(refused) => refused.cause == "several-named",
    })
}

/// What a change of a view captures, with the view and what it takes out, each once.
pub fn to_change(store: &dyn Store, asked: &AskedChange, now: i64) -> Result<(Id, Vec<Id>, Changing), Failure> {
    let view = Names::of(store)?.view(Some(&asked.view))?.ok_or(Refusal::NoView)?;
    let looking = Looking::of(store, Some(view), asked.any_case, now)?;
    let by = asked.by.as_ref().ok_or_else(Failure::no_author)?;
    let by = looking.find(by)?;
    let by =
        by.ok_or_else(|| Failure::new("not-found", do_not_exist(&asked.by.iter().cloned().collect::<Vec<_>>())))?;
    let mut missing = vec![];
    let mut held = |texts: &[String]| -> Result<Vec<Id>, Failure> {
        let all = looking.all(texts, None, &mut missing)?;
        let held = all.into_iter().filter_map(|who| match who {
            Who::Held(id) => Some(id),
            Who::Named(_) => None,
        });
        Ok(held.collect())
    };
    let change = ChangeView {
        view,
        by,
        include: held(&asked.include)?,
        exclude: held(&asked.exclude)?,
    };
    let include: Vec<Who> = change.include.iter().copied().map(Who::Held).collect();
    let is_there = no_removed_view(store, &include);
    if !missing.is_empty() {
        let is_done = is_there.is_ok() && change.capture(store).is_ok();
        return Err(Failure::missing(once(missing), is_done));
    }
    is_there?;
    let changing = change.capture(store).map_err(|refusal| match &refusal {
        // It is told as it was named (reach#R881).
        ChangeRefusal::NotInside(id) => {
            let at = change.exclude.iter().position(|one| one == id);
            let text = at.map_or("", |at| &asked.exclude[at]);
            let of = looking.names.said(view).ok().flatten();
            let of = of.unwrap_or_else(|| looking.names.text(view));
            Failure::new("not-in-view", format!("{text:?} does not exist in {of}"))
        }
        ChangeRefusal::Included(id) => {
            let at = change.include.iter().position(|one| one == id);
            let text = at.map_or("", |at| &asked.include[at]);
            let message = format!("the view includes {text:?} already");
            let mut failure = Failure::from(refusal);
            failure.message = message;
            failure
        }
        _ => refusal.into(),
    })?;
    Ok((view, in_order(change.exclude), changing))
}

/// Includes and takes out, all or nothing. One request that changes the store is done after the other, so nothing comes
/// between looking and capturing.
pub fn change_view(store: &mut dyn Store, asked: &AskedChange, now: i64) -> Answer {
    let (view, excluded, changing) = to_change(&*store, asked, now)?;
    let written = store.capture(&changing.capture, now)?;
    let store = &*store;
    let names = Names::of(store)?;
    let reader = Reader::new(store, &Settings::of(view, now))?;
    let includes = included(&reader)?;
    let about = Including::new(store, now)?;
    let mut kinds = Map::new();
    for id in [&changing.included, &excluded, &includes].into_iter().flatten() {
        kinds.insert(names.text(*id), about.kind(*id)?.text().into());
    }
    let told = json!({
        "view": names.text(view),
        "included": names.texts(&changing.included),
        "excluded": names.texts(&excluded),
        "includes": names.texts(&includes),
        "kinds": kinds,
        "point": names.text(written.recording.id),
        "at": moment::format(written.recording.at),
    });
    names.with_names(told, Some(&reader), false)
}

/// What the view of a question includes by its last word.
fn included(reader: &Whole<'_>) -> Result<Vec<Id>, Failure> {
    let words = reader.sees()?.map(|inside| inside.last_words()).transpose()?;
    let words = words.unwrap_or_default().into_iter();
    Ok(words.filter(|(_, includes)| *includes).map(|(id, _)| id).collect())
}

/// The views that were not removed, and which of them include something (views#R1310).
pub struct AboutViews<'s> {
    /// In the order in which they were set up.
    there: Vec<Id>,
    including: Including<'s, dyn Store + 's>,
}

impl<'s> AboutViews<'s> {
    pub fn of(store: &'s dyn Store, now: i64) -> Result<Self, Failure> {
        Ok(AboutViews {
            there: views_there(store)?,
            including: Including::new(store, now)?,
        })
    }

    /// Each view that includes this by its last word, in the order in which they were set up.
    /// What it is to a view that includes it (reach#R1180).
    pub fn kind(&mut self, id: Id) -> Result<&'static str, Failure> {
        Ok(self.including.kind(id)?.text())
    }

    pub fn including(&mut self, id: Id) -> Result<Vec<Id>, Failure> {
        let with = self.including.views_with(id)?;
        Ok(self.there.iter().filter(|view| with.contains(view)).copied().collect())
    }

    /// Whether this is the view that always stays (capture#R1141), or the one of erasures.
    fn is_built_in(&self, id: Id) -> bool {
        id == v::ERASURES || self.there.first() == Some(&id)
    }
}

/// That the view of the question takes this out by its last word, who said so, and when (views#R1312).
pub fn put_taken_out(
    store: &dyn Store,
    names: &Names<'_>,
    reader: &Whole<'_>,
    id: Id,
    now: i64,
    shown: &mut Value,
) -> Result<(), Failure> {
    let Some(inside) = reader.sees()? else { return Ok(()) };
    let (Some(view), Some(false)) = (reader.view(), inside.last_word(id)?) else {
        return Ok(());
    };
    let is_same = |one: Id| Ok::<_, Failure>(one == id || inside.are_one(one, id)?);
    for one in said_by_view(store, view, now)? {
        if !one.includes && one.until.is_none() && is_same(one.datum)? {
            shown["excluded_at"] = moment::format(one.since.at).into();
            shown["excluded_by"] = author_of(store, names, one.since)?;
        }
    }
    Ok(())
}

/// Who recorded what began or ended a time in which a view said something. Nobody did when it ran out by itself.
fn author_of(store: &dyn Store, names: &Names<'_>, turn: Turn) -> Answer {
    let Some(recording) = turn.by else {
        return Ok(Value::Null);
    };
    let found = store
        .recording(recording)?
        .ok_or_else(|| Failure::not_held(recording))?;
    Ok(names.text(found.by).into())
}

/// The views that were not removed, each with what it includes. Only those that it gives are read.
pub fn all_views(store: &dyn Store, names: &Names<'_>, asked: &AskedViews, now: i64) -> Answer {
    let mut found = vec![];
    let mut about = AboutViews::of(store, now)?;
    let mut there = about.there.clone();
    let count = there.len();
    let mut told = json!({});
    if asked.newest_first {
        there.reverse();
    }
    if let Some(most) = asked.most {
        told["count"] = count.into();
        there.truncate(most.get());
    }
    if asked.built_in_too && count > 0 {
        there.push(v::ERASURES);
    }
    for id in there {
        let reader = Reader::new(store, &Settings::of(id, now))?;
        let includes = names.texts(&included(&reader)?);
        let within = names.texts(&about.including(id)?);
        let mentioned = json!({ "includes": includes, "included_in": within });
        let named = names.with_names(mentioned, Some(&reader), false)?;
        let name = match id {
            v::ERASURES => Some(names.text(id)),
            _ => names.said(id)?,
        };
        let mut view = json!({
            "id": names.text(id),
            "name": name,
            "built_in": about.is_built_in(id),
            "included_in": within,
            "includes": includes,
        });
        // Views can differ about who is removed and how somebody is called, so each says it for itself.
        for part in ["names", "removed"] {
            if named[part].as_object().is_some_and(|all| !all.is_empty()) {
                view[part] = named[part].clone();
            }
        }
        found.push(view);
    }
    told["views"] = found.into();
    Ok(told)
}

/// All about one view (store#R33).
pub fn one_view(store: &dyn Store, names: &Names<'_>, view: &str, now: i64) -> Answer {
    let id = names.view(Some(view))?.ok_or(Refusal::NoView)?;
    let reader = Reader::new(store, &Settings::of(id, now))?;
    let schema = reader.schema();
    let mut about = AboutViews::of(store, now)?;
    let recorded = |turn: Turn| Ok::<_, Failure>((moment::format(turn.at), author_of(store, names, turn)?));
    let (mut includes, mut excludes, mut before) = (vec![], vec![], vec![]);
    for one in said_by_view(store, id, now)? {
        let (since, by) = recorded(one.since)?;
        let kind = about.including.kind(one.datum)?.text();
        let mut row = json!({ "datum": names.text(one.datum), "kind": kind, "since": since, "by": by });
        if let Some(ends) = one.ends {
            row["until"] = moment::format(ends).into();
        }
        match one.until {
            None if one.includes => includes.push(row),
            None => excludes.push(row),
            Some(until) => {
                let (until, by) = recorded(until)?;
                row["until"] = until.into();
                if !by.is_null() {
                    row["ended_by"] = by;
                }
                row["was"] = if one.includes { "included" } else { "excluded" }.into();
                before.push(row);
            }
        }
    }
    let by_field = |all: Vec<(Id, Vec<Id>)>| -> Map<String, Value> {
        let one = |(field, said): (Id, Vec<Id>)| (names.text(field), names.role_texts(&said).into());
        all.into_iter().map(one).collect()
    };
    let told = json!({
        "view": names.text(id),
        "name": names.said(id)?,
        "built_in": about.is_built_in(id),
        "included_in": names.texts(&about.including(id)?),
        "recording": store.recording(id)?.map(|by| shape::recording(names, &by)),
        "includes": includes,
        "excludes": excludes,
        "before": before,
        "reads": by_field(schema.rules()),
        "edits": by_field(schema.edits()),
        "may_drop": names.texts(&in_order(schema.may_drop.iter().copied())),
        "removed_by": names.texts(&Reader::of_view_itself(store, id, now)?.thing_removed_by(id)?),
    });
    names.with_names(told, Some(&reader), false)
}
