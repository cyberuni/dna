//! Measures how long it takes to tell what is in a view (decisions#D165, D190), in a store of some 940,000 datums. It asks what
//! `ask::within` finds, and no command does yet. It only runs by hand:
//!
//! ```text
//! cargo bench --bench views -- load <folder>
//! cargo bench --bench views -- ask <folder> [rounds]
//! cargo bench --bench views -- capture <folder> [captures]
//! cargo bench --bench views -- adopt <folder>
//! cargo bench --bench views -- adopted <folder> [rounds]
//! ```
//!
//! `adopt` takes a store of any DNA before the views and gives each of its recordings a view: half are in one view, and the
//! others are spread over a hundred. It changes the store in that folder, so give it a copy. `adopted` asks of such a store.
//!
//! `main` has 93,000 things. A thousand channels have entries about 100 of them each. Other views include 5 channels through 4
//! levels, 100 channels, all of them, and a list of 10,000 things. One status in thirty was corrected or removed. Beside these
//! there are the hard cases: a thing with thousands of entries that no longer hold, one that is known in every channel, and views
//! that share one list.

use dna::{
    ask::{
        inside::{brought_by, replaced_in, rests, Keys, Looked, Said},
        *,
    },
    capture::*,
    datum::{vocabulary as v, *},
    sqlite::{read_ahead, Sqlite},
    store::Store,
};
use rusqlite::{params, Connection};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    time::Instant,
};

const START: i64 = 1_700_000_000_000_000;
const THINGS: usize = 93_000;
const CHANNELS: usize = 1000;
/// Things of each channel.
const OF_CHANNEL: usize = 100;
/// Lists that are asked for, and the members of each.
const LISTS: usize = 1000;
const MEMBERS: usize = 60;
const LONG_LIST: usize = 10_000;
/// Entries about one thing.
const WORN: usize = 5000;
const BATCH: usize = 200_000;
/// The role in which a view takes something out here. DNA has no word for that yet, so it is one that no view uses.
const TAKES_OUT: Id = v::PART;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|arg| arg != "--bench").collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |at: usize, or: usize| args.get(at).map_or(or, |arg| arg.parse().expect("a number"));
    match args[..] {
        ["load", folder] => load(Path::new(folder)),
        ["ask", folder, ..] => ask(Path::new(folder), number(2, 200)),
        ["capture", folder, ..] => capture(Path::new(folder), number(2, 300)),
        ["adopt", folder] => adopt(Path::new(folder)),
        ["adopted", folder, ..] => adopted(Path::new(folder), number(2, 200)),
        _ => eprintln!("load | ask | capture | adopt | adopted <folder> [rounds]"),
    }
}

/// Repeats exactly, so two forms of the store can be compared.
struct Dice(u64);

impl Dice {
    fn below(&mut self, count: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % count as u64) as usize
    }
}

fn file(folder: &Path) -> PathBuf {
    folder.join("dna.db")
}

/// What the questions name. Kept beside the store, one list to a line.
type Names = HashMap<String, Vec<Id>>;

fn keep(folder: &Path, names: &[(&str, Vec<Id>)]) {
    let line = |(name, ids): &(&str, Vec<Id>)| {
        let ids: Vec<String> = ids.iter().map(Id::to_string).collect();
        format!("{name} {}\n", ids.join(" "))
    };
    fs::write(folder.join("names.txt"), names.iter().map(line).collect::<String>()).unwrap();
}

fn kept(folder: &Path) -> Names {
    let text = fs::read_to_string(folder.join("names.txt")).expect("load a store first");
    let line = |line: &str| {
        let mut words = line.split(' ');
        let name = words.next().unwrap().to_owned();
        (name, words.map(|id| Id::minted(id.parse().unwrap()).unwrap()).collect())
    };
    text.lines().map(line).collect()
}

/// Captures in large batches. It knows which identity each datum will get, so a batch can name its own datums.
struct Loader {
    store: Sqlite,
    next: Id,
    waiting: Vec<Capture>,
    count: usize,
    me: Id,
}

