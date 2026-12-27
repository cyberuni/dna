//! A store and a model that are told the same.

use crate::model::{self, Answers, At, Kind, Moment, Role};
use dna::{
    ask::{moment, Inside, Looked, Reader, RecordedBy, Settings, Whose, WorldTime},
    capture::{Capture, NewDatum, Ref, Written},
    datum::{vocabulary as v, Content, Id},
    store::Store,
};
use std::collections::{BTreeSet, HashMap};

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
        let made = world.take_in(&written);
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
        // DNA records in the only view what names none.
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
            // The first view is not there yet, and is recorded in itself.
            view: view.and_then(|view| self.ids.get(view)).copied(),
            ..Capture::default()
        };
        let now = START + self.captures as i64;
        let written = self.store.capture(&capture, now).ok()?;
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

    fn settings(&self, moment: Moment, scopes: Vec<Option<At>>, world_time: Option<WorldTime>) -> Settings {
        let recording = self.model.all.iter().rposition(|one| one.capture <= moment.capture);
        let scopes = scopes.into_iter().map(|scope| scope.map(|scope| self.ids[scope]));
        Settings {
            view: None,
            recorded_by: recording.map(|at| RecordedBy::Datum(self.ids[at])),
            world_time,
            scopes: scopes.collect(),
            whose: Whose::Every,
            now: START + self.captures as i64,
        }
    }

    /// What is in the view, as a question of this moment sees it. A story that is asked about at a date is read at its end.
    pub fn inside(&self, view: At, moment: Moment) -> Inside<'_, dyn Store> {
        let reader = |scope: Option<At>, world_time: Option<WorldTime>| {
            Reader::new(&*self.store, &self.settings(moment, vec![scope], world_time)).expect("a question")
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
        Inside::new(dates, scopes, self.look(view, moment)).unwrap()
    }

    /// The same, as one question of DNA asks it. `None` when DNA refuses that question.
    fn asked(&self, view: At, moment: Moment) -> Option<Inside<'_, dyn Store>> {
        let mut scopes: Vec<Option<At>> = moment.scopes.iter().flatten().map(|scope| Some(*scope)).collect();
        if moment.chapter.is_none() {
            scopes.push(None);
        }
        let world_time = match moment.chapter {
            Some(chapter) => WorldTime::Point(self.ids[chapter]),
            None => WorldTime::Time(moment.date),
        };
        let reader = Reader::new(&*self.store, &self.settings(moment, scopes, Some(world_time))).ok()?;
        let mut inside = reader.inside(self.look(view, moment)).unwrap();
        // So it goes the ways that it goes in a large store.
        inside.few = 0;
        Some(inside)
    }

    /// Asks both of everything, and fails where they differ.
    pub fn check(&self, moment: Moment, views: &[At], context: &str) {
        let answers = self.model.at(moment);
        for view in views {
            let (inside, seen) = (self.inside(*view, moment), answers.seen(*view));
            let within = &answers.within[*view];
            for (at, id) in self.ids.iter().enumerate() {
                let whether = || format!("{at} in {view}, {moment:?}\n{context}");
                if view == &views[0] {
                    let ends = inside.about(*id).unwrap();
                    let ends: BTreeSet<At> = ends.iter().map(|id| self.places[id]).collect();
                    assert_eq!(ends, answers.about[at], "K63: {}", whether());
                }
                assert_eq!(inside.is_in(*id).unwrap(), within.contains(&at), "K65: {}", whether());
                assert_eq!(inside.is_seen(*id).unwrap(), seen[at], "K66: {}", whether());
                let members = inside.members_seen(*id).unwrap();
                let members: Vec<At> = members.iter().map(|id| self.places[id]).collect();
                assert_eq!(members, answers.members_shown(at, &seen), "K66, members: {}", whether());
            }
            self.check_newest(&inside, &answers, *view, moment, context);
            if let Some(asked) = self.asked(*view, moment) {
                // The other way round, because what was asked before is remembered.
                self.check_newest(&asked, &answers, *view, moment, context);
                for (at, id) in self.ids.iter().enumerate().rev() {
                    assert_eq!(
                        asked.is_seen(*id).unwrap(),
                        seen[at],
                        "{at} in {view}, {moment:?}\n{context}"
                    );
                }
            }
        }
    }

    /// The walk from the newest thing on gives all that is in the view, each once, however few it reads at once.
    fn check_newest(&self, inside: &Inside<dyn Store>, answers: &Answers, view: At, moment: Moment, context: &str) {
        let whether = format!("{view}, {moment:?}\n{context}");
        let all = inside.newest(None, usize::MAX, usize::MAX).unwrap();
        assert_eq!(all.on_from, None);
        let all = all.found;
        assert!(all.windows(2).all(|two| two[0] > two[1]), "{all:?} in {whether}");
        let mut given = BTreeSet::new();
        for id in &all {
            let one = answers.merged_with(self.places[id]);
            assert!(given.is_disjoint(&one), "{id:?} comes twice in {whether}");
            given.extend(one);
        }
        // What is only in it because it was merged with a word of DNA is told by no view.
        let words: BTreeSet<At> = self
            .ids
            .iter()
            .filter(|id| id.is_vocabulary())
            .map(|id| self.places[id])
            .collect();
        let expected = answers.within[view].iter().copied();
        let expected: BTreeSet<At> = expected
            .filter(|at| given.contains(at) || answers.merged_with(*at).is_disjoint(&words))
            .collect();
        given.retain(|at| self.model.is_thing(*at) && answers.is_recorded(*at));
        assert_eq!(given, expected, "{whether}");

        for (most, looking_at) in [(1, usize::MAX), (3, 2), (2, 1)] {
            let (mut before, mut parts): (_, Vec<Id>) = (None, vec![]);
            loop {
                let part = inside.newest(before, most, looking_at).unwrap();
                assert!(part.found.len() <= most);
                before = part.on_from.or(part.found.last().copied());
                parts.extend(&part.found);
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
            excludes: Some(self.excludes),
        }
    }

    /// Whether it is seen, as the functions and the model both say.
    pub fn sees_at(&self, moment: Moment, view: At, at: At) -> bool {
        let seen = self.inside(view, moment).is_seen(self.ids[at]).unwrap();
        let answers: Answers = self.model.at(moment);
        assert_eq!(seen, answers.seen(view)[at], "{at} in {view}, {moment:?}");
        seen
    }

    pub fn sees(&self, view: At, at: At) -> bool {
        self.sees_at(self.now(), view, at)
    }
}
