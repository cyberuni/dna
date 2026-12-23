//! What is left: a question without what something else is attached to, from after a datum on.

use super::{Network, Place, Reader, Refusal};
use crate::datum::{vocabulary as v, Id};

/// Leaves out a datum that something connects in this role, when that one also connects all the others.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    pub role: Id,
    pub others: Vec<(Option<Id>, Id)>,
    /// Look at what the datum itself connects in this role, in place of the datum.
    pub step: Option<Id>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Only {
    pub without: Vec<Condition>,
    pub after: Option<Id>,
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// Asks for the members of a set, or for what connects a datum, only as far as this says.
    pub fn only(mut self, only: Only) -> Result<Self, Refusal> {
        for condition in &only.without {
            let roles = condition.others.iter().filter_map(|(role, _)| *role);
            let others = condition.others.iter().map(|(_, to)| *to);
            let named = [condition.role].into_iter().chain(condition.step).chain(roles);
            for id in named.chain(others) {
                self.named(id)?;
            }
        }
        if let Some(after) = only.after {
            self.named(after)?;
        }
        self.only = only;
        Ok(self)
    }

    /// Whether a condition leaves this member or match out (R294).
    pub(super) fn is_left_out(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        for condition in &self.only.without {
            let looked_at = match condition.step {
                None => vec![id],
                Some(step) => self.held(id)?.all(step).collect(),
            };
            for id in looked_at {
                if self.meets(id, condition, scope)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    pub(super) fn meets(&self, id: Id, condition: &Condition, scope: Option<Id>) -> Result<bool, Refusal> {
        if condition.role == v::RECORDED {
            // A recording says who captured what. That holds whoever counts, and in every scope (R296).
            let Some(recording) = self.recording(id)?.filter(|recording| recording.id <= self.cut) else {
                return Ok(false);
            };
            let recording = self.held(recording.id)?;
            return Ok(condition.others.iter().all(|(role, to)| recording.connects(*role, *to)));
        }
        let named = [vec![(Some(condition.role), id)], condition.others.clone()].concat();
        let mut found = vec![];
        for by in self.network.together(&named)? {
            self.matches_of(by, &named, false, scope, &mut found)?;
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
            if self.holds(*id, scope)? {
                let place = Place::of(&*self.held(*id)?);
                listed = Some(match listed {
                    Some(first) if first.order(&place).is_le() => first,
                    _ => place,
                });
            } else if self.counted(*id)? && self.in_scope(*id, scope)? {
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