impl Loader {
    fn put(&mut self, view: Id, datums: Vec<NewDatum>) -> Id {
        let first = self.next;
        self.next = first.later(datums.len() + 1);
        self.count += datums.len() + 1;
        self.waiting.push(Capture {
            datums,
            by: Some(self.me.into()),
            view: Some(view),
            ..Capture::default()
        });
        if self.count >= BATCH {
            self.flush();
        }
        first
    }

    fn flush(&mut self) {
        if self.waiting.is_empty() {
            return;
        }
        let captures = std::mem::take(&mut self.waiting);
        let written = self.store.capture_all(&captures, START);
        let last = written.last().unwrap().as_ref().expect("a capture");
        assert!(written.iter().all(Result::is_ok));
        assert_eq!(last.recording.id.later(1), self.next);
        self.count = 0;
    }

    fn named(&mut self, view: Id, name: &str) -> Id {
        self.put(view, vec![NewDatum::saying(name)])
    }

    /// A view that includes these. It is written at once, because a capture that names a view needs it to be there.
    fn view(&mut self, within: Id, includes: &[Id]) -> Id {
        let mut datums = vec![
            NewDatum::default(),
            NewDatum::default().link(v::TYPED, Ref::New(0)).link(v::TYPE, v::VIEW),
        ];
        let includes = [&[self.me], includes].concat();
        datums.extend(
            includes
                .iter()
                .map(|what| NewDatum::default().link(v::VIEW, Ref::New(0)).link(v::INCLUDES, *what)),
        );
        let view = self.put(within, datums);
        self.flush();
        view
    }

    fn fill(&mut self, list: Id, view: Id, members: &[Id]) {
        for members in members.chunks(20) {
            let on = |member: &Id| NewDatum::default().link(v::SET, list).link(v::MEMBER, *member);
            self.put(view, members.iter().map(on).collect());
        }
    }
}

