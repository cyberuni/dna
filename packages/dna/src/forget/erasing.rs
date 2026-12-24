use super::record;
use crate::{
    ask::{person, Network, Refusal, Schema, Toward},
    capture::{runner, Written},
    datum::{vocabulary as v, Datum, Id, Recording},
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
    /// Each fact about these datums in one of these fields goes too, in every version.
    pub fields: Vec<Id>,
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
    /// What connects a named datum and still holds content, the earliest first, at most `MOST_LEFT`.
    pub left: Vec<Left>,
    /// Whether there may be more than `left` names.
    pub more_left: bool,
}

impl Erased {
    /// Every datum the request named, also through a field.
    pub fn named(&self) -> impl Iterator<Item = Id> + '_ {
        let all = [&self.erased, &self.already_erased, &self.already_dropped];
        all.into_iter().flatten().copied()
    }
}

/// A datum that stays, connects one that was erased, and still holds content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Left {
    pub id: Id,
    pub role: Id,
    pub field: Option<Id>,
}

const MOST_LEFT: usize = 100;
/// How many attached datums are looked at. A thing can have millions, and the only writer waits meanwhile.
const MOST_LOOKED_AT: usize = 10_000;
const AT_ONCE: usize = 500;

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
    person(request.by)?;
    for named in [Some(request.by), request.why]
        .into_iter()
        .flatten()
        .chain(request.fields.iter().copied())
    {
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
    // A fact that this person may not erase stays, and is named as left. Refusing would let anyone keep a person from
    // erasing their own words (R431).
    let mut facts = vec![];
    for datum in &datums {
        for field in &request.fields {
            for id in network.together(&[(Some(v::SUBJECT), *datum), (Some(v::FIELD), *field)])? {
                if let Some(fact) = network.find(id)? {
                    if may_erase(network, request.by, allowed, &fact)? {
                        facts.push(id);
                    }
                }
            }
        }
    }
    datums.extend(facts);
    datums.sort_unstable();
    datums.dedup();
    let mut planned = Erased::default();
    for id in datums {
        let datum = network.find(id)?.ok_or(EraseRefusal::NotHeld(id))?;
        if !may_erase(network, request.by, allowed, &datum)? {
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
    find_left(network, &mut planned)?;
    if planned.erased.is_empty() {
        return Ok((planned, None));
    }
    let at = last.map_or(now, |last| now.max(last.at + 1));
    let recording = Recording {
        id: next.later(1),
        at,
        by: request.by,
        from: None,
        why: request.why,
    };
    let (datums, recording) = record(next, v::ERASED, &planned.erased, recording);
    planned.record = Some(next);
    Ok((planned, Some(Written { datums, recording })))
}

fn may_erase<N: Network + ?Sized>(network: &N, by: Id, allowed: bool, datum: &Datum) -> Result<bool, Refusal> {
    let Some(recording) = network.recording(datum.id)? else {
        return Ok(false);
    };
    let by_dna = [v::ERASED, v::DROPPED, v::COPIED];
    let written_by_dna = recording.id == datum.id || by_dna.iter().any(|role| datum.one(*role).is_some());
    Ok(!written_by_dna && (allowed || recording.by == by))
}

/// A fact with a value tells something without content of its own.
fn readable(datum: &Datum) -> bool {
    datum.content().is_some() || (datum.one(v::VALUE).is_some() && !datum.is_erased() && !datum.is_dropped())
}

/// Finds what stays readable beside what is erased, so that nobody takes the whole for gone (R432).
fn find_left<N: Network + ?Sized>(network: &N, planned: &mut Erased) -> Result<(), Refusal> {
    let mut named: Vec<Id> = planned.named().collect();
    named.sort_unstable();
    let mut left: Vec<Left> = vec![];
    let mut looked_at = 0;
    'named: for to in &named {
        let mut after = None;
        loop {
            let part = network.together_part(&[(None, *to)], after, Toward::End, AT_ONCE)?;
            for id in &part {
                if looked_at == MOST_LOOKED_AT || left.len() > MOST_LEFT {
                    planned.more_left = true;
                    break 'named;
                }
                looked_at += 1;
                if named.binary_search(id).is_ok() || left.iter().any(|one| one.id == *id) {
                    continue;
                }
                let Some(datum) = network.find(*id)?.filter(readable) else {
                    continue;
                };
                let by_dna = [v::RECORDED, v::ERASED, v::DROPPED, v::COPIED, v::SET];
                if by_dna.iter().any(|role| datum.one(*role).is_some()) {
                    continue;
                }
                let role = datum.links.iter().find(|link| link.to == *to).map(|link| link.role);
                left.extend(role.map(|role| Left {
                    id: *id,
                    role,
                    field: datum.one(v::FIELD),
                }));
            }
            if part.len() < AT_ONCE {
                break;
            }
            after = part.last().copied();
        }
    }
    left.sort_unstable_by_key(|one| one.id);
    if left.len() > MOST_LEFT {
        left.truncate(MOST_LEFT);
        planned.more_left = true;
    }
    planned.left = left;
    Ok(())
}
