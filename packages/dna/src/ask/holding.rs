//! The datums that say some words, the one recorded last first.

use super::{Reader, Reading, Refusal, Toward, Words};
use crate::datum::{vocabulary as v, Content, Id};
use std::collections::BTreeSet;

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

/// A datum that a match leads to (R1005).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lead {
    pub datum: Id,
    /// The aliases of the datum that hold the words, ordered by their text.
    pub aliases: Vec<String>,
    /// This is the one match that lists the datum. The others are of the same datum.
    pub listed: bool,
}

/// The aliases of a datum that hold some words, each with its text datum.
type Holding = Vec<(String, Id)>;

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

    /// The datums that a match that is not corrected leads to, so that a datum is listed once however many of its
    /// aliases and names hold the words (R1005). `None` when the match stands for itself and nothing is to be added.
    pub fn leads(&self, words: &Words, id: Id, scope: Option<Id>) -> Result<Option<Vec<Lead>>, Refusal> {
        let held = self.held(id)?;
        let subjects: Vec<Id> = held.all(v::SUBJECT).collect();
        let is_name = held.all(v::FIELD).any(|field| field == v::NAME) && subjects.len() == 1;
        let roles = self.network.roles(id)?;
        // A text that is connected as an alias and as nothing else, and connects nothing, only holds that text.
        let only_alias = held.links.is_empty() && roles == [v::ALIAS];
        let datums = match (only_alias, is_name) {
            (true, _) => {
                let mut all = BTreeSet::new();
                for connection in self.attached(id, v::ALIAS)? {
                    if self.stands(connection)? && self.holds_in_time(connection, None)? {
                        all.extend(self.held(connection)?.all(v::OF));
                    }
                }
                all.into_iter().collect()
            }
            (false, true) => subjects,
            (false, false) => vec![id],
        };
        let mut leads = vec![];
        for datum in datums {
            let (aliases, listed) = self.lead(words, datum, scope)?;
            leads.push(Lead {
                datum,
                aliases: aliases.iter().map(|(said, _)| said.clone()).collect(),
                // A match is never lost: where nothing else stands for the datum, this one lists it.
                listed: listed.is_none_or(|one| one == id),
            });
        }
        // A match that stands for itself and has no alias to show is left as it is.
        let plain = !only_alias && leads.iter().all(|one| one.aliases.is_empty() && one.listed);
        Ok((!plain).then_some(leads))
    }

    /// The aliases of a datum that hold the words, each with its text datum, and the one match that lists the datum:
    /// the datum itself when it is a match, else the one recorded last of those texts and of its names that hold the
    /// words.
    fn lead(&self, words: &Words, datum: Id, scope: Option<Id>) -> Result<(Holding, Option<Id>), Refusal> {
        let holds = |id: Id| -> Result<bool, Refusal> {
            let says = |content: Option<&Content>| matches!(content, Some(Content::Text(text)) if words.held_by(text));
            Ok(says(self.held(id)?.content()) && self.says(id, None, false, scope)? == Some(false))
        };
        let mut aliases: Holding = self
            .aliased(None, Some(datum), false)?
            .into_iter()
            .filter(|one| one.of == datum && words.held_by(&one.alias))
            .map(|one| (one.alias, one.text))
            .collect();
        aliases.dedup_by(|a, b| a.0 == b.0);
        if holds(datum)? {
            return Ok((aliases, Some(datum)));
        }
        let mut matches = vec![];
        for (_, text) in &aliases {
            if holds(*text)? {
                matches.push(*text);
            }
        }
        if let Reading::Facts(facts) = self.field_in(datum, v::NAME, scope)?.reading {
            for fact in facts {
                let id = fact.fact.id;
                if holds(id)? {
                    matches.push(id);
                }
            }
        }
        Ok((aliases, matches.into_iter().max()))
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
