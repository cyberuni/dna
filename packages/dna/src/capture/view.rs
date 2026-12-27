//! Setting up a view: a way of using DNA, with a schema made of datums.

use super::{Capture, CaptureRefusal, Meaning, NewDatum, Ref};
use crate::{
    ask::{person, to_exclude, Network, Reader, Refusal, Schema, Settings, Whose},
    datum::{vocabulary as v, Id},
};
use std::{collections::HashSet, rc::Rc};

/// A person or program that the store holds, or a new one with this name.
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
    pub may_erase: Vec<Who>,
    /// The view in use while it is set up, in which that is recorded.
    pub view: Option<Id>,
}

impl NewView {
    /// The capture that sets the view up. The view is its first datum.
    pub fn capture<N: Network + ?Sized>(&self, network: &N) -> Result<Capture, CaptureRefusal> {
        let by = self.by.as_ref().ok_or(CaptureRefusal::NoAuthor)?;
        if self.include.is_empty() {
            return Err(CaptureRefusal::NothingIncluded);
        }
        for who in [by].into_iter().chain(&self.include).chain(&self.may_erase) {
            if let Who::Held(id) = who {
                person(*id)?;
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
        for eraser in &self.may_erase {
            let eraser = who(eraser, &mut datums);
            datums.push(part().link(v::MAY_ERASE, eraser));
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
            view: self.view,
            ..Capture::default()
        })
    }
}

/// A change of whom a view includes.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeView {
    pub view: Id,
    pub by: Id,
    pub include: Vec<Who>,
    pub exclude: Vec<Id>,
}

/// Why whom a view includes is not changed. Nothing was captured.
#[derive(Clone, Debug, PartialEq)]
pub enum ChangeRefusal {
    NobodyNamed,
    /// The view does not include its author, or one that it is to exclude.
    NotIncluded(Id),
    Included(Id),
    Both(Id),
    /// Nobody would be left.
    Empty,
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
        let cut = network.last()?.map_or(self.view, |last| last.id);
        let includes = Schema::read(network, self.view, cut)?.includes;
        if self.include.is_empty() && self.exclude.is_empty() {
            return Err(ChangeRefusal::NobodyNamed);
        }
        let (mut held, mut named) = (vec![], vec![]);
        for who in &self.include {
            match who {
                Who::Held(id) if !held.contains(id) => held.push(person(*id)?),
                Who::Named(name) if !named.contains(name) => named.push(name.clone()),
                _ => {}
            }
        }
        if let Some(both) = held.iter().find(|one| self.exclude.contains(one)) {
            return Err(ChangeRefusal::Both(*both));
        }
        let mut must_be_there = [self.by].into_iter().chain(self.exclude.iter().copied());
        if let Some(one) = must_be_there.find(|one| !includes.contains(one)) {
            return Err(ChangeRefusal::NotIncluded(one));
        }
        if let Some(one) = held.iter().find(|one| includes.contains(one)) {
            return Err(ChangeRefusal::Included(*one));
        }
        if held.is_empty() && named.is_empty() && includes.iter().all(|one| self.exclude.contains(one)) {
            return Err(ChangeRefusal::Empty);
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
        let mut stay: Vec<Id> = vec![];
        for one in &self.exclude {
            if excluded.contains(one) {
                continue;
            }
            excluded.push(*one);
            let (goes, stays) = to_exclude(network, self.view, *one)?;
            let withdraw = |exclusion: NewDatum, part| exclusion.link(v::WITHDRAWS, part);
            datums.push(goes.into_iter().fold(NewDatum::new(), withdraw));
            stay.extend(stays);
        }
        // One datum can include several, and those that it included beside the excluded one stay.
        stay.sort_unstable();
        stay.dedup();
        stay.retain(|one| !self.exclude.contains(one));
        datums.extend(stay.into_iter().map(|one| include(Ref::Held(one))));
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
    let mut found = vec![];
    for (_, id) in network.attached(v::VIEW, Some(v::TYPE))? {
        found.extend(network.find(id)?.and_then(|datum| datum.one(v::TYPED)));
    }
    Ok(found)
}

/// Whether a view was removed, by somebody whom it included itself at that point (R1147). One that includes nobody, which
/// only a raw capture makes, can be removed by anybody.
pub fn is_removed_view<N: Network + ?Sized>(network: &N, view: Id) -> Result<bool, Refusal> {
    if !network.roles(view)?.contains(&v::REMOVES) {
        return Ok(false);
    }
    let now = network.last()?.map_or(0, |last| last.at);
    itself_or_everybody(network, view, now)?.is_away(view)
}

/// Who says whether a view is removed: the view itself, or everybody, when it includes nobody (R1250).
pub fn itself_or_everybody<N: Network + ?Sized>(network: &N, view: Id, now: i64) -> Result<Reader<'_, N>, Refusal> {
    or_everybody(network, Reader::of_view_itself(network, view, now), now)
}

