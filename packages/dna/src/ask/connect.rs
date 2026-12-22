//! What connects a datum, and what lies several steps away.

use super::{Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Id, Link};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub datum: Id,
    /// The role in which it connects each datum the question named, in the same order.
    pub roles: Vec<Id>,
    pub corrected: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Matches {
    pub scope: Option<Id>,
    pub matches: Vec<Match>,
    /// A fact that was dropped would have been among them.
    pub history_dropped: bool,
}

/// One way for two datums to be joined (K22). A step goes in either direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// One of the two connects the other in this role.
    Role(Id),
    /// A fact of this field joins its thing and its value.
    Field(Id),
    /// A third datum connects both, in these two roles.
    Pair(Id, Id),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reached {
    pub datum: Id,
    /// A shortest way, from the first datum to this one, with every datum on it.
    pub way: Vec<Id>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Steps {
    pub scope: Option<Id>,
    pub reached: Vec<Reached>,
    /// More could be reached than was asked for.
    pub more: bool,
    /// A fact that was dropped would have been on the way.
    pub history_dropped: bool,
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// Every datum that connects all the named ones, each in the role given, or in any.
    pub fn connecting(&self, named: &[(Option<Id>, Id)], corrected_too: bool) -> Result<Vec<Matches>, Refusal> {
        for (role, to) in named {
            self.named(*to)?;
            role.map(|role| self.named(role)).transpose()?;
        }
        self.scopes
            .iter()
            .map(|scope| self.connecting_in(named, corrected_too, *scope))
            .collect()
    }

    fn connecting_in(
        &self,
        named: &[(Option<Id>, Id)],
        corrected_too: bool,
        scope: Option<Id>,
    ) -> Result<Matches, Refusal> {
        let mut found = Matches {
            scope,
            matches: vec![],
            history_dropped: false,
        };
        let Some(((role, to), others)) = named.split_first() else {
            return Ok(found);
        };
        for id in self.network.together(named)? {
            if !self.counted(id)? {
                continue;
            }
            let corrected = self.is_corrected(id)?;
            if (corrected && !corrected_too) || !self.is_about(id, scope)? {
                continue;
            }
            let datum = self.held(id)?;
            let fitting = |(role, to): &(Option<Id>, Id)| {
                let fits = |link: &&Link| link.to == *to && role.is_none_or(|role| role == link.role);
                datum.links.iter().find(fits).map(|link| link.role)
            };
            let Some(others) = others.iter().map(fitting).collect::<Option<Vec<Id>>>() else {
                continue;
            };
            if !corrected && !self.holds_in_time(id, scope)? {
                continue;
            }
            if datum.is_dropped() {
                found.history_dropped = true;
                continue;
            }
            // It may connect the first of them in more than one role. Each is a match.
            let fits = |link: &&Link| link.to == *to && role.is_none_or(|role| role == link.role);
            let roles: BTreeSet<Id> = datum.links.iter().filter(fits).map(|link| link.role).collect();
            found.matches.extend(roles.into_iter().map(|role| Match {
                datum: id,
                roles: [vec![role], others.clone()].concat(),
                corrected,
            }));
        }
        Ok(found)
    }

    /// Everything within some steps, the nearest first. `steps: None` goes as far as the network does.
    pub fn follow(&self, from: Id, ways: &[Way], steps: Option<usize>, most: usize) -> Result<Vec<Steps>, Refusal> {
        self.named(from)?;
        self.scopes
            .iter()
            .map(|scope| self.follow_in(from, ways, steps, most, *scope))
            .collect()
    }

    fn follow_in(
        &self,
        from: Id,
        ways: &[Way],
        steps: Option<usize>,
        most: usize,
        scope: Option<Id>,
    ) -> Result<Steps, Refusal> {
        let mut came_from: HashMap<Id, (Id, Option<Id>)> = HashMap::new();
        let mut passes: HashMap<Id, bool> = HashMap::new();
        let mut seen = HashSet::from([from]);
        let mut history_dropped = false;
        let (mut near, mut reached, mut taken) = (vec![from], vec![], 0);
        while !near.is_empty() && steps.is_none_or(|steps| taken < steps) && reached.len() <= most {
            let mut next = BTreeMap::new();
            for id in &near {
                for (through, to) in self.joined(*id, ways)? {
                    if seen.contains(&to) || next.contains_key(&to) {
                        continue;
                    }
                    let mut pass = true;
                    for id in through.into_iter().chain([to]) {
                        pass = pass
                            && match passes.get(&id) {
                                Some(pass) => *pass,
                                None => {
                                    let mut pass = self.holds(id, scope)?;
                                    if pass && self.held(id)?.is_dropped() {
                                        history_dropped = true;
                                        pass = false;
                                    }
                                    passes.insert(id, pass);
                                    pass
                                }
                            };
                    }
                    if pass {
                        next.insert(to, (*id, through));
                    }
                }
            }
            near = next.keys().copied().collect();
            seen.extend(&near);
            reached.extend(&near);
            came_from.extend(next);
            taken += 1;
        }
        let more = reached.len() > most;
        reached.truncate(most);
        let way = |datum: Id| {
            let (mut way, mut at) = (vec![datum], datum);
            while let Some((before, through)) = came_from.get(&at) {
                way.extend(through);
                way.push(*before);
                at = *before;
            }
            way.reverse();
            way
        };
        let reached = reached
            .into_iter()
            .map(|datum| Reached { datum, way: way(datum) })
            .collect();
        Ok(Steps {
            scope,
            reached,
            more,
            history_dropped,
        })
    }

    /// Each datum one step away, with the datum between the two when there is one.
    fn joined(&self, id: Id, ways: &[Way]) -> Result<Vec<(Option<Id>, Id)>, Refusal> {
        let mut found = vec![];
        for way in ways {
            match way {
                Way::Role(role) => {
                    found.extend(self.held(id)?.all(*role).map(|to| (None, to)));
                    found.extend(self.attached(id, *role)?.into_iter().map(|to| (None, to)));
                }
                Way::Field(field) => {
                    for (here, there) in [(v::SUBJECT, v::VALUE), (v::VALUE, v::SUBJECT)] {
                        for fact in self.facts(id, here, *field)? {
                            found.extend(self.held(fact)?.all(there).map(|to| (Some(fact), to)));
                        }
                    }
                }
                Way::Pair(one, other) => {
                    let both = [(one, other), (other, one)];
                    for (here, there) in both.into_iter().take(if one == other { 1 } else { 2 }) {
                        for between in self.attached(id, *here)? {
                            found.extend(self.held(between)?.all(*there).map(|to| (Some(between), to)));
                        }
                    }
                }
            }
        }
        Ok(found)
    }
}
