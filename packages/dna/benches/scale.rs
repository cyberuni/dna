//! Measures a large store on a real disk, through the public interface. It only runs by hand:
//!
//! ```text
//! cargo bench --bench scale -- load <folder> [datums]
//! cargo bench --bench scale -- ask <folder>
//! cargo bench --bench scale -- capture <folder> <group> [seconds]
//! cargo bench --bench scale -- burst <folder> [seconds]
//! cargo bench --bench scale -- check <folder>
//! cargo bench --bench scale -- linked <folder> [datums]
//! cargo bench --bench scale -- search <folder> [datums] [dna]   # with a program: also as commands, through its service
//! cargo bench --bench scale -- fields <folder> [fields] [facts in each]
//! cargo bench --bench scale -- remove <folder> <spread|newest> [things]     # in the store of `search`
//! cargo bench --bench scale -- person <folder> [datums]                     # takes back what one person recorded
//! cargo bench --bench scale -- compare <folder> <dna> <other dna>           # the same commands, by turns
//! ```

use dna::{
    api,
    ask::*,
    capture::*,
    datum::{vocabulary as v, *},
    derive::{Judge, State, Wanted},
    sqlite::{read_ahead, Sqlite},
    store::Store,
};
use std::{
    collections::HashMap,
    fs,
    io::{BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread::{self, sleep},
    time::{Duration, Instant},
};

const START: i64 = 1_700_000_000_000_000;
/// How many things, threads and starting points there are to ask about.
const PROBES: usize = 300;
const FACTS: usize = 100;
const MESSAGES: usize = 100;
/// Three steps out: 10, then 100, then 890.
const REACHED: usize = 1000;
/// Things that one kept answer was derived from (derive#R828).
const SOURCES: usize = 10;
const HUB_FACTS: usize = 100_000;
const HUB_FIELDS: usize = 1000;
const FIELDS: usize = 200;
/// Members of one very large set (R275). Each membership also connects the set, so a million connect it.
const LARGE: usize = 1_000_000;
/// Members that one capture adds to it.
const AT_ONCE: usize = 10;
const AGENTS: usize = 32;
/// Datums in each batch. Small batches slow down as the store grows (see design.md).
const BATCH: usize = 1_000_000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|arg| arg != "--bench").collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |at: usize, or: usize| args.get(at).map_or(or, |arg| arg.parse().expect("a number"));
    match args[..] {
        ["load", folder, ..] => load(Path::new(folder), number(2, 10_000_000)),
        ["fields", folder, ..] => fields(Path::new(folder), number(2, 1000), number(3, 1000)),
        ["ask", folder] => ask(Path::new(folder)),
        ["capture", folder, ..] => capture(Path::new(folder), number(2, 1), number(3, 60)),
        ["burst", folder, ..] => burst(Path::new(folder), number(2, 60)),
        ["check", folder] => check(Path::new(folder)),
        ["linked", folder, ..] => linked(Path::new(folder), number(2, 1_000_000)),
        ["search", folder, ..] => search(Path::new(folder), number(2, 1_000_000), args.get(3).copied()),
        ["remove", folder, how @ ("spread" | "newest"), ..] => remove(Path::new(folder), how, number(3, 100_000)),
        ["person", folder, ..] => person(Path::new(folder), number(2, 100_000)),
        ["compare", folder, one, other] => compare(Path::new(folder), [one, other]),
        _ => eprintln!(
            "load <folder> [datums] | ask <folder> | capture <folder> <group> [seconds] | burst <folder> [seconds] | check <folder> | linked <folder> [datums] | search <folder> [datums] [dna] | remove <folder> <spread|newest> [things] | person <folder> [datums] | compare <folder> <dna> <other dna>"
        ),
    }
}

/// Repeats exactly, so two forms of the store can be compared.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn part(&mut self) -> f64 {
        (self.roll() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, count: usize) -> usize {
        (self.roll() % count as u64) as usize
    }

    /// A few are picked very often, and most are hardly ever picked.
    fn skewed(&mut self, count: usize) -> usize {
        ((self.part().powi(3) * count as f64) as usize).min(count - 1)
    }
}

/// What the questions name. Kept beside the store, one list to a line.
type Names = HashMap<String, Vec<Id>>;

fn keep(folder: &Path, names: &Names) {
    let line = |(name, ids): (&String, &Vec<Id>)| {
        let ids: Vec<String> = ids.iter().map(Id::to_string).collect();
        format!("{name} {}\n", ids.join(" "))
    };
    fs::write(folder.join("names.txt"), names.iter().map(line).collect::<String>()).unwrap();
}

fn kept(folder: &Path) -> Names {
    let text = fs::read_to_string(folder.join("names.txt")).expect("load a store first");
    text.lines()
        .map(|line| {
            let mut words = line.split(' ');
            let name = words.next().unwrap().to_owned();
            (name, words.map(|id| Id::minted(id.parse().unwrap()).unwrap()).collect())
        })
        .collect()
}

fn file(folder: &Path) -> PathBuf {
    folder.join("dna.db")
}

fn minted(id: Id) -> u64 {
    match id.kind() {
        Kind::Minted(number) => number,
        Kind::Word(_) => panic!("{id} is a word"),
    }
}

/// Captures in large batches. It knows which identity each datum will get, so a batch can name its own datums.
struct Loader {
    store: Sqlite,
    dice: Dice,
    next: u64,
    waiting: Vec<Capture>,
    waiting_from: u64,
    me: Id,
    /// The view in use, in which everything is recorded.
    view: Option<Id>,
    agents: Vec<Id>,
}

impl Loader {
    fn put(&mut self, datums: Vec<NewDatum>) -> Id {
        let first = Id::minted(self.next).unwrap();
        self.next += datums.len() as u64 + 1;
        // One person records everything, through agents of which some are far busier than others.
        let from = self.dice.skewed(self.agents.len().max(1));
        self.waiting.push(Capture {
            datums,
            by: Some(self.me.into()),
            from: self.agents.get(from).map(|agent| Ref::Held(*agent)),
            why: None,
            view: self.view,
            fixed_view: None,
            unless: vec![],
            changes: None,
        });
        if self.next - self.waiting_from >= BATCH as u64 {
            self.flush();
        }
        first
    }

    fn named(&mut self, name: &str, count: usize) -> Vec<Id> {
        let one = |at| vec![NewDatum::saying(format!("{name} {at}").as_str())];
        (0..count).map(|at| self.put(one(at))).collect()
    }

    fn flush(&mut self) {
        let captures = std::mem::take(&mut self.waiting);
        let started = Instant::now();
        let written = self.store.capture_all(&captures, START);
        let last = written.last().expect("a batch is never empty");
        let refused = written.iter().find_map(|one| one.as_ref().err());
        assert!(refused.is_none(), "{refused:?}");
        assert_eq!(
            last.as_ref().unwrap().recording.id.later(1),
            Id::minted(self.next).unwrap()
        );
        let count = self.next - self.waiting_from;
        let speed = count as f64 / started.elapsed().as_secs_f64();
        println!("{:>11} datums, {speed:>8.0} a second", self.next);
        self.waiting_from = self.next;
    }
}

