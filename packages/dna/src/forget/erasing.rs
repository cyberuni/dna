use super::record;
use crate::{
    ask::{Network, Refusal, Schema},
    capture::{runner, Written},
    datum::{vocabulary as v, Id, Recording},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Erasure {
    /// Some file still holds the content.
    Pending,
    Finished,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub datums: Vec<Id>,
    pub by: Id,
    pub why: Option<Id>,
    /// The instance that allows it, when that is what does.
    pub instance: Option<Id>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum EraseRefusal {
    /// This person may not erase this datum, or nobody may.
    NotAllowed(Id),
    NotHeld(Id),
    NoDatum,
    Asking(Refusal),
}

impl From<Refusal> for EraseRefusal {
    fn from(refusal: Refusal) -> Self {
        EraseRefusal::Asking(refusal)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Erased {
    /// The record of the erasure, when anything was erased.
    pub record: Option<Id>,
    pub erased: Vec<Id>,
    pub already_erased: Vec<Id>,
    pub already_dropped: Vec<Id>,
    /// Whether some file still holds content of a datum the request names.
    pub pending: bool,
}

/// Decides what a request erases, and writes its record. Refused whole when one datum may not go (R411).
pub fn plan_erasure<N: Network + ?Sized>(
    network: &N,
    next: Id,
    now: i64,
    request: &Request,
) -> Result<(Erased, Option<Written>), EraseRefusal> {
    let mut datums = request.datums.clone();
    datums.sort_unstable();
    datums.dedup();
    if datums.is_empty() {
        return Err(EraseRefusal::NoDatum);
    }
    for named in [Some(request.by), request.why].into_iter().flatten() {
        if network.find(named)?.is_none_or(|datum| datum.is_dropped()) {
            return Err(EraseRefusal::NotHeld(named));
        }
    }
    let last = network.last()?;
    let allowed = match (request.instance, &last) {
        (Some(instance), Some(last)) => Schema::read(network, instance, last.id)?
            .may_erase
            .contains(&request.by),
        (Some(instance), None) => return Err(Refusal::NotAnInstance(instance).into()),
        (None, _) => false,
    };
    let allowed = allowed || runner(network)? == Some(request.by);
    let mut planned = Erased::default();
    for id in datums {
        let datum = network.find(id)?.ok_or(EraseRefusal::NotHeld(id))?;
        let recording = network.recording(id)?.ok_or(EraseRefusal::NotAllowed(id))?;
        let written_by_dna = recording.id == id
            || [v::ERASED, v::DROPPED, v::COPIED]
                .iter()
                .any(|role| datum.one(*role).is_some());
        if written_by_dna || !(allowed || recording.by == request.by) {
            return Err(EraseRefusal::NotAllowed(id));
        }
        if datum.is_erased() {
            planned.already_erased.push(id);
        } else if datum.is_dropped() {
            planned.already_dropped.push(id);
        } else {
            planned.erased.push(id);
        }
    }
    if planned.erased.is_empty() {
        return Ok((planned, None));
    }
    let at = last.map_or(now, |last| now.max(last.at + 1));
    let recording = Recording {
        id: Id(next.0 + 1),
        at,
        by: request.by,
        from: None,
        why: request.why,
    };
    let (datums, recording) = record(v::ERASED, &planned.erased, recording);
    planned.record = Some(next);
    Ok((planned, Some(Written { datums, recording })))
}