fn load(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    assert!(!file(folder).exists(), "there is a store already");
    let began = Instant::now();
    let mut store = Sqlite::open(&file(folder)).unwrap();
    let me = Who::Named("me".into());
    let first = NewView {
        name: "main".into(),
        by: Some(me.clone()),
        include: vec![me],
        ..Default::default()
    };
    let recording = store.capture(&first.capture(&store).unwrap(), START).unwrap().recording;
    let (me, main) = (recording.by, recording.view.unwrap());
    let mut loader = Loader {
        next: recording.id.later(1),
        store,
        waiting: vec![],
        count: 0,
        me,
    };
    let mut dice = Dice(7);
    let fields: Vec<Id> = ["status", "owner", "note", "priority", "said"]
        .iter()
        .map(|name| loader.named(main, name))
        .collect();
    let owners: Vec<Id> = (0..50).map(|at| loader.named(main, &format!("owner {at}"))).collect();

    let mut things = vec![];
    let mut statuses = vec![];
    for at in 0..THINGS {
        let status = if dice.below(4) == 0 { "open" } else { "done" };
        let fact = |field: usize| NewDatum::fact(Ref::New(0), fields[field]);
        let thing = loader.put(
            main,
            vec![
                NewDatum::saying(format!("thing {at}").as_str()),
                fact(0).with(status),
                fact(1).link(v::VALUE, owners[dice.below(50)]),
                fact(2).with(format!("the note of {at}").as_str()),
                fact(3).with(dice.below(5) as i64),
            ],
        );
        things.push(thing);
        statuses.push(thing.later(1));
        // One that was recorded a while ago is corrected or removed.
        if at % 30 == 29 {
            let old = dice.below(at);
            let (thing, status) = (things[old], std::mem::replace(&mut statuses[old], Id::BEFORE_MINTED));
            if status != Id::BEFORE_MINTED {
                let after = match dice.below(2) {
                    0 => NewDatum::fact(thing, fields[0]).with("late").link(v::REPLACES, status),
                    _ => NewDatum::default().link(v::REMOVES, status),
                };
                loader.put(main, vec![after]);
            }
        }
    }
    loader.flush();

    let channels: Vec<Id> = (0..CHANNELS).map(|_| loader.view(main, &[])).collect();
    let long_list = loader.named(main, "a long list");
    // Two channels at the lowest level, and one more at each other one.
    let mut deep = loader.view(main, &channels[..2]);
    for channel in &channels[2..5] {
        deep = loader.view(main, &[deep, *channel]);
    }
    let hundred = loader.view(main, &channels[100..200]);
    let thousand = loader.view(main, &channels);
    // The same hundred, without one of them, and without some things that others of them have.
    let less = loader.view(main, &[hundred]);
    let out = [&[channels[100]], &things[..20]].concat();
    let out = out
        .iter()
        .map(|what| NewDatum::default().link(v::VIEW, less).link(TAKES_OUT, *what));
    loader.put(main, out.collect());
    let with_list = loader.view(main, &[long_list]);
    let sharing: Vec<Id> = (0..100).map(|_| loader.view(main, &[long_list])).collect();
    let shared = loader.view(main, &sharing);

    let known = loader.named(main, "known everywhere");
    let mut halfway = known;
    for round in 0..5 {
        if round == 2 {
            halfway = loader.named(main, "halfway");
        }
        for channel in &channels {
            let mut facts = vec![];
            for _ in 0..OF_CHANNEL / 5 {
                let thing = things[dice.below(THINGS)];
                let status = if dice.below(4) == 0 { "open" } else { "done" };
                facts.push(NewDatum::fact(thing, fields[4]).with("something about it"));
                facts.push(NewDatum::fact(thing, fields[0]).with(status));
            }
            if round == 0 {
                facts.push(NewDatum::fact(known, fields[4]).with("known here"));
            }
            loader.put(*channel, facts);
        }
    }
    let lists: Vec<Id> = (0..LISTS)
        .map(|at| {
            let members: Vec<Id> = (0..MEMBERS).map(|_| things[dice.below(THINGS)]).collect();
            let list = loader.named(channels[at % CHANNELS], "a list");
            loader.fill(list, channels[at % CHANNELS], &members);
            list
        })
        .collect();
    // Things that nothing else brings in where the list is included.
    let long: Vec<Id> = (0..LONG_LIST).map(|_| things[dice.below(THINGS)]).collect();
    loader.fill(long_list, main, &long);

    // One thing each, with an entry that holds and then thousands that no longer do, or none that does.
    let worn_view = loader.view(main, &[]);
    let mut worn = vec![];
    for (how, first_holds) in [(0, true), (1, true), (2, true), (1, false)] {
        let thing = loader.named(main, "worn");
        let said = |at: usize| NewDatum::fact(thing, fields[4]).with(at as i64);
        if first_holds {
            loader.put(worn_view, vec![said(0)]);
        }
        let mut entries = vec![];
        for at in 1..=WORN {
            let mut fact = said(at);
            if let (0, Some(last)) = (how, entries.last()) {
                fact = fact.link(v::REPLACES, *last);
            }
            entries.push(loader.put(worn_view, vec![fact]));
        }
        match how {
            // Each was taken back by itself.
            1 => {
                for entry in &entries {
                    loader.put(main, vec![NewDatum::default().link(v::WITHDRAWS, *entry)]);
                }
            }
            // One removal took them all.
            2 => {
                let removal = entries
                    .iter()
                    .fold(NewDatum::default(), |all, one| all.link(v::REMOVES, *one));
                loader.put(main, vec![removal]);
            }
            _ => {}
        }
        worn.push(thing);
    }
    // A view whose newest things were all removed at once.
    let emptied = loader.view(main, &[]);
    let here: Vec<Id> = (0..40).map(|_| loader.named(emptied, "still here")).collect();
    let gone: Vec<Id> = (0..20_000).map(|_| loader.named(emptied, "gone")).collect();
    let removal = gone
        .iter()
        .fold(NewDatum::default(), |all, one| all.link(v::REMOVES, *one));
    loader.put(emptied, vec![removal]);
    loader.flush();

    println!(
        "{} datums, loaded in {:.1} s",
        loader.next.to_string(),
        began.elapsed().as_secs_f64()
    );
    let names = [
        ("main", vec![main]),
        ("fields", fields),
        ("things", things),
        ("channels", channels),
        ("lists", lists),
        ("deep", vec![deep]),
        ("hundred", vec![hundred]),
        ("less", vec![less]),
        ("thousand", vec![thousand]),
        ("with_list", vec![with_list]),
        ("shared", vec![shared]),
        ("worn_view", vec![worn_view]),
        ("worn", worn),
        ("known", vec![known]),
        ("halfway", vec![halfway]),
        ("emptied", vec![emptied]),
        ("here", here),
    ];
    keep(folder, &names);
    drop(loader);
    sizes(folder);
}

