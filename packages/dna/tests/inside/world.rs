//! A store and a model that are told the same.

use crate::model::{self, Answers, At, Kind, Moment, Role};
use dna::{
    ask::{
        inside::{about, is_in, is_seen, members_seen, Looked, Whole},
        is_view, moment, AsOf, Including, Inside, Reader, RecordedBy, Refusal, Settings, WorldTime,
    },
    capture::{Capture, CaptureRefusal, NewDatum, Ref, Written},
    datum::{vocabulary as v, Content, Datum, Id},
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashMap},
};

const START: i64 = 1_800_000_000_000_000;

/// The words that the cases name. A word that is only a role need not be here.
const WORDS: [Id; 6] = [v::NAME, v::TEXT, v::AWAITS, v::DIRECTION, v::VIEW, v::ERASURES];

/// A datum that is there, or one of the same capture, by its place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    There(At),
    New(usize),
}

impl From<At> for To {
    fn from(at: At) -> Self {
        To::There(at)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub date: Option<i64>,
    pub links: Vec<(Id, To)>,
}

pub fn entry(links: &[(Id, At)]) -> Entry {
    let links = links.iter().map(|(role, to)| (*role, To::There(*to))).collect();
    Entry { date: None, links }
}

/// The first entry is a view.
fn typing(world: &World) -> Entry {
    let links = vec![(v::TYPED, To::New(0)), (v::TYPE, To::There(world.word(v::VIEW)))];
    Entry { date: None, links }
}

/// The first entry includes Ada.
fn including(world: &World) -> Entry {
    let links = vec![(v::VIEW, To::New(0)), (v::INCLUDES, To::There(world.ada))];
    Entry { date: None, links }
}

/// Any store, as a reader keeps it.
type Held = dyn Store;

pub struct World {
    pub store: Box<dyn Store>,
    /// A store in a file that is told the same, in the cases that ask the fast functions of both.
    beside: Option<(tempfile::TempDir, Sqlite)>,
    /// A view that no case names. Once there is a view, DNA records nothing in none (R1214), so what a case records in none
    /// is recorded here.
    nowhere: Option<At>,
    has_view: bool,
    pub model: model::World,
    pub ids: Vec<Id>,
    places: HashMap<Id, At>,
    /// The view of each recording that names one.
    views: HashMap<Id, Id>,
    pub captures: usize,
    /// How many answers of the fast functions were compared.
    pub compared: Cell<usize>,
    pub ada: At,
}

impl World {
    /// With one person, Ada.
    pub fn new(store: Box<dyn Store>) -> World {
        World::with(store, None)
    }

    /// A world in memory, and in a file beside it.
    pub fn in_both() -> World {
        let folder = tempfile::tempdir().unwrap();
        let store = Sqlite::open(&folder.path().join("a.dna")).unwrap();
        World::with(Box::new(Memory::default()), Some((folder, store)))
    }

    fn with(store: Box<dyn Store>, beside: Option<(tempfile::TempDir, Sqlite)>) -> World {
        let mut world = World {
            store,
            beside,
            nowhere: None,
            has_view: false,
            model: model::World::default(),
            ids: vec![],
            places: HashMap::new(),
            views: HashMap::new(),
            captures: 0,
            compared: Cell::default(),
            ada: 0,
        };
        for word in WORDS {
            let kind = match word {
                v::VIEW => Kind::WordView,
                v::ERASURES => Kind::WordErasures,
                _ => Kind::Word,
            };
            world.put(word, kind, vec![], None);
        }
        let first = Capture {
            datums: vec![NewDatum::saying("ada")],
            by: Some(Ref::New(0)),
            ..Capture::default()
        };
        let written = world.record(&first, START).expect("the first capture");
        world.ada = world.take_in(&written)[0];
        world
    }

    fn put(&mut self, id: Id, kind: Kind, links: Vec<(Role, At)>, view: Option<At>) -> At {
        let at = self.ids.len();
        self.ids.push(id);
        self.places.insert(id, at);
        self.model.all.push(model::Datum {
            kind,
            links,
            capture: self.captures,
            view,
        });
        at
    }

    fn record(&mut self, capture: &Capture, now: i64) -> Result<Written, CaptureRefusal> {
        let written = self.store.capture(capture, now);
        if let Some((_, beside)) = &mut self.beside {
            let too = beside.capture(capture, now);
            assert_eq!(
                format!("{too:?}"),
                format!("{written:?}"),
                "both stores record the same"
            );
        }
        written
    }

