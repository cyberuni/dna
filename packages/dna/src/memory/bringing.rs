//! What each entry can bring into a view, worked out from all datums. The store in a file keeps it instead (D181).

use super::Memory;
use crate::{
    ask::{
        inside::{brought_by, replaced_in, rests, EntriesOf, Keys, Said},
        Refusal, Toward,
    },
    datum::Id,
};
use std::collections::{BTreeMap, HashMap};

/// By what the entries are found under, then thing, then entry: whether the entry has it there only for history.
#[derive(Debug, Default)]
pub(super) struct Held(HashMap<EntriesOf, BTreeMap<Id, BTreeMap<Id, bool>>>);

impl Held {
    fn of(memory: &Memory) -> Result<Held, Refusal> {
        let keys: HashMap<Id, Keys> = memory.datums.iter().map(|(id, datum)| (*id, Keys::of(datum))).collect();
        let mut keys_of = |id: Id| Ok(keys.get(&id).cloned());
        let (mut said, mut views, mut entries) = (HashMap::<Id, Said>::new(), vec![], vec![]);
        // What replaces something is recorded after it. A word can be replaced too. Nobody recorded it, so it is in no view.
        for (id, datum) in &memory.datums {
            let recording = memory.recordings.range(*id..).next().map(|(_, recording)| recording);
            let recording = recording.filter(|_| !id.is_vocabulary());
            let before: Vec<&Said> = replaced_in(&datum.links).filter_map(|old| said.get(&old)).collect();
            let own = recording.and_then(|recording| recording.view).map(EntriesOf::View);
            let says = Said::of(*id, &datum.links, own, &before, &mut |id| rests(id, &mut keys_of))?;
            // That a recording is in its own view is told by the recording.
            if recording.is_none_or(|recording| recording.id != *id) {
                for (view, says) in says.keys() {
                    views.push(view);
                    entries.push((*id, says));
                }
            }
            said.insert(*id, says);
        }
        let mut held = Held::default();
        let brought = brought_by(&entries, &mut keys_of)?;
        for ((view, (entry, _)), things) in views.into_iter().zip(entries).zip(brought) {
            for (thing, only_for_history) in things.into_iter().filter(|(thing, _)| !thing.is_vocabulary()) {
                let there = held.0.entry(view).or_default().entry(thing).or_default();
                there.insert(entry, only_for_history);
            }
        }
        Ok(held)
    }

    pub fn sources(&self, of: EntriesOf, thing: Id, for_history: bool, before: Id, most: usize) -> Vec<Id> {
        let entries = self.0.get(&of).and_then(|all| all.get(&thing));
        let entries = entries.into_iter().flat_map(|entries| entries.range(..before).rev());
        let entries = entries.filter(|(_, only_for_history)| for_history || !**only_for_history);
        entries.map(|(entry, _)| *entry).take(most).collect()
    }

    pub fn brought_into(&self, thing: Id, most: usize) -> Vec<EntriesOf> {
        let views = self.0.iter().filter(|(_, all)| all.contains_key(&thing));
        views.map(|(view, _)| *view).take(most).collect()
    }

    pub fn newest_in(
        &self,
        of: EntriesOf,
        for_history: bool,
        from: Id,
        way: Toward,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        let all = self.0.get(&of).into_iter().flatten();
        let all = all.filter(|(_, entries)| for_history || entries.values().any(|only_for_history| !only_for_history));
        way.part(all.map(|(id, _)| *id).collect(), Some(from), most, Id::cmp)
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