fn sizes(folder: &Path) {
    let file = Connection::open(file(folder)).unwrap();
    let sql = "select name, sum(pgsize) from dbstat group by name order by 2 desc";
    let mut find = file.prepare(sql).unwrap();
    let found = find.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)));
    let found: Vec<(String, i64)> = found.unwrap().collect::<Result<_, _>>().unwrap();
    let all: i64 = found.iter().map(|(_, size)| size).sum();
    println!("{:.1} MB in all", all as f64 / 1e6);
    for (name, size) in found {
        if ["brought", "brought_other", "attached", "datum"].contains(&&*name) {
            println!("{name:>16} {:>7.1} MB", size as f64 / 1e6);
        }
    }
}

/// How a question looks at the store.
#[derive(Clone, Copy)]
struct Asked {
    recorded_by: Option<RecordedBy>,
    world_time: Option<WorldTime>,
    scope: Option<Id>,
}

fn settings(asked: Asked) -> Settings {
    Settings {
        view: None,
        recorded_by: asked.recorded_by,
        world_time: asked.world_time,
        scopes: vec![asked.scope],
        whose: Whose::Every,
        now: START + 1_000_000_000,
    }
}

fn looked(view: Id) -> Looked {
    Looked {
        view,
        for_history: false,
    }
}

/// Each time in ms: half are below the first number, and 99 of 100 below the second.
fn tell(what: &str, mut times: Vec<f64>, found: usize) {
    times.sort_by(f64::total_cmp);
    let at = |part: f64| times[((times.len() - 1) as f64 * part).round() as usize];
    println!(
        "{what:<44} {:>9.3} / {:>9.3}   {:>9.1} found",
        at(0.5),
        at(0.99),
        found as f64 / times.len() as f64
    );
}

/// Asks the same question of several places, each from the beginning.
fn time(store: &Sqlite, what: &str, rounds: usize, mut ask: impl FnMut(&Sqlite, usize) -> usize) {
    let (mut times, mut found) = (vec![], 0);
    // The first ones compile the questions.
    for round in 0..rounds + 3 {
        let began = Instant::now();
        let count = store.at_one_moment(|store| ask(store, round)).unwrap();
        if round >= 3 {
            times.push(began.elapsed().as_secs_f64() * 1000.0);
            found += count;
        }
    }
    tell(what, times, found);
}

