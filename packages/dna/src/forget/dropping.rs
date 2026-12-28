use super::record;
use crate::{
    ask::{person, Network, Reader, Refusal, Settings},
    capture::{as_it_reads, runner, views, Written},
    datum::{vocabulary as v, Id, Recording},
};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub enum DropRefusal {
    /// Only the person who runs the store may.
    NotTheRunner,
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
    if runner(network)? != Some(by) {
        return Err(DropRefusal::NotTheRunner);
    }
    if reader.schema().may_drop.is_empty() {
        return Err(DropRefusal::NotAllowed(view));
    }
    // One view must not drop what still holds for another (R418).
    let every: Vec<Reader<'_, N>> = views(network)?
        .into_iter()
        .map(|view| as_it_reads(network, view, now))
        // Nothing holds in one that includes nobody.
        .filter(|reader| {
            reader
                .as_ref()
                .map_or(true, |reader| !reader.schema().includes.is_empty())
        })
        .collect::<Result<_, _>>()?;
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
            let mut corrected = true;
            for reader in &every {
                corrected = corrected && reader.is_corrected(id)?;
            }
            if corrected {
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
