//! A store in memory: the plainest thing that satisfies the ports. The SQLite store must agree with it.

mod bringing;

use crate::ask::{
    fields::fields_in,
    inside::EntriesOf,
    newest::{is_for_itself, listed_apart},
    search::is_equal,
    words::caseless,
    Made,
};
use crate::{
    ask::{Network, Proposed, Refusal, Toward, Words},
    capture::{prepare, Capture, CaptureRefusal, Written},
    check::Checked,
    datum::{vocabulary as v, Body, Content, Datum, Id, Recording},
    follow::{Change, BEGINNING},
    forget::{plan_drop, plan_erasure, DropRefusal, Dropped, EraseRefusal, Erased, Erasure, Request, TOLD_BY_LINK},
    store::Store,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

#[derive(Debug)]
pub struct Memory {
    datums: BTreeMap<Id, Datum>,
    recordings: BTreeMap<Id, Recording>,
    /// What can be in each view, worked out from all datums when it is asked for, until the next one is written.
    held: RefCell<Option<bringing::Held>>,
}

impl Default for Memory {
    fn default() -> Self {
        let datum = |(id, name): &(Id, &str)| {
            (
                *id,
                Datum {
                    id: *id,
                    body: Body::Held(Some((*name).into())),
                    links: vec![],
                },
            )
        };
        Memory {
            datums: v::ALL.iter().map(datum).collect(),
            recordings: BTreeMap::new(),
            held: RefCell::default(),
        }
    }
}

impl Memory {
    fn next(&self) -> Id {
        self.recordings
            .last_key_value()
            .map_or(Id::FIRST_MINTED, |(last, _)| last.later(1))
    }

    fn write(&mut self, written: &Written) {
        self.held.take();
        self.datums
            .extend(written.datums.iter().map(|datum| (datum.id, datum.clone())));
        self.recordings.insert(written.recording.id, written.recording.clone());
    }

    fn empty(&mut self, ids: &[Id], left: Body) {
        for id in ids {
            if let Some(datum) = self.datums.get_mut(id) {
                datum.body = left.clone();
            }
        }
    }
}

impl Store for Memory {
    fn marks(&self) -> Result<Vec<(Id, String)>, Refusal> {
        Ok(vec![(Id::FIRST_MINTED, "memory".into())])
    }

    fn capture_all(&mut self, captures: &[Capture], now: i64) -> Vec<Result<Written, CaptureRefusal>> {
        let mut results = vec![];
        for capture in captures {
            let written = prepare(self, self.next(), now, capture);
            if let Ok(written) = &written {
                self.write(written);
            }
            results.push(written);
        }
        results
    }

    fn changes(&self, after: Id, most: usize) -> Result<Vec<Change>, Refusal> {
        if after != BEGINNING && !self.recordings.contains_key(&after) {
            return Err(Refusal::NotHeld(after));
        }
        self.changes_between(after, Id::AFTER_ALL, Toward::End, most)
    }

    fn changes_before(&self, before: Option<Id>, most: usize) -> Result<Vec<Change>, Refusal> {
        if let Some(before) = before.filter(|before| *before != BEGINNING && !self.recordings.contains_key(before)) {
            return Err(Refusal::NotHeld(before));
        }
        self.changes_between(BEGINNING, before.unwrap_or(Id::AFTER_ALL), Toward::Start, most)
    }

    fn changes_between(&self, after: Id, before: Id, way: Toward, most: usize) -> Result<Vec<Change>, Refusal> {
        let mut first = BEGINNING.later(1);
        let mut changes = vec![];
        for recording in self.recordings.values() {
            if recording.id > after && recording.id < before {
                let datums = self.datums.range(first..recording.id);
                changes.push(Change::new(
                    recording.clone(),
                    datums.map(|(_, datum)| datum.clone()).collect(),
                ));
            }
            first = recording.id.later(1);
        }
        if way == Toward::Start {
            changes.reverse();
        }
        changes.truncate(most);
        Ok(changes)
    }

    fn erase(&mut self, request: &Request, now: i64) -> Result<Erased, EraseRefusal> {
        let (erased, written) = plan_erasure(self, self.next(), now, request)?;
        self.empty(&erased.to_empty(), Body::Erased);
        for id in erased.to_empty() {
            if let Some(datum) = self.datums.get_mut(&id) {
                datum.links.retain(|link| link.role != TOLD_BY_LINK);
            }
        }
        written.iter().for_each(|written| self.write(written));
        Ok(erased)
    }

    fn erasure(&self, id: Id) -> Result<Option<Erasure>, Refusal> {
        Ok(self
            .datums
            .get(&id)
            .filter(|datum| datum.is_erased())
            .map(|_| Erasure::Finished))
    }

    fn finish_erasing(&mut self) -> Result<bool, Refusal> {
        Ok(false)
    }

    /// Nothing is kept beside the datums here.
    fn prepare_words(&mut self, _most: usize) -> Result<bool, Refusal> {
        Ok(false)
    }

    fn check(&self) -> Result<Checked, Refusal> {
        let mut checked = Checked {
            datums: self.datums.range(Id::FIRST_MINTED..).count() as u64 - self.recordings.len() as u64,
            ..Checked::default()
        };
        for datum in self.datums.values() {
            for to in datum.links.iter().flat_map(|link| [link.role, link.to]) {
                if !self.datums.contains_key(&to) {
                    checked.note("{} connects {}, which is not in the store", &[datum.id, to]);
                }
            }
        }
        Ok(checked)
    }

    fn drop_replaced(&mut self, view: Option<Id>, by: Id, now: i64) -> Result<Dropped, DropRefusal> {
        let (dropped, written) = plan_drop(self, self.next(), now, view, by)?;
        self.empty(&dropped.dropped, Body::Dropped);
        written.iter().for_each(|written| self.write(written));
        Ok(dropped)
    }
}

impl Network for Memory {
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal> {
        Ok(self.datums.get(&id).cloned())
    }

    fn attached(&self, to: Id, role: Option<Id>) -> Result<Vec<(Id, Id)>, Refusal> {
        let mut found = vec![];
        for datum in self.datums.values() {
            for link in datum
                .links
                .iter()
                .filter(|link| link.to == to && role.is_none_or(|role| role == link.role))
            {
                found.push((link.role, datum.id));
            }
        }
        found.sort_by_key(|(role, id)| (*id, *role));
        found.dedup();
        Ok(found)
    }

    fn derivations(&self, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        let derived = self
            .datums
            .values()
            .filter(|datum| datum.one(v::DERIVED_FROM).is_some());
        way.part(derived.map(|datum| datum.id).collect(), after, most, Id::cmp)
    }

    fn removals(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        let removals = self.datums.values().filter(|datum| datum.is_removal());
        Toward::Start.part(removals.map(|datum| datum.id).collect(), before, most, Id::cmp)
    }

    /// A recording comes right after the datums it records.
    fn sets(&self) -> Result<Vec<Id>, Refusal> {
        let sets: BTreeSet<Id> = self.datums.values().flat_map(|datum| datum.all(v::SET)).collect();
        Ok(sets.into_iter().collect())
    }

    fn newest_memberships(&self, after: Option<(Id, Id)>, most: usize) -> Result<Vec<(Id, Id)>, Refusal> {
        let mut newest: BTreeMap<Id, Id> = BTreeMap::new();
        for datum in self.datums.values().filter(|datum| datum.one(v::MEMBER).is_some()) {
            newest.extend(datum.all(v::SET).map(|set| (set, datum.id)));
        }
        let said = |id: Id| {
            self.datums
                .values()
                .any(|fact| fact.connects(Some(v::SUBJECT), id) && fact.connects(Some(v::FIELD), v::TEXT))
        };
        let saying: BTreeSet<Id> = self
            .datums
            .values()
            .filter(|datum| datum.all(v::MEMBER).any(said))
            .flat_map(|datum| datum.all(v::SET))
            .collect();
        newest.retain(|set, _| saying.contains(set));
        let mut newest: Vec<(Id, Id)> = newest.into_iter().map(|(set, membership)| (membership, set)).collect();
        newest.sort_unstable();
        newest.reverse();
        let newest = newest.into_iter().filter(|one| after.is_none_or(|after| *one < after));
        Ok(newest.take(most).collect())
    }

    fn recording(&self, id: Id) -> Result<Option<Recording>, Refusal> {
        if id.is_vocabulary() {
            return Ok(None);
        }
        Ok(self
            .recordings
            .range(id..)
            .next()
            .map(|(_, recording)| recording.clone()))
    }

    fn recordings_by(&self, by: &[Id], before: Option<Id>, most: usize) -> Result<Vec<(Recording, Id)>, Refusal> {
        let earlier = self.recordings.range(..before.unwrap_or(Id::AFTER_ALL)).rev();
        let found = earlier.filter(|(_, recording)| by.contains(&recording.by)).take(most);
        let first = |id: Id| {
            let before = self.recordings.range(..id).next_back();
            before.map_or(Id::FIRST_MINTED, |(last, _)| last.later(1))
        };
        Ok(found.map(|(id, recording)| (recording.clone(), first(*id))).collect())
    }

    fn last(&self) -> Result<Option<Recording>, Refusal> {
        Ok(self.recordings.last_key_value().map(|(_, recording)| recording.clone()))
    }

    fn last_until(&self, at: i64) -> Result<Option<Recording>, Refusal> {
        Ok(self
            .recordings
            .values()
            .rev()
            .find(|recording| recording.at <= at)
            .cloned())
    }

    fn all_aliases(&self) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        for id in self.datums.keys() {
            if !self.attached(*id, Some(v::ALIAS))?.is_empty() {
                found.push(*id);
            }
        }
        Ok(found)
    }

    fn aliases(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        let says = |datum: &&Datum| matches!(datum.content(), Some(Content::Text(said)) if said == text);
        let mut found = vec![];
        for datum in self.datums.values().filter(says) {
            if !self.attached(datum.id, Some(v::ALIAS))?.is_empty() {
                found.push(datum.id);
            }
        }
        Ok(found)
    }

    fn aliases_in_any_case(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        let asked = caseless(text);
        let mut found = vec![];
        for datum in self.datums.values() {
            let says = matches!(datum.content(), Some(Content::Text(said)) if caseless(said) == asked);
            if says && !self.attached(datum.id, Some(v::ALIAS))?.is_empty() {
                found.push(datum.id);
            }
        }
        Ok(found)
    }

    fn saying_in_any_case(&self, field: Id, text: &str) -> Result<Vec<Id>, Refusal> {
        let asked = caseless(text);
        let mut found = vec![];
        for (_, id) in self.attached(field, Some(v::FIELD))? {
            let says = |datum: Datum| matches!(datum.content(), Some(Content::Text(said)) if caseless(said) == asked);
            if self.find(id)?.is_some_and(says) {
                found.push(id);
            }
        }
        Ok(found)
    }

    /// Looks at every text.
    fn holding(&self, words: &Words, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Proposed>, Refusal> {
        let says = |datum: &&Datum| {
            !datum.id.is_vocabulary()
                && !self.recordings.contains_key(&datum.id)
                && matches!(datum.content(), Some(Content::Text(said)) if words.held_by(said))
        };
        let found = self.datums.values().filter(says).map(|datum| datum.id).collect();
        let proposed = |datum| Proposed { datum, certain: false };
        Ok(way
            .part(found, after, most, Id::cmp)?
            .into_iter()
            .map(proposed)
            .collect())
    }

    fn amounting(&self, number: &Content, before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        let earlier = self.datums.range(..before).rev();
        let fits = earlier.filter(|(_, one)| {
            Made::of_datum(one) != Made::Membership && one.content().is_some_and(|held| is_equal(held, number))
        });
        Ok(fits.map(|(id, _)| *id).take(most).collect())
    }

    fn newest_for_themselves(&self, from: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        let minted = self.datums.range(Id::FIRST_MINTED..);
        let all = minted.filter(|(_, datum)| is_for_itself(datum)).map(|(id, _)| *id);
        way.part(all.collect(), from, most, Id::cmp)
    }

    fn fields(&self) -> Result<Vec<Id>, Refusal> {
        let mut all = BTreeSet::new();
        for datum in self.datums.values() {
            all.extend(fields_in(datum, |id| Ok(self.datums.get(&id).cloned()))?);
        }
        Ok(all.into_iter().collect())
    }

    fn newest_apart(&self, from: Id, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        let all: BTreeSet<Id> = self.datums.values().flat_map(listed_apart).collect();
        way.part(all.into_iter().collect(), Some(from), most, Id::cmp)
    }

    fn sources(
        &self,
        of: EntriesOf,
        thing: Id,
        for_history: bool,
        before: Id,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        self.held(|held| held.sources(of, thing, for_history, before, most))
    }

    fn brought_into(&self, thing: Id, most: usize) -> Result<Vec<EntriesOf>, Refusal> {
        self.held(|held| held.brought_into(thing, most))
    }

    fn newest_in(
        &self,
        of: EntriesOf,
        for_history: bool,
        from: Id,
        way: Toward,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        self.held(|held| held.newest_in(of, for_history, from, way, most))?
    }

    fn dropped(&self, after: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        let later = self
            .datums
            .values()
            .filter(|datum| datum.is_dropped() && after.is_none_or(|after| datum.id > after));
        Ok(later.map(|datum| datum.id).take(most).collect())
    }
}
