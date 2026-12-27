//! Setting up a view: a way of using DNA, with a schema made of datums.

use super::{Capture, CaptureRefusal, Meaning, NewDatum, Ref};
use crate::{
    ask::{person, Network, Reader, Refusal, Settings},
    datum::{vocabulary as v, Content, Id},
};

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
        for view in views(network)? {
            let datum = network.find(view)?;
            if datum.is_some_and(|datum| datum.content() == Some(&Content::Text(self.name.clone()))) {
                return Err(CaptureRefusal::NameInUse(view));
            }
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
            from: None,
            why: None,
            unless: vec![],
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

/// Whether a view was removed by somebody that it includes itself (R1147).
pub fn is_removed_view<N: Network + ?Sized>(network: &N, view: Id) -> Result<bool, Refusal> {
    if !network.roles(view)?.contains(&v::REMOVES) {
        return Ok(false);
    }
    let now = network.last()?.map_or(0, |last| last.at);
    Reader::new(network, &Settings::of(view, now))?.is_away(view)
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

/// The person who runs the store: the author of the first view (R20).
pub fn runner<N: Network + ?Sized>(network: &N) -> Result<Option<Id>, Refusal> {
    match views(network)?.first() {
        Some(first) => Ok(network.recording(*first)?.map(|recording| recording.by)),
        None => Ok(None),
    }
}
