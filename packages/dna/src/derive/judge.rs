//! Whether a kept answer still stands.

use super::{
    given::Given,
    in_its_place, is_reading,
    place::stands_in,
    source::{read_at, sources, Read, Sources},
    Cause, FreshRefusal, Reason, State, Why,
};
use crate::{
    ask::{Made, Moment, Network, Reader, Refusal},
    datum::{vocabulary as v, Datum, Id},
};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    rc::Rc,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub answer: Id,
    pub state: State,
    /// Every source that makes it so.
    pub because: Vec<Reason>,
}

/// What an answer's own sources say, before the kept answers among them are looked at.
#[derive(Default)]
struct Own {
    reasons: Vec<Reason>,
    /// A source, and a kept answer that it is or gives.
    rests_on: Vec<(Id, Id)>,
}

type Shared<'n, N> = Rc<Reader<'n, N>>;

/// Judges kept answers for one question. It remembers what it worked out, and is thrown away with the question.
pub struct Judge<'n, N: Network + ?Sized> {
    now: Shared<'n, N>,
    moment: Moment,
    readers: HashMap<(Moment, Vec<Id>, Option<Id>), Shared<'n, N>>,
    own: HashMap<Id, Own>,
    states: HashMap<Id, State>,
}

/// One source, read twice.
struct Twice<'n, N: Network + ?Sized> {
    then: Shared<'n, N>,
    now: Shared<'n, N>,
    read: Read,
}

impl<'n, N: Network + ?Sized> Judge<'n, N> {
    pub fn new(asked: &Reader<'n, N>) -> Result<Self, Refusal> {
        let moment = asked.moment()?;
        Ok(Judge {
            now: Rc::new(asked.at_moment(moment, &[], None)?),
            moment,
            readers: HashMap::new(),
            own: HashMap::new(),
            states: HashMap::new(),
        })
    }

