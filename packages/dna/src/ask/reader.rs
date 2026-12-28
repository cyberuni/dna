//! Which datums count, which are corrected, and which hold. Everything else asked is built on these.

use super::{
    inside::Looked,
    line::{Beside, Lines},
    moment,
    replaced::Taken,
    schema::{Parts, Times},
    state::{FieldState, Left, Other},
    within::{AsOf, Inside},
    Network, Only, RecordedBy, Refusal, Schema, Settings, Whose, WorldTime,
};
use crate::datum::{vocabulary as v, Content, Datum, Id, Recording};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

type Seen<K, V> = RefCell<HashMap<K, V>>;

/// A field of a thing in a scope. Things that were merged are one, so the first one of them stands for all.
pub(super) type InField = (Id, Id, Option<Id>);

/// The facts of a field, for each scope that they are of.
pub(super) type InScopes = HashMap<Option<Id>, Vec<Id>>;

/// The points of a timeline, each with its place and the membership that gives it.
type Points = HashMap<Id, (i64, Id)>;

/// A datum in a scope, at a place on its timeline.
type Placed = (Id, Option<Id>, i64);

/// What one question sees of the network. It remembers what it worked out, and is thrown away with the question.
pub struct Reader<'n, N: Network + ?Sized> {
    pub(super) network: &'n N,
    pub(super) cut: Id,
    pub(super) schema: Rc<Schema>,
    /// What was ever said of the view, for the schemas of other moments. Without a view, everything counts.
    parts: Option<Rc<Parts>>,
    pub(super) scopes: Vec<Option<Id>>,
    settings: Settings,
    /// Captures that count as recorded, though they came after the cut.
    also: Vec<Id>,
    pub(super) only: Only,
    counts: Option<HashSet<Id>>,
    /// The view that is asked about itself, and whom it included when, which then says who counts.
    itself: Option<(Id, Rc<Times>)>,
    /// These are taken as removed, to find out what would be there without them.
    pub(super) without: Rc<Vec<Id>>,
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
    /// What was captured decides these two, so they never change.
    pub(super) taken: Rc<Seen<Id, Rc<Taken>>>,
    pub(super) beside: Rc<Seen<Id, Rc<Beside>>>,
    /// Where each datum leads that only one other replaced, and after how many steps (`replaced`).
    pub(super) passes: Seen<(Id, bool), (Id, usize)>,
    /// Whether a fact came from one that it follows (R1021).
    pub(super) came_from: Rc<Seen<(Id, Id), bool>>,
    pub(super) last_corrected: Seen<Id, Option<Id>>,
    /// The removals of what somebody removed.
    pub(super) removed: Seen<Placed, Rc<Vec<Id>>>,
    /// Whether a removal is the record of an erasure. One removal can name a hundred thousand datums, and each asks this.
    erasing: Rc<Seen<Id, bool>>,
    /// All that were merged with each other, given for each of them, and the one that each was merged into in the end.
    merged: Seen<Id, Rc<Vec<Id>>>,
    leads_to: Seen<Id, Id>,
    /// The one of those that were merged that the newest things have, by the first of them.
    pub(super) listed: Seen<Id, Option<Id>>,
    /// Whether all that were merged with each other are removed, by the first of them.
    pub(super) away: Seen<Id, bool>,
    lines: Seen<Id, Option<Rc<Points>>>,
    /// The line of values that each fact belongs to. What was captured decides it, so it never changes.
    values: Rc<Seen<Id, Option<Id>>>,
    pub(super) current: Seen<InField, Rc<HashSet<Id>>>,
    pub(super) left: Seen<InField, Rc<Left>>,
    /// The facts of a field that stand, for each scope.
    pub(super) standing: Seen<InField, Rc<InScopes>>,
    /// Which fact of a field ends which.
    pub(super) ends: Seen<InField, Rc<Lines>>,
    pub(super) states: Seen<InField, Rc<FieldState>>,
    pub(super) others: Seen<InField, Rc<HashMap<Id, Other>>>,
}

