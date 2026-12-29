//! Which datums count, which are corrected, and which hold. Everything else asked is built on these.

use super::{
    before::judge_of_views,
    inside::Looked,
    line::{Beside, Lines},
    moment,
    replaced::Taken,
    schema::is_view,
    state::{FieldState, Left, Other},
    within::{AsOf, Inside},
    Network, Only, RecordedBy, Refusal, Schema, Settings, WorldTime,
};
use crate::datum::{vocabulary as v, Content, Datum, Id, Recording};
use std::{
    cell::{Cell, OnceCell, RefCell},
    collections::{BTreeSet, HashMap, HashSet},
    rc::Rc,
};

type Seen<K, V> = RefCell<HashMap<K, V>>;

/// A field of a thing in a scope. Things that were merged are one, so the first one of them stands for all.
pub(super) type InField = (Id, Id, Option<Id>);

/// The facts of a field, for each scope that they are of.
pub(super) type InScopes = HashMap<Option<Id>, Vec<Id>>;

/// The points of a timeline, each with its place and the memberships that put it there.
type Points = HashMap<Id, (i64, Vec<Id>)>;

/// A datum in a scope, at a place on its timeline.
type Placed = (Id, Option<Id>, i64);

/// What one question sees of the network. It remembers what it worked out, and is thrown away with the question.
pub struct Reader<'n, N: Network + ?Sized> {
    pub(super) network: &'n N,
    pub(super) cut: Id,
    pub(super) schema: Rc<Schema>,
    pub(super) scopes: Vec<Option<Id>>,
    settings: Settings,
    /// Captures that count as recorded, though they came after the cut.
    also: Vec<Id>,
    pub(super) only: Only,
    /// What an older DNA recorded and has no effect in the view that this one judges (R1273).
    left_out: Option<Rc<HashSet<Id>>>,
    seeing: Rc<Seeing<'n, N>>,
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
    /// What was captured decides it, so it never changes.
    pub(super) taken: Rc<Seen<Id, Rc<Taken>>>,
    /// Whether a removal that also withdraws a datum has it passed over (R1344), and those that are, of all that followed or replaced one.
    pub(super) passed_over: Seen<Id, bool>,
    pub(super) passed_over_at: Seen<Id, Rc<Vec<Id>>>,
    /// What is passed over bears on it, so it is of one moment.
    pub(super) beside: Seen<Id, Rc<Beside>>,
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

