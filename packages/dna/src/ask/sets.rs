//! The members of a set by list, and the datums a handle leads to.

use super::{Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Content, Id};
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

    /// By position, lowest first. Those with no number for a position come last. Ties are in recorded order.
    pub(super) fn in_order(&self, mut memberships: Vec<Id>) -> Result<Vec<Member>, Refusal> {
        memberships.sort_unstable();
        let mut placed = vec![];
        for membership in memberships {
            let datum = self.held(membership)?;
            let position = match datum.content() {
                Some(Content::Whole(number)) => Some(*number as f64),
                Some(Content::Fraction(number)) if !number.is_nan() => Some(*number),
                _ => None,
            };
            placed.extend(
                datum
                    .all(v::MEMBER)
                    .map(|datum| (position, Member { datum, membership })),
            );
        }
        placed.sort_by(|(a, _), (b, _)| match (a, b) {
            (Some(a), Some(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        });
        let mut seen = HashSet::new();
        Ok(placed
            .into_iter()
            .map(|(_, member)| member)
            .filter(|member| seen.insert(member.datum))
            .collect())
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
