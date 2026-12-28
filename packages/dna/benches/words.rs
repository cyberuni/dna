//! Makes large stores of texts on a real disk, for the numbers of search. It only runs by hand:
//!
//! ```text
//! cargo bench --bench words -- texts <folder> [things]   # R942: half of the datums are texts of 4 to 20 words
//! cargo bench --bench words -- facts <folder> [facts]    # R728: facts, 1 million with a text, the rest with a number
//! python3 benches/words.py ask|erase|copy|check|prepare <dna> <folder>
//! cargo bench --bench scale -- burst <folder>            # R4, on the store of `facts`
//! ```

use dna::{capture::*, datum::*, sqlite::Sqlite, store::Store};
use std::{fs, path::Path, time::Instant};

const START: i64 = 1_700_000_000_000_000;
/// Words that a text picks from. The first ones are picked far more often, as in writing.
const VOCABULARY: usize = 200_000;
/// Captures of this many things are written together.
const TOGETHER: usize = 200;
const PROBES: usize = 300;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|arg| arg != "--bench").collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |at: usize, or: usize| args.get(at).map_or(or, |arg| arg.parse().expect("a number"));
    match args[..] {
        ["texts", folder, ..] => texts(Path::new(folder), number(2, 250_000)),
        ["facts", folder, ..] => facts(Path::new(folder), number(2, 10_000_000)),
        _ => eprintln!("texts <folder> [things] | facts <folder> [facts]"),
    }
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, count: usize) -> usize {
        (self.roll() % count as u64) as usize
    }

    /// The word of rank r is picked about 1/r as often as the first.
    fn rank(&mut self, count: usize) -> usize {
        let part = (self.roll() >> 11) as f64 / (1u64 << 53) as f64;
        ((count as f64).powf(part) as usize - 1).min(count - 1)
    }
}

/// A word of syllables, its own for each rank.
fn word(rank: usize) -> String {
    let (consonants, vowels) = (b"bdfghklmnprstvz", b"aeiou");
    let mut left = rank * 7 + 3;
    let mut word = String::new();
    while left > 0 {
        let of = left % 75;
        word.push(char::from(consonants[of / 5]));
        word.push(char::from(vowels[of % 5]));
        left /= 75;
    }
    word
}

fn text(dice: &mut Dice, most: usize) -> String {
    let count = 4 + dice.below(17);
    let mut text = String::new();
    for _ in 0..count {
        let next = word(dice.rank(VOCABULARY));
        if text.len() + next.len() + 1 > most {
            break;
        }
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&next);
    }
    text
}

struct Loader {
    store: Sqlite,
    view: Id,
    me: Id,
    /// Another view, and who writes in it.
    theirs: Id,
    other: Id,
    fields: Vec<Id>,
}

impl Loader {
    fn new(folder: &Path) -> Loader {
        fs::create_dir_all(folder).unwrap();
        let file = folder.join("dna.db");
        assert!(!file.exists(), "there is a store already");
        let mut store = Sqlite::open(&file).unwrap();
        let mut new_view = |name: &str, person: &str| {
            let person = Who::Named(person.into());
            let new = NewView {
                name: name.into(),
                by: Some(person.clone()),
                include: vec![person],
                ..Default::default()
            };
            let written = store.capture(&new.capture(&store).unwrap(), START).unwrap();
            (written.ids()[0], written.recording.by)
        };
        let (view, me) = new_view("nb", "me");
        let (theirs, other) = new_view("theirs", "other");
        let mut loader = Loader {
            store,
            view,
            me,
            theirs,
            other,
            fields: vec![],
        };
        let fields = ["note", "comment", "number", "title"].map(|name| vec![NewDatum::saying(name)]);
        for field in fields {
            let id = loader.capture(me, field);
            loader.fields.push(id);
        }
        loader
    }

    fn capture(&mut self, by: Id, datums: Vec<NewDatum>) -> Id {
        let capture = Capture {
            datums,
            by: Some(by.into()),
            view: Some(self.view),
            ..Default::default()
        };
        self.store.capture(&capture, START).unwrap().ids()[0]
    }

