//! What holds for a thing: the five steps of state.

use super::{reader::Span, Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Content, Datum, Id, Recording};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    rc::Rc,
};

/// A fact that is left, with who recorded it.
#[derive(Clone, Debug, PartialEq)]
pub struct Standing {
    pub fact: Datum,
    pub recording: Recording,
    /// What its recording, or that of the fact it replaced, says it is from, or else the author (K19).
    pub source: Id,
    /// Its cause was corrected, and nobody has confirmed it since.
    pub in_doubt: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    /// Several facts are a disagreement, which is an answer. None means that nothing holds.
    Facts(Vec<Standing>),
    Total(Content),
    /// These facts have no number to add.
    NoTotal(Vec<Id>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct FieldState {
    pub field: Id,
    pub scope: Option<Id>,
    pub reading: Reading,
    /// The schema gave a rule that could not be used, so the field was read by its default one.
    pub rule_unusable: bool,
    /// The facts that a total counts. An answer does not name them (R218).
    pub summed: Vec<Id>,
    /// The facts of a total whose cause was corrected (R287). Listed facts say it themselves.
    pub total_in_doubt: Vec<Id>,
    /// Facts whose start or end is not on the timeline of the scope.
    pub unplaced: Vec<Id>,
    /// The answer would have used a fact that was dropped.
    pub history_dropped: bool,
}

/// A fact of a field that its state does not give, with what became of it (R1033).
#[derive(Clone, Debug, PartialEq)]
pub struct Other {
    pub fact: Datum,
    pub recording: Recording,
    pub source: Id,
    pub in_doubt: bool,
    /// The corrections that stand. When there is one, the rest says nothing.
    pub corrected_by: Vec<Id>,
    /// What removed it, unless something ended it before.
    pub removed_by: Vec<Id>,
    /// The facts that took its place, or that will before it starts.
    pub ended_by: Vec<Id>,
    /// It starts after the time that is asked about.
    pub starts_later: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Others {
    pub facts: Vec<Other>,
    /// A fact that was dropped would have been among them.
    pub history_dropped: bool,
}

/// What is left of a field after the first three steps, with where each fact stands.
struct Left {
    placed: Vec<(Id, Span)>,
    unplaced: Vec<Id>,
}

impl FieldState {
    pub fn says_something(&self) -> bool {
        self.reading != Reading::Facts(vec![]) || !self.unplaced.is_empty() || self.history_dropped
    }
}

/// Where a fact stands among those of its line, which says what ends what by R213.
#[derive(Clone, Debug)]
struct Place {
    id: Id,
    chain: HashSet<Id>,
    /// What it, or what it replaced, was added beside.
    beside: HashSet<Id>,
    captures: [Id; 2],
    order: (i64, Id),
    /// The first one recorded that took its place from no later than its own start, though it would have ended that one.
    overtaken_by: Option<Id>,
}

impl Place {
    fn ends(&self, earlier: &Place) -> bool {
        // It never held, as what was recorded after that knows.
        self.comes_after(earlier) && self.overtaken_by.is_none_or(|by| earlier.order.1 < by)
    }

    /// Whether it ends that one, unless something overtook it.
    fn comes_after(&self, earlier: &Place) -> bool {
        // One capture gives no order in time to facts that start together.
        let starts_later = self.order.0 > earlier.order.0;
        let is_apart = self.captures[0] != earlier.captures[0] && self.captures[1] != earlier.captures[1];
        self.order > earlier.order
            && (starts_later || is_apart)
            && self.chain.is_disjoint(&earlier.chain)
            && self.beside.is_disjoint(&earlier.chain)
            && earlier.beside.is_disjoint(&self.chain)
    }
}

/// An edit, as far as it matters for what the new fact takes the place of.
pub(crate) struct Taking {
    pub named: Id,
    pub thing: Id,
    pub field: Id,
    /// Whose value the new fact is.
    pub source: Option<Id>,
    /// It was recorded wrongly.
    pub replaces: bool,
    pub starts: Starts,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Starts {
    Now,
    At(Id),
    On(i64),
    /// Where the fact that it replaces does.
    AsBefore,
}

/// What a new fact connects beside what every edit does.
#[derive(Debug, Default)]
pub(crate) struct Stated {
    pub beside: Vec<Id>,
    pub follows: Vec<Id>,
}

impl Stated {
    fn beside(&mut self, id: Id) {
        if !self.beside.contains(&id) {
            self.beside.push(id);
        }
    }

    fn follow(&mut self, id: Id) {
        if !self.follows.contains(&id) {
            self.follows.push(id);
        }
    }
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// One field of a thing, once for each scope the question names.
    pub fn field(&self, thing: Id, field: Id) -> Result<Vec<FieldState>, Refusal> {
        self.named(thing)?;
        self.named(field)?;
        self.scopes
            .iter()
            .map(|scope| self.field_in(thing, field, *scope))
            .collect()
    }

    /// Every field that has something to say about a thing.
    pub fn state(&self, thing: Id) -> Result<Vec<FieldState>, Refusal> {
        let mut states = self.state_of_all(thing)?;
        states.retain(FieldState::says_something);
        Ok(states)
    }

    /// Every field in which there is a fact about a thing, also where nothing holds.
    pub fn state_of_all(&self, thing: Id) -> Result<Vec<FieldState>, Refusal> {
        self.named(thing)?;
        let mut fields = BTreeSet::new();
        for thing in self.merged(thing)? {
            for id in self.attached(thing, v::SUBJECT)? {
                fields.extend(self.held(id)?.one(v::FIELD));
            }
        }
        let mut states = vec![];
        for scope in &self.scopes {
            for field in &fields {
                states.push(self.field_in(thing, *field, *scope)?);
            }
        }
        Ok(states)
    }

    /// The scopes that were not asked about in which a fact about a thing holds now, of one field or of any.
    pub fn other_scopes(&self, thing: Id, field: Option<Id>) -> Result<Vec<Id>, Refusal> {
        self.named(thing)?;
        let mut found = BTreeSet::new();
        for thing in self.merged(thing)? {
            for id in self.attached(thing, v::SUBJECT)? {
                let of = self.held(id)?.one(v::FIELD);
                if of.is_none() || field.is_some_and(|field| of != Some(field)) {
                    continue;
                }
                for scope in self.scopes_of(id)? {
                    if self.scopes.contains(&Some(scope)) || found.contains(&scope) {
                        continue;
                    }
                    match self.holds(id, Some(scope)) {
                        Ok(true) => found.insert(scope),
                        // The moment that is asked about can be none of a story.
                        Ok(false) | Err(Refusal::NotOnTimeline { .. }) => continue,
                        Err(other) => return Err(other),
                    };
                }
            }
        }
        Ok(found.into_iter().collect())
    }

    /// The facts of a field that count and that its state does not give: what was corrected, what was removed, what
    /// ended, and what starts later. The oldest first (R1033).
    pub fn others(&self, thing: Id, state: &FieldState) -> Result<Others, Refusal> {
        let (field, scope) = (state.field, state.scope);
        let rule = self.schema.rule(field).0;
        let at = self.at(scope)?;
        let mut given: HashSet<Id> = state.summed.iter().copied().collect();
        if let Reading::Facts(facts) = &state.reading {
            given.extend(facts.iter().map(|one| one.fact.id));
        }
        let mut ids = BTreeSet::new();
        for thing in self.merged(thing)? {
            for id in self.facts(thing, v::SUBJECT, field)? {
                if !given.contains(&id) && self.counted(id)? && self.in_scope(id, scope)? {
                    ids.insert(id);
                }
            }
        }
        let placed = self.left(thing, field, scope)?.placed;
        let mut later: HashMap<i64, HashMap<Id, (Id, i64)>> = HashMap::new();
        let mut others = Others::default();
        for id in ids {
            if self.held(id)?.is_dropped() {
                others.history_dropped = true;
                continue;
            }
            let recording = self.recording(id)?.ok_or(Refusal::NotHeld(id))?;
            let mut other = Other {
                fact: (*self.held(id)?).clone(),
                source: self.taken(id)?.source.unwrap_or(recording.by),
                in_doubt: self.in_doubt(id, &recording)?,
                corrected_by: self.corrected_by(id)?,
                removed_by: vec![],
                ended_by: vec![],
                starts_later: false,
                recording,
            };
            if let Some(span) = self.span(id, scope)?.filter(|_| other.corrected_by.is_empty()) {
                other.starts_later = !span.started(at);
                // For a fact that starts later: what is there when it starts.
                let seen_at = at.max(span.starts);
                let mut enders = vec![];
                if rule == v::CURRENT {
                    let by_line = match later.entry(seen_at) {
                        std::collections::hash_map::Entry::Occupied(known) => known.into_mut(),
                        std::collections::hash_map::Entry::Vacant(new) => {
                            new.insert(self.ended_by_later(&placed, scope, seen_at, true)?)
                        }
                    };
                    enders = self.followers(id, scope, seen_at, usize::MAX)?;
                    let first = enders.iter().map(|(_, starts)| *starts).min();
                    if let Some(by) = by_line.get(&id) {
                        // What follows it says so itself. A later fact counts when it came before that.
                        if first.is_none_or(|first| by.1 < first) {
                            enders = vec![*by];
                        }
                    }
                }
                let ended = enders.iter().map(|(_, starts)| *starts).min();
                // One of a sum, or read as every, has no ender. Its own end can come first.
                if let Some(ended) = ended.filter(|ended| !span.over(*ended)) {
                    let was_removed = self.is_removed(id, scope, ended.max(span.starts))?;
                    if !was_removed {
                        other.ended_by = enders.iter().map(|(id, _)| *id).collect();
                    }
                }
                let reached_its_end = match span.ends.filter(|_| span.over(at)) {
                    Some(end) => !self.is_removed(id, scope, end)?,
                    None => false,
                };
                if other.ended_by.is_empty() && !reached_its_end {
                    other.removed_by = self.removed_by(id, scope, seen_at)?;
                    // The removal is over, and what ended the fact meanwhile still does.
                    if other.removed_by.is_empty() {
                        other.ended_by = enders.into_iter().map(|(id, _)| id).collect();
                    }
                }
            }
            others.facts.push(other);
        }
        Ok(others)
    }

    pub(crate) fn field_in(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<FieldState, Refusal> {
        let (rule, rule_unusable) = self.schema.rule(field);
        let at = self.at(scope)?;
        let left = self.left(thing, field, scope)?;
        let mut history_dropped = false;
        let mut ids = vec![];
        // What was removed is not given, whatever the rule (R1032).
        if rule == v::CURRENT {
            for (id, ended_by) in self.sift(&left.placed, scope, at)? {
                match ended_by {
                    None => ids.push(id),
                    Some(by) => history_dropped |= self.held(by)?.is_dropped(),
                }
            }
        } else {
            let own_end = rule == v::SUM;
            for (id, span) in &left.placed {
                if span.started(at) && !(own_end && span.over(at)) && !self.is_removed(*id, scope, at)? {
                    ids.push(*id);
                }
            }
        }
        let mut standing = vec![];
        for id in ids {
            let fact = self.held(id)?;
            if fact.is_dropped() {
                history_dropped = true;
                continue;
            }
            let recording = self.recording(id)?.ok_or(Refusal::NotHeld(id))?;
            let in_doubt = self.in_doubt(id, &recording)?;
            let source = self.taken(id)?.source.unwrap_or(recording.by);
            standing.push(Standing {
                fact: (*fact).clone(),
                recording,
                source,
                in_doubt,
            });
        }
        let (mut summed, mut total_in_doubt) = (vec![], vec![]);
        let reading = if rule == v::SUM && !standing.is_empty() {
            summed.extend(standing.iter().map(|one| one.fact.id));
            total_in_doubt.extend(standing.iter().filter(|one| one.in_doubt).map(|one| one.fact.id));
            self.total(&summed)?
        } else {
            Reading::Facts(standing)
        };
        Ok(FieldState {
            field,
            scope,
            reading,
            rule_unusable,
            summed,
            total_in_doubt,
            unplaced: left.unplaced,
            history_dropped,
        })
    }

    /// Steps 1 to 3: gather, keep what counts, and leave out what is corrected.
    fn left(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<Left, Refusal> {
        let mut ids = BTreeSet::new();
        for thing in self.merged(thing)? {
            for id in self.facts(thing, v::SUBJECT, field)? {
                if self.stands(id)? && self.in_scope(id, scope)? {
                    ids.insert(id);
                }
            }
        }
        let mut left = Left {
            placed: vec![],
            unplaced: vec![],
        };
        for id in ids {
            match self.span(id, scope)? {
                Some(span) => left.placed.push((id, span)),
                None => left.unplaced.push(id),
            }
        }
        Ok(left)
    }

    /// Step 4 for "current": each fact that has started, was not removed, and has not reached its own end, with the fact
    /// that ended it.
    fn sift(&self, placed: &[(Id, Span)], scope: Option<Id>, at: i64) -> Result<Vec<(Id, Option<Id>)>, Refusal> {
        let ended_by_later = self.ended_by_later(placed, scope, at, false)?;
        let mut sifted = vec![];
        for (id, _) in placed.iter().filter(|(_, span)| span.started(at) && !span.over(at)) {
            if self.is_removed(*id, scope, at)? {
                continue;
            }
            let by = match ended_by_later.get(id) {
                Some((by, _)) => Some(*by),
                None => self.ended_by_follower(*id, scope, at)?,
            };
            sifted.push((*id, by));
        }
        Ok(sifted)
    }

    /// The facts that a later one of the same source and the same line has ended, each with one that did, and its start:
    /// the last one, or the `nearest`.
    fn ended_by_later(
        &self,
        placed: &[(Id, Span)],
        scope: Option<Id>,
        at: i64,
        nearest: bool,
    ) -> Result<HashMap<Id, (Id, i64)>, Refusal> {
        let mut lines: HashMap<(Option<Id>, Option<Id>), Vec<Place>> = HashMap::new();
        for (id, span) in placed.iter().filter(|(_, span)| span.started(at)) {
            // What was cancelled before it started ends nothing, and is not there to be ended.
            if !self.never_started(*id, scope, *span)? {
                let line = (self.taken(*id)?.source, self.line_of_values(*id)?);
                lines
                    .entry(line)
                    .or_default()
                    .push(self.place_in_line(*id, scope, *span)?);
            }
        }
        let mut ended = HashMap::new();
        for places in lines.values_mut() {
            places.sort_by_key(|place| std::cmp::Reverse(place.order));
            for earlier in places.iter() {
                let end = places.partition_point(|later| later.order > earlier.order);
                let ends = |later: &&Place| later.ends(earlier);
                let later = match nearest {
                    true => places[..end].iter().rfind(ends),
                    false => places[..end].iter().find(ends),
                };
                if let Some(later) = later {
                    ended.insert(earlier.id, (later.id, later.order.0));
                }
            }
        }
        Ok(ended)
    }

    /// What took the place of a datum directly: what replaced or followed it, or what it replaced, and the fact of its
    /// line that ended it. Some of it may not count, or hold.
    pub(crate) fn taken_over_by(&self, datum: &Datum, scope: Option<Id>) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        for one in &self.taken(datum.id)?.chain {
            for role in [v::REPLACES, v::FOLLOWS] {
                found.extend(self.attached(*one, role)?);
            }
        }
        found.extend(self.ended_in_its_line(datum, scope)?);
        found.retain(|one| *one != datum.id);
        Ok(found)
    }

    /// The fact of its line that has ended a fact by now, or for one that is planned, by when it starts (R213).
    fn ended_in_its_line(&self, datum: &Datum, scope: Option<Id>) -> Result<Option<Id>, Refusal> {
        let (Some(thing), Some(field)) = (datum.one(v::SUBJECT), datum.one(v::FIELD)) else {
            return Ok(None);
        };
        if self.schema.rule(field).0 != v::CURRENT {
            return Ok(None);
        }
        let starts = self.span(datum.id, scope)?.map_or(i64::MIN, |span| span.starts);
        // All facts of a long line are asked about one after the other, so the field is looked at once.
        let key = (thing, field, scope, self.at(scope)?.max(starts));
        if let Some(ended) = self.ended.borrow().get(&key) {
            return Ok(ended.get(&datum.id).copied());
        }
        let placed = self.left(thing, field, scope)?.placed;
        let ended = self.ended_by_later(&placed, scope, key.3, false)?;
        let ended: HashMap<Id, Id> = ended.into_iter().map(|(id, (by, _))| (id, by)).collect();
        let by = ended.get(&datum.id).copied();
        self.ended.borrow_mut().insert(key, Rc::new(ended));
        Ok(by)
    }

    /// Whether a datum that stands is still to come there, and nothing cancelled or took the place of it.
    pub(crate) fn is_still_to_come(&self, datum: &Datum, scope: Option<Id>, span: Span) -> Result<bool, Refusal> {
        let id = datum.id;
        Ok(!span.started(self.at(scope)?)
            && !self.is_removed(id, scope, span.starts)?
            && self.followers(id, scope, span.starts, 1)?.is_empty()
            && self.ended_in_its_line(datum, scope)?.is_none())
    }

    /// The facts that currently hold for a field, as "what connects this?" needs them.
    pub(super) fn currently(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<Rc<HashSet<Id>>, Refusal> {
        let key = (thing, field, scope);
        if let Some(ids) = self.current.borrow().get(&key) {
            return Ok(ids.clone());
        }
        let left = self.left(thing, field, scope)?;
        let sifted = self.sift(&left.placed, scope, self.at(scope)?)?;
        let ids = Rc::new(
            sifted
                .into_iter()
                .filter(|(_, by)| by.is_none())
                .map(|(id, _)| id)
                .collect::<HashSet<_>>(),
        );
        self.current.borrow_mut().insert(key, ids.clone());
        Ok(ids)
    }

    fn place_in_line(&self, id: Id, scope: Option<Id>, span: Span) -> Result<Place, Refusal> {
        let capture = |id| Ok::<_, Refusal>(self.recording(id)?.map_or(id, |recording| recording.id));
        let chain = self.taken(id)?.chain.clone();
        let first = self.first(id)?;
        let mut beside = HashSet::new();
        for one in &chain {
            beside.extend(self.held(*one)?.all(v::ADDED_BESIDE));
        }
        let mut overtaken_by = None;
        for (by, _) in self.followers(id, scope, span.starts, usize::MAX)? {
            for one in &self.taken(by)?.chain {
                if self
                    .held(*one)?
                    .all(v::ADDED_BESIDE)
                    .any(|beside| chain.contains(&beside))
                {
                    overtaken_by = Some(overtaken_by.map_or(*one, |known: Id| known.min(*one)));
                }
            }
        }
        Ok(Place {
            id,
            overtaken_by,
            chain: chain.into_iter().collect(),
            beside,
            captures: [capture(id)?, capture(first)?],
            order: (span.starts, first),
        })
    }

    /// Whether a fact came from one that it follows, because the edit that made it, or what it replaced, named that one.
    /// It can follow others too, only to overtake them (R1036).
    fn came_from_it(&self, id: Id, followed: Id) -> Result<bool, Refusal> {
        for one in &self.taken(id)?.chain {
            let datum = self.held(*one)?;
            let is_named = datum.one(v::REPLACES).is_none() && datum.one(v::FOLLOWS) == Some(followed);
            let overtakes = datum.connects(Some(v::ADDED_BESIDE), followed);
            if is_named || datum.connects(Some(v::FOLLOWS), followed) && !overtakes {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Everything that came from a fact, or from one that it replaced, through any number of steps, and what overtook the
    /// fact itself, since that ended it. With `overtaken_too`, also what overtook one of those.
    fn came_from(&self, id: Id, overtaken_too: bool) -> Result<HashSet<Id>, Refusal> {
        let own = self.taken(id)?.chain.clone();
        let mut next = own.clone();
        let mut found = HashSet::new();
        while let Some(at) = next.pop() {
            let mut later = self.attached(at, v::REPLACES)?;
            for one in self.attached(at, v::FOLLOWS)? {
                if overtaken_too || own.contains(&at) || self.came_from_it(one, at)? {
                    later.push(one);
                }
            }
            next.extend(later.into_iter().filter(|one| found.insert(*one)));
        }
        Ok(found)
    }

    /// What an edit of a fact has to say so that the new one takes the place of that value, and of no other, from its
    /// start on (R1021, R1036, R1037).
    pub(crate) fn taking_the_place(&self, edit: &Taking) -> Result<Stated, Refusal> {
        let mut stated = Stated::default();
        // A program can name a fact that was corrected. What stands is what is changed.
        let mut named = edit.named;
        if !edit.replaces && self.is_corrected(named)? {
            for one in self.corrected_by(named)? {
                if self.held(one)?.is_fact() {
                    named = one;
                }
            }
        }
        let taken = self.taken(named)?;
        let line = self.line_of_values(named)?;
        let later = self.came_from(named, false)?;
        // What overtook a plan for the named value is there from its start on in the place of that plan.
        let later_by_plan = self.came_from(named, true)?;
        let scopes: Vec<Option<Id>> = match taken.scopes.as_slice() {
            [] => vec![None],
            all => all.iter().copied().map(Some).collect(),
        };
        for scope in scopes {
            let now = self.at(scope)?;
            let starts = match edit.starts {
                Starts::Now => Some(now + 1),
                Starts::At(point) => self.place(point, scope)?,
                Starts::On(date) => Some(date),
                Starts::AsBefore => self.span(named, scope)?.map(|span| span.starts),
            };
            let (Some(starts), Some(span)) = (starts, self.span(named, scope)?) else {
                continue;
            };
            let old = self.place_in_line(named, scope, span)?;
            // It comes after all that is recorded, or in the place of what it replaces.
            let new = match edit.replaces {
                true => Place {
                    id: Id::AFTER_ALL,
                    captures: [Id::AFTER_ALL, old.captures[1]],
                    order: (starts, old.order.1),
                    overtaken_by: None,
                    ..old.clone()
                },
                false => Place {
                    id: Id::AFTER_ALL,
                    chain: HashSet::new(),
                    beside: HashSet::new(),
                    captures: [Id::AFTER_ALL; 2],
                    order: (starts, Id::AFTER_ALL),
                    overtaken_by: None,
                },
            };
            let current = self.currently(edit.thing, edit.field, scope)?;
            // Two that hold now both did not take the place of each other, whatever they came from. Nor did what each was.
            let mut beside = HashSet::new();
            if current.contains(&named) {
                for one in current.iter().filter(|one| **one != named) {
                    beside.extend(self.taken(*one)?.chain.iter().copied());
                }
            }
            // It takes over all that was there up to now, or to the start of what is planned. One that had ended already
            // takes nothing from what ended it.
            let until = match current.contains(&named) {
                true => now,
                false if !span.started(now) && self.ended_by_follower(named, scope, now)?.is_some() => i64::MIN,
                false => span.starts,
            };
            // A plan that is moved up never holds, whoever said it.
            let is_moved_up = !edit.replaces && !span.started(now) && old.comes_after(&new);
            if is_moved_up || taken.source == edit.source && !edit.replaces && old.comes_after(&new) {
                stated.beside(named);
            }
            let mut never_holds = false;
            for (_, from) in self.followers(edit.named, scope, starts, usize::MAX)? {
                never_holds |= edit.replaces && from <= starts;
            }
            for (id, other) in self.left(edit.thing, edit.field, scope)?.placed {
                let its = self.taken(id)?;
                // The plan of somebody else, moved up, ends what it would have ended.
                if is_moved_up
                    && its.source == taken.source
                    && its.source != edit.source
                    && current.contains(&id)
                    && self.line_of_values(id)? == line
                    && old.comes_after(&self.place_in_line(id, scope, other)?)
                {
                    stated.follow(id);
                }
                if its.source != edit.source
                    || self.line_of_values(id)? != line
                    || self.never_started(id, scope, other)?
                    || !its.chain.iter().all(|one| !old.chain.contains(one))
                {
                    continue;
                }
                let place = self.place_in_line(id, scope, other)?;
                let was_ended = taken.source == edit.source && old.ends(&place);
                let is_plan = !other.started(now) && later_by_plan.contains(&id);
                // While the named value holds, nothing that has started took its place for good.
                let took_nothing = current.contains(&named) && other.started(now);
                let came_later = !took_nothing && (later.contains(&id) || is_plan);
                let is_related = was_ended
                    || taken.source == edit.source && place.ends(&old)
                    || taken.follows.iter().any(|one| its.chain.contains(one));
                let is_there = current.contains(&id) || !other.started(now);
                if came_later {
                    // What the named value gave way to does not end with a new start of that one.
                    if never_holds && new.comes_after(&place) {
                        stated.beside(id);
                    }
                } else if is_there && !is_related {
                    // The named value stood beside this one, so the new one does too.
                    if new.comes_after(&place) || place.comes_after(&new) {
                        stated.beside(id);
                    }
                } else if other.starts <= until {
                    if place.comes_after(&new) {
                        stated.beside(id);
                        stated.follow(id);
                    } else if was_ended && !new.comes_after(&place) {
                        stated.follow(id);
                    }
                }
            }
            // What the named value came from, whoever said it, would hold beside the new one where that starts earlier.
            let mut next = vec![named];
            let mut seen = HashSet::new();
            while let Some(later) = next.pop() {
                if !seen.insert(later) || self.span(later, scope)?.is_none_or(|span| span.starts <= starts) {
                    continue;
                }
                for before in &self.taken(later)?.follows {
                    if self.held(*before)?.one(v::FIELD) == Some(edit.field) && !beside.contains(before) {
                        stated.follow(*before);
                        // What stands for it now, when it was corrected.
                        let mut standing = vec![*before];
                        if self.is_corrected(*before)? {
                            standing = self.corrected_by(*before)?;
                        }
                        for one in standing {
                            // One that has not started never holds then, whoever said it.
                            let is_own = self.taken(one)?.source == edit.source;
                            let is_in_line = self.held(one)?.is_fact() && self.line_of_values(one)? == line;
                            let is_in_the_way = |span: &Span| is_in_line && (is_own || !span.started(now));
                            if let Some(span) = self.span(one, scope)?.filter(is_in_the_way) {
                                if self.place_in_line(one, scope, span)?.comes_after(&new) {
                                    stated.beside(one);
                                }
                            }
                        }
                        if self.came_from_it(later, *before)? {
                            next.push(*before);
                        }
                    }
                }
            }
        }
        // A replacement takes over what the replaced one follows, unless it says itself what it follows.
        if edit.replaces {
            stated.follows.retain(|one| !taken.follows.contains(one));
            if !stated.follows.is_empty() {
                stated.follows.splice(0..0, taken.follows.iter().copied());
            }
        }
        stated.follows.retain(|one| *one != edit.named);
        Ok(stated)
    }

    pub(crate) fn in_doubt(&self, id: Id, recording: &Recording) -> Result<bool, Refusal> {
        let mut settled = recording.id;
        for confirmation in self.attached(id, v::CONFIRMS)? {
            if self.stands(confirmation)? {
                settled = settled.max(
                    self.recording(confirmation)?
                        .map_or(confirmation, |recording| recording.id),
                );
            }
        }
        for cause in &self.taken(id)?.because {
            for correction in self.correctors(*cause)? {
                if self.stands(correction)?
                    && self
                        .recording(correction)?
                        .is_some_and(|recording| recording.id > settled)
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// What these facts add up to.
    pub(crate) fn total(&self, facts: &[Id]) -> Result<Reading, Refusal> {
        let (mut whole, mut fraction, mut missing) = (Some(0i64), 0f64, vec![]);
        for id in facts {
            let fact = self.held(*id)?;
            let content = match (fact.is_erased(), fact.one(v::VALUE)) {
                (false, Some(value)) => self.held(value)?.content().cloned(),
                _ => fact.content().cloned(),
            };
            match content {
                Some(Content::Whole(number)) => {
                    whole = whole.and_then(|sum| sum.checked_add(number));
                    fraction += number as f64;
                }
                Some(Content::Fraction(number)) => {
                    whole = None;
                    fraction += number;
                }
                _ => missing.push(fact.id),
            }
        }
        if !missing.is_empty() {
            return Ok(Reading::NoTotal(missing));
        }
        Ok(Reading::Total(
            whole.map_or(Content::Fraction(fraction), Content::Whole),
        ))
    }
}
