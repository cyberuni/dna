//! A store in memory: the plainest thing that satisfies the ports. The SQLite store must agree with it.

use crate::{
    ask::{Network, Refusal},
    capture::{prepare, Capture, CaptureRefusal, Written},
    datum::{vocabulary as v, Body, Content, Datum, Id, Recording, FIRST_MINTED},
};
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Memory {
    datums: BTreeMap<Id, Datum>,
    recordings: BTreeMap<Id, Recording>,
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
        }
    }
}

impl Memory {
    pub fn capture(&mut self, capture: &Capture, now: i64) -> Result<Written, CaptureRefusal> {
        let next = self
            .recordings
            .last_key_value()
            .map_or(Id(FIRST_MINTED), |(last, _)| Id(last.0 + 1));
        let written = prepare(self, next, now, capture)?;
        self.datums
            .extend(written.datums.iter().map(|datum| (datum.id, datum.clone())));
        self.recordings
            .insert(written.recording.id, written.recording.clone());
        Ok(written)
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
                if !found.contains(&(link.role, datum.id)) {
                    found.push((link.role, datum.id));
                }
            }
        }
        Ok(found)
    }

    /// A recording comes right after the datums it records.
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

    fn last(&self) -> Result<Option<Recording>, Refusal> {
        Ok(self
            .recordings
            .last_key_value()
            .map(|(_, recording)| recording.clone()))
    }

    fn last_until(&self, at: i64) -> Result<Option<Recording>, Refusal> {
        Ok(self
            .recordings
            .values()
            .rev()
            .find(|recording| recording.at <= at)
            .cloned())
    }

    fn handles(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        let says =
            |datum: &&Datum| matches!(datum.content(), Some(Content::Text(said)) if said == text);
        let mut found = vec![];
        for datum in self.datums.values().filter(says) {
            if !self.attached(datum.id, Some(v::ALIAS))?.is_empty() {
                found.push(datum.id);
            }
        }
        Ok(found)
    }
}
