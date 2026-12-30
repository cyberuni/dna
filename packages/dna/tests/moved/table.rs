//! Every line of the table of D158, with each kind of door: a file of a store, and what is beside it.

use super::place::*;
use std::{collections::BTreeSet, fs, path::Path, sync::Mutex, thread};

const FILES: [&str; 5] = ["missing", "empty", "whole", "needs its log", "needs a later log"];
const LOGS: [&str; 7] = [
    "missing",
    "empty",
    "of the whole file",
    "its own",
    "later",
    "of another store",
    "says nothing",
];
const DOORS: [&str; 4] = ["missing", "its own", "of another", "moved"];

#[derive(Debug, PartialEq)]
enum Does {
    /// It holds the captures up to this one.
    Opens(&'static str),
    Refuses(&'static str),
}
use Does::{Opens, Refuses};

fn does(file: &str, log: &str, door: &str) -> Does {
    let has_log = !matches!(log, "missing" | "empty");
    match (file, log) {
        ("missing" | "empty", _) if has_log => Refuses("leftovers"),
        ("missing", _) if door == "moved" => Refuses("store-moved"),
        ("missing" | "empty", _) => Opens(""),
        ("whole", _) if !has_log => Opens("old"),
        (_, _) if !has_log => Refuses("leftovers"),
        ("whole", "of the whole file") => Opens("old"),
        ("needs its log", "its own") => Opens("new"),
        ("needs a later log", "later") => Opens("later"),
        ("whole", "says nothing") if door != "of another" => Opens("old"),
        _ => Refuses("leftovers"),
    }
}

/// Makes each kind of file once, in the folder `kinds`.
fn kinds(place: &Place) {
    fs::create_dir(place.at("kinds")).unwrap();
    let keep = |from: &str, to: &str| {
        fs::copy(place.at(from), place.at(&format!("kinds/{to}"))).unwrap();
    };
    fs::write(place.at("kinds/file empty"), "").unwrap();
    fs::write(place.at("kinds/log empty"), "").unwrap();
    place.say("a/x.dna", "old", 3).unwrap();
    place.stop();
    keep("a/x.dna", "file whole");
    place.say("a/x.dna", "new", 3).unwrap();
    keep("a/x.dna.door", "door its own");
    place.kill("a/x.dna");
    keep("a/x.dna", "file needs its log");
    keep("a/x.dna-wal", "log its own");
    place.say("a/x.dna", "later", 3).unwrap();
    place.stop();
    place.say("a/x.dna", "later", 3).unwrap();
    place.kill("a/x.dna");
    keep("a/x.dna", "file needs a later log");
    keep("a/x.dna-wal", "log later");
    place.dna("b/x.dna", &["view", "add", "home", "--by", "Ada"]).unwrap();
    place.stop();
    place.say("b/x.dna", "other", 3).unwrap();
    keep("b/x.dna.door", "door of another");
    place.kill("b/x.dna");
    keep("b/x.dna-wal", "log of another store");
    let own = fs::read_to_string(place.at("kinds/door its own")).unwrap();
    let mut door: serde_json::Value = serde_json::from_str(&own).unwrap();
    door["left"] = "moved".into();
    fs::write(place.at("kinds/door moved"), door.to_string()).unwrap();
    // What a kill leaves before the note is in the file, and a program that is not DNA.
    let notes =
        "update fold set earlier = substr(name, 6), name = 'fold:next', needs_log = 1, place = '/a/x.dna', log = ''";
    for (log, writes) in [
        ("of the whole file", notes),
        ("says nothing", "pragma application_id = 7"),
    ] {
        fs::copy(place.at("kinds/file whole"), place.at("made")).unwrap();
        let file = rusqlite::Connection::open(place.at("made")).unwrap();
        file.execute_batch(&format!("pragma journal_mode = wal; {writes}"))
            .unwrap();
        keep("made-wal", &format!("log {log}"));
        drop(file);
        fs::remove_file(place.at("made")).unwrap();
    }
}

/// The bytes of a store and its log.
fn bytes(place: &Place, store: &str) -> [Option<Vec<u8>>; 2] {
    ["", "-wal"].map(|ending| fs::read(place.at(&format!("{store}{ending}"))).ok())
}

fn goes(place: &Place, number: usize, [file, log, door]: [&str; 3]) {
    let case = format!("file: {file}, log: {log}, door: {door}");
    let folder = format!("case {number}");
    fs::create_dir(place.at(&folder)).unwrap();
    let store = format!("{folder}/x.dna");
    for (kind, which, ending) in [("file", file, ""), ("log", log, "-wal"), ("door", door, ".door")] {
        let from = place.at(&format!("kinds/{kind} {which}"));
        if Path::new(&from).exists() {
            fs::copy(from, place.at(&format!("{store}{ending}"))).unwrap();
        }
    }
    let before = bytes(place, &store);
    let mut wanted = does(file, log, door);
    // Followed until the store opens, unless there is none. No refusal needs more than two steps.
    for step in 0..3 {
        let refused = match (
            place.dna(&store, &["request", r#"{"do":"changes","most":100}"#]),
            &wanted,
        ) {
            (Ok(held), Opens(upto)) => {
                let held = held.to_string();
                let found: BTreeSet<_> = ["old 2.", "new 2.", "later 2.", "other 2."]
                    .into_iter()
                    .filter(|text| held.contains(text))
                    .collect();
                let all: BTreeSet<_> = match *upto {
                    "" => vec![],
                    "old" => vec!["old 2."],
                    "new" => vec!["old 2.", "new 2."],
                    _ => vec!["old 2.", "new 2.", "later 2."],
                }
                .into_iter()
                .collect();
                assert_eq!(found, all, "{case}");
                assert_eq!(place.dna(&store, &["store", "check"]).unwrap()["whole"], true, "{case}");
                place.kill(&store);
                return;
            }
            (Err(refused), Refuses(cause)) => {
                assert_eq!(refused["cause"], *cause, "{case}: {refused}");
                refused
            }
            (told, _) => panic!("{case}: {wanted:?}, and not {told:?}"),
        };
        assert!(step > 0 || bytes(place, &store) == before, "{case}");
        let told = message(&refused);
        let holds = match file {
            "needs a later log" => "later",
            _ => "old",
        };
        if told.contains("may belong") {
            // The other thing that it says: the log came with the store.
            place.does_what_it_says(&refused);
            wanted = Opens("old");
        } else if told.contains("no store is at") || told.contains("does not fit") {
            let kept = place.at(&format!("{folder}/kept"));
            fs::rename(place.at(&format!("{store}-wal")), kept).unwrap();
            wanted = match file {
                "missing" if door == "moved" => Refuses("store-moved"),
                "missing" | "empty" => Opens(""),
                "whole" => Opens("old"),
                _ => Refuses("leftovers"),
            };
        } else {
            place.does_what_it_says(&refused);
            wanted = Opens(if file == "missing" { "" } else { holds });
        }
    }
    panic!("{case}: what the refusals say leads nowhere");
}

/// copy#R1108, copy#R1109, copy#R1113, copy#R1116, copy#R1126
#[test]
fn every_line_of_the_table_holds() {
    let place = Place::empty();
    kinds(&place);
    let mut cases = vec![];
    for file in FILES {
        for log in LOGS {
            cases.extend(DOORS.map(|door| [file, log, door]));
        }
    }
    let left = Mutex::new(cases.into_iter().enumerate());
    let next = || left.lock().unwrap().next();
    thread::scope(|scope| {
        for _ in 0..6 {
            scope.spawn(|| {
                while let Some((number, case)) = next() {
                    goes(&place, number, case);
                }
            });
        }
    });
}