    /// Each store that was told this.
    fn stores(&self) -> impl Iterator<Item = &Held> {
        let beside = self.beside.iter().map(|(_, store)| store as &Held);
        std::iter::once(&*self.store).chain(beside)
    }

    /// Tells the model what the store wrote, the recording last.
    fn take_in(
        &mut self,
        Written {
            datums: written,
            recording,
        }: &Written,
    ) -> Vec<At> {
        // What is named can come later in the same capture.
        let first = self.ids.len();
        for (nth, datum) in written.iter().enumerate() {
            self.places.insert(datum.id, first + nth);
        }
        let view = recording.view.map(|view| self.places[&view]);
        for (nth, datum) in written.iter().enumerate() {
            let kind = match datum.content() {
                _ if nth + 1 == written.len() => Kind::Recording,
                Some(Content::Text(text)) => moment::parse(text).map_or(Kind::Entry, Kind::Date),
                _ => Kind::Entry,
            };
            let links = datum.links.iter().filter_map(|link| {
                // A field or a type can be a word that no case asks about.
                let to = self.places.get(&link.to)?;
                Some((self.role(link.role), *to))
            });
            let links = links.collect();
            self.put(datum.id, kind, links, view);
        }
        if let Some(view) = view {
            self.views.insert(written[written.len() - 1].id, self.ids[view]);
        }
        self.captures += 1;
        (first..self.ids.len()).collect()
    }

    fn role(&self, role: Id) -> Role {
        match role {
            v::SUBJECT => Role::Subject,
            v::FIELD => Role::Field,
            v::SET => Role::Set,
            v::MEMBER => Role::Member,
            v::ALIAS => Role::Alias,
            v::DUPLICATE => Role::Duplicate,
            v::OF => Role::Of,
            v::TYPED => Role::Typed,
            v::TYPE => Role::Type,
            v::VIEW => Role::View,
            v::INCLUDES => Role::Includes,
            v::REPLACES => Role::Replaces,
            v::WITHDRAWS => Role::Withdraws,
            v::CONFIRMS => Role::Confirms,
            v::REMOVES => Role::Removes,
            v::RECORDED => Role::Recorded,
            v::STARTS_AT => Role::StartsAt,
            v::ENDS_AT => Role::EndsAt,
            v::FOLLOWS => Role::Follows,
            v::CLAIMED_IN => Role::ClaimedIn,
            v::TIMELINE => Role::Timeline,
            v::EXCLUDES => Role::Excludes,
            _ => Role::Other,
        }
    }

    /// Captures these in a view. Gives the entries and then the recording, or `None` when DNA refuses the capture.
    pub fn try_capture(&mut self, view: Option<At>, by: At, entries: &[Entry]) -> Option<Vec<At>> {
        let view = match view {
            None if self.has_view => Some(self.nowhere()),
            view => view,
        };
        let named = |to: &To| match to {
            To::There(at) => Ref::Held(self.ids[*at]),
            To::New(nth) => Ref::New(*nth),
        };
        let datums = entries.iter().map(|entry| {
            let datum = NewDatum {
                content: entry.date.map(|date| moment::format(date).as_str().into()),
                links: vec![],
            };
            let links = entry.links.iter();
            links.fold(datum, |datum, (role, to)| datum.link(*role, named(to)))
        });
        let capture = Capture {
            datums: datums.collect(),
            by: Some(Ref::Held(self.ids[by])),
            view: view.map(|view| self.ids[view]),
            ..Capture::default()
        };
        let now = START + self.captures as i64;
        let written = match self.record(&capture, now) {
            // A case that is left out for this would say nothing about what is recorded there. A datum that changes the view of
            // erasures is refused for the same cause, and rightly (store#R1277).
            Err(CaptureRefusal::Asking(Refusal::NotAView(id))) if capture.view == Some(id) => {
                panic!("R1252: {id} is no view of a capture")
            }
            written => written.ok()?,
        };
        Some(self.take_in(&written))
    }

    pub fn capture(&mut self, view: Option<At>, entries: &[Entry]) -> Vec<At> {
        self.try_capture(view, self.ada, entries).expect("a capture")
    }

    /// One entry with these connections.
    pub fn say(&mut self, view: Option<At>, links: &[(Id, At)]) -> At {
        self.capture(view, &[entry(links)])[0]
    }

    pub fn thing(&mut self, view: Option<At>) -> At {
        self.say(view, &[])
    }

