//! What is removed as a whole, and what goes along with it, because it only tells of it (K60, R1140 to R1151).

use super::{newest::is_only_an_alias, Made, Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Datum, Id};
use std::collections::HashSet;

/// How many removals are read at first. A store may have to sort all of them for each part, so each part is larger.
const AT_ONCE: usize = 256;

/// A removal that is in effect, with what it takes away.
#[derive(Clone, Debug, PartialEq)]
pub struct Removal {
    pub removal: Id,
    pub removes: Vec<Id>,
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// The time by which a thing is there or not. A time of a story says nothing of the dates, so it is the end.
    pub(super) fn at_date(&self) -> Result<i64, Refusal> {
        match self.at(None) {
            Err(Refusal::NotOnTimeline { .. }) => Ok(i64::MAX),
            at => at,
        }
    }

    pub(super) fn removals_by_date(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        self.removed_by(id, None, self.at_date()?)
    }

    /// The removals in effect of a datum that is for itself, such as a thing or a note. A fact, a membership and an alias
    /// have none here, since what they tell of says when they hold (R1032).
    pub fn thing_removed_by(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        if self.without.contains(&id) {
            return Ok(vec![id]);
        }
        // Asked of everything that an answer has, and mostly nothing ever removed it.
        if id.is_vocabulary() || !self.has_role(id, v::REMOVES)? && self.held(id)?.one(v::REPLACES).is_none() {
            return Ok(vec![]);
        }
        match Made::of_datum(&*self.held(id)?) {
            Made::Other => self.removals_by_date(id),
            _ => Ok(vec![]),
        }
    }

    /// Whether it is removed, and all that it was merged with too.
    pub fn is_away(&self, id: Id) -> Result<bool, Refusal> {
        if self.thing_removed_by(id)?.is_empty() {
            return Ok(false);
        }
        if let Some(judge) = self.judge_of(id)? {
            return judge.is_away(id);
        }
        let merged = self.all_merged(id)?;
        if let Some(known) = self.away.borrow().get(&merged[0]) {
            return Ok(*known);
        }
        let mut is_away = true;
        for one in merged.iter() {
            is_away = is_away && !self.thing_removed_by(*one)?.is_empty();
        }
        self.away.borrow_mut().insert(merged[0], is_away);
        Ok(is_away)
    }

    /// The datum that stands for one that was merged: itself, or, when it is removed and others are not, the first of
    /// those. `None` when all are removed.
    pub(super) fn there_for(&self, id: Id) -> Result<Option<Id>, Refusal> {
        if self.thing_removed_by(id)?.is_empty() {
            return Ok(Some(id));
        }
        let mut there = None;
        for one in self.all_merged(id)?.iter() {
            if self.thing_removed_by(*one)?.is_empty() {
                there = Some(there.map_or(*one, |there: Id| there.min(*one)));
            }
        }
        Ok(there)
    }

    /// Whether a datum is removed, or only tells of what is, in an answer to a question that names some datums. What the
    /// question names is not taken for removed (R1142).
    pub fn is_gone_along(&self, id: Id, named: &[Id]) -> Result<bool, Refusal> {
        let datum = self.held(id)?;
        if Made::of_datum(&datum) == Made::Membership && !self.is_there_for_all(datum.all(v::SET), named)? {
            return Ok(true);
        }
        if self.is_text_of_removed(id, named)? {
            return Ok(true);
        }
        self.tells_only_of_removed(&datum, named)
    }

    /// Whether some of these is not removed, or there are none.
    fn is_there_for_all(&self, sets: impl Iterator<Item = Id>, named: &[Id]) -> Result<bool, Refusal> {
        let mut is_none = true;
        for set in sets {
            is_none = false;
            if !self.is_away_unless(set, named)? {
                return Ok(true);
            }
        }
        Ok(is_none)
    }

    /// Whether it is away, but not for what a question names, or what was merged with that.
    fn is_away_unless(&self, id: Id, named: &[Id]) -> Result<bool, Refusal> {
        if !self.is_away(id)? {
            return Ok(false);
        }
        let merged = self.all_merged(id)?;
        Ok(!merged.iter().any(|one| named.contains(one)))
    }

    /// Remarks on remarks can be a long chain, so nothing here calls itself.
    fn tells_only_of_removed(&self, first: &Datum, named: &[Id]) -> Result<bool, Refusal> {
        let Some(mut open) = tells_of(first) else {
            return Ok(!named.contains(&first.id) && self.is_away(first.id)?);
        };
        let mut seen = HashSet::from([first.id]);
        let mut is_of_removed = false;
        while let Some(id) = open.pop() {
            if !seen.insert(id) {
                continue;
            }
            if named.contains(&id) {
                return Ok(false);
            }
            match tells_of(&*self.held(id)?) {
                Some(more) => open.extend(more),
                None if self.is_away_unless(id, named)? => is_of_removed = true,
                None => return Ok(false),
            }
        }
        Ok(is_of_removed)
    }

