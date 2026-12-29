//! A store in which some persons record at random, in two views.

use dna::{
    ask::*,
    capture::{
        taking_back::{Asked, TakingBack},
        *,
    },
    datum::{vocabulary as v, *},
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
};
use std::collections::BTreeSet;

pub const START: i64 = 1_800_000_000_000_000;
const HOUR: i64 = 3_600_000_000;

/// A small generator, so that a failure can be repeated by its seed.
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }

    pub fn one(&mut self, of: &[Id]) -> Id {
        of[self.roll(of.len())]
    }
}

pub struct World {
    _folder: Option<tempfile::TempDir>,
    pub store: Box<dyn Store>,
    pub now: i64,
    /// Every capture as it was sent, with its time.
    pub log: Vec<(Capture, i64)>,
    pub mission: Id,
    pub general: Id,
    pub ada: Id,
    pub ben: Id,
    pub bot: Id,
    pub job: Id,
    pub things: Vec<Id>,
    pub lists: Vec<Id>,
    pub sayings: Vec<Id>,
}

impl World {
    pub fn new(in_file: bool) -> World {
        let (folder, store): (_, Box<dyn Store>) = match in_file {
            false => (None, Box::new(Memory::default())),
            true => {
                let folder = tempfile::tempdir().unwrap();
                let store = Sqlite::open(&folder.path().join("a.dna")).unwrap();
                (Some(folder), Box::new(store))
            }
        };
        let none = Id::FIRST_MINTED;
        let mut world = World {
            _folder: folder,
            store,
            now: START,
            log: vec![],
            mission: none,
            general: none,
            ada: none,
            ben: none,
            bot: none,
            job: none,
            things: vec![],
            lists: vec![],
            sayings: vec![],
        };
        let general = NewView {
            name: "general".into(),
            by: Some(Who::Named("Ada".into())),
            ..NewView::default()
        };
        let made = world.send(general.capture(&*world.store).unwrap());
        world.general = made[0];
        world.ada = world.store.recording(made[0]).unwrap().unwrap().by;
        let mission = NewView {
            name: "mission".into(),
            by: Some(Who::Held(world.ada)),
            ..NewView::default()
        };
        world.mission = world.send(mission.capture(&*world.store).unwrap())[0];
        let made = ["Ben", "Bot", "job", "Eve"].map(NewDatum::saying).to_vec();
        let made = world.by(world.ada, made);
        (world.ben, world.bot, world.job) = (made[0], made[1], made[2]);
        world.things.push(made[3]);
        let includes = NewDatum::new()
            .link(v::VIEW, world.general)
            .link(v::INCLUDES, world.mission);
        world.by_in(world.ada, world.general, vec![includes]);
        world
    }

    pub fn try_send(&mut self, capture: Capture) -> Result<Vec<Id>, CaptureRefusal> {
        self.now += HOUR;
        let ids = self.store.capture(&capture, self.now)?.ids();
        self.log.push((capture, self.now));
        Ok(ids)
    }

    pub fn send(&mut self, capture: Capture) -> Vec<Id> {
        self.try_send(capture).unwrap()
    }

    pub fn by_in(&mut self, who: Id, view: Id, datums: Vec<NewDatum>) -> Vec<Id> {
        self.send(Capture {
            datums,
            by: Some(who.into()),
            view: Some(view),
            ..Capture::default()
        })
    }

    pub fn by(&mut self, who: Id, datums: Vec<NewDatum>) -> Vec<Id> {
        self.by_in(who, self.mission, datums)
    }

    pub fn put(&mut self, who: Id, datum: NewDatum) -> Id {
        self.by(who, vec![datum])[0]
    }

    pub fn thing(&mut self, who: Id, name: &str) -> Id {
        self.put(who, NewDatum::saying(name))
    }

    /// A thing with its name in a fact, as `datum add` makes one.
    pub fn named(&mut self, who: Id, name: &str) -> Id {
        let fact = NewDatum::new()
            .link(v::SUBJECT, Ref::New(0))
            .link(v::FIELD, v::NAME)
            .with(name);
        self.by(who, vec![NewDatum::new(), fact])[0]
    }

