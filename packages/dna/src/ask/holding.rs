//! The datums that say some words, the one recorded last first.

use super::{Reader, Refusal, Toward, Words};
use crate::datum::{Content, Id};

/// The most datums that hold every word and are no match, after which one part of one scope ends.
const LOOKED_AT: usize = 10_000;
/// The most datums that are first taken from the store. A store may gather all that hold the words each time it is asked,
/// so a part that needs more takes all it may look at, at once.
const AT_ONCE: usize = 1000;

/// A datum that a store proposes for some words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proposed {
    pub datum: Id,
    /// Who recorded it, where the store has that at hand.
    pub by: Option<Id>,
    /// The store knows that its text holds the words, so nobody has to look.
    pub certain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    pub datum: Id,
    pub corrected: bool,
}

/// Some of the matches in one scope.
#[derive(Clone, Debug, PartialEq)]
pub struct SaidPart {
    pub scope: Option<Id>,
    pub matches: Vec<Said>,
    /// Where the next part goes on, when there may be more.
    pub next: Option<Id>,
    /// A fact that was dropped would have been a match, had it held the words.
    pub history_dropped: bool,
}

impl<N: super::Network + ?Sized> Reader<'_, N> {
    /// A part of the datums whose text holds all the words, beginning after one that a part before ended with. `from`
    /// says from which end they are given: `End` from the newest, and `Start` from the oldest.
    pub fn holding_part(
        &self,
        words: &Words,
        corrected_too: bool,
        scope: Option<Id>,
        after: Option<Id>,
        from: Toward,
        most: usize,
    ) -> Result<SaidPart, Refusal> {
        let mut part = SaidPart {
            scope,
            matches: vec![],
            next: None,
            history_dropped: self.would_have_held(corrected_too, scope)?,
        };
        let newest_first = from == Toward::End;
        let way = if newest_first { Toward::Start } else { Toward::End };
        // What was recorded later is not looked at.
        let past = self.cut.later(1);
        let mut last = match newest_first {
            true => Some(after.map_or(past, |after| after.min(past))),
            false => after,
        };
        let (mut taken, mut others) = (last, 0);
        // Room for some that are no match, so that most parts need one asking.
        let mut at_once = most.saturating_mul(2).saturating_add(1).clamp(16, AT_ONCE);
        loop {
            let proposed = self.network.holding(words, taken, way, at_once)?;
            let is_end = proposed.len() < at_once;
            taken = proposed.last().map(|one| one.datum).or(taken);
            let mut proposed = proposed.into_iter().peekable();
            while let Some(Proposed { datum: id, by, certain }) = proposed.next() {
                if id > self.cut {
                    return Ok(part);
                }
                // The store only proposes. What a datum says is looked at here.
                // What does not hold them is not kept, because there can be any number of it.
                let holds = certain
                    || self.network.find(id)?.is_some_and(
                        |datum| matches!(datum.content(), Some(Content::Text(text)) if words.held_by(text)),
                    );
                if holds {
                    // Whatever follows a part that is full only shows that there is more.
                    let is_full = part.matches.len() == most;
                    match self.says(id, by, corrected_too, scope)? {
                        Some(_) if is_full => {
                            part.next = last;
                            return Ok(part);
                        }
                        Some(corrected) => part.matches.push(Said { datum: id, corrected }),
                        None => others += 1,
                    }
                    if others == LOOKED_AT {
                        let left = match proposed.peek() {
                            Some(left) => Some(*left),
                            None if is_end => None,
                            None => self.network.holding(words, Some(id), way, 1)?.first().copied(),
                        };
                        part.next = left.filter(|left| left.datum <= self.cut).map(|_| id);
                        return Ok(part);
                    }
                }
                last = Some(id);
            }
            if is_end {
                return Ok(part);
            }
            // A part that the first datums did not fill may have to pass over many.
            at_once = LOOKED_AT + 1;
        }
    }

    /// Whether a datum is a match, as far as its words go, and then whether it is corrected.
    fn says(&self, id: Id, by: Option<Id>, corrected_too: bool, scope: Option<Id>) -> Result<Option<bool>, Refusal> {
        if !self.counted_by(id, by)? {
            return Ok(None);
        }
        let corrected = self.is_corrected(id)?;
        if (corrected && !corrected_too) || !self.is_about(id, scope)? {
            return Ok(None);
        }
        if !corrected && !self.holds_in_time(id, scope)? {
            return Ok(None);
        }
        Ok(Some(corrected))
    }

    /// Whether some dropped fact would be a match if it held the words. DNA no longer has its words.
    fn would_have_held(&self, corrected_too: bool, scope: Option<Id>) -> Result<bool, Refusal> {
        let mut after = None;
        loop {
            let ids = self.network.dropped(after, AT_ONCE)?;
            for id in &ids {
                if *id <= self.cut && self.says(*id, None, corrected_too, scope)?.is_some() {
                    return Ok(true);
                }
            }
            if ids.len() < AT_ONCE || ids.last().is_some_and(|last| *last > self.cut) {
                return Ok(false);
            }
            after = ids.last().copied();
        }
    }
}
