//! Whatever an actor captures stays in DNA as it was captured.

mod edit;
mod field_name;
mod remove;
pub mod taking_back;
mod unless;
mod view;

pub use edit::{Edit, Edited, Meaning, Start};
pub use field_name::{field_named_by, why_no_field_name, A_FIELD_NAME};
pub use remove::{RemoveRefusal, Removing};
pub use unless::{Question, Unless};
pub use view::{
    has_view, is_removed_view, is_view, lasting_among, view_replaced_by, view_to_record_in, views, views_there,
    would_be_removed, ChangeRefusal, ChangeView, Changing, NewView, Who,
};

use crate::{
    ask::{
        inside::{view_of_capture, Recorded},
        moment, person, Network, Refusal,
    },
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
    /// The view that a request to change or to remove one is about.
    pub changes: Option<Id>,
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
    /// A new name for a field that does not fit, and why (store#R1293).
    NoFieldName(String),
    /// This datum says something in this field of DNA, which takes no new fact (store#R1294).
    TakesNoFact(usize, Id),
    /// This datum allows an erasure in the role `may_erase`, as DNA 0.1.0 did, or takes the place of one that does
    /// (store#R1294).
    MayErase(usize),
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
    /// It sets up a view, and names another one to record in (store#R1274).
    ViewAndNew(Id),
    /// It sets up more than one view (store#R1274).
    SeveralViews,
    /// It types a datum as a view that the store held already (store#R1275).
    TypedAsView(Id),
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
            let changes = [v::VIEW, v::REPLACES, v::WITHDRAWS, v::REMOVES, v::DUPLICATE, v::OF];
            if link.to == v::ERASURES && changes.contains(&link.role) {
                return Err(Refusal::NotAView(v::ERASURES).into());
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
    field_name::check(network, next, &datums)?;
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
        view: view_of(network, capture, &datums, next)?,
    };
    unless::check(network, &capture.unless, now)?;
    datums.push(as_datum(&recording, datums.iter().map(|datum| datum.id)));
    Ok(Written { datums, recording })
}

/// The view that this is recorded in (store#R1200). `next` is the first datum of the capture.
fn view_of<N: Network + ?Sized>(
    network: &N,
    capture: &Capture,
    datums: &[Datum],
    next: Id,
) -> Result<Option<Id>, CaptureRefusal> {
    let mut sets_up: Vec<Id> = vec![];
    for datum in datums.iter().filter(|datum| datum.connects(Some(v::TYPE), v::VIEW)) {
        for typed in datum.all(v::TYPED) {
            if typed < next || typed.is_vocabulary() {
                return Err(CaptureRefusal::TypedAsView(typed));
            }
            if !sets_up.contains(&typed) {
                sets_up.push(typed);
            }
        }
    }
    match (sets_up.as_slice(), capture.view) {
        ([_, _, ..], _) => return Err(CaptureRefusal::SeveralViews),
        ([_], Some(view)) => return Err(CaptureRefusal::ViewAndNew(view)),
        _ => {}
    }
    let named = |view: Option<Id>| view.map(|view| view_to_record_in(network, view)).transpose();
    let (view, fixed) = (named(capture.view)?, named(capture.fixed_view)?);
    let is_settled = view.or(fixed).or(capture.changes).is_some() || !sets_up.is_empty();
    Ok(view_of_capture(Recorded {
        named: view,
        sets_up: &sets_up,
        changes: capture.changes,
        fixed,
        has_view: !is_settled && has_view(network)?,
        ..Recorded::default()
    })?)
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