/// What a view reads, to tell of the view. One that says nothing of itself, which only a raw capture makes, sets no rule
/// and includes nobody. It is still listed and shown, and must not take that away from the others.
pub fn as_it_reads<N: Network + ?Sized>(network: &N, view: Id, now: i64) -> Result<Reader<'_, N>, Refusal> {
    or_everybody(network, Reader::new(network, &Settings::of(view, now)), now)
}

fn or_everybody<'n, N: Network + ?Sized>(
    network: &'n N,
    reader: Result<Reader<'n, N>, Refusal>,
    now: i64,
) -> Result<Reader<'n, N>, Refusal> {
    let everybody = Settings {
        view: None,
        whose: Whose::Every,
        ..Settings::of(Id::BEFORE_MINTED, now)
    };
    match reader {
        Err(Refusal::NotAView(_)) => Reader::new(network, &everybody),
        reader => reader,
    }
}

/// Whether a view that is there would be removed if some datums were, such as a removal of its removal.
pub fn would_be_removed<N: Network + ?Sized>(network: &N, view: Id, removes: &[Id]) -> Result<bool, Refusal> {
    if !network.roles(view)?.contains(&v::REMOVES) {
        return Ok(removes.contains(&view));
    }
    let now = network.last()?.map_or(0, |last| last.at);
    let its_own = itself_or_everybody(network, view, now)?;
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
    for (_, typing) in network.attached(id, Some(v::TYPED))? {
        if network
            .find(typing)?
            .is_some_and(|datum| datum.one(v::TYPE) == Some(v::VIEW))
        {
            return Ok(true);
        }
    }
    Ok(false)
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

/// The view in which something is recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordIn {
    /// The one that is named, or the only one that is there.
    View(Id),
    /// None is named, and several are there.
    NoneOfSeveral,
    /// No view is there.
    NoneYet,
}

impl RecordIn {
    pub fn view(self) -> Option<Id> {
        match self {
            RecordIn::View(view) => Some(view),
            _ => None,
        }
    }
}

/// The view in which DNA records something for a request that names this one (R1250, R1252). With several there and none
/// named it is recorded in none. The new views will refuse that (`ask::inside::view_of_capture`).
pub fn view_to_record_in<N: Network + ?Sized>(network: &N, named: Option<Id>) -> Result<RecordIn, Refusal> {
    if let Some(named) = named {
        return match view_replaced_by(network, named)? {
            Some(_) => Ok(RecordIn::View(named)),
            None => Err(Refusal::NotAView(named)),
        };
    }
    let (mut only, mut are_several) = (None, false);
    network.go_through_views(&mut |view| {
        if only != Some(view) && !is_removed_view(network, view)? {
            are_several = only.is_some();
            only = Some(view);
        }
        Ok(are_several)
    })?;
    Ok(match only {
        Some(_) if are_several => RecordIn::NoneOfSeveral,
        Some(only) => RecordIn::View(only),
        None => RecordIn::NoneYet,
    })
}

/// The person who runs the store: the author of the first view (R20).
pub fn runner<N: Network + ?Sized>(network: &N) -> Result<Option<Id>, Refusal> {
    match views(network)?.first() {
        Some(first) => Ok(network.recording(*first)?.map(|recording| recording.by)),
        None => Ok(None),
    }
}
