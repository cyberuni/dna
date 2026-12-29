//! What is passed over: what somebody recorded and what was taken back as if it had never been said (R1344). What follows it
//! follows what it followed or replaced, in its place.

use super::{Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Id};
use std::{collections::HashSet, rc::Rc};

impl<N: Network + ?Sized> Reader<'_, N> {
    /// Whether a removal that counts, and that is neither corrected nor removed itself, also withdraws it. A withdrawal that
    /// is no removal has nothing passed over, as in DNA 0.1.0.
    pub(crate) fn is_passed_over(&self, id: Id) -> Result<bool, Refusal> {
        if !self.can_be_passed_over(id)? {
            return Ok(false);
        }
        if let Some(known) = self.passed_over.borrow().get(&id) {
            return Ok(*known);
        }
        // One removal can name a hundred thousand datums, so what it names is not gone through.
        let removals = self.attached(id, v::REMOVES)?;
        let mut is_so = false;
        for by in self.attached(id, v::WITHDRAWS)? {
            is_so = is_so || removals.contains(&by) && self.stands(by)? && self.removals_by_date(by)?.is_empty();
        }
        self.passed_over.borrow_mut().insert(id, is_so);
        Ok(is_so)
    }

    /// Whether anything ever withdrew and removed it. Of nearly every datum this is all that is asked.
    fn can_be_passed_over(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.has_role(id, v::WITHDRAWS)? && self.has_role(id, v::REMOVES)?)
    }

    /// Whether what replaced it can be passed over, so that what follows that one follows this.
    pub(super) fn may_be_followed_over(&self, id: Id) -> Result<bool, Refusal> {
        for by in self.attached(id, v::REPLACES)? {
            if self.can_be_passed_over(by)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Those that followed or replaced this datum and are passed over.
    pub(super) fn passed_over_at(&self, id: Id) -> Result<Rc<Vec<Id>>, Refusal> {
        if let Some(known) = self.passed_over_at.borrow().get(&id) {
            return Ok(known.clone());
        }
        let mut found = vec![];
        for by in self.attached(id, v::REPLACES)? {
            if self.is_passed_over(by)? {
                found.push(by);
            }
        }
        // What replaced a follower follows the same, unless it says itself what it follows. A fact can be corrected any number
        // of times, so each of these is looked at once.
        let mut open = self.attached(id, v::FOLLOWS)?;
        let mut seen: HashSet<Id> = open.iter().copied().collect();
        while let Some(one) = open.pop() {
            if self.is_passed_over(one)? && self.taken(one)?.follows.contains(&id) {
                found.push(one);
            }
            open.extend(
                self.attached(one, v::REPLACES)?
                    .into_iter()
                    .filter(|by| seen.insert(*by)),
            );
        }
        let found = Rc::new(found);
        self.passed_over_at.borrow_mut().insert(id, found.clone());
        Ok(found)
    }

    /// These, and in the place of each that is passed over also what it followed or replaced, and so on, each once.
    pub(super) fn with_passed_over(&self, ids: &[Id]) -> Result<Vec<Id>, Refusal> {
        let mut all: Vec<Id> = vec![];
        let mut seen = HashSet::new();
        all.extend(ids.iter().filter(|id| seen.insert(**id)));
        let mut next = 0;
        while let Some(&one) = all.get(next) {
            next += 1;
            if self.is_passed_over(one)? {
                let replaced: Vec<Id> = self.held(one)?.all(v::REPLACES).collect();
                let taken = self.taken(one)?;
                let before = replaced.iter().chain(taken.follows.iter()).copied();
                all.extend(before.filter(|id| seen.insert(*id)));
            }
        }
        Ok(all)
    }
}
