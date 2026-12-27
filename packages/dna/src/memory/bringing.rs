//! What each entry can bring into a view, and what is on each list, worked out from all datums. It goes from each entry of a
//! view on to what took its place, where the store in a file goes back from a replacement. So the two can be compared.

use super::Memory;
use crate::{
    ask::{
        inside::{about, Keys},
        Holder, Refusal,
    },
    datum::{vocabulary as v, Id},
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// By holder, then datum, then entry: whether the entry has it there only for history.
#[derive(Debug, Default)]
pub(super) struct Held {
    all: HashMap<Holder, BTreeMap<Id, BTreeMap<Id, bool>>>,
    /// What names something in a key role.
    sayings: HashSet<Id>,
}

impl Held {
    fn of(memory: &Memory) -> Result<Held, Refusal> {
        let mut held = Held::default();
        let keys: HashMap<Id, Keys> = memory.datums.iter().map(|(id, datum)| (*id, Keys::of(datum))).collect();
        held.sayings = keys
            .iter()
            .filter(|(_, keys)| keys.is_saying())
            .map(|(id, _)| *id)
            .collect();
        let mut replaced_by: HashMap<Id, Vec<Id>> = HashMap::new();
        for datum in memory.datums.values() {
            for old in datum.all(v::REPLACES) {
                replaced_by.entry(old).or_default().push(datum.id);
            }
            for list in datum.all(v::SET) {
                for member in datum.all(v::MEMBER) {
                    held.add(Holder::List(list), member, datum.id, false);
                }
            }
        }
        let mut first = Id::FIRST_MINTED;
        for recording in memory.recordings.values() {
            let entries = first.until(recording.id);
            first = recording.id.later(1);
            let Some(view) = recording.view else { continue };
            for entry in entries {
                let (mut open, mut seen) = (vec![(entry, entry)], HashSet::new());
                while let Some((one, said)) = open.pop() {
                    if !seen.insert((one, said)) {
                        continue;
                    }
                    let mut keys_of = |id: Id| Ok(keys.get(&id).cloned());
                    let always = about(said, false, &mut keys_of)?;
                    for thing in about(said, true, &mut keys_of)? {
                        held.add(Holder::View(view), thing, one, !always.contains(&thing));
                    }
                    for by in replaced_by.get(&one).into_iter().flatten() {
                        open.push((*by, if keys[by].is_own() { *by } else { said }));
                    }
                }
            }
        }
        Ok(held)
    }

    fn add(&mut self, holder: Holder, datum: Id, entry: Id, only_for_history: bool) {
        if !datum.is_vocabulary() {
            let entries = self.all.entry(holder).or_default().entry(datum).or_default();
            *entries.entry(entry).or_insert(true) &= only_for_history;
        }
    }

    pub fn sources(&self, holder: Holder, datum: Id, for_history: bool, before: Id, most: usize) -> Vec<Id> {
        let entries = self.all.get(&holder).and_then(|all| all.get(&datum));
        let entries = entries.into_iter().flat_map(|entries| entries.range(..before).rev());
        let entries = entries.filter(|(_, only_for_history)| for_history || !**only_for_history);
        entries.map(|(entry, _)| *entry).take(most).collect()
    }

    pub fn brought_into(&self, thing: Id, most: usize) -> Vec<Id> {
        let views = self.all.iter().filter_map(|(holder, all)| match holder {
            Holder::View(view) if all.contains_key(&thing) => Some(*view),
            _ => None,
        });
        views.take(most).collect()
    }

    pub fn newest_in(&self, holder: Holder, for_history: bool, before: Id, most: usize) -> Vec<Id> {
        let all = self.all.get(&holder);
        let all = all.into_iter().flat_map(|all| all.range(..before).rev());
        let all = all.filter(|(_, entries)| for_history || entries.values().any(|only_for_history| !only_for_history));
        let things = all.map(|(id, _)| *id).filter(|id| !self.sayings.contains(id));
        things.take(most).collect()
    }

    pub fn sayings_on(&self, list: Id) -> Vec<Id> {
        let all = self.all.get(&Holder::List(list)).into_iter().flatten();
        let sayings = all.filter(|(member, _)| self.sayings.contains(member));
        let memberships: BTreeSet<Id> = sayings.flat_map(|(_, entries)| entries.keys().copied()).collect();
        memberships.into_iter().collect()
    }
}

impl Memory {
    pub(super) fn held<T>(&self, ask: impl FnOnce(&Held) -> T) -> Result<T, Refusal> {
        if self.held.borrow().is_none() {
            let held = Held::of(self)?;
            self.held.replace(Some(held));
        }
        let held = self.held.borrow();
        Ok(ask(held.as_ref().unwrap_or(&Held::default())))
    }
}
