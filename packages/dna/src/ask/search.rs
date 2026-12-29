//! The things and notes that fit all that is asked of them: words, facts, and what they were worked out from.
//!
//! What is asked comes in parts. The store proposes datums for a part. Each of them tells of some things, and a thing is
//! found when every part has a datum that tells of it and counts for it.

use super::{
    newest::{is_a_part, is_for_itself},
    words::caseless,
    Made, Network, Old, Proposed, Reader, Refusal, Words,
};
use crate::datum::{vocabulary as v, Content, Datum, Id};
use std::{
    cell::RefCell,
    collections::{hash_map::Entry, BTreeSet, HashMap, HashSet},
};

/// The value that a fact is asked to have.
#[derive(Clone, Debug, PartialEq)]
pub enum Is {
    Content(Content),
    /// It links to this datum, or to one that was merged with it.
    Datum(Id),
}

/// The kept answers that are asked for. What makes one stale is not for a search to know, so it is told by what asks.
pub struct Kept<'k> {
    /// Those that may fit, the newest first.
    pub proposed: Vec<Id>,
    /// Whether these are all that may fit.
    pub is_all: bool,
    /// Whether one fits. It is asked as seldom as possible.
    pub fits: Fits<'k>,
    /// Whether to ask it takes long, so that it is asked only so many times.
    pub is_slow: bool,
}

type Fits<'k> = Box<dyn FnMut(Id) -> Result<bool, Refusal> + 'k>;

/// How much one search looks at (R1068). It changes no answer but for how whole it is, and a test makes it small.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// Datums that a part may be fitted by.
    pub proposed: usize,
    /// Those of them that something bears on, so that they are looked at one by one.
    pub borne_on: usize,
    /// Kept answers that are judged.
    pub judged: usize,
    /// Things that are looked at from their own side, and the datums that tell of one.
    pub things: usize,
    pub of_a_thing: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            proposed: 10_000,
            borne_on: 2_000,
            judged: 500,
            things: 500,
            of_a_thing: 2_000,
        }
    }
}

/// The most datums of one capture that its reason tells of (R1063).
const OF_A_REASON: usize = 100;
/// The most datums that are given to say why one thing fits (R1066).
const MOST_FITS: usize = 10;
/// The most scopes that are named (R1069).
pub const MOST_SCOPES: usize = 5;

/// What is asked. At least one part of it has to be there.
#[derive(Default)]
pub struct Search<'k> {
    /// The words as they were typed, and as they are read.
    pub words: Option<(String, Words)>,
    pub facts: Vec<(Id, Is)>,
    pub kept: Option<RefCell<Kept<'k>>>,
    /// Also what was corrected or removed, what ended, and what starts later.
    pub history_too: bool,
    pub most: usize,
    pub limits: Limits,
}

/// Why a thing fits.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub datum: Id,
    /// The text is an alias, and this connects it to the thing.
    pub alias: Option<Id>,
    /// The datum is a recording, which says in the field `dna:by` who recorded this one (R1330).
    pub recorded: Option<Id>,
    pub holds: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub datum: Id,
    /// Its names hold every word that is asked for.
    pub by_name: bool,
    pub fits: Vec<Fit>,
    /// Kept answers that were asked for and fit too, and are not among `fits`.
    pub more_fits: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FoundIn {
    pub scope: Option<Id>,
    /// Those found by name first, and in each group the one recorded last first.
    pub found: Vec<Found>,
    pub count: usize,
    /// Whether all was looked at. If not, at least so many fit.
    pub counted_all: bool,
    /// Scopes that were not asked about, in which more fits.
    pub also_in: Vec<Id>,
    pub history_dropped: bool,
}