/// Something a question will ask for. Each is captured at its own moment, so it is spread over the whole file.
enum Piece {
    Fact(usize, usize),
    Message(usize, usize),
    Large,
    HubFact,
    Answer(usize),
    /// A step from the datum at one place to the one at another place.
    Step(usize, usize, usize),
}

/// R11: a store goes on taking captures up to 10 million datums, and past it.
fn load(folder: &Path, count: usize) {
    fs::create_dir_all(folder).unwrap();
    assert!(!file(folder).exists(), "there is a store already");
    let mut store = Sqlite::open(&file(folder)).unwrap();
    let me = Who::Named("me".into());
    let first = NewView {
        name: "first".into(),
        by: Some(me.clone()),
        include: vec![me],
        ..Default::default()
    };
    let written = store.capture(&first.capture(&store).unwrap(), START).unwrap();
    // A store that has a view records nothing without one.
    let (me, first) = (written.recording.by, written.ids()[0]);
    let next = minted(store.last().unwrap().unwrap().id.later(1));
    let mut loader = Loader {
        store,
        dice: Dice(7),
        next,
        waiting: vec![],
        waiting_from: next,
        me,
        view: Some(first),
        agents: vec![],
    };
    loader.agents = loader.named("agent", AGENTS);
    let fields = loader.named("field", FIELDS);
    let hub_fields = loader.named("hub field", HUB_FIELDS);
    let (text, links) = (fields[0], fields[1]);
    loader.flush();
    let working = NewView {
        name: "work".into(),
        by: Some(Who::Held(me)),
        include: vec![Who::Held(me)],
        reads: vec![(links, v::EVERY)],
        ..Default::default()
    };
    let working = working.capture(&loader.store).unwrap();
    // A new view is recorded in itself.
    loader.view = None;
    let view = loader.put(working.datums);
    loader.view = Some(view);

    let things = loader.named("thing", PROBES);
    let threads = loader.named("thread", PROBES);
    let hub = loader.named("hub", 1)[0];
    let large = loader.named("large", 1)[0];
    // A small store gets a smaller one.
    let members = LARGE.min(count / 10);
    // Half of the walks go through facts, and half through memberships.
    let starts = loader.named("start", PROBES);
    let mut nodes: Vec<Vec<Id>> = starts
        .iter()
        .map(|start| [vec![*start], vec![Id::BEFORE_MINTED; REACHED]].concat())
        .collect();
    let mut pieces: Vec<(f64, Piece)> = vec![];
    for probe in 0..PROBES {
        for fact in 0..FACTS {
            pieces.push((loader.dice.part(), Piece::Fact(probe, fact)));
        }
        let mut moments: Vec<f64> = (0..MESSAGES).map(|_| loader.dice.part()).collect();
        moments.sort_by(f64::total_cmp);
        for (at, moment) in moments.into_iter().enumerate() {
            pieces.push((moment, Piece::Message(probe, at)));
        }
        pieces.push((loader.dice.part(), Piece::Answer(probe)));
        for to in 1..=REACHED {
            let (from, third) = match to {
                1..=10 => (0, 0.0),
                11..=110 => (1 + (to - 11) / 10, 1.0),
                _ => (11 + (to - 111) % 100, 2.0),
            };
            pieces.push(((third + loader.dice.part()) / 3.0, Piece::Step(probe, from, to)));
        }
    }
    pieces.extend((0..HUB_FACTS).map(|_| (loader.dice.part(), Piece::HubFact)));
    pieces.extend((0..members / AT_ONCE).map(|_| (loader.dice.part(), Piece::Large)));
    pieces.sort_by(|(a, _), (b, _)| a.total_cmp(b));

    let mut answers = vec![Id::BEFORE_MINTED; PROBES];
    let mut crowd = Crowd {
        things: loader.named("crowd", 100),
        threads: loader.named("talk", 10),
        recent: vec![],
        fields: fields.clone(),
    };
    let begun = Instant::now();
    let from = loader.next;
    let mut pieces = pieces.into_iter().peekable();
    while loader.next < count as u64 || pieces.peek().is_some() {
        let done = (loader.next - from) as f64 / (count as f64 * 0.98 - from as f64);
        while let Some((_, piece)) = pieces.next_if(|(moment, _)| *moment <= done) {
            match piece {
                Piece::Fact(probe, at) => {
                    let fact = NewDatum::fact(things[probe], fields[10 + at % 40]);
                    loader.put(vec![fact.with(at as i64)]);
                }
                Piece::Message(probe, at) => {
                    message(&mut loader, threads[probe], text, at);
                }
                Piece::Answer(probe) => {
                    let mut answer = NewDatum::saying("They are nearly done.");
                    for at in 0..SOURCES {
                        answer = answer.link(v::DERIVED_FROM, things[(probe + at) % PROBES]);
                    }
                    answers[probe] = loader.put(vec![answer]);
                }
                Piece::HubFact => {
                    // The busiest field has some thousands of facts, and most have a few dozen.
                    let part = loader.dice.part();
                    let field = hub_fields[((HUB_FIELDS as f64).powf(part) as usize).min(HUB_FIELDS) - 1];
                    loader.put(vec![NewDatum::fact(hub, field).with(1)]);
                }
                Piece::Large => {
                    // Places in no order, so that the order of the set is not the order of recording.
                    let mut datums = vec![];
                    for at in 0..AT_ONCE {
                        let place = loader.dice.part();
                        datums.push(NewDatum::new());
                        let member = NewDatum::saying(place).link(v::MEMBER, Ref::New(2 * at));
                        datums.push(member.link(v::SET, large));
                    }
                    loader.put(datums);
                }
                Piece::Step(probe, from, to) => {
                    let near = nodes[probe][from];
                    let step = if probe % 2 == 0 {
                        NewDatum::fact(near, links).link(v::VALUE, Ref::New(0))
                    } else {
                        NewDatum::new().link(v::SET, near).link(v::MEMBER, Ref::New(0))
                    };
                    let title = NewDatum::fact(Ref::New(0), fields[2]).with("a thing on the way");
                    nodes[probe][to] = loader.put(vec![NewDatum::new(), title, step]);
                }
            }
        }
        crowd.grow(&mut loader);
    }
    loader.flush();
    println!("loaded in {:.0} s", begun.elapsed().as_secs_f64());
    let names = [
        ("fixed", vec![view, me, text, links, hub, large]),
        ("things", things),
        ("threads", threads),
        ("starts", starts),
        ("answers", answers),
        ("hub_fields", hub_fields),
        ("crowd", crowd.things),
    ];
    keep(folder, &names.map(|(name, ids)| (name.to_owned(), ids)).into());
    drop(loader);
    for entry in fs::read_dir(folder).unwrap().map(Result::unwrap) {
        println!(
            "{:?}: {} MB",
            entry.file_name(),
            entry.metadata().unwrap().len() / 1_000_000
        );
    }
}