    pub fn word(&self, word: Id) -> At {
        self.places[&word]
    }

    fn nowhere(&mut self) -> At {
        match self.nowhere {
            Some(view) => view,
            None => {
                let view = self.view();
                *self.nowhere.insert(view)
            }
        }
    }

    /// A view, which is recorded in itself and includes Ada.
    pub fn view(&mut self) -> At {
        self.set_up(|world| vec![entry(&[]), typing(world), including(world)])[0]
    }

    /// A view that includes nothing. Gives all that is in it.
    pub fn empty_view(&mut self) -> Vec<At> {
        self.set_up(|world| vec![entry(&[]), typing(world)])
    }

    fn set_up(&mut self, entries: impl Fn(&World) -> Vec<Entry>) -> Vec<At> {
        // It names no view, because it is recorded in itself (R1213).
        self.has_view = false;
        let made = self.capture(None, &entries(self));
        self.has_view = true;
        made
    }

    pub fn include(&mut self, view: At, what: At) -> At {
        self.say(Some(view), &[(v::VIEW, view), (v::INCLUDES, what)])
    }

    pub fn exclude(&mut self, view: At, what: At) -> At {
        self.say(Some(view), &[(v::VIEW, view), (v::EXCLUDES, what)])
    }

    pub fn fact(&mut self, view: Option<At>, thing: At, field: At) -> At {
        self.say(view, &[(v::SUBJECT, thing), (v::FIELD, field)])
    }

    /// The last moment, at a date long after all others.
    pub fn now(&self) -> Moment {
        Moment {
            capture: self.captures - 1,
            date: 2 * START,
            for_history: false,
            scopes: [None; 2],
            chapter: None,
        }
    }

    /// A story with a timeline of its own, and the points of that. Gives the story, the points, and what says so.
    pub fn story(&mut self, view: Option<At>, points: usize) -> (At, Vec<At>, Vec<At>) {
        let (story, line) = (self.thing(view), self.thing(view));
        let mut said = vec![self.say(view, &[(v::SUBJECT, story), (v::TIMELINE, line)])];
        let points: Vec<At> = (0..points).map(|_| self.thing(view)).collect();
        for point in &points {
            said.push(self.say(view, &[(v::SET, line), (v::MEMBER, *point)]));
        }
        (story, points, said)
    }

    /// One that reads the timeline of dates, and one for each scope that the question names.
    fn readers<'s>(&self, store: &'s Held, moment: Moment) -> (Reader<'s, dyn Store>, Scopes<'s>) {
        let recording = self.model.all.iter().rposition(|one| one.capture <= moment.capture);
        let reader = |scope: Option<At>, world_time: Option<WorldTime>| {
            let settings = Settings {
                recorded_by: recording.map(|at| RecordedBy::Datum(self.ids[at])),
                world_time,
                scopes: vec![scope.map(|scope| self.ids[scope])],
                now: self.present(),
                ..Settings::of_all(0)
            };
            Reader::new(store, &settings).expect("a question")
        };
        // A chapter is no date, so dates are read at the present for it (K61).
        let date = moment.date;
        let dates = reader(None, Some(WorldTime::Time(date)));
        let mut scopes = vec![];
        for scope in moment.scopes.iter().flatten() {
            let time = match (moment.chapter, dates.has_own_timeline(self.ids[*scope]).unwrap()) {
                (Some(chapter), _) => Some(WorldTime::Point(self.ids[chapter])),
                (None, true) => None,
                (None, false) => Some(WorldTime::Time(date)),
            };
            scopes.push((self.ids[*scope], reader(Some(*scope), time)));
        }
        (dates, scopes)
    }

