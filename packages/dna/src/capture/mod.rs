//! Whatever an actor captures stays in DNA as it was captured.

mod edit;
mod remove;
mod unless;
mod view;

pub use edit::{Edit, Edited, Meaning, Start};
pub use remove::{RemoveRefusal, Removing};
pub use unless::{Question, Unless};
pub use view::{
    as_it_reads, is_removed_view, is_view, lasting_among, runner, view_replaced_by, view_to_record_in, views,
    views_there, would_be_removed, ChangeRefusal, ChangeView, NewView, Who,
};

use crate::{
    ask::{left_empty, moment, person, Network, Refusal},
    datum::{vocabulary as v, Body, Content, Datum, Id, Link, Recording},
};
use std::collections::BTreeSet;

/// A datum that the store holds, or one made by the same capture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ref {
    Held(Id),
    /// By its place in the capture.
    New(usize),
    /// The recording that this capture gets.
    Recording,
}

impl Ref {
    /// The datum, when the store holds it already.
    pub fn held(self) -> Option<Id> {
        match self {
            Ref::Held(id) => Some(id),
            _ => None,
        }
    }
}

impl From<Id> for Ref {
    fn from(id: Id) -> Self {
        Ref::Held(id)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct NewDatum {
    pub content: Option<Content>,
    pub links: Vec<Link<Ref>>,
}

impl NewDatum {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn saying(content: impl Into<Content>) -> Self {
        NewDatum {
            content: Some(content.into()),
            links: vec![],
        }
    }

    pub fn link(mut self, role: impl Into<Ref>, to: impl Into<Ref>) -> Self {
        self.links.push(Link {
            role: role.into(),
            to: to.into(),
        });
        self
    }

    /// One field of a thing.
    pub fn fact(thing: impl Into<Ref>, field: impl Into<Ref>) -> Self {
        Self::new().link(v::SUBJECT, thing).link(v::FIELD, field)
    }

    pub fn with(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }
}

/// One or more datums, captured together: all or none.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Capture {
    pub datums: Vec<NewDatum>,
    pub by: Option<Ref>,
    pub from: Option<Ref>,
    pub why: Option<Ref>,
    /// The view that the request names for it. Without one, R1200 of the store says where it is recorded.
    pub view: Option<Id>,
    /// The view that is only fixed for the way into DNA.
    pub fixed_view: Option<Id>,
    /// Nothing is captured when one of these finds something.
    pub unless: Vec<Unless>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CaptureRefusal {
    NoDatum,
    NoAuthor,
    /// This connection, of this datum of the capture, names a datum that is not held. No datum means the recording.
    Missing {
        datum: Option<usize>,
        role: Ref,
        to: Ref,
    },
    /// A correction and a removal may name only datums of an earlier capture.
    CorrectsItsOwnCapture(usize),
    /// A datum of the capture replaces a fact, and does not name the same things and fields (R911).
    ReplacesAnother {
        datum: usize,
        fact: Id,
        /// What the fact names and the datum does not, each with its role.
        lacks: Vec<(Id, Id)>,
        /// What the datum names and the fact does not.
        adds: Vec<(Id, Id)>,
    },
    /// Only DNA writes recordings and the records of erasing, dropping and copying.
    OnlyDnaWrites(usize),
    /// Neither the actor nor the schema says whether something happened or was recorded wrongly.
    WhichMeaning,
    /// Something happened in a story, and nobody said when.
    When,
    NotAFact(Id),
    /// The fact to edit was removed (R1034).
    Removed(Id),
    /// A source that is named no longer holds, or this edit ends it, and these hold in its place (R1087).
    SourceEnded {
        source: Id,
        now: Vec<Id>,
    },
    NothingIncluded,
    /// A view would include nobody any more (capture#R1142).
    NobodyLeft,
    NameInUse(Id),
    /// This view always stays (capture#R1141).
    Stays(Id),
    /// This question, which must find nothing, found these, or a total.
    AlreadyThere {
        question: usize,
        found: Vec<Id>,
    },
    /// This question found nothing, and something may have been left out of its answer.
    CannotTell {
        question: usize,
    },
    /// This question must find nothing now, and asks about an earlier moment.
    AboutThePast {
        question: usize,
    },
    /// What asking needed could not be had.
    Asking(Refusal),
}

impl From<Refusal> for CaptureRefusal {
    fn from(refusal: Refusal) -> Self {
        CaptureRefusal::Asking(refusal)
    }
}

/// A capture that a store can write as it is. The recording is the last datum.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub datums: Vec<Datum>,
    pub recording: Recording,
}

impl Written {
    /// The identities of the captured datums, in the order the actor gave them.
    pub fn ids(&self) -> Vec<Id> {
        self.datums
            .iter()
            .map(|datum| datum.id)
            .filter(|id| *id != self.recording.id)
            .collect()
    }
}

/// Checks a capture and gives it identities from `next` on, and a time later than every earlier one.
pub fn prepare<N: Network + ?Sized>(
    network: &N,
    next: Id,
    now: i64,
    capture: &Capture,
) -> Result<Written, CaptureRefusal> {
    if capture.datums.is_empty() {
        return Err(CaptureRefusal::NoDatum);
    }
    let by = capture.by.ok_or(CaptureRefusal::NoAuthor)?;
    if let Ref::Held(by) = by {
        person(by)?;
    }
    let count = capture.datums.len();
    let recording = next.later(count);
    let resolve = |datum: Option<usize>, role: Ref, named: Ref, to: Ref| -> Result<Id, CaptureRefusal> {
        let missing = CaptureRefusal::Missing { datum, role, to };
        match named {
            Ref::New(at) if at < count => Ok(next.later(at)),
            Ref::New(_) => Err(missing),
            Ref::Recording => Ok(recording),
            Ref::Held(id) => match network.find(id)? {
                Some(datum) if !datum.is_dropped() => Ok(id),
                _ => Err(missing),
            },
        }
    };
    let mut datums = Vec::with_capacity(count + 1);
    for (at, datum) in capture.datums.iter().enumerate() {
        let mut links = Vec::with_capacity(datum.links.len());
        for Link { role, to } in &datum.links {
            let link = Link {
                role: resolve(Some(at), *role, *role, *to)?,
                to: resolve(Some(at), *role, *to, *to)?,
            };
            if [v::RECORDED, v::ERASED, v::DROPPED, v::COPIED].contains(&link.role) {
                return Err(CaptureRefusal::OnlyDnaWrites(at));
            }
            if [v::REPLACES, v::WITHDRAWS, v::REMOVES].contains(&link.role) && link.to >= next {
                return Err(CaptureRefusal::CorrectsItsOwnCapture(at));
            }
            links.push(link);
        }
        names_what_it_replaces(network, at, &links)?;
        datums.push(Datum {
            id: next.later(at),
            body: Body::Held(datum.content.clone()),
            links,
        });
    }
    if let Some(view) = lasting_view_gone(network, &datums)? {
        return Err(CaptureRefusal::Stays(view));
    }
    let named = |role: Id, to: Ref| resolve(None, role.into(), to, to);
    let recording = Recording {
        id: recording,
        at: network.last()?.map_or(now, |last| now.max(last.at + 1)),
        by: named(v::BY, by)?,
        from: capture.from.map(|from| named(v::FROM, from)).transpose()?,
        why: capture.why.map(|why| named(v::WHY, why)).transpose()?,
        view: match first_view_of(&datums).filter(|_| capture.view.is_none()) {
            // A new view is recorded in itself (store#R1200).
            Some(new) => Some(new),
            None => view_to_record_in(network, capture.view.or(capture.fixed_view))?,
        },
    };
    if left_empty(network, (recording.by, recording.id, &datums))?.is_some() {
        return Err(CaptureRefusal::NobodyLeft);
    }
    unless::check(network, &capture.unless, now)?;
    datums.push(as_datum(&recording, datums.iter().map(|datum| datum.id)));
    Ok(Written { datums, recording })
}

/// The first view that these datums set up.
fn first_view_of(datums: &[Datum]) -> Option<Id> {
    let typing = datums.iter().find(|datum| datum.one(v::TYPE) == Some(v::VIEW));
    typing.and_then(|datum| datum.one(v::TYPED))
}

/// The view that always stays, when these new datums would take it away: by what they remove, or by a removal that they
/// correct or withdraw. A correction can say that a removal ended or begins later, so none is taken to go on.
fn lasting_view_gone<N: Network + ?Sized>(network: &N, datums: &[Datum]) -> Result<Option<Id>, Refusal> {
    let mut changed = vec![];
    for datum in datums {
        for id in datum.all(v::REPLACES).chain(datum.all(v::WITHDRAWS)) {
            if network.find(id)?.is_some_and(|one| one.is_removal()) {
                changed.push(id);
            }
        }
    }
    let removed = datums.iter().flat_map(|datum| datum.all(v::REMOVES));
    let all: Vec<Id> = removed.chain(changed.iter().copied()).collect();
    match lasting_among(network, &changed)? {
        Some(view) => Ok(Some(view)),
        None => lasting_among(network, &all),
    }
}

/// Whoever replaces a fact names the things and fields that it names, or it would hide the fact and be found by
/// nobody who asks about them (R911). The same is the same datum: a capture names nothing to include, so no merge holds here.
fn names_what_it_replaces<N: Network + ?Sized>(network: &N, at: usize, links: &[Link]) -> Result<(), CaptureRefusal> {
    let named = |links: &[Link]| -> BTreeSet<(Id, Id)> {
        let about = links.iter().filter(|link| [v::SUBJECT, v::FIELD].contains(&link.role));
        about.map(|link| (link.role, link.to)).collect()
    };
    let new = named(links);
    for replaced in links.iter().filter(|link| link.role == v::REPLACES) {
        let Some(fact) = network.find(replaced.to)?.filter(Datum::is_fact) else {
            continue;
        };
        let old = named(&fact.links);
        if old != new {
            return Err(CaptureRefusal::ReplacesAnother {
                datum: at,
                fact: replaced.to,
                lacks: old.difference(&new).copied().collect(),
                adds: new.difference(&old).copied().collect(),
            });
        }
    }
    Ok(())
}

/// A recording read as the datum it is. Its content is its time, so it can also serve as a point in time.
pub fn as_datum(recording: &Recording, recorded: impl Iterator<Item = Id>) -> Datum {
    let mut links = vec![Link {
        role: v::BY,
        to: recording.by,
    }];
    links.extend(recording.from.map(|to| Link { role: v::FROM, to }));
    links.extend(recording.why.map(|to| Link { role: v::WHY, to }));
    links.extend(recording.view.map(|to| Link {
        role: v::RECORDED_IN,
        to,
    }));
    links.extend(recorded.map(|to| Link { role: v::RECORDED, to }));
    Datum {
        id: recording.id,
        body: Body::Held(Some(Content::Text(moment::format(recording.at)))),
        links,
    }
}