    /// The network at the moment of the question.
    pub fn now(&self) -> &Reader<'n, N> {
        &self.now
    }

    pub fn report(&mut self, answer: Id) -> Result<Report, FreshRefusal> {
        self.now.named(answer)?;
        if sources(&self.now, answer)?.is_none() {
            return Err(FreshRefusal::NotDerived(answer));
        }
        self.settle(answer)?;
        let own = &self.own[&answer];
        let mut because = own.reasons.clone();
        for (source, on) in &own.rests_on {
            let state = self.states[on];
            if state == State::Fresh {
                continue;
            }
            let cause = Cause::Derived(state);
            match because
                .iter_mut()
                .find(|one| (one.source, one.cause) == (*source, cause))
            {
                Some(one) => one.now.push(*on),
                None => because.push(Reason {
                    source: *source,
                    cause,
                    was: vec![],
                    now: vec![*on],
                    totals: vec![],
                }),
            }
        }
        let state = self.states[&answer];
        because.retain(|reason| reason.cause.makes() == state);
        Ok(Report { answer, state, because })
    }

    /// Finds everything that an answer rests on, however far, and then passes on what is stale or unknown. Answers can
    /// rest on each other in a loop, and a chain of them can be long, so nothing here calls itself.
    fn settle(&mut self, answer: Id) -> Result<(), Refusal> {
        let mut found = vec![];
        let mut open = vec![answer];
        let mut seen = HashSet::from([answer]);
        while let Some(id) = open.pop() {
            if self.states.contains_key(&id) {
                continue;
            }
            let own = self.look(id)?;
            open.extend(own.rests_on.iter().map(|(_, on)| *on).filter(|on| seen.insert(*on)));
            self.own.insert(id, own);
            found.push(id);
        }
        let mut carries: HashMap<Id, Vec<Id>> = HashMap::new();
        for id in &found {
            for (_, on) in &self.own[id].rests_on {
                carries.entry(*on).or_default().push(*id);
            }
        }
        for state in [State::Stale, State::Unknown] {
            let is_so = |id: &Id| self.own[id].reasons.iter().any(|one| one.cause.makes() == state);
            let mut open: Vec<Id> = found.iter().filter(|id| is_so(id)).copied().collect();
            // Those that were settled for an earlier answer pass it on too.
            for (on, carried) in &carries {
                if self.states.get(on) == Some(&state) {
                    open.extend(carried);
                }
            }
            while let Some(id) = open.pop() {
                if let std::collections::hash_map::Entry::Vacant(place) = self.states.entry(id) {
                    place.insert(state);
                    open.extend(carries.get(&id).into_iter().flatten());
                }
            }
        }
        for id in found {
            self.states.entry(id).or_insert(State::Fresh);
        }
        Ok(())
    }

    fn reader(&mut self, moment: Moment, also: &[Id], world_time: Option<Id>) -> Result<Shared<'n, N>, Refusal> {
        let key = (moment, also.to_vec(), world_time);
        if let Some(reader) = self.readers.get(&key) {
            return Ok(reader.clone());
        }
        let reader = Rc::new(self.now.at_moment(moment, also, world_time)?);
        self.readers.insert(key, reader.clone());
        Ok(reader)
    }

    fn look(&mut self, answer: Id) -> Result<Own, Refusal> {
        let mut own = Own::default();
        let Some(from) = sources(&self.now, answer)? else {
            return Ok(own);
        };
        for source in &from.all {
            self.look_at(answer, *source, &from, &mut own)?;
        }
        own.rests_on.retain(|(_, on)| *on != answer);
        own.rests_on.sort_unstable();
        own.rests_on.dedup();
        Ok(own)
    }

    fn look_at(&mut self, answer: Id, source: Id, from: &Sources, own: &mut Own) -> Result<(), Refusal> {
        let datum = self.now.held(source)?;
        let mut note = |cause, was: Vec<Id>, now: Vec<Id>| {
            own.reasons.push(Reason {
                source,
                cause,
                was,
                now,
                totals: vec![],
            })
        };
        if datum.one(v::OBSERVED).is_some() || datum.one(v::VERSION).is_some() {
            note(Cause::CannotTell(Why::AnotherStore), vec![], vec![]);
        }
        let is_reading = is_reading(&datum);
        let Some(read) = read_at(&self.now, from.named_by, is_reading.then_some(&*datum))? else {
            note(Cause::CannotTell(Why::UnclearMoment), vec![], vec![]);
            return Ok(());
        };
        let world_time = datum.one(v::STARTS_AT).filter(|_| is_reading);
        let twice = Twice {
            then: self.reader(read.moment, &from.captures, world_time)?,
            now: self.reader(self.moment, &[], world_time)?,
            read,
        };
        // A reading as of a day that was not known at the moment read is told below.
        let things = match twice.then.at(None) {
            Err(Refusal::NotHeld(_)) => vec![],
            _ => things_of(&self.now, &datum, is_reading)?,
        };
        for thing in things {
            // Of a source that was erased, that is told, and of one that is a membership, what became of it is told below.
            let is_place = is_membership(&*self.now.held(thing)?);
            let is_told = thing == source && (is_place || datum.is_erased());
            let is_away = |reader: &Reader<'_, N>| match is_place {
                true => reader.is_taken_away(thing),
                false => reader.is_away(thing),
            };
            if !is_told && is_away(&twice.now)? && !is_away(&twice.then)? {
                note(Cause::Changed, vec![thing], vec![]);
            }
        }
        let named = self.now.scopes_of(source)?;
        let of_answer = or_none(self.now.scopes_of(answer)?);
        if is_reading {
            twice.itself(source, own)?;
            if sources(&self.now, source)?.is_some() {
                own.rests_on.push((source, source));
            }
            let scopes = if named.is_empty() { of_answer } else { or_none(named) };
            for scope in &scopes {
                for reader in [&twice.then, &twice.now] {
                    match reader.at(*scope) {
                        Err(Refusal::NotOnTimeline { .. } | Refusal::NotHeld(_)) => {
                            own.reasons.push(cannot_tell(source, Why::UnclearMoment));
                            return Ok(());
                        }
                        placed => placed?,
                    };
                }
            }
            twice.reading(&datum, &scopes, own)
        } else if self.is_corrected(source, &twice.read)? {
            let now = if datum.is_fact() {
                twice.field_now(&datum, &or_none(named))?
            } else {
                self.now.corrected_by(source)?
            };
            note(Cause::Corrected, vec![source], now);
            Ok(())
        } else {
            if sources(&self.now, source)?.is_some() {
                own.rests_on.push((source, source));
            }
            if datum.is_fact() {
                twice.fact(&datum, &or_none(named), own)
            } else {
                let mut scopes = of_answer;
                scopes.extend(named.iter().map(|scope| Some(*scope)));
                scopes.dedup();
                twice.thing(&datum, &or_none(named), &scopes, own)
            }
        }
    }

    /// Corrected, unless it was already by the moment that the answer names (R801).
    fn is_corrected(&mut self, source: Id, read: &Read) -> Result<bool, Refusal> {
        if !self.now.is_corrected(source)? {
            return Ok(false);
        }
        Ok(!read.is_named || !self.reader(read.moment, &[], None)?.is_corrected(source)?)
    }
}

