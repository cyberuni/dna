//! The members of a set by list, and the datums a handle leads to.

use super::{Network, Place, Reader, Refusal, Toward};
use crate::datum::{vocabulary as v, Id};
use std::{cmp::Ordering, collections::HashSet};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    pub datum: Id,
    pub membership: Id,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Members {
    pub scope: Option<Id>,
    pub members: Vec<Member>,
}

/// Some members, each with the place that the next part goes on from.
#[derive(Clone, Debug, PartialEq)]
pub struct MembersPart {
    pub scope: Option<Id>,
    pub members: Vec<(Place, Member)>,
    pub more: bool,
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// The members of a set, in order, once for each scope the question names.
    pub fn members(&self, set: Id) -> Result<Vec<Members>, Refusal> {
        self.named(set)?;
        let memberships = self.attached(set, v::SET)?;
        self.scopes
            .iter()
            .map(|scope| {
                let mut holding = vec![];
                for id in &memberships {
                    if self.holds(*id, *scope)? {
                        holding.push(*id);
                    }
                }
                Ok(Members {
                    scope: *scope,
                    members: self.in_order(holding)?,
                })
            })
            .collect()
    }

    /// A part of the members of a set in one scope, beginning after a member that was given before.
    pub fn members_part(
        &self,
        set: Id,
        scope: Option<Id>,
        after: Option<(Place, Id)>,
        way: Toward,
        most: usize,
    ) -> Result<MembersPart, Refusal> {
        self.named(set)?;
        // The place where the last part ended may hold more members, so reading begins just before it.
        let mut from = after.map(|(place, _)| place);
        let mut waiting = match after {
            Some((place, last)) if self.network.find(place.membership)?.is_some() => {
                let here = self.members_at(set, place, scope, way)?;
                let passed = here.iter().position(|(_, member)| member.datum == last);
                here.into_iter().skip(passed.map_or(0, |passed| passed + 1)).collect()
            }
            _ => vec![],
        };
        let mut members = vec![];
        loop {
            for one in waiting.drain(..) {
                if members.len() == most {
                    return Ok(MembersPart {
                        scope,
                        members,
                        more: true,
                    });
                }
                members.push(one);
            }
            // One more than is missing shows whether there is more.
            let places = self
                .network
                .placed(set, from, way, (most - members.len() + 1).max(16))?;
            let Some(last) = places.last() else {
                return Ok(MembersPart {
                    scope,
                    members,
                    more: false,
                });
            };
            from = Some(*last);
            for place in &places {
                waiting.extend(self.members_at(set, *place, scope, way)?);
            }
        }
    }

    /// The members that one membership gives, without those that an earlier one gives already.
    fn members_at(
        &self,
        set: Id,
        place: Place,
        scope: Option<Id>,
        way: Toward,
    ) -> Result<Vec<(Place, Member)>, Refusal> {
        let membership = place.membership;
        if !self.holds(membership, scope)? {
            return Ok(vec![]);
        }
        let mut found: Vec<(Place, Member)> = vec![];
        for datum in self.held(membership)?.all(v::MEMBER) {
            let mut first = !found.iter().any(|(_, member)| member.datum == datum);
            if first {
                for other in self
                    .network
                    .together(&[(Some(v::MEMBER), datum), (Some(v::SET), set)])?
                {
                    if other != membership && self.holds(other, scope)? {
                        first &= place.order(&Place::of(&*self.held(other)?)) == Ordering::Less;
                    }
                }
            }
            if first {
                found.push((place, Member { datum, membership }));
            }
        }
        if way == Toward::Start {
            found.reverse();
        }
        Ok(found)
    }

    /// By position, lowest first. Those with no number for a position come last. Ties are in recorded order.
    pub(super) fn in_order(&self, memberships: Vec<Id>) -> Result<Vec<Member>, Refusal> {
        let mut places = vec![];
        for membership in memberships {
            places.push(Place::of(&*self.held(membership)?));
        }
        places.sort_by(Place::order);
        let (mut seen, mut members) = (HashSet::new(), vec![]);
        for Place { membership, .. } in places {
            for datum in self.held(membership)?.all(v::MEMBER) {
                if seen.insert(datum) {
                    members.push(Member { datum, membership });
                }
            }
        }
        Ok(members)
    }

    /// Every datum that a handle, such as `cyberuni/dna#12`, leads to.
    pub fn by_handle(&self, handle: &str) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        for handle in self.network.handles(handle)? {
            for alias in self.attached(handle, v::ALIAS)? {
                if self.stands(alias)? && self.holds_in_time(alias, None)? {
                    found.extend(self.held(alias)?.all(v::OF));
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        Ok(found)
    }
}
