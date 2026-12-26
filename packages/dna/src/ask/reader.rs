//! Which datums count, which are corrected, and which hold. Everything else asked is built on these.

use super::{moment, Network, Only, RecordedBy, Refusal, Schema, Settings, Whose, WorldTime};
use crate::datum::{vocabulary as v, Content, Datum, Id, Recording};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

type Seen<K, V> = RefCell<HashMap<K, V>>;

/// A field of a thing in a scope, at a place on its timeline.
type Placed = (Id, Id, Option<Id>, i64);

/// What one question sees of the network. It remembers what it worked out, and is thrown away with the question.
pub struct Reader<'n, N: Network + ?Sized> {
    pub(super) network: &'n N,
    pub(super) cut: Id,
    pub(super) schema: Schema,
    pub(super) scopes: Vec<Option<Id>>,
    settings: Settings,
    /// Captures that count as recorded, though they came after the cut.
    also: Vec<Id>,
    pub(super) only: Only,
    counts: Option<HashSet<Id>>,
    world_time: Option<WorldTime>,
    present: i64,
    /// These are the same at every moment of one question, so readers of other moments share them.
    datums: Rc<Seen<Id, Option<Rc<Datum>>>>,
    recordings: Rc<Seen<Id, Option<Recording>>>,
    roles: Rc<Seen<Id, Vec<Id>>>,
    attached: Rc<Seen<(Id, Id), Vec<Id>>>,
    facts: Rc<Seen<(Id, Id, Id), Vec<Id>>>,
    corrected: Seen<Id, bool>,
    /// Whether a correction, or something that replaced it, stands.
    upheld: Seen<Id, bool>,
    taken: Seen<Id, Rc<Taken>>,
    lines: Seen<Id, Option<Rc<HashMap<Id, i64>>>>,
    /// The line of values that each fact belongs to. What was captured decides it, so it never changes.
    values: Rc<Seen<Id, Option<Id>>>,
    pub(super) current: Seen<(Id, Id, Option<Id>), Rc<HashSet<Id>>>,
    /// The facts of a field that a later one of their line has ended at a place of the timeline, each with that one.
    pub(super) ended: Seen<Placed, Rc<HashMap<Id, Id>>>,
}

/// A place in what was recorded, with the time that is the present there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Moment {
    /// The last recording that is part of it.
    pub cut: Id,
    pub present: i64,
}

/// What a datum says of its own place, with what it takes over from the datum it replaced.
#[derive(Debug, Default)]
pub(crate) struct Taken {
    pub scopes: Vec<Id>,
    pub starts: Option<Id>,
    pub ends: Option<Id>,
    pub because: Vec<Id>,
    pub follows: Vec<Id>,
    pub source: Option<Id>,
    /// This datum, what it replaced, what that replaced, and so on.
    pub chain: Vec<Id>,
}

/// Where a datum stands on the timeline of a scope.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Span {
    pub starts: i64,
    pub ends: Option<i64>,
}

impl Span {
    pub fn started(&self, at: i64) -> bool {
        self.starts <= at
    }

    pub fn over(&self, at: i64) -> bool {
        self.ends.is_some_and(|ends| ends <= at)
    }
}