    pub fn told(&self, moment: Moment) -> Told<'_> {
        let (dates, scopes) = self.readers(&*self.store, moment);
        Told {
            dates,
            scopes,
            world: self,
            known: Known::default(),
        }
    }

    fn present(&self) -> i64 {
        START + self.captures as i64
    }

    /// The same view, asked of the functions that find it fast.
    pub fn inside(&self, view: At, moment: Moment) -> Inside<'_, dyn Store> {
        self.inside_of(&*self.store, view, moment)
    }

    fn inside_of<'s>(&self, store: &'s Held, view: At, moment: Moment) -> Inside<'s, dyn Store> {
        let (dates, scopes) = self.readers(store, moment);
        let whole = AsOf::new(dates, scopes);
        Inside::new(whole, self.look(view, moment)).unwrap()
    }

    /// The same, as one question of DNA asks it. `None` when DNA refuses that question.
    fn asked<'s>(&self, store: &'s Held, view: At, moment: Moment) -> Option<Inside<'s, dyn Store>> {
        let mut scopes: Vec<Option<At>> = moment.scopes.iter().flatten().map(|scope| Some(*scope)).collect();
        if moment.chapter.is_none() {
            scopes.push(None);
        }
        let world_time = match moment.chapter {
            Some(chapter) => WorldTime::Point(self.ids[chapter]),
            None => WorldTime::Time(moment.date),
        };
        let recording = self.model.all.iter().rposition(|one| one.capture <= moment.capture);
        let scopes = scopes.into_iter().map(|scope| scope.map(|scope| self.ids[scope]));
        let settings = Settings {
            recorded_by: recording.map(|at| RecordedBy::Datum(self.ids[at])),
            world_time: Some(world_time),
            scopes: scopes.collect(),
            now: self.present(),
            ..Settings::of_all(0)
        };
        let reader = Reader::new(store, &settings).ok()?;
        let mut inside = reader.inside(self.look(view, moment)).unwrap();
        // So it goes the ways that it goes in a large store.
        inside.few = 0;
        Some(inside)
    }

    /// Asks both of everything, and fails where they differ.
    pub fn check(&self, moment: Moment, views: &[At], context: &str) {
        let (told, answers) = (self.told(moment), self.model.at(moment));
        for at in 0..self.ids.len() {
            let ends = about(&told, self.ids[at]).unwrap();
            let ends: BTreeSet<At> = ends.iter().map(|id| self.places[id]).collect();
            assert_eq!(ends, answers.about[at], "K63: {at}, {moment:?}\n{context}");
        }
        // A correction of a view is one only from when it was recorded, and while nobody withdrew it.
        for view in views.iter().filter(|view| answers.is_view_now[**view]) {
            let look = self.look(*view, moment);
            let seen = answers.seen(*view);
            for (at, id) in self.ids.iter().enumerate() {
                let whether = format!("{at} in {view}, {moment:?}\n{context}");
                let inside = is_in(&told, look, *id).unwrap();
                assert_eq!(inside, answers.within[*view].contains(&at), "K65: {whether}");
                assert_eq!(is_seen(&told, look, *id).unwrap(), seen[at], "K66: {whether}");
                let members = members_seen(&told, look, *id).unwrap();
                let members: Vec<At> = members.iter().map(|id| self.places[id]).collect();
                assert_eq!(members, answers.members_shown(at, &seen), "K66, members: {whether}");
            }
            self.check_fast(moment, *view, &answers, &seen, context);
        }
    }

    /// The views that include something are found from the thing on (views#R1310). They are those whose last word on it says
    /// so, asked of each view.
    pub fn check_including(&self, views: &[At], context: &str) {
        let now = self.now();
        let (moment, date) = (now, now.date);
        for store in self.stores() {
            let store: &Held = store;
            let mut including = Including::new(store, date).unwrap();
            for (at, id) in self.ids.iter().enumerate() {
                let found = including.views_with(*id).unwrap();
                for view in views {
                    let view_id = self.ids[*view];
                    if !is_view(store, view_id, Id::AFTER_ALL).unwrap() {
                        continue;
                    }
                    let says = self.inside_of(store, *view, moment).last_word(*id).unwrap() == Some(true);
                    assert_eq!(found.contains(&view_id), says, "R1310: {at} in {view}\n{context}");
                }
            }
        }
    }

    /// Asks the functions that find it fast the same, from the thing and from the view.
    fn check_fast(&self, moment: Moment, view: At, answers: &Answers, seen: &[bool], context: &str) {
        for store in self.stores() {
            self.check_fast_of(store, moment, view, answers, seen, context);
        }
    }

    fn check_fast_of(&self, store: &Held, moment: Moment, view: At, answers: &Answers, seen: &[bool], context: &str) {
        let whether = format!("{view}, {moment:?}\n{context}");
        let inside = self.inside_of(store, view, moment);
        for (at, id) in self.ids.iter().enumerate() {
            let is_in = answers.within[view].contains(&at);
            assert_eq!(inside.is_in(*id).unwrap(), is_in, "fast, K65: {at} in {whether}");
            assert_eq!(inside.is_seen(*id).unwrap(), seen[at], "fast, K66: {at} in {whether}");
            let members = inside.members_seen(*id).unwrap();
            let members: Vec<At> = members.iter().map(|id| self.places[id]).collect();
            assert_eq!(members, answers.members_shown(at, seen), "fast, K66: {at} in {whether}");
        }
        self.compared.set(self.compared.get() + 4 * self.ids.len());
        self.check_newest(&inside, answers, view, &whether);
        if let Some(asked) = self.asked(store, view, moment) {
            // A chapter names no date, so this one reads the dates at its own present (K61).
            let at_present = moment.chapter.map(|_| Moment {
                date: self.present(),
                ..moment
            });
            if let Some(moment) = at_present {
                // The model speaks only of views, as in `check`. This can be one at the other date and none at this one.
                if !self.model.at(moment).is_view_now[view] {
                    let (told, look) = (self.told(moment), self.look(view, moment));
                    for id in &self.ids {
                        let is_in = is_in(&told, look, *id).unwrap();
                        assert_eq!(asked.is_in(*id).unwrap(), is_in, "asked, no view: {id:?} in {whether}");
                    }
                    return;
                }
            }
            let at_present = at_present.map(|moment| self.model.at(moment));
            let answers = at_present.as_ref().unwrap_or(answers);
            let seen = answers.seen(view);
            // The other way round, because what was asked before is remembered.
            self.check_newest(&asked, answers, view, &whether);
            for (at, id) in self.ids.iter().enumerate().rev() {
                assert_eq!(asked.is_seen(*id).unwrap(), seen[at], "asked, K66: {at} in {whether}");
                let is_in = answers.within[view].contains(&at);
                assert_eq!(asked.is_in(*id).unwrap(), is_in, "asked, K65: {at} in {whether}");
            }
        }
    }

    /// The walk from the newest thing on gives all that is in the view, each once, however few it reads at once.
    fn check_newest(&self, inside: &Inside<dyn Store>, answers: &Answers, view: At, whether: &str) {
        let all = inside.newest(None, usize::MAX, usize::MAX).unwrap();
        assert_eq!(all.on_from, None);
        let all = all.found;
        assert!(all.windows(2).all(|two| two[0] > two[1]), "{all:?} in {whether}");
        let merged = |at: At| (0..self.ids.len()).filter(move |other| answers.are_one(at, *other));
        let mut given = BTreeSet::new();
        for id in &all {
            assert!(!given.contains(&self.places[id]), "{id:?} comes twice in {whether}");
            assert!(self.model.is_thing(self.places[id]), "{id:?} is no thing in {whether}");
            given.extend(merged(self.places[id]));
        }
        given.retain(|at| self.model.is_thing(*at) && answers.is_recorded(*at));
        // A word is in every view, and a recording can be there only because it was recorded there.
        let within = &answers.within[view];
        assert!(given.is_subset(within), "{given:?} of {within:?} in {whether}");
        for at in within.difference(&given) {
            let is_left_out = |one: At| {
                let kind = self.model.all[one].kind;
                self.ids[one].is_vocabulary() || (kind == Kind::Recording && self.model.all[one].view.is_some())
            };
            assert!(merged(*at).any(is_left_out), "{at} is not given in {whether}");
        }
        for (most, looking_at) in [(1, usize::MAX), (3, 2), (2, 1)] {
            let (mut before, mut parts): (_, Vec<Id>) = (None, vec![]);
            loop {
                let part = inside.newest(before, most, looking_at).unwrap();
                assert!(part.found.len() <= most);
                before = part.on_from.or(part.found.last().copied());
                parts.extend(&part.found);
                assert!(parts.len() <= all.len(), "it goes on without an end in {whether}");
                if part.on_from.is_none() && part.found.len() < most {
                    break;
                }
            }
            assert_eq!(parts, all, "{most} of {looking_at} at a time, in {whether}");
        }
    }

    pub fn look(&self, view: At, moment: Moment) -> Looked {
        Looked {
            view: self.ids[view],
            for_history: moment.for_history,
        }
    }

    /// Whether it is seen, as the functions and the model both say. The fast functions are asked all of that view.
    pub fn sees_at(&self, moment: Moment, view: At, at: At) -> bool {
        let is_shown = is_seen(&self.told(moment), self.look(view, moment), self.ids[at]).unwrap();
        let answers: Answers = self.model.at(moment);
        let seen = answers.seen(view);
        assert_eq!(is_shown, seen[at], "{at} in {view}, {moment:?}");
        if answers.is_view_now[view] {
            self.check_fast(moment, view, &answers, &seen, "a case");
        }
        is_shown
    }

    pub fn sees(&self, view: At, at: At) -> bool {
        self.sees_at(self.now(), view, at)
    }
}

