//! Which of the kept answers a change has reached. Nothing is marked: each source is read as it was when the answer
//! was worked out and as it is now, and the two are compared (D93).

mod given;
mod judge;
mod place;
mod reach;
mod source;

pub use judge::{Judge, Report};
pub use place::{in_its_place, Gone, Place};
pub use reach::{kept, kept_in, Derived, Wanted};
pub use source::{is_kept, sources_of};

use crate::{
    ask::Refusal,
    datum::{vocabulary as v, Content, Datum, Id},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum State {
    Fresh,
    Unknown,
    Stale,
}

/// What a source does to the answers that rest on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cause {
    Corrected,
    /// It gives something else.
    Changed,
    Erased,
    InDoubt,
    /// It is, or gives, a kept answer that is stale or unknown itself.
    Derived(State),
    CannotTell(Why),
}

/// Why DNA cannot tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Why {
    /// The question does not count its author.
    NotCounted,
    /// Nothing is recorded of it.
    NothingKnown,
    /// It names a part that nothing uses.
    UnusedPart,
    /// It is about another store.
    AnotherStore,
    /// The fact had ended before the answer was captured, and the answer does not say when it was read.
    EndedBefore,
    /// It does not say clearly when it was read, or for which point in the world.
    UnclearMoment,
    HistoryDropped,
}

impl Cause {
    pub fn makes(self) -> State {
        match self {
            Cause::Derived(state) => state,
            Cause::CannotTell(_) => State::Unknown,
            _ => State::Stale,
        }
    }
}

/// One source that makes an answer stale or unknown.
#[derive(Clone, Debug, PartialEq)]
pub struct Reason {
    pub source: Id,
    pub cause: Cause,
    /// What it gave only when it was read.
    pub was: Vec<Id>,
    /// What it gives only now.
    pub now: Vec<Id>,
    /// Each total that it gave and does not give now, or the reverse.
    pub totals: Vec<OtherTotal>,
}

/// The total of a field that is read as a sum, at two moments. `None` stands for no fact, or for one without a number.
#[derive(Clone, Debug, PartialEq)]
pub struct OtherTotal {
    pub thing: Id,
    pub scope: Option<Id>,
    pub field: Id,
    pub was: Option<Content>,
    pub now: Option<Content>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FreshRefusal {
    /// It names nothing that it was derived from.
    NotDerived(Id),
    Asking(Refusal),
}

impl From<Refusal> for FreshRefusal {
    fn from(refusal: Refusal) -> Self {
        FreshRefusal::Asking(refusal)
    }
}

/// Whether a source stands for what holds for another datum (K39). Aliases and merges use the role `of` too.
fn is_reading(datum: &Datum) -> bool {
    datum.one(v::OF).is_some() && datum.one(v::ALIAS).is_none() && datum.one(v::DUPLICATE).is_none()
}