impl<'n, N: Network + ?Sized> Reader<'n, N> {
    pub fn new(network: &'n N, settings: &Settings) -> Result<Self, Refusal> {
        let view = settings.view.ok_or(Refusal::NoView)?;
        let last = network.last()?;
        let present = last.as_ref().map_or(settings.now, |last| last.at.max(settings.now));
        let newest = last.map_or(Id::BEFORE_MINTED, |last| last.id);
        let cut = match settings.recorded_by {
            None => newest,
            Some(RecordedBy::Time(at)) if at > present => return Err(Refusal::LaterThanNow),
            Some(RecordedBy::Time(at)) => network.last_until(at)?.map_or(Id::BEFORE_MINTED, |last| last.id),
            Some(RecordedBy::Datum(id)) => network.recording(id)?.ok_or(Refusal::NotHeld(id))?.id,
        };
        let schema = Schema::read(network, view, cut)?;
        let counts = match &settings.whose {
            Whose::Every => None,
            Whose::Only(only) => Some(only.iter().copied().collect()),
            Whose::Included => Some(schema.includes.clone()),
        };
        let reader = Reader {
            network,
            cut,
            schema,
            scopes: settings.scopes.clone(),
            settings: settings.clone(),
            also: vec![],
            only: Only::default(),
            counts,
            world_time: settings.world_time,
            present,
            datums: Rc::default(),
            recordings: Rc::default(),
            corrected: Seen::default(),
            upheld: Seen::default(),
            taken: Seen::default(),
            roles: Rc::default(),
            attached: Rc::default(),
            facts: Rc::default(),
            lines: Seen::default(),
            values: Rc::default(),
            current: Seen::default(),
            ended: Seen::default(),
        };
        let only = match &settings.whose {
            Whose::Only(only) => only.as_slice(),
            _ => &[],
        };
        // Here too, because a question can be about no scope at all.
        let point = match &settings.world_time {
            Some(WorldTime::Point(point)) => Some(point),
            _ => None,
        };
        for named in settings.scopes.iter().flatten().chain(only).chain(point) {
            reader.named(*named)?;
        }
        for scope in &settings.scopes {
            reader.at(*scope)?;
        }
        Ok(reader)
    }

    /// The same question, with the network as it was at another moment. `also` names later captures that count as well.
    /// The schema is that of the moment, or this one when the view was set up later.
    pub fn at_moment(&self, moment: Moment, also: &[Id], world_time: Option<Id>) -> Result<Self, Refusal> {
        let view = self.settings.view.ok_or(Refusal::NoView)?;
        let schema = match Schema::read(self.network, view, moment.cut) {
            Err(Refusal::NotYetAView(_)) => self.schema.clone(),
            schema => schema?,
        };
        let counts = match &self.settings.whose {
            Whose::Included => Some(schema.includes.clone()),
            _ => self.counts.clone(),
        };
        Ok(Reader {
            network: self.network,
            cut: moment.cut,
            schema,
            scopes: self.scopes.clone(),
            settings: self.settings.clone(),
            also: also.to_vec(),
            only: Only::default(),
            counts,
            world_time: world_time.map(WorldTime::Point),
            present: moment.present,
            datums: self.datums.clone(),
            recordings: self.recordings.clone(),
            corrected: Seen::default(),
            upheld: Seen::default(),
            taken: Seen::default(),
            roles: self.roles.clone(),
            attached: self.attached.clone(),
            facts: self.facts.clone(),
            lines: Seen::default(),
            values: self.values.clone(),
            current: Seen::default(),
            ended: Seen::default(),
        })
    }

    /// The moment this question is recorded by. Its present is the time of that moment, or now.
    pub fn moment(&self) -> Result<Moment, Refusal> {
        let present = match self.settings.recorded_by {
            None => self.present,
            Some(RecordedBy::Time(at)) => at,
            Some(RecordedBy::Datum(id)) => self.recording(id)?.map_or(self.present, |recording| recording.at),
        };
        Ok(Moment { cut: self.cut, present })
    }

    /// The last recording that this question takes in.
    pub fn moment_cut(&self) -> Id {
        self.cut
    }

    pub fn scopes(&self) -> &[Option<Id>] {
        &self.scopes
    }

    /// Recorded by the chosen point.
    pub(super) fn is_recorded(&self, id: Id) -> Result<bool, Refusal> {
        Ok(id <= self.cut
            || (!self.also.is_empty()
                && self
                    .recording(id)?
                    .is_some_and(|recording| self.also.contains(&recording.id))))
    }

    /// Whether its author counts, whenever it was recorded.
    pub fn heeds(&self, id: Id) -> Result<bool, Refusal> {
        let Some(counts) = self.counts.as_ref().filter(|_| !id.is_vocabulary()) else {
            return Ok(true);
        };
        Ok(self
            .recording(id)?
            .is_some_and(|recording| counts.contains(&recording.by)))
    }

    /// A datum the question names. The question is refused when the store did not hold it at the chosen point.
    pub fn named(&self, id: Id) -> Result<Rc<Datum>, Refusal> {
        match self.datum(id)? {
            Some(datum) if datum.is_dropped() => Err(Refusal::Dropped(id)),
            Some(datum) if id.is_vocabulary() || self.is_recorded(id)? => Ok(datum),
            _ => Err(Refusal::NotHeld(id)),
        }
    }

