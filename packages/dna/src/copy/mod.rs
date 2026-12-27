//! A copy of a store is a store of its own. DNA records each one it makes, so that an erasure can name it (D71).

use crate::{
    ask::{person, Network, Refusal},
    capture::{as_datum, view_to_record_in, Written},
    datum::{vocabulary as v, Body, Content, Datum, Id, Link, Recording},
};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    /// The full path of the file to make.
    pub place: PathBuf,
    pub by: Id,
    pub why: Option<Id>,
    /// The view in which the copy is recorded.
    pub view: Option<Id>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CopyRefusal {
    /// Something is there, or a copy is being made there. Each is named.
    Taken(PathBuf),
    /// A store cannot be kept there.
    BadPlace(String),
    /// It was begun and cannot be finished. Nothing is at the place.
    NotFinished(String),
    Asking(Refusal),
}

impl From<Refusal> for CopyRefusal {
    fn from(refusal: Refusal) -> Self {
        CopyRefusal::Asking(refusal)
    }
}

/// A change that only DNA writes. The recording comes right after the datums.
fn written<N: Network + ?Sized>(
    network: &N,
    mut datums: Vec<Datum>,
    now: i64,
    by: Id,
    why: Option<Id>,
    view: Option<Id>,
) -> Result<Written, Refusal> {
    let recording = Recording {
        id: datums[datums.len() - 1].id.later(1),
        at: network.last()?.map_or(now, |last| now.max(last.at + 1)),
        by,
        from: None,
        why,
        view,
    };
    let itself = as_datum(&recording, datums.iter().map(|datum| datum.id));
    datums.push(itself);
    Ok(Written { datums, recording })
}

/// The record of a copy: its place, and in the role `copied` the last recording before it. It is typed, so that every
/// copy can be found.
pub fn plan_copy<N: Network + ?Sized>(
    network: &N,
    next: Id,
    now: i64,
    place: &str,
    (by, why, view): (Id, Option<Id>, Option<Id>),
) -> Result<Written, Refusal> {
    person(by)?;
    for named in [Some(by), why].into_iter().flatten() {
        if network.find(named)?.is_none_or(|datum| datum.is_dropped()) {
            return Err(Refusal::NotHeld(named));
        }
    }
    let last = network.last()?.ok_or(Refusal::NotHeld(by))?;
    let link = |role, to| Link { role, to };
    let record = Datum {
        id: next,
        body: Body::Held(Some(Content::Text(place.into()))),
        links: vec![link(v::COPIED, last.id)],
    };
    let typed = Datum {
        id: next.later(1),
        body: Body::Held(None),
        links: vec![link(v::TYPED, next), link(v::TYPE, v::COPIED)],
    };
    let view = view_to_record_in(network, view)?.view();
    written(network, vec![record, typed], now, by, why, view)
}

/// Withdraws the record of a copy that was not finished. It also names the record in the role `copied`, which nobody
/// else can write, so it is told apart from a withdrawal by a person.
pub fn plan_withdrawal<N: Network + ?Sized>(network: &N, next: Id, now: i64, record: Id) -> Result<Written, Refusal> {
    let begun = network.recording(record)?.ok_or(Refusal::NotHeld(record))?;
    let link = |role| Link { role, to: record };
    let withdrawal = Datum {
        id: next,
        body: Body::Held(None),
        links: vec![link(v::WITHDRAWS), link(v::COPIED)],
    };
    written(network, vec![withdrawal], now, begun.by, None, begun.view)
}

/// Every copy that was begun and not withdrawn by DNA, the first one first.
fn copies<N: Network + ?Sized>(network: &N) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![];
    for (_, typed) in network.attached(v::COPIED, Some(v::TYPE))? {
        let Some(record) = network.find(typed)?.and_then(|datum| datum.one(v::TYPED)) else {
            continue;
        };
        // Anyone may say that something is a copy. Only DNA writes the role.
        let is_record = network
            .find(record)?
            .is_some_and(|datum| datum.one(v::COPIED).is_some() && !datum.is_correction());
        if is_record && !found.contains(&record) && network.attached(record, Some(v::COPIED))?.is_empty() {
            found.push(record);
        }
    }
    Ok(found)
}

/// Where the content of datums may still be, after it was erased here.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Elsewhere {
    /// The records of the copies.
    pub copies: Vec<Id>,
    /// This store is itself a copy, and held the content from the start.
    pub copied_from: bool,
}

/// `own` is the first number that this store gave itself, when it is a copy.
pub fn elsewhere<N: Network + ?Sized>(network: &N, datums: &[Id], own: Option<Id>) -> Result<Elsewhere, Refusal> {
    // From when to when each was held here.
    let mut held = vec![];
    for id in datums {
        let mut gone = vec![];
        for role in [v::ERASED, v::DROPPED] {
            gone.extend(network.attached(*id, Some(role))?.into_iter().map(|(_, record)| record));
        }
        held.push((*id, gone.into_iter().min()));
    }
    let mut found = Elsewhere {
        copied_from: own.is_some_and(|own| {
            held.iter()
                .any(|(id, gone)| *id < own && gone.is_none_or(|gone| gone >= own))
        }),
        ..Default::default()
    };
    for record in copies(network)? {
        // The last record before its own first number is that of this store.
        let is_itself = own.is_some_and(|own| {
            network
                .recording(record)
                .is_ok_and(|by| by.is_some_and(|by| by.id.later(1) == own))
        });
        let held_it = |(id, gone): &(Id, Option<Id>)| *id < record && gone.is_none_or(|gone| record < gone);
        if !is_itself && held.iter().any(held_it) {
            found.copies.push(record);
        }
    }
    Ok(found)
}
