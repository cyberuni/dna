//! What a store offers to every way into DNA. Each adapter provides it.

use crate::{
    ask::{Network, Refusal, Toward},
    capture::{Capture, CaptureRefusal, Written},
    check::Checked,
    datum::Id,
    follow::Change,
    forget::{DropRefusal, Dropped, EraseRefusal, Erased, Erasure, Request},
};

pub trait Store: Network {
    /// The random names that are the first part of identities, each with the first number it goes with. A copy keeps
    /// the names of the store it was made from, and gives a name of its own to what it records itself (D70).
    fn marks(&self) -> Result<Vec<(Id, String)>, Refusal>;

    /// Each capture is all or none. When this returns, what it accepted is held for good.
    fn capture_all(&mut self, captures: &[Capture], now: i64) -> Vec<Result<Written, CaptureRefusal>>;

    /// Asks several things of one unchanging state. A store that others write to is also quicker so, when there are many.
    fn at_one_state(&self, ask: &mut dyn FnMut()) -> Result<(), Refusal> {
        ask();
        Ok(())
    }

    fn capture(&mut self, capture: &Capture, now: i64) -> Result<Written, CaptureRefusal> {
        self.capture_all(std::slice::from_ref(capture), now).remove(0)
    }

    /// The changes after a point, oldest first.
    fn changes(&self, after: Id, most: usize) -> Result<Vec<Change>, Refusal>;
    /// The changes before a point, or the newest ones, the latest first.
    fn changes_before(&self, before: Option<Id>, most: usize) -> Result<Vec<Change>, Refusal>;

    /// The changes recorded after one identity and before another, whether or not these are points, from the end that the
    /// direction begins at.
    fn changes_between(&self, after: Id, before: Id, way: Toward, most: usize) -> Result<Vec<Change>, Refusal>;

    fn erase(&mut self, request: &Request, now: i64) -> Result<Erased, EraseRefusal>;
    fn erasure(&self, id: Id) -> Result<Option<Erasure>, Refusal>;
    /// Tries again to finish what is pending. Returns whether anything still is.
    fn finish_erasing(&mut self) -> Result<bool, Refusal>;

    /// Makes ready to find by their words some more of the datums that were captured before the store kept anything for
    /// that, at most `most` of them. Returns whether any are left.
    fn prepare_words(&mut self, most: usize) -> Result<bool, Refusal>;

    /// Looks at everything the store holds, and says what is wrong with it. It changes nothing.
    fn check(&self) -> Result<Checked, Refusal>;

    fn drop_replaced(&mut self, view: Option<Id>, by: Id, now: i64) -> Result<Dropped, DropRefusal>;
}