fn is_membership(datum: &Datum) -> bool {
    Made::of_datum(datum) == Made::Membership
}

/// The things that a source is or goes with, which can be removed (R1152).
fn things_of<N: Network + ?Sized>(now: &Reader<'_, N>, source: &Datum, is_reading: bool) -> Result<Vec<Id>, Refusal> {
    match is_reading {
        true => {
            let mut things = vec![];
            for of in source.all(v::OF) {
                things.extend(now.goes_with(of)?);
            }
            things.sort_unstable();
            things.dedup();
            Ok(things)
        }
        false => now.goes_with(source.id),
    }
}

/// The scopes to read in, where none stands for what belongs to no scope.
fn or_none(scopes: Vec<Id>) -> Vec<Option<Id>> {
    if scopes.is_empty() {
        return vec![None];
    }
    scopes.into_iter().map(Some).collect()
}

impl<N: Network + ?Sized> Twice<'_, N> {
    /// Whether the author of a source counts at one of the two moments (R816), and whether the source was erased, which
    /// is told also when the author does not count (R803).
    fn itself(&self, source: Id, own: &mut Own) -> Result<bool, Refusal> {
        let counts = self.now.is_shown_whenever_recorded(source)? || self.then.is_shown_whenever_recorded(source)?;
        if !counts {
            own.reasons.push(cannot_tell(source, Why::NotCounted));
        }
        self.look_for_erased(source, true, own)?;
        Ok(counts)
    }

    fn reading(&self, reading: &Datum, scopes: &[Option<Id>], own: &mut Own) -> Result<(), Refusal> {
        let parts: Vec<Id> = reading.all(v::PART).collect();
        let (mut then, mut now) = (Given::default(), Given::default());
        for thing in reading.all(v::OF) {
            if parts.is_empty() {
                then.whole(&self.then, thing, scopes)?;
                now.whole(&self.now, thing, scopes)?;
            }
            for part in &parts {
                let (mut was, mut is) = (Given::default(), Given::default());
                was.part(&self.then, thing, *part, scopes)?;
                is.part(&self.now, thing, *part, scopes)?;
                if was.is_empty() && is.is_empty() && !self.is_used(*part)? {
                    own.reasons.push(cannot_tell(reading.id, Why::UnusedPart));
                }
                for (all, one) in [(&mut then, was), (&mut now, is)] {
                    all.add(one);
                }
            }
            if parts.is_empty() && then.is_empty() && now.is_empty() && is_bare(&*self.now.held(thing)?) {
                own.reasons.push(cannot_tell(reading.id, Why::NothingKnown));
            }
        }
        self.compare(reading.id, &then, &now, own)
    }

    /// A word of the vocabulary, or a field in which some fact is held.
    fn is_used(&self, part: Id) -> Result<bool, Refusal> {
        let cut = self.now.moment_cut();
        let mut facts = self.now.attached(part, v::FIELD)?.into_iter();
        Ok(part.is_vocabulary() || facts.any(|fact| fact <= cut))
    }

    fn fact(&self, fact: &Datum, scopes: &[Option<Id>], own: &mut Own) -> Result<(), Refusal> {
        let id = fact.id;
        if !self.itself(id, own)? {
            return Ok(());
        }
        let (mut stood, mut had_ended) = (false, false);
        for scope in scopes {
            let (then, now) = (gives(&self.then, fact, *scope)?, gives(&self.now, fact, *scope)?);
            match (then, now) {
                (true, true) => stood = true,
                (true, false) => {
                    let now = self.field_now(fact, scopes)?;
                    own.reasons.push(changed(id, vec![id], now));
                    return Ok(());
                }
                // It was still to come, and has started as it was recorded (R1089).
                (false, true) if stands_in(&self.then, fact, *scope)? => stood = true,
                (false, true) => {
                    own.reasons.push(changed(id, vec![], vec![id]));
                    return Ok(());
                }
                (false, false) => {
                    let started = match self.then.span(id, *scope)? {
                        Some(span) => span.started(self.then.at(*scope)?),
                        None => false,
                    };
                    let was_to_come = !started && stands_in(&self.then, fact, *scope)?;
                    // A plan that was called off before had ended too (R820).
                    had_ended |= !was_to_come && !self.read.is_named;
                    // It was still to come, and now it never will (R1089).
                    if was_to_come && !stands_in(&self.now, fact, *scope)? {
                        let now = in_its_place(&self.now, id)?.now;
                        own.reasons.push(changed(id, vec![id], now));
                        return Ok(());
                    }
                }
            }
        }
        // One that still held in another of its scopes was no mistake to rest on (R820).
        if had_ended && !stood {
            own.reasons.push(cannot_tell(id, Why::EndedBefore));
            return Ok(());
        }
        if doubted(&self.now, id)? && !doubted(&self.then, id)? {
            own.reasons.push(in_doubt(id, vec![id]));
        }
        Ok(())
    }

    /// The facts that stand now in the field of a fact, without the fact itself.
    fn field_now(&self, fact: &Datum, scopes: &[Option<Id>]) -> Result<Vec<Id>, Refusal> {
        let mut given = Given::default();
        for (thing, field) in fact.one(v::SUBJECT).into_iter().zip(fact.one(v::FIELD)) {
            given.part(&self.now, thing, field, scopes)?;
        }
        Ok((&given.facts | &given.summed)
            .into_iter()
            .filter(|one| *one != fact.id)
            .collect())
    }

    /// Any other datum: itself, what holds for it, and its members.
    fn thing(
        &self,
        thing: &Datum,
        own_scopes: &[Option<Id>],
        scopes: &[Option<Id>],
        own: &mut Own,
    ) -> Result<(), Refusal> {
        let id = thing.id;
        // A datum that connects nothing, such as a person, makes no claim, whoever captured it.
        if !thing.links.is_empty() {
            if !self.now.is_shown_whenever_recorded(id)? && !self.then.is_shown_whenever_recorded(id)? {
                own.reasons.push(cannot_tell(id, Why::NotCounted));
            } else {
                for scope in own_scopes {
                    let stands = |reader: &Reader<'_, N>| {
                        Ok::<_, Refusal>(reader.stands(id)? && reader.holds_in_time(id, *scope)?)
                    };
                    let (then, now) = (stands(&self.then)?, stands(&self.now)?);
                    // That it was removed is told already.
                    let is_told = own.reasons.iter().any(|one| one.source == id && one.was == [id]);
                    if then != now && !(then && is_told) {
                        let only = |is: bool| if is { vec![id] } else { vec![] };
                        own.reasons.push(changed(id, only(then), only(now)));
                    }
                }
            }
        }
        self.look_for_erased(id, true, own)?;
        let (mut then, mut now) = (Given::default(), Given::default());
        then.whole(&self.then, id, scopes)?;
        now.whole(&self.now, id, scopes)?;
        if then.is_empty() && now.is_empty() && is_bare(thing) {
            own.reasons.push(cannot_tell(id, Why::NothingKnown));
        }
        self.compare(id, &then, &now, own)
    }

    fn compare(&self, source: Id, then: &Given, now: &Given, own: &mut Own) -> Result<(), Refusal> {
        let (was, is) = (then.all(), now.all());
        let differs = was != is || !then.other_totals(now).is_empty();
        // Only what was replaced is dropped, so what was given then is not given any more (R838).
        if differs || (then.history_dropped && !now.history_dropped) {
            // A total does not name its facts, but why it is another one does (R822). A fact that is given at both moments,
            // once itself and once in a total, is named where it was given itself.
            let only =
                |given: &BTreeSet<Id>, summed: &BTreeSet<Id>, other: &BTreeSet<Id>, other_summed: &BTreeSet<Id>| {
                    let in_total = &(summed - other) - other_summed;
                    (&(given - other) | &in_total).into_iter().collect()
                };
            let mut reason = changed(
                source,
                only(&was, &then.summed, &is, &now.summed),
                only(&is, &now.summed, &was, &then.summed),
            );
            reason.totals = then.other_totals(now);
            own.reasons.push(reason);
        } else if then.history_dropped || now.history_dropped {
            own.reasons.push(cannot_tell(source, Why::HistoryDropped));
        }
        let doubts: Vec<Id> = now.in_doubt.difference(&then.in_doubt).copied().collect();
        let doubts: Vec<Id> = doubts
            .into_iter()
            .filter(|id| was.contains(id) || !now.totals.is_empty())
            .collect();
        if !doubts.is_empty() {
            own.reasons.push(in_doubt(source, doubts));
        }
        // Of a total too: an erased number is missing from it at both moments, as nobody can read it any more.
        for id in was.intersection(&is).chain(then.summed.intersection(&now.summed)) {
            self.look_for_erased_in(source, *id, false, own)?;
        }
        for id in &now.facts {
            if sources(&self.now, *id)?.is_some() {
                own.rests_on.push((source, *id));
            }
        }
        Ok(())
    }

    fn look_for_erased(&self, id: Id, is_source: bool, own: &mut Own) -> Result<(), Refusal> {
        self.look_for_erased_in(id, id, is_source, own)
    }

    /// Whether a datum, or the value it gives, was erased since it was read. A source that is erased was read before,
    /// unless the answer says otherwise (R803).
    fn look_for_erased_in(&self, source: Id, id: Id, is_source: bool, own: &mut Own) -> Result<(), Refusal> {
        let datum = self.now.held(id)?;
        let always = is_source && !self.read.is_named;
        for one in [id].into_iter().chain(datum.all(v::VALUE)) {
            if !self.now.held(one)?.is_erased() {
                continue;
            }
            let moment = self.now.moment_cut();
            let since = |record: &Id| *record <= moment && (always && one == id || *record > self.read.moment.cut);
            if self.now.attached(one, v::ERASED)?.iter().any(since) {
                own.reasons.push(Reason {
                    source,
                    cause: Cause::Erased,
                    was: vec![one],
                    now: vec![],
                    totals: vec![],
                });
            }
        }
        Ok(())
    }
}

