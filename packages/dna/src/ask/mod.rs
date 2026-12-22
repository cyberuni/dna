//! Learn what holds, of any moment. Every answer is a pure function of the network and the question.

mod connect;
pub mod moment;
mod reader;
mod schema;
mod sets;
mod state;

pub use connect::{Match, Matches, Reached, Steps, Way};
pub use reader::Reader;
pub use schema::Schema;
pub use sets::{Member, Members};
pub use state::{FieldState, Reading, Standing};

use crate::datum::{Datum, Id, Recording};

/// What asking needs from a store. A store only finds datums. It never decides whether one counts.
pub trait Network {
    /// The datum, also when its content was erased or dropped. `None` means the store never held it.
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal>;
    /// Each datum that connects `to`, with the role it does so in, by datum and then by role.
    fn attached(&self, to: Id, role: Option<Id>) -> Result<Vec<(Id, Id)>, Refusal>;
    /// The recording of a datum. A recording is its own. The starting vocabulary has none.
    fn recording(&self, id: Id) -> Result<Option<Recording>, Refusal>;
    /// The newest recording, or `None` in a new store.
    fn last(&self) -> Result<Option<Recording>, Refusal>;
    /// The newest recording made at or before a time.
    fn last_until(&self, at: i64) -> Result<Option<Recording>, Refusal>;
    /// The datums with exactly this text that some datum connects as an alias.
    fn handles(&self, text: &str) -> Result<Vec<Id>, Refusal>;
}

/// Why nothing was done. Nothing in the store changed (K16).
#[derive(Clone, Debug, PartialEq)]
pub enum Refusal {
    /// The store never held this datum, or did not hold it yet at the chosen point.
    NotHeld(Id),
    Dropped(Id),
    LaterThanNow,
    /// The world time is not on the timeline the question is about.
    NotOnTimeline(Option<Id>),
    NoInstance,
    NotAnInstance(Id),
    /// The disk is full.
    Full,
    /// Part of the store is lost or unreadable.
    Damaged(String),
    /// The store itself failed.
    Trouble(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RecordedBy {
    /// Everything up to and including the capture that holds this datum.
    Datum(Id),
    /// Everything recorded at or before this time.
    Time(i64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorldTime {
    Time(i64),
    /// A point: a date, or a member of a story's timeline.
    Point(Id),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Voices {
    /// The voices the instance's schema names.
    #[default]
    Schema,
    Only(Vec<Id>),
    Every,
}

/// The instance in use and the four settings, each with its default.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub instance: Option<Id>,
    pub recorded_by: Option<RecordedBy>,
    pub world_time: Option<WorldTime>,
    /// Each scope is answered apart. `None` stands for the facts that belong to no scope.
    pub scopes: Vec<Option<Id>>,
    pub voices: Voices,
    /// The clock of the machine. It is part of the question, so the answer depends on nothing hidden.
    pub now: i64,
}

impl Settings {
    pub fn of(instance: Id, now: i64) -> Self {
        Settings {
            instance: Some(instance),
            recorded_by: None,
            world_time: None,
            scopes: vec![None],
            voices: Voices::Schema,
            now,
        }
    }
}
