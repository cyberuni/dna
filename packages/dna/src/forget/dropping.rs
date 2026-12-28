use super::record;
use crate::{
    ask::{person, Network, Reader, Refusal, Settings},
    capture::Written,
    datum::{vocabulary as v, Id, Recording},
};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub enum DropRefusal {
    /// The schema allows no field to be dropped.
    NotAllowed(Id),
    Asking(Refusal),
}

impl From<Refusal> for DropRefusal {
    fn from(refusal: Refusal) -> Self {
        DropRefusal::Asking(refusal)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Dropped {
    /// The record of the drop, when anything was dropped.
    pub record: Option<Id>,
    pub dropped: Vec<Id>,
}

/// Whether who recorded a fact also recorded a correction of it, and did not take that back (R418). So what somebody said is
/// still found when only others replaced it.
fn is_corrected_by_its_author<N: Network + ?Sized>(reader: &Reader<'_, N>, fact: Id) -> Result<bool, Refusal> {
    let author = |id: Id| Ok::<_, Refusal>(reader.recording(id)?.map(|recording| recording.by));
    let by = author(fact)?;
    for correction in reader.correctors(fact)? {
        if author(correction)? != by {
            continue;
        }
        let mut is_taken_back = false;
        for (_, back) in reader.network().attached(correction, Some(v::WITHDRAWS))? {
            is_taken_back |= author(back)? == by && reader.stands(back)?;
        }
        if !is_taken_back {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the view shows this replaced fact, and now also something that it is about: a thing, a membership or a fact. What only another view shows is not for this one
/// to take, and neither is what it has only because something was once said there (R416).
fn is_within<N: Network + ?Sized>(now: &Reader<'_, N>, past: &Reader<'_, N>, fact: Id) -> Result<bool, Refusal> {
    if !past.is_shown(fact)? {
        return Ok(false);
    }
    for about in now.held(fact)?.all(v::SUBJECT) {
        if now.is_shown(about)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Finds the replaced facts that nothing depends on, and writes the record of dropping them.
pub fn plan_drop<N: Network + ?Sized>(
    network: &N,
    next: Id,
    now: i64,
    view: Option<Id>,
    by: Id,
) -> Result<(Dropped, Option<Written>), DropRefusal> {
    let view = view.ok_or(Refusal::NoView)?;
    let reader = Reader::new(network, &Settings::of(view, now))?;
    person(by)?;
    if network.find(by)?.is_none() {
        return Err(Refusal::NotHeld(by).into());
    }
    if reader.schema().may_drop.is_empty() {
        return Err(DropRefusal::NotAllowed(view));
    }
    // Only a question for history shows what was replaced.
    let past = Reader::new(network, &Settings::of(view, now))?;
    past.for_history();
    let mut dropped = BTreeSet::new();
    for field in &reader.schema().may_drop {
        for (_, id) in network.attached(*field, Some(v::FIELD))? {
            // Replaced, and connected in no other way.
            if network.roles(id)? != [v::REPLACES]
                || network
                    .find(id)?
                    .is_none_or(|fact| fact.is_dropped() || !fact.is_fact())
            {
                continue;
            }
            if reader.is_corrected(id)? && is_within(&reader, &past, id)? && is_corrected_by_its_author(&reader, id)? {
                dropped.insert(id);
            }
        }
    }
    let mut plan = Dropped {
        record: None,
        dropped: dropped.into_iter().collect(),
    };
    if plan.dropped.is_empty() {
        return Ok((plan, None));
    }
    let at = network.last()?.map_or(now, |last| now.max(last.at + 1));
    let recording = Recording {
        id: next.later(1),
        at,
        by,
        from: None,
        why: None,
        view: Some(view),
    };
    let (datums, recording) = record(next, v::DROPPED, &plan.dropped, recording);
    plan.record = Some(next);
    Ok((plan, Some(Written { datums, recording })))
}
