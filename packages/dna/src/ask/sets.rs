//! The members of a set by list, and the datums an alias or a name leads to.

use super::{inside::Keys, words::caseless};
use super::{Condition, Network, Only, Place, Reader, Reading, Refusal, Standing, Toward};
use crate::datum::{vocabulary as v, Content, Id};
use std::{
    cmp::Ordering,
    collections::{BTreeSet, BinaryHeap, HashSet},
};

/// More than any set has, and still a number that a store can count to.
const ALL: usize = 1 << 40;

/// One alias of one datum, and the datum that connects the two.
#[derive(Clone, Debug, PartialEq)]
pub struct Aliased {
    pub alias: String,
    pub of: Id,
    pub connection: Id,
    /// The datum that holds the alias as text.
    pub text: Id,
}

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

/// A thread, and its newest membership that counts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thread {
    pub set: Id,
    pub membership: Id,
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
        if self.only != Only::default() {
            return self.members_left(set);
        }
        let memberships = self.attached(set, v::SET)?;
        self.scopes
            .iter()
            .map(|scope| {
                let mut holding = vec![];
                for id in &memberships {
                    if self.is_given_and_holds(*id, *scope)? {
                        holding.push(*id);
                    }
                }
                let mut members = vec![];
                for member in self.in_order(holding)? {
                    if member.datum == set || self.is_shown(member.datum)? && !self.is_away(member.datum)? {
                        members.push(member);
                    }
                }
                Ok(Members { scope: *scope, members })
            })
            .collect()
    }

    fn members_left(&self, set: Id) -> Result<Vec<Members>, Refusal> {
        let all = |scope: &Option<Id>| {
            let part = self.members_part(set, *scope, None, Toward::End, ALL)?;
            let members = part.members.into_iter().map(|(_, member)| member).collect();
            Ok(Members { scope: *scope, members })
        };
        self.scopes.iter().map(all).collect()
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
        let after = match after {
            None if self.only.after.is_some() => {
                let begins = self.begins_after(set)?;
                let at = self.scopes.iter().position(|one| *one == scope);
                at.and_then(|at| begins[at])
            }
            after => after,
        };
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
                let member = one.1.datum;
                let is_gone = member != set && (!self.is_shown(member)? || self.is_away(member)?);
                if is_gone || self.is_left_out(member, scope)? {
                    continue;
                }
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

    /// Whether a datum is a list in a scope that is asked about (K86): one of those it is merged with is said to be one, or
    /// has something on it, whoever recorded that.
    pub fn is_list(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(false);
        }
        let whole = self.of_everybody()?;
        for one in whole.all_merged(id)?.iter() {
            if whole.is_said_to_be_a_list(*one)? {
                return Ok(true);
            }
            for membership in whole.attached(*one, v::SET)? {
                for scope in &whole.scopes {
                    if whole.is_given_and_holds(membership, *scope)? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// Whether a datum says of this one that it is a list. What says so is counted and neither corrected nor removed.
    pub fn is_said_to_be_a_list(&self, id: Id) -> Result<bool, Refusal> {
        for typing in self.attached(id, v::TYPED)? {
            if self.held(typing)?.connects(Some(v::TYPE), v::SET) && self.stands(typing)? && !self.is_away(typing)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Every list that is seen, is not removed and is not corrected (R1360), the one recorded last first. Of those that
    /// are merged, the one that they were merged into stands for all.
    pub fn lists(&self) -> Result<Vec<Id>, Refusal> {
        let mut said = BTreeSet::new();
        for (_, typing) in self.network.attached(v::SET, Some(v::TYPE))? {
            if let Some(typing) = self.datum(typing)? {
                said.extend(typing.all(v::TYPED));
            }
        }
        said.extend(self.network.sets()?);
        let mut lists = BTreeSet::new();
        for one in said {
            if one.is_vocabulary() || self.datum(one)?.is_none() {
                continue;
            }
            let one = self.merged_into(one)?;
            if self.is_shown(one)? && self.stands(one)? && !self.is_away(one)? && self.is_list(one)? {
                lists.insert(one);
            }
        }
        Ok(lists.into_iter().rev().collect())
    }

    /// Whether the set has members in a scope that an answer leaves out only because they, or their memberships, are not seen
    /// in the view (R1286). When it `counts`, also how many it has in all that an answer gives. Both look at every
    /// membership, so they do it together.
    pub fn members_in_all(&self, set: Id, scope: Option<Id>, counts: bool) -> Result<(bool, usize), Refusal> {
        let sees = self.sees()?;
        if sees.is_none() && !counts {
            return Ok((false, 0));
        }
        let has_all = sees.is_none_or(|inside| scope.is_none() && inside.has_all_on(set));
        // A member can have one membership that is seen, and another that is not.
        let (mut hidden, mut given) = (HashSet::new(), HashSet::new());
        for membership in self.attached(set, v::SET)? {
            if !self.is_wanted(membership)? || !self.holds(membership, scope)? {
                continue;
            }
            let held = self.held(membership)?;
            // With all on the list, a membership can only be hidden by something else that it is about, such as another list.
            let is_of_this = |keys: Keys| matches!(keys, Keys::Each { all, .. } if all == [set]);
            if has_all && !counts && is_of_this(Keys::of(&held)) {
                continue;
            }
            let is_seen = self.is_shown(membership)?;
            for member in held.all(v::MEMBER) {
                match is_seen && (member == set || self.is_shown(member)?) {
                    true => given.insert(member),
                    false => hidden.insert(member),
                };
            }
        }
        let is_there = |member: Id| -> Result<bool, Refusal> {
            Ok((member == set || !self.is_away(member)?) && !self.is_left_out(member, scope)?)
        };
        let mut hides = false;
        for member in hidden.difference(&given) {
            hides = hides || is_there(*member)?;
        }
        let mut count = 0;
        for member in given.iter().filter(|_| counts) {
            count += usize::from(is_there(*member)?);
        }
        Ok((hides, count))
    }

    /// The threads in one scope, the one that gained a member last first, and whether there are more.
    pub fn threads(&self, scope: Option<Id>, most: usize) -> Result<(Vec<Thread>, bool), Refusal> {
        // The newest membership of a set may not count, so its true place can be further back.
        let mut waiting: BinaryHeap<(Id, Id)> = BinaryHeap::new();
        let (mut found, mut after, mut ended) = (vec![], None, false);
        while found.len() <= most {
            // What was not read yet comes after the last one read.
            let is_next = waiting
                .peek()
                .zip(after.as_ref())
                .is_some_and(|(first, after)| first >= after);
            if is_next || ended {
                let Some((membership, set)) = waiting.pop() else { break };
                if !self.is_away(set)? && self.is_thread(set, scope)? {
                    found.push(Thread { set, membership });
                }
                continue;
            }
            let part = self.network.newest_memberships(after, 32)?;
            after = part.last().copied().or(after);
            ended = part.is_empty();
            for (_, set) in part {
                if let Some(membership) = self.newest_member(set, scope)? {
                    waiting.push((membership, set));
                }
            }
        }
        let more = found.len() > most;
        found.truncate(most);
        Ok((found, more))
    }

    /// A set of anything else, such as the points of a timeline, is no thread (K30).
    fn is_thread(&self, set: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        let says = Condition {
            role: v::SUBJECT,
            others: vec![(Some(v::FIELD), v::TEXT)],
            step: None,
            author: None,
            content: None,
        };
        // Mostly the last member is a message, and shows it.
        for most in [1, 100] {
            for (_, member) in self.members_part(set, scope, None, Toward::Start, most)?.members {
                if self.meets(member.datum, &says, None, scope)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn newest_member(&self, set: Id, scope: Option<Id>) -> Result<Option<Id>, Refusal> {
        let mut after = Some(self.cut.later(1));
        loop {
            let part = self
                .network
                .together_part(&[(Some(v::SET), set)], after, Toward::Start, 16, None)?;
            let Some(last) = part.last() else { return Ok(None) };
            after = Some(*last);
            for id in part {
                if !self.is_given_and_holds(id, scope)? {
                    continue;
                }
                for member in self.held(id)?.all(v::MEMBER) {
                    if self.is_shown(member)? && !self.is_away(member)? {
                        return Ok(Some(id));
                    }
                }
            }
        }
    }

    /// The types attached to a datum, in recorded order.
    pub fn types(&self, id: Id, scope: Option<Id>) -> Result<Vec<Id>, Refusal> {
        let mut types = vec![];
        for typing in self.attached(id, v::TYPED)? {
            if self.is_given_and_holds(typing, scope)? {
                types.extend(self.held(typing)?.all(v::TYPE));
            }
        }
        Ok(types)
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
        if !self.is_given_and_holds(membership, scope)? {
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
                    if other != membership && self.is_given_and_holds(other, scope)? {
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

    /// Every datum whose field `name` holds exactly this text. Only the facts that say the text are looked at, and then
    /// what holds for each datum that they are about.
    pub fn by_name(&self, name: &str) -> Result<Vec<Id>, Refusal> {
        self.by_name_as(name, false)
    }

    /// The same. With `any_case`, letter case is not regarded (R1003).
    pub fn by_name_as(&self, name: &str, any_case: bool) -> Result<Vec<Id>, Refusal> {
        let mut about = BTreeSet::new();
        let facts = match any_case {
            true => self.network.saying_in_any_case(v::NAME, name)?,
            false => self.network.saying(v::NAME, name)?,
        };
        for fact in facts {
            if let Some(fact) = self.datum(fact)? {
                about.extend(fact.all(v::SUBJECT));
            }
        }
        let mut found = vec![];
        for thing in about {
            let state = self.field_in(thing, v::NAME, None)?;
            let Reading::Facts(facts) = state.reading else {
                continue;
            };
            let holds =
                |one: &Standing| matches!(one.fact.content(), Some(Content::Text(said)) if says(said, name, any_case));
            if facts.iter().any(holds) {
                // Those that were merged are one, and it is the one that they were merged into.
                found.extend(self.there_for(self.merged_into(thing)?)?);
            }
        }
        found.sort_unstable();
        found.dedup();
        Ok(found)
    }

    /// Whether some datum names this one as a field, or reads it by a rule, in any scope and by whoever recorded it.
    pub fn used_as_field(&self, id: Id) -> Result<bool, Refusal> {
        Ok(!self.attached(id, v::FIELD)?.is_empty() || !self.attached(id, v::READS)?.is_empty())
    }

    /// The aliases that lead somewhere now: all of them, those with one text, or those of one datum. With no text, the
    /// aliases of a datum are those of all that are merged with it. Ordered by the text.
    pub fn aliased(&self, alias: Option<&str>, of: Option<Id>, any_case: bool) -> Result<Vec<Aliased>, Refusal> {
        if let Some(of) = of.filter(|of| !of.is_vocabulary()) {
            if self.datum(of)?.is_some() {
                self.named(of)?;
            }
        }
        self.aliases_that(Self::leads_somewhere, alias, of, any_case)
    }

    /// The aliases of a datum that something else led to, and of all that are merged with it. The question does not name it,
    /// so that brings nothing into the view. The question can be of a time of a story.
    pub(super) fn aliases_seen(&self, of: Id) -> Result<Vec<Aliased>, Refusal> {
        self.aliases_that(Self::leads_somewhere_then, None, Some(of), false)
    }

    fn aliases_that(
        &self,
        leads: impl Fn(&Self, Id) -> Result<bool, Refusal>,
        alias: Option<&str>,
        of: Option<Id>,
        any_case: bool,
    ) -> Result<Vec<Aliased>, Refusal> {
        let things = match of {
            Some(of) if alias.is_none() => Some(self.all_merged(of)?.iter().copied().collect()),
            of => of.map(|of| HashSet::from([of])),
        };
        let connections = match (alias, &things) {
            (None, Some(things)) => {
                let mut connections = vec![];
                for thing in things {
                    connections.extend(self.attached(*thing, v::OF)?);
                }
                connections
            }
            _ => {
                let texts = match alias {
                    Some(alias) => self.aliases_with(alias, any_case)?,
                    None => self.network.all_aliases()?,
                };
                let mut connections = vec![];
                for text in texts {
                    connections.extend(self.attached(text, v::ALIAS)?);
                }
                connections
            }
        };
        let mut found = vec![];
        let mut seen = HashSet::new();
        for connection in connections {
            if !seen.insert(connection) || !leads(self, connection)? {
                continue;
            }
            let held = self.held(connection)?;
            for text in held.all(v::ALIAS) {
                let Some(datum) = self.datum(text)? else {
                    continue;
                };
                let Some(Content::Text(said)) = datum.content() else {
                    continue;
                };
                if alias.is_some_and(|alias| !says(said, alias, any_case)) {
                    continue;
                }
                for one in held.all(v::OF) {
                    // Who asks for the aliases of a datum by its identity gets them, also when it is removed.
                    if things.is_none() && self.is_away(one)? {
                        continue;
                    }
                    if things.as_ref().is_none_or(|things| things.contains(&one)) {
                        found.push(Aliased {
                            alias: said.clone(),
                            of: one,
                            connection,
                            text,
                        });
                    }
                }
            }
        }
        found.sort_by(|a, b| (&a.alias, a.of, a.connection).cmp(&(&b.alias, b.of, b.connection)));
        Ok(found)
    }

    /// Whether an alias is shown and holds. One that was erased leads nowhere, also when its text stays (forget#R1160). It is
    /// refused at a time of a story, as a question by alias is (R281).
    fn leads_somewhere(&self, alias: Id) -> Result<bool, Refusal> {
        Ok(self.is_shown(alias)?
            && self.stands(alias)?
            && self.holds_in_time(alias, None)?
            && !self.held(alias)?.is_erased())
    }

    /// The same at a time of a story too, on which an alias is not placed.
    pub(super) fn leads_somewhere_then(&self, alias: Id) -> Result<bool, Refusal> {
        Ok(self.is_shown(alias)?
            && self.stands(alias)?
            && self.holds_then(alias, None)?
            && !self.held(alias)?.is_erased())
    }

    fn aliases_with(&self, alias: &str, any_case: bool) -> Result<Vec<Id>, Refusal> {
        match any_case {
            true => self.network.aliases_in_any_case(alias),
            false => self.network.aliases(alias),
        }
    }

    /// Every datum that an alias, such as `cyberuni/dna#12`, leads to.
    pub fn by_alias(&self, alias: &str) -> Result<Vec<Id>, Refusal> {
        self.by_alias_as(alias, false)
    }

    /// The same. With `any_case`, letter case is not regarded (R1003).
    pub fn by_alias_as(&self, alias: &str, any_case: bool) -> Result<Vec<Id>, Refusal> {
        self.by_alias_that(Self::leads_somewhere, alias, any_case)
    }

    /// The same without regard to letter case, for a question that can be of a time of a story.
    pub(super) fn by_alias_then(&self, alias: &str) -> Result<Vec<Id>, Refusal> {
        self.by_alias_that(Self::leads_somewhere_then, alias, true)
    }

    fn by_alias_that(
        &self,
        leads: impl Fn(&Self, Id) -> Result<bool, Refusal>,
        alias: &str,
        any_case: bool,
    ) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        for alias in self.aliases_with(alias, any_case)? {
            for alias in self.attached(alias, v::ALIAS)? {
                if leads(self, alias)? {
                    for of in self.held(alias)?.all(v::OF) {
                        found.extend(self.there_for(of)?);
                    }
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        Ok(found)
    }
}

/// Whether a text that is held is the one that is asked for.
fn says(held: &str, asked: &str, any_case: bool) -> bool {
    match any_case {
        true => caseless(held) == caseless(asked),
        false => held == asked,
    }
}
