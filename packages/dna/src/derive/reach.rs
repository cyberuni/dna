//! What was derived from something that changed, or everything that was derived.

use super::{given::joined, is_reading, FreshRefusal, Judge, Report, State};
use crate::{
    ask::{Kept, Network, Reader, Refusal, Toward, TELLS_OF},
    datum::{vocabulary as v, Datum, Id},
};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashSet},
    rc::Rc,
};

/// How many answers are looked at for one part (R834).
const LOOKED_AT: usize = 1000;

#[derive(Clone, Debug, PartialEq)]
pub struct Wanted {
    /// What changed. `None` asks for every kept answer.
    pub from: Option<Vec<Id>>,
    /// Empty stands for all of them.
    pub states: Vec<State>,
    pub after: Option<Id>,
    pub most: usize,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Derived {
    pub reports: Vec<Report>,
    /// The last one that was looked at, when some are left.
    pub next: Option<Id>,
    /// An answer that would have been given is dropped.
    pub history_dropped: bool,
}

impl<N: Network + ?Sized> Judge<'_, N> {
    pub fn derived(&mut self, wanted: &Wanted) -> Result<Derived, FreshRefusal> {
        for id in wanted.from.iter().flatten().chain(&wanted.after) {
            // What was dropped can still be what a change is about.
            match self.now().named(*id) {
                Err(Refusal::Dropped(_)) => {}
                held => drop(held?),
            }
        }
        // One more than are looked at shows whether there is more.
        let mut found = match &wanted.from {
            None => self
                .now()
                .network()
                .derivations(wanted.after, Toward::End, LOOKED_AT + 1)?,
            Some(from) => {
                let mut found: Vec<Id> = reached(self.now(), from)?.into_iter().collect();
                found.retain(|id| wanted.after.is_none_or(|after| *id > after));
                found
            }
        };
        let mut more = found.len() > LOOKED_AT;
        found.truncate(LOOKED_AT);
        let mut derived = Derived::default();
        let mut last = None;
        let mut given = 0;
        for named_by in found {
            let mut reports = vec![];
            for version in versions(self.now(), named_by)? {
                if self.is_given(version, wanted.from.as_deref().unwrap_or_default())? {
                    if self.now().held(version)?.is_dropped() {
                        derived.history_dropped = true;
                        continue;
                    }
                    let report = self.report(version)?;
                    if wanted.states.is_empty() || wanted.states.contains(&report.state) {
                        reports.push(report);
                    }
                }
            }
            if !reports.is_empty() {
                if given == wanted.most {
                    more = true;
                    break;
                }
                given += 1;
                derived.reports.extend(reports);
            }
            last = Some(named_by);
        }
        derived.next = last.filter(|_| more);
        Ok(derived)
    }

    /// What was worked out from every one of these datums, whether or not it counts or holds.
    pub fn from_each(&self, from: &[Id]) -> Result<BTreeSet<Id>, Refusal> {
        let mut all: Option<BTreeSet<Id>> = None;
        for id in from {
            match self.now().named(*id) {
                Err(Refusal::Dropped(_)) => {}
                held => drop(held?),
            }
            let mut found = BTreeSet::new();
            for named_by in worked_out(self.now(), *id)? {
                found.extend(versions(self.now(), named_by)?);
            }
            all = Some(match all {
                Some(all) => &all & &found,
                None => found,
            });
        }
        Ok(all.unwrap_or_default())
    }

    /// The kept answers that were recorded last, the newest first, and whether that is all of them.
    pub fn newest(&self, most: usize) -> Result<(Vec<Id>, bool), Refusal> {
        let after = self.now().moment_cut().later(1);
        let named_by = self
            .now()
            .network()
            .derivations(Some(after), Toward::Start, most.saturating_add(1))?;
        let is_all = named_by.len() <= most;
        let mut found = BTreeSet::new();
        for one in named_by.into_iter().take(most) {
            found.extend(versions(self.now(), one)?);
        }
        Ok((found.into_iter().rev().collect(), is_all))
    }

