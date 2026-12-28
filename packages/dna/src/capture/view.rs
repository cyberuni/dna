//! Setting up a view and changing it: what is seen through it, and how it reads a field.

use super::{Capture, CaptureRefusal, Meaning, NewDatum, Ref};
use crate::{
    ask::{inside::can_take_out, person, view_made_by, Network, Reader, Refusal, Settings},
    datum::{vocabulary as v, Id},
};
use std::{collections::HashSet, rc::Rc};

/// A datum that the store holds, or a new one with this name.
#[derive(Clone, Debug, PartialEq)]
pub enum Who {
    Held(Id),
    Named(String),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct NewView {
    pub name: String,
    pub by: Option<Who>,
    pub include: Vec<Who>,
    pub reads: Vec<(Id, Id)>,
    pub edits: Vec<(Id, Meaning)>,
    pub may_drop: Vec<Id>,
}

impl NewView {
    /// The capture that sets the view up. The view is its first datum. It names no view, so it is recorded in the new one
    /// (R1253).
    pub fn capture<N: Network + ?Sized>(&self, network: &N) -> Result<Capture, CaptureRefusal> {
        let by = self.by.as_ref().ok_or(CaptureRefusal::NoAuthor)?;
        if let Who::Held(id) = by {
            person(*id)?;
        }
        for who in &self.include {
            if let Who::Held(id) = who {
                to_include(*id)?;
            }
        }
        if let Some(view) = network.view_called(&self.name)? {
            return Err(CaptureRefusal::NameInUse(view));
        }
        let mut datums = vec![NewDatum::saying(self.name.as_str())];
        datums.push(NewDatum::new().link(v::TYPED, Ref::New(0)).link(v::TYPE, v::VIEW));
        let mut named: Vec<(String, Ref)> = vec![];
        let mut who = |who: &Who, datums: &mut Vec<NewDatum>| match who {
            Who::Held(id) => Ref::Held(*id),
            Who::Named(name) => match named.iter().find(|(known, _)| known == name) {
                Some((_, known)) => *known,
                None => {
                    let new = Ref::New(datums.len());
                    datums.push(NewDatum::saying(name.as_str()));
                    named.push((name.clone(), new));
                    new
                }
            },
        };
        let by = who(by, &mut datums);
        let part = || NewDatum::new().link(v::VIEW, Ref::New(0));
        for one in &self.include {
            let one = who(one, &mut datums);
            datums.push(part().link(v::INCLUDES, one));
        }
        for (field, rule) in &self.reads {
            datums.push(part().link(v::READS, *field).link(v::BY_RULE, *rule));
        }
        for (field, meaning) in &self.edits {
            let meaning = match meaning {
                Meaning::Happened => v::HAPPENED,
                Meaning::RecordedWrongly => v::RECORDED_WRONGLY,
            };
            datums.push(part().link(v::FIELD, *field).link(v::EDITS_AS, meaning));
        }
        for field in &self.may_drop {
            datums.push(part().link(v::MAY_DROP, *field));
        }
        Ok(Capture {
            datums,
            by: Some(by),
            ..Capture::default()
        })
    }
}

/// No word can be named here, but the view of erasures (store#R27, R1278).
fn to_include(id: Id) -> Result<Id, Refusal> {
    if id == v::ERASURES {
        return Ok(id);
    }
    person(id)
}

/// A change of what a view includes and takes out.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeView {
    pub view: Id,
    pub by: Id,
    pub include: Vec<Who>,
    pub exclude: Vec<Id>,
}

/// Why what a view includes is not changed. Nothing was captured.
#[derive(Clone, Debug, PartialEq)]
pub enum ChangeRefusal {
    NothingNamed,
    /// It is to be taken out, and is not in the view.
    NotInside(Id),
    Included(Id),
    Both(Id),
    /// A single saying, such as a fact, is removed and not taken out (store#R1199).
    Saying(Id),
    /// It is to be taken out of itself.
    Itself(Id),
    Capturing(CaptureRefusal),
}

impl From<Refusal> for ChangeRefusal {
    fn from(refusal: Refusal) -> Self {
        ChangeRefusal::Capturing(refusal.into())
    }
}

/// What a change of a view captures, and where in it the new ones are.
#[derive(Clone, Debug, PartialEq)]
pub struct Changing {
    pub capture: Capture,
    /// Those that it includes and that the store holds.
    pub held: Vec<Id>,
    pub new: Vec<usize>,
}

