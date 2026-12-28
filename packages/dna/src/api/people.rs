//! Whom a view includes: found by name in any view (store#R31), changed (store#R30), and shown (store#R33).

use super::{
    held_or_named,
    names::{Everybody, Names},
    request::{AskedChange, AskedView, AskedViews},
    shape, to_meaning, Answer, Failure,
};
use crate::{
    ask::{inclusions, moment, words::caseless, Reader, Settings},
    capture::{
        as_it_reads, is_removed_view, views, views_there, Capture, CaptureRefusal, ChangeView, NewView, Who, Written,
    },
    datum::{vocabulary as v, Content, Datum, Id},
    store::Store,
};
use serde_json::{json, Map, Value};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

fn in_order(all: impl IntoIterator<Item = Id>) -> Vec<Id> {
    let mut all: Vec<Id> = all.into_iter().collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// What a view says of whom it includes, as far as it can be told without reading all that was ever said of it.
struct Includes {
    view: Id,
    /// Each one that some part of the view includes, and whether some such part surely has effect: it was captured with
    /// the view itself, and nothing corrects it.
    ones: HashMap<Id, bool>,
}

impl Includes {
    fn of(store: &dyn Store, view: Id) -> Result<Self, Failure> {
        let mut ones = HashMap::new();
        let set_up = store.recording(view)?.map(|by| by.id);
        for (_, part) in store.attached(view, Some(v::VIEW))? {
            let Some(datum) = store.find(part)? else { continue };
            let included: Vec<Id> = datum.all(v::INCLUDES).collect();
            if included.is_empty() {
                continue;
            }
            let is_first = store.recording(part)?.map(|by| by.id) == set_up;
            let roles = store.roles(part)?;
            let is_sure = is_first && !roles.contains(&v::WITHDRAWS) && !roles.contains(&v::REPLACES);
            for one in included {
                *ones.entry(one).or_default() |= is_sure;
            }
        }
        Ok(Includes { view, ones })
    }
}

/// Those whom a view includes and whom a text could name, found without reading how each one is called: whoever was ever
/// called so, or ever had it as an alias, and whoever says it as their content. Which of them it names, a view says.
fn could_be(store: &dyn Store, among: &HashSet<Id>, text: &str) -> Result<Vec<Id>, Failure> {
    let folded = caseless(text);
    let mut open = vec![];
    for fact in store.saying_in_any_case(v::NAME, text)? {
        open.extend(store.find(fact)?.iter().flat_map(|fact| fact.all(v::SUBJECT)));
    }
    for alias in store.aliases_in_any_case(text)? {
        for (_, given) in store.attached(alias, Some(v::ALIAS))? {
            open.extend(store.find(given)?.iter().flat_map(|given| given.all(v::OF)));
        }
    }
    // Of those that were merged, a view can include any.
    let mut seen: HashSet<Id> = open.iter().copied().collect();
    while let Some(one) = open.pop() {
        for (role, other) in [(v::DUPLICATE, v::OF), (v::OF, v::DUPLICATE)] {
            for (_, merge) in store.attached(one, Some(role))? {
                let merge = store.find(merge)?.filter(|merge| merge.one(v::DUPLICATE).is_some());
                open.extend(
                    merge
                        .iter()
                        .flat_map(|merge| merge.all(other))
                        .filter(|one| seen.insert(*one)),
                );
            }
        }
    }
    let mut found: Vec<Id> = seen.into_iter().filter(|one| among.contains(one)).collect();
    for one in among {
        let says = |datum: Datum| matches!(datum.content(), Some(Content::Text(said)) if caseless(said) == folded);
        if store.find(*one)?.is_some_and(says) {
            found.push(*one);
        }
    }
    Ok(in_order(found))
}

/// Those of some datums whom a text names in a view, by their names there (store#R31).
pub fn named_among(
    names: &Names<'_>,
    store: &dyn Store,
    reader: &Reader<'_, dyn Store + '_>,
    among: Option<&[Id]>,
    (text, any_case): (&str, bool),
) -> Result<Vec<Id>, Failure> {
    let among: HashSet<Id> = match among {
        Some(among) => among.iter().copied().collect(),
        None => reader.schema().includes.clone(),
    };
    let everybody = Everybody::beside(reader);
    let folded = caseless(text);
    let mut found = vec![];
    for one in could_be(store, &among, text)? {
        let is_it = |name: &String| name == text || any_case && caseless(name) == folded;
        if names.called(reader, &everybody, one)?.iter().any(is_it) {
            found.push(one);
        }
    }
    Ok(found)
}

/// How well a text names somebody.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Fit {
    InAnyCase,
    Exactly,
}