type Scopes<'w> = Vec<(Id, Reader<'w, dyn Store>)>;

/// What the store tells for one moment. What holds is decided by the reader that DNA has, for a question that takes in what
/// everybody recorded.
pub struct Told<'w> {
    /// Reads the timeline of dates.
    dates: Reader<'w, dyn Store>,
    /// One for each scope that the question names, which reads the timeline of that.
    scopes: Scopes<'w>,
    world: &'w World,
    /// Asked once for each datum, because a check asks the same for every datum in every view.
    known: Known,
}

#[derive(Default)]
struct Known {
    merged: Kept<Vec<Id>>,
    replaced_by: Kept<Vec<Id>>,
    stands: Kept<bool>,
    is_corrected: Kept<bool>,
    naming_view: Kept<Vec<Id>>,
    holds: Kept<bool>,
    members: Kept<Vec<Id>>,
    is_view: Kept<bool>,
}

type Kept<T> = RefCell<HashMap<Id, T>>;

fn once<T: Clone>(kept: &Kept<T>, id: Id, ask: impl FnOnce() -> Result<T, Refusal>) -> Result<T, Refusal> {
    if let Some(known) = kept.borrow().get(&id) {
        return Ok(known.clone());
    }
    let answer = ask()?;
    kept.borrow_mut().insert(id, answer.clone());
    Ok(answer)
}