    /// All with which a datum goes when one is removed: what it tells of in the end, and each membership on the way there,
    /// with its sets (R1141, derive#R1191). Remarks on remarks can be a long chain, so nothing here calls itself.
    pub fn goes_with(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        let (mut open, mut seen, mut found) = (vec![id], HashSet::from([id]), vec![]);
        while let Some(one) = open.pop() {
            let datum = self.held(one)?;
            let Some(more) = tells_of(&datum) else {
                found.push(one);
                continue;
            };
            if Made::of_datum(&datum) == Made::Membership {
                found.push(one);
                found.extend(datum.all(v::SET));
            }
            open.extend(more.into_iter().filter(|one| seen.insert(*one)));
        }
        found.sort_unstable();
        found.dedup();
        Ok(found)
    }

    /// Whether a text is only an alias, and only of what is removed, and nothing is said of it.
    fn is_text_of_removed(&self, id: Id, named: &[Id]) -> Result<bool, Refusal> {
        if !self.has_role(id, v::ALIAS)? || named.contains(&id) {
            return Ok(false);
        }
        let mut is_of_removed = false;
        for connection in self.attached(id, v::ALIAS)? {
            // An alias that is not shown keeps its text too.
            if !self.stands(connection)? {
                continue;
            }
            for of in self.held(connection)?.all(v::OF) {
                if !self.is_away_unless(of, named)? {
                    return Ok(false);
                }
                is_of_removed = true;
            }
        }
        if !is_of_removed || !is_only_an_alias(self.network, &*self.held(id)?)? {
            return Ok(false);
        }
        for scope in &self.scopes {
            match self.is_spoken_of(id, *scope, false) {
                Err(Refusal::NotOnTimeline { .. }) => {}
                is_spoken_of => {
                    if is_spoken_of? {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }

    /// Whether nothing of what a removal took away is there: for a thing as a whole, and for anything else where it holds.
    pub fn is_taken_away(&self, id: Id) -> Result<bool, Refusal> {
        Ok(match Made::of_datum(&*self.held(id)?) {
            Made::Other => self.is_away(id)?,
            _ => !self.what_ended(id)?.0.is_empty(),
        })
    }

    /// Everything that removes a datum now, whatever it is.
    pub fn removals(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        match Made::of_datum(&*self.held(id)?) {
            Made::Other => self.thing_removed_by(id),
            _ => Ok(self.what_ended(id)?.0),
        }
    }

    /// What a removal takes away in the end: when it removes a removal, what that one removed.
    pub fn removes_in_the_end(&self, removal: Id) -> Result<Vec<Id>, Refusal> {
        let (mut open, mut seen, mut found) = (vec![removal], HashSet::from([removal]), vec![]);
        while let Some(id) = open.pop() {
            // A correction of a removal that names nothing takes over what that one removed.
            let says = self.taken(id)?.removes.unwrap_or(id);
            for one in self.held(says)?.all(v::REMOVES) {
                if seen.insert(one) {
                    match self.held(one)?.is_removal() {
                        true => open.push(one),
                        false => found.push(one),
                    }
                }
            }
        }
        found.sort_unstable();
        Ok(found)
    }

    /// The removals in effect, the one recorded last first, beginning before one (R1150).
    pub fn removed(&self, before: Option<Id>, most: usize) -> Result<Vec<Removal>, Refusal> {
        self.for_history();
        let (mut found, mut before, mut at_once) = (vec![], before, AT_ONCE);
        loop {
            let part = self.network.removals(before, at_once)?;
            at_once = at_once.saturating_mul(8);
            let Some(last) = part.last() else { return Ok(found) };
            before = Some(*last);
            for removal in part {
                // The record of an erasure removes too, and nobody can bring that back.
                if !self.is_given(removal)? || !self.stands(removal)? || self.held(removal)?.one(v::ERASED).is_some() {
                    continue;
                }
                let mut removes = vec![];
                for one in self.held(removal)?.all(v::REMOVES) {
                    if !self.held(one)?.is_removal() && self.removals(one)?.contains(&removal) {
                        removes.push(one);
                    }
                }
                if !removes.is_empty() {
                    if found.len() == most {
                        return Ok(found);
                    }
                    found.push(Removal { removal, removes });
                }
            }
        }
    }
}

/// The roles in which a datum names what it only tells of, as `tells_of` has them.
pub const TELLS_OF: [Id; 4] = [v::SUBJECT, v::MEMBER, v::OF, v::TYPED];

/// What a datum that only says something of others tells of, or `None` when it says something by itself.
pub(super) fn tells_of(datum: &Datum) -> Option<Vec<Id>> {
    let of: Vec<Id> = match Made::of_datum(datum) {
        Made::Fact => datum.all(v::SUBJECT).collect(),
        Made::Membership => datum.all(v::MEMBER).collect(),
        Made::Held => datum.all(v::OF).chain(datum.all(v::TYPED)).collect(),
        Made::Other => return None,
    };
    Some(of)
}
