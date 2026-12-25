//! What holds for a thing: the five steps of state.

use super::{
    reader::{Line, Span},
    Network, Reader, Refusal,
};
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
        #[derive(Clone)]
        struct Place {
            id: Id,
            chain: HashSet<Id>,
            captures: [Id; 2],
            order: (i64, Id),
        }
        let mut lines: HashMap<(Option<Id>, Option<Line>), Vec<Place>> = HashMap::new();
        for (id, span) in placed.iter().filter(|(_, span)| span.started(at)) {
            // What was cancelled before it started ends nothing, and is not there to be ended.
            if self.never_started(*id, scope, *span)? {
                continue;
            }
            let taken = self.taken(*id)?;
            let first = self.first(*id)?;
            let capture = |id| Ok::<_, Refusal>(self.recording(id)?.map_or(id, |recording| recording.id));
            let line = self.line_of_values(*id)?;
            // One that was followed from no later than its own start never held either. In a line of plain facts it ends
            // others all the same when a plain fact followed it, as in 0.1.0 (R1019).
            let mut never_held = false;
            for (by, _) in self.followers(*id, scope, span.starts, usize::MAX)? {
                never_held |= line.is_some() || self.line_of_values(by)?.is_some();
            }
            if never_held {
                continue;
            }
            lines.entry((taken.source, line)).or_default().push(Place {
                id: *id,
                chain: taken.chain.iter().copied().collect(),
                captures: [capture(*id)?, capture(first)?],
                order: (span.starts, first),
            });
        }
        // Plain facts are also of the line that began when one of their origin was said beside others.
        if lines.keys().any(|(_, line)| matches!(line, Some(Line::After(_)))) {
            let plain: Vec<(Option<Id>, Vec<Place>)> = lines
                .iter()
                .filter(|((_, line), _)| line.is_none())
                .map(|((source, _), places)| (*source, places.clone()))
                .collect();
            for (source, places) in plain {
                for place in places {
                    let line = Some(Line::After(self.origin(place.id)?));
                    if let Some(places) = lines.get_mut(&(source, line)) {
                        if self.followers(place.id, scope, place.order.0, 1)?.is_empty() {
                            places.push(place);
                        }
                    }
                }
            }
        }
        let mut ended: HashMap<Id, (Id, i64)> = HashMap::new();
        for places in lines.values_mut() {
            places.sort_by_key(|place| std::cmp::Reverse(place.order));
            for earlier in places.iter() {
                let end = places.partition_point(|later| later.order > earlier.order);
                let ends = |later: &&Place| {
                    // One capture gives no order in time to facts that start together.
                    let starts_later = later.order.0 > earlier.order.0;
                    let is_apart = later.captures[0] != earlier.captures[0] && later.captures[1] != earlier.captures[1];
                    (starts_later || is_apart) && later.chain.is_disjoint(&earlier.chain)
                };
                let later = match nearest {
                    true => places[..end].iter().rfind(ends),
                    false => places[..end].iter().find(ends),
                };
                let Some(later) = later else { continue };
                // One that is in two lines can be ended in both.
                let by = (later.id, later.order.0);
                let known = ended.entry(earlier.id).or_insert(by);
                let (new, old) = ((by.1, by.0), (known.1, known.0));
                if if nearest { new < old } else { new > old } {
                    *known = by;
                }
            }
        }
        Ok(ended)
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

    /// Whether another fact of the same source and the same line as this one holds now, and came about without the value
    /// that this one is of. A new one that only follows this one would end it too.
    pub(crate) fn has_company(&self, id: Id, thing: Id, field: Id, source: Id) -> Result<bool, Refusal> {
        let (line, origin) = (self.line_of_values(id)?, self.origin(id)?);
        let scopes: Vec<Option<Id>> = match self.scopes_of(id)? {
            none if none.is_empty() => vec![None],
            all => all.into_iter().map(Some).collect(),
        };
        for scope in scopes {
            for one in self.currently(thing, field, scope)?.iter() {
                if *one != id
                    && self.taken(*one)?.source == Some(source)
                    && self.line_of_values(*one)? == line
                    && self.origin(*one)? != origin
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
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
