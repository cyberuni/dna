//! What an instance says of itself. Each part is a datum attached to the instance.

use super::{
    reader::{attached, correctors},
    Network, Refusal,
};
use crate::datum::{vocabulary as v, Datum, Id};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Schema {
    pub voices: HashSet<Id>,
    rules: HashMap<Id, HashSet<Id>>,
    edits: HashMap<Id, HashSet<Id>>,
    pub may_drop: HashSet<Id>,
    pub may_erase: HashSet<Id>,
}

/// The rule of a field for which the schema names none that can be used (R216). A message mentions several people,
/// and waits for them, each by a fact of its own. So none of these ends another or disagrees with it (D119, D120).
fn default_rule(field: Id) -> Id {
    match field {
        v::MENTIONS | v::AWAITS => v::EVERY,
        _ => v::CURRENT,
    }
}

impl Schema {
    /// The schema as recorded up to `cut`. A change has effect only when its author was a voice when it was
    /// recorded, so nobody can admit themselves (R18).
    pub fn read<N: Network + ?Sized>(network: &N, instance: Id, cut: Id) -> Result<Schema, Refusal> {
        let set_up = match network.recording(instance)? {
            Some(recording) if recording.id <= cut => recording.id,
            Some(_) => {
                let is_one = Schema::read(network, instance, Id::AFTER_ALL).is_ok();
                let refusal = if is_one {
                    Refusal::NotYetAnInstance
                } else {
                    Refusal::NotAnInstance
                };
                return Err(refusal(instance));
            }
            None => return Err(Refusal::NotAnInstance(instance)),
        };
        let mut parts: BTreeMap<Id, Datum> = BTreeMap::new();
        for (_, id) in network.attached(instance, Some(v::INSTANCE))? {
            parts.extend(network.find(id)?.map(|datum| (id, datum)));
        }
        // A correction may itself be corrected, so gather until nothing new is found.
        let mut corrections: HashMap<Id, Vec<Id>> = HashMap::new();
        let mut open: Vec<Id> = parts.keys().copied().collect();
        while let Some(id) = open.pop() {
            let found = correctors(|to, role| attached(network, to, role), id)?;
            for by in &found {
                if !parts.contains_key(by) {
                    parts.extend(network.find(*by)?.map(|datum| (*by, datum)));
                    open.push(*by);
                }
            }
            corrections.insert(id, found);
        }
        let mut captures: BTreeMap<Id, (Id, Vec<Id>)> = BTreeMap::new();
        for id in parts.keys().filter(|id| **id <= cut) {
            if let Some(recording) = network.recording(*id)? {
                captures
                    .entry(recording.id)
                    .or_insert((recording.by, vec![]))
                    .1
                    .push(*id);
            }
        }
        let mut in_effect: HashSet<Id> = HashSet::new();
        let mut schema = Schema::default();
        for (recording, (by, ids)) in captures {
            if recording == set_up || schema.voices.contains(&by) {
                in_effect.extend(ids);
                schema = Schema::of(instance, &parts, &corrections, &in_effect);
            }
        }
        if in_effect.is_empty() {
            return Err(Refusal::NotAnInstance(instance));
        }
        Ok(schema)
    }

    fn of(
        instance: Id,
        parts: &BTreeMap<Id, Datum>,
        corrections: &HashMap<Id, Vec<Id>>,
        in_effect: &HashSet<Id>,
    ) -> Self {
        let mut corrected: HashMap<Id, bool> = HashMap::new();
        // Corrections are always newer than what they correct, so newest first settles each one once.
        for id in parts.keys().rev() {
            let is = corrections[id]
                .iter()
                .any(|by| in_effect.contains(by) && !corrected.get(by).copied().unwrap_or(false));
            corrected.insert(*id, is);
        }
        let mut schema = Schema::default();
        for (id, part) in parts {
            if !in_effect.contains(id) || corrected[id] || part.one(v::INSTANCE) != Some(instance) {
                continue;
            }
            schema.voices.extend(part.all(v::VOICE));
            schema.may_drop.extend(part.all(v::MAY_DROP));
            schema.may_erase.extend(part.all(v::MAY_ERASE));
            for field in part.all(v::READS) {
                schema.rules.entry(field).or_default().extend(part.all(v::BY_RULE));
            }
            for field in part.all(v::FIELD) {
                schema.edits.entry(field).or_default().extend(part.all(v::EDITS_AS));
            }
        }
        schema
    }

    /// The rule a field is read by, and whether the schema gave one that could not be used (R220).
    pub fn rule(&self, field: Id) -> (Id, bool) {
        match self
            .rules
            .get(&field)
            .map(|rules| rules.iter().copied().collect::<Vec<_>>())
            .as_deref()
        {
            None | Some([]) => (default_rule(field), false),
            Some([rule @ (v::CURRENT | v::EVERY | v::SUM)]) => (*rule, false),
            Some(_) => (default_rule(field), true),
        }
    }

    /// What an ordinary edit of a field means, when the schema says one thing.
    pub fn edit_means(&self, field: Id) -> Option<Id> {
        let meanings = self.edits.get(&field)?;
        meanings.iter().copied().next().filter(|_| meanings.len() == 1)
    }
}