    pub fn datum(&self, id: Id) -> Result<Option<Rc<Datum>>, Refusal> {
        if let Some(datum) = self.datums.borrow().get(&id) {
            return Ok(datum.clone());
        }
        let datum = self.network.find(id)?.map(Rc::new);
        self.datums.borrow_mut().insert(id, datum.clone());
        Ok(datum)
    }

    /// A datum that another one connects, so the store must hold it.
    pub(crate) fn held(&self, id: Id) -> Result<Rc<Datum>, Refusal> {
        self.datum(id)?
            .ok_or_else(|| Refusal::Trouble(format!("datum {id} is connected, and missing")))
    }

    pub fn network(&self) -> &N {
        self.network
    }

    pub fn recording(&self, id: Id) -> Result<Option<Recording>, Refusal> {
        if let Some(recording) = self.recordings.borrow().get(&id) {
            return Ok(recording.clone());
        }
        let recording = self.network.recording(id)?;
        self.recordings.borrow_mut().insert(id, recording.clone());
        Ok(recording)
    }

    /// Recorded by the chosen point, by an author that counts. The starting vocabulary always counts.
    pub fn counted(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        Ok(self.is_recorded(id)? && self.heeds(id)?)
    }

    /// The same, where who recorded it is at hand.
    pub(super) fn counted_by(&self, id: Id, by: Option<Id>) -> Result<bool, Refusal> {
        match by {
            Some(by) if !id.is_vocabulary() => {
                Ok(self.is_recorded(id)? && self.counts.as_ref().is_none_or(|counts| counts.contains(&by)))
            }
            _ => self.counted(id),
        }
    }

    /// How many datums are kept to be read again.
    #[cfg(test)]
    pub(crate) fn kept(&self) -> usize {
        self.datums.borrow().len()
    }

    /// Everything that corrects a datum, whoever wrote it. A replacement also corrects what the replaced one corrected.
    pub(crate) fn correctors(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        correctors(|to, role| self.attached(to, role), id)
    }

    /// The corrections that make a datum corrected.
    pub fn corrected_by(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        let mut by = vec![];
        for one in self.correctors(id)? {
            if self.stands(one)? {
                by.push(one);
            }
        }
        Ok(by)
    }

    /// K24: some counted correction of it is not itself corrected.
    pub fn is_corrected(&self, id: Id) -> Result<bool, Refusal> {
        if let Some(corrected) = self.corrected.borrow().get(&id) {
            return Ok(*corrected);
        }
        // Corrections can correct each other in a chain of any length, so nothing here calls itself.
        let (mut found, mut open, mut seen) = (vec![], vec![id], HashSet::from([id]));
        while let Some(one) = open.pop() {
            let (withdrawn_by, replaced_by) = (self.attached(one, v::WITHDRAWS)?, self.attached(one, v::REPLACES)?);
            let known = self.upheld.borrow();
            let new = |by: &Id| !known.contains_key(by) && seen.insert(*by);
            open.extend(withdrawn_by.iter().chain(&replaced_by).copied().filter(new));
            found.push((one, withdrawn_by, replaced_by));
        }
        // A correction names only earlier captures, so newest first settles each one once.
        found.sort_unstable_by_key(|(one, ..)| std::cmp::Reverse(*one));
        let mut corrected = false;
        for (one, withdrawn_by, replaced_by) in found {
            let upheld = |by: &Id| self.upheld.borrow().get(by) == Some(&true);
            let is_replaced = replaced_by.iter().any(upheld);
            corrected = is_replaced || withdrawn_by.iter().any(upheld);
            self.corrected.borrow_mut().insert(one, corrected);
            // Nobody asked about this one as a correction.
            if one != id {
                let is_upheld = is_replaced || (!corrected && self.counted(one)?);
                self.upheld.borrow_mut().insert(one, is_upheld);
            }
        }
        Ok(corrected)
    }