fn message(loader: &mut Loader, thread: Id, text: Id, at: usize) -> Id {
    let words = "I looked at it, and the check fails only when both run at once.";
    loader.put(vec![
        NewDatum::new(),
        NewDatum::fact(Ref::New(0), text).with(words),
        NewDatum::saying(at as i64)
            .link(v::MEMBER, Ref::New(0))
            .link(v::SET, thread),
    ])
}

/// Everything else in the store: talks, things, facts, connections and corrections, a few of them very popular.
struct Crowd {
    things: Vec<Id>,
    threads: Vec<Id>,
    recent: Vec<(Id, Id, Id)>,
    fields: Vec<Id>,
}

impl Crowd {
    fn grow(&mut self, loader: &mut Loader) {
        let thing = self.things[loader.dice.skewed(self.things.len())];
        let field = self.fields[loader.dice.skewed(self.fields.len())];
        let earlier = (!self.recent.is_empty()).then(|| self.recent[loader.dice.below(self.recent.len())]);
        match loader.dice.below(100) {
            0..=39 => {
                if loader.dice.below(30) == 0 {
                    let thread = loader.named("talk", 1);
                    self.threads.extend(thread);
                }
                let thread = self.threads[loader.dice.skewed(self.threads.len())];
                let at = loader.next as usize;
                message(loader, thread, self.fields[0], at);
            }
            40..=69 => {
                let fact = loader.put(vec![NewDatum::fact(thing, field).with("in review")]);
                self.remember(fact, thing, field, loader);
            }
            70..=79 => {
                let title = NewDatum::fact(Ref::New(0), self.fields[2]).with("The check fails now and then");
                let typed = NewDatum::new()
                    .link(v::TYPED, Ref::New(0))
                    .link(v::TYPE, self.fields[3]);
                self.things.push(loader.put(vec![NewDatum::new(), title, typed]));
            }
            80..=89 => {
                let other = self.things[loader.dice.skewed(self.things.len())];
                loader.put(vec![NewDatum::fact(thing, self.fields[1]).link(v::VALUE, other)]);
            }
            90..=97 => {
                if let Some((fact, thing, field)) = earlier {
                    let role = if loader.dice.below(2) == 0 {
                        v::REPLACES
                    } else {
                        v::FOLLOWS
                    };
                    let edited = NewDatum::fact(thing, field).with("done").link(role, fact);
                    let edited = loader.put(vec![edited]);
                    self.remember(edited, thing, field, loader);
                }
            }
            _ => {
                if let Some((fact, ..)) = earlier {
                    let role = if loader.dice.below(2) == 0 {
                        v::WITHDRAWS
                    } else {
                        v::CONFIRMS
                    };
                    loader.put(vec![NewDatum::new().link(role, fact)]);
                }
            }
        }
    }

    fn remember(&mut self, fact: Id, thing: Id, field: Id, loader: &mut Loader) {
        if self.recent.len() < 1000 {
            self.recent.push((fact, thing, field));
        } else {
            self.recent[loader.dice.below(1000)] = (fact, thing, field);
        }
    }
}

/// Makes the next read come from the disk. Linux only drops what is already written.
fn forget_cached(path: &Path) {
    let dropped = Command::new("dd")
        .arg(format!("if={}", path.display()))
        .args(["iflag=nocache", "count=0", "status=none"])
        .status();
    assert!(
        dropped.is_ok_and(|dropped| dropped.success()),
        "dd could not drop the cache"
    );
}

type Question<'a> = Box<dyn Fn(&Sqlite, usize) -> usize + 'a>;