    pub fn fact(&mut self, who: Id, thing: Id, field: Id, says: &str) -> Id {
        self.put(who, NewDatum::fact(thing, field).with(says))
    }

    pub fn try_edit(&mut self, who: Id, view: Id, edit: Edit) -> Option<Id> {
        let settings = Settings::of(view, self.now + HOUR);
        let mut capture = Edit {
            by: Some(who.into()),
            ..edit
        }
        .capture(&*self.store, &settings)
        .ok()?;
        capture.view = Some(view);
        Some(self.try_send(capture).ok()?[0])
    }

    pub fn edit(&mut self, who: Id, fact: Id, says: &str, meaning: Meaning) -> Id {
        let edit = Edit {
            content: Some(says.into()),
            meaning: Some(meaning),
            ..Edit::of(fact, who)
        };
        self.try_edit(who, self.mission, edit).unwrap()
    }

    pub fn try_remove(&mut self, who: Id, view: Id, what: Id) -> Option<Id> {
        let settings = Settings::of(view, self.now + HOUR);
        let removing = Removing::of(&*self.store, &settings, None, what, who, None).ok()?;
        Some(self.try_send(removing.capture).ok()?[0])
    }

    pub fn remove(&mut self, who: Id, what: Id) -> Id {
        self.try_remove(who, self.mission, what).unwrap()
    }

    pub fn asked(&self, person: Id) -> Asked {
        Asked {
            person,
            view: self.mission,
            by: self.ada,
            why: None,
            now: self.now + HOUR,
        }
    }

    pub fn taking_back(&self, person: Id) -> TakingBack {
        TakingBack::of(&*self.store, self.asked(person)).unwrap()
    }

    /// Takes back what somebody recorded in the mission. `None` when nothing can go.
    pub fn take_back(&mut self, person: Id) -> Option<Id> {
        let capture = self.taking_back(person).capture(&*self.store).unwrap()?;
        Some(self.send(capture)[0])
    }