    /// It counts, and nobody corrected it.
    pub fn stands(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.counted(id)? && !self.is_corrected(id)?)
    }

    pub(crate) fn taken(&self, id: Id) -> Result<Rc<Taken>, Refusal> {
        if let Some(taken) = self.taken.borrow().get(&id) {
            return Ok(taken.clone());
        }
        // Walk to the first of the chain, then take over forward, so a long chain needs no deep recursion.
        let mut chain = vec![id];
        while let Some(replaced) = self.held(chain[chain.len() - 1])?.one(v::REPLACES) {
            chain.push(replaced);
        }
        let mut before: Option<Rc<Taken>> = None;
        for at in (0..chain.len()).rev() {
            let datum = self.held(chain[at])?;
            let own = |role| datum.all(role).collect::<Vec<_>>();
            let old = before.take().unwrap_or_default();
            let or = |own: Vec<Id>, old: &Vec<Id>| if own.is_empty() { old.clone() } else { own };
            // A replacement keeps the source of what it replaced, unless its own recording says one (K19).
            let recording = self.recording(chain[at])?;
            let source = recording
                .as_ref()
                .and_then(|recording| recording.from)
                .or(old.source)
                .or(recording.map(|recording| recording.by));
            before = Some(Rc::new(Taken {
                scopes: or(own(v::CLAIMED_IN), &old.scopes),
                starts: datum.one(v::STARTS_AT).or(old.starts),
                ends: datum.one(v::ENDS_AT).or(old.ends),
                because: or(own(v::BECAUSE), &old.because),
                follows: or(own(v::FOLLOWS), &old.follows),
                source,
                chain: chain[at..].to_vec(),
            }));
        }
        let taken = before.unwrap_or_default();
        self.taken.borrow_mut().insert(id, taken.clone());
        Ok(taken)
    }

    /// The first fact of the chain that a fact stands in, through what it replaced.
    pub(crate) fn first(&self, id: Id) -> Result<Id, Refusal> {
        Ok(*self.taken(id)?.chain.last().unwrap_or(&id))
    }

    /// The line of values that a fact belongs to, by the fact that began it, or `None` for the one that the plain facts
    /// of its source make. A change and a correction belong to the line of the fact that they name (R1019).
    pub(crate) fn line_of_values(&self, id: Id) -> Result<Option<Id>, Refusal> {
        let (mut at, mut passed) = (id, vec![]);
        let mut seen = HashSet::new();
        let line = 'line: loop {
            if let Some(line) = self.values.borrow().get(&at) {
                break *line;
            }
            // Facts of one capture can follow each other in a circle.
            if !seen.insert(at) {
                break None;
            }
            passed.push(at);
            let taken = self.taken(at)?;
            for one in &taken.chain {
                let datum = self.held(*one)?;
                if datum
                    .one(v::FIELD)
                    .is_some_and(|field| datum.connects(Some(v::ADDED_BESIDE), field))
                {
                    break 'line Some(*one);
                }
            }
            let field = self.held(at)?.one(v::FIELD);
            match taken.follows.first() {
                Some(followed) if self.held(*followed)?.one(v::FIELD) == field => at = *followed,
                _ => break None,
            }
        };
        self.values
            .borrow_mut()
            .extend(passed.into_iter().map(|one| (one, line)));
        Ok(line)
    }

    /// The removals that count and are in effect at a place on the timeline of a scope, for a datum or for what it
    /// replaced. A removal is a datum too, so it can be corrected, end, and be removed itself (R1032).
    pub(crate) fn removed_by(&self, id: Id, scope: Option<Id>, at: i64) -> Result<Vec<Id>, Refusal> {
        let removals = self.removals_of(id, scope, at)?;
        if removals.is_empty() {
            return Ok(removals);
        }
        // Removals can remove each other in a chain of any length, so nothing here calls itself. They can do so in a circle
        // too, because what replaced a removed datum is removed with it. So this finds the circles, as Tarjan does: `open`
        // holds what is not settled, and each step of `path` its place there, which of its removals comes next, and the
        // first place that it leads back to.
        let mut settled: HashMap<Id, Vec<Id>> = HashMap::new();
        let (mut open, mut places) = (vec![(id, removals)], HashMap::from([(id, 0)]));
        let mut path = vec![(0, 0, 0)];
        while let Some((place, next, first)) = path.last_mut() {
            if let Some(&by) = open[*place].1.get(*next) {
                *next += 1;
                if settled.contains_key(&by) {
                    continue;
                }
                if let Some(met) = places.get(&by) {
                    *first = (*first).min(*met);
                    continue;
                }
                let new = open.len();
                places.insert(by, new);
                open.push((by, self.removals_of(by, scope, at)?));
                path.push((new, 0, new));
                continue;
            }
            let (place, first) = (*place, *first);
            path.pop();
            if let Some((_, _, before)) = path.last_mut() {
                *before = (*before).min(first);
            }
            if first == place {
                let mut circle = open.split_off(place);
                if circle.len() > 1 {
                    let mut placed = vec![];
                    for (one, by) in circle {
                        placed.push((self.place_in_circle(one)?, one, by));
                    }
                    placed.sort_unstable_by_key(|(place, one, _)| std::cmp::Reverse((*place, *one)));
                    circle = placed.into_iter().map(|(_, one, by)| (one, by)).collect();
                }
                // In a circle the newest is settled first, so what is not settled yet is the datum itself or an earlier
                // one of its circle, and does not remove it.
                for (one, mut by) in circle {
                    by.retain(|by| settled.get(by).is_some_and(Vec::is_empty));
                    settled.insert(one, by);
                }
            }
        }
        Ok(settled.remove(&id).unwrap_or_default())
    }

    /// The place of a removal among those of a circle: that of the datum that says what it removes. A replacement that
    /// names nothing to remove takes over what the one before it removes, and its place too (D154).
    fn place_in_circle(&self, id: Id) -> Result<Id, Refusal> {
        let (mut open, mut seen, mut last) = (vec![id], HashSet::from([id]), None);
        while let Some(at) = open.pop() {
            let datum = self.held(at)?;
            match datum.one(v::REMOVES) {
                Some(_) => last = last.max(Some(at)),
                None => open.extend(datum.all(v::REPLACES).filter(|one| seen.insert(*one))),
            }
        }
        Ok(last.unwrap_or(id))
    }

    /// What a datum replaced, itself or through others, and is not in its chain, because the chain goes on from the first
    /// one only where a datum replaces several.
    fn replaced_beside(&self, chain: &[Id]) -> Result<Vec<Id>, Refusal> {
        let mut beside: Vec<Id> = vec![];
        let mut next = 0;
        while let Some(at) = chain.get(next).or_else(|| beside.get(next - chain.len())).copied() {
            next += 1;
            for replaced in self.held(at)?.all(v::REPLACES) {
                if chain.get(next) != Some(&replaced) && !chain.contains(&replaced) && !beside.contains(&replaced) {
                    beside.push(replaced);
                }
            }
        }
        Ok(beside)
    }

    /// The same, also those that are removed themselves.
    fn removals_of(&self, id: Id, scope: Option<Id>, at: i64) -> Result<Vec<Id>, Refusal> {
        let mut by = vec![];
        let taken = self.taken(id)?;
        for earlier in taken.chain.iter().chain(&self.replaced_beside(&taken.chain)?) {
            let mut found = self.attached(*earlier, v::REMOVES)?;
            let mut next = 0;
            while next < found.len() {
                let removal = found[next];
                next += 1;
                for replacement in self.attached(removal, v::REPLACES)? {
                    // It stands in the place of the removal, unless it says itself what it removes.
                    let datum = self.held(replacement)?;
                    let removes = datum.one(v::REMOVES).is_none() || datum.connects(Some(v::REMOVES), *earlier);
                    if removes && !found.contains(&replacement) {
                        found.push(replacement);
                    }
                }
                if !by.contains(&removal)
                    && self.stands(removal)?
                    && self
                        .span(removal, scope)?
                        .is_some_and(|span| span.started(at) && !span.over(at))
                {
                    by.push(removal);
                }
            }
        }
        Ok(by)
    }

    /// The removals of a datum, and what ended it by following it, in the scopes that the datum is of itself.
    pub fn what_ended(&self, id: Id) -> Result<(Vec<Id>, Vec<Id>), Refusal> {
        let its_own = self.scopes_of(id)?;
        let scopes: Vec<Option<Id>> = match its_own.is_empty() {
            true => vec![None],
            false => its_own.into_iter().map(Some).collect(),
        };
        let (mut removed_by, mut followed_by) = (vec![], vec![]);
        for scope in scopes {
            let at = match self.at(scope) {
                // The time that is asked about can be none of a story.
                Err(Refusal::NotOnTimeline { .. }) => continue,
                at => at?,
            };
            removed_by.extend(self.removed_by(id, scope, at)?);
            followed_by.extend(self.followers(id, scope, at, 100)?.into_iter().map(|(id, _)| id));
        }
        for found in [&mut removed_by, &mut followed_by] {
            found.sort_unstable();
            found.dedup();
        }
        Ok((removed_by, followed_by))
    }

    /// The removals in effect at the time that is asked about.
    pub fn what_removed(&self, id: Id, scope: Option<Id>) -> Result<Vec<Id>, Refusal> {
        self.removed_by(id, scope, self.at(scope)?)
    }

    pub(crate) fn is_removed(&self, id: Id, scope: Option<Id>, at: i64) -> Result<bool, Refusal> {
        Ok(!self.removed_by(id, scope, at)?.is_empty())
    }

    /// Whether a datum that starts there was removed by then, such as a plan that was cancelled. It never held, so it ends
    /// nothing (R1032).
    pub(crate) fn never_started(&self, id: Id, scope: Option<Id>, span: Span) -> Result<bool, Refusal> {
        self.is_removed(id, scope, span.starts)
    }

    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    /// The scopes a datum holds in, with those it took over.
    pub fn scopes_of(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        Ok(self.taken(id)?.scopes.clone())
    }

    pub(crate) fn in_scope(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        let taken = self.taken(id)?;
        Ok(match scope {
            None => taken.scopes.is_empty(),
            Some(scope) => taken.scopes.contains(&scope),
        })
    }

    /// The points of a scope's own timeline with their places, or `None` when it uses the real one.
    fn line(&self, scope: Option<Id>) -> Result<Option<Rc<HashMap<Id, i64>>>, Refusal> {
        let Some(scope) = scope else { return Ok(None) };
        if let Some(line) = self.lines.borrow().get(&scope) {
            return Ok(line.clone());
        }
        let mut set = None;
        for (_, id) in self.network.attached(scope, Some(v::SUBJECT))? {
            if let Some(timeline) = self.held(id)?.one(v::TIMELINE) {
                if self.stands(id)? {
                    set = Some(timeline);
                }
            }
        }
        let line = match set {
            None => None,
            Some(set) => {
                let mut places = vec![];
                for (_, id) in self.network.attached(set, Some(v::SET))? {
                    if self.stands(id)? {
                        places.push(id);
                    }
                }
                let members = self.in_order(places)?;
                Some(Rc::new(
                    members
                        .iter()
                        .zip(0..)
                        .map(|(member, place)| (member.datum, place))
                        .collect(),
                ))
            }
        };
        self.lines.borrow_mut().insert(scope, line.clone());
        Ok(line)
    }

    /// The points of the timeline that a scope has of its own, in order.
    pub fn points(&self, scope: Id) -> Result<Option<Vec<Id>>, Refusal> {
        self.named(scope)?;
        Ok(self.line(Some(scope))?.map(|line| {
            let mut points: Vec<(i64, Id)> = line.iter().map(|(id, place)| (*place, *id)).collect();
            points.sort_unstable();
            points.into_iter().map(|(_, id)| id).collect()
        }))
    }

    pub fn has_own_timeline(&self, scope: Id) -> Result<bool, Refusal> {
        Ok(self.line(Some(scope))?.is_some())
    }

    pub(crate) fn place(&self, point: Id, scope: Option<Id>) -> Result<Option<i64>, Refusal> {
        match self.line(scope)? {
            Some(line) => Ok(line.get(&point).copied()),
            None => Ok(match self.held(point)?.content() {
                Some(Content::Text(text)) => moment::parse(text),
                _ => None,
            }),
        }
    }

    /// The chosen world time, as a place on the timeline of a scope.
    pub(crate) fn at(&self, scope: Option<Id>) -> Result<i64, Refusal> {
        let line = self.line(scope)?;
        match (self.world_time, line) {
            (None, None) => Ok(self.present),
            (None, Some(line)) => Ok(line.len() as i64 - 1),
            (Some(WorldTime::Time(at)), None) => Ok(at),
            (Some(WorldTime::Time(_)), Some(_)) => Err(Refusal::NotOnTimeline { point: None, scope }),
            (Some(WorldTime::Point(point)), _) => {
                self.named(point)?;
                self.place(point, scope)?.ok_or(Refusal::NotOnTimeline {
                    point: Some(point),
                    scope,
                })
            }
        }
    }

    /// Where a datum starts and ends, or `None` when one of the two is not on the timeline.
    pub(crate) fn span(&self, id: Id, scope: Option<Id>) -> Result<Option<Span>, Refusal> {
        let taken = self.taken(id)?;
        let starts = match taken.starts {
            None => Some(i64::MIN),
            Some(point) => self.place(point, scope)?,
        };
        let ends = match taken.ends {
            None => Some(None),
            Some(point) => self.place(point, scope)?.map(Some),
        };
        Ok(starts.zip(ends).map(|(starts, ends)| Span { starts, ends }))
    }

    /// Each datum that follows this one, or what it replaced, and has started, with its start. It ends this one (R211,
    /// R212). `most` says how many are enough.
    pub(super) fn followers(&self, id: Id, scope: Option<Id>, at: i64, most: usize) -> Result<Vec<(Id, i64)>, Refusal> {
        let mut found = vec![];
        for earlier in &self.taken(id)?.chain {
            let mut followers: Vec<Id> = self.attached(*earlier, v::FOLLOWS)?;
            let mut next = 0;
            while next < followers.len() {
                let follower = followers[next];
                next += 1;
                for replacement in self.attached(follower, v::REPLACES)? {
                    if !followers.contains(&replacement) {
                        followers.push(replacement);
                    }
                }
                if follower != id
                    && !found.iter().any(|(known, _)| *known == follower)
                    && self.stands(follower)?
                    && self.in_scope(follower, scope)?
                    && self.taken(follower)?.follows.contains(earlier)
                {
                    let span = self.span(follower, scope)?.filter(|span| span.started(at));
                    let Some(span) = span else { continue };
                    if !self.never_started(follower, scope, span)? {
                        found.push((follower, span.starts));
                        if found.len() == most {
                            return Ok(found);
                        }
                    }
                }
            }
        }
        Ok(found)
    }

    pub(super) fn ended_by_follower(&self, id: Id, scope: Option<Id>, at: i64) -> Result<Option<Id>, Refusal> {
        Ok(self.followers(id, scope, at, 1)?.first().map(|(id, _)| *id))
    }

    pub(crate) fn attached(&self, to: Id, role: Id) -> Result<Vec<Id>, Refusal> {
        if role != v::RECORDED && !self.has_role(to, role)? {
            return Ok(vec![]);
        }
        if let Some(found) = self.attached.borrow().get(&(to, role)) {
            return Ok(found.clone());
        }
        let found = attached(self.network, to, role)?;
        // What very much is attached to is not worth the memory.
        if found.len() <= 1000 {
            self.attached.borrow_mut().insert((to, role), found.clone());
        }
        Ok(found)
    }

    /// Whether some datum connects this one in this role. Asked of each datum many times, and mostly it is not.
    fn has_role(&self, to: Id, role: Id) -> Result<bool, Refusal> {
        if let Some(roles) = self.roles.borrow().get(&to) {
            return Ok(roles.contains(&role));
        }
        let roles = self.network.roles(to)?;
        let has = roles.contains(&role);
        self.roles.borrow_mut().insert(to, roles);
        Ok(has)
    }

    /// The facts of one field that connect a datum in a role, such as its subject or its value.
    pub(super) fn facts(&self, to: Id, role: Id, field: Id) -> Result<Vec<Id>, Refusal> {
        if let Some(found) = self.facts.borrow().get(&(to, role, field)) {
            return Ok(found.clone());
        }
        let mut found = vec![];
        if self.has_role(to, role)? {
            for id in self.network.together(&[(Some(role), to), (Some(v::FIELD), field)])? {
                if self.held(id)?.one(v::FIELD) == Some(field) {
                    found.push(id);
                }
            }
        }
        self.facts.borrow_mut().insert((to, role, field), found.clone());
        Ok(found)
    }

    /// Counted, not corrected, in the scope, and holding at the chosen world time.
    pub(crate) fn holds(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.counted(id)?
            && !self.is_corrected(id)?
            && self.is_about(id, scope)?
            && self.holds_in_time(id, scope)?)
    }

    /// A correction counts whatever scope it is in (K18), and so does a removal (R1032).
    pub(crate) fn is_about(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        let datum = self.held(id)?;
        Ok(self.in_scope(id, scope)? || ((datum.is_correction() || datum.is_removal()) && !datum.is_fact()))
    }

    pub fn holds_in_time(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        let datum = self.held(id)?;
        let at = self.at(scope)?;
        let Some(span) = self.span(id, scope)? else {
            return Ok(false);
        };
        if !span.started(at) || span.over(at) || self.is_removed(id, scope, at)? {
            return Ok(false);
        }
        if let (Some(thing), Some(field)) = (datum.one(v::SUBJECT), datum.one(v::FIELD)) {
            return match self.schema.rule(field).0 {
                v::CURRENT => Ok(!self.is_corrected(id)? && self.currently(thing, field, scope)?.contains(&id)),
                // No other fact ends one of a sum.
                v::SUM => Ok(true),
                _ => Ok(self.ended_by_follower(id, scope, at)?.is_none()),
            };
        }
        Ok(self.ended_by_follower(id, scope, at)?.is_none())
    }

    /// The datum that this one was merged into, followed to the end, or itself. Merges that end in a circle lead to the
    /// datum of that circle that was recorded first.
    pub(super) fn merged_into(&self, thing: Id) -> Result<Id, Refusal> {
        let mut seen = vec![thing];
        let mut at = thing;
        loop {
            let mut next = None;
            for merge in self.attached(at, v::DUPLICATE)? {
                let datum = self.held(merge)?;
                if datum.one(v::DUPLICATE).is_some() && self.stands(merge)? {
                    next = next.or_else(|| datum.all(v::OF).find(|one| *one != at));
                }
            }
            match next {
                None => return Ok(at),
                Some(next) => {
                    if let Some(start) = seen.iter().position(|one| *one == next) {
                        return Ok(seen.drain(start..).min().unwrap_or(thing));
                    }
                    seen.push(next);
                    at = next;
                }
            }
        }
    }

    /// The things merged with this one, itself included.
    pub fn merged(&self, thing: Id) -> Result<Vec<Id>, Refusal> {
        let mut all = vec![thing];
        let mut next = 0;
        while next < all.len() {
            for (role, other) in [(v::DUPLICATE, v::OF), (v::OF, v::DUPLICATE)] {
                for merge in self.attached(all[next], role)? {
                    let datum = self.held(merge)?;
                    if datum.one(v::DUPLICATE).is_none() || !self.stands(merge)? {
                        continue;
                    }
                    for joined in datum.all(other) {
                        if !all.contains(&joined) {
                            all.push(joined);
                        }
                    }
                }
            }
            next += 1;
        }
        Ok(all)
    }
}

pub(super) fn attached<N: Network + ?Sized>(network: &N, to: Id, role: Id) -> Result<Vec<Id>, Refusal> {
    let found = network.attached(to, Some(role))?;
    Ok(found.into_iter().map(|(_, id)| id).collect())
}

/// Reads through `attached`, so that one question can remember what it already asked.
pub(super) fn correctors(attached: impl Fn(Id, Id) -> Result<Vec<Id>, Refusal>, id: Id) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![];
    for role in [v::WITHDRAWS, v::REPLACES] {
        found.extend(attached(id, role)?);
    }
    let mut next = 0;
    while next < found.len() {
        for replacement in attached(found[next], v::REPLACES)? {
            if !found.contains(&replacement) {
                found.push(replacement);
            }
        }
        next += 1;
    }
    Ok(found)
}
