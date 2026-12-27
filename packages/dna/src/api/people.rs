//! Whom a view includes: found by name in any view (store#R31), changed (store#R30), and shown (store#R33).

use super::{
    held_or_named,
    names::Names,
    request::{AskedChange, AskedView},
    shape, to_meaning, Answer, Failure,
};
use crate::{
    ask::{inclusions, moment, words::caseless, Reader, Settings},
    capture::{is_removed_view, views, views_there, Capture, CaptureRefusal, ChangeView, NewView, Who, Written},
    datum::Id,
    store::Store,
};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};

fn in_order(all: &HashSet<Id>) -> Vec<Id> {
    let mut all: Vec<Id> = all.iter().copied().collect();
    all.sort_unstable();
    all
}

/// What names are looked for in.
struct People<'a> {
    store: &'a dyn Store,
    names: Names<'a>,
    /// A name that nobody has exactly is looked for again without regard to letter case.
    any_case: bool,
    now: i64,
}

impl People<'_> {
    /// The datums of a name among those whom one of these views includes, each with the views that it was found in.
    fn having(&self, views: &[Id], name: &str, any_case: bool) -> Result<BTreeMap<Id, Vec<Id>>, Failure> {
        let folded = caseless(name);
        let mut found: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
        for view in views {
            let reader = Reader::new(self.store, &Settings::of(*view, self.now))?;
            for one in in_order(&reader.schema().includes) {
                let called = self.names.called(&reader, one)?;
                let has_it = |text: &String| text == name || any_case && caseless(text) == folded;
                if called.iter().any(has_it) && !reader.is_away(one)? {
                    let seen_in = found.entry(reader.merged_into(one)?).or_default();
                    if seen_in.last() != Some(view) {
                        seen_in.push(*view);
                    }
                }
            }
        }
        Ok(found)
    }

    /// The one that a text names among those whom these views include, or `None` when nobody there has the name. An
    /// identity stands for itself.
    fn find(&self, views: &[Id], text: &str) -> Result<Option<Id>, Failure> {
        if let Some(id) = held_or_named(&self.names, text)? {
            return Ok(Some(id));
        }
        let mut found = self.having(views, text, false)?;
        if found.is_empty() && self.any_case {
            found = self.having(views, text, true)?;
        }
        if found.len() < 2 {
            return Ok(found.into_keys().next());
        }
        let mut each = vec![];
        for (one, seen_in) in &found {
            let mut called = vec![];
            for view in seen_in {
                called.push(self.names.said(*view)?.unwrap_or_else(|| self.names.text(*view)));
            }
            each.push(format!(
                "{} in the view {}",
                self.names.text(*one),
                called.join(" and ")
            ));
        }
        let message = format!(
            "{text:?} is the name of {} persons: {}. Give the identity of the one you mean",
            found.len(),
            each.join(", and ")
        );
        let found: Vec<Id> = found.into_keys().collect();
        Err(Failure::found("several-named", message, self.names.texts(&found)))
    }

    fn who(&self, views: &[Id], text: &str) -> Result<Who, Failure> {
        let found = self.find(views, text)?;
        Ok(found.map_or_else(|| Who::Named(text.into()), Who::Held))
    }
}

/// A new view, with each person that a name stands for.
pub fn to_new_view(store: &dyn Store, asked: &AskedView, now: i64) -> Result<NewView, Failure> {
    let people = People {
        store,
        names: Names::of(store)?,
        any_case: asked.any_case,
        now,
    };
    let names = &people.names;
    let all = views(store)?;
    let who = |text: &String| people.who(&all, text);
    let each = |all: &[String]| all.iter().map(who).collect::<Result<Vec<_>, _>>();
    let mut new = NewView {
        name: asked.name.clone(),
        by: asked.by.as_ref().map(who).transpose()?,
        include: each(&asked.include)?,
        may_erase: each(&asked.may_erase)?,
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
    Ok(new)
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

/// Includes and excludes, all or nothing. One request that changes the store is done after the other, so nothing comes
/// between looking and capturing.
pub fn change_view(store: &mut dyn Store, asked: &AskedChange, now: i64) -> Answer {
    let (view, exclude, changing) = {
        let store = &*store;
        let people = People {
            store,
            names: Names::of(store)?,
            any_case: asked.any_case,
            now,
        };
        let view = people
            .names
            .view(Some(&asked.view))?
            .ok_or(crate::ask::Refusal::NoView)?;
        let here = |text: &String| {
            people.find(&[view], text)?.ok_or_else(|| {
                let message = format!("the view {} includes nobody with the name {text:?}", asked.view);
                Failure::new("no-such-included", message)
            })
        };
        let all = views(store)?;
        let include = asked.include.iter().map(|text| people.who(&all, text));
        let change = ChangeView {
            view,
            by: here(asked.by.as_ref().ok_or_else(Failure::no_author)?)?,
            include: include.collect::<Result<_, _>>()?,
            exclude: asked.exclude.iter().map(here).collect::<Result<_, _>>()?,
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
        "includes": names.texts(&in_order(&reader.schema().includes)),
        "point": names.text(written.recording.id),
        "at": moment::format(written.recording.at),
    });
    names.with_names(told, Some(&reader), false)
}

/// The views that were not removed, each with whom it includes, by the names that it gives them.
pub fn all_views(store: &dyn Store, names: &Names<'_>, now: i64) -> Answer {
    let mut found = vec![];
    for id in views_there(store)? {
        let reader = Reader::new(store, &Settings::of(id, now))?;
        let includes = names.texts(&in_order(&reader.schema().includes));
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
    Ok(json!({ "views": found }))
}

/// All about one view (store#R33).
pub fn one_view(store: &dyn Store, names: &Names<'_>, view: &str, now: i64) -> Answer {
    let id = names.view(Some(view))?.ok_or(crate::ask::Refusal::NoView)?;
    let reader = Reader::new(store, &Settings::of(id, now))?;
    let schema = reader.schema();
    let recorded = |recording: Id| -> Result<(String, String), Failure> {
        let found = store
            .recording(recording)?
            .ok_or_else(|| Failure::not_held(recording))?;
        Ok((moment::format(found.at), names.text(found.by)))
    };
    let (mut includes, mut excluded) = (vec![], vec![]);
    for one in inclusions(store, id)? {
        let (since, by) = recorded(one.since)?;
        let mut row = json!({ "datum": names.text(one.datum), "since": since, "by": by });
        match one.until {
            None => includes.push(row),
            Some(until) => {
                let (until, by) = recorded(until)?;
                row["until"] = until.into();
                row["excluded_by"] = by.into();
                excluded.push(row);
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
        "recording": store.recording(id)?.map(|by| shape::recording(names, &by)),
        "includes": includes,
        "excluded": excluded,
        "reads": by_field(schema.rules()),
        "edits": by_field(schema.edits()),
        "may_drop": names.texts(&in_order(&schema.may_drop)),
        "may_erase": names.texts(&in_order(&schema.may_erase)),
        "removed_by": names.texts(&reader.thing_removed_by(id)?),
    });
    names.with_names(told, Some(&reader), false)
}