impl Told<'_> {
    fn attached(&self, to: Id, role: Id) -> Result<Vec<Id>, Refusal> {
        let found = self.dates.network().attached(to, Some(role))?;
        let recorded = found.into_iter().filter(|(_, id)| *id <= self.dates.moment_cut());
        Ok(recorded.map(|(_, id)| id).collect())
    }
}

impl Whole for Told<'_> {
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal> {
        let is_recorded = id <= self.dates.moment_cut();
        Ok(self
            .dates
            .datum(id)?
            .filter(|_| is_recorded)
            .map(|datum| (*datum).clone()))
    }

    fn stands(&self, id: Id) -> Result<bool, Refusal> {
        once(&self.known.stands, id, || {
            Ok(self.dates.stands(id)? && self.dates.what_removed(id, None)?.is_empty())
        })
    }

    fn is_corrected(&self, id: Id) -> Result<bool, Refusal> {
        once(&self.known.is_corrected, id, || Ok(!self.dates.stands(id)?))
    }

    fn replaced_by(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        once(&self.known.replaced_by, id, || self.attached(id, v::REPLACES))
    }

    fn merged(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        once(&self.known.merged, id, || self.dates.merged(id))
    }

    fn recorded_in(&self, view: Id) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        for (recording, named) in &self.world.views {
            if *named == view {
                if let Some(made) = self.find(*recording)? {
                    found.push(made.id);
                    found.extend(made.all(v::RECORDED));
                }
            }
        }
        Ok(found)
    }

    fn naming_view(&self, view: Id) -> Result<Vec<Id>, Refusal> {
        once(&self.known.naming_view, view, || self.attached(view, v::VIEW))
    }

    fn holds(&self, id: Id, _: &BTreeSet<Id>) -> Result<bool, Refusal> {
        once(&self.known.holds, id, || {
            Ok(self.dates.stands(id)? && self.dates.holds_in_time(id, None)?)
        })
    }

    fn members(&self, list: Id) -> Result<Vec<Id>, Refusal> {
        once(&self.known.members, list, || {
            let mut members = vec![];
            for id in self.attached(list, v::SET)? {
                let scopes = self.dates.scopes_of(id)?;
                let mut holds = scopes.is_empty() && self.dates.stands(id)? && self.dates.holds_in_time(id, None)?;
                for (scope, reader) in self.scopes.iter().filter(|(scope, _)| scopes.contains(scope)) {
                    holds |= reader.stands(id)? && reader.holds_in_time(id, Some(*scope))?;
                }
                if holds {
                    members.extend(self.find(id)?.iter().flat_map(|one| one.all(v::MEMBER)));
                }
            }
            Ok(members)
        })
    }

    fn is_view(&self, id: Id) -> Result<bool, Refusal> {
        once(&self.known.is_view, id, || {
            dna::ask::is_view(self.dates.network(), id, self.dates.moment_cut().later(1))
        })
    }
}