fn ask(folder: &Path) {
    let names = kept(folder);
    let [view, me, text, links, hub, large] = names["fixed"][..] else {
        panic!("the names are not whole")
    };
    let settings = Settings::of(view, START);
    let crowd = &names["crowd"];
    let spread = |at: usize| crowd[(at * 7919) % crowd.len()];
    let questions: Vec<(&str, Question<'_>)> = vec![
        (
            "R230 thing with 100 facts",
            Box::new(|store, at| {
                let state = reading(store, &settings).state(names["things"][at]).unwrap();
                assert_eq!(state.len(), 40);
                state.len()
            }),
        ),
        (
            "R1379 newest 100 steps, some of the hub",
            Box::new(|store, _| logged(store, view, None)),
        ),
        (
            "R1379 steps of a thing with 100 facts",
            Box::new(|store, at| logged(store, view, Some(names["things"][at]))),
        ),
        (
            "R251 thread of 100 messages",
            Box::new(|store, at| {
                let reader = reading(store, &settings);
                let members = reader.members(names["threads"][at]).unwrap().remove(0).members;
                assert_eq!(members.len(), MESSAGES);
                let says = |message| reader.field(message, text).unwrap()[0].reading.clone();
                let texts = members.iter().map(|member| says(member.datum));
                texts
                    .filter(|text| matches!(text, Reading::Facts(facts) if facts.len() == 1))
                    .count()
            }),
        ),
        (
            "R268 three steps, facts",
            Box::new(|store, at| {
                three_steps(
                    &reading(store, &settings),
                    names["starts"][at / 2 * 2],
                    Way::Field(links),
                )
            }),
        ),
        (
            "R268 three steps, sets",
            Box::new(|store, at| {
                three_steps(
                    &reading(store, &settings),
                    names["starts"][at / 2 * 2 + 1],
                    Way::Pair(v::SET, v::MEMBER),
                )
            }),
        ),
        (
            "R298 unread, end of large set",
            Box::new(|store, at| {
                let reader = reading(store, &settings);
                let last = reader
                    .members_part(large, None, None, Toward::Start, 100)
                    .unwrap()
                    .members;
                let after = Some(last[99 - at % 50].1.datum);
                let said = |role, others| Condition {
                    role,
                    others,
                    step: None,
                    author: None,
                    content: None,
                };
                let without = vec![
                    said(v::RECORDED, vec![(Some(v::BY), spread(at))]),
                    said(v::ANSWERS, vec![]),
                ];
                let reader = reading(store, &settings)
                    .only(Only {
                        without,
                        after,
                        ..Default::default()
                    })
                    .unwrap();
                let left = reader
                    .members_part(large, None, None, Toward::End, 100)
                    .unwrap()
                    .members;
                assert_eq!(left.len(), 99 - at % 50);
                left.len()
            }),
        ),
        (
            "R294 large set, all left out",
            Box::new(|store, at| {
                if at > 2 {
                    return 0;
                }
                let without = vec![Condition {
                    role: v::RECORDED,
                    others: vec![(Some(v::BY), me)],
                    step: None,
                    author: None,
                    content: None,
                }];
                let reader = reading(store, &settings)
                    .only(Only {
                        without,
                        ..Default::default()
                    })
                    .unwrap();
                reader
                    .members_part(large, None, None, Toward::End, 100)
                    .unwrap()
                    .members
                    .len()
            }),
        ),
        (
            "R275 large set, 100 members",
            Box::new(|store, at| {
                let place = Place {
                    position: Some(at as f64 / PROBES as f64),
                    membership: Id::BEFORE_MINTED,
                };
                let way = if at % 2 == 0 { Toward::End } else { Toward::Start };
                // Every tenth begins at an end, and the others somewhere between.
                let after = (at % 10 > 1).then_some((place, Id::BEFORE_MINTED));
                let part = reading(store, &settings)
                    .members_part(large, None, after, way, 100)
                    .unwrap();
                part.members.len()
            }),
        ),
        (
            "R275 connected a million times, 100",
            Box::new(|store, at| {
                let newest = minted(store.last().unwrap().unwrap().id);
                let after = Id::BEFORE_MINTED.later(newest as usize / PROBES * at);
                let way = if at % 2 == 0 { Toward::End } else { Toward::Start };
                let after = (at % 10 > 1).then_some(after);
                let named = [(None, large)];
                let reader = reading(store, &settings);
                reader
                    .connecting_part(&named, false, None, after, way, 100)
                    .unwrap()
                    .matches
                    .len()
            }),
        ),
        (
            "R320 100 changes, going back",
            Box::new(|store, at| {
                let things = &names["things"];
                let near = store.recording(things[0]).unwrap().unwrap().id;
                let newest = store.last().unwrap().unwrap().id;
                let time = |id| store.recording(id).unwrap().unwrap().at;
                let (from, to) = (time(near), time(newest));
                let moment = from + (to - from) / PROBES as i64 * at as i64;
                let before = store.last_until(moment).unwrap().map(|last| last.id);
                store.changes_before(before, 100).unwrap().len()
            }),
        ),
        (
            "derive#R828 kept answer, 10 things",
            Box::new(|store, at| {
                let answer = names["answers"][at];
                let report = Judge::new(&reading(store, &settings)).unwrap().report(answer).unwrap();
                usize::from(report.state == State::Stale)
            }),
        ),
        (
            "derived from a thing",
            Box::new(|store, at| derived(store, &settings, Some(vec![names["things"][at]]))),
        ),
        (
            "derived from the most popular",
            Box::new(|store, at| derived(store, &settings, Some(vec![crowd[at % crowd.len()]]))),
        ),
        (
            "every kept answer of the store",
            Box::new(|store, _| derived(store, &settings, None)),
        ),
        (
            "hub thing, one field",
            Box::new(|store, at| {
                let field = names["hub_fields"][(at * 37) % HUB_FIELDS];
                reading(store, &settings).field(hub, field).unwrap().len()
            }),
        ),
        (
            "hub person, state",
            Box::new(|store, _| reading(store, &settings).state(me).unwrap().len()),
        ),
        (
            "hub person and a thing",
            Box::new(|store, at| connecting(&reading(store, &settings), [(None, me), (None, spread(at))])),
        ),
        (
            "field of every fact and a thing",
            Box::new(|store, at| {
                connecting(
                    &reading(store, &settings),
                    [(Some(v::FIELD), text), (Some(v::SUBJECT), spread(at))],
                )
            }),
        ),
        (
            "most popular things, state",
            Box::new(|store, at| reading(store, &settings).state(crowd[at % crowd.len()]).unwrap().len()),
        ),
        (
            "any thing, state",
            Box::new(|store, at| reading(store, &settings).state(spread(at)).unwrap().len()),
        ),
        (
            "any thing, two steps",
            Box::new(|store, at| {
                let ways = [Way::Field(links)];
                reading(store, &settings)
                    .follow(spread(at), &ways, Some(2), REACHED)
                    .unwrap()[0]
                    .reached
                    .len()
            }),
        ),
    ];
    let only = std::env::var("ONLY").unwrap_or_default();
    println!(
        "{:<34}{:>5}  {:>9} {:>9} {:>9}",
        "", "asked", "p50 ms", "p99 ms", "most ms"
    );
    for (name, question) in questions.iter().filter(|(name, _)| name.contains(&only)) {
        let mut most = PROBES;
        // The service reads the file ahead when it starts. "From disk" is what the first questions meet without that.
        for pass in ["from disk", "read ahead"] {
            if pass == "from disk" {
                forget_cached(&file(folder));
            } else {
                read_ahead(&file(folder)).unwrap();
            }
            let store = Sqlite::open(&file(folder)).unwrap();
            // A slow question is asked for only so long. The second pass asks nothing that the first did not.
            let begun = Instant::now();
            let mut took: Vec<Duration> = vec![];
            while took.len() < most && begun.elapsed() < Duration::from_secs(15) {
                let started = Instant::now();
                // As the service asks: from one state of the store.
                let answer = store.at_one_moment(|store| question(store, took.len()));
                std::hint::black_box(answer.unwrap());
                took.push(started.elapsed());
            }
            most = took.len();
            took.sort_unstable();
            let at = |part: f64| took[((took.len() as f64 * part).ceil() as usize).max(1) - 1].as_secs_f64() * 1000.0;
            println!(
                "{:<34}{:>5}  {:>9.2} {:>9.2} {:>9.2}",
                format!("{name}, {pass}"),
                took.len(),
                at(0.5),
                at(0.99),
                at(1.0)
            );
        }
    }
}

/// The newest 100 steps in the view, or those of one thing.
fn logged(store: &Sqlite, view: Id, about: Option<Id>) -> usize {
    use dna::follow::{steps, BEGINNING};
    let settings = Settings::of(view, START);
    let reader = reading(store, &settings);
    let asked = steps::Question {
        about: about.map(steps::About::Datum),
        only: None,
        since: BEGINNING,
        way: Toward::Start,
        from: steps::From::TheEnd,
        most: 100,
    };
    let feed = |after, before, way, most| store.changes_between(after, before, way, most);
    let found = steps::log(&reader, &settings, &feed, &asked).unwrap();
    assert_eq!(found.steps.len(), 100);
    found.steps.len()
}

fn reading<'n>(store: &'n Sqlite, settings: &Settings) -> Reader<'n, Sqlite> {
    Reader::new(store, settings).unwrap()
}

fn derived(store: &Sqlite, settings: &Settings, from: Option<Vec<Id>>) -> usize {
    let wanted = Wanted {
        from,
        states: vec![],
        after: None,
        most: 1000,
    };
    let derived = Judge::new(&reading(store, settings)).unwrap().derived(&wanted);
    derived.unwrap().reports.len()
}

fn three_steps(reader: &Reader<'_, Sqlite>, start: Id, way: Way) -> usize {
    let steps = reader.follow(start, &[way], Some(3), 2 * REACHED).unwrap().remove(0);
    assert_eq!(steps.reached.len(), REACHED);
    steps.reached.len()
}