    /// Counted, neither corrected nor removed, and of a scope that the question asks about. What only tells of something
    /// removed is not given, unless the question names that (R1153).
    fn is_given(&self, id: Id, named: &[Id]) -> Result<bool, Refusal> {
        let now = self.now();
        let mut is_about = false;
        for scope in now.scopes() {
            is_about = is_about || (now.is_about(id, *scope)? && now.what_removed(id, *scope)?.is_empty());
        }
        Ok(is_about && now.stands(id)? && !now.is_gone_along(id, named)?)
    }
}

/// The kept answers that a search asks for: worked out from every one of these datums, in a state, or both.
pub fn kept<'k, N: Network + ?Sized>(
    judge: &Rc<RefCell<Judge<'k, N>>>,
    from: &[Id],
    state: Option<State>,
    most: usize,
) -> Result<Kept<'k>, Refusal> {
    let (proposed, is_all) = match from {
        [] => judge.borrow().newest(most)?,
        from => (judge.borrow().from_each(from)?.into_iter().rev().collect(), true),
    };
    Ok(among(judge, from, state, (proposed, is_all)))
}

/// The same in another state, among those that were looked up already.
pub fn kept_in<'k, N: Network + ?Sized>(
    judge: &Rc<RefCell<Judge<'k, N>>>,
    from: &[Id],
    state: State,
    before: Kept<'k>,
) -> Kept<'k> {
    among(judge, from, Some(state), (before.proposed, before.is_all))
}

fn among<'k, N: Network + ?Sized>(
    judge: &Rc<RefCell<Judge<'k, N>>>,
    from: &[Id],
    state: Option<State>,
    (proposed, is_all): (Vec<Id>, bool),
) -> Kept<'k> {
    let known: Option<HashSet<Id>> = (!from.is_empty()).then(|| proposed.iter().copied().collect());
    let judge = Rc::clone(judge);
    let fits = move |id| {
        if known.as_ref().is_some_and(|known| !known.contains(&id)) {
            return Ok(false);
        }
        let Some(state) = state else { return Ok(true) };
        match judge.borrow_mut().report(id) {
            Ok(report) => Ok(report.state == state),
            Err(FreshRefusal::NotDerived(_)) => Ok(false),
            Err(FreshRefusal::Asking(refusal)) => Err(refusal),
        }
    };
    Kept {
        proposed,
        is_all,
        fits: Box::new(fits),
        is_slow: state.is_some(),
    }
}

/// An answer, and those that replaced it and name no source of their own.
fn versions<N: Network + ?Sized>(reader: &Reader<'_, N>, named_by: Id) -> Result<Vec<Id>, Refusal> {
    let (mut all, mut seen) = (vec![named_by], HashSet::from([named_by]));
    let mut next = 0;
    while next < all.len() {
        for by in reader.attached(all[next], v::REPLACES)? {
            let datum = reader.held(by)?;
            // A datum that replaces several has the sources of the first.
            if datum.one(v::DERIVED_FROM).is_none() && datum.one(v::REPLACES) == Some(all[next]) && seen.insert(by) {
                all.push(by);
            }
        }
        next += 1;
    }
    Ok(all)
}

