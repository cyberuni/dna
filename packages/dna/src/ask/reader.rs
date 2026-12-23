//! Which datums count, which are corrected, and which hold. Everything else asked is built on these.

use super::{moment, Network, Only, RecordedBy, Refusal, Schema, Settings, Voices, WorldTime};
use crate::datum::{vocabulary as v, Content, Datum, Id, Recording};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

type Seen<K, V> = RefCell<HashMap<K, V>>;

/// One question's view of the network. It remembers what it worked out, and is thrown away with the question.
pub struct Reader<'n, N: Network + ?Sized> {
    pub(super) network: &'n N,
    pub(super) cut: Id,
    pub(super) schema: Schema,
    pub(super) scopes: Vec<Option<Id>>,
    pub(super) only: Only,
    counts: Option<HashSet<Id>>,
    world_time: Option<WorldTime>,
    present: i64,
    datums: Seen<Id, Option<Rc<Datum>>>,
    recordings: Seen<Id, Option<Recording>>,
    corrected: Seen<Id, bool>,
    taken: Seen<Id, Rc<Taken>>,
    roles: Seen<Id, Vec<Id>>,
    lines: Seen<Id, Option<Rc<HashMap<Id, i64>>>>,
    pub(super) current: Seen<(Id, Id, Option<Id>), Rc<HashSet<Id>>>,
}

/// What a datum says of its own place, with what it takes over from the datum it replaced.
#[derive(Debug, Default)]
pub(super) struct Taken {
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
pub(super) struct Span {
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
        let instance = settings.instance.ok_or(Refusal::NoInstance)?;
        let last = network.last()?;
        let present = last.as_ref().map_or(settings.now, |last| last.at.max(settings.now));
        let newest = last.map_or(Id(0), |last| last.id);
        let cut = match settings.recorded_by {
            None => newest,
            Some(RecordedBy::Time(at)) if at > present => return Err(Refusal::LaterThanNow),
            Some(RecordedBy::Time(at)) => network.last_until(at)?.map_or(Id(0), |last| last.id),
            Some(RecordedBy::Datum(id)) => network.recording(id)?.ok_or(Refusal::NotHeld(id))?.id,
        };
        let schema = Schema::read(network, instance, cut)?;
        let counts = match &settings.voices {
            Voices::Every => None,
            Voices::Only(voices) => Some(voices.iter().copied().collect()),
            Voices::Schema => Some(schema.voices.clone()),
        };
        let reader = Reader {
            network,
            cut,
            schema,
            scopes: settings.scopes.clone(),
            only: Only::default(),
            counts,
            world_time: settings.world_time,
            present,
            datums: Seen::default(),
            recordings: Seen::default(),
            corrected: Seen::default(),
            taken: Seen::default(),
            roles: Seen::default(),
            lines: Seen::default(),
            current: Seen::default(),
        };
        for scope in settings.scopes.iter().flatten() {
            reader.named(*scope)?;
        }
        for scope in &settings.scopes {
            reader.at(*scope)?;
        }
        Ok(reader)
    }