fn connecting(reader: &Reader<'_, Sqlite>, named: [(Option<Id>, Id); 2]) -> usize {
    reader.connecting(&named, false).unwrap()[0].matches.len()
}

/// 300 captures a second arrive, and each group is confirmed after one flush. Then the same without waiting.
fn capture(folder: &Path, group: usize, seconds: usize) {
    const RATE: usize = 300;
    let names = kept(folder);
    let (view, me, field) = (names["fixed"][0], names["fixed"][1], names["fixed"][2]);
    let things = &names["things"];
    let mut store = Sqlite::open(&file(folder)).unwrap();
    let mut captures = |from: usize| {
        let one = |at: usize| Capture {
            datums: vec![NewDatum::fact(things[at % things.len()], field).with("a small fact")],
            by: Some(me.into()),
            view: Some(view),
            ..Default::default()
        };
        let group: Vec<Capture> = (from..from + group).map(one).collect();
        assert!(store.capture_all(&group, START).iter().all(Result::is_ok));
    };
    let all = RATE * seconds;
    let (begun, mut done, mut waits) = (Instant::now(), 0, vec![]);
    while done < all {
        // The group is complete when its last capture has arrived.
        let arrived = Duration::from_secs_f64((done + group) as f64 / RATE as f64);
        sleep(arrived.saturating_sub(begun.elapsed()));
        captures(done);
        waits.push(begun.elapsed().saturating_sub(arrived));
        done += group;
    }
    let took = begun.elapsed().as_secs_f64();
    waits.sort_unstable();
    println!(
        "groups of {group}: {done} captures arriving at {RATE} a second, confirmed in {took:.2} s, {:.0} a second; group p50 {:.2} ms, p99 {:.2} ms",
        done as f64 / took,
        waits[waits.len() / 2].as_secs_f64() * 1000.0,
        waits[waits.len() * 99 / 100].as_secs_f64() * 1000.0
    );
    let (begun, mut done) = (Instant::now(), 0);
    while begun.elapsed() < Duration::from_secs(10) {
        captures(done);
        done += group;
    }
    println!(
        "groups of {group}: {:.0} a second when none has to wait to arrive",
        done as f64 / begun.elapsed().as_secs_f64()
    );
}