/// Somebody whom a text names, and the views that read it so.
struct Named {
    id: Id,
    fit: Fit,
    views: Vec<Id>,
    /// The same one as the views include them: one that was merged can stand for several.
    ones: Vec<Id>,
}

/// What names and aliases are looked for in.
struct People<'a> {
    store: &'a dyn Store,
    names: Names<'a>,
    /// A text that nobody has exactly is looked for again without regard to letter case.
    any_case: bool,
    now: i64,
    includes: Vec<Includes>,
    readers: RefCell<HashMap<Id, Rc<Reader<'a, dyn Store + 'a>>>>,
}

impl<'a> People<'a> {
    fn of(store: &'a dyn Store, views: &[Id], any_case: bool, now: i64) -> Result<Self, Failure> {
        Ok(People {
            store,
            names: Names::of(store)?,
            any_case,
            now,
            includes: views
                .iter()
                .map(|view| Includes::of(store, *view))
                .collect::<Result<_, _>>()?,
            readers: RefCell::default(),
        })
    }

    fn reader(&self, view: Id) -> Result<Rc<Reader<'a, dyn Store + 'a>>, Failure> {
        if let Some(reader) = self.readers.borrow().get(&view) {
            return Ok(reader.clone());
        }
        let reader = Rc::new(as_it_reads(self.store, view, self.now)?);
        self.readers.borrow_mut().insert(view, reader.clone());
        Ok(reader)
    }

    fn has(&self, view: &Includes, one: Id) -> Result<bool, Failure> {
        Ok(match view.ones.get(&one) {
            None => false,
            Some(true) => true,
            Some(false) => self.reader(view.view)?.schema().includes.contains(&one),
        })
    }

    /// How a view reads a text for one whom it includes, by their names and their aliases there.
    fn fit(&self, view: Id, one: Id, text: &str) -> Result<Option<Fit>, Failure> {
        let reader = self.reader(view)?;
        if reader.is_away(one)? {
            return Ok(None);
        }
        let folded = caseless(text);
        let called = self.names.called(&reader, &Everybody::beside(&reader), one)?;
        let mut fit = called
            .iter()
            .any(|name| caseless(name) == folded)
            .then_some(Fit::InAnyCase);
        if called.iter().any(|name| name == text) {
            fit = Some(Fit::Exactly);
        }
        let into = reader.merged_into(one)?;
        for (any_case, as_alias) in [(false, Fit::Exactly), (true, Fit::InAnyCase)] {
            for of in reader.by_alias_as(text, any_case)? {
                if reader.merged_into(of)? == into {
                    fit = fit.max(Some(as_alias));
                }
            }
        }
        Ok(fit)
    }

    /// Everybody whom a text names in these views, the best fits only. With `all` it tells each view that reads it so, and
    /// else it is content with one.
    fn named(&self, views: Option<Id>, text: &str, all: bool) -> Result<Vec<Named>, Failure> {
        let within = || {
            self.includes
                .iter()
                .filter(|one| views.is_none_or(|view| view == one.view))
        };
        let among: HashSet<Id> = within().flat_map(|view| view.ones.keys().copied()).collect();
        let mut found: Vec<Named> = vec![];
        for one in could_be(self.store, &among, text)? {
            for view in within() {
                if !self.has(view, one)? {
                    continue;
                }
                let Some(fit) = self.fit(view.view, one, text)? else {
                    continue;
                };
                let id = self.reader(view.view)?.merged_into(one)?;
                match found.iter_mut().find(|named| named.id == id && named.fit == fit) {
                    Some(named) => {
                        if !named.views.contains(&view.view) {
                            named.views.push(view.view);
                        }
                        if !named.ones.contains(&one) {
                            named.ones.push(one);
                        }
                    }
                    None => found.push(Named {
                        id,
                        fit,
                        views: vec![view.view],
                        ones: vec![one],
                    }),
                }
                if !all && fit == Fit::Exactly {
                    break;
                }
            }
        }
        let best = found.iter().map(|named| named.fit).max();
        found.retain(|named| Some(named.fit) == best);
        found.sort_by_key(|named| named.id);
        Ok(found)
    }

