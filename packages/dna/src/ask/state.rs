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

/// What is left of a field after the first three steps, with where each fact stands.
struct Left {
    placed: Vec<(Id, Span)>,
    unplaced: Vec<Id>,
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
                let state = self.field_in(thing, *field, *scope)?;
                if state.reading != Reading::Facts(vec![]) || !state.unplaced.is_empty() || state.history_dropped {
                    states.push(state);
                }
            }
        }
        Ok(states)
    }

    pub(crate) fn field_in(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<FieldState, Refusal> {
        let (rule, rule_unusable) = self.schema.rule(field);
        let at = self.at(scope)?;
        let left = self.left(thing, field, scope)?;
        let mut history_dropped = false;
        let mut ids = vec![];
        if rule == v::CURRENT {
            for (id, ended_by) in self.sift(&left.placed, scope, at)? {
                match ended_by {
                    None => ids.push(id),
                    Some(by) => history_dropped |= self.held(by)?.is_dropped(),
                }
            }
        } else {
            let own_end = rule == v::SUM;
            ids.extend(
                left.placed
                    .iter()
                    .filter(|(_, span)| span.started(at) && !(own_end && span.over(at)))
                    .map(|(id, _)| id),
            );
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

    /// Step 4 for "current": each fact that has started and not reached its own end, with the fact that ended it.
    fn sift(&self, placed: &[(Id, Span)], scope: Option<Id>, at: i64) -> Result<Vec<(Id, Option<Id>)>, Refusal> {
        struct Place {
            id: Id,
            chain: HashSet<Id>,
            captures: [Id; 2],
            order: (i64, Id),
            beside: bool,
            /// The first of each chain that it follows.
            follows: HashSet<Id>,
        }
        let mut sources: HashMap<Option<Id>, Vec<Place>> = HashMap::new();
        for (id, span) in placed.iter().filter(|(_, span)| span.started(at)) {
            let taken = self.taken(*id)?;
            let first = *taken.chain.last().unwrap_or(id);
            let capture = |id| Ok::<_, Refusal>(self.recording(id)?.map_or(id, |recording| recording.id));
            let mut follows = HashSet::new();
            for followed in &taken.follows {
                follows.insert(*self.taken(*followed)?.chain.last().unwrap_or(followed));
            }
            sources.entry(taken.source).or_default().push(Place {
                id: *id,
                chain: taken.chain.iter().copied().collect(),
                captures: [capture(*id)?, capture(first)?],
                order: (span.starts, first),
                beside: taken.beside,
                follows,
            });
        }
        let mut ended_by_later: HashMap<Id, Id> = HashMap::new();
        for places in sources.values_mut() {
            places.sort_by_key(|place| std::cmp::Reverse(place.order));
            for earlier in places.iter() {
                let later = places
                    .iter()
                    .take_while(|later| later.order > earlier.order)
                    .find(|later| {
                        // One capture gives no order in time to facts that start together.
                        let starts_later = later.order.0 > earlier.order.0;
                        let is_apart =
                            later.captures[0] != earlier.captures[0] && later.captures[1] != earlier.captures[1];
                        // One that was said beside the others ends another that follows the same fact, and one that was
                        // captured after it, not beside, and that starts earlier in the world (D147).
                        let takes_place = !later.beside
                            || !later.follows.is_disjoint(&earlier.follows)
                            || (!earlier.beside && starts_later && earlier.captures[1] > later.captures[1]);
                        (starts_later || is_apart) && takes_place && later.chain.is_disjoint(&earlier.chain)
                    });
                if let Some(later) = later {
                    ended_by_later.insert(earlier.id, later.id);
                }
            }
        }
        let mut sifted = vec![];
        for (id, _) in placed.iter().filter(|(_, span)| span.started(at) && !span.over(at)) {
            let by = match ended_by_later.get(id) {
                Some(by) => Some(*by),
                None => self.ended_by_follower(*id, scope, at)?,
            };
            sifted.push((*id, by));
        }
        Ok(sifted)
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
