//! The datums that say some words, the one recorded last first.

use super::{newest::is_only_an_alias, Aliased, Reader, Refusal, Toward, Words};
use crate::datum::{vocabulary as v, Content, Id};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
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
    /// The text does not stand, so only the alias is told (R1390).
    pub only_as_alias: bool,
}

/// What a question takes for standing that no longer holds (R1390).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Old {
    /// Nothing.
    Not,
    /// What was corrected or removed (R261).
    Corrected,
    /// Also what ended, and what starts later (R1067).
    All,
}

impl Old {
    pub fn of(corrected_too: bool) -> Old {
        match corrected_too {
            true => Old::Corrected,
            false => Old::Not,
        }
    }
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
        if corrected_too {
            self.for_history();
        }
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
            // Which of the next ones are aliases, once that is asked of one that does not stand as itself.
            let mut aliases = (0, HashSet::new());
            for (at, Proposed { datum: id, certain }) in proposed.iter().copied().enumerate() {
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
                    let said = self.told(id, Old::of(corrected_too), scope, || {
                        if at >= aliases.0 {
                            let next = &proposed[at..proposed.len().min(at + AT_ONCE)];
                            aliases = (at + next.len(), self.network.aliases_among(next)?);
                        }
                        Ok(aliases.1.contains(&id))
                    })?;
                    match said.map(|said| wanted(said).map(|is| is.then_some(said))).transpose()? {
                        Some(Some(_)) if is_full => {
                            part.next = last;
                            return Ok(part);
                        }
                        Some(Some(said)) => part.matches.push(said),
                        _ => others += 1,
                    }
                    if others == LOOKED_AT {
                        let left = match proposed.get(at + 1) {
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

    /// The datums that a match leads to, so that a datum is listed once however many of its
    /// aliases and names hold the words (R1005). Datums that are merged are one. `None` when the match stands for
    /// itself and nothing is to be added.
    pub fn leads(
        &self,
        words: &Words,
        id: Id,
        scope: Option<Id>,
        listing: &mut Listing,
    ) -> Result<Option<Vec<Lead>>, Refusal> {
        // What the alias connections say, as far as they count in the view and by the moment that is asked about.
        let mut targets = BTreeSet::new();
        for connection in self.connections_of(id, false)? {
            for of in self.held(connection)?.all(v::OF) {
                if !self.is_away(of)? {
                    targets.insert(of);
                }
            }
        }
        let by_itself = self.leads_by_itself(id, scope)?;
        targets.extend(by_itself);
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
        let plain = by_itself.is_some()
            && leads
                .iter()
                .all(|one| one.datum == id && one.aliases.is_empty() && one.listed);
        Ok((!plain).then_some(leads))
    }

    /// The datum that a match is of, whatever it is an alias of: what it is the name of, or else itself. `None` for a text that
    /// was recorded only for an alias, unless something is said of it, and where only an alias gives it.
    fn leads_by_itself(&self, id: Id, scope: Option<Id>) -> Result<Option<Id>, Refusal> {
        let held = self.held(id)?;
        let is_alias = self.has_role(id, v::ALIAS)?;
        if is_alias {
            let stands = self.as_itself(id, Old::Not, scope)?.is_some();
            if !stands && !self.connections_of(id, false)?.is_empty()
                || is_only_an_alias(self.network, &held)? && !self.is_spoken_of(id, scope, false)?
            {
                return Ok(None);
            }
        }
        let mut subjects = held.all(v::SUBJECT);
        Ok(match (subjects.next(), subjects.next()) {
            (Some(thing), None) if held.connects(Some(v::FIELD), v::NAME) => Some(thing),
            _ => Some(id),
        })
    }

    /// What connects a text as an alias here, and was recorded by one whom the question names (R1064), when it leads to
    /// something that is not removed, or to anything when the question asks for that too (R1005).
    pub fn connections_of(&self, id: Id, removed_too: bool) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        if !self.has_role(id, v::ALIAS)? {
            return Ok(found);
        }
        for connection in self.attached(id, v::ALIAS)? {
            if !self.is_wanted(connection)? || !self.leads_somewhere_then(connection)? {
                continue;
            }
            for of in self.held(connection)?.all(v::OF) {
                if removed_too || !self.is_away(of)? {
                    found.push(connection);
                    break;
                }
            }
        }
        Ok(found)
    }

    /// The aliases of a datum, and of all merged into it, that hold the words, and the one match that lists the datum:
    /// the datum itself when it is a match that is of itself, else the one recorded last of those texts, of its names, and
    /// of the datums merged into it that hold the words.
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
        let group = self.group(words, datum, groups)?;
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
        if holds(datum)? && self.leads_by_itself(datum, scope)? == Some(datum) {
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
            if merged != datum && holds(merged)? && self.leads_by_itself(merged, scope)? == Some(merged) {
                matches.push(merged);
            }
        }
        for name in own.iter().filter_map(|one| group.names_of.get(one)).flatten() {
            if holds(*name)? && self.leads_by_itself(*name, scope)?.is_some_and(|of| own.contains(&of)) {
                matches.push(*name);
            }
        }
        Ok((aliases, matches.into_iter().max()))
    }

    fn group(&self, words: &Words, datum: Id, groups: &mut HashMap<Id, Rc<Group>>) -> Result<Rc<Group>, Refusal> {
        let all = self.all_merged(datum)?;
        if let Some(group) = groups.get(&all[0]) {
            return Ok(group.clone());
        }
        let mut group = Group::default();
        for &one in all.iter() {
            group.own.entry(self.merged_into(one)?).or_default().push(one);
        }
        group.aliases = self.aliases_seen(None, Some(datum), false)?;
        group.aliases.retain(|one| words.held_by(&one.alias));
        let mut wanted = vec![];
        for one in group.aliases {
            if self.is_wanted(one.connection)? {
                wanted.push(one);
            }
        }
        group.aliases = wanted;
        for (at, one) in group.aliases.iter().enumerate() {
            group.aliases_of.entry(one.of).or_default().push(at);
        }
        // Each fact that may be a match, also one that is in a second field too.
        for &one in all.iter() {
            if self.has_role(one, v::SUBJECT)? {
                let names = [(Some(v::SUBJECT), one), (Some(v::FIELD), v::NAME)];
                group.names_of.insert(one, self.network.together(&names)?);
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
        self.told(id, Old::of(corrected_too), scope, || Ok(true))
    }

    /// How a text is told (R1390): as itself where it stands, and else only as an alias, where it is one. `can_be_alias` is asked first, when it does not stand.
    pub fn told(
        &self,
        id: Id,
        old: Old,
        scope: Option<Id>,
        can_be_alias: impl FnOnce() -> Result<bool, Refusal>,
    ) -> Result<Option<Said>, Refusal> {
        if let Some(said) = self.as_itself(id, old, scope)? {
            return Ok(Some(said));
        }
        let is_alias =
            can_be_alias()? && !self.held(id)?.is_gone() && !self.connections_of(id, old != Old::Not)?.is_empty();
        if !is_alias {
            return Ok(None);
        }
        let stands = self.stands_as_itself(id, old, scope)?;
        let corrected = stands && self.is_corrected(id)?;
        Ok(Some(Said {
            datum: id,
            corrected,
            removed: stands && !corrected && self.is_removed(id, scope, self.at(scope)?)?,
            only_as_alias: !stands,
        }))
    }

    /// Whether everything is told of a text, and not only the alias. Neither its scope nor its time matters for that.
    pub fn stands_as_itself(&self, id: Id, old: Old, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.is_given(id)?
            && (old != Old::Not
                || !self.is_corrected(id)?
                    && !self.is_removed(id, scope, self.at(scope)?)?
                    && !self.is_gone_along(id, &[])?))
    }

    /// The text where it is a match for what it says itself. `None` where it is none.
    fn as_itself(&self, id: Id, old: Old, scope: Option<Id>) -> Result<Option<Said>, Refusal> {
        if !self.is_given(id)? {
            return Ok(None);
        }
        let corrected = self.is_corrected(id)?;
        if (corrected && old == Old::Not) || !self.is_about(id, scope)? {
            return Ok(None);
        }
        let holds = corrected || self.holds_in_time(id, scope)?;
        if holds && old == Old::Not && self.is_gone_along(id, &[])? {
            return Ok(None);
        }
        let removed = !holds && old != Old::Not && self.is_removed(id, scope, self.at(scope)?)?;
        Ok((holds || removed || old == Old::All).then_some(Said {
            datum: id,
            corrected,
            removed,
            only_as_alias: false,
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