    fn all(&mut self, captures: &[Capture]) -> Vec<Id> {
        let written = self.store.capture_all(captures, START);
        written.into_iter().map(|one| one.unwrap().ids()[0]).collect()
    }

    fn keep(&self, folder: &Path, things: &[Id]) {
        let line = |name: &str, ids: &[Id]| {
            let ids: Vec<String> = ids.iter().map(Id::to_string).collect();
            format!("{name} {}\n", ids.join(" "))
        };
        let fields = &self.fields;
        let fixed = [self.view, self.me, fields[0], fields[1], fields[2], fields[3]];
        fs::write(
            folder.join("names.txt"),
            line("fixed", &fixed) + &line("things", things),
        )
        .unwrap();
    }
}

fn capture_of(by: Id, view: Id, datums: Vec<NewDatum>) -> Capture {
    Capture {
        datums,
        by: Some(by.into()),
        view: Some(view),
        ..Default::default()
    }
}

/// About eight datums to a thing, four of them texts. One thing in ten was written in another view, and all
/// its texts hold `zyxwv`.
fn texts(folder: &Path, things: usize) {
    let mut loader = Loader::new(folder);
    let (mut dice, begun) = (Dice(7), Instant::now());
    let fields = loader.fields.clone();
    let mut probes = vec![];
    for batch in 0..things.div_ceil(TOGETHER) {
        let captures: Vec<Capture> = (0..TOGETHER)
            .map(|at| {
                let other = at % 10 == 9;
                let mut datums = vec![NewDatum::new()];
                for of in 0..7 {
                    let field = fields[of % 4];
                    datums.push(if of % 4 == 2 || of == 6 {
                        NewDatum::fact(Ref::New(0), field).with((batch * TOGETHER + at) as i64)
                    } else {
                        let mut said = text(&mut dice, 1000);
                        if other {
                            said.push_str(" zyxwv");
                        }
                        NewDatum::fact(Ref::New(0), field).with(said.as_str())
                    });
                }
                match other {
                    true => capture_of(loader.other, loader.theirs, datums),
                    false => capture_of(loader.me, loader.view, datums),
                }
            })
            .collect();
        let ids = loader.all(&captures);
        if probes.len() < PROBES {
            probes.push(ids[0]);
        }
        if batch % 100 == 0 {
            println!(
                "{:>9} things in {:.0} s",
                batch * TOGETHER,
                begun.elapsed().as_secs_f64()
            );
        }
    }
    loader.keep(folder, &probes);
    println!("loaded in {:.0} s", begun.elapsed().as_secs_f64());
}

/// Each fact is one datum. A million have a text of at most 100 characters. 300 things have 100 facts each.
fn facts(folder: &Path, count: usize) {
    let mut loader = Loader::new(folder);
    let (mut dice, begun) = (Dice(7), Instant::now());
    let fields = loader.fields.clone();
    let probes: Vec<Id> = (0..PROBES)
        .map(|_| {
            let me = loader.me;
            let thing = loader.capture(me, vec![NewDatum::new()]);
            let facts = (0..100).map(|at| NewDatum::fact(thing, fields[2]).with(at as i64));
            loader.capture(me, facts.collect());
            thing
        })
        .collect();
    let texts_each = count.div_ceil(1_000_000);
    let mut written = PROBES * 100;
    let mut batches = 0;
    while written < count {
        let captures: Vec<Capture> = (0..TOGETHER)
            .map(|_| {
                let thing = NewDatum::new();
                let facts = (0..99).map(|at| {
                    let fact = NewDatum::fact(Ref::New(0), fields[2]);
                    if at % texts_each == 0 {
                        fact.with(text(&mut dice, 100).as_str())
                    } else {
                        fact.with(at as i64)
                    }
                });
                capture_of(loader.me, loader.view, [thing].into_iter().chain(facts).collect())
            })
            .collect();
        loader.all(&captures);
        written += TOGETHER * 100;
        batches += 1;
        if batches % 50 == 0 {
            println!("{written:>9} datums in {:.0} s", begun.elapsed().as_secs_f64());
        }
    }
    loader.keep(folder, &probes);
    println!("loaded {written} in {:.0} s", begun.elapsed().as_secs_f64());
}