/// One part of what is asked.
enum Part<'s, 'k> {
    /// A word, and the numbers that a piece with this word is.
    Word(Words, Vec<Content>),
    /// The text of an alias, or something that no alias can be.
    Alias(&'s Is),
    /// A field, and the content, or the datums that count as the one that is linked to.
    Fact(Id, &'s Is, Vec<Id>),
    Kept(&'s RefCell<Kept<'k>>),
}

/// A datum that fits a part and tells of a thing.
#[derive(Clone, Copy, Debug)]
struct Evidence {
    datum: Id,
    alias: Option<Id>,
    recorded: Option<Id>,
    is_name: bool,
    holds: bool,
}

/// What a datum tells of.
#[derive(Clone, Copy, Debug)]
struct Told {
    thing: Id,
    /// The datum says what the thing is called.
    is_name: bool,
    alias: Option<Id>,
    /// It is an alias, and what connects it counts and holds, or no alias.
    holds: bool,
}

/// The datums that fit each part, for one thing.
type Fitting = Vec<Vec<Evidence>>;

/// All that may fit a part, for the question in which other scopes more fits.
struct AtHand {
    /// Those that belong to each scope, for each part.
    of_scopes: HashMap<Id, Vec<Vec<Id>>>,
    /// Those that can count in every scope, for each part.
    everywhere: Vec<BTreeSet<Id>>,
    /// Of these, what may tell of one thing.
    own: HashMap<Id, Option<Vec<Vec<Id>>>>,
    /// How many datums may still be looked at to find that. With more it is quicker to look at `everywhere` in each scope.
    most_own: usize,
}

/// What is remembered while one scope is searched.
struct Work {
    scope: Option<Id>,
    history: bool,
    limits: Limits,
    whole: bool,
    borne_on: usize,
    judged: usize,
    /// The one that is given for a thing, or `None` when none is.
    given: HashMap<Id, Option<Id>>,
    fits: HashMap<Id, bool>,
    elsewhere: BTreeSet<Id>,
}

#[cfg(test)]
thread_local! {
    /// How many times searches looked at a datum.
    pub(crate) static LOOKED_AT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// The things and notes that fit, in each scope that the question is about.
    pub fn search(&self, search: &Search<'_>) -> Result<Vec<FoundIn>, Refusal> {
        if search.history_too {
            self.history_too();
        }
        self.scopes.iter().map(|scope| self.search_in(search, *scope)).collect()
    }

    fn search_in(&self, search: &Search<'_>, scope: Option<Id>) -> Result<FoundIn, Refusal> {
        let parts = self.parts(search)?;
        let mut work = Work::of(search, scope, search.limits);
        let fitting = self.fitting(search, &parts, &mut work)?;
        let also_in = self.also_in(search, &parts, &fitting, &mut work)?;
        let count = fitting.len();
        let mut found: Vec<Found> = fitting
            .into_iter()
            .map(|(datum, fitting)| {
                let by_name = is_by_name(&parts, &fitting);
                let (fits, more_fits) = reasons(&parts, fitting);
                Found {
                    datum,
                    by_name,
                    fits,
                    more_fits,
                }
            })
            .collect();
        found.sort_unstable_by_key(|one| std::cmp::Reverse((one.by_name, one.datum)));
        found.truncate(search.most);
        Ok(FoundIn {
            scope,
            found,
            count,
            counted_all: work.whole,
            also_in,
            history_dropped: self.would_have_fitted(&parts, search.history_too, scope)?,
        })
    }

    /// The scopes, few of them, in which something fits that is not given here (R1069). A datum of another scope fits one
    /// part. Whether the others fit there too is asked there.
    fn also_in(
        &self,
        search: &Search<'_>,
        parts: &[Part<'_, '_>],
        given: &HashMap<Id, Fitting>,
        work: &mut Work,
    ) -> Result<Vec<Id>, Refusal> {
        let mut others = std::mem::take(&mut work.elsewhere);
        others.retain(|other| !self.scopes.contains(&Some(*other)));
        let mut also_in = vec![];
        if others.is_empty() {
            return Ok(also_in);
        }
        let mut at_hand = self.at_hand(parts, &others, search.limits.proposed)?;
        for other in others {
            if also_in.len() == MOST_SCOPES {
                break;
            }
            let its = match &mut at_hand {
                Some(at_hand) => match at_hand.of_scopes.remove(&other) {
                    Some(its) => Some((its, at_hand)),
                    None => continue,
                },
                None => None,
            };
            match self.at(Some(other)) {
                Err(Refusal::NotOnTimeline { .. }) => continue,
                at => at?,
            };
            let is_there = match its {
                Some((its, at_hand)) => {
                    let mut there = Work::of(search, Some(other), search.limits);
                    // These are the same in every scope.
                    std::mem::swap(&mut there.given, &mut work.given);
                    std::mem::swap(&mut there.fits, &mut work.fits);
                    let is_there = self.is_more_there(&its, at_hand, parts, given, &mut there)?;
                    std::mem::swap(&mut there.given, &mut work.given);
                    std::mem::swap(&mut there.fits, &mut work.fits);
                    is_there
                }
                None => {
                    let limits = Limits {
                        proposed: search.limits.proposed.min(1000),
                        ..search.limits
                    };
                    let mut is_there = false;
                    for (thing, its) in &self.fitting(search, parts, &mut Work::of(search, Some(other), limits))? {
                        is_there |= !given.contains_key(thing) && self.is_one_of_scope(its, other)?;
                    }
                    is_there
                }
            };
            if is_there {
                also_in.push(other);
            }
        }
        Ok(also_in)
    }

    /// All that may fit a part and can count in one of these scopes, so that the store is not asked again for each of them.
    /// `None` when more may fit than are at hand.
    fn at_hand(&self, parts: &[Part<'_, '_>], scopes: &BTreeSet<Id>, most: usize) -> Result<Option<AtHand>, Refusal> {
        let mut at_hand = AtHand {
            of_scopes: HashMap::new(),
            everywhere: vec![BTreeSet::new(); parts.len()],
            own: HashMap::new(),
            most_own: 0,
        };
        for (at, part) in parts.iter().enumerate() {
            let (proposed, is_all) = self.proposed(part, most)?;
            if !is_all || proposed.len() > most {
                return Ok(None);
            }
            for one in proposed {
                for scope in self.scopes_of(one.datum)? {
                    if scopes.contains(&scope) {
                        let its = at_hand.of_scopes.entry(scope);
                        its.or_insert_with(|| vec![vec![]; parts.len()])[at].push(one.datum);
                    }
                }
                // A part that is asked for alone is fitted by what belongs to the scope.
                if parts.len() > 1 && self.can_count_everywhere(part, one.datum)? {
                    at_hand.everywhere[at].insert(one.datum);
                }
            }
        }
        let everywhere: usize = at_hand.everywhere.iter().map(BTreeSet::len).sum();
        at_hand.most_own = everywhere * at_hand.of_scopes.len();
        Ok(Some(at_hand))
    }

    /// Whether a datum that fits a part counts in scopes that it does not belong to, as `evidence` has it.
    fn can_count_everywhere(&self, part: &Part<'_, '_>, id: Id) -> Result<bool, Refusal> {
        let datum = self.held(id)?;
        // Who recorded a thing is told by the thing itself (R1330).
        Ok(asks_who(part).is_some() && is_for_itself(&datum)
            || (datum.is_correction() || datum.is_removal()) && !datum.is_fact()
            || is_of_every_scope(&datum) && self.in_scope(id, None)?
            // An alias counts as what connects it says, wherever the text belongs (R1064).
            || !matches!(part, Part::Fact(..)) && self.has_role(id, v::ALIAS)?)
    }

    /// Whether one of the datums of a scope tells of a thing that is not given, and that every part fits there. `its` has
    /// those that may fit each part.
    fn is_more_there(
        &self,
        its: &[Vec<Id>],
        at_hand: &mut AtHand,
        parts: &[Part<'_, '_>],
        given: &HashMap<Id, Fitting>,
        there: &mut Work,
    ) -> Result<bool, Refusal> {
        // The things that each part fits by a datum of the scope, and by any that counts in every scope. Each is worked out
        // once for the scope, and only when it is asked for.
        let (mut of_scope, mut of_all) = (vec![None; parts.len()], vec![None; parts.len()]);
        for (at, part) in parts.iter().enumerate() {
            let mut looked_at = HashSet::new();
            for id in &its[at] {
                for thing in self.told_by(part, *id, there)? {
                    // Very many can tell of the same thing.
                    if given.contains_key(&thing) || !looked_at.insert(thing) {
                        continue;
                    }
                    let mut fits = true;
                    for other in (0..parts.len()).filter(|other| *other != at) {
                        fits = self.is_among(&mut of_scope[other], &parts[other], &its[other], thing, there)?;
                        if !fits && !at_hand.everywhere[other].is_empty() {
                            fits = match at_hand.own_of(self, thing)? {
                                Some(own) => self.is_among(&mut None, &parts[other], &own[other], thing, there)?,
                                None => {
                                    // The newest first, as the store proposes them.
                                    let all = at_hand.everywhere[other].iter().rev();
                                    self.is_among(&mut of_all[other], &parts[other], all, thing, there)?
                                }
                            };
                        }
                        if !fits {
                            break;
                        }
                    }
                    if fits {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// Whether these datums, by which a part may be fitted, tell of a thing. All that they tell of is kept in `known`.
    fn is_among<'i>(
        &self,
        known: &mut Option<HashSet<Id>>,
        part: &Part<'_, '_>,
        those: impl IntoIterator<Item = &'i Id>,
        thing: Id,
        there: &mut Work,
    ) -> Result<bool, Refusal> {
        if known.is_none() {
            let mut told = HashSet::new();
            for id in those {
                told.extend(self.told_by(part, *id, there)?);
            }
            *known = Some(told);
        }
        Ok(known.as_ref().is_some_and(|told| told.contains(&thing)))
    }

    /// The things that a datum tells of, when the question gives it and it fits a part.
    fn told_by(&self, part: &Part<'_, '_>, id: Id, work: &mut Work) -> Result<Vec<Id>, Refusal> {
        let evidence = self.evidence(part, id, work)?;
        Ok(evidence.into_iter().map(|(thing, _)| thing).collect())
    }

    /// Whether something that fits is claimed in a scope.
    fn is_one_of_scope(&self, fitting: &Fitting, scope: Id) -> Result<bool, Refusal> {
        for one in fitting.iter().flatten() {
            if self.scopes_of(one.datum)?.contains(&scope) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn parts<'s, 'k>(&self, search: &'s Search<'k>) -> Result<Vec<Part<'s, 'k>>, Refusal> {
        let mut parts = vec![];
        if let Some((text, words)) = &search.words {
            let numbers: Vec<(Words, Content)> = text
                .split_whitespace()
                .filter_map(|piece| Words::of(piece).zip(number_in(piece)))
                .collect();
            for word in words.each() {
                let is_in = |(piece, _): &&(Words, Content)| piece.each().any(|one| one == word);
                let its = numbers.iter().filter(is_in).map(|(_, number)| number.clone()).collect();
                parts.push(Part::Word(word, its));
            }
        }
        for (field, is) in &search.facts {
            if *field == v::ALIAS {
                parts.push(Part::Alias(is));
                continue;
            }
            let linked = match is {
                Is::Datum(to) => self.merged(*to)?,
                Is::Content(_) => vec![],
            };
            parts.push(Part::Fact(*field, is, linked));
        }
        parts.extend(search.kept.as_ref().map(Part::Kept));
        Ok(parts)
    }

    /// Each thing that fits every part, with what fits each.
    fn fitting(
        &self,
        search: &Search<'_>,
        parts: &[Part<'_, '_>],
        work: &mut Work,
    ) -> Result<HashMap<Id, Fitting>, Refusal> {
        let most = work.limits.proposed;
        let mut proposed = vec![];
        for part in parts {
            let (mut found, is_all) = self.proposed(part, most)?;
            let is_all = is_all && found.len() <= most;
            found.truncate(most);
            proposed.push((found, is_all));
        }
        // The part that the fewest datums may fit says where to look, and best one of which all are at hand.
        let mut order: Vec<usize> = (0..parts.len()).collect();
        // Of two that too many may fit, the rarer one reaches further back with as many.
        order.sort_by_key(|at| {
            let (found, is_all) = &proposed[*at];
            (!is_all, found.len(), found.last().map(|one| one.datum))
        });
        let mut things: HashMap<Id, Fitting> = HashMap::new();
        let mut later = vec![];
        for (nth, &at) in order.iter().enumerate() {
            let (found, is_all) = &proposed[at];
            if nth > 0 {
                if things.is_empty() {
                    break;
                }
                // To look at the few things from their own side is quicker than at all that fits a part.
                let is_long = found.len() > things.len().saturating_mul(20) && things.len() <= work.limits.things;
                if !is_all || is_long {
                    later.push(at);
                    continue;
                }
            }
            work.whole &= is_all;
            let telling = self.telling_of(&parts[at], found, work)?;
            if nth == 0 {
                things = telling
                    .into_iter()
                    .map(|(thing, fits)| {
                        let mut fitting = vec![vec![]; parts.len()];
                        fitting[at] = fits;
                        (thing, fitting)
                    })
                    .collect();
            } else {
                let mut telling = telling;
                things.retain(|thing, fitting| {
                    fitting[at] = telling.remove(thing).unwrap_or_default();
                    !fitting[at].is_empty()
                });
            }
        }
        if !later.is_empty() && !things.is_empty() {
            self.look_at_each(parts, &later, &proposed, &mut things, work)?;
        }
        if !work.whole {
            self.called_exactly(search, parts, &mut things, work)?;
        }
        Ok(things)
    }

    /// Keeps the things that also fit the parts of which too many datums may fit, each looked at from its own side.
    fn look_at_each(
        &self,
        parts: &[Part<'_, '_>],
        later: &[usize],
        proposed: &[(Vec<Proposed>, bool)],
        things: &mut HashMap<Id, Fitting>,
        work: &mut Work,
    ) -> Result<(), Refusal> {
        let mut all: Vec<Id> = things.keys().copied().collect();
        all.sort_unstable();
        all.reverse();
        // What fits a part, once a thing is not looked at itself: it was too large, or there were too many before it.
        let mut told: HashMap<usize, HashMap<Id, Vec<Evidence>>> = HashMap::new();
        for (nth, thing) in all.into_iter().enumerate() {
            let is_beyond = nth >= work.limits.things;
            let of_it = match is_beyond {
                true => None,
                false => self.what_tells_of(thing, work.limits.of_a_thing)?,
            };
            let mut fits = true;
            for &at in later {
                if !fits {
                    break;
                }
                let found = match &of_it {
                    Some(of_it) => self.those_that_fit(&parts[at], of_it, thing, work)?,
                    None => {
                        if let Entry::Vacant(place) = told.entry(at) {
                            place.insert(self.telling_of(&parts[at], &proposed[at].0, work)?);
                        }
                        let found = told[&at].get(&thing).cloned().unwrap_or_default();
                        // It can be fitted by one that is not at hand.
                        work.whole &= !found.is_empty() || proposed[at].1;
                        found
                    }
                };
                fits = !found.is_empty();
                if let Some(fitting) = things.get_mut(&thing) {
                    fitting[at] = found;
                }
            }
            if !fits {
                things.remove(&thing);
            }
        }
        Ok(())
    }

    /// Adds the things that are called exactly as the words, when they may be missing among very many.
    fn called_exactly(
        &self,
        search: &Search<'_>,
        parts: &[Part<'_, '_>],
        things: &mut HashMap<Id, Fitting>,
        work: &mut Work,
    ) -> Result<(), Refusal> {
        let Some((text, _)) = &search.words else { return Ok(()) };
        let mut called = match self.by_name_as(text, true) {
            // The time that is asked about can be one of a story.
            Err(Refusal::NotOnTimeline { .. }) => return Ok(()),
            called => called?,
        };
        called.extend(self.by_alias_as(text, true)?);
        called.truncate(work.limits.things);
        for one in called {
            let Some(thing) = self.given_for(one, work)? else {
                continue;
            };
            if things.contains_key(&thing) {
                continue;
            }
            let Some(of_it) = self.what_tells_of(thing, work.limits.of_a_thing)? else {
                continue;
            };
            let mut fitting = vec![];
            for part in parts {
                let found = self.those_that_fit(part, &of_it, thing, work)?;
                if found.is_empty() {
                    break;
                }
                fitting.push(found);
            }
            if fitting.len() == parts.len() {
                things.insert(thing, fitting);
            }
        }
        Ok(())
    }

    /// The datums that may fit a part, the newest first, one more than so many when there are more. `false` when the
    /// store has others that it does not name.
    fn proposed(&self, part: &Part<'_, '_>, most: usize) -> Result<(Vec<Proposed>, bool), Refusal> {
        let before = self.cut.later(1);
        Ok(match part {
            Part::Word(word, numbers) => {
                let way = super::Toward::Start;
                let mut found = self.network.holding(word, Some(before), way, most.saturating_add(1))?;
                for number in numbers {
                    found.extend(
                        self.network
                            .amounting(number, before, most.saturating_add(1))?
                            .into_iter()
                            .map(unsure),
                    );
                }
                if !numbers.is_empty() {
                    found.sort_unstable_by_key(|one| std::cmp::Reverse(one.datum));
                    found.dedup_by_key(|one| one.datum);
                }
                (found, true)
            }
            Part::Alias(Is::Content(Content::Text(text))) => {
                let mut found = self.network.aliases_in_any_case(text)?;
                found.retain(|id| *id < before);
                found.sort_unstable();
                found.dedup();
                (found.into_iter().rev().map(unsure).collect(), true)
            }
            Part::Alias(_) => (vec![], true),
            Part::Fact(field, Is::Datum(_), linked) => {
                let mut found = vec![];
                if *field == v::BY {
                    let by_them = self.network.recorded_by(linked, before, most.saturating_add(1))?;
                    found.extend(by_them.into_iter().map(unsure));
                }
                for to in linked {
                    found.extend(
                        self.network
                            .stating(*field, &Is::Datum(*to), before, most.saturating_add(1))?,
                    );
                }
                found.sort_unstable_by_key(|one| std::cmp::Reverse(one.datum));
                found.dedup_by_key(|one| one.datum);
                (found, true)
            }
            Part::Fact(field, is, _) => (self.network.stating(*field, is, before, most.saturating_add(1))?, true),
            Part::Kept(kept) => {
                let kept = kept.borrow();
                (
                    kept.proposed
                        .iter()
                        .filter(|id| **id < before)
                        .map(|id| unsure(*id))
                        .collect(),
                    kept.is_all,
                )
            }
        })
    }

    /// The things that the datums tell of which fit a part, with these datums.
    fn telling_of(
        &self,
        part: &Part<'_, '_>,
        proposed: &[Proposed],
        work: &mut Work,
    ) -> Result<HashMap<Id, Vec<Evidence>>, Refusal> {
        let mut telling: HashMap<Id, Vec<Evidence>> = HashMap::new();
        // An alias leads by what connects it, so there is no short way. A fact with the same text is none (R1064).
        let may_be_plain = !matches!(part, Part::Alias(_));
        let aliases = match part {
            Part::Fact(..) => HashSet::new(),
            _ => self.network.aliases_among(proposed)?,
        };
        for (one, told) in proposed.iter().zip(self.network.telling(proposed)?) {
            let is_alias = aliases.contains(&one.datum);
            // When nothing bears on it, it holds, so only this is asked.
            if !self.is_given(one.datum)? && !(is_alias && self.is_alias_here(one.datum, work)?) {
                continue;
            }
            if let Some(by) = asks_who(part) {
                // Nothing bears on it and it is no part of something, so it is there when it is shown.
                if told.plain.is_some_and(|(thing, _)| thing == one.datum) {
                    if let (Some(recording), true) = (self.recording_by(one.datum, by)?, self.is_shown(one.datum)?) {
                        telling
                            .entry(one.datum)
                            .or_default()
                            .push(Evidence::of_recording(recording, one.datum, true));
                    }
                    continue;
                }
            }
            if let Some((thing, is_name)) = told
                .plain
                .filter(|(_, is_name)| may_be_plain && !is_alias && (work.scope.is_none() || *is_name))
            {
                let mut fits = self.is_shown(thing)?;
                if let (Part::Kept(kept), true) = (part, fits) {
                    fits = self.is_kept_and_fits(kept, one.datum, work)?;
                } else if fits && !one.certain {
                    let datum = self.network.find(one.datum)?;
                    fits = datum.is_some_and(|datum| may_fit(part, &datum));
                }
                if fits {
                    telling.entry(thing).or_default().push(Evidence {
                        datum: one.datum,
                        alias: None,
                        recorded: None,
                        is_name,
                        holds: true,
                    });
                }
                continue;
            }
            if work.borne_on == 0 {
                work.whole = false;
                continue;
            }
            work.borne_on -= 1;
            for (thing, evidence) in self.evidence(part, one.datum, work)? {
                telling.entry(thing).or_default().push(evidence);
            }
        }
        Ok(telling)
    }

    /// Those of the datums that tell of a thing which fit a part.
    fn those_that_fit(
        &self,
        part: &Part<'_, '_>,
        of_it: &[Id],
        thing: Id,
        work: &mut Work,
    ) -> Result<Vec<Evidence>, Refusal> {
        let mut found = vec![];
        for id in of_it {
            let evidence = self.evidence(part, *id, work)?;
            found.extend(evidence.into_iter().filter(|(of, _)| *of == thing).map(|(_, one)| one));
        }
        Ok(found)
    }

    /// The things that a datum tells of, when it fits a part and counts for them. What it says itself counts where it is
    /// shown. That it is an alias counts where what connects it is.
    fn evidence(&self, part: &Part<'_, '_>, id: Id, work: &mut Work) -> Result<Vec<(Id, Evidence)>, Refusal> {
        #[cfg(test)]
        LOOKED_AT.with(|all| all.set(all.get() + 1));
        let datum = self.held(id)?;
        if let (Some(by), true) = (asks_who(part), is_for_itself(&datum)) {
            return match self.is_given(id)? {
                true => self.who_recorded(id, by, work),
                false => Ok(vec![]),
            };
        }
        if datum.is_dropped() || !may_fit(part, &datum) {
            return Ok(vec![]);
        }
        let mut told = vec![];
        // Of a text that does not stand as itself only the alias is told, so nothing but its words fits.
        let old = if work.history { Old::All } else { Old::Not };
        let stands = || -> Result<bool, Refusal> {
            let told = self.told(id, old, work.scope, || Ok(false))?;
            Ok(told.is_some())
        };
        if matches!(part, Part::Word(..) | Part::Alias(_)) || matches!(part, Part::Kept(_)) && stands()? {
            self.tells_as_alias(&datum, &mut told)?;
        }
        if !matches!(part, Part::Alias(_)) && self.is_given(id)? {
            if let Some(holds) = self.counts_for(&datum, work)? {
                let mut of_itself = vec![];
                self.tells_of(&datum, work, &mut HashSet::new(), &mut of_itself)?;
                told.extend(of_itself.into_iter().map(|one| Told {
                    holds: holds && one.holds,
                    ..one
                }));
            }
        }
        let mut found: Vec<(Id, Evidence)> = vec![];
        for one in told {
            let holds = one.holds;
            if !holds && !work.history {
                continue;
            }
            let Some(thing) = self.given_for(one.thing, work)? else {
                continue;
            };
            let evidence = Evidence {
                datum: id,
                alias: one.alias,
                recorded: None,
                is_name: one.is_name,
                holds,
            };
            match found.iter_mut().find(|(of, _)| *of == thing) {
                Some((_, known)) if (evidence.holds, evidence.is_name) > (known.holds, known.is_name) => {
                    *known = evidence;
                }
                Some(_) => {}
                None => found.push((thing, evidence)),
            }
        }
        // This is asked last, because it can take long.
        if let (Part::Kept(kept), false) = (part, found.is_empty()) {
            if !self.is_kept_and_fits(kept, id, work)? {
                return Ok(vec![]);
            }
        }
        Ok(found)
    }

    /// The thing that is given for one that one of these recorded, with the recording that says so (R1330).
    fn who_recorded(&self, id: Id, by: &[Id], work: &mut Work) -> Result<Vec<(Id, Evidence)>, Refusal> {
        let Some(recording) = self.recording_by(id, by)? else {
            return Ok(vec![]);
        };
        if self.held(id)?.is_gone() || is_a_part(self.network, id)? {
            return Ok(vec![]);
        }
        let holds = self.can_be_given(id, false)?;
        if !holds && !work.history {
            return Ok(vec![]);
        }
        let given = self.given_for(id, work)?;
        Ok(given
            .map(|thing| (thing, Evidence::of_recording(recording, id, holds)))
            .into_iter()
            .collect())
    }

    fn is_kept_and_fits(&self, kept: &RefCell<Kept<'_>>, id: Id, work: &mut Work) -> Result<bool, Refusal> {
        if let Some(fits) = work.fits.get(&id) {
            return Ok(*fits);
        }
        let mut kept = kept.borrow_mut();
        if kept.is_slow {
            if work.judged == 0 {
                work.whole = false;
                return Ok(false);
            }
            work.judged -= 1;
        }
        let fits = (kept.fits)(id)?;
        work.fits.insert(id, fits);
        Ok(fits)
    }

    /// Whether a datum that is shown is about the scope and is not corrected, or `None`, and then whether it holds. A
    /// name, an alias, and what connects nothing count in every scope when they belong to none (R1064).
    fn counts_for(&self, datum: &Datum, work: &mut Work) -> Result<Option<bool>, Refusal> {
        let (id, scope) = (datum.id, work.scope);
        let corrected = self.is_corrected(id)?;
        if corrected && !work.history {
            return Ok(None);
        }
        let of_none = scope.is_some() && is_of_every_scope(datum) && self.in_scope(id, None)?;
        if !of_none && !self.is_about(id, scope)? {
            work.elsewhere.extend(self.scopes_of(id)?);
            return Ok(None);
        }
        let holds = !corrected && self.holds_then(id, if of_none { None } else { scope })?;
        if !holds {
            // It can hold all the same in a scope of its own, such as a note of a story that also withdraws something, and so
            // counts here too (R1069).
            work.elsewhere.extend(self.scopes_of(id)?);
        }
        Ok((holds || work.history).then_some(holds))
    }

    /// Whether it holds at the time that is asked about. When that is a time of a story, what belongs to no scope holds
    /// there as it does in the end.
    pub(super) fn holds_then(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        match self.holds_in_time(id, scope) {
            Err(Refusal::NotOnTimeline { .. }) if scope.is_none() => {
                Ok(!self.is_removed(id, None, i64::MAX)? && self.followers(id, None, i64::MAX, 1)?.is_empty())
            }
            holds => holds,
        }
    }

    /// Adds what a text is an alias of, as those say that connect it. So it is found wherever the aliases are listed, also
    /// where the text itself is not shown (R1064).
    fn tells_as_alias(&self, datum: &Datum, told: &mut Vec<Told>) -> Result<(), Refusal> {
        if !matches!(datum.content(), Some(Content::Text(_))) || !self.has_role(datum.id, v::ALIAS)? {
            return Ok(());
        }
        for connection in self.attached(datum.id, v::ALIAS)? {
            if !self.is_given(connection)? || self.held(connection)?.is_erased() {
                continue;
            }
            let holds = !self.is_corrected(connection)? && self.holds_then(connection, None)?;
            told.extend(self.held(connection)?.all(v::OF).map(|thing| Told {
                thing,
                is_name: true,
                alias: Some(connection),
                holds,
            }));
        }
        Ok(())
    }

    /// Whether it counts as an alias of something here.
    fn is_alias_here(&self, id: Id, work: &Work) -> Result<bool, Refusal> {
        let mut told = vec![];
        self.tells_as_alias(&*self.held(id)?, &mut told)?;
        Ok(told.iter().any(|one| one.holds || work.history))
    }

    /// Adds what a datum tells of, but for what it is an alias of (R1063).
    fn tells_of(
        &self,
        datum: &Datum,
        work: &mut Work,
        seen: &mut HashSet<Id>,
        told: &mut Vec<Told>,
    ) -> Result<(), Refusal> {
        if !seen.insert(datum.id) {
            return Ok(());
        }
        let plain = |thing: Id| Told {
            thing,
            is_name: false,
            alias: None,
            holds: true,
        };
        let Some(through) = tells_through(datum) else {
            return self.tells_of_itself(datum, work, seen, told);
        };
        let is_name = datum.all(v::FIELD).any(|field| field == v::NAME);
        for to in through {
            match Made::of_datum(&*self.held(to)?) {
                Made::Other => told.push(Told { is_name, ..plain(to) }),
                _ => told.extend(self.things_through(to, seen)?.into_iter().map(plain)),
            }
        }
        Ok(())
    }

    /// The things that a fact, a membership or the like is about in the end. It is one itself when it tells of nothing.
    /// Remarks on remarks can be a long chain, so nothing here calls itself.
    fn things_through(&self, first: Id, seen: &mut HashSet<Id>) -> Result<Vec<Id>, Refusal> {
        enum Step {
            Look(Id),
            /// All that it tells of was looked at, and so many things were known before.
            After(Id, usize),
        }
        let mut things = vec![];
        let mut steps = vec![Step::Look(first)];
        while let Some(step) = steps.pop() {
            match step {
                Step::Look(id) => {
                    let Some(through) = tells_through(&*self.held(id)?) else {
                        things.push(id);
                        continue;
                    };
                    steps.push(Step::After(id, things.len()));
                    if seen.insert(id) {
                        steps.extend(through.into_iter().rev().map(Step::Look));
                    }
                }
                Step::After(id, before) if things.len() == before => things.push(id),
                Step::After(..) => {}
            }
        }
        Ok(things)
    }

    /// The reason of a capture tells of what was captured, and anything else of itself, unless it is only a part of
    /// something. What it is was decided when it was recorded, so to use it as an alias later changes nothing (R1005).
    fn tells_of_itself(
        &self,
        datum: &Datum,
        work: &mut Work,
        seen: &mut HashSet<Id>,
        told: &mut Vec<Told>,
    ) -> Result<(), Refusal> {
        let id = datum.id;
        if !is_for_itself(datum) {
            return Ok(());
        }
        let recording = self.recording(id)?;
        if let Some(recording) = recording.filter(|recording| recording.why == Some(id)) {
            let captured = self.held(recording.id)?;
            for one in captured.all(v::RECORDED).take(OF_A_REASON).filter(|one| *one != id) {
                let mut of_it = vec![];
                let captured = self.held(one)?;
                if !seen.contains(&one) {
                    self.tells_as_alias(&captured, &mut of_it)?;
                }
                self.tells_of(&captured, work, seen, &mut of_it)?;
                told.extend(of_it.into_iter().map(|one| Told {
                    is_name: false,
                    alias: None,
                    ..one
                }));
            }
        }
        if !is_a_part(self.network, id)? || self.is_spoken_of(id, work.scope, work.history)? {
            told.push(Told {
                thing: id,
                is_name: datum.links.is_empty(),
                alias: None,
                holds: true,
            });
        } else {
            self.note_scopes(&self.attached(id, v::SUBJECT)?, work)?;
        }
        Ok(())
    }

    /// Notes the scopes of what is said of a text that is no thing here. In one of these it can be a thing (R1069).
    fn note_scopes(&self, those: &[Id], work: &mut Work) -> Result<(), Refusal> {
        for one in those {
            work.elsewhere.extend(self.scopes_of(*one)?);
        }
        Ok(())
    }

    /// Whether a fact that is shown is about a part of something, such as a field.
    pub(super) fn is_spoken_of(&self, id: Id, scope: Option<Id>, history: bool) -> Result<bool, Refusal> {
        for fact in self.attached(id, v::SUBJECT)? {
            let datum = self.held(fact)?;
            if Made::of_datum(&datum) != Made::Fact || !self.is_shown(fact)? {
                continue;
            }
            // A name of no scope counts in every scope (R1064).
            let is_of_none = scope.is_some() && is_of_every_scope(&datum) && self.in_scope(fact, None)?;
            let scope = scope.filter(|_| !is_of_none);
            if self.is_about(fact, scope)? && (history || self.stands(fact)? && self.holds_then(fact, scope)?) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Of a thing and all that it was merged with, the one that is given, if one is.
    fn given_for(&self, thing: Id, work: &mut Work) -> Result<Option<Id>, Refusal> {
        if let Some(given) = work.given.get(&thing) {
            return Ok(*given);
        }
        let mut all = self.all_merged(thing)?.to_vec();
        all.sort_unstable();
        let given = match all[..] {
            [one] => self.can_be_given(one, work.history)?.then_some(one),
            _ => {
                let (mut ends, mut others) = (vec![], vec![]);
                for &one in &all {
                    match self.merged_into(one)? == one {
                        true => ends.push(one),
                        false => others.push(one),
                    }
                }
                ends.extend(others);
                let (mut listed, mut there, mut other) = (None, None, None);
                let first = |known: Option<Id>, one: Id| Some(known.map_or(one, |known| known.min(one)));
                for one in ends {
                    if one.is_vocabulary() || !self.can_be_given(one, work.history)? {
                        continue;
                    }
                    // When none would be listed, it is the one that was recorded first. One that is there goes before one
                    // that only the history has.
                    match self.can_be_given(one, false)? {
                        true => there = first(there, one),
                        false => other = first(other, one),
                    }
                    if self.is_listed(one)? {
                        listed = Some(one);
                        break;
                    }
                }
                listed.or(there).or(other)
            }
        };
        for one in all {
            work.given.insert(one, given);
        }
        Ok(given)
    }

    /// Whether the newest things and notes would have it, but for others that it was merged with. That is another question, so
    /// what is in the view only because the search itself names it is not there.
    fn is_listed(&self, id: Id) -> Result<bool, Refusal> {
        let datum = self.held(id)?;
        Ok(!datum.is_gone()
            && self.stands(id)?
            && self.can_be_given(id, false)?
            && is_for_itself(&datum)
            && !is_a_part(self.network, id)?
            && self.is_shown_among_newest(id)?)
    }

    /// Whoever recorded it, as something that is seen says something of it. Without `history` it says whether the search would
    /// give it that does not ask for the history, so what only the history shows is not given then.
    fn can_be_given(&self, id: Id, history: bool) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        let is_shown = match history {
            true => self.is_shown(id)?,
            false => self.is_shown_without_history_too(id)?,
        };
        if !is_shown || self.held(id)?.is_dropped() {
            return Ok(false);
        }
        if history {
            return Ok(true);
        }
        Ok(!self.is_corrected(id)? && self.removals_by_date(id)?.is_empty())
    }

    /// Every datum that may tell of a thing, or `None` when there are more than so many.
    fn what_tells_of(&self, thing: Id, most: usize) -> Result<Option<Vec<Id>>, Refusal> {
        let mut all = self.merged(thing)?;
        let mut seen: HashSet<Id> = all.iter().copied().collect();
        let mut next = 0;
        while next < all.len() {
            let id = all[next];
            next += 1;
            #[cfg(test)]
            LOOKED_AT.with(|all| all.set(all.get() + 1));
            let mut more = vec![];
            for role in self.network.roles(id)? {
                if super::TELLS_OF.contains(&role) {
                    for one in self.attached(id, role)? {
                        more.push(one);
                        if role == v::OF {
                            more.extend(self.held(one)?.all(v::ALIAS));
                        }
                        if more.len() > most {
                            return Ok(None);
                        }
                    }
                }
            }
            if !id.is_vocabulary() {
                more.extend(self.recording(id)?.and_then(|recording| recording.why));
            }
            for one in more {
                if seen.insert(one) {
                    all.push(one);
                }
            }
            if all.len() > most {
                return Ok(None);
            }
        }
        Ok(Some(all))
    }

    /// Whether some dropped fact would have fitted a part, had its content been what is asked for.
    fn would_have_fitted(&self, parts: &[Part<'_, '_>], history: bool, scope: Option<Id>) -> Result<bool, Refusal> {
        self.dropped_that(|id| {
            let datum = self.held(id)?;
            let may_fit = parts.iter().any(|part| match part {
                Part::Word(..) => true,
                Part::Alias(_) => false,
                Part::Fact(field, Is::Content(_), _) => datum.connects(Some(v::FIELD), *field),
                Part::Fact(field, Is::Datum(_), linked) => {
                    datum.connects(Some(v::FIELD), *field) && datum.all(v::VALUE).any(|to| linked.contains(&to))
                }
                Part::Kept(_) => datum.one(v::DERIVED_FROM).is_some(),
            });
            Ok(may_fit && self.says(id, history, scope)?.is_some())
        })
    }
}

/// What became of a datum that does not hold.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Became {
    pub corrected_by: Vec<Id>,
    pub removed_by: Vec<Id>,
    pub ended_by: Vec<Id>,
    pub starts_later: bool,
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// What became of a datum in a scope, as the history of a field tells it for a fact (R1033).
    pub fn became(&self, id: Id, scope: Option<Id>) -> Result<Became, Refusal> {
        let datum = self.held(id)?;
        if Made::of_datum(&datum) == Made::Fact {
            for thing in datum.all(v::SUBJECT) {
                for field in datum.all(v::FIELD) {
                    let others = match self.others_in(thing, field, scope) {
                        Err(Refusal::NotOnTimeline { .. }) => continue,
                        others => others?,
                    };
                    if let Some(other) = others.get(&id).cloned() {
                        return Ok(Became {
                            corrected_by: other.corrected_by,
                            removed_by: other.removed_by,
                            ended_by: other.ended_by,
                            starts_later: other.starts_later,
                        });
                    }
                }
            }
        }
        let corrected_by = self.corrected_by(id)?;
        // What was corrected is told only that.
        let removed_by = match corrected_by.is_empty() {
            true if Made::of_datum(&datum) == Made::Other => self.thing_removed_by(id)?,
            true => match self.what_removed(id, scope) {
                Err(Refusal::NotOnTimeline { .. }) => vec![],
                removed_by => removed_by?,
            },
            false => vec![],
        };
        Ok(Became {
            corrected_by,
            removed_by,
            ..Default::default()
        })
    }
}

impl AtHand {
    /// For each part, those that count in every scope and may tell of a thing. `None` when too much tells of it.
    fn own_of<N: Network + ?Sized>(
        &mut self,
        reader: &Reader<'_, N>,
        thing: Id,
    ) -> Result<Option<&Vec<Vec<Id>>>, Refusal> {
        let place = match self.own.entry(thing) {
            Entry::Occupied(known) => return Ok(known.into_mut().as_ref()),
            Entry::Vacant(place) => place,
        };
        let all = reader.what_tells_of(thing, self.most_own)?;
        self.most_own -= all.as_ref().map_or(self.most_own, Vec::len);
        let own = all.map(|all| {
            let of_part =
                |everywhere: &BTreeSet<Id>| all.iter().copied().filter(|id| everywhere.contains(id)).collect();
            self.everywhere.iter().map(of_part).collect()
        });
        Ok(place.insert(own).as_ref())
    }
}

impl Evidence {
    fn of_recording(recording: Id, thing: Id, holds: bool) -> Self {
        Evidence {
            datum: recording,
            alias: None,
            recorded: Some(thing),
            is_name: false,
            holds,
        }
    }
}

/// Whom a part names as the one who recorded a thing, when it asks for that.
fn asks_who<'p>(part: &'p Part<'_, '_>) -> Option<&'p [Id]> {
    match part {
        Part::Fact(v::BY, Is::Datum(_), linked) => Some(linked),
        _ => None,
    }
}

impl Work {
    fn of(search: &Search<'_>, scope: Option<Id>, limits: Limits) -> Self {
        Work {
            scope,
            history: search.history_too,
            limits,
            whole: true,
            borne_on: limits.borne_on,
            judged: limits.judged,
            given: HashMap::new(),
            fits: HashMap::new(),
            elsewhere: BTreeSet::new(),
        }
    }
}

/// What a datum that only says something of others tells of, or `None` when it is for itself.
fn tells_through(datum: &Datum) -> Option<Vec<Id>> {
    match Made::of_datum(datum) {
        Made::Fact => Some(datum.all(v::SUBJECT).collect()),
        Made::Membership => Some(datum.all(v::MEMBER).collect()),
        Made::Held => Some(datum.all(v::OF).chain(datum.all(v::TYPED)).collect()),
        Made::Other => None,
    }
}

/// What names a thing says so in every scope.
fn is_of_every_scope(datum: &Datum) -> bool {
    datum.links.is_empty() || datum.is_fact() && datum.all(v::FIELD).all(|field| field == v::NAME)
}

/// Whether a datum fits a part by what it says itself. Of a kept answer that is asked for later.
fn may_fit(part: &Part<'_, '_>, datum: &Datum) -> bool {
    match part {
        Part::Word(word, numbers) => match datum.content() {
            Some(Content::Text(text)) => word.held_by(text),
            // The number of a membership is only a place in a set.
            Some(held) if datum.links.is_empty() || Made::of_datum(datum) == Made::Fact => {
                numbers.iter().any(|number| is_equal(held, number))
            }
            _ => false,
        },
        Part::Alias(Is::Content(asked @ Content::Text(_))) => datum.content().is_some_and(|held| is_equal(held, asked)),
        Part::Alias(_) => false,
        Part::Fact(field, is, linked) => {
            Made::of_datum(datum) == Made::Fact
                && datum.connects(Some(v::FIELD), *field)
                && match is {
                    Is::Content(content) => datum.content().is_some_and(|held| is_equal(held, content)),
                    Is::Datum(_) => datum.all(v::VALUE).any(|to| linked.contains(&to)),
                }
        }
        Part::Kept(_) => true,
    }
}

/// Texts are compared without regard to letter case, and numbers by their amount (R1062).
pub fn is_equal(one: &Content, other: &Content) -> bool {
    match (one, other) {
        (Content::Text(one), Content::Text(other)) => one == other || caseless(one) == caseless(other),
        (Content::Whole(whole), Content::Fraction(fraction)) | (Content::Fraction(fraction), Content::Whole(whole)) => {
            as_whole(*fraction) == Some(*whole)
        }
        (one, other) => one == other,
    }
}

fn unsure(datum: Id) -> Proposed {
    Proposed { datum, certain: false }
}

/// The number that a text is, when it is written as DNA writes that number.
pub fn number_in(text: &str) -> Option<Content> {
    if let Some(whole) = text.parse::<i64>().ok().filter(|whole| whole.to_string() == text) {
        return Some(Content::Whole(whole));
    }
    let fraction = text.parse::<f64>().ok().filter(|number| number.is_finite());
    fraction
        .filter(|number| format!("{number:?}") == text)
        .map(Content::Fraction)
}

/// The whole number that a fraction is, if it is one that is kept exactly.
pub fn as_whole(fraction: f64) -> Option<i64> {
    let is_whole = fraction.fract() == 0.0 && (-9.2e18..9.2e18).contains(&fraction);
    is_whole.then_some(fraction as i64)
}

fn is_by_name(parts: &[Part<'_, '_>], fitting: &Fitting) -> bool {
    let mut words = parts
        .iter()
        .zip(fitting)
        .filter(|(part, _)| matches!(part, Part::Word(..)))
        .peekable();
    words.peek().is_some() && words.all(|(_, fits)| fits.iter().any(|one| one.is_name && one.holds))
}

/// The datums that say why a thing fits every part, few of them, and after these the other kept answers that were asked
/// for. Then how many of those are left out (R1066).
fn reasons(asked: &[Part<'_, '_>], fitting: Fitting) -> (Vec<Fit>, usize) {
    let mut all: HashMap<Id, (Evidence, Vec<usize>)> = HashMap::new();
    for (part, fits) in fitting.iter().enumerate() {
        for one in fits {
            all.entry(one.datum).or_insert_with(|| (*one, vec![])).1.push(part);
        }
    }
    let mut all: Vec<_> = all.into_values().collect();
    all.sort_unstable_by_key(|(one, parts)| std::cmp::Reverse((one.holds, parts.len(), one.is_name, one.datum)));
    let mut open: BTreeSet<usize> = (0..fitting.len()).collect();
    let (mut reasons, mut others) = (vec![], vec![]);
    for (one, parts) in all {
        let before = open.len();
        open.retain(|part| !parts.contains(part));
        if open.len() < before && reasons.len() < MOST_FITS {
            reasons.push(one);
        } else if parts.iter().any(|part| matches!(asked[*part], Part::Kept(_))) {
            others.push(one);
        }
    }
    let left = others.len().saturating_sub(MOST_FITS - reasons.len());
    others.truncate(MOST_FITS - reasons.len());
    let fits = reasons.into_iter().chain(others).map(|one| Fit {
        datum: one.datum,
        alias: one.alias,
        recorded: one.recorded,
        holds: one.holds,
    });
    (fits.collect(), left)
}