/// The answers that name sources which these datums touch, and those derived from them in turn. It may give one that
/// the change did not touch, and leaves none out. Each is judged afterwards.
fn reached<N: Network + ?Sized>(reader: &Reader<'_, N>, from: &[Id]) -> Result<BTreeSet<Id>, Refusal> {
    let (mut touched, mut scopes) = (BTreeSet::new(), HashSet::new());
    for id in concerned(reader, from)? {
        let datum = reader.held(id)?;
        touched.extend(givers(reader, &datum, &joined)?);
        for thing in joined(reader, id)? {
            touched.insert(thing);
            touched.extend(readings(reader, thing, |_| true)?);
            touched.extend(reader.attached(thing, v::SUBJECT)?);
        }
        // What tells of something removed goes with it, and so does a remark on that.
        if reader.has_role(id, v::REMOVES)? {
            let (mut open, mut seen) = (joined(reader, id)?, HashSet::new());
            let mut looked_at = LookedAt::default();
            while let Some(one) = open.pop() {
                if !seen.insert(one) {
                    continue;
                }
                touched.insert(one);
                if looked_at.whole.insert(one) {
                    touched.extend(readings(reader, one, |_| true)?);
                }
                // A member that goes is missing from its set.
                touched.extend(givers_once(reader, &*reader.held(one)?, &mut looked_at)?);
                // A membership goes with its set too, and is missing from its member (ask#R1141). A fact about the
                // membership tells of its member and not of the set, so facts are not looked for here (R1152).
                for place in reader.attached(one, v::SET)? {
                    touched.extend(givers_once(reader, &*reader.held(place)?, &mut looked_at)?);
                    if looked_at.whole.insert(place) {
                        touched.extend(readings(reader, place, |_| true)?);
                    }
                }
                for role in TELLS_OF {
                    open.extend(reader.attached(one, role)?);
                }
            }
        }
        // Everything in a scope gets another place when the scope gets a timeline, or gives one up.
        if datum.one(v::TIMELINE).is_some() {
            for scope in datum.all(v::SUBJECT).filter(|scope| scopes.insert(*scope)) {
                let mut claimed = reader.attached(scope, v::CLAIMED_IN)?;
                // A replacement takes over the scope.
                claimed.extend(reader.correctors_of(&claimed)?);
                claimed.sort_unstable();
                claimed.dedup();
                for one in claimed {
                    touched.extend(givers(reader, &*reader.held(one)?, &joined)?);
                }
            }
        }
        // A fact can end another one of its field, or let it hold again.
        for subject in datum.all(v::SUBJECT) {
            for thing in joined(reader, subject)? {
                for field in datum.all(v::FIELD) {
                    let named = [(Some(v::SUBJECT), thing), (Some(v::FIELD), field)];
                    for fact in reader.network().together(&named)? {
                        touched.extend(givers(reader, &*reader.held(fact)?, &joined)?);
                    }
                }
            }
        }
    }
    resting_on(reader, touched, |answer| {
        givers(reader, &*reader.held(answer)?, &joined)
    })
}

/// The answers that were worked out from a datum, and from those in turn (R1073). Unlike `reached` it gives no other, so
/// only a merge that counts joins two things.
fn worked_out<N: Network + ?Sized>(reader: &Reader<'_, N>, from: Id) -> Result<BTreeSet<Id>, Refusal> {
    let cut = reader.moment_cut();
    let touching = |id: Id| {
        // What was recorded after the point that is asked about joins nothing before it.
        if id > cut {
            return Ok(vec![]);
        }
        let mut touched = givers(reader, &*reader.held(id)?, &|reader, thing| {
            Ok(reader.all_merged(thing)?.to_vec())
        })?;
        for &thing in reader.all_merged(id)?.iter() {
            touched.push(thing);
            touched.extend(readings(reader, thing, |_| true)?);
            touched.extend(reader.attached(thing, v::SUBJECT)?);
        }
        Ok(touched)
    };
    resting_on(reader, touching(from)?.into_iter().collect(), touching)
}

/// The answers of which one of these is a source, and those that rest on them in turn. `touching` gives the sources that
/// an answer touches.
fn resting_on<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    mut touched: BTreeSet<Id>,
    touching: impl Fn(Id) -> Result<Vec<Id>, Refusal>,
) -> Result<BTreeSet<Id>, Refusal> {
    let mut found = BTreeSet::new();
    let mut open: Vec<Id> = touched.iter().copied().collect();
    while let Some(source) = open.pop() {
        for named_by in reader.attached(source, v::DERIVED_FROM)? {
            if !found.insert(named_by) {
                continue;
            }
            for version in versions(reader, named_by)? {
                for giver in touching(version)? {
                    if touched.insert(giver) {
                        open.push(giver);
                    }
                }
            }
        }
    }
    Ok(found)
}