/// A place in what was recorded, with the time that is the present there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Moment {
    /// The last recording that is part of it.
    pub cut: Id,
    pub present: i64,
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
        let last = network.last()?;
        let present = last.as_ref().map_or(settings.now, |last| last.at.max(settings.now));
        let newest = last.map_or(Id::BEFORE_MINTED, |last| last.id);
        let cut = match settings.recorded_by {
            None => newest,
            Some(RecordedBy::Time(at)) if at > present => return Err(Refusal::LaterThanNow),
            Some(RecordedBy::Time(at)) => network.last_until(at)?.map_or(Id::BEFORE_MINTED, |last| last.id),
            Some(RecordedBy::Datum(id)) => network.recording(id)?.ok_or(Refusal::NotHeld(id))?.id,
        };
        let parts = match (settings.view, &settings.whose) {
            (Some(view), _) => Some(Rc::new(Parts::read(network, view)?)),
            // Each field is then read as a view that sets no rule reads it (R16).
            (None, Whose::Every) => None,
            (None, _) => return Err(Refusal::NoView),
        };
        let schema = parts
            .as_ref()
            .map_or_else(|| Ok(Rc::default()), |parts| parts.at(cut))?;
        let counts = match &settings.whose {
            Whose::Every => None,
            Whose::Only(only) => Some(only.iter().copied().collect()),
            Whose::Included => Some(schema.includes.clone()),
        };
        let reader = Reader {
            network,
            cut,
            schema,
            parts,
            scopes: settings.scopes.clone(),
            settings: settings.clone(),
            also: vec![],
            only: Only::default(),
            counts,
            itself: None,
            without: Rc::default(),
            world_time: settings.world_time,
            present,
            datums: Rc::default(),
            recordings: Rc::default(),
            corrected: Seen::default(),
            upheld: Seen::default(),
            taken: Rc::default(),
            beside: Rc::default(),
            came_from: Rc::default(),
            passes: Seen::default(),
            last_corrected: Seen::default(),
            removed: Seen::default(),
            erasing: Rc::default(),
            merged: Seen::default(),
            leads_to: Seen::default(),
            listed: Seen::default(),
            away: Seen::default(),
            roles: Rc::default(),
            attached: Rc::default(),
            facts: Rc::default(),
            lines: Seen::default(),
            values: Rc::default(),
            current: Seen::default(),
            left: Seen::default(),
            standing: Seen::default(),
            ends: Seen::default(),
            states: Seen::default(),
            others: Seen::default(),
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
        let schema = match self.parts.as_ref().map(|parts| parts.at(moment.cut)) {
            None | Some(Err(Refusal::NotYetAView(_))) => self.schema.clone(),
            Some(schema) => schema?,
        };
        let counts = match &self.settings.whose {
            Whose::Included => Some(schema.includes.clone()),
            _ => self.counts.clone(),
        };
        Ok(Reader {
            cut: moment.cut,
            schema,
            also: also.to_vec(),
            counts,
            world_time: world_time.map(WorldTime::Point),
            present: moment.present,
            ..self.afresh()
        })
    }

    /// The same question. It shares what is the same at every moment, and has nothing else worked out yet.
    fn afresh(&self) -> Self {
        Reader {
            network: self.network,
            cut: self.cut,
            schema: self.schema.clone(),
            parts: self.parts.clone(),
            scopes: self.scopes.clone(),
            settings: self.settings.clone(),
            also: self.also.clone(),
            only: Only::default(),
            counts: self.counts.clone(),
            itself: self.itself.clone(),
            without: self.without.clone(),
            world_time: self.world_time,
            present: self.present,
            datums: self.datums.clone(),
            recordings: self.recordings.clone(),
            corrected: Seen::default(),
            upheld: Seen::default(),
            taken: self.taken.clone(),
            beside: self.beside.clone(),
            came_from: self.came_from.clone(),
            passes: Seen::default(),
            last_corrected: Seen::default(),
            removed: Seen::default(),
            erasing: self.erasing.clone(),
            merged: Seen::default(),
            leads_to: Seen::default(),
            listed: Seen::default(),
            away: Seen::default(),
            roles: self.roles.clone(),
            attached: self.attached.clone(),
            facts: self.facts.clone(),
            lines: Seen::default(),
            values: self.values.clone(),
            current: Seen::default(),
            left: Seen::default(),
            standing: Seen::default(),
            ends: Seen::default(),
            states: Seen::default(),
            others: Seen::default(),
        }
    }

    /// What a question about this view has to know of the whole store, whoever recorded it (K61). `takes_out` is the role in
    /// which a view takes something out.
    pub fn inside(&self, at: Looked, takes_out: Option<Id>) -> Result<Inside<'n, N>, Refusal> {
        let whole = |scope: Option<Id>, world_time: Option<WorldTime>| Reader {
            counts: None,
            itself: None,
            scopes: vec![scope],
            world_time,
            ..self.afresh()
        };
        // Here it is chosen at which date all is read that has no scope. A point of a story is no date, so it is the present.
        let date = match self.world_time {
            Some(WorldTime::Time(date)) => date,
            _ => self.present,
        };
        let dates = whole(None, Some(WorldTime::Time(date)));
        let scopes = self.scopes.iter().flatten();
        let scopes = scopes.map(|scope| (*scope, whole(Some(*scope), self.world_time)));
        Inside::new(AsOf::new(dates, scopes.collect(), takes_out), at)
    }

    /// Comes right after all that can be recorded by the moment.
    pub(super) fn end(&self) -> Id {
        self.also.iter().fold(self.cut, |last, one| last.max(*one)).later(1)
    }

    /// A question to a view about itself: whether it is removed. What somebody recorded counts when the view included them
    /// at that point, so whether the view is there does not change with whom it includes (R1147). Of a view that never
    /// included anybody, only what its own author recorded counts (capture#R1250): who recorded the view itself, and not
    /// who said that it is one.
    pub fn of_view_itself(network: &'n N, view: Id, now: i64) -> Result<Self, Refusal> {
        let own = match Reader::new(network, &Settings::of(view, now)) {
            Err(Refusal::NotAView(_)) => None,
            reader => Some(reader?),
        };
        let times = own
            .as_ref()
            .and_then(|own| own.parts.as_ref())
            .map(|parts| parts.times());
        if let (Some(mut own), Some(times)) = (own, times.filter(|times| !times.is_nobody())) {
            own.itself = Some((view, Rc::new(times)));
            return Ok(own);
        }
        let recording = network.recording(view)?.ok_or(Refusal::NotAView(view))?;
        let of_its_author = Settings {
            view: None,
            whose: Whose::Every,
            ..Settings::of(view, now)
        };
        let mut reader = Reader::new(network, &of_its_author)?;
        reader.itself = Some((view, Rc::new(Times::of_author(&recording))));
        Ok(reader)
    }

    /// Whether what this one records about the view itself counts now, when a view is asked about itself.
    pub fn is_decided_by(&self, by: Id) -> bool {
        self.itself.as_ref().is_some_and(|(_, times)| times.count_now(by))
    }

    /// The reader that says whether a datum is removed when that is not this one: for a view, the view itself.
    pub(super) fn judge_of(&self, id: Id) -> Result<Option<Self>, Refusal> {
        if self.itself.as_ref().is_some_and(|(view, _)| *view == id) || !self.has_role(id, v::TYPED)? {
            return Ok(None);
        }
        for said in self.attached(id, v::TYPED)? {
            if self.held(said)?.one(v::TYPE) == Some(v::VIEW) {
                let judge = Reader::of_view_itself(self.network, id, self.settings.now)?;
                // It includes nobody, so what it is in other views is not its own to say. Anybody can call a datum a view, and
                // that must not change for whom a removal of it counts.
                if judge.itself.as_ref().is_some_and(|(_, times)| times.is_of_author()) {
                    return Ok(None);
                }
                let moment = Moment {
                    cut: self.cut,
                    present: self.present,
                };
                let judge = judge.at_moment(moment, &self.also, None)?;
                return Ok(Some(judge.taking_as_removed(self.without.clone())));
            }
        }
        Ok(None)
    }

    /// The same question, as it would be answered if these were removed too.
    pub fn taking_as_removed(mut self, without: Rc<Vec<Id>>) -> Self {
        self.without = without;
        self.removed.borrow_mut().clear();
        self.away.borrow_mut().clear();
        self
    }

    /// The same question, when what everybody recorded counts.
    pub fn of_everybody(&self) -> Result<Self, Refusal> {
        let settings = Settings {
            whose: Whose::Every,
            ..self.settings.clone()
        };
        Reader::new(self.network, &settings)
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

    /// Whether the view includes its author, whenever it was recorded. No place asks this itself: see `stands` and
    /// `is_shown`.
    fn is_by_included(&self, id: Id) -> Result<bool, Refusal> {
        if let Some((_, times)) = self.itself.as_ref().filter(|_| !id.is_vocabulary()) {
            return Ok(self.recording(id)?.is_some_and(|recording| times.counts(&recording)));
        }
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

    /// Recorded by the chosen point, by an author whom the view includes. A word of DNA always is. Both of the questions
    /// below go by this for now, so a place that asks one of them does not ask this.
    pub fn counted(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        Ok(self.is_recorded(id)? && self.is_by_included(id)?)
    }

    // Two questions are asked of an entry. "Does it hold" is asked where something is worked out: what corrects, removes,
    // ends, merges or places what. "Is it shown" is asked of what an answer gives, or leads to. Both go by who recorded it
    // for now, so they agree. No place may rest on that: what holds is going to be asked of the whole store, and then an
    // entry that is not shown can end one that is. A place that needs both asks both.

    /// Does it hold: whether it has a say in what holds, unless it is corrected.
    fn has_a_say(&self, id: Id) -> Result<bool, Refusal> {
        self.counted(id)
    }

    /// Does it hold: it has a say, and nobody corrected it. When and where it holds is asked with `holds`.
    pub fn stands(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.has_a_say(id)? && !self.is_corrected(id)?)
    }

    /// Does it hold: it stands, in the scope, and at the chosen world time.
    pub(crate) fn holds(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.stands(id)? && self.is_about(id, scope)? && self.holds_in_time(id, scope)?)
    }

    /// Is it shown: whether an answer can give it. This says nothing of whether it holds, so a question for what was
    /// corrected asks it too.
    pub fn is_shown(&self, id: Id) -> Result<bool, Refusal> {
        self.counted(id)
    }

    /// Is it shown, whenever it was recorded.
    pub fn is_shown_whenever_recorded(&self, id: Id) -> Result<bool, Refusal> {
        self.is_by_included(id)
    }

    /// Both questions.
    pub(crate) fn is_shown_and_holds(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.is_shown(id)? && self.holds(id, scope)?)
    }

    /// Is it shown, where who recorded it is at hand.
    pub(super) fn is_shown_by(&self, id: Id, by: Option<Id>) -> Result<bool, Refusal> {
        match by {
            Some(by) if !id.is_vocabulary() && self.itself.is_none() => {
                Ok(self.is_recorded(id)? && self.counts.as_ref().is_none_or(|counts| counts.contains(&by)))
            }
            _ => self.is_shown(id),
        }
    }

    /// How many datums are kept to be read again.
    #[cfg(test)]
    pub(crate) fn kept(&self) -> usize {
        self.datums.borrow().len()
    }

    /// Everything that corrects a datum, whoever wrote it. A replacement also corrects what the replaced one corrected.
    pub(crate) fn correctors(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        self.correctors_of(&[id])
    }

    /// The same for several, each once.
    pub(crate) fn correctors_of(&self, ids: &[Id]) -> Result<Vec<Id>, Refusal> {
        correctors(|to, role| self.attached(to, role), ids)
    }

    /// K24: some counted correction of it is not itself corrected.
    pub fn is_corrected(&self, id: Id) -> Result<bool, Refusal> {
        if let Some(corrected) = self.corrected.borrow().get(&id) {
            return Ok(*corrected);
        }
        // Most are named by no correction.
        if !self.has_role(id, v::WITHDRAWS)? && !self.has_role(id, v::REPLACES)? {
            return Ok(false);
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
                let is_upheld = is_replaced || (!corrected && self.has_a_say(one)?);
                self.upheld.borrow_mut().insert(one, is_upheld);
            }
        }
        Ok(corrected)
    }

    /// The line of values that a fact belongs to, by the fact that began it, or `None` for the one that the plain facts
    /// of its source make. A change and a correction belong to the line of the fact that they name (R1019).
    pub(crate) fn line_of_values(&self, id: Id) -> Result<Option<Id>, Refusal> {
        let (mut at, mut passed) = (id, vec![]);
        let mut seen = HashSet::new();
        let line = loop {
            if let Some(line) = self.values.borrow().get(&at) {
                break *line;
            }
            // Facts of one capture can follow each other in a circle.
            if !seen.insert(at) {
                break None;
            }
            passed.push(at);
            let taken = self.taken(at)?;
            if taken.begins.is_some() {
                break taken.begins;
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
        if self.without.contains(&id) {
            return Ok(vec![id]);
        }
        if let Some(known) = self.removed.borrow().get(&(id, scope, at)) {
            return Ok(known.to_vec());
        }
        if self.has_role(id, v::REMOVES)? {
            if let Some(judge) = self.judge_of(id)? {
                let by = judge.removed_by(id, scope, at)?;
                self.removed.borrow_mut().insert((id, scope, at), Rc::new(by.clone()));
                return Ok(by);
            }
        } else if self.without.is_empty() && self.held(id)?.one(v::REPLACES).is_none() {
            // Most are named by no removal, and took the place of nothing that one could name.
            return Ok(vec![]);
        }
        for one in self.without.iter() {
            self.removed.borrow_mut().insert((*one, scope, at), Rc::new(vec![*one]));
        }
        let removals = self.removals_of(id, scope, at)?;
        if removals.is_empty() {
            return Ok(removals);
        }
        // Removals can remove each other in a chain of any length, so nothing here calls itself. They can do so in a circle
        // too, because what replaced a removed datum is removed with it. So this finds the circles, as Tarjan does: `open`
        // holds what is not settled, and each step of `path` its place there, which of its removals comes next, and the
        // first place that it leads back to.
        let (mut open, mut places) = (vec![(id, removals)], HashMap::from([(id, 0)]));
        let mut path = vec![(0, 0, 0)];
        while let Some((place, next, first)) = path.last_mut() {
            if let Some(&by) = open[*place].1.get(*next) {
                *next += 1;
                if self.removed.borrow().contains_key(&(by, scope, at)) {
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
                        // A replacement that names nothing to remove takes over what the one before it removes, and its
                        // place too (D154).
                        placed.push((self.taken(one)?.removes.unwrap_or(one), one, by));
                    }
                    placed.sort_unstable_by_key(|(place, one, _)| std::cmp::Reverse((*place, *one)));
                    circle = placed.into_iter().map(|(_, one, by)| (one, by)).collect();
                }
                // In a circle the newest is settled first, so what is not settled yet is the datum itself or an earlier
                // one of its circle, and does not remove it.
                for (one, mut by) in circle {
                    let mut settled = self.removed.borrow_mut();
                    by.retain(|by| settled.get(&(*by, scope, at)).is_some_and(|by| by.is_empty()));
                    settled.insert((one, scope, at), Rc::new(by));
                }
            }
        }
        let settled = self.removed.borrow();
        Ok(settled.get(&(id, scope, at)).map_or(vec![], |by| by.to_vec()))
    }

    fn is_erasure(&self, removal: Id) -> Result<bool, Refusal> {
        if let Some(known) = self.erasing.borrow().get(&removal) {
            return Ok(*known);
        }
        let is_one = self.held(removal)?.one(v::ERASED).is_some();
        self.erasing.borrow_mut().insert(removal, is_one);
        Ok(is_one)
    }

    /// The same, also those that are removed themselves.
    fn removals_of(&self, id: Id, scope: Option<Id>, at: i64) -> Result<Vec<Id>, Refusal> {
        let (mut by, mut seen) = (vec![], HashSet::new());
        for earlier in self.removed_with(id)? {
            let mut removals = vec![];
            for removal in self.attached(earlier, v::REMOVES)? {
                if !self.is_erasure(removal)? {
                    removals.push(removal);
                } else if self.is_recorded(removal)? && seen.insert(removal) {
                    // What was erased as a whole is gone in every view and at every time, and nothing takes that back.
                    self.removed.borrow_mut().insert((removal, scope, at), Rc::default());
                    by.push(removal);
                }
            }
            for removal in self.standing_for(removals, Some(earlier))? {
                if self
                    .span(removal, scope)?
                    .is_some_and(|span| span.started(at) && !span.over(at))
                    && seen.insert(removal)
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
        Ok(self.taken(id)?.scopes.to_vec())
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

    /// The points of a scope's own timeline with their places, or `None` when it uses the real one. What holds is worked out
    /// from them, so this does not ask whether they are shown.
    fn line(&self, scope: Option<Id>) -> Result<Option<Rc<Points>>, Refusal> {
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
                        .map(|(member, place)| (member.datum, (place, member.membership)))
                        .collect(),
                ))
            }
        };
        self.lines.borrow_mut().insert(scope, line.clone());
        Ok(line)
    }

    /// The points of the timeline that a scope has of its own, in order, as far as they are shown.
    pub fn points(&self, scope: Id) -> Result<Option<Vec<Id>>, Refusal> {
        self.named(scope)?;
        let Some(line) = self.line(Some(scope))? else {
            return Ok(None);
        };
        let mut points = vec![];
        for (id, (place, membership)) in line.iter() {
            if self.is_shown(*membership)? {
                points.push((*place, *id));
            }
        }
        points.sort_unstable();
        Ok(Some(points.into_iter().map(|(_, id)| id).collect()))
    }

    pub fn has_own_timeline(&self, scope: Id) -> Result<bool, Refusal> {
        Ok(self.line(Some(scope))?.is_some())
    }

    pub(crate) fn place(&self, point: Id, scope: Option<Id>) -> Result<Option<i64>, Refusal> {
        match self.line(scope)? {
            Some(line) => Ok(line.get(&point).map(|(place, _)| *place)),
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
        let (mut found, mut seen) = (vec![], HashSet::new());
        for earlier in self.chain_where(id, |taken| taken.followed)? {
            let followers = self.attached(earlier, v::FOLLOWS)?;
            for follower in self.standing_for(followers, None)? {
                if follower != id
                    && !seen.contains(&follower)
                    && self.in_scope(follower, scope)?
                    && self.taken(follower)?.follows.contains(&earlier)
                {
                    let span = self.span(follower, scope)?.filter(|span| span.started(at));
                    let Some(span) = span else { continue };
                    if !self.never_started(follower, scope, span)? {
                        seen.insert(follower);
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

    /// Whether some datum says something of this one, or merges it with one of which something may be said.
    pub(crate) fn may_be_named(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.has_role(id, v::SUBJECT)? || self.has_role(id, v::DUPLICATE)? || self.has_role(id, v::OF)?)
    }

    /// Whether some datum connects this one in this role. Asked of each datum many times, and mostly it is not.
    pub(crate) fn has_role(&self, to: Id, role: Id) -> Result<bool, Refusal> {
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
    pub fn merged_into(&self, thing: Id) -> Result<Id, Refusal> {
        let (mut way, mut places) = (vec![], HashMap::new());
        let mut at = thing;
        let end = loop {
            if let Some(known) = self.leads_to.borrow().get(&at) {
                break *known;
            }
            if let Some(start) = places.insert(at, way.len()) {
                break way[start..].iter().copied().min().unwrap_or(at);
            }
            way.push(at);
            let mut next = None;
            for merge in self.attached(at, v::DUPLICATE)? {
                let datum = self.held(merge)?;
                if datum.one(v::DUPLICATE).is_some() && self.stands(merge)? {
                    next = next.or_else(|| datum.all(v::OF).find(|one| *one != at));
                }
            }
            match next {
                None => break at,
                Some(next) => at = next,
            }
        };
        self.leads_to.borrow_mut().extend(way.into_iter().map(|one| (one, end)));
        Ok(end)
    }

    /// The things merged with this one, itself included, in the same order for each of them.
    pub(crate) fn all_merged(&self, thing: Id) -> Result<Rc<Vec<Id>>, Refusal> {
        if let Some(merged) = self.merged.borrow().get(&thing) {
            return Ok(merged.clone());
        }
        let merged = Rc::new(self.merged(thing)?);
        let each = merged.iter().map(|one| (*one, merged.clone()));
        self.merged.borrow_mut().extend(each);
        Ok(merged)
    }

    /// The same, this one first and then those that are the fewest merges away.
    pub fn merged(&self, thing: Id) -> Result<Vec<Id>, Refusal> {
        let (mut all, mut seen) = (vec![thing], HashSet::from([thing]));
        let mut next = 0;
        while next < all.len() {
            for (role, other) in [(v::DUPLICATE, v::OF), (v::OF, v::DUPLICATE)] {
                for merge in self.attached(all[next], role)? {
                    let datum = self.held(merge)?;
                    if datum.one(v::DUPLICATE).is_none() || !self.stands(merge)? {
                        continue;
                    }
                    all.extend(datum.all(other).filter(|joined| seen.insert(*joined)));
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
pub(super) fn correctors(
    attached: impl Fn(Id, Id) -> Result<Vec<Id>, Refusal>,
    ids: &[Id],
) -> Result<Vec<Id>, Refusal> {
    let (mut found, mut seen) = (vec![], HashSet::new());
    for id in ids {
        for role in [v::WITHDRAWS, v::REPLACES] {
            found.extend(attached(*id, role)?.into_iter().filter(|one| seen.insert(*one)));
        }
    }
    let mut next = 0;
    while next < found.len() {
        for replacement in attached(found[next], v::REPLACES)? {
            if seen.insert(replacement) {
                found.push(replacement);
            }
        }
        next += 1;
    }
    Ok(found)
}
