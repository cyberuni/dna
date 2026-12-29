//! What connects a datum, and what lies several steps away.

use super::{Network, Reader, Refusal, Toward};
use crate::datum::{vocabulary as v, Id, Link};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub datum: Id,
    /// For each datum the question named, in the same order, every role in which it connects that one, as they were captured.
    pub roles: Vec<Vec<Id>>,
    pub corrected: bool,
    /// What removed it (R1032). Only a question for what was corrected too gives such a datum.
    pub removed_by: Vec<Id>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Matches {
    pub scope: Option<Id>,
    pub matches: Vec<Match>,
    /// A fact that was dropped would have been among them.
    pub history_dropped: bool,
}

/// Some of the matches in recorded order. A datum that connects in several roles is one match.
#[derive(Clone, Debug, PartialEq)]
pub struct MatchesPart {
    pub scope: Option<Id>,
    pub matches: Vec<Match>,
    pub more: bool,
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
        self.all_named(named)?;
        self.scopes
            .iter()
            .map(|scope| self.connecting_in(named, corrected_too, *scope))
            .collect()
    }

    /// Refuses a question about datums or roles of which one is not held.
    pub fn all_named(&self, named: &[(Option<Id>, Id)]) -> Result<(), Refusal> {
        for (role, to) in named {
            self.named(*to)?;
            role.map(|role| self.named(role)).transpose()?;
        }
        Ok(())
    }

    pub(crate) fn connecting_in(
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
        for id in self.network.together(named)? {
            if self.only.after.is_some_and(|after| id <= after) {
                continue;
            }
            let mut matches = vec![];
            found.history_dropped |= self.matches_of(id, named, corrected_too, scope, &mut matches)?;
            if !matches.is_empty() && !self.is_left_out(id, scope)? {
                found.matches.extend(matches);
            }
        }
        Ok(found)
    }

    /// Adds one datum with the roles in which it connects the named ones, when it is shown. Says whether it was dropped.
    pub(super) fn matches_of(
        &self,
        id: Id,
        named: &[(Option<Id>, Id)],
        corrected_too: bool,
        scope: Option<Id>,
        found: &mut Vec<Match>,
    ) -> Result<bool, Refusal> {
        if corrected_too {
            self.for_history();
        }
        if named.is_empty() || !self.is_given(id)? {
            return Ok(false);
        }
        self.whoever_matches(id, named, corrected_too, scope, found)
    }

    /// The same whoever recorded it by the moment, and also when it is not seen.
    pub(super) fn whoever_matches(
        &self,
        id: Id,
        named: &[(Option<Id>, Id)],
        corrected_too: bool,
        scope: Option<Id>,
        found: &mut Vec<Match>,
    ) -> Result<bool, Refusal> {
        if !self.is_recorded(id)? {
            return Ok(false);
        }
        let corrected = self.is_corrected(id)?;
        if (corrected && !corrected_too) || !self.is_about(id, scope)? {
            return Ok(false);
        }
        let datum = self.held(id)?;
        let roles_of = |(role, to): &(Option<Id>, Id)| {
            let fits = |link: &&Link| link.to == *to && role.is_none_or(|role| role == link.role);
            let mut seen = BTreeSet::new();
            let roles = datum.links.iter().filter(fits).map(|link| link.role);
            roles.filter(|role| seen.insert(*role)).collect()
        };
        let roles: Vec<Vec<Id>> = named.iter().map(roles_of).collect();
        if roles.iter().any(Vec::is_empty) {
            return Ok(false);
        }
        let mut removed_by = vec![];
        if !corrected && !self.holds_in_time(id, scope)? {
            if corrected_too {
                removed_by = self.removed_by(id, scope, self.at(scope)?)?;
            }
            let is_over = || -> Result<bool, Refusal> {
                let at = self.at(scope)?;
                Ok(self.span(id, scope)?.is_some_and(|span| span.over(at)))
            };
            if removed_by.is_empty() && !(corrected_too && self.only.ended_too && is_over()?) {
                return Ok(false);
            }
        }
        if !corrected_too && self.is_gone_along(id, &named.iter().map(|(_, to)| *to).collect::<Vec<_>>())? {
            return Ok(false);
        }
        if datum.is_dropped() {
            return Ok(true);
        }
        found.push(Match {
            datum: id,
            roles,
            corrected,
            removed_by,
        });
        Ok(false)
    }

    /// How many datums connect one in a role, as `connecting` gives them. Those of which the store tells that nothing bears
    /// on them are not looked at one by one, so a hundred thousand are counted at once. It looks at no more than `most`, and
    /// says whether that was all.
    pub fn count(&self, role: Id, to: Id, scope: Option<Id>, most: usize) -> Result<(usize, bool), Refusal> {
        self.all_named(&[(Some(role), to)])?;
        let all = self.with_merged(to)?;
        if let [to] = all[..] {
            return self.count_each(role, to, scope, most, |_| {});
        }
        // One datum can connect several of them.
        let (mut seen, mut is_all) = (HashSet::new(), true);
        for to in all {
            is_all &= self
                .count_each(role, to, scope, most, |id| {
                    seen.insert(id);
                })?
                .1;
        }
        Ok((seen.len(), is_all))
    }

    /// The datum, with those that it was merged with when the question takes them in.
    fn with_merged(&self, to: Id) -> Result<Vec<Id>, Refusal> {
        match self.only.merged_too {
            true => self.merged(to),
            false => Ok(vec![to]),
        }
    }

    fn count_each(
        &self,
        role: Id,
        to: Id,
        scope: Option<Id>,
        most: usize,
        mut counted: impl FnMut(Id),
    ) -> Result<(usize, bool), Refusal> {
        let named = [(Some(role), to)];
        let is_simple = scope.is_none() && self.only.without.is_empty();
        let mut count = 0;
        let (found, is_all) = self.network.linking(to, role, most, self.only.which)?;
        for one in found {
            if self.only.after.is_some_and(|after| one.datum <= after) {
                continue;
            }
            if one.is_plain && is_simple {
                // Nothing bears on it, so it holds.
                if self.is_given_by(one.datum, one.by)? {
                    counted(one.datum);
                    count += 1;
                }
                continue;
            }
            let mut matches = vec![];
            self.matches_of(one.datum, &named, false, scope, &mut matches)?;
            if !matches.is_empty() && !self.is_left_out(one.datum, scope)? {
                counted(one.datum);
                count += 1;
            }
        }
        Ok((count, is_all))
    }

    /// A part of what connects all the named datums in one scope, beginning after one that was given before.
    pub fn connecting_part(
        &self,
        named: &[(Option<Id>, Id)],
        corrected_too: bool,
        scope: Option<Id>,
        after: Option<Id>,
        way: Toward,
        most: usize,
    ) -> Result<MatchesPart, Refusal> {
        self.all_named(named)?;
        let all = match named {
            [(_, to)] => self.with_merged(*to)?,
            _ => vec![],
        };
        if all.len() < 2 {
            return self.part_of(named, corrected_too, scope, after, way, most);
        }
        let mut whole = MatchesPart {
            scope,
            matches: vec![],
            more: false,
            history_dropped: false,
        };
        for to in all {
            let part = self.part_of(&[(named[0].0, to)], corrected_too, scope, after, way, most)?;
            whole.more |= part.more;
            whole.history_dropped |= part.history_dropped;
            whole.matches.extend(part.matches);
        }
        whole.matches.sort_by_key(|one| one.datum);
        // One that connects several of them connects them in all of its roles.
        whole.matches.dedup_by(|one, kept| {
            let is_same = one.datum == kept.datum;
            if is_same {
                for (all, more) in kept.roles.iter_mut().zip(&one.roles) {
                    let new: Vec<Id> = more.iter().copied().filter(|role| !all.contains(role)).collect();
                    all.extend(new);
                }
            }
            is_same
        });
        if way == Toward::Start {
            whole.matches.reverse();
        }
        whole.more |= whole.matches.len() > most;
        whole.matches.truncate(most);
        Ok(whole)
    }

    fn part_of(
        &self,
        named: &[(Option<Id>, Id)],
        corrected_too: bool,
        scope: Option<Id>,
        after: Option<Id>,
        way: Toward,
        most: usize,
    ) -> Result<MatchesPart, Refusal> {
        let mut part = MatchesPart {
            scope,
            matches: vec![],
            more: false,
            history_dropped: false,
        };
        let (mut given, mut from) = (0, after.or(self.only.after));
        loop {
            // One more than is missing shows whether there is more.
            let ids = self
                .network
                .together_part(named, from, way, (most - given + 1).max(16), self.only.which)?;
            let Some(last) = ids.last() else { return Ok(part) };
            from = Some(*last);
            for id in ids {
                let mut matches = vec![];
                let dropped = self.matches_of(id, named, corrected_too, scope, &mut matches)?;
                if !matches.is_empty() && self.is_left_out(id, scope)? {
                    matches.clear();
                }
                if given == most && !matches.is_empty() {
                    part.more = true;
                    return Ok(part);
                }
                part.history_dropped |= dropped;
                given += usize::from(!matches.is_empty());
                part.matches.extend(matches);
            }
        }
    }

    /// Everything within some steps, the nearest first. `steps: None` goes as far as the network does.
    pub fn follow(&self, from: Id, ways: &[Way], steps: Option<usize>, most: usize) -> Result<Vec<Steps>, Refusal> {
        self.named(from)?;
        for way in ways {
            let (one, other) = match *way {
                Way::Role(id) | Way::Field(id) => (id, None),
                Way::Pair(one, other) => (one, Some(other)),
            };
            for named in [one].into_iter().chain(other) {
                self.named(named)?;
            }
        }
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
                                    let mut pass =
                                        self.can_be_reached(id, scope)? && !self.is_gone_along(id, &[from])?;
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
    /// A datum that connects nothing, such as a person, makes no claim, so no scope keeps it out (R264).
    fn can_be_reached(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.is_shown(id)?
            && self.stands(id)?
            && (self.held(id)?.links.is_empty() || self.is_about(id, scope)?)
            && self.holds_in_time(id, scope)?)
    }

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