/// Whether a fact is in the state of its field, or counts in the total of a sum.
pub(super) fn gives<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    fact: &Datum,
    scope: Option<Id>,
) -> Result<bool, Refusal> {
    let id = fact.id;
    if !reader.stands(id)? || !reader.in_scope(id, scope)? {
        return Ok(false);
    }
    let rule = fact
        .one(v::FIELD)
        .map_or(v::CURRENT, |field| reader.schema().rule(field).0);
    if rule == v::EVERY {
        let at = reader.at(scope)?;
        let started = reader.span(id, scope)?.is_some_and(|span| span.started(at));
        return Ok(started && !reader.is_removed(id, scope, at)?);
    }
    reader.holds_in_time(id, scope)
}

fn doubted<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<bool, Refusal> {
    match reader.recording(id)? {
        Some(recording) => reader.in_doubt(id, &recording),
        None => Ok(false),
    }
}

fn is_bare(datum: &Datum) -> bool {
    datum.content().is_none() && !datum.is_erased() && datum.links.is_empty()
}

fn changed(source: Id, was: Vec<Id>, now: Vec<Id>) -> Reason {
    Reason {
        source,
        cause: Cause::Changed,
        was,
        now,
        totals: vec![],
    }
}

fn in_doubt(source: Id, now: Vec<Id>) -> Reason {
    Reason {
        source,
        cause: Cause::InDoubt,
        was: vec![],
        now,
        totals: vec![],
    }
}

fn cannot_tell(source: Id, why: Why) -> Reason {
    Reason {
        source,
        cause: Cause::CannotTell(why),
        was: vec![],
        now: vec![],
        totals: vec![],
    }
}
