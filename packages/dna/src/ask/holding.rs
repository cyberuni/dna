//! The datums that say some words, the one recorded last first.

use super::{search::is_of_every_scope, Aliased, Reader, Reading, Refusal, Toward, Words};
use crate::datum::{vocabulary as v, Content, Id};
use std::{
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

/// The most datums that hold every word and are no match, after which one part of one scope ends.
const LOOKED_AT: usize = 10_000;
/// Dropped facts that are read together.
const AT_ONCE: usize = 1000;

/// A datum that a store proposes for some words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Proposed {
    pub datum: Id,
    /// The store knows that its text holds the words, so nobody has to look.
    pub certain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Said {
    pub datum: Id,
    pub corrected: bool,
    /// Something removed it (R1032). Only a question for what was corrected too gives such a datum.
    pub removed: bool,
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

/// The aliases of a datum that hold some words, and the match that lists it.
type Found = (Vec<String>, Option<Id>);

/// What was found for each datum that a match of one scope led to, so that it is found once.
#[derive(Default)]
pub struct Listing {
    found: HashMap<Id, Rc<Found>>,
    /// What is known of all that were merged with each other, by the first of them.
    groups: HashMap<Id, Rc<Group>>,
}

/// Datums that were merged with each other. They can stand for several, as one datum can be merged into two.
#[derive(Default)]
struct Group {
    /// For each datum that others are listed as, itself and these.
    own: HashMap<Id, Vec<Id>>,
    /// The aliases of them all that hold the words, ordered by their text, and where those of each datum are.
    aliases: Vec<Aliased>,
    aliases_of: HashMap<Id, Vec<usize>>,
    /// The facts that name each datum now.
    names_of: HashMap<Id, Vec<Id>>,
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
        self.holding_part_of(words, corrected_too, scope, after, from, most, |_| Ok(true))
    }

    /// The same, of those matches only that `wanted` takes. The others are passed over as those that are no match are.
    #[allow(clippy::too_many_arguments)]
    pub fn holding_part_of(
        &self,
        words: &Words,
        corrected_too: bool,
        scope: Option<Id>,
        after: Option<Id>,
        from: Toward,
        most: usize,
        mut wanted: impl FnMut(Said) -> Result<bool, Refusal>,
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
        // A store may gather all that hold the words each time it is asked, which costs more than to give them. So all that a
        // part may look at are taken at once, and one more, which shows that some are left.
        let at_once = most.saturating_add(LOOKED_AT + 1);
        loop {
            let proposed = self.network.holding(words, taken, way, at_once)?;
            let is_end = proposed.len() < at_once;
            taken = proposed.last().map(|one| one.datum).or(taken);
            let mut proposed = proposed.into_iter().peekable();
            while let Some(Proposed { datum: id, certain }) = proposed.next() {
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
                    let said = self.says(id, corrected_too, scope)?;
                    match said.map(|said| wanted(said).map(|is| is.then_some(said))).transpose()? {
                        Some(Some(_)) if is_full => {
                            part.next = last;
                            return Ok(part);
                        }
                        Some(Some(said)) => part.matches.push(said),
                        _ => others += 1,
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
        }
    }

    /// The datums that a match that is not corrected leads to, so that a datum is listed once however many of its
    /// aliases and names hold the words (R1005). Datums that are merged are one. `None` when the match stands for
    /// itself and nothing is to be added.
    pub fn leads(
        &self,
        words: &Words,
        id: Id,
        scope: Option<Id>,
        listing: &mut Listing,
    ) -> Result<Option<Vec<Lead>>, Refusal> {
        let held = self.held(id)?;
        // Whether it is an alias is so in the whole store. What it leads to is as the view has it (R1005).
        let (mut was_alias, mut targets) = (false, BTreeSet::new());
        for connection in self.attached(id, v::ALIAS)? {
            was_alias |= self.is_recorded(connection)?;
            if !self.is_shown(connection)? {
                continue;
            }
            if self.leads_somewhere(connection)? {
                targets.extend(self.held(connection)?.all(v::OF));
            }
        }
        // A text that is an alias, and that nothing else uses, only holds that text.
        let only_alias = was_alias && held.links.is_empty() && !self.is_used_otherwise(id, scope)?;
        if !only_alias {
            let subjects: Vec<Id> = held.all(v::SUBJECT).collect();
            let is_name = held.all(v::FIELD).any(|field| field == v::NAME) && subjects.len() == 1;
            targets.insert(if is_name { subjects[0] } else { id });
        }
        let mut datums = BTreeSet::new();
        for datum in targets {
            datums.insert(self.merged_into(datum)?);
        }
        let mut leads = vec![];
        for datum in datums {
            let lead = match listing.found.get(&datum) {
                Some(lead) => lead.clone(),
                None => {
                    let lead = Rc::new(self.lead(words, datum, scope, &mut listing.groups)?);
                    listing.found.insert(datum, lead.clone());
                    lead
                }
            };
            // A match is never lost: where nothing else stands for the datum, this one lists it.
            let listed = lead.1.is_none_or(|one| one == id);
            leads.push(Lead {
                datum,
                aliases: if listed { lead.0.clone() } else { vec![] },
                listed,
            });
        }
        // A match that stands for itself and has no alias to show is left as it is.
        let plain = !only_alias
            && leads
                .iter()
                .all(|one| one.datum == id && one.aliases.is_empty() && one.listed);
        Ok((!plain).then_some(leads))
    }

    /// Whether the view has a text that is only an alias by one of its connections, whoever recorded the text (R1005).
    pub(super) fn is_given_as_alias(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.is_recorded(id)?
            && self.is_wanted(id)?
            && self.held(id)?.links.is_empty()
            && self.is_connected_as_alias(id)? == Some(true)
            && !self.is_used_otherwise(id, scope)?)
    }

    /// Whether a text is only an alias, and none of its connections is shown. Then the view does not have it either (R1005).
    fn is_alias_of_elsewhere(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.held(id)?.links.is_empty()
            && self.is_connected_as_alias(id)? == Some(false)
            && !self.is_used_otherwise(id, scope)?)
    }

    /// Whether one of the connections that make it an alias is shown, or `None` when there are none.
    fn is_connected_as_alias(&self, id: Id) -> Result<Option<bool>, Refusal> {
        let mut is_shown = None;
        for connection in self.attached(id, v::ALIAS)? {
            if self.is_recorded(connection)? {
                is_shown = Some(self.is_shown(connection)?);
            }
            if is_shown == Some(true) {
                break;
            }
        }
        Ok(is_shown)
    }

    /// Whether a datum that holds connects this one in another role than `alias`, also one that is not shown. What a text
    /// counts as is so in the whole store (R1005). It does not make the text or that datum shown.
    pub(super) fn is_used_otherwise(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        for role in self.network.roles(id)? {
            if role == v::ALIAS {
                continue;
            }
            for one in self.attached(id, role)? {
                if !self.stands(one)? {
                    continue;
                }
                // A name of no scope counts in every scope (R1064).
                let is_everywhere =
                    scope.is_some() && is_of_every_scope(&*self.held(one)?) && self.in_scope(one, None)?;
                let holds = match is_everywhere {
                    true => self.holds_then(one, None)?,
                    false => self.holds_in_time(one, scope)?,
                };
                if holds {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The aliases of a datum, and of all merged into it, that hold the words, and the one match that lists the datum:
    /// the datum itself when it is a match, else the one recorded last of those texts, of its names, and of the datums
    /// merged into it that hold the words.
    fn lead(
        &self,
        words: &Words,
        datum: Id,
        scope: Option<Id>,
        groups: &mut HashMap<Id, Rc<Group>>,
    ) -> Result<Found, Refusal> {
        let holds = |id: Id| -> Result<bool, Refusal> {
            let says = |content: Option<&Content>| matches!(content, Some(Content::Text(text)) if words.held_by(text));
            Ok(says(self.held(id)?.content()) && self.says(id, false, scope)?.is_some())
        };
        let group = self.group(words, datum, scope, groups)?;
        // Those that are listed as this one. A datum that was merged into two is listed as one of them only.
        let own = group.own.get(&datum).map_or(&[][..], Vec::as_slice);
        let mut held: Vec<usize> = vec![];
        for one in own {
            held.extend(group.aliases_of.get(one).into_iter().flatten());
        }
        held.sort_unstable();
        let mut aliases: Vec<String> = held.iter().map(|at| group.aliases[*at].alias.clone()).collect();
        // Ordered by the text already, as the answer is.
        aliases.dedup();
        if holds(datum)? {
            return Ok((aliases, Some(datum)));
        }
        let mut matches = vec![];
        for at in held {
            let text = group.aliases[at].text;
            if holds(text)? {
                matches.push(text);
            }
        }
        for &merged in own {
            if merged != datum && holds(merged)? {
                matches.push(merged);
            }
        }
        for name in own.iter().filter_map(|one| group.names_of.get(one)).flatten() {
            if holds(*name)? {
                matches.push(*name);
            }
        }
        Ok((aliases, matches.into_iter().max()))
    }

    fn group(
        &self,
        words: &Words,
        datum: Id,
        scope: Option<Id>,
        groups: &mut HashMap<Id, Rc<Group>>,
    ) -> Result<Rc<Group>, Refusal> {
        let all = self.all_merged(datum)?;
        if let Some(group) = groups.get(&all[0]) {
            return Ok(group.clone());
        }
        let mut group = Group::default();
        for &one in all.iter() {
            group.own.entry(self.merged_into(one)?).or_default().push(one);
        }
        group.aliases = self.aliased(None, Some(datum), false)?;
        group.aliases.retain(|one| words.held_by(&one.alias));
        for (at, one) in group.aliases.iter().enumerate() {
            group.aliases_of.entry(one.of).or_default().push(at);
        }
        if let Reading::Facts(facts) = self.field_in(datum, v::NAME, scope)?.reading {
            for fact in facts {
                for one in fact.fact.all(v::SUBJECT) {
                    group.names_of.entry(one).or_default().push(fact.fact.id);
                }
            }
        }
        let group = Rc::new(group);
        groups.insert(all[0], group.clone());
        Ok(group)
    }

    /// Whether a datum is a match, as far as its words go, and then whether it is corrected or removed.
    pub(super) fn says(&self, id: Id, corrected_too: bool, scope: Option<Id>) -> Result<Option<Said>, Refusal> {
        if corrected_too {
            self.for_history();
        }
        let is_told = match self.is_given(id)? {
            true => !self.is_alias_of_elsewhere(id, scope)?,
            false => self.is_given_as_alias(id, scope)?,
        };
        if !is_told {
            return Ok(None);
        }
        let corrected = self.is_corrected(id)?;
        if (corrected && !corrected_too) || !self.is_about(id, scope)? {
            return Ok(None);
        }
        let holds = corrected || self.holds_in_time(id, scope)?;
        if holds && !corrected_too && self.is_gone_along(id, &[])? {
            return Ok(None);
        }
        let removed = !holds && corrected_too && self.is_removed(id, scope, self.at(scope)?)?;
        Ok((holds || removed).then_some(Said {
            datum: id,
            corrected,
            removed,
        }))
    }

    /// Whether some dropped fact would be a match if it held the words. DNA no longer has its words.
    fn would_have_held(&self, corrected_too: bool, scope: Option<Id>) -> Result<bool, Refusal> {
        self.dropped_that(|id| Ok(self.says(id, corrected_too, scope)?.is_some()))
    }

    /// Whether some dropped fact that was recorded by the chosen point is as asked.
    pub(super) fn dropped_that(&self, is_so: impl Fn(Id) -> Result<bool, Refusal>) -> Result<bool, Refusal> {
        let mut after = None;
        loop {
            let ids = self.network.dropped(after, AT_ONCE)?;
            for id in &ids {
                if *id <= self.cut && is_so(*id)? {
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