impl ChangeView {
    pub fn capture<N: Network + ?Sized>(&self, network: &N) -> Result<Changing, ChangeRefusal> {
        if self.include.is_empty() && self.exclude.is_empty() {
            return Err(ChangeRefusal::NothingNamed);
        }
        let (mut held, mut named) = (vec![], vec![]);
        for who in &self.include {
            match who {
                Who::Held(id) if !held.contains(id) => held.push(to_include(*id)?),
                Who::Named(name) if !named.contains(name) => named.push(name.clone()),
                _ => {}
            }
        }
        if let Some(both) = held.iter().find(|one| self.exclude.contains(one)) {
            return Err(ChangeRefusal::Both(*both));
        }
        let now = network.last()?.map_or(0, |last| last.at);
        let reader = Reader::new(network, &Settings::of(self.view, now))?;
        let Some(inside) = reader.sees()? else {
            return Err(Refusal::NoView.into());
        };
        for one in &held {
            if inside.last_word(*one)? == Some(true) {
                return Err(ChangeRefusal::Included(*one));
            }
        }
        let mut withdraws = vec![];
        for one in &self.exclude {
            if *one == v::ERASURES && inside.last_word(*one)? == Some(true) {
                withdraws = inside.included_by(*one)?;
                continue;
            }
            person(*one)?;
            if inside.is_itself(*one) {
                return Err(ChangeRefusal::Itself(*one));
            }
            if !inside.is_seen(*one)? {
                return Err(ChangeRefusal::NotInside(*one));
            }
            if !can_take_out(inside.whole(), self.view, *one)? {
                return Err(ChangeRefusal::Saying(*one));
            }
        }
        let include = |one: Ref| NewDatum::new().link(v::VIEW, self.view).link(v::INCLUDES, one);
        let (mut datums, mut new) = (vec![], vec![]);
        for name in &named {
            let who = datums.len();
            new.push(who);
            datums.push(NewDatum::saying(name.as_str()));
            datums.push(NewDatum::fact(Ref::New(who), v::NAME).with(name.as_str()));
            datums.push(include(Ref::New(who)));
        }
        datums.extend(held.iter().map(|one| include(Ref::Held(*one))));
        let mut excluded: Vec<Id> = vec![];
        for one in self.exclude.iter().filter(|one| !one.is_vocabulary()) {
            if !excluded.contains(one) {
                excluded.push(*one);
                datums.push(NewDatum::new().link(v::VIEW, self.view).link(v::EXCLUDES, *one));
            }
        }
        // To take out a word says nothing, so what includes this one is withdrawn (store#R1278).
        if !withdraws.is_empty() {
            let withdraw = |all: NewDatum, entry: Id| all.link(v::WITHDRAWS, entry);
            datums.push(withdraws.into_iter().fold(NewDatum::new(), withdraw));
        }
        Ok(Changing {
            capture: Capture {
                datums,
                by: Some(Ref::Held(self.by)),
                view: Some(self.view),
                ..Capture::default()
            },
            held,
            new,
        })
    }
}

/// Every view of the store, the first one set up first.
pub fn views<N: Network + ?Sized>(network: &N) -> Result<Vec<Id>, Refusal> {
    let (mut found, mut seen) = (vec![], HashSet::new());
    for (_, id) in network.attached(v::VIEW, Some(v::TYPE))? {
        if let Some(typing) = network.find(id)? {
            found.extend(view_made_by(network, &typing)?.filter(|view| seen.insert(*view)));
        }
    }
    Ok(found)
}

/// Whether a view was removed, by whomever (R1147).
pub fn is_removed_view<N: Network + ?Sized>(network: &N, view: Id) -> Result<bool, Refusal> {
    if !network.roles(view)?.contains(&v::REMOVES) {
        return Ok(false);
    }
    let now = network.last()?.map_or(0, |last| last.at);
    Reader::of_view_itself(network, view, now)?.is_away(view)
}

/// Whether a view that is there would be removed if some datums were, such as a removal of its removal.
pub fn would_be_removed<N: Network + ?Sized>(network: &N, view: Id, removes: &[Id]) -> Result<bool, Refusal> {
    if !network.roles(view)?.contains(&v::REMOVES) {
        return Ok(removes.contains(&view));
    }
    let now = network.last()?.map_or(0, |last| last.at);
    let its_own = Reader::of_view_itself(network, view, now)?;
    let after = its_own.taking_as_removed(Rc::new(removes.to_vec()));
    Ok(!is_removed_view(network, view)? && after.is_away(view)?)
}

/// The view that always stays: the first one of the store, or the oldest that is there when an older DNA let the first
/// one go (capture#R1141).
///
/// It is given when it would be gone if these were removed, whoever says so.
pub fn lasting_among<N: Network + ?Sized>(network: &N, removes: &[Id]) -> Result<Option<Id>, Refusal> {
    if removes.is_empty() {
        return Ok(None);
    }
    for view in views(network)? {
        if !is_removed_view(network, view)? {
            let goes = removes.contains(&view) || would_be_removed(network, view, removes)?;
            return Ok(goes.then_some(view));
        }
    }
    Ok(None)
}

/// The views that were not removed.
pub fn views_there<N: Network + ?Sized>(network: &N) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![];
    for view in views(network)? {
        if !is_removed_view(network, view)? {
            found.push(view);
        }
    }
    Ok(found)
}

pub fn is_view<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    crate::ask::is_view(network, id, Id::AFTER_ALL)
}

/// The view that this is, or in whose place it stands because it replaced it, directly or through others (store#K69). It is
/// so also when the replacement was taken back: a view that was removed takes what names its identity too (R1252).
pub fn view_replaced_by<N: Network + ?Sized>(network: &N, id: Id) -> Result<Option<Id>, Refusal> {
    let (mut open, mut seen) = (vec![id], HashSet::new());
    while let Some(id) = open.pop() {
        if !seen.insert(id) {
            continue;
        }
        if is_view(network, id)? {
            return Ok(Some(id));
        }
        if let Some(datum) = network.find(id)? {
            open.extend(datum.all(v::REPLACES));
        }
    }
    Ok(None)
}

/// The view that a request names to record in: one that is a view, or stands in the place of one (R1252). Only an erasure is
/// recorded in the view of erasures (R1253).
pub fn view_to_record_in<N: Network + ?Sized>(network: &N, named: Id) -> Result<Id, Refusal> {
    match view_replaced_by(network, named)? {
        Some(_) if named != v::ERASURES => Ok(named),
        _ => Err(Refusal::NotAView(named)),
    }
}

/// Whether some view is there that was not removed.
pub fn has_view<N: Network + ?Sized>(network: &N) -> Result<bool, Refusal> {
    let mut has = false;
    network.go_through_views(&mut |view| {
        has = !is_removed_view(network, view)?;
        Ok(has)
    })?;
    Ok(has)
}