/// These datums, what they correct, remove, confirm, follow, erase, drop or merge, and the facts that have one of all these as their
/// value or their cause.
fn concerned<N: Network + ?Sized>(reader: &Reader<'_, N>, from: &[Id]) -> Result<Vec<Id>, Refusal> {
    let mut all = vec![];
    let mut seen: BTreeSet<Id> = from.iter().copied().collect();
    let mut open = from.to_vec();
    while let Some(id) = open.pop() {
        all.push(id);
        let datum = reader.held(id)?;
        let mut more = vec![];
        for role in [
            v::REPLACES,
            v::WITHDRAWS,
            v::CONFIRMS,
            v::REMOVES,
            // A fact also ends the one it follows, for every thing that one is about.
            v::FOLLOWS,
            v::ERASED,
            v::DROPPED,
            v::DUPLICATE,
        ] {
            more.extend(datum.all(role));
        }
        if datum.one(v::DUPLICATE).is_some() {
            more.extend(datum.all(v::OF));
        }
        // What ends a datum ends what replaced it too.
        for to in datum.all(v::FOLLOWS).chain(datum.all(v::REMOVES)) {
            more.extend(reader.correctors(to)?);
        }
        open.extend(more.into_iter().filter(|id| seen.insert(*id)));
    }
    // One step only: a fact whose cause has a cause that changed is not in doubt itself.
    for id in all.clone() {
        for role in [v::VALUE, v::BECAUSE] {
            for fact in reader.attached(id, role)? {
                // A replacement takes over the cause.
                let facts = [vec![fact], reader.correctors(fact)?].concat();
                all.extend(facts.into_iter().filter(|id| seen.insert(*id)));
            }
        }
    }
    Ok(all)
}

/// Gives a thing with all that are one with it.
type Joined<'j, N> = dyn Fn(&Reader<'_, N>, Id) -> Result<Vec<Id>, Refusal> + 'j;

/// The sources that can give a datum: itself, the thing or the set it is about, and readings of what it connects.
fn givers<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    datum: &Datum,
    joined: &Joined<'_, N>,
) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![datum.id];
    for subject in datum.all(v::SUBJECT) {
        for thing in joined(reader, subject)? {
            found.push(thing);
            found.extend(readings(reader, thing, |part| {
                part.is_none_or(|part| datum.all(v::FIELD).any(|field| field == part))
            })?);
        }
    }
    found.extend(datum.all(v::SET));
    for link in &datum.links {
        let fits = |part: Option<Id>| part == Some(link.role) || (part.is_none() && link.role == v::SET);
        found.extend(readings(reader, link.to, fits)?);
    }
    Ok(found)
}

/// The things of which the readings were given already. Many datums can tell of one thing that has many readings.
#[derive(Default)]
struct LookedAt {
    /// Every reading was.
    whole: HashSet<Id>,
    /// Those that name this field, or no part.
    fields: HashSet<(Id, Option<Id>)>,
    /// Those that name this role, and of a set those that name no part.
    roles: HashSet<(Id, Id)>,
}

/// The same as `givers`, without what an earlier datum gave.
fn givers_once<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    datum: &Datum,
    looked_at: &mut LookedAt,
) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![datum.id];
    for subject in datum.all(v::SUBJECT) {
        let fields: Vec<Option<Id>> = datum.all(v::FIELD).map(Some).collect();
        for field in if fields.is_empty() { vec![None] } else { fields } {
            if !looked_at.fields.insert((subject, field)) {
                continue;
            }
            for thing in joined(reader, subject)? {
                found.push(thing);
                if !looked_at.whole.contains(&thing) {
                    found.extend(readings(reader, thing, |part| part.is_none() || part == field)?);
                }
            }
        }
    }
    found.extend(datum.all(v::SET));
    for link in &datum.links {
        if looked_at.whole.contains(&link.to) || !looked_at.roles.insert((link.to, link.role)) {
            continue;
        }
        let fits = |part: Option<Id>| part == Some(link.role) || (part.is_none() && link.role == v::SET);
        found.extend(readings(reader, link.to, fits)?);
    }
    Ok(found)
}

/// The readings of a thing that name a part which fits, or no part.
fn readings<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    thing: Id,
    fits: impl Fn(Option<Id>) -> bool,
) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![];
    for id in reader.attached(thing, v::OF)? {
        let datum = reader.held(id)?;
        let mut parts = datum.all(v::PART).map(Some).peekable();
        let names_none = parts.peek().is_none();
        if is_reading(&datum) && ((names_none && fits(None)) || parts.any(&fits)) {
            found.push(id);
        }
    }
    Ok(found)
}
