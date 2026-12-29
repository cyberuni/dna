//! Every change to a store, once and in order.
//!
//! An erasure and a drop are recorded as datums too, so every change has a recording. A point is the last one seen.

pub mod steps;

use crate::datum::{vocabulary as v, Datum, Id, Recording};

/// The point before the first change.
pub const BEGINNING: Id = Id::BEFORE_MINTED;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Captured,
    Erased,
    Dropped,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub kind: Kind,
    pub recording: Recording,
    /// What was captured, or the record of what was erased or dropped. Each is given as it is now.
    pub datums: Vec<Datum>,
}

impl Change {
    pub fn new(recording: Recording, datums: Vec<Datum>) -> Self {
        let has = |role| datums.iter().any(|datum| datum.one(role).is_some());
        let kind = match (has(v::ERASED), has(v::DROPPED)) {
            (true, _) => Kind::Erased,
            (_, true) => Kind::Dropped,
            _ => Kind::Captured,
        };
        Change {
            kind,
            recording,
            datums,
        }
    }

    /// The point that follows this change.
    pub fn point(&self) -> Id {
        self.recording.id
    }

    /// The datums that were erased or dropped.
    pub fn gone(&self) -> Vec<Id> {
        self.datums
            .iter()
            .flat_map(|datum| datum.all(v::ERASED).chain(datum.all(v::DROPPED)))
            .collect()
    }
}
