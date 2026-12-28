//! What a view includes: found by name (store#R31), changed (store#R30), and shown (store#R33).

use super::{
    held_or_named,
    names::Names,
    request::{AskedChange, AskedView, AskedViews},
    shape, to_meaning, Answer, Failure,
};
use crate::{
    ask::{moment, said_by_view, words::caseless, Reader, Refusal, Settings, Toward, Words},
    capture::{
        is_removed_view, views_there, Capture, CaptureRefusal, ChangeView, NewDatum, NewView, Ref, Who, Written,
    },
    datum::{vocabulary as v, Content, Id},
    store::Store,
};
use serde_json::{json, Map, Value};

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
        Ok(self.find(text)?.map_or_else(|| Who::Named(text.into()), Who::Held))
    }

    /// What is to be included. New ones whose names differ only by case are one, where case is not regarded.
    fn all(&self, texts: &[String]) -> Result<Vec<Who>, Failure> {
        let mut new: Vec<&String> = vec![];
        let mut all = vec![];
        for text in texts {
            if let Some(id) = self.find_with_views(text)? {
                all.push(Who::Held(id));
                continue;
            }
            let is_it = |one: &&&String| **one == text || self.any_case && caseless(one) == caseless(text);
            let name = match new.iter().find(is_it) {
                Some(first) => *first,
                None => {
                    new.push(text);
                    text
                }
            };
            all.push(Who::Named(name.clone()));
        }
        Ok(all)
    }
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
            // A text that is only an alias of something is no thing, and neither is a view here.
            let is_alias = whole.has_role(datum.id, v::ALIAS)?;
            if !is_alias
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

