//! A store and a model that are told the same.

use crate::model::{self, Answers, At, Kind, Moment, Role};
use dna::{
    ask::{
        inside::{about, is_in, is_seen, members_seen, Change, Looked, Whole},
        moment, Reader, RecordedBy, Refusal, Settings, Whose, WorldTime,
    },
    capture::{Capture, NewDatum, Ref},
    datum::{vocabulary as v, Content, Datum, Id},
    store::Store,
};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap},
};

const START: i64 = 1_800_000_000_000_000;

/// The words that the cases name. A word that is only a role need not be here.
const WORDS: [Id; 5] = [v::NAME, v::TEXT, v::AWAITS, v::DIRECTION, v::VIEW];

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

pub struct World {
    pub store: Box<dyn Store>,
    pub model: model::World,
    pub ids: Vec<Id>,
    places: HashMap<Id, At>,
    /// The view of each recording that names one.
    views: HashMap<Id, Id>,
    pub captures: usize,
    /// The role in which a view takes something out.
    pub excludes: Id,
    pub ada: At,
}

impl World {
    /// With one person, Ada, and the role in which a view takes something out.
    pub fn new(store: Box<dyn Store>) -> World {
        let mut world = World {
            store,
            model: model::World::default(),
            ids: vec![],
            places: HashMap::new(),
            views: HashMap::new(),
            captures: 0,
            excludes: v::WITHDRAWS,
            ada: 0,
        };
        for word in WORDS {
            let kind = if word == v::VIEW { Kind::WordView } else { Kind::Word };
            world.put(word, kind, vec![], None);
        }
        let first = Capture {
            datums: vec![NewDatum::saying("ada"), NewDatum::saying("excludes")],
            by: Some(Ref::New(0)),
            ..Capture::default()
        };
        let written = world.store.capture(&first, START).expect("the first capture");
        let made = world.take_in(&written.datums, None);
        world.ada = made[0];
        world.excludes = world.ids[made[1]];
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

    /// Tells the model what the store wrote, the recording last.
    fn take_in(&mut self, written: &[Datum], view: Option<At>) -> Vec<At> {
        // What is named can come later in the same capture.
        let first = self.ids.len();
        for (nth, datum) in written.iter().enumerate() {
            self.places.insert(datum.id, first + nth);
        }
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
            _ if role == self.excludes => Role::Excludes,
            _ => Role::Other,
        }
    }

    /// Captures these in a view. Gives the entries and then the recording, or `None` when DNA refuses the capture.
    pub fn try_capture(&mut self, view: Option<At>, by: At, entries: &[Entry]) -> Option<Vec<At>> {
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
            ..Capture::default()
        };
        let now = START + self.captures as i64;
        let written = self.store.capture(&capture, now).ok()?;
        Some(self.take_in(&written.datums, view))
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

    /// A view that is recorded in this one, or in itself when it is the first. As in each view of today, its author is
    /// included, or DNA would not let them remove it.
    pub fn view(&mut self, within: Option<At>) -> At {
        let within = within.unwrap_or(self.ids.len());
        let entries = [
            Entry::default(),
            Entry {
                date: None,
                links: vec![(v::TYPED, To::New(0)), (v::TYPE, To::There(self.word(v::VIEW)))],
            },
            Entry {
                date: None,
                links: vec![(v::VIEW, To::New(0)), (v::INCLUDES, To::There(self.ada))],
            },
        ];
        self.capture(Some(within), &entries)[0]
    }

    pub fn include(&mut self, view: At, what: At) -> At {
        self.say(Some(view), &[(v::VIEW, view), (v::INCLUDES, what)])
    }

    pub fn exclude(&mut self, view: At, what: At) -> At {
        self.say(Some(view), &[(v::VIEW, view), (self.excludes, what)])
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

    pub fn told(&self, moment: Moment) -> Told<'_> {
        let recording = self.model.all.iter().rposition(|one| one.capture <= moment.capture);
        let reader = |scope: Option<At>, world_time: Option<WorldTime>| {
            let settings = Settings {
                view: None,
                recorded_by: recording.map(|at| RecordedBy::Datum(self.ids[at])),
                world_time,
                scopes: vec![scope.map(|scope| self.ids[scope])],
                whose: Whose::Every,
                now: START + self.captures as i64,
            };
            Reader::new(&*self.store, &settings).expect("a question")
        };
        let date = moment.chapter.map_or(moment.date, |_| i64::MAX);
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
        Told {
            dates,
            scopes,
            world: self,
            known: Known::default(),
        }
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
        }
    }

    pub fn look(&self, view: At, moment: Moment) -> Looked {
        Looked {
            view: self.ids[view],
            for_history: moment.for_history,
        }
    }

    /// Whether it is seen, as the functions and the model both say.
    pub fn sees_at(&self, moment: Moment, view: At, at: At) -> bool {
        let seen = is_seen(&self.told(moment), self.look(view, moment), self.ids[at]).unwrap();
        let answers: Answers = self.model.at(moment);
        assert_eq!(seen, answers.seen(view)[at], "{at} in {view}, {moment:?}");
        seen
    }

    pub fn sees(&self, view: At, at: At) -> bool {
        self.sees_at(self.now(), view, at)
    }
}

/// What the store tells for one moment. What holds is decided by the reader that DNA has, for a question that takes in what
/// everybody recorded.
pub struct Told<'w> {
    /// Reads the timeline of dates.
    dates: Reader<'w, dyn Store>,
    /// One for each scope that the question names, which reads the timeline of that.
    scopes: Vec<(Id, Reader<'w, dyn Store>)>,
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
    changes: Kept<Vec<Change>>,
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

    fn changes_in(&self, datum: &Datum) -> Vec<Change> {
        let mut changes = vec![];
        for view in datum.all(v::VIEW) {
            for (role, includes) in [(v::INCLUDES, true), (self.world.excludes, false)] {
                changes.extend(datum.all(role).map(|what| Change {
                    entry: datum.id,
                    view,
                    what,
                    includes,
                }));
            }
        }
        changes
    }

    /// Those that hold by the timeline of dates, whatever scope they name.
    fn holding(&self, to: Id, role: Id) -> Result<Vec<Datum>, Refusal> {
        let mut holding = vec![];
        for id in self.attached(to, role)? {
            if self.dates.stands(id)? && self.dates.holds_in_time(id, None)? {
                holding.extend(self.find(id)?);
            }
        }
        Ok(holding)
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

    fn changes_of(&self, view: Id) -> Result<Vec<Change>, Refusal> {
        once(&self.known.changes, view, || {
            let holding = self.holding(view, v::VIEW)?;
            let changes = holding.iter().flat_map(|datum| self.changes_in(datum));
            Ok(changes.filter(|change| change.view == view).collect())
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
            Ok(self.dates.types(id, None)?.contains(&v::VIEW))
        })
    }
}