    /// A datum the question names. The question is refused when the store did not hold it at the chosen point.
    pub fn named(&self, id: Id) -> Result<Rc<Datum>, Refusal> {
        match self.datum(id)? {
            Some(datum) if datum.is_dropped() => Err(Refusal::Dropped(id)),
            Some(datum) if id.is_vocabulary() || id <= self.cut => Ok(datum),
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
    pub(super) fn held(&self, id: Id) -> Result<Rc<Datum>, Refusal> {
        self.datum(id)?
            .ok_or_else(|| Refusal::Trouble(format!("datum {} is connected, and missing", id.0)))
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

    /// Recorded by the chosen point, by an author among the chosen voices. The starting vocabulary always counts.
    pub(super) fn counted(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        if id > self.cut {
            return Ok(false);
        }
        let Some(counts) = &self.counts else {
            return Ok(true);
        };
        Ok(self
            .recording(id)?
            .is_some_and(|recording| counts.contains(&recording.by)))
    }

    /// Everything that corrects a datum, whoever wrote it. A replacement also corrects what the replaced one corrected.
    pub(super) fn correctors(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        correctors(|to, role| self.attached(to, role), id)
    }

    /// K24: some counted correction of it is not itself corrected.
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

    pub fn is_corrected(&self, id: Id) -> Result<bool, Refusal> {
        if let Some(corrected) = self.corrected.borrow().get(&id) {
            return Ok(*corrected);
        }
        // A correction names only earlier captures, so this always ends.
        let mut corrected = false;
        for by in self.correctors(id)? {
            if self.counted(by)? && !self.is_corrected(by)? {
                corrected = true;
                break;
            }
        }
        self.corrected.borrow_mut().insert(id, corrected);
        Ok(corrected)
    }

    pub(super) fn stands(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.counted(id)? && !self.is_corrected(id)?)
    }

    pub(super) fn taken(&self, id: Id) -> Result<Rc<Taken>, Refusal> {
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

    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    /// The scopes a datum holds in, with those it took over.
    pub fn scopes_of(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        Ok(self.taken(id)?.scopes.clone())
    }

    pub(super) fn in_scope(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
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
        Ok(self.line(Some(scope))?.map(|line| {
            let mut points: Vec<(i64, Id)> = line.iter().map(|(id, place)| (*place, *id)).collect();
            points.sort_unstable();
            points.into_iter().map(|(_, id)| id).collect()
        }))
    }

    pub fn has_own_timeline(&self, scope: Id) -> Result<bool, Refusal> {
        Ok(self.line(Some(scope))?.is_some())
    }

    fn place(&self, point: Id, scope: Option<Id>) -> Result<Option<i64>, Refusal> {
        match self.line(scope)? {
            Some(line) => Ok(line.get(&point).copied()),
            None => Ok(match self.held(point)?.content() {
                Some(Content::Text(text)) => moment::parse(text),
                _ => None,
            }),
        }
    }

    /// The chosen world time, as a place on the timeline of a scope.
    pub(super) fn at(&self, scope: Option<Id>) -> Result<i64, Refusal> {
        let line = self.line(scope)?;
        match (self.world_time, line) {
            (None, None) => Ok(self.present),
            (None, Some(line)) => Ok(line.len() as i64 - 1),
            (Some(WorldTime::Time(at)), None) => Ok(at),
            (Some(WorldTime::Time(_)), Some(_)) => Err(Refusal::NotOnTimeline(None)),
            (Some(WorldTime::Point(point)), _) => {
                self.named(point)?;
                self.place(point, scope)?.ok_or(Refusal::NotOnTimeline(Some(point)))
            }
        }
    }

    /// Where a datum starts and ends, or `None` when one of the two is not on the timeline.
    pub(super) fn span(&self, id: Id, scope: Option<Id>) -> Result<Option<Span>, Refusal> {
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

    /// The datum that follows this one, or what it replaced, and has started. It ends this one (R211, R212).
    pub(super) fn ended_by_follower(&self, id: Id, scope: Option<Id>, at: i64) -> Result<Option<Id>, Refusal> {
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
                    && self.stands(follower)?
                    && self.in_scope(follower, scope)?
                    && self.taken(follower)?.follows.contains(earlier)
                    && self.span(follower, scope)?.is_some_and(|span| span.started(at))
                {
                    return Ok(Some(follower));
                }
            }
        }
        Ok(None)
    }

    pub(super) fn attached(&self, to: Id, role: Id) -> Result<Vec<Id>, Refusal> {
        if role != v::RECORDED && !self.has_role(to, role)? {
            return Ok(vec![]);
        }
        attached(self.network, to, role)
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
        let mut found = vec![];
        if self.has_role(to, role)? {
            for id in self.network.together(&[(Some(role), to), (Some(v::FIELD), field)])? {
                if self.held(id)?.one(v::FIELD) == Some(field) {
                    found.push(id);
                }
            }
        }
        Ok(found)
    }

    /// Counted, not corrected, in the scope, and holding at the chosen world time.
    pub(super) fn holds(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.counted(id)?
            && !self.is_corrected(id)?
            && self.is_about(id, scope)?
            && self.holds_in_time(id, scope)?)
    }

    /// A correction counts whatever scope it is in (K18).
    pub(super) fn is_about(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.in_scope(id, scope)? || (self.held(id)?.is_correction() && !self.held(id)?.is_fact()))
    }

    pub(super) fn holds_in_time(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        let datum = self.held(id)?;
        let at = self.at(scope)?;
        let Some(span) = self.span(id, scope)? else {
            return Ok(false);
        };
        if !span.started(at) || span.over(at) {
            return Ok(false);
        }
        if let (Some(thing), Some(field)) = (datum.one(v::SUBJECT), datum.one(v::FIELD)) {
            return match self.schema.rule(field).0 {
                v::CURRENT => Ok(!self.is_corrected(id)? && self.currently(thing, field, scope)?.contains(&id)),
                // Nothing else ends a fact of a sum.
                v::SUM => Ok(true),
                _ => Ok(self.ended_by_follower(id, scope, at)?.is_none()),
            };
        }
        Ok(self.ended_by_follower(id, scope, at)?.is_none())
    }

    /// The things merged with this one, itself included.
    pub(super) fn merged(&self, thing: Id) -> Result<Vec<Id>, Refusal> {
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
