use super::record;
use crate::{
    ask::{Network, Reader, Refusal, Settings},
    capture::{instances, runner, Written},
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
    instance: Option<Id>,
    by: Id,
) -> Result<(Dropped, Option<Written>), DropRefusal> {
    let instance = instance.ok_or(Refusal::NoInstance)?;
    let reader = Reader::new(network, &Settings::of(instance, now))?;
    if runner(network)? != Some(by) {
        return Err(DropRefusal::NotTheRunner);
    }
    if reader.schema().may_drop.is_empty() {
        return Err(DropRefusal::NotAllowed(instance));
    }
    // One instance must not drop what still holds for another (R418).
    let every: Vec<Reader<'_, N>> = instances(network)?
        .into_iter()
        .map(|instance| Reader::new(network, &Settings::of(instance, now)))
        .collect::<Result<_, _>>()?;
    let mut dropped = BTreeSet::new();
    for field in &reader.schema().may_drop {
        for (_, id) in network.attached(*field, Some(v::FIELD))? {
            let attached = network.attached(id, None)?;
            let replaced = attached.iter().any(|(role, _)| *role == v::REPLACES);
            let free = attached
                .iter()
                .all(|(role, _)| *role == v::REPLACES || *role == v::RECORDED);
            if !replaced
                || !free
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
        id: Id(next.0 + 1),
        at,
        by,
        from: None,
        why: None,
    };
    let (datums, recording) = record(v::DROPPED, &plan.dropped, recording);
    plan.record = Some(next);
    Ok((plan, Some(Written { datums, recording })))
}
