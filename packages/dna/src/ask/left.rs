//! What is left: a question without what something else is attached to, from after a datum on.

use super::{search::is_equal, Made, Network, Place, Reader, Refusal, Which};
use crate::datum::{vocabulary as v, Content, Id, Recording};

/// Leaves out a datum that something connects in this role, when that one also connects all the others.
#[derive(Clone, PartialEq)]
pub struct Condition {
    pub role: Id,
    pub others: Vec<(Option<Id>, Id)>,
    /// Look at what the datum itself connects in this role, in place of the datum.
    pub step: Option<Id>,
    /// Find only what was captured by one that the datum itself connects in this role, also when there is a step.
    pub author: Option<Id>,
    /// Count only a fact whose value this fits, as it does in a search (R1062). It goes with a datum in the role `field`.
    pub content: Option<Content>,
}

/// As `Only` below, so a part that came later is only told where it says something.
impl std::fmt::Debug for Condition {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut told = to.debug_struct("Condition");
        told.field("role", &self.role).field("others", &self.others);
        told.field("step", &self.step).field("author", &self.author);
        if let Some(content) = &self.content {
            told.field("content", content);
        }
        told.finish()
    }
}

#[derive(Clone, PartialEq, Default)]
pub struct Only {
    pub without: Vec<Condition>,
    /// Only what is of these kinds, such as what is about a thing and is no fact.
    pub which: Option<Which>,
    /// Also what connects a datum that was merged with the one that is asked about.
    pub merged_too: bool,
    /// With what was corrected, also what ran out by its own end.
    pub ended_too: bool,
    pub after: Option<Id>,
}

/// A continuation of a long list is checked against this text, also one that an earlier DNA gave. So a part that came
/// later is only told where it says something.
impl std::fmt::Debug for Only {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut told = to.debug_struct("Only");
        told.field("without", &self.without).field("after", &self.after);
        if let Some(which) = &self.which {
            told.field("which", which);
        }
        if self.merged_too {
            told.field("merged_too", &true);
        }
        if self.ended_too {
            told.field("ended_too", &true);
        }
        told.finish()
    }
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// Asks for the members of a set, or for what connects a datum, only as far as this says.
    pub fn only(mut self, only: Only) -> Result<Self, Refusal> {
        for condition in &only.without {
            let roles = condition.others.iter().filter_map(|(role, _)| *role);
            let others = condition.others.iter().map(|(_, to)| *to);
            let ways = condition.step.into_iter().chain(condition.author);
            let named = [condition.role].into_iter().chain(ways).chain(roles);
            for id in named.chain(others) {
                self.named(id)?;
            }
        }
        if let Some(after) = only.after {
            self.goes_on_after(after)?;
        }
        self.only = only;
        Ok(self)
    }

    /// Whether a condition leaves this member or match out (R294).
    pub(super) fn is_left_out(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        if let Some(which) = self.only.which {
            if !which.takes(Made::of_datum(&*self.held(id)?)) {
                return Ok(true);
            }
        }
        for condition in &self.only.without {
            // Without anybody in the named role, nothing is by the right author.
            let authors = condition.author.map(|role| self.authors(id, role)).transpose()?;
            if authors.as_ref().is_some_and(Vec::is_empty) {
                continue;
            }
            let looked_at = match condition.step {
                None => vec![id],
                Some(step) => self.held(id)?.all(step).collect(),
            };
            for id in looked_at {
                if self.meets(id, condition, authors.as_deref(), scope)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// What a datum connects in a role, with everything that is merged with one of those (R256).
    fn authors(&self, id: Id, role: Id) -> Result<Vec<Id>, Refusal> {
        let mut authors = vec![];
        for named in self.held(id)?.all(role) {
            authors.extend(self.all_merged(named)?.iter());
        }
        Ok(authors)
    }

    /// Whether something meets the condition for this datum. With `authors`, only what one of them captured counts.
    pub(super) fn meets(
        &self,
        id: Id,
        condition: &Condition,
        authors: Option<&[Id]>,
        scope: Option<Id>,
    ) -> Result<bool, Refusal> {
        let is_by = |recording: &Recording| authors.is_none_or(|authors| authors.contains(&recording.by));
        if condition.role == v::RECORDED {
            // A recording says who captured what. That holds whoever counts, and in every scope (R296).
            let recorded = self.recording(id)?.filter(|recording| recording.id <= self.cut);
            let Some(recording) = recorded.filter(is_by) else {
                return Ok(false);
            };
            let recording = self.held(recording.id)?;
            return Ok(condition.others.iter().all(|(role, to)| recording.connects(*role, *to)));
        }
        let asks_who = [(Some(v::FIELD), v::BY)];
        if condition.role == v::SUBJECT && condition.others.iter().any(|one| asks_who.contains(one)) {
            // Who recorded it is told by the recording (R1330).
            for one in self.recorders(id)? {
                if is_by(&one.recording)
                    && condition.content.is_none()
                    && condition.others.iter().all(|(role, to)| one.fact.connects(*role, *to))
                {
                    return Ok(true);
                }
            }
        }
        let named = [vec![(Some(condition.role), id)], condition.others.clone()].concat();
        let mut found = vec![];
        for by in self.network.together(&named)? {
            // The author is on the recording, which no condition can reach from what is looked at (R910).
            if authors.is_some() && !self.recording(by)?.as_ref().is_some_and(is_by) {
                continue;
            }
            if let Some(content) = &condition.content {
                if !self.held(by)?.content().is_some_and(|held| is_equal(held, content)) {
                    continue;
                }
            }
            self.whoever_matches(by, &named, false, scope, &mut found)?;
            if !found.is_empty() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The place in a set that the question begins after, for each scope, or `None` when it begins with the first.
    pub(super) fn begins_after(&self, set: Id) -> Result<Vec<Option<(Place, Id)>>, Refusal> {
        let Some(datum) = self.only.after else {
            return Ok(vec![None; self.scopes.len()]);
        };
        let memberships = self
            .network
            .together(&[(Some(v::MEMBER), datum), (Some(v::SET), set)])?;
        let mut places = vec![];
        for scope in &self.scopes {
            places.push(self.place_of(&memberships, *scope)?.map(|place| (place, datum)));
        }
        if places.iter().all(Option::is_none) {
            return Err(Refusal::NotAMember(datum));
        }
        Ok(places)
    }

    /// Where a member is listed, or else the place that its last membership gave it (R298).
    fn place_of(&self, memberships: &[Id], scope: Option<Id>) -> Result<Option<Place>, Refusal> {
        let mut listed: Option<Place> = None;
        let mut last = None;
        for id in memberships {
            if !self.is_shown(*id)? {
                continue;
            }
            if self.holds(*id, scope)? {
                let place = Place::of(&*self.held(*id)?);
                listed = Some(match listed {
                    Some(first) if first.order(&place).is_le() => first,
                    _ => place,
                });
            } else if self.in_scope(*id, scope)? {
                let at = self.at(scope)?;
                if self.span(*id, scope)?.is_some_and(|span| span.started(at)) {
                    last = last.max(Some(*id));
                }
            }
        }
        if listed.is_some() {
            return Ok(listed);
        }
        last.map(|id| Ok(Place::of(&*self.held(id)?))).transpose()
    }
}