/// What the question sees, which readers of other moments share. `None` in place of a view is the whole store.
struct Seeing<'n, N: Network + ?Sized> {
    view: Option<Id>,
    /// The point of the question itself.
    cut: Id,
    present: i64,
    world_time: Option<WorldTime>,
    scopes: Vec<Option<Id>>,
    /// Whose records are given, when the question names some (ask#R239).
    only: Option<HashSet<Id>>,
    /// It also takes what was corrected or removed (R1202).
    is_for_history: Cell<bool>,
    /// It asks for that beside what it would give without it (R1064).
    is_history_too: Cell<bool>,
    /// What the question names, which counts as in the view for it (R12).
    named: RefCell<HashSet<Id>>,
    now: OnceCell<Inside<'n, N>>,
    history: OnceCell<Inside<'n, N>>,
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
        match settings.view {
            Some(view) if !is_view(network, view, Id::AFTER_ALL)? => return Err(Refusal::NotAView(view)),
            Some(view) if !view.is_vocabulary() && view > cut => return Err(Refusal::NotYetAView(view)),
            // Each field is then read as a view that sets no rule reads it (R16).
            None if !settings.is_whole => return Err(Refusal::NoView),
            _ => {}
        }
        let seeing = Seeing {
            view: settings.view.filter(|_| !settings.is_whole),
            cut,
            present,
            world_time: settings.world_time,
            scopes: settings.scopes.clone(),
            only: settings.only.as_ref().map(|only| only.iter().copied().collect()),
            is_for_history: Cell::new(false),
            is_history_too: Cell::new(false),
            named: RefCell::default(),
            now: OnceCell::new(),
            history: OnceCell::new(),
        };
        let mut reader = Reader {
            network,
            cut,
            schema: Rc::default(),
            scopes: settings.scopes.clone(),
            settings: settings.clone(),
            also: vec![],
            only: Only::default(),
            left_out: None,
            seeing: Rc::new(seeing),
            without: Rc::default(),
            world_time: settings.world_time,
            present,
            datums: Rc::default(),
            recordings: Rc::default(),
            corrected: Seen::default(),
            upheld: Seen::default(),
            taken: Rc::default(),
            passed_over: Seen::default(),
            passed_over_at: Seen::default(),
            beside: Seen::default(),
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
        reader.schema = reader.schema_at()?;
        let only = settings.only.as_deref().unwrap_or_default();
        // Here too, because a question can be about no scope at all.
        let point = match &settings.world_time {
            Some(WorldTime::Point(point)) => Some(point),
            _ => None,
        };
        for named in settings.scopes.iter().flatten().chain(point) {
            reader.named(*named)?;
        }
        // These only pick from the answer, so they bring nothing into the view, also when they are removed (ask#R239).
        for one in only {
            reader.held_then(*one)?;
        }
        for scope in &settings.scopes {
            reader.at(*scope)?;
        }
        Ok(reader)
    }

    /// The same question, with the network as it was at another moment. `also` names later captures that count as well.
    /// The schema is that of the moment, or this one when the view was set up later.
    pub fn at_moment(&self, moment: Moment, also: &[Id], world_time: Option<Id>) -> Result<Self, Refusal> {
        let mut reader = Reader {
            cut: moment.cut,
            also: also.to_vec(),
            world_time: world_time.map(WorldTime::Point),
            present: moment.present,
            ..self.afresh()
        };
        if self.settings.view.is_some_and(|view| view <= moment.cut) {
            reader.schema = reader.schema_at()?;
        }
        Ok(reader)
    }

    /// How the view reads each field at the moment of this one.
    fn schema_at(&self) -> Result<Rc<Schema>, Refusal> {
        let Some(view) = self.settings.view.filter(|view| !view.is_vocabulary()) else {
            return Ok(Rc::default());
        };
        let judge = judge_of_views(self, &BTreeSet::from([view]))?;
        Ok(Rc::new(Schema::read(judge.as_ref().unwrap_or(self), view)?))
    }

    /// The same question, without what these say.
    pub(super) fn leaving_out(&self, these: Rc<HashSet<Id>>) -> Self {
        Reader {
            left_out: Some(these),
            ..self.afresh()
        }
    }

    /// The same question. It shares what is the same at every moment, and has nothing else worked out yet.
    fn afresh(&self) -> Self {
        Reader {
            network: self.network,
            cut: self.cut,
            schema: self.schema.clone(),
            scopes: self.scopes.clone(),
            settings: self.settings.clone(),
            also: self.also.clone(),
            only: Only::default(),
            left_out: self.left_out.clone(),
            seeing: self.seeing.clone(),
            without: self.without.clone(),
            world_time: self.world_time,
            present: self.present,
            datums: self.datums.clone(),
            recordings: self.recordings.clone(),
            corrected: Seen::default(),
            upheld: Seen::default(),
            taken: self.taken.clone(),
            passed_over: Seen::default(),
            passed_over_at: Seen::default(),
            beside: Seen::default(),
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

    /// What a question about this view has to know of the whole store, whoever recorded it (K61).
    pub fn inside(&self, at: Looked) -> Result<Inside<'n, N>, Refusal> {
        let asked = &self.seeing;
        // These tell what holds in the whole store, so they see no view. With the view of the question they would hold what
        // holds them, and nothing that a question read would ever be freed.
        let seeing = Rc::new(Seeing {
            view: None,
            cut: asked.cut,
            present: asked.present,
            world_time: asked.world_time,
            scopes: asked.scopes.clone(),
            only: asked.only.clone(),
            is_for_history: Cell::new(false),
            is_history_too: Cell::new(false),
            named: RefCell::default(),
            now: OnceCell::new(),
            history: OnceCell::new(),
        });
        let whole = |scope: Option<Id>, world_time: Option<WorldTime>| Reader {
            scopes: vec![scope],
            world_time,
            cut: asked.cut,
            present: asked.present,
            also: vec![],
            left_out: None,
            seeing: seeing.clone(),
            ..self.afresh()
        };
        // Here it is chosen at which date all is read that has no scope. A point of a story is no date, so it is the present.
        let date = match asked.world_time {
            Some(WorldTime::Time(date)) => date,
            _ => asked.present,
        };
        let dates = whole(None, Some(WorldTime::Time(date)));
        let scopes = asked.scopes.iter().flatten();
        let scopes = scopes.map(|scope| (*scope, whole(Some(*scope), asked.world_time)));
        Inside::new(AsOf::new(dates, scopes.collect()), at)
    }

    /// Comes right after all that can be recorded by the moment.
    pub(super) fn end(&self) -> Id {
        self.also.iter().fold(self.cut, |last, one| last.max(*one)).later(1)
    }

    /// The whole store, as one asks whether a view is removed. What an older DNA recorded about it without effect says
    /// nothing here either (R1147, R1273).
    pub fn of_view_itself(network: &'n N, view: Id, now: i64) -> Result<Self, Refusal> {
        let reader = Reader::new(network, &Settings::of_all(now))?;
        Ok(judge_of_views(&reader, &BTreeSet::from([view]))?.unwrap_or(reader))
    }

    /// The reader that says whether a datum is removed when that is not this one: for a view about which an older DNA
    /// recorded something that has no effect.
    pub(super) fn judge_of(&self, id: Id) -> Result<Option<Self>, Refusal> {
        let without_effect = self.network.without_effect(id)?;
        let is_known = |one: &Id| self.left_out.as_ref().is_some_and(|known| known.contains(one));
        if without_effect.iter().all(is_known) {
            return Ok(None);
        }
        let judge = self.leaving_out(Rc::new(without_effect.into_iter().collect()));
        Ok(Some(judge))
    }

    /// The same question, as it would be answered if these were removed too.
    pub fn taking_as_removed(mut self, without: Rc<Vec<Id>>) -> Self {
        self.without = without;
        self.removed.borrow_mut().clear();
        self.away.borrow_mut().clear();
        self
    }

    /// The same question of the whole store.
    pub fn of_everybody(&self) -> Result<Self, Refusal> {
        let settings = Settings {
            is_whole: true,
            only: None,
            ..self.settings.clone()
        };
        Reader::new(self.network, &settings)
    }

    /// The same question, by a reader that remembers nothing yet. A question that looks at very many datums, and needs few of
    /// them again, takes a new one now and then, so that not all of them are in memory at once.
    pub fn anew(&self) -> Result<Self, Refusal> {
        Reader::new(self.network, &self.settings)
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

    /// The question also takes what was corrected or removed, so it sees all that ever had a place in the view (R1202).
    pub fn for_history(&self) {
        if !self.seeing.is_for_history.replace(true) {
            // These say what is given, and that is more now.
            self.states.borrow_mut().clear();
            self.others.borrow_mut().clear();
        }
    }

    /// The same, and `is_shown_without_history_too` still tells what it would see without that.
    pub(super) fn history_too(&self) {
        self.seeing.is_history_too.set(true);
    }

    /// The view of the question, unless it asks the whole store.
    pub fn view(&self) -> Option<Id> {
        self.seeing.view
    }

    /// The view, as this question sees it. `None` when it asks the whole store.
    pub fn sees(&self) -> Result<Option<&Inside<'n, N>>, Refusal> {
        self.sees_as(self.seeing.is_for_history.get() || self.seeing.is_history_too.get())
    }

    fn sees_as(&self, for_history: bool) -> Result<Option<&Inside<'n, N>>, Refusal> {
        let Some(view) = self.seeing.view else { return Ok(None) };
        let place = if for_history {
            &self.seeing.history
        } else {
            &self.seeing.now
        };
        let inside = match place.get() {
            Some(inside) => inside,
            None => {
                let inside = self.inside(Looked { view, for_history })?;
                place.get_or_init(|| inside)
            }
        };
        for id in self.seeing.named.borrow().iter() {
            inside.count_as_in(*id);
        }
        Ok(Some(inside))
    }

    /// Whether the question names nobody whose records it wants, or this was recorded by one of them (ask#R239).
    pub fn is_wanted(&self, id: Id) -> Result<bool, Refusal> {
        let Some(only) = &self.seeing.only else { return Ok(true) };
        Ok(self
            .recording(id)?
            .is_some_and(|recording| only.contains(&recording.by)))
    }

    /// Whether an answer gives this for itself: it is shown, and one of those whom the question names recorded it. `by` tells
    /// who did, when that is at hand.
    pub(super) fn is_given_by(&self, id: Id, by: Option<Id>) -> Result<bool, Refusal> {
        let is_wanted = match (&self.seeing.only, by) {
            (Some(only), Some(by)) => only.contains(&by),
            _ => self.is_wanted(id)?,
        };
        Ok(is_wanted && self.is_shown(id)?)
    }

    pub fn is_given(&self, id: Id) -> Result<bool, Refusal> {
        self.is_given_by(id, None)
    }

    /// What the question names by its identity and the view that it names does not have, so that it is there only for this
    /// question (R12).
    pub fn named_from_outside(&self) -> Result<Vec<Id>, Refusal> {
        let Some(inside) = self.sees()? else { return Ok(vec![]) };
        let mut outside = vec![];
        for id in self.seeing.named.borrow().iter() {
            if !inside.is_seen_unnamed(*id)? {
                outside.push(*id);
            }
        }
        outside.sort_unstable();
        Ok(outside)
    }

    /// Whether the question names whose records it wants.
    pub fn is_filtered(&self) -> bool {
        self.seeing.only.is_some()
    }

    /// A datum the question names. The question is refused when the store did not hold it at the chosen point.
    pub fn named(&self, id: Id) -> Result<Rc<Datum>, Refusal> {
        let datum = self.held_then(id)?;
        if self.seeing.view.is_some() && !id.is_vocabulary() && self.seeing.named.borrow_mut().insert(id) {
            // Who names what was removed asks for what it was (R1142).
            if self.is_named_as_removed(id)? {
                self.for_history();
            }
        }
        Ok(datum)
    }

    fn is_named_as_removed(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.has_role(id, v::REMOVES)? && !self.removals(id)?.is_empty())
    }

    /// A place in an order that the question goes on after. It has to be there, and it does not count as named, because the
    /// view need not have it, and what it was merged with would come in with it (R12).
    pub(crate) fn goes_on_after(&self, id: Id) -> Result<(), Refusal> {
        self.held_then(id).map(drop)
    }

    /// A datum that the store held at the chosen point.
    fn held_then(&self, id: Id) -> Result<Rc<Datum>, Refusal> {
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

    // Two questions are asked of an entry. "Does it hold" is asked where something is worked out: what corrects, removes,
    // ends, merges or places what. The whole store answers it. "Is it shown" is asked of what an answer gives, or leads to,
    // and the view answers it. So an entry that is not shown can end one that is. A place that needs both asks both.

    /// Does it hold: whether it has a say in what holds, unless it is corrected.
    fn has_a_say(&self, id: Id) -> Result<bool, Refusal> {
        Ok(id.is_vocabulary()
            || (self.is_recorded(id)? && !self.left_out.as_ref().is_some_and(|left_out| left_out.contains(&id))))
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
        Ok(id.is_vocabulary() || (self.is_recorded(id)? && self.is_shown_whenever_recorded(id)?))
    }

    /// Is it shown to the same question when that does not ask for the history too.
    pub(super) fn is_shown_without_history_too(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        Ok(self.is_recorded(id)?
            && match self.sees_as(self.seeing.is_for_history.get())? {
                Some(inside) => inside.is_seen(id)?,
                None => true,
            })
    }

    /// Is it shown as the view is now, also where the question names something that was removed and so asks for what the view
    /// had once (R1142).
    pub fn is_shown_now(&self, id: Id) -> Result<bool, Refusal> {
        Ok(self.is_recorded(id)?
            && match self.sees_as(false)? {
                Some(inside) => inside.is_seen(id)?,
                None => true,
            })
    }

    /// Is it shown to a question for the newest things and notes that is asked in the same way. That one names the scopes and
    /// the point on a timeline that it asks about, and nothing else.
    pub(super) fn is_shown_among_newest(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        let point = match self.settings.world_time {
            Some(WorldTime::Point(point)) => Some(point),
            _ => None,
        };
        let names = self.settings.scopes.iter().flatten().copied().chain(point);
        let names: HashSet<Id> = names.filter(|id| !id.is_vocabulary()).collect();
        // It asks for history, too, when it names what was removed (R1142).
        let mut is_for_history = false;
        for name in &names {
            is_for_history |= self.is_named_as_removed(*name)?;
        }
        Ok(self.is_recorded(id)?
            && match self.sees_as(is_for_history)? {
                Some(inside) => inside.is_seen_naming(names, id)?,
                None => true,
            })
    }

    /// Is it shown, whether or not it was recorded by the moment of this one.
    pub fn is_shown_whenever_recorded(&self, id: Id) -> Result<bool, Refusal> {
        match self.sees()? {
            Some(inside) => inside.is_seen(id),
            None => Ok(true),
        }
    }

    /// Whether an answer gives it for itself, and it holds.
    pub(crate) fn is_given_and_holds(&self, id: Id, scope: Option<Id>) -> Result<bool, Refusal> {
        Ok(self.is_given(id)? && self.holds(id, scope)?)
    }

    /// Leads to what is kept only while something keeps it.
    #[cfg(test)]
    pub(crate) fn memory(&self) -> std::rc::Weak<Seen<Id, Option<Rc<Datum>>>> {
        Rc::downgrade(&self.datums)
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
                let mut points = Points::new();
                for (member, place) in self.in_order(places.clone())?.iter().zip(0..) {
                    points.insert(member.datum, (place, vec![]));
                }
                for membership in places {
                    for point in self.held(membership)?.all(v::MEMBER) {
                        points.entry(point).and_modify(|(_, by)| by.push(membership));
                    }
                }
                Some(Rc::new(points))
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
        for (id, (place, memberships)) in line.iter() {
            for membership in memberships {
                if self.is_shown(*membership)? && self.is_shown(*id)? {
                    points.push((*place, *id));
                    break;
                }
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
            let mut open = vec![earlier];
            let mut met = HashSet::from([earlier]);
            while let Some(followed) = open.pop() {
                let followers = self.attached(followed, v::FOLLOWS)?;
                for follower in self.standing_for(followers, None)? {
                    if follower != id
                        && !seen.contains(&follower)
                        && self.in_scope(follower, scope)?
                        && self.taken(follower)?.follows.contains(&followed)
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
                // What follows one that is passed over follows this in its place.
                open.extend(self.passed_over_at(followed)?.iter().filter(|one| met.insert(**one)));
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

    /// Whether something was said about a thing in a field before a fact, by whomever, whether or not it holds.
    pub fn has_fact_before(&self, thing: Id, field: Id, fact: Id) -> Result<bool, Refusal> {
        for one in self.all_merged(thing)?.iter() {
            if self
                .facts(*one, v::SUBJECT, field)?
                .iter()
                .any(|earlier| *earlier < fact)
            {
                return Ok(true);
            }
        }
        Ok(false)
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

    /// The merges that count and name this one, in either role.
    pub fn merges_of(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        for role in [v::DUPLICATE, v::OF] {
            for merge in self.attached(id, role)? {
                if self.held(merge)?.one(v::DUPLICATE).is_some() && self.stands(merge)? && !found.contains(&merge) {
                    found.push(merge);
                }
            }
        }
        Ok(found)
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