    /// The one that a text names among those whom these views include, or one view, or `None` when nobody there has it as
    /// a name or an alias. An identity stands for itself.
    fn find(&self, view: Option<Id>, text: &str) -> Result<Option<Id>, Failure> {
        if let Some(id) = held_or_named(&self.names, text)? {
            return Ok(Some(id));
        }
        let mut found = self.named(view, text, true)?;
        found.retain(|named| named.fit == Fit::Exactly || self.any_case);
        if found.len() < 2 {
            return Ok(found.first().map(|named| named.id));
        }
        let mut each = vec![];
        for named in &found {
            let mut called = vec![];
            for view in named.views.iter().take(MOST_TOLD) {
                called.push(self.names.said(*view)?.unwrap_or_else(|| self.names.text(*view)));
            }
            if named.views.len() > MOST_TOLD {
                called.push(format!("{} others", named.views.len() - MOST_TOLD));
            }
            each.push(format!(
                "{} in the view {}",
                self.names.text(named.id),
                called.join(" and ")
            ));
        }
        if each.len() > MOST_TOLD {
            let others = each.len() - MOST_TOLD;
            each.truncate(MOST_TOLD);
            each.push(format!("{others} others"));
        }
        let message = format!(
            "{text:?} stands for {} persons: {}. Give the identity of the one you mean",
            found.len(),
            each.join(", and ")
        );
        let found: Vec<Id> = found.iter().map(|named| named.id).collect();
        Err(Failure::found("several-named", message, self.names.texts(&found)))
    }

    fn who(&self, text: &str) -> Result<Who, Failure> {
        let found = self.find(None, text)?;
        Ok(found.map_or_else(|| Who::Named(text.into()), Who::Held))
    }
}

/// How many persons, and views of each, a refusal tells of.
const MOST_TOLD: usize = 5;

/// A new view, with each person that a name stands for.
pub fn to_new_view(store: &dyn Store, asked: &AskedView, now: i64) -> Result<NewView, Failure> {
    if asked.name.trim().is_empty() {
        return Err(Failure::new(
            "not-a-name",
            "a view needs a name, and an empty text is none",
        ));
    }
    let people = People::of(store, &views(store)?, asked.any_case, now)?;
    let names = &people.names;
    let who = |text: &String| people.who(text);
    let each = |all: &[String]| all.iter().map(who).collect::<Result<Vec<_>, _>>();
    let mut new = NewView {
        name: asked.name.clone(),
        by: asked.by.as_ref().map(who).transpose()?,
        include: each(&asked.include)?,
        may_erase: each(&asked.may_erase)?,
        ..Default::default()
    };
    // The view in use has to be there, and changes nothing: the new one is recorded in itself.
    names.view_to_record_in(asked.view.as_deref())?;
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
        let people = People::of(store, &views(store)?, asked.any_case, now)?;
        let view = people
            .names
            .view(Some(&asked.view))?
            .ok_or(crate::ask::Refusal::NoView)?;
        let here = |text: &String| {
            people.find(Some(view), text)?.ok_or_else(|| {
                let message = format!("the view {} includes nobody with the name {text:?}", asked.view);
                Failure::new("no-such-included", message)
            })
        };
        let include = asked.include.iter().map(|text| people.who(text));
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
        "includes": names.texts(&in_order(reader.schema().includes.iter().copied())),
        "point": names.text(written.recording.id),
        "at": moment::format(written.recording.at),
    });
    names.with_names(told, Some(&reader), false)
}

/// The views of these that include whoever a text names, with who that is: one, or several who share the name.
fn those_including(store: &dyn Store, views: &[Id], text: &str, now: i64) -> Result<(Vec<Id>, Vec<Id>), Failure> {
    let people = People::of(store, views, true, now)?;
    let named = match held_or_named(&people.names, text)? {
        Some(id) => vec![(id, vec![id])],
        None => people
            .named(None, text, false)?
            .into_iter()
            .map(|named| (named.id, named.ones))
            .collect(),
    };
    let mut found = vec![];
    for view in &people.includes {
        for one in named.iter().flat_map(|(_, ones)| ones) {
            if people.has(view, *one)? {
                found.push(view.view);
                break;
            }
        }
    }
    let who = match found.is_empty() {
        true => vec![],
        false => in_order(named.into_iter().map(|(id, _)| id)),
    };
    Ok((who, found))
}

/// The views that were not removed, each with whom it includes, by the names that it gives them. Only those that it
/// gives are read.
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
        let reader = as_it_reads(store, id, now)?;
        let includes = names.texts(&in_order(reader.schema().includes.iter().copied()));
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
    let id = names.view(Some(view))?.ok_or(crate::ask::Refusal::NoView)?;
    let reader = as_it_reads(store, id, now)?;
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
        "may_drop": names.texts(&in_order(schema.may_drop.iter().copied())),
        "may_erase": names.texts(&in_order(schema.may_erase.iter().copied())),
        "removed_by": names.texts(&Reader::of_view_itself(store, id, now)?.thing_removed_by(id)?),
    });
    names.with_names(told, Some(&reader), false)
}
