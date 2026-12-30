//! What holds for a thing: the five steps of state.

use super::{
    line::{Lines, Place, Which},
    reader::{InField, InScopes, Span},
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

/// Which of the facts that a state does not give are asked about.
#[derive(Clone, Copy)]
enum Those<'a> {
    All,
    Planned,
    Only(&'a [Id]),
}

/// What is left of a field after the first three steps, with where each fact stands.
pub(super) struct Left {
    placed: Vec<(Id, Span)>,
    unplaced: Vec<Id>,
}

/// By what a datum, or one that it replaced, was replaced or followed.
#[derive(Clone, Copy, PartialEq)]
enum By {
    None,
    Only(Id),
    Several,
}

impl By {
    fn and(self, other: Id) -> By {
        match self {
            By::None => By::Only(other),
            By::Only(one) if one == other => self,
            _ => By::Several,
        }
    }
}

/// What was told of the datums of a chain, so that each of them is looked at once however many follow.
#[derive(Default)]
pub(crate) struct TakenOver(HashMap<Id, By>);

impl FieldState {
    pub fn says_something(&self) -> bool {
        self.reading != Reading::Facts(vec![]) || !self.unplaced.is_empty() || self.history_dropped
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
        self.field_of_shown(thing, field)
    }

    /// The same of a thing and a field that the view has already. Such a thing need not count as named, and with each one that
    /// does, all that was worked out of what the view shows is worked out anew.
    pub fn field_of_shown(&self, thing: Id, field: Id) -> Result<Vec<FieldState>, Refusal> {
        self.scopes
            .iter()
            .map(|scope| self.named_field_in(thing, field, *scope))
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
        let mut states = vec![];
        for (scope, field) in self.fields_in_scopes(thing, None)? {
            states.push(self.field_in(thing, field, scope)?);
        }
        Ok(states)
    }

    /// The fields that have a fact about a thing, or the one that is named, once for each scope that is asked about.
    pub fn fields_in_scopes(&self, thing: Id, field: Option<Id>) -> Result<Vec<(Option<Id>, Id)>, Refusal> {
        self.named(thing)?;
        let mut fields = BTreeSet::new();
        match field {
            Some(field) => {
                self.named(field)?;
                fields.insert(field);
            }
            None => {
                for &thing in self.all_merged(thing)?.iter() {
                    fields.extend(self.network.fields_about(thing)?);
                }
            }
        }
        let scopes = self.scopes.iter();
        Ok(scopes
            .flat_map(|scope| fields.iter().map(|field| (*scope, *field)))
            .collect())
    }

    /// The scopes that were not asked about in which a fact about a thing holds now, of one field or of any.
    pub fn other_scopes(&self, thing: Id, field: Option<Id>) -> Result<Vec<Id>, Refusal> {
        self.named(thing)?;
        let mut found = BTreeSet::new();
        for &thing in self.all_merged(thing)?.iter() {
            let facts = match field {
                Some(field) => self.facts(thing, v::SUBJECT, field)?,
                // A plain one is in no scope, so a thing with many of them need not be read as a whole.
                None => {
                    let (all, _) = self.network.linking(
                        thing,
                        v::SUBJECT,
                        usize::MAX - 1,
                        Some(super::Which::Only(super::Made::Fact)),
                    )?;
                    let mut facts = vec![];
                    for one in all.iter().filter(|one| !one.is_plain) {
                        if self.held(one.datum)?.one(v::FIELD).is_some() {
                            facts.push(one.datum);
                        }
                    }
                    facts
                }
            };
            for id in facts {
                for scope in self.scopes_of(id)? {
                    if self.scopes.contains(&Some(scope)) || found.contains(&scope) {
                        continue;
                    }
                    match self.is_given_and_holds(id, Some(scope)) {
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

    /// The facts of a field that are given and that its state does not give: what was corrected, what was removed, what
    /// ended, and what starts later. The oldest first (R1033). The state has to be read after `for_history`. Otherwise a
    /// fact that holds, and that only the history shows, is in neither.
    pub fn others(&self, thing: Id, state: &FieldState) -> Result<Others, Refusal> {
        self.others_that(thing, state, Those::All)
    }

    /// The same of only these facts.
    pub fn others_of(&self, thing: Id, state: &FieldState, only: &[Id]) -> Result<Others, Refusal> {
        self.others_that(thing, state, Those::Only(only))
    }

    /// Only those of the others that start later and still stand (R1111).
    pub fn planned(&self, thing: Id, state: &FieldState) -> Result<Others, Refusal> {
        let mut others = self.others_that(thing, state, Those::Planned)?;
        others
            .facts
            .retain(|one| one.corrected_by.is_empty() && one.removed_by.is_empty() && one.ended_by.is_empty());
        Ok(others)
    }

    fn others_that(&self, thing: Id, state: &FieldState, those: Those<'_>) -> Result<Others, Refusal> {
        let (field, scope) = (state.field, state.scope);
        if matches!(those, Those::All) {
            self.for_history();
        }
        let rule = self.schema.rule(field).0;
        let at = self.at(scope)?;
        let mut given: HashSet<Id> = state.summed.iter().copied().collect();
        if let Reading::Facts(facts) = &state.reading {
            given.extend(facts.iter().map(|one| one.fact.id));
        }
        let mut ids = BTreeSet::new();
        for &thing in self.all_merged(thing)?.iter() {
            for id in self.facts(thing, v::SUBJECT, field)? {
                if given.contains(&id) || !self.is_given(id)? || !self.in_scope(id, scope)? {
                    continue;
                }
                // What became of a fact takes longer to find than whether it is asked about.
                let is_asked = match those {
                    Those::All => true,
                    // Of these, only that there are some is told.
                    _ if self.held(id)?.is_dropped() => true,
                    Those::Planned => self.is_to_come(id, scope, at)?,
                    Those::Only(only) => only.contains(&id),
                };
                if is_asked {
                    ids.insert(id);
                }
            }
        }
        let lines = match rule == v::CURRENT {
            true => self.lines(thing, field, scope)?,
            false => Rc::default(),
        };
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
                    enders = self.followers(id, scope, seen_at, usize::MAX)?;
                    let first = enders.iter().map(|(_, starts)| *starts).min();
                    if let Some(by) = self.ended_in(&lines, id, seen_at, Which::Nearest)? {
                        // What follows it says so itself. A later fact counts when it came before that.
                        if first.is_none_or(|first| by.1 < first) {
                            enders = vec![by];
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

    /// Whether it starts later than this and was not recorded wrongly.
    fn is_to_come(&self, id: Id, scope: Option<Id>, at: i64) -> Result<bool, Refusal> {
        let starts_later = self.span(id, scope)?.is_some_and(|span| !span.started(at));
        Ok(starts_later && self.last_corrected(id)?.is_none())
    }

    /// The same of a field, by their identity. It is remembered, because a search asks for one after the other.
    pub(super) fn others_in(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<Rc<HashMap<Id, Other>>, Refusal> {
        let key = self.in_field(thing, field, scope)?;
        if let Some(others) = self.others.borrow().get(&key) {
            return Ok(others.clone());
        }
        self.for_history();
        let others = self.others(thing, &self.field_in(thing, field, scope)?)?;
        let others = Rc::new(others.facts.into_iter().map(|one| (one.fact.id, one)).collect());
        self.others.borrow_mut().insert(key, Rc::clone(&others));
        Ok(others)
    }

    /// One field of a thing for a question that names the field. It has who recorded the thing in the field `dna:by` (R1330).
    pub(crate) fn named_field_in(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<FieldState, Refusal> {
        let mut state = self.field_in(thing, field, scope)?;
        if let (v::BY, Reading::Facts(facts)) = (field, &mut state.reading) {
            facts.splice(0..0, self.recorders(thing)?);
        }
        Ok(state)
    }

    pub(crate) fn field_in(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<FieldState, Refusal> {
        let key = self.in_field(thing, field, scope)?;
        if let Some(state) = self.states.borrow().get(&key) {
            return Ok((**state).clone());
        }
        let state = self.read_field(thing, field, scope)?;
        // An answer can name each of those that were merged, and asks for the name of each.
        if self.all_merged(thing)?.len() > 1 {
            self.states.borrow_mut().insert(key, Rc::new(state.clone()));
        }
        Ok(state)
    }

    /// The same for all that were merged with the thing.
    fn in_field(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<InField, Refusal> {
        Ok((self.all_merged(thing)?[0], field, scope))
    }

    fn read_field(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<FieldState, Refusal> {
        let (rule, rule_unusable) = self.schema.rule(field);
        let at = self.at(scope)?;
        let left = self.left(thing, field, scope)?;
        let mut history_dropped = false;
        let mut ids = vec![];
        // What was removed is not given, whatever the rule (R1032).
        if rule == v::CURRENT {
            for (id, ended_by) in self.sift(&left.placed, &*self.lines(thing, field, scope)?, scope, at)? {
                // What holds was worked out from every fact of the field, whether or not it is shown.
                match ended_by {
                    _ if !self.is_given(id)? => {}
                    None => ids.push(id),
                    Some(by) => history_dropped |= self.held(by)?.is_dropped(),
                }
            }
        } else {
            let own_end = rule == v::SUM;
            for (id, span) in &left.placed {
                if self.is_given(*id)?
                    && span.started(at)
                    && !(own_end && span.over(at))
                    && !self.is_removed(*id, scope, at)?
                {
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
        let mut unplaced = vec![];
        for id in &left.unplaced {
            if self.is_given(*id)? {
                unplaced.push(*id);
            }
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
            unplaced,
            history_dropped,
        })
    }

    /// Steps 1 to 3: gather, and keep what stands. Whether it is shown is asked where the answer is made.
    fn left(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<Rc<Left>, Refusal> {
        let key = self.in_field(thing, field, scope)?;
        if let Some(left) = self.left.borrow().get(&key) {
            return Ok(left.clone());
        }
        let ids: BTreeSet<Id> = match self.standing(thing, field)?.get(&scope) {
            Some(ids) => ids.iter().copied().collect(),
            None => BTreeSet::new(),
        };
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
        let left = Rc::new(left);
        self.left.borrow_mut().insert(key, left.clone());
        Ok(left)
    }

    /// The facts of a field that stand, for each scope that they are of. They are gone through once, however many scopes
    /// are asked about.
    fn standing(&self, thing: Id, field: Id) -> Result<Rc<InScopes>, Refusal> {
        let key = self.in_field(thing, field, None)?;
        if let Some(standing) = self.standing.borrow().get(&key) {
            return Ok(standing.clone());
        }
        let mut standing = InScopes::new();
        for &thing in self.all_merged(thing)?.iter() {
            for id in self.facts(thing, v::SUBJECT, field)? {
                if !self.stands(id)? {
                    continue;
                }
                let scopes = self.scopes_of(id)?;
                if scopes.is_empty() {
                    standing.entry(None).or_default().push(id);
                }
                for scope in scopes {
                    standing.entry(Some(scope)).or_default().push(id);
                }
            }
        }
        let standing = Rc::new(standing);
        self.standing.borrow_mut().insert(key, standing.clone());
        Ok(standing)
    }

    /// Which facts of a field end which, whenever they start.
    fn lines(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<Rc<Lines>, Refusal> {
        let key = self.in_field(thing, field, scope)?;
        if let Some(lines) = self.ends.borrow().get(&key) {
            return Ok(lines.clone());
        }
        let lines = Rc::new(self.lines_of(&self.left(thing, field, scope)?.placed, scope)?);
        self.ends.borrow_mut().insert(key, lines.clone());
        Ok(lines)
    }

    /// Step 4 for "current": each fact that has started, was not removed, and has not reached its own end, with the fact
    /// that ended it.
    fn sift(
        &self,
        placed: &[(Id, Span)],
        lines: &Lines,
        scope: Option<Id>,
        at: i64,
    ) -> Result<Vec<(Id, Option<Id>)>, Refusal> {
        let mut sifted = vec![];
        for (id, _) in placed.iter().filter(|(_, span)| span.started(at) && !span.over(at)) {
            if self.is_removed(*id, scope, at)? {
                continue;
            }
            let by = match self.ended_in(lines, *id, at, Which::Last)? {
                Some((by, _)) => Some(by),
                None => self.ended_by_follower(*id, scope, at)?,
            };
            sifted.push((*id, by));
        }
        Ok(sifted)
    }

    /// What took the place of a datum directly: what replaced or followed it, or what it replaced, and the fact of its
    /// line that ended it. Some of it may not count, or hold. It leaves out what `known` was told before, and says whether
    /// there is any at all.
    pub(crate) fn taken_over_by(
        &self,
        datum: &Datum,
        scope: Option<Id>,
        known: &mut TakenOver,
    ) -> Result<(Vec<Id>, bool), Refusal> {
        let (mut new, mut way) = (vec![], vec![]);
        let mut next = Some(datum.id);
        let mut by = By::None;
        while let Some(one) = next {
            if let Some(known) = known.0.get(&one) {
                by = *known;
                break;
            }
            way.push(one);
            next = self.taken(one)?.before;
        }
        while let Some(one) = way.pop() {
            for role in [v::REPLACES, v::FOLLOWS] {
                for other in self.attached(one, role)? {
                    by = by.and(other);
                    new.push(other);
                }
            }
            known.0.insert(one, by);
        }
        if let Some(ended) = self.ended_in_its_line(datum, scope)? {
            by = by.and(ended);
            new.push(ended);
        }
        new.retain(|one| *one != datum.id);
        Ok((new, by != By::None && by != By::Only(datum.id)))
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
        let by_then = self.at(scope)?.max(starts);
        let by = self.ended_in(&*self.lines(thing, field, scope)?, datum.id, by_then, Which::Last)?;
        Ok(by.map(|(by, _)| by))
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
        let key = self.in_field(thing, field, scope)?;
        if let Some(ids) = self.current.borrow().get(&key) {
            return Ok(ids.clone());
        }
        let left = self.left(thing, field, scope)?;
        let lines = self.lines(thing, field, scope)?;
        let sifted = self.sift(&left.placed, &lines, scope, self.at(scope)?)?;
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

    /// Whether a fact came from one that it follows, because the edit that made it, or what it replaced, named that one.
    /// It can follow others too, only to overtake them (R1036).
    fn came_from_it(&self, id: Id, followed: Id) -> Result<bool, Refusal> {
        let (mut next, mut passed) = (self.taken(id)?.following, vec![]);
        let mut came = false;
        while let Some(at) = next {
            if let Some(known) = self.came_from.borrow().get(&(at, followed)) {
                came = *known;
                break;
            }
            passed.push((at, followed));
            let datum = self.held(at)?;
            let is_named = datum.one(v::REPLACES).is_none() && datum.one(v::FOLLOWS) == Some(followed);
            let overtakes = datum.connects(Some(v::ADDED_BESIDE), followed);
            if is_named || datum.connects(Some(v::FOLLOWS), followed) && !overtakes {
                came = true;
                break;
            }
            next = match self.taken(at)?.before {
                Some(before) => self.taken(before)?.following,
                None => None,
            };
        }
        let passed = passed.into_iter().map(|both| (both, came));
        self.came_from.borrow_mut().extend(passed);
        Ok(came)
    }

    /// Everything that came from a fact, or from one that it replaced, through any number of steps, and what overtook the
    /// fact itself, since that ended it. With `overtaken_too`, also what overtook one of those.
    fn came_from(&self, id: Id, overtaken_too: bool) -> Result<HashSet<Id>, Refusal> {
        let mut next = self.chain(id)?;
        let own: HashSet<Id> = next.iter().copied().collect();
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
        let follows = self.with_passed_over(&taken.follows)?;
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
                    of: None,
                    first: Id::AFTER_ALL,
                    beside: Rc::default(),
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
                    // The rest of a chain that meets another was taken in with that one.
                    let mut next = Some(*one);
                    while let Some(at) = next.filter(|at| beside.insert(*at)) {
                        next = self.taken(at)?.before;
                    }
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
            let is_moved_up = !edit.replaces && !span.started(now) && self.comes_after(&old, &new)?;
            if is_moved_up || taken.source == edit.source && !edit.replaces && self.comes_after(&old, &new)? {
                stated.beside(named);
            }
            let mut never_holds = false;
            for (_, from) in self.followers(edit.named, scope, starts, usize::MAX)? {
                never_holds |= edit.replaces && from <= starts;
            }
            for &(id, other) in &self.left(edit.thing, edit.field, scope)?.placed {
                let its = self.taken(id)?;
                // The plan of somebody else, moved up, ends what it would have ended.
                if is_moved_up
                    && its.source == taken.source
                    && its.source != edit.source
                    && current.contains(&id)
                    && self.line_of_values(id)? == line
                    && self.comes_after(&old, &self.place_in_line(id, scope, other)?)?
                {
                    stated.follow(id);
                }
                if its.source != edit.source
                    || self.line_of_values(id)? != line
                    || self.never_started(id, scope, other)?
                    || its.first == old.first
                {
                    continue;
                }
                let place = self.place_in_line(id, scope, other)?;
                let was_ended = taken.source == edit.source && self.ends(&old, &place)?;
                let is_plan = !other.started(now) && later_by_plan.contains(&id);
                // While the named value holds, nothing that has started took its place for good.
                let took_nothing = current.contains(&named) && other.started(now);
                let came_later = !took_nothing && (later.contains(&id) || is_plan);
                let mut is_related = was_ended || taken.source == edit.source && self.ends(&place, &old)?;
                for one in &follows {
                    is_related = is_related || self.has_replaced(id, *one)?;
                }
                let is_there = current.contains(&id) || !other.started(now);
                if came_later {
                    // What the named value gave way to does not end with a new start of that one.
                    if never_holds && self.comes_after(&new, &place)? {
                        stated.beside(id);
                    }
                } else if is_there && !is_related {
                    // The named value stood beside this one, so the new one does too.
                    if self.comes_after(&new, &place)? || self.comes_after(&place, &new)? {
                        stated.beside(id);
                    }
                } else if other.starts <= until {
                    if self.comes_after(&place, &new)? {
                        stated.beside(id);
                        stated.follow(id);
                    } else if was_ended && !self.comes_after(&new, &place)? {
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
                for before in &self.with_passed_over(&self.taken(later)?.follows)? {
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
                                if self.comes_after(&self.place_in_line(one, scope, span)?, &new)? {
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

    /// The facts that the answer about a field gives, or adds up. None when it cannot be read there.
    pub(crate) fn facts_that_hold(&self, thing: Id, field: Id, scope: Option<Id>) -> Result<Vec<Id>, Refusal> {
        let state = match self.field_in(thing, field, scope) {
            Err(Refusal::NotOnTimeline { .. }) => return Ok(vec![]),
            state => state?,
        };
        let mut all = state.summed;
        if let Reading::Facts(facts) = &state.reading {
            all.extend(facts.iter().map(|one| one.fact.id));
        }
        Ok(all)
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
        for cause in self.taken(id)?.because.iter() {
            if self.last_corrected(*cause)?.is_some_and(|last| last > settled) {
                return Ok(true);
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