/// A new view, with each person that a name stands for.
pub fn to_new_view(store: &dyn Store, asked: &AskedView, now: i64) -> Result<Vec<Capture>, Failure> {
    if asked.name.trim().is_empty() {
        return Err(Failure::new(
            "not-a-name",
            "a view needs a name, and an empty text is none",
        ));
    }
    // The view in use has to be there, and changes nothing: the new one is recorded in itself.
    let names = Names::of(store)?;
    names.view_to_record_in(asked.view.as_deref())?;
    let looking = Looking::of(store, None, asked.any_case, now)?;
    let mut new = NewView {
        name: asked.name.clone(),
        by: asked.by.as_ref().map(|text| looking.who(text)).transpose()?,
        include: looking.all(&asked.include)?,
        ..Default::default()
    };
    for (field, rule) in &asked.reads {
        new.reads.push((names.id(field)?, names.id(rule)?));
    }
    for (field, meaning) in &asked.edits {
        new.edits.push((names.id(field)?, to_meaning(meaning)?));
    }
    let may_drop = asked.may_drop.iter().map(|field| names.id(field));
    new.may_drop = may_drop.collect::<Result<_, _>>()?;
    let part_of = names.view_to_record_in(asked.part_of.as_deref())?;
    let new = new.capture(store).map_err(|refusal| name_taken(store, refusal))?;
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

/// Includes and takes out, all or nothing. One request that changes the store is done after the other, so nothing comes
/// between looking and capturing.
pub fn change_view(store: &mut dyn Store, asked: &AskedChange, now: i64) -> Answer {
    let (view, exclude, changing) = {
        let store = &*store;
        let view = Names::of(store)?.view(Some(&asked.view))?.ok_or(Refusal::NoView)?;
        let looking = Looking::of(store, Some(view), asked.any_case, now)?;
        let there = |found: Option<Id>, text: &String| {
            found.ok_or_else(|| Failure::new("not-found", format!("nothing has the name {text:?}")))
        };
        let by = asked.by.as_ref().ok_or_else(Failure::no_author)?;
        let exclude = asked
            .exclude
            .iter()
            .map(|text| there(looking.find_with_views(text)?, text));
        let change = ChangeView {
            view,
            by: there(looking.find(by)?, by)?,
            include: looking.all(&asked.include)?,
            exclude: exclude.collect::<Result<_, _>>()?,
        };
        let changing = change.capture(store)?;
        (view, change.exclude, changing)
    };
    let written = store.capture(&changing.capture, now)?;
    let store = &*store;
    let names = Names::of(store)?;
    let ids = written.ids();
    let new: Vec<Id> = changing.new.iter().map(|at| ids[*at]).collect();
    let mut excluded = exclude;
    excluded.sort_unstable();
    excluded.dedup();
    let reader = Reader::new(store, &Settings::of(view, now))?;
    let told = json!({
        "view": names.text(view),
        "included": names.texts(&[changing.held, new.clone()].concat()),
        "new": names.texts(&new),
        "excluded": names.texts(&excluded),
        "includes": names.texts(&included(&reader)?),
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

/// The views of these that include what a text names, with what that is: one, or several who share the name.
fn those_including(store: &dyn Store, views: &[Id], text: &str, now: i64) -> Result<(Vec<Id>, Vec<Id>), Failure> {
    let looking = Looking::of(store, None, true, now)?;
    let named = match held_or_named(&looking.names, text)? {
        Some(id) => vec![id],
        None => looking.named(text)?,
    };
    let mut found = vec![];
    for view in views {
        let includes = included(&Reader::new(store, &Settings::of(*view, now))?)?;
        for one in &named {
            // Of several that were merged, a view can include any.
            if looking.whole.merged(*one)?.iter().any(|one| includes.contains(one)) {
                found.push(*view);
                break;
            }
        }
    }
    Ok((if found.is_empty() { vec![] } else { named }, found))
}

/// The views that were not removed, each with what it includes. Only those that it gives are read.
pub fn all_views(store: &dyn Store, names: &Names<'_>, asked: &AskedViews, now: i64) -> Answer {
    let mut found = vec![];
    let mut there = views_there(store)?;
    let count = there.len();
    let mut told = json!({});
    if let Some(text) = &asked.including {
        let (who, having) = those_including(store, &there, text, now)?;
        match who.as_slice() {
            [] => {}
            [one] => told["including"] = names.text(*one).into(),
            several => told["several"] = names.texts(several).into(),
        }
        if !who.is_empty() {
            told["including_count"] = having.len().into();
            there = having;
        }
    }
    if asked.newest_first {
        there.reverse();
    }
    if let Some(most) = asked.most {
        told["count"] = count.into();
        there.truncate(most.get());
    }
    for id in there {
        let reader = Reader::new(store, &Settings::of(id, now))?;
        let includes = names.texts(&included(&reader)?);
        let named = names.with_names(json!({ "includes": includes }), Some(&reader), false)?;
        let mut view = json!({ "id": names.text(id), "name": names.said(id)?, "includes": includes });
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
    let recorded = |recording: Id| -> Result<(String, String), Failure> {
        let found = store
            .recording(recording)?
            .ok_or_else(|| Failure::not_held(recording))?;
        Ok((moment::format(found.at), names.text(found.by)))
    };
    let (mut includes, mut excludes, mut before) = (vec![], vec![], vec![]);
    for one in said_by_view(store, id, now)? {
        let (since, by) = recorded(one.since)?;
        let mut row = json!({ "datum": names.text(one.datum), "since": since, "by": by });
        match one.until {
            None if one.includes => includes.push(row),
            None => excludes.push(row),
            Some(until) => {
                let (until, by) = recorded(until)?;
                row["until"] = until.into();
                row["ended_by"] = by.into();
                row["was"] = if one.includes { "included" } else { "excluded" }.into();
                before.push(row);
            }
        }
    }
    let by_field = |all: Vec<(Id, Vec<Id>)>| -> Map<String, Value> {
        let one = |(field, said): (Id, Vec<Id>)| (names.text(field), names.texts(&said).into());
        all.into_iter().map(one).collect()
    };
    let told = json!({
        "view": names.text(id),
        "name": names.said(id)?,
        "built_in": id == v::ERASURES,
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