/// R4: 32 processes capture through the service, as agents do, 300 times a second between them.
fn burst(folder: &Path, seconds: usize) {
    const RATE: usize = 300;
    let names = kept(folder);
    let (me, field, things) = (names["fixed"][1], names["fixed"][2], &names["things"]);
    let mark = Sqlite::open(&file(folder)).unwrap().marks().unwrap().remove(0).1;
    let text = |id: Id| format!("{mark}/{id}");
    let agent = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dna"));
        command
            .env("HOME", folder)
            .arg("--store")
            .arg(file(folder))
            .args(["mcp", "--by", &text(me)]);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap()
    };
    let mut agents: Vec<_> = (0..AGENTS).map(|_| agent()).collect();
    let capture = |agent: usize, at: usize| {
        let connects = format!(
            r#"{{"subject":"{}","field":"{}"}}"#,
            text(things[(agent + at) % things.len()]),
            text(field)
        );
        let datums = format!(r#"[{{"content":"burst {agent}.{at}","connects":{connects}}}]"#);
        let params = format!(r#"{{"name":"dna_capture","arguments":{{"datums":{datums}}}}}"#);
        format!(r#"{{"jsonrpc":"2.0","id":{at},"method":"tools/call","params":{params}}}"#)
    };
    // Each process has started and reached the service before the burst begins.
    let mut ways: Vec<_> = agents
        .iter_mut()
        .map(|agent| {
            (
                agent.stdin.take().unwrap(),
                BufReader::new(agent.stdout.take().unwrap()),
            )
        })
        .collect();
    let send = |way: &mut (_, BufReader<_>), line: String| {
        let (to, from): (&mut std::process::ChildStdin, &mut BufReader<std::process::ChildStdout>) =
            (&mut way.0, &mut way.1);
        writeln!(to, "{line}").unwrap();
        let mut heard = String::new();
        from.read_line(&mut heard).unwrap();
        assert!(heard.contains(r#""isError":false"#), "{heard}");
    };
    for (agent, way) in ways.iter_mut().enumerate() {
        send(way, capture(agent, 0));
    }
    let all = RATE * seconds;
    let begun = Instant::now();
    let mut waits: Vec<Duration> = thread::scope(|scope| {
        let working: Vec<_> = ways
            .iter_mut()
            .enumerate()
            .map(|(agent, way)| {
                let (send, capture) = (&send, &capture);
                scope.spawn(move || {
                    let mut waits = vec![];
                    for at in (agent..all).step_by(AGENTS) {
                        let due = Duration::from_secs_f64(at as f64 / RATE as f64);
                        sleep(due.saturating_sub(begun.elapsed()));
                        send(way, capture(agent, at + 1));
                        waits.push(begun.elapsed().saturating_sub(due));
                    }
                    waits
                })
            })
            .collect();
        working.into_iter().flat_map(|one| one.join().unwrap()).collect()
    });
    let took = begun.elapsed();
    waits.sort_unstable();
    drop(ways);
    for mut agent in agents {
        agent.wait().unwrap();
    }
    assert_eq!(waits.len(), all);
    let shown = |at: usize| waits[at].as_secs_f64() * 1000.0;
    println!(
        "{all} captures of {AGENTS} processes at {RATE} a second, confirmed in {:.2} s; p50 {:.1} ms, p99 {:.1} ms, most {:.1} ms",
        took.as_secs_f64(),
        shown(all / 2),
        shown(all * 99 / 100),
        shown(all - 1)
    );
    assert!(took <= Duration::from_secs(seconds as u64 + 1), "R4");
}

/// Checks the whole store, while someone else captures and asks (copy#R727, R728).
fn check(folder: &Path) {
    let names = kept(folder);
    let (me, things) = (names["fixed"][1], &names["things"]);
    let mut store = Sqlite::open(&file(folder)).unwrap();
    let checking = Sqlite::open(&file(folder)).unwrap();
    let begun = Instant::now();
    let checker = thread::spawn(move || {
        let checked = checking.at_one_moment(|store| store.check()).unwrap().unwrap();
        (checked, begun.elapsed())
    });
    let mut waits = vec![];
    while !checker.is_finished() {
        let thing = things[waits.len() % things.len()];
        let asked = Instant::now();
        let capture = Capture {
            datums: vec![NewDatum::saying("during a check")],
            by: Some(me.into()),
            view: Some(names["fixed"][0]),
            ..Default::default()
        };
        store.capture(&capture, START + 1_000_000_000_000_000).unwrap();
        store.find(thing).unwrap();
        waits.push(asked.elapsed());
        sleep(Duration::from_millis(5));
    }
    let (checked, took) = checker.join().unwrap();
    waits.sort_unstable();
    println!(
        "checked {} datums in {:.1} s: {:?}; meanwhile {} captures, the slowest took {:.1} ms",
        checked.datums,
        took.as_secs_f64(),
        checked.problems,
        waits.len(),
        waits.last().unwrap().as_secs_f64() * 1000.0
    );
    assert!(checked.is_whole());
}

/// A new store with one view, `work`, and what loads it.
fn started(folder: &Path) -> (Loader, Id) {
    let mut store = Sqlite::open(&file(folder)).unwrap();
    let me = Who::Named("me".into());
    let view = NewView {
        name: "work".into(),
        by: Some(me.clone()),
        include: vec![me],
        ..Default::default()
    };
    let view = store.capture(&view.capture(&store).unwrap(), START).unwrap();
    let next = minted(store.last().unwrap().unwrap().id.later(1));
    let loader = Loader {
        next,
        waiting_from: next,
        store,
        dice: Dice(7),
        waiting: vec![],
        me: view.recording.by,
        view: Some(view.ids()[0]),
        agents: vec![],
    };
    (loader, view.ids()[0])
}

/// A thing that many others link to, in a store of things with a name and an alias, as `datum add` records them. It
/// loads the store when there is none.
fn linked(folder: &Path, count: usize) {
    const LINKS: usize = 100_000;
    fs::create_dir_all(folder).unwrap();
    if !file(folder).exists() {
        let (mut loader, view) = started(folder);
        let name = |name: String| NewDatum::fact(Ref::New(0), v::NAME).with(name.as_str());
        let friend = loader.named("friend", 1)[0];
        let ben = loader.put(vec![NewDatum::new(), name("Ben".into())]);
        for at in 0..LINKS {
            let link = NewDatum::fact(Ref::New(0), friend).link(v::VALUE, ben);
            loader.put(vec![NewDatum::new(), name(format!("Linking {at}")), link]);
        }
        while loader.next < count as u64 {
            let at = loader.next;
            let alias = NewDatum::new().link(v::ALIAS, Ref::New(2)).link(v::OF, Ref::New(0));
            let text = NewDatum::saying(format!("a{at}").as_str());
            loader.put(vec![NewDatum::new(), name(format!("Thing {at}")), text, alias]);
        }
        loader.flush();
        keep(folder, &HashMap::from([("linked".into(), vec![view, ben, friend])]));
    }
    let [view, ben, _] = kept(folder)["linked"][..] else {
        panic!("the names are not whole")
    };
    let store = Sqlite::open(&file(folder)).unwrap();
    let settings = Settings::of(view, START);
    for _ in 0..5 {
        let started = Instant::now();
        let count = reading(&store, &settings)
            .count(v::VALUE, ben, None, 100_000)
            .unwrap()
            .0;
        println!("counted {count} in {:.0} ms", started.elapsed().as_secs_f64() * 1000.0);
    }
    let started = Instant::now();
    let all = reading(&store, &settings)
        .connecting(&[(Some(v::VALUE), ben)], false)
        .unwrap();
    println!(
        "looked at each of {} in {:.0} ms",
        all[0].matches.len(),
        started.elapsed().as_secs_f64() * 1000.0
    );
}

/// ask#R1072 and reach#R1084: a search is answered within 100 ms. 100,000 things have one job, a city of 1,000, and a
/// note that all hold one word. Every hundredth has a summary. Half of these are stale, and of a
/// quarter DNA cannot tell.
fn search(folder: &Path, count: usize, program: Option<&str>) {
    const THINGS: usize = 100_000;
    fs::create_dir_all(folder).unwrap();
    if !file(folder).exists() {
        let (mut loader, view) = started(folder);
        let [job, city, note, summary, size] = ["job", "city", "note", "summary", "size"].map(|name| {
            let text = NewDatum::saying(format!("field:{name}").as_str());
            let alias = NewDatum::new().link(v::ALIAS, Ref::New(1)).link(v::OF, Ref::New(0));
            loader.put(vec![NewDatum::saying(name), text, alias])
        });
        let fact = |field: Id, says: &str| NewDatum::fact(Ref::New(0), field).with(says);
        let hub = loader.put(vec![NewDatum::new(), fact(v::NAME, "Hub")]);
        for at in 0..THINGS {
            let rare = if at == THINGS / 2 { " zebra" } else { "" };
            let thing = loader.put(vec![
                NewDatum::new(),
                fact(v::NAME, &format!("Person {at}")),
                fact(job, "nurse"),
                fact(city, &format!("city{}", at % 1000)),
                fact(note, &format!("Works in ward {at} with others{rare}")),
            ]);
            if at % 100 == 0 {
                let mut text = NewDatum::fact(thing, summary).with("A short summary");
                if at % 400 == 100 {
                    let ended = loader.put(vec![NewDatum::fact(thing, size).with("small")]);
                    loader.put(vec![NewDatum::new().link(v::REMOVES, ended)]);
                    text = text.link(v::DERIVED_FROM, ended);
                }
                loader.put(vec![text.link(v::DERIVED_FROM, thing).link(v::DERIVED_FROM, hub)]);
            }
            if at % 200 == 0 {
                loader.put(vec![NewDatum::fact(thing, size).with(at as i64)]);
            }
        }
        while loader.next < count as u64 {
            let at = loader.next;
            loader.put(vec![NewDatum::new(), fact(v::NAME, &format!("Thing {at}"))]);
        }
        loader.flush();
        keep(folder, &HashMap::from([("search".into(), vec![view, job, city, hub])]));
    }
    let store = Sqlite::open(&file(folder)).unwrap();
    let mark = store.marks().unwrap()[0].1.clone();
    let whole: Vec<String> = kept(folder)["search"].iter().map(|id| format!("{mark}/{id}")).collect();
    let [view, job, city, hub] = &whole[..] else {
        panic!("the names are not whole")
    };
    let questions = [
        ("a common word", r#""words": "ward""#.to_owned(), vec!["ward"]),
        ("the beginning of many words", r#""words": "w""#.into(), vec!["w"]),
        ("a rare word", r#""words": "zebra""#.into(), vec!["zebra"]),
        (
            "a common fact",
            format!(r#""facts": [{{"field": "{job}", "content": "nurse"}}]"#),
            vec!["job=nurse"],
        ),
        (
            "a common word and a common fact",
            format!(r#""words": "ward", "facts": [{{"field": "{job}", "content": "nurse"}}]"#),
            vec!["ward", "job=nurse"],
        ),
        (
            "two common words",
            r#""words": "ward others""#.into(),
            vec!["ward", "others"],
        ),
        (
            "a common fact and a rarer one",
            format!(
                r#""facts": [{{"field": "{job}", "content": "nurse"}}, {{"field": "{city}", "content": "city7"}}]"#
            ),
            vec!["job=nurse", "city=city7"],
        ),
        // Nothing fits both, and too many may fit each.
        (
            "two common ones that share nothing",
            format!(r#""words": "thing", "facts": [{{"field": "{job}", "content": "nurse"}}]"#),
            vec!["thing", "job=nurse"],
        ),
        ("a number", r#""words": "50200""#.into(), vec!["50200"]),
        ("stale", r#""stale": true"#.into(), vec!["--stale"]),
        (
            "derived from what 1,000 rest on",
            format!(r#""derived_from": ["{hub}"]"#),
            vec!["--derived-from", "Hub"],
        ),
        (
            "derived from it, and stale",
            format!(r#""derived_from": ["{hub}"], "stale": true"#),
            vec!["--derived-from", "Hub", "--stale"],
        ),
        (
            "a common word, with history",
            r#""words": "ward", "history_too": true"#.into(),
            vec!["ward", "--history"],
        ),
    ];
    for (label, asked, _) in &questions {
        let text = format!(r#"{{"do": "search", {asked}, "asked": {{"view": "{view}"}}}}"#);
        let request: api::Request = serde_json::from_str(&text).unwrap();
        let mut found = String::new();
        let took = (0..100).map(|_| {
            let begun = Instant::now();
            let answer = serde_json::to_value(
                store
                    .at_one_moment(|store| api::read(store, &request, START))
                    .unwrap()
                    .unwrap(),
            )
            .unwrap();
            let one = &answer["answers"][0];
            found = format!("{}, all: {}", one["count"], one["counted_all"]);
            begun.elapsed()
        });
        told(label, took.collect(), &found);
    }
    drop(store);
    let Some(program) = program else { return };
    println!("as commands:");
    for (label, _, typed) in &questions {
        let took = (0..100).map(|_| {
            let begun = Instant::now();
            let done = Command::new(program)
                .args(["datum", "search"])
                .args(typed)
                .env("DNA_STORE", file(folder))
                .env_remove("DNA_VIEW")
                .output()
                .unwrap();
            assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stdout));
            begun.elapsed()
        });
        told(label, took.collect(), "");
    }
    let mut stop = Command::new(program);
    drop(stop.args(["service", "stop"]).env("DNA_STORE", file(folder)).output());
}

/// Lists the fields of a store with many, each with many facts (ask#R1331), and asks who recorded something (ask#R1330).
fn fields(folder: &Path, count: usize, facts: usize) {
    fs::create_dir_all(folder).unwrap();
    if !file(folder).exists() {
        let (mut loader, view) = started(folder);
        let all: Vec<Id> = (0..count)
            .map(|at| {
                let text = NewDatum::saying(format!("field:f{at}").as_str());
                let alias = NewDatum::new().link(v::ALIAS, Ref::New(1)).link(v::OF, Ref::New(0));
                let what = NewDatum::fact(Ref::New(0), v::DESCRIPTION).with("What it is for, in one sentence");
                loader.put(vec![NewDatum::saying(format!("f{at}").as_str()), text, alias, what])
            })
            .collect();
        for at in 0..facts {
            for part in all.chunks(20) {
                let mut thing = vec![
                    NewDatum::new(),
                    NewDatum::fact(Ref::New(0), v::NAME).with(format!("Thing {at}").as_str()),
                ];
                thing.extend(
                    part.iter()
                        .map(|field| NewDatum::fact(Ref::New(0), *field).with(at as i64)),
                );
                loader.put(thing);
            }
        }
        loader.flush();
        keep(folder, &HashMap::from([("fields".into(), vec![view, all[0]])]));
    }
    let store = Sqlite::open(&file(folder)).unwrap();
    println!("{} datums", minted(store.last().unwrap().unwrap().id));
    let mark = store.marks().unwrap()[0].1.clone();
    let whole: Vec<String> = kept(folder)["fields"].iter().map(|id| format!("{mark}/{id}")).collect();
    let [view, field] = &whole[..] else {
        panic!("the names are not whole")
    };
    let by = store.last().unwrap().unwrap().by;
    let by = format!("{mark}/{}", minted(by));
    let questions = [
        (
            "30 of the view",
            format!(r#""do": "fields", "most": 30, "asked": {{"view": "{view}"}}"#),
            100,
        ),
        (
            "100 of the view",
            format!(r#""do": "fields", "asked": {{"view": "{view}"}}"#),
            20,
        ),
        (
            "30 of the store",
            r#""do": "fields", "most": 30, "asked": {"all": true}"#.into(),
            20,
        ),
        (
            "1,000 of the view",
            format!(r#""do": "fields", "most": 1000, "asked": {{"view": "{view}"}}"#),
            3,
        ),
        (
            "one field",
            format!(r#""do": "fields", "field": "{field}", "asked": {{"view": "{view}"}}"#),
            20,
        ),
        (
            "what somebody recorded",
            format!(
                r#""do": "search", "facts": [{{"field": "dna:by", "value": "{by}"}}], "asked": {{"view": "{view}"}}"#
            ),
            100,
        ),
    ];
    // In 99 of every 100 (ask#R1072). All are told before it stops for one that takes longer.
    let limits = HashMap::from([("30 of the view", 500), ("what somebody recorded", 250)]);
    let mut too_slow = vec![];
    for (label, asked, times) in questions.iter().rev() {
        let request: api::Request = serde_json::from_str(&format!("{{{asked}}}")).unwrap();
        let mut found = String::new();
        let took = (0..*times).map(|_| {
            let begun = Instant::now();
            let answer = store.at_one_moment(|store| api::read(store, &request, START)).unwrap();
            let answer = serde_json::to_value(answer.unwrap()).unwrap();
            let took = begun.elapsed();
            found = match answer["answers"][0].is_null() {
                true => format!("count: {}", answer["count"]),
                false => format!(
                    "{}, all: {}",
                    answer["answers"][0]["count"], answer["answers"][0]["counted_all"]
                ),
            };
            took
        });
        let took: Vec<Duration> = took.collect();
        println!("first {:?}", took[0]);
        let slowest = told(label, took, &found);
        if limits.get(label).is_some_and(|limit| slowest > f64::from(*limit)) {
            too_slow.push(format!("{label}: {slowest:.1} ms"));
        }
    }
    assert!(too_slow.is_empty(), "R1072: {too_slow:?}");
}

/// Removes many things of the store that `search` made: the newest, or as many evenly spread.
fn remove(folder: &Path, how: &str, count: usize) {
    let mut store = Sqlite::open(&file(folder)).unwrap();
    let last = store.last().unwrap().unwrap();
    let (last, by) = (last.id, last.by);
    let is_thing = |id: &Id| {
        let datum = store.find(*id).unwrap();
        datum.is_some_and(|datum| datum.links.is_empty() && datum.content().is_none())
    };
    let ids = (1..=minted(last)).map(|number| Id::minted(number).unwrap());
    let mut things: Vec<Id> = ids.filter(is_thing).collect();
    let all = things.len();
    if how == "newest" {
        things = things.split_off(all - count);
    } else {
        things = things.into_iter().step_by(all / count).take(count).collect();
    }
    for part in things.chunks(10_000) {
        let one = |thing: &Id| Capture {
            datums: vec![NewDatum::new()
                .link(v::REMOVES, *thing)
                .link(v::STARTS_AT, Ref::Recording)],
            by: Some(by.into()),
            ..Default::default()
        };
        let removals: Vec<Capture> = part.iter().map(one).collect();
        assert!(store.capture_all(&removals, START).iter().all(Result::is_ok));
    }
    println!("removed {} of {all} things, {how}", things.len());
}

/// Asks the services of two builds the same over one store, a command each, as a person types it.
/// Takes back what one person recorded in a view: a third are things of their own, a third the names of these, and a third
/// changes of what another person said.
fn person(folder: &Path, count: usize) {
    fs::create_dir_all(folder).unwrap();
    let is_new = !file(folder).exists();
    let mut store = Sqlite::open(&file(folder)).unwrap();
    let now = std::cell::Cell::new(START);
    let ask = |store: &mut Sqlite, request: serde_json::Value| {
        now.set(now.get() + 1);
        let request: api::Request = serde_json::from_value(request).unwrap();
        serde_json::to_value(api::run(store, &request, now.get()).unwrap()).unwrap()
    };
    if is_new {
        let made = ask(
            &mut store,
            serde_json::json!({ "do": "new-view", "name": "general", "by": "Ada" }),
        );
        let ada = made["by"].clone();
        ask(
            &mut store,
            serde_json::json!({ "do": "new-view", "name": "mission", "by": ada }),
        );
        let capture = |store: &mut Sqlite, by: &serde_json::Value, datums: Vec<serde_json::Value>| {
            let request = serde_json::json!({ "do": "capture", "by": by, "view": "mission", "datums": datums });
            ask(store, request)["ids"].as_array().unwrap().clone()
        };
        let bot = capture(&mut store, &ada, vec![serde_json::json!({ "content": "Bot" })]).remove(0);
        let mut left = count;
        while left > 0 {
            let some = left.min(900) / 3;
            let mut datums = vec![];
            for at in 0..some {
                datums.push(serde_json::json!({ "key": format!("t{at}") }));
                let connects = serde_json::json!({ "subject": format!("#t{at}"), "field": "dna:name" });
                datums.push(serde_json::json!({ "key": format!("n{at}"), "content": "Milk", "connects": connects }));
            }
            let hers = if some > 0 {
                capture(&mut store, &ada, datums.clone())
            } else {
                vec![]
            };
            for pair in hers.chunks(2) {
                let connects = serde_json::json!({ "subject": pair[0], "field": "dna:name", "replaces": pair[1] });
                datums.push(serde_json::json!({ "content": "Oat milk", "connects": connects }));
            }
            let missing = left.min(900) - datums.len();
            datums.extend((0..missing).map(|at| serde_json::json!({ "content": format!("note {at}") })));
            left -= datums.len();
            capture(&mut store, &bot, datums);
        }
        let id = |text: &serde_json::Value| {
            let number = text.as_str().unwrap().rsplit('/').next().unwrap().parse().unwrap();
            Id::minted(number).unwrap()
        };
        keep(folder, &HashMap::from([("person".into(), vec![id(&ada), id(&bot)])]));
    }
    println!("{} datums", minted(store.last().unwrap().unwrap().id));
    now.set(store.last().unwrap().unwrap().at);
    let mark = store.marks().unwrap()[0].1.clone();
    let [ada, bot] = [0, 1].map(|at| format!("{mark}/{}", kept(folder)["person"][at]));
    let most = || {
        let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
        status
            .lines()
            .find(|line| line.starts_with("VmHWM"))
            .unwrap_or_default()
            .to_owned()
    };
    let mut measured = |label: &str, request: serde_json::Value| {
        let begun = Instant::now();
        let answer = ask(&mut store, request);
        let parts = [
            "counts",
            "goes_count",
            "more",
            "changes_count",
            "stays_count",
            "brought_back_count",
        ];
        let parts: Vec<String> = parts.iter().map(|part| format!("{part} {}", answer[*part])).collect();
        println!("{label}: {:?}, {}, {}", begun.elapsed(), most(), parts.join(", "));
        answer
    };
    let request = |only_tell: bool| serde_json::json!({ "do": "remove", "recorded_by": bot, "view": "mission", "by": ada, "only_tell": only_tell });
    measured("told", request(true));
    let done = measured("done", request(false));
    measured("told again", request(true));
    measured(
        "undone",
        serde_json::json!({ "do": "remove", "datum": done["removal"], "by": ada, "view": "mission" }),
    );
    measured("told after", request(true));
}

fn compare(folder: &Path, programs: [&str; 2]) {
    let store = Sqlite::open(&file(folder)).unwrap();
    let mark = store.marks().unwrap()[0].1.clone();
    let hub = format!("{mark}/{}", kept(folder)["search"][3]);
    drop(store);
    let questions: [&[&str]; 9] = [
        &["datum"],
        &["datum", "show", &hub],
        &["datum", "show", "Person 70001"],
        &["datum", "search", "ward"],
        &["datum", "search", "zebra"],
        &["datum", "search", "thing"],
        &["datum", "search", "job=nurse"],
        &["datum", "search", "--stale"],
        &["datum", "search", "ward", "--history"],
    ];
    let mut took: Vec<[Vec<Duration>; 2]> = questions.iter().map(|_| [vec![], vec![]]).collect();
    for _ in 0..3 {
        for (which, program) in programs.iter().enumerate() {
            // One service at a time holds the store.
            let run = |typed: &[&str]| {
                let mut command = Command::new(program);
                let command = command.args(typed).env("DNA_STORE", file(folder));
                command.env_remove("DNA_VIEW").output().unwrap()
            };
            for (typed, took) in questions.iter().zip(&mut took) {
                for at in 0..25 {
                    let begun = Instant::now();
                    run(typed);
                    if at > 4 {
                        took[which].push(begun.elapsed());
                    }
                }
            }
            run(&["service", "stop"]);
        }
    }
    for (typed, took) in questions.iter().zip(took) {
        for (which, took) in ["one", "other"].iter().zip(took) {
            told(&format!("{} [{which}]", typed.join(" ")), took, "");
        }
    }
}

/// Gives how many milliseconds 99 of every 100 took at most.
fn told(label: &str, mut took: Vec<Duration>, found: &str) -> f64 {
    took.sort();
    let at = |part: usize| took[(took.len() * part / 100).min(took.len() - 1)].as_secs_f64() * 1000.0;
    println!("{label:34} p50 {:7.1} ms  p99 {:7.1} ms  {found}", at(50), at(98));
    at(98)
}