    pub fn reader(&self, view: Option<Id>) -> Reader<'_, dyn Store> {
        let settings = match view {
            Some(view) => Settings::of(view, self.now),
            None => Settings::of_all(self.now),
        };
        Reader::new(&*self.store, &settings).unwrap()
    }

    /// The texts that a field gives now, in the mission.
    pub fn says(&self, thing: Id, field: Id) -> Vec<String> {
        self.says_at(thing, field, None, None)
    }

    pub fn says_at(&self, thing: Id, field: Id, at: Option<i64>, recorded_by: Option<Id>) -> Vec<String> {
        let settings = Settings {
            world_time: at.map(WorldTime::Time),
            recorded_by: recorded_by.map(RecordedBy::Datum),
            ..Settings::of(self.mission, self.now)
        };
        let reader = Reader::new(&*self.store, &settings).unwrap();
        let Reading::Facts(facts) = &reader.field(thing, field).unwrap()[0].reading else {
            panic!()
        };
        let mut said: Vec<String> = facts.iter().map(|one| self.text(&one.fact)).collect();
        said.sort_unstable();
        said
    }

    pub fn text(&self, datum: &Datum) -> String {
        match (datum.content(), datum.one(v::VALUE)) {
            (Some(Content::Text(text)), _) => text.clone(),
            (_, Some(value)) => format!("{value}"),
            other => format!("{other:?}"),
        }
    }

    /// Who is on a list, as the mission has it.
    pub fn on(&self, list: Id) -> Vec<Id> {
        let members = self.reader(Some(self.mission)).members(list).unwrap();
        members[0].members.iter().map(|member| member.datum).collect()
    }

    /// Records something at random.
    pub fn grow(&mut self, dice: &mut Dice) {
        let who = [self.ada, self.ben, self.bot, self.bot][dice.roll(4)];
        let view = if dice.roll(4) == 0 { self.general } else { self.mission };
        let word = ["red", "blue", "green", "old"][dice.roll(4)];
        let all: Vec<Id> = self.things.iter().chain(&self.lists).copied().collect();
        let (thing, other) = (dice.one(&all), dice.one(&all));
        let some = |dice: &mut Dice, of: &[Id]| (!of.is_empty()).then(|| dice.one(of));
        let is_about = NewDatum::fact(thing, [self.job, v::TEXT, v::NAME][dice.roll(3)]);
        match dice.roll(26) {
            0 | 1 => {
                let made = self.named_in(who, view, word);
                self.things.push(made);
            }
            2 => {
                let made = self.by_in(who, view, vec![NewDatum::saying(&*format!("{word} list"))]);
                self.lists.push(made[0]);
            }
            3 => {
                let connects = NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, thing);
                let made = self.by_in(who, view, vec![NewDatum::saying(word), connects]);
                self.sayings.push(made[1]);
            }
            4 | 5 => {
                let made = self.by_in(who, view, vec![is_about.with(word)]);
                self.sayings.extend(made);
            }
            6 => {
                let made = self.by_in(who, view, vec![is_about.link(v::VALUE, other)]);
                self.sayings.extend(made);
            }
            7 | 8 => {
                if let Some(list) = some(dice, &self.lists) {
                    let on = NewDatum::new().link(v::MEMBER, thing).link(v::SET, list);
                    let on = if dice.roll(2) == 0 {
                        on.with(dice.roll(4) as i64)
                    } else {
                        on
                    };
                    let made = self.by_in(who, view, vec![on]);
                    self.sayings.extend(made);
                }
            }
            9..=13 => {
                let facts: Vec<Id> = self.sayings.iter().copied().filter(|id| self.is_fact(*id)).collect();
                if let Some(fact) = some(dice, &facts) {
                    let edit = Edit {
                        content: Some(word.into()),
                        meaning: Some([Meaning::Happened, Meaning::RecordedWrongly][dice.roll(2)]),
                        start: (dice.roll(3) == 0)
                            .then(|| Start::Date(moment::format(self.now - dice.roll(9) as i64 * HOUR))),
                        ..Edit::of(fact, who)
                    };
                    let made = self.try_edit(who, view, edit);
                    self.sayings.extend(made);
                }
            }
            14 | 15 => {
                if let Some(what) = some(dice, &self.sayings) {
                    let made = self.try_remove(who, view, what);
                    self.sayings.extend(made);
                }
            }
            16 => {
                let made = self.try_remove(who, view, thing);
                self.sayings.extend(made);
            }
            17 if thing != other => {
                let merge = NewDatum::new().link(v::DUPLICATE, thing).link(v::OF, other);
                let made = self.by_in(who, view, vec![merge]);
                self.sayings.extend(made);
            }
            18 | 19 => {
                let role = [v::INCLUDES, v::EXCLUDES][dice.roll(2)];
                let made = self.by_in(who, view, vec![NewDatum::new().link(v::VIEW, view).link(role, thing)]);
                self.sayings.extend(made);
            }
            20 => {
                let rule = [v::EVERY, v::CURRENT][dice.roll(2)];
                let reads = NewDatum::new()
                    .link(v::VIEW, view)
                    .link(v::READS, self.job)
                    .link(v::BY_RULE, rule);
                let made = self.by_in(who, view, vec![reads]);
                self.sayings.extend(made);
            }
            21 => {
                let note = NewDatum::saying(&*format!("a {word} note")).link(self.job, thing);
                let made = self.by_in(who, view, vec![note]);
                self.things.extend(made);
            }
            22 => {
                if let Some(what) = some(dice, &self.sayings) {
                    let made = self.by_in(who, view, vec![NewDatum::new().link(v::WITHDRAWS, what)]);
                    self.sayings.extend(made);
                }
            }
            23 => {
                if let Some(what) = some(dice, &self.sayings) {
                    let made = self.by_in(who, view, vec![NewDatum::fact(what, v::TEXT).with(word)]);
                    self.sayings.extend(made);
                }
            }
            24 => {
                if let Some(what) = some(dice, &self.sayings) {
                    let role = [v::BECAUSE, v::DERIVED_FROM][dice.roll(2)];
                    let made = self.by_in(who, view, vec![is_about.with(word).link(role, what)]);
                    self.sayings.extend(made);
                }
            }
            _ if dice.roll(4) == 0 => {
                let person = [self.ada, self.ben, self.bot][dice.roll(3)];
                let asked = Asked {
                    by: who,
                    ..self.asked(person)
                };
                let taking = TakingBack::of(&*self.store, asked).unwrap();
                if let Some(capture) = taking.capture(&*self.store).unwrap() {
                    let made = self.send(capture);
                    self.sayings.extend(made);
                }
            }
            _ => {}
        }
    }

    fn named_in(&mut self, who: Id, view: Id, name: &str) -> Id {
        let fact = NewDatum::new()
            .link(v::SUBJECT, Ref::New(0))
            .link(v::FIELD, v::NAME)
            .with(name);
        let made = self.by_in(who, view, vec![NewDatum::new(), fact]);
        self.sayings.push(made[1]);
        made[0]
    }

    fn is_fact(&self, id: Id) -> bool {
        self.store.find(id).unwrap().is_some_and(|datum| datum.is_fact())
    }

    /// The same captures in a store of their own, with each of these left out. An empty datum has its place, so that all the
    /// others keep their identities, and what followed it follows what it followed or replaced (ask#R1344).
    pub fn without(&self, these: &BTreeSet<Id>) -> World {
        let mut other = Memory::default();
        let mut next = Id::FIRST_MINTED;
        for (capture, at) in &self.log {
            let mut capture = capture.clone();
            for (place, datum) in capture.datums.iter_mut().enumerate() {
                let id = Id::minted(number(next) + place as u64).unwrap();
                if these.contains(&id) {
                    *datum = NewDatum::new();
                    continue;
                }
                self.follow_what_is_left(datum, these);
            }
            let written = other.capture(&capture, *at).unwrap();
            next = Id::minted(number(written.recording.id) + 1).unwrap();
        }
        World {
            _folder: None,
            store: Box::new(other),
            log: self.log.clone(),
            things: self.things.clone(),
            lists: self.lists.clone(),
            sayings: self.sayings.clone(),
            ..*self
        }
    }

    fn follow_what_is_left(&self, datum: &mut NewDatum, these: &BTreeSet<Id>) {
        let role = Ref::Held(v::FOLLOWS);
        for followed in [v::FOLLOWS, v::ADDED_BESIDE] {
            let role = if followed == v::FOLLOWS {
                role
            } else {
                Ref::Held(followed)
            };
            let named = |link: &&Link<Ref>| link.role == role && link.to.held().is_some_and(|to| these.contains(&to));
            let mut open: Vec<Id> = datum
                .links
                .iter()
                .filter(named)
                .filter_map(|link| link.to.held())
                .collect();
            if open.is_empty() {
                continue;
            }
            // Beside an empty datum it still begins a line of its own.
            if followed == v::FOLLOWS {
                datum.links.retain(|link| !named(&link));
            }
            let mut seen = BTreeSet::new();
            let (mut is_left, mut begins) = (false, None);
            while let Some(one) = open.pop() {
                if !seen.insert(one) {
                    continue;
                }
                if !these.contains(&one) {
                    datum.links.push(Link { role, to: one.into() });
                    is_left = true;
                    continue;
                }
                let before = self.store.find(one).unwrap().unwrap();
                begins = begins.or(before.one(v::ADDED_BESIDE).map(|_| one));
                open.extend(before.all(v::FOLLOWS).chain(before.all(v::REPLACES)));
            }
            if let (v::FOLLOWS, false, Some(one)) = (followed, is_left, begins) {
                datum.links.push(Link {
                    role: v::ADDED_BESIDE.into(),
                    to: one.into(),
                });
            }
        }
    }
}

fn number(id: Id) -> u64 {
    match id.kind() {
        Kind::Minted(number) => number,
        Kind::Word(_) => panic!("{id} is a word"),
    }
}