fn load_now() -> String {
    fs::read_to_string("/proc/loadavg")
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn ask(folder: &Path, rounds: usize) {
    let names = kept(folder);
    let one = |name: &str| names[name][0];
    read_ahead(&file(folder)).unwrap();
    let store = Sqlite::open(&file(folder)).unwrap();
    println!("load before: {}", load_now());
    let now = Asked {
        recorded_by: None,
        world_time: None,
        scope: None,
    };
    let things = &names["things"];
    let last = store.last().unwrap().unwrap().id;
    let channels = &names["channels"];
    let views = [
        ("main", names["main"].clone()),
        ("a channel", channels.clone()),
        ("5 channels, 4 levels", names["deep"].clone()),
        ("100 channels", names["hundred"].clone()),
        ("100 channels, 21 taken out", names["less"].clone()),
        ("1,000 channels", names["thousand"].clone()),
        ("a list of 10,000", names["with_list"].clone()),
        ("100 views with that list", names["shared"].clone()),
    ];
    for (name, view) in &views {
        let rounds = if *name == "1,000 channels" {
            rounds.min(40)
        } else {
            rounds
        };
        let view = |round: usize| view[(round * 37) % view.len()];
        questions(&store, name, &view, now, &names, rounds);
    }
    let hundred = one("hundred");
    println!("\nin 100 channels, of another moment");
    let moments = [
        (
            "an earlier point",
            Asked {
                recorded_by: Some(RecordedBy::Datum(one("halfway"))),
                ..now
            },
        ),
        (
            "an earlier date",
            Asked {
                world_time: Some(WorldTime::Time(START - 1_000_000)),
                ..now
            },
        ),
        (
            "a scope",
            Asked {
                scope: Some(things[0]),
                ..now
            },
        ),
    ];
    for (name, asked) in moments {
        questions(&store, name, &|_| hundred, asked, &names, rounds);
    }

    println!("\nhard cases, each a question of its own");
    let is_in = |store: &Sqlite, view: Id, thing: Id| {
        let reader = Reader::new(store, &settings(now)).unwrap();
        usize::from(
            reader
                .inside(looked(view), Some(TAKES_OUT))
                .unwrap()
                .is_in(thing)
                .unwrap(),
        )
    };
    let worn = &names["worn"];
    for (at, what) in [
        "corrected 5,000 times",
        "5,000 withdrawn, the first holds",
        "5,000 removed at once, the first holds",
        "5,000 withdrawn, none holds",
    ]
    .iter()
    .enumerate()
    {
        time(&store, what, rounds.min(50), |store, _| {
            is_in(store, one("worn_view"), worn[at])
        });
    }
    for (name, view) in &views {
        let what = format!("known in 1,000 views, in {name}");
        time(&store, &what, rounds.min(50), |store, _| {
            is_in(store, view[0], one("known"))
        });
    }
    time(&store, "newest 30, past 20,000 that are gone", 10, |store, _| {
        let reader = Reader::new(store, &settings(now)).unwrap();
        let inside = reader.inside(looked(one("emptied")), Some(TAKES_OUT)).unwrap();
        inside.newest(None, 30, usize::MAX).unwrap().found.len()
    });
    time(&store, "the same, looking at 10,000", 10, |store, _| {
        let reader = Reader::new(store, &settings(now)).unwrap();
        let inside = reader.inside(looked(one("emptied")), Some(TAKES_OUT)).unwrap();
        inside.newest(None, 30, 10_000).unwrap().found.len()
    });
    println!("{last}, load after: {}", load_now());
}

fn questions(store: &Sqlite, name: &str, view: &dyn Fn(usize) -> Id, asked: Asked, names: &Names, rounds: usize) {
    println!("\n{name}{:>width$}", "p50 / p99 in ms", width = 66 - name.len());
    let (things, lists, status) = (&names["things"], &names["lists"], names["fields"][0]);
    let mut dice = Dice(11);
    let settings = settings(asked);
    // Those that are in the view, so that the answer is not always no.
    let within: Vec<Vec<Id>> = (0..rounds + 3)
        .map(|round| {
            let reader = Reader::new(store, &settings).unwrap();
            let newest = reader
                .inside(looked(view(round)), Some(TAKES_OUT))
                .unwrap()
                .newest(None, 100, 10_000);
            newest.unwrap().found
        })
        .collect();
    time(store, "what the view reaches", rounds, |store, round| {
        let reader = Reader::new(store, &settings).unwrap();
        reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
        1
    });
    time(store, "one thing, and its facts that hold", rounds, |store, round| {
        let thing = within[round][(round * 7) % within[round].len()];
        let reader = Reader::new(store, &settings).unwrap();
        let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
        let mut seen = usize::from(inside.is_in(thing).unwrap());
        for (_, fact) in store.attached(thing, Some(v::SUBJECT)).unwrap().into_iter().take(100) {
            let holds = reader.stands(fact).unwrap() && reader.holds_in_time(fact, None).unwrap();
            seen += usize::from(holds && inside.is_seen(fact).unwrap());
        }
        seen
    });
    let of_lists: Vec<Id> = (0..rounds + 3).map(|_| lists[dice.below(lists.len())]).collect();
    time(store, "60 members of a list", rounds, |store, round| {
        let reader = Reader::new(store, &settings).unwrap();
        let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
        let places = store.placed(of_lists[round], None, Toward::End, MEMBERS).unwrap();
        let mut seen = 0;
        for place in places {
            if reader.stands(place.membership).unwrap() && reader.holds_in_time(place.membership, None).unwrap() {
                seen += inside.members_seen(place.membership).unwrap().len();
            }
        }
        seen
    });
    let some: Vec<Vec<Id>> = (0..rounds + 3)
        .map(|round| {
            // Half of them are in the view, where it has as many.
            let in_it = within[round].iter().copied().step_by(2);
            let mut some: Vec<Id> = in_it.take(50).collect();
            some.resize_with(100, || things[dice.below(things.len())]);
            some
        })
        .collect();
    time(store, "100 things, each asked if it is in", rounds, |store, round| {
        let reader = Reader::new(store, &settings).unwrap();
        let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
        let is_in = |thing: &&Id| inside.is_in(**thing).unwrap();
        some[round].iter().filter(is_in).count()
    });
    time(store, "newest 30", rounds, |store, round| {
        let reader = Reader::new(store, &settings).unwrap();
        let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
        inside.newest(None, 30, usize::MAX).unwrap().found.len()
    });
    for most in [2000, 10_000] {
        time(store, &format!("newest {most}"), rounds.min(20), |store, round| {
            let reader = Reader::new(store, &settings).unwrap();
            let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
            inside.newest(None, most, usize::MAX).unwrap().found.len()
        });
    }
    for looking_at in [2000, 10_000] {
        let what = format!("status=open, looking at {looking_at} things");
        time(store, &what, rounds.min(20), |store, round| {
            let reader = Reader::new(store, &settings).unwrap();
            let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
            let all = inside.newest(None, usize::MAX, looking_at).unwrap().found;
            let mut open = 0;
            for thing in all {
                let named = [(Some(v::SUBJECT), thing), (Some(v::FIELD), status)];
                for fact in store.together(&named).unwrap() {
                    let is_open = store.find(fact).unwrap().unwrap().content() == Some(&"open".into());
                    let holds = is_open && reader.stands(fact).unwrap() && reader.holds_in_time(fact, None).unwrap();
                    open += usize::from(holds && inside.is_seen(fact).unwrap());
                }
            }
            open
        });
    }
}

/// One thing with three facts, each captured alone, in a channel and in no view.
fn capture(folder: &Path, count: usize) {
    let names = kept(folder);
    let mut store = Sqlite::open(&file(folder)).unwrap();
    println!("load before: {}", load_now());
    let me = store.last().unwrap().unwrap().by;
    let fields = &names["fields"];
    for (what, view) in [("in no view", None), ("in a channel", Some(names["channels"][0]))] {
        let mut times = vec![];
        for at in 0..count {
            let fact = |field: usize| NewDatum::fact(Ref::New(0), fields[field]).with("new");
            let capture = Capture {
                datums: vec![NewDatum::saying("a new thing"), fact(0), fact(1), fact(2)],
                by: Some(me.into()),
                view,
                ..Capture::default()
            };
            let began = Instant::now();
            store.capture(&capture, START + at as i64).unwrap();
            times.push(began.elapsed().as_secs_f64() * 1000.0);
        }
        tell(&format!("a thing with three facts, {what}"), times, count);
    }
}

/// Half of the recordings in one view, and the others spread over a hundred.
const SPREAD: usize = 100;

fn adopt(folder: &Path) {
    let began = Instant::now();
    let store = Sqlite::open(&file(folder)).unwrap();
    println!("raised in {:.1} s", began.elapsed().as_secs_f64());
    sizes(folder);
    let last = store.last().unwrap().unwrap();
    let mut loader = Loader {
        next: last.id.later(1),
        store,
        waiting: vec![],
        count: 0,
        me: last.by,
    };
    let me = loader.me;
    // The first one is recorded in itself.
    let first = NewView {
        name: "all that is said".into(),
        by: Some(Who::Held(me)),
        include: vec![Who::Held(me)],
        ..Default::default()
    };
    let made = first.capture(&loader.store).unwrap();
    let recording = loader.store.capture(&made, START).unwrap().recording;
    loader.next = recording.id.later(1);
    let main = recording.view.unwrap();
    let channels: Vec<Id> = (0..SPREAD).map(|_| loader.view(main, &[])).collect();

    let sql = Connection::open(file(folder)).unwrap();
    let ranked = |role: Id, most: usize| -> Vec<Id> {
        let mut find = sql
            .prepare("select target from attached where role = ? group by target order by count(*) desc limit ?")
            .unwrap();
        let role = match role.kind() {
            Kind::Word(word) => -i64::from(word.number()),
            Kind::Minted(number) => number as i64,
        };
        let found = find
            .query_map(params![role, most as i64], |row| row.get::<_, i64>(0))
            .unwrap();
        found
            .filter_map(|id| Id::minted(id.unwrap().try_into().ok()?))
            .collect()
    };
    let (lists, fields) = (ranked(v::SET, 50), ranked(v::FIELD, 5));
    let things = ranked(v::SUBJECT, 20_000);
    let hundred = loader.view(main, &channels);
    let less = loader.view(main, &[hundred]);
    let out = [&channels[..1], &things[1000..1020]].concat();
    let out = out
        .iter()
        .map(|what| NewDatum::default().link(v::VIEW, less).link(TAKES_OUT, *what));
    loader.put(main, out.collect());
    let with_list = loader.view(main, &lists[..1]);
    let with_lists = loader.view(main, &lists[1..]);
    loader.flush();

    let began = Instant::now();
    sql.execute_batch("pragma synchronous = off; pragma journal_mode = wal; pragma cache_size = -400000; begin")
        .unwrap();
    let mut dice = Dice(3);
    let upto = last.id.to_string().parse::<i64>().unwrap();
    let runs: Vec<(i64, i64)> = {
        let mut find = sql
            .prepare("select first, id from recording where id <= ? order by id")
            .unwrap();
        let found = find.query_map([upto], |row| Ok((row.get(0)?, row.get(1)?))).unwrap();
        found.collect::<Result<_, _>>().unwrap()
    };
    let replaced: HashSet<i64> = {
        let mut find = sql
            .prepare("select distinct target from attached where role = ?")
            .unwrap();
        let role = -i64::from(30_u16);
        let found = find.query_map([role], |row| row.get(0)).unwrap();
        found.collect::<Result<_, _>>().unwrap()
    };
    let store = &loader.store;
    let number = |id: Id| id.to_string().parse::<i64>().unwrap();
    let mut said: HashMap<Id, Said> = HashMap::new();
    let mut rows = 0;
    {
        let mut in_view = sql.prepare("update recording set view = ? where id = ?").unwrap();
        let mut keep = sql.prepare("insert into brought values (?, ?, ?, ?)").unwrap();
        let mut way_back = sql
            .prepare("insert or ignore into brought_other values (?, ?)")
            .unwrap();
        for runs in runs.chunks(20_000) {
            let mut known: HashMap<Id, Option<Keys>> = HashMap::new();
            let mut keys_of = |id: Id| {
                if id.is_vocabulary() {
                    return Ok(Some(Keys::None));
                }
                if let Some(keys) = known.get(&id) {
                    return Ok(keys.clone());
                }
                let keys = store.find(id)?.map(|datum| Keys::of(&datum));
                known.insert(id, keys.clone());
                Ok(keys)
            };
            let (mut views, mut entries) = (vec![], vec![]);
            for (first, last) in runs {
                let view = if dice.below(2) == 0 {
                    main
                } else {
                    channels[dice.below(SPREAD)]
                };
                in_view.execute([number(view), *last]).unwrap();
                for id in *first..*last {
                    let id = Id::minted(id as u64).unwrap();
                    let Some(datum) = store.find(id).unwrap() else { continue };
                    if datum.one(v::REPLACES).is_none() && !replaced.contains(&number(id)) {
                        views.push(view);
                        entries.push((id, vec![Keys::of(&datum)]));
                        continue;
                    }
                    let before: Vec<&Said> = replaced_in(&datum.links).filter_map(|old| said.get(&old)).collect();
                    let does = &mut |id| rests(id, &mut keys_of);
                    let says = Said::of(id, &datum.links, Some(view), &before, does).unwrap();
                    for (view, keys) in says.keys() {
                        views.push(view);
                        entries.push((id, keys));
                    }
                    said.insert(id, says);
                }
            }
            let brought = brought_by(&entries, &mut keys_of).unwrap();
            for ((view, (entry, _)), things) in views.iter().zip(&entries).zip(brought) {
                for (thing, only) in things.into_iter().filter(|(thing, _)| !thing.is_vocabulary()) {
                    let row = [number(*view), number(thing), number(*entry), only.into()];
                    rows += keep.execute(row).unwrap();
                    way_back.execute([number(thing), number(*view)]).unwrap();
                }
            }
        }
    }
    sql.execute_batch("commit").unwrap();
    println!(
        "{rows} rows of {} recordings, in {:.1} s",
        runs.len(),
        began.elapsed().as_secs_f64()
    );
    let names = [
        ("main", vec![main]),
        ("fields", fields),
        ("things", things),
        ("channels", channels),
        ("lists", lists),
        ("hundred", vec![hundred]),
        ("less", vec![less]),
        ("with_list", vec![with_list]),
        ("with_lists", vec![with_lists]),
    ];
    keep(folder, &names);
    sizes(folder);
}

fn adopted(folder: &Path, rounds: usize) {
    let names = kept(folder);
    read_ahead(&file(folder)).unwrap();
    let store = Sqlite::open(&file(folder)).unwrap();
    println!("load before: {}", load_now());
    let now = Asked {
        recorded_by: None,
        world_time: None,
        scope: None,
    };
    let settings = settings(now);
    let mut dice = Dice(5);
    for (what, name) in [
        ("half of all", "main"),
        ("a channel", "channels"),
        ("100 channels", "hundred"),
        ("100 channels, 21 taken out", "less"),
        ("the longest list", "with_list"),
        ("the 49 next lists", "with_lists"),
    ] {
        println!("\n{what}");
        let view = |round: usize| names[name][(round * 37) % names[name].len()];
        let some: Vec<Id> = (0..100 * (rounds + 3))
            .map(|_| names["things"][dice.below(names["things"].len())])
            .collect();
        for count in [1, 100] {
            time(&store, &format!("is it in, {count} things"), rounds, |store, round| {
                let reader = Reader::new(store, &settings).unwrap();
                let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
                let asked = &some[round * 100..][..count];
                asked.iter().filter(|thing| inside.is_in(**thing).unwrap()).count()
            });
        }
        time(&store, "is it in, the 5 most used fields", rounds, |store, round| {
            let reader = Reader::new(store, &settings).unwrap();
            let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
            names["fields"]
                .iter()
                .filter(|field| inside.is_in(**field).unwrap())
                .count()
        });
        for most in [30, 2000] {
            time(
                &store,
                &format!("what is in, newest {most}"),
                rounds.min(40),
                |store, round| {
                    let reader = Reader::new(store, &settings).unwrap();
                    let inside = reader.inside(looked(view(round)), Some(TAKES_OUT)).unwrap();
                    inside.newest(None, most, usize::MAX).unwrap().found.len()
                },
            );
        }
    }
    println!("load after: {}", load_now());
}
