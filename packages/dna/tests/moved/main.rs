//! What becomes of a store whose file a person moves, copies, links or replaces while its service has it open. Each test
//! counts what was confirmed, and what is found once no service of before runs any more.
#![cfg(unix)]

mod any_order;
mod beside;
mod place;
mod table;
mod together;

use place::*;
use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    os::unix::fs::MetadataExt,
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

/// A name, and how a file is put in the place of a store.
type Way = (&'static str, fn(&Place));

/// One command after the move is enough, whichever files went along. Then the service of before runs no more, and the
/// store holds what was confirmed before the move and after it.
///
/// reach#R1103
#[test]
fn a_store_that_was_moved_goes_on_at_its_new_place() {
    thread::scope(|scope| {
        for to in ["b/x.dna", "a/y.dna"] {
            for endings in [FILE, WITH_LOG, &["", "-wal", "-shm"], EVERY] {
                scope.spawn(move || {
                    let (place, mut said) = Place::new();
                    let service = place.process("a/x.dna");
                    place.moves("a/x.dna", to, endings);
                    said.extend(
                        place
                            .say(to, "after", 12)
                            .unwrap_or_else(|why| panic!("{endings:?}: {why}")),
                    );
                    ends(service);
                    place.holds(to, &said);
                });
            }
        }
    });
}

/// reach#R1103
#[test]
fn a_store_whose_folder_was_renamed_goes_on() {
    let (place, mut said) = Place::new();
    fs::rename(place.at("a"), place.at("c")).unwrap();
    said.extend(place.say("c/x.dna", "after", 12).unwrap());
    place.holds("c/x.dna", &said);
}

/// The log of the store is in no folder any more, and only the service still has it.
///
/// reach#R1103
#[test]
fn a_store_goes_on_when_its_old_folder_was_removed() {
    let (place, mut said) = Place::new();
    place.moves("a/x.dna", "b/x.dna", FILE);
    fs::remove_dir_all(place.at("a")).unwrap();
    said.extend(place.say("b/x.dna", "after", 12).unwrap());
    place.holds("b/x.dna", &said);
}

/// Nobody asked for anything after the move, and the store is whole by itself all the same.
///
/// reach#R1105
#[test]
fn a_service_puts_everything_into_a_store_that_was_moved() {
    let (place, said) = Place::new();
    let service = place.process("a/x.dna");
    place.moves("a/x.dna", "b/x.dna", FILE);
    ends(service);
    assert_eq!(place.log("a/x.dna"), 0);
    fs::remove_dir_all(place.at("a")).unwrap();
    place.holds("b/x.dna", &said);
}

/// Does something while the service of `a/x.dna` makes a copy to `b/copy.dna`, which has to be finished all the same.
fn during_a_copy(place: &Place, happens: impl FnOnce()) -> Result<Value, Value> {
    let found = place.dna("a/x.dna", &["view", "show", "home"]).unwrap();
    let by = found["recording"]["by"].as_str().unwrap().to_owned();
    let long = "x".repeat(2000);
    let datums: Vec<Value> = (0..20_000)
        .map(|at| json!({ "content": format!("{at} {long}") }))
        .collect();
    let request = json!({ "do": "capture", "by": by, "view": "home", "datums": datums }).to_string();
    fs::write(place.at("request"), &request).unwrap();
    let mut fill = Command::new(env!("CARGO_BIN_EXE_dna"));
    fill.arg("--store").arg(place.at("a/x.dna")).args(["request", "-"]);
    fill.stdin(fs::File::open(place.at("request")).unwrap())
        .stdout(Stdio::null());
    assert!(fill.status().unwrap().success());
    let to = place.text("b/copy.dna");
    let told = thread::scope(|scope| {
        let copy = scope.spawn(move || place.dna("a/x.dna", &["store", "copy", &to, "--by", &by]));
        let is_begun = || {
            let mut all = fs::read_dir(place.at("b")).unwrap().flatten();
            let is_written = |one: &fs::DirEntry| one.metadata().is_ok_and(|file| file.len() > 0);
            all.any(|one| one.file_name().to_string_lossy().starts_with("copy.dna.copying-") && is_written(&one))
        };
        while !is_begun() {
            assert!(!copy.is_finished(), "no copy was seen");
        }
        happens();
        copy.join().unwrap()
    });
    assert_eq!(place.dna("b/copy.dna", &["store", "check"]).unwrap()["whole"], true);
    told
}

fn is_copied(place: &Place) -> bool {
    place.at("b/copy.dna").exists()
}

/// A copy takes a while, and is not cut short by the move.
///
/// reach#R1105
#[test]
fn a_store_that_is_moved_while_a_copy_is_made_finishes_the_copy() {
    let (place, mut said) = Place::new();
    let service = place.process("a/x.dna");
    during_a_copy(&place, || {
        place.moves("a/x.dna", "b/x.dna", FILE);
        assert!(
            !is_copied(&place),
            "the copy was done before the move, so this showed nothing"
        );
        // The service still runs at the old place. It goes on, and the store is not gone.
        let state = place.dna("a/x.dna", &["service"]).unwrap();
        assert!(
            state["trouble"].as_str().unwrap().contains("was moved away"),
            "R1373: {state}"
        );
    })
    .unwrap();
    ends(service);
    said.extend(place.say("b/x.dna", "after", 3).unwrap());
    place.holds("b/x.dna", &said);
}

/// Copies the store while its log is elsewhere, and says whether the copy holds all of `said`. The service still has the
/// log open, so it knows every capture.
fn is_copied_without_its_log(place: &Place, said: &Said) {
    let found = place.dna("a/x.dna", &["view", "show", "home"]).unwrap();
    let by = found["recording"]["by"].as_str().unwrap();
    // The second goes the way of the first, and the others are made at the same time.
    for round in [vec!["1"], vec!["2"], vec!["3", "4"]] {
        thread::scope(|scope| {
            for name in round {
                let (store, to) = (format!("b/copy-{name}.dna"), place.text(&format!("b/copy-{name}.dna")));
                scope.spawn(move || {
                    place.dna("a/x.dna", &["store", "copy", &to, "--by", by]).unwrap();
                    let told = place
                        .dna(&store, &["request", r#"{"do":"changes"}"#])
                        .unwrap()
                        .to_string();
                    let lost: Vec<_> = said.iter().filter(|text| !told.contains(text.as_str())).collect();
                    assert!(lost.is_empty(), "{store} lacks {lost:?}");
                    assert_eq!(place.dna(&store, &["store", "check"]).unwrap()["whole"], true);
                });
            }
        });
    }
}

/// The store was moved with its log, and only its file came back. A copy failed then with "disk I/O error". The random test
/// of `any_order` found it with the seed 1798509615617650.
///
/// reach#R1103 copy#R700
#[test]
fn a_store_whose_log_is_elsewhere_is_copied() {
    let (place, mut said) = Place::new();
    place.moves("a/x.dna", "b/x.dna", WITH_LOG);
    place.moves("b/x.dna", "a/x.dna", FILE);
    is_copied_without_its_log(&place, &said);
    said.extend(place.say("a/x.dna", "after", 3).unwrap());
    // Once its log is back, no connection that a copy had keeps it from being put into the file.
    place.moves("b/x.dna-wal", "a/x.dna-wal", FILE);
    place.dna("a/x.dna", &["service", "stop"]).unwrap();
    assert_eq!(place.log("a/x.dna"), 0);
    place.holds("a/x.dna", &said);
}

/// Another store began as a duplicate of this one and was used in the same way, so its log has the same parts at the same
/// places. A copy held what was said in that store, and a check called it whole.
///
/// reach#R1103 copy#R700
#[test]
fn a_copy_holds_nothing_from_the_log_of_another_store() {
    let (place, mut said) = Place::new();
    place.stop();
    fs::create_dir(place.at("c")).unwrap();
    place.copies("a/x.dna", "c/x.dna", FILE);
    said.extend(place.say("a/x.dna", "ours", 3).unwrap());
    let theirs = place.say("c/x.dna", "them", 3).unwrap();
    assert_eq!(theirs.len(), 3);
    let found = place.dna("c/x.dna", &["view", "show", "home"]).unwrap();
    let by = found["recording"]["by"].as_str().unwrap();
    let to = place.text("c/copy.dna");
    place.dna("c/x.dna", &["store", "copy", &to, "--by", by]).unwrap();
    place.moves("a/x.dna-wal", "b/x.dna-wal", FILE);
    place.copies("c/x.dna-wal", "a/x.dna-wal", FILE);
    is_copied_without_its_log(&place, &said);
}

/// Whoever asks through another name of the file ends the service of the first one, but not before its copy is made.
///
/// reach#R507
#[test]
fn a_request_through_another_name_does_not_cut_a_copy_short() {
    for asks in [&["request", r#"{"do":"recent"}"#][..], &["service", "start"]] {
        let (place, said) = Place::new();
        fs::hard_link(place.at("a/x.dna"), place.at("b/x.dna")).unwrap();
        let service = place.process("a/x.dna");
        during_a_copy(&place, || {
            assert!(!is_copied(&place), "the copy was done before, so this showed nothing");
            match place.dna("b/x.dna", asks) {
                Ok(_) => assert!(is_copied(&place), "{asks:?}"),
                Err(refused) => assert_eq!(refused["cause"], "in-use", "{asks:?}: {refused}"),
            }
        })
        .unwrap();
        place.dna("b/x.dna", asks).unwrap();
        ends(service);
        place.holds("b/x.dna", &said);
    }
}

/// The file that the programs share is gone, so the service cannot go on, but it finishes its copy first.
///
/// reach#R1119
#[test]
fn a_service_that_lost_a_file_beside_its_store_finishes_its_copy_and_ends() {
    let (place, said) = Place::new();
    let service = place.process("a/x.dna");
    let told = during_a_copy(&place, || {
        fs::remove_file(place.at("a/x.dna-shm")).unwrap();
        // Another program makes a new one.
        let other = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
        other.query_row("select count(*) from datum", [], |_| Ok(())).unwrap();
        assert!(!is_copied(&place), "the copy was done before, so this showed nothing");
    });
    ends(service);
    // It is made, and the service could not say so any more.
    assert_eq!(told.unwrap_err()["cause"], "result-not-known", "copy#R712");
    place.holds("a/x.dna", &said);
}

/// A request is sent again only when nothing of it was done. So nothing is recorded twice, and what was recorded is never
/// told as refused, only as not known.
///
/// reach#R1119
#[test]
fn a_service_that_lost_a_file_beside_its_store_records_nothing_twice() {
    let count = |name: &str, usual| std::env::var(name).map_or(usual, |many| many.parse().unwrap());
    let (at_once, losses) = (count("DNA_LOST_AT_ONCE", 6), count("DNA_LOST_TIMES", 12));
    let (place, said) = Place::new();
    let (is_over, begun) = (AtomicBool::new(false), AtomicUsize::new(0));
    let say = |who: usize| {
        let mut told = vec![];
        while !is_over.load(Ordering::SeqCst) {
            let text = format!("one of {who} and {}.", told.len());
            begun.fetch_add(1, Ordering::SeqCst);
            let answer = place.dna("a/x.dna", &["datum", "add", &text, "--by", "Ada"]);
            told.push((text, answer.err()));
        }
        told
    };
    let mut services = vec![];
    let told: Vec<(String, Option<Value>)> = thread::scope(|scope| {
        let all: Vec<_> = (0..at_once).map(|who| scope.spawn(move || say(who))).collect();
        for _ in 0..losses {
            let before = begun.load(Ordering::SeqCst);
            while begun.load(Ordering::SeqCst) < before + 8 {
                assert!(!all.iter().any(thread::ScopedJoinHandle::is_finished));
                thread::sleep(Duration::from_millis(1));
            }
            services.extend(fs::read(place.at("a/x.dna.door")));
            // It is missing when a service begins just now. Another program makes a new one, unless it is held up.
            let _ = fs::remove_file(place.at("a/x.dna-shm"));
            let other = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
            let _ = other.query_row("select count(*) from datum", [], |_| Ok(()));
        }
        is_over.store(true, Ordering::SeqCst);
        all.into_iter().flat_map(|one| one.join().unwrap()).collect()
    });
    let (mut held, mut after) = (String::new(), "beginning".to_owned());
    loop {
        let asked = serde_json::json!({ "do": "changes", "after": after }).to_string();
        let part = place.dna("a/x.dna", &["request", &asked]).unwrap();
        if part["changes"].as_array().unwrap().is_empty() {
            break;
        }
        // The names beside the changes hold some of the texts again.
        held += &part["changes"].to_string();
        after = part["point"].as_str().unwrap().into();
    }
    let mut unsure = 0;
    for (text, refused) in &told {
        let times = held.matches(&format!("\"{text}\"")).count();
        let is_unsure = refused.as_ref().is_some_and(|why| why["cause"] == "result-not-known");
        unsure += usize::from(is_unsure);
        assert!(
            times == usize::from(refused.is_none()) || (is_unsure && times == 1),
            "{text} is there {times} times, and was told: {refused:?}"
        );
    }
    services.dedup();
    assert!(services.len() > 1, "no service ended, so this showed nothing");
    eprintln!(
        "{} captures, {unsure} of them not known, {} services",
        told.len(),
        services.len()
    );
    place.holds("a/x.dna", &said);
}

/// The old service runs for a moment still, and only that one knows whether its file was moved or deleted.
///
/// reach#R1106
#[test]
fn a_start_at_the_old_place_says_that_the_store_was_moved() {
    for _ in 0..5 {
        let (place, said) = Place::new();
        place.moves("a/x.dna", "b/x.dna", FILE);
        let refused = place.dna("a/x.dna", &["service", "start"]).unwrap_err();
        assert_eq!(refused["cause"], "store-moved", "{refused}");
        assert!(!place.at("a/x.dna").exists());
        place.holds("b/x.dna", &said);
    }
}

/// A program that still names the old place begins no empty store there.
///
/// reach#R1106
#[test]
fn the_old_place_of_a_store_makes_no_new_one() {
    for is_used in [false, true] {
        let (place, mut said) = Place::new();
        place.moves("a/x.dna", "b/x.dna", FILE);
        if is_used {
            said.extend(place.say("b/x.dna", "after", 1).unwrap());
        }
        for _ in 0..3 {
            let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
            assert_eq!(refused["cause"], "store-moved", "{refused}");
            assert!(!place.at("a/x.dna").exists());
            thread::sleep(Duration::from_millis(700));
        }
        let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
        assert!(message(&refused).contains(&place.text("a/x.dna.door")), "{refused}");
        controls(&place, "a/x.dna");
        let refused = place.dna("a/x.dna", &["service", "start"]).unwrap_err();
        assert!(message(&refused).contains("was moved away"), "{refused}");
        assert!(!place.at("a/x.dna").exists());
        let state = place.dna("a/x.dna", &["service"]).unwrap();
        assert!(
            state["trouble"].as_str().unwrap().contains("was moved away"),
            "R1373: {state}"
        );
        let shown = place.shown("a/x.dna", &["service"]);
        assert!(
            shown.contains("running: false") && !shown.contains("service start") && !shown.contains("service stop"),
            "R1373: {shown}"
        );
        place.holds("b/x.dna", &said);
        // What it says to do for a new store.
        fs::remove_file(place.at("a/x.dna.door")).unwrap();
        let new = place.dna("a/x.dna", &["view", "add", "home", "--by", "Ada"]);
        assert!(new.is_ok(), "{new:?}");
        assert!(place.say("a/x.dna", "new", 1).is_ok());
    }
}

/// The new file is another one, so the service of before cannot help. The files hold everything when both came.
///
/// copy#R1109
#[test]
fn a_store_that_was_moved_to_another_drive_goes_on() {
    let (place, mut said) = Place::new();
    place.moves_to_another_drive("a/x.dna", "b/x.dna", WITH_LOG);
    said.extend(place.say("b/x.dna", "after", 12).unwrap());
    assert_eq!(place.say("a/x.dna", "lost", 1).unwrap_err()["cause"], "store-gone");
    place.holds("b/x.dna", &said);
}

/// Without its log, a store that was moved to another drive, or whose service was killed, lacks its newest captures. It
/// is refused, and the refusal says which file to bring.
///
/// copy#R1108, copy#R1109, copy#R1112
#[test]
fn a_store_without_its_log_is_refused_until_the_log_is_there() {
    let ways: [fn(&Place); 3] = [
        |place| place.moves_to_another_drive("a/x.dna", "b/x.dna", FILE),
        |place| {
            // The service of before ends, and must leave the log as it is.
            place.moves_to_another_drive("a/x.dna", "b/x.dna", FILE);
            place.stop();
        },
        |place| {
            place.kill("a/x.dna");
            place.moves("a/x.dna", "b/x.dna", FILE);
        },
    ];
    for (at, way) in ways.into_iter().enumerate() {
        let (place, mut said) = Place::new();
        // Confirmed, and folded into the file. Only what comes after it is in the log alone.
        place.stop();
        said.extend(place.say("a/x.dna", "newest", 3).unwrap());
        way(&place);
        let before = fs::read(place.at("b/x.dna")).unwrap();
        for typed in [&["datum", "add", "lost", "--by", "Ada"][..], &["store", "show"]] {
            let refused = place.dna("b/x.dna", typed).unwrap_err();
            assert_eq!(refused["cause"], "leftovers", "{at}: {refused}");
            assert!(
                message(&refused).contains(&place.text("a/x.dna-wal")),
                "{at}: {refused}"
            );
            assert!(
                message(&refused).contains(&place.text("b/x.dna-wal")),
                "{at}: {refused}"
            );
        }
        controls(&place, "b/x.dna");
        assert!(fs::read(place.at("b/x.dna")).unwrap() == before, "{at}");
        if at == 2 {
            controls(&place, "a/x.dna");
            // No service runs at the place that has the log alone.
            let log = fs::read(place.at("a/x.dna-wal")).unwrap();
            let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
            assert_eq!(refused["cause"], "leftovers", "{refused}");
            assert!(message(&refused).contains(&place.text("a/x.dna-wal")), "{refused}");
            assert!(!place.at("a/x.dna").exists());
            assert!(fs::read(place.at("a/x.dna-wal")).unwrap() == log);
        }
        fs::rename(place.at("a/x.dna-wal"), place.at("b/x.dna-wal")).unwrap();
        said.extend(
            place
                .say("b/x.dna", "after", 5)
                .unwrap_or_else(|why| panic!("{at}: {why}")),
        );
        place.holds("b/x.dna", &said);
    }
}

/// The log is lost for good. A person can go on with what the file holds, and has to say so.
///
/// copy#R1109
#[test]
fn a_store_whose_log_is_lost_opens_when_a_person_says_so() {
    for store in ["a/x.dna", "b/x.dna"] {
        let (place, mut said) = Place::new();
        place.stop();
        place.say("a/x.dna", "newest", 3).unwrap();
        place.kill("a/x.dna");
        if store != "a/x.dna" {
            place.moves("a/x.dna", store, FILE);
        }
        fs::remove_file(place.at("a/x.dna-wal")).unwrap();
        let refused = place.dna(store, &["store", "show"]).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "{refused}");
        for says in [&*place.text("a/x.dna-wal"), &place.text(&format!("{store}-wal"))] {
            assert!(message(&refused).contains(says), "{says}: {refused}");
        }
        // An empty log is no sign of a person, because a service leaves one.
        fs::write(place.at(&format!("{store}-wal")), "").unwrap();
        place.say(store, "lost", 1).unwrap_err();
        place.does_what_it_says(&refused);
        said.extend(place.say(store, "after", 3).unwrap());
        place.holds(store, &said);
        // The sign counted once.
        assert!(!place.at(&format!("{store}.without-log")).exists());
    }
}

/// `cp` of a store in use. The store itself goes on, whatever becomes of what was copied.
///
/// copy#R1108, copy#R1126
#[test]
fn a_store_that_was_copied_by_hand_goes_on() {
    let (place, mut said) = Place::new();
    place.stop();
    said.extend(place.say("a/x.dna", "newest", 3).unwrap());
    // Without the log, the copy lacks the newest captures.
    place.copies("a/x.dna", "b/x.dna", FILE);
    let before = fs::read(place.at("b/x.dna")).unwrap();
    let refused = place.say("b/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "leftovers", "{refused}");
    let told = message(&refused);
    for says in ["store copy", &place.text("a/x.dna")] {
        assert!(told.contains(says), "{says}: {refused}");
    }
    assert!(!told.contains("-wal"), "it belongs there: {refused}");
    assert!(
        !told.to_lowercase().contains("remove"),
        "it can be the only one: {refused}"
    );
    assert!(fs::read(place.at("b/x.dna")).unwrap() == before);
    // With it, it is a store of its own.
    place.copies("a/x.dna", "b/y.dna", WITH_LOG);
    let mut other = said.clone();
    for round in 0..3 {
        said.extend(place.say("a/x.dna", &format!("first {round}"), 2).unwrap());
        other.extend(place.say("b/y.dna", &format!("second {round}"), 2).unwrap());
    }
    place.holds("a/x.dna", &said);
    place.holds("b/y.dna", &other);
}

/// A copy by hand whose two files are not of one moment lacks a part of the store.
///
/// copy#R1126
#[test]
fn a_copy_by_hand_that_lacks_a_part_is_refused() {
    let place = Place::empty();
    let long = "x".repeat(30_000);
    let say = |many: usize| {
        for at in 0..many {
            place
                .dna("a/x.dna", &["datum", "add", &format!("{at} {long}"), "--by", "Ada"])
                .unwrap();
        }
    };
    say(10);
    place.stop();
    say(1);
    place.copies("a/x.dna", "b/x.dna", FILE);
    // The log is folded into the file and begins anew.
    say(160);
    place.copies("a/x.dna", "b/x.dna", &["-wal"]);
    let refused = place.dna("b/x.dna", &["store", "show"]).unwrap_err();
    assert_eq!(refused["cause"], "leftovers", "{refused}");
    assert_eq!(place.dna("a/x.dna", &["store", "check"]).unwrap()["whole"], true);
    let held = place
        .dna("a/x.dna", &["request", r#"{"do":"changes","most":200}"#])
        .unwrap()
        .to_string();
    assert!(["9 xxx", "159 xxx"].iter().all(|text| held.contains(text)));
}

/// Two names of one file. Only one service at a time has it open.
///
/// reach#R1104
#[test]
fn a_store_with_two_names_is_one_store() {
    let links: [fn(&Place); 2] = [
        |place| fs::hard_link(place.at("a/x.dna"), place.at("b/x.dna")).unwrap(),
        |place| std::os::unix::fs::symlink(place.at("a/x.dna"), place.at("b/x.dna")).unwrap(),
    ];
    for link in links {
        let (place, mut said) = Place::new();
        link(&place);
        for round in 0..4 {
            for (store, name) in [("b/x.dna", "second"), ("a/x.dna", "first")] {
                said.extend(place.say(store, &format!("{name} {round}"), 2).unwrap());
                let held = place
                    .dna(store, &["request", r#"{"do":"changes"}"#])
                    .unwrap()
                    .to_string();
                assert!(said.iter().all(|text| held.contains(text)), "{store}");
            }
        }
        place.holds("a/x.dna", &said);
        place.holds("b/x.dna", &said);
    }
}

/// A person moves a store, and leaves a link at its old place.
///
/// reach#R1103
#[test]
fn a_store_that_left_a_link_behind_goes_on_under_both_names() {
    let (place, mut said) = Place::new();
    place.moves("a/x.dna", "b/x.dna", FILE);
    std::os::unix::fs::symlink(place.at("b/x.dna"), place.at("a/x.dna")).unwrap();
    for round in 0..3 {
        for store in ["a/x.dna", "b/x.dna"] {
            said.extend(place.say(store, &format!("{round} {store}"), 2).unwrap());
        }
    }
    place.holds("b/x.dna", &said);
}

/// reach#R1103
#[test]
fn a_store_that_was_moved_back_goes_on() {
    for endings in [FILE, WITH_LOG] {
        for is_used in [false, true] {
            let (place, mut said) = Place::new();
            for round in 0..3 {
                place.moves("a/x.dna", "b/x.dna", FILE);
                let has_log = endings.len() > 1 && place.at("a/x.dna-wal").exists();
                if has_log {
                    place.moves("a/x.dna", "b/x.dna", &["-wal"]);
                }
                if is_used {
                    said.extend(place.say("b/x.dna", &format!("there {round}"), 3).unwrap());
                }
                place.moves("b/x.dna", "a/x.dna", FILE);
                if has_log && place.at("b/x.dna-wal").exists() {
                    place.moves("b/x.dna", "a/x.dna", &["-wal"]);
                }
                said.extend(place.say("a/x.dna", &format!("back {round}"), 3).unwrap());
            }
            place.holds("a/x.dna", &said);
        }
    }
}

/// `mv` puts another file in the place, and `cp` writes into the file that the service has open. Nothing is confirmed that
/// the store at the place does not hold.
///
/// copy#R722, copy#R724
#[test]
fn a_store_that_is_replaced_takes_no_capture_that_is_lost() {
    let put: [Way; 4] = [
        ("removed before", |place| {
            fs::remove_file(place.at("a/x.dna")).unwrap();
            place.moves("b/new.dna", "a/x.dna", FILE);
        }),
        ("moved away before", |place| {
            place.moves("a/x.dna", "b/away.dna", FILE);
            place.moves("b/new.dna", "a/x.dna", FILE);
        }),
        ("mv", |place| place.moves("b/new.dna", "a/x.dna", FILE)),
        ("cp", |place| place.copies("b/new.dna", "a/x.dna", FILE)),
    ];
    thread::scope(|scope| {
        for new in ["a backup", "another store", "a copy by hand"] {
            for (way, put) in put {
                for is_long in [false, true] {
                    scope.spawn(move || is_replaced(new, way, put, is_long));
                }
            }
        }
    });
}

fn is_replaced(new: &str, way: &str, put: fn(&Place), is_long: bool) {
    let (place, before) = Place::new();
    let mut said = if new == "a backup" {
        let to = place.text("b/new.dna");
        let found = place.dna("a/x.dna", &["view", "show", "home"]).unwrap();
        let by = found["recording"]["by"].as_str().unwrap();
        place.dna("a/x.dna", &["store", "copy", &to, "--by", by]).unwrap();
        before
    } else if new == "a copy by hand" {
        place.stop();
        place.copies("a/x.dna", "b/new.dna", FILE);
        before
    } else {
        place.dna("b/new.dna", &["view", "add", "home", "--by", "Ada"]).unwrap();
        let said = place.say("b/new.dna", "other", 3).unwrap();
        place.dna("b/new.dna", &["service", "stop"]).unwrap();
        said
    };
    place.say("a/x.dna", "replaced", 4).unwrap();
    if is_long {
        // More than fits in what the service keeps in memory of a small file.
        for at in 0..60 {
            let text = format!("{at} {}", "y".repeat(20_000));
            place.dna("a/x.dna", &["datum", "add", &text, "--by", "Ada"]).unwrap();
        }
    }
    let bytes = fs::read(place.at("b/new.dna")).unwrap();
    put(&place);
    let case = format!("{way}, {new}, long: {is_long}");
    match place.say("a/x.dna", "after", 3) {
        Ok(more) => said.extend(more),
        Err(refused) => {
            assert_eq!(refused["cause"], "leftovers", "{case}: {refused}");
            assert!(
                message(&refused).contains(&place.text("a/x.dna-wal")),
                "{case}: {refused}"
            );
            assert!(
                fs::read(place.at("a/x.dna")).unwrap() == bytes,
                "{case}: it is as it was"
            );
            let log = fs::read(place.at("a/x.dna-wal")).unwrap();
            place.dna("a/x.dna", &["store", "show"]).unwrap_err();
            assert!(
                fs::read(place.at("a/x.dna-wal")).unwrap() == log,
                "{case}: so is the log"
            );
            // What it says to do.
            fs::rename(place.at("a/x.dna-wal"), place.at("b/kept-wal")).unwrap();
            said.extend(
                place
                    .say("a/x.dna", "after", 3)
                    .unwrap_or_else(|why| panic!("{case}: {why}")),
            );
        }
    }
    place.holds("a/x.dna", &said);
    let held = place
        .dna("a/x.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!(new != "another store" || !held.contains("before 0."), "{case}");
    assert!(!held.contains("replaced 0."), "{case}: nothing of the earlier store");
}

/// The copy is written into the file while others capture all the time. What was asked for after that and confirmed is in
/// the copy, and the rest is in the log that the refusal names, or was said to be not known.
///
/// copy#R724
#[test]
fn a_store_that_is_written_over_while_it_is_busy_confirms_nothing_that_is_lost() {
    for _ in 0..6 {
        let (place, mut said) = Place::new();
        let found = place.dna("a/x.dna", &["view", "show", "home"]).unwrap();
        let by = found["recording"]["by"].as_str().unwrap();
        let to = place.text("b/new.dna");
        place.dna("a/x.dna", &["store", "copy", &to, "--by", by]).unwrap();
        let (place, is_over) = (&place, &AtomicBool::new(false));
        let after: Vec<Said> = thread::scope(|scope| {
            let asked = (0..6).map(|one| {
                scope.spawn(move || {
                    let mut said = vec![];
                    for at in 0..60 {
                        // Known before it is asked for.
                        let is_after = is_over.load(Ordering::SeqCst);
                        let text = format!("program {one}, {at}.");
                        let is_confirmed = place.dna("a/x.dna", &["datum", "add", &text, "--by", "Ada"]).is_ok();
                        if is_after && !is_confirmed {
                            break;
                        }
                        if is_after {
                            said.push(text);
                        }
                    }
                    said
                })
            });
            let asked: Vec<_> = asked.collect();
            thread::sleep(Duration::from_millis(150));
            place.copies("b/new.dna", "a/x.dna", FILE);
            is_over.store(true, Ordering::SeqCst);
            asked.into_iter().map(|one| one.join().unwrap()).collect()
        });
        said.extend(after.into_iter().flatten());
        let refused = place.dna("a/x.dna", &["store", "show"]).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "{refused}");
        fs::rename(place.at("a/x.dna-wal"), place.at("b/kept-wal")).unwrap();
        place.holds("a/x.dna", &said);
    }
}

/// What a killed service left is beside another store now, and nothing tells whose it is but the files.
///
/// copy#R1113
#[test]
fn a_store_never_takes_the_log_of_another_one() {
    for (case, many) in [(0, 0), (1, 0), (2, 40), (3, 100)] {
        let (place, _) = Place::new();
        // The log holds the whole of the first store, or its newest part.
        if case % 2 == 1 {
            place.stop();
            place.say("a/x.dna", "log", 2).unwrap();
        }
        let other = Place::empty();
        let mut said = other.say("a/x.dna", "other", 3).unwrap();
        let found = other.dna("a/x.dna", &["view", "show", "home"]).unwrap();
        let by = &found["recording"]["by"];
        for at in 0..many {
            let text = format!("many {at}.");
            let datums: Vec<Value> = (0..20).map(|_| json!({ "content": text })).collect();
            let request = json!({ "do": "capture", "by": by, "view": "home", "datums": datums });
            other.dna("a/x.dna", &["request", &request.to_string()]).unwrap();
            said.push(text);
        }
        other.stop();
        place.kill("a/x.dna");
        fs::remove_file(place.at("a/x.dna.door")).unwrap();
        fs::copy(other.at("a/x.dna"), place.at("a/x.dna")).unwrap();
        let bytes = || {
            (
                fs::read(place.at("a/x.dna")).unwrap(),
                fs::read(place.at("a/x.dna-wal")).unwrap(),
            )
        };
        let before = bytes();
        for typed in [
            &["request", r#"{"do":"changes"}"#][..],
            &["store", "check"],
            &["datum", "add", "lost", "--by", "Ada"],
        ] {
            let refused = place.dna("a/x.dna", typed).unwrap_err();
            assert_eq!(refused["cause"], "leftovers", "{case}: {refused}");
            for says in [&*place.text("a/x.dna-wal"), "Move it away, and keep it"] {
                assert!(message(&refused).contains(says), "{case}: {refused}");
            }
        }
        controls(&place, "a/x.dna");
        assert!(bytes() == before, "{case}");
        fs::rename(place.at("a/x.dna-wal"), place.at("b/kept-wal")).unwrap();
        place.holds("a/x.dna", &said);
        let held = place
            .dna("a/x.dna", &["request", r#"{"do":"changes"}"#])
            .unwrap()
            .to_string();
        assert!(!held.contains("before 0."), "{case}");
    }
}

/// A person moves the two files that hold everything, and not the door.
///
/// copy#R1109
#[test]
fn a_store_that_came_with_its_own_log_goes_on() {
    for is_folded in [false, true] {
        let (place, mut said) = Place::new();
        if is_folded {
            place.stop();
            said.extend(place.say("a/x.dna", "newest", 3).unwrap());
        }
        place.kill("a/x.dna");
        place.moves_to_another_drive("a/x.dna", "b/x.dna", WITH_LOG);
        said.extend(place.say("b/x.dna", "after", 2).unwrap());
        place.holds("b/x.dna", &said);
    }
}

/// Another program may set the time of the file, or read the store. Neither keeps anybody from it.
///
/// R112
#[test]
fn a_store_that_another_program_touched_goes_on() {
    let (place, mut said) = Place::new();
    for round in 0..3 {
        let file = fs::OpenOptions::new().append(true).open(place.at("a/x.dna")).unwrap();
        file.set_modified(std::time::SystemTime::now() - Duration::from_secs(60 * round))
            .unwrap();
        drop(file);
        said.extend(place.say("a/x.dna", &format!("touched {round}"), 2).unwrap());
    }
    let reader = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
    reader.execute_batch("begin; select count(*) from datum").unwrap();
    said.extend(place.say("a/x.dna", "read", 2).unwrap());
    place.kill("a/x.dna");
    // The next service does not begin while somebody reads an earlier state (copy#R1116).
    let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    reader.execute_batch("commit").unwrap();
    said.extend(place.say("a/x.dna", "read after a kill", 2).unwrap());
    drop(reader);
    place.holds("a/x.dna", &said);
}

/// A program that uses DNA as a library writes to the store of a killed service, and leaves no log behind.
///
/// R112
#[test]
fn a_store_that_a_library_wrote_to_needs_no_log() {
    use dna::{ask::Network, capture::*, sqlite::Sqlite, store::Store};
    let (place, mut said) = Place::new();
    place.kill("a/x.dna");
    let mut store = Sqlite::open(&place.at("a/x.dna")).unwrap();
    let by = store.changes_before(None, 1).unwrap()[0].recording.by;
    let capture = Capture {
        datums: vec![NewDatum::saying("from a library.")],
        by: Some(by.into()),
        view: store.view_called("home").unwrap(),
        ..Default::default()
    };
    store.capture(&capture, 1).unwrap();
    drop(store);
    said.push("from a library.".into());
    assert!(!place.at("a/x.dna-wal").exists());
    place.moves("a/x.dna", "b/x.dna", FILE);
    place.holds("b/x.dna", &said);
}

/// The file is emptied while the service runs, as `>` does in a shell. What the log holds is all that is left.
///
/// copy#R1112
#[test]
fn a_file_that_was_emptied_while_its_service_runs_becomes_no_store() {
    let (place, _) = Place::new();
    fs::write(place.at("a/x.dna"), "").unwrap();
    for _ in 0..3 {
        let refused = place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "{refused}");
        assert!(message(&refused).contains(&place.text("a/x.dna-wal")), "{refused}");
    }
    assert!(fs::metadata(place.at("a/x.dna-wal")).unwrap().len() > 0);
    assert_eq!(fs::metadata(place.at("a/x.dna")).unwrap().len(), 0);
}

/// The same place, but the person deleted the store before. What is there now is another one, and it is empty.
///
/// copy#R724
#[test]
fn an_empty_file_instead_of_a_deleted_store_is_a_new_one() {
    let (place, _) = Place::new();
    fs::remove_file(place.at("a/x.dna")).unwrap();
    fs::write(place.at("a/x.dna"), "").unwrap();
    let held = place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
    assert_eq!(held["changes"], serde_json::json!([]));
}

/// What the files do not tell: a part of the log was put into the file, or the files are of two moments.
///
/// copy#R1127
#[test]
fn some_files_do_not_tell_that_something_is_missing() {
    let ways: [fn(&Place); 6] = [
        |place| {
            // The log lost its end just after a change.
            let length = fs::metadata(place.at("a/x.dna-wal")).unwrap().len();
            place.say("a/x.dna", "newest", 1).unwrap();
            place.copies("a/x.dna", "b/x.dna", WITH_LOG);
            let log = fs::OpenOptions::new().write(true).open(place.at("b/x.dna-wal"));
            log.unwrap().set_len(length).unwrap();
        },
        |place| {
            // The log lost its end inside a change.
            place.say("a/x.dna", "newest", 1).unwrap();
            place.copies("a/x.dna", "b/x.dna", WITH_LOG);
            let length = fs::metadata(place.at("b/x.dna-wal")).unwrap().len() - 100;
            let log = fs::OpenOptions::new().write(true).open(place.at("b/x.dna-wal"));
            log.unwrap().set_len(length).unwrap();
        },
        |place| {
            // Another program put a part of the log into the file.
            let reader = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
            reader.execute_batch("begin; select count(*) from datum").unwrap();
            place.say("a/x.dna", "newest", 1).unwrap();
            place.kill("a/x.dna");
            let other = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
            other
                .query_row("pragma wal_checkpoint(passive)", [], |_| Ok(()))
                .unwrap();
            place.copies("a/x.dna", "b/x.dna", FILE);
        },
        |place| {
            // Another program put a part of the log into the file, after a stop.
            let reader = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
            reader.execute_batch("begin; select count(*) from datum").unwrap();
            place.say("a/x.dna", "newest", 1).unwrap();
            place.dna("a/x.dna", &["service", "stop"]).unwrap();
            let other = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
            other
                .query_row("pragma wal_checkpoint(passive)", [], |_| Ok(()))
                .unwrap();
            place.copies("a/x.dna", "b/x.dna", FILE);
        },
        |place| {
            // The log was copied before the file.
            fs::copy(place.at("a/x.dna-wal"), place.at("b/x.dna-wal")).unwrap();
            place.say("a/x.dna", "newest", 1).unwrap();
            fs::copy(place.at("a/x.dna"), place.at("b/x.dna")).unwrap();
        },
        |place| {
            // A capture came during the move to another drive.
            place.copies("a/x.dna", "b/x.dna", WITH_LOG);
            place.say("a/x.dna", "newest", 1).unwrap();
            for ending in WITH_LOG {
                fs::remove_file(place.at(&format!("a/x.dna{ending}"))).unwrap();
            }
        },
    ];
    for (case, way) in ways.iter().enumerate() {
        let (place, _) = Place::new();
        way(&place);
        let held = place.dna("b/x.dna", &["request", r#"{"do":"changes"}"#]);
        let held = held.unwrap_or_else(|refused| panic!("{case}: {refused}")).to_string();
        assert!(
            !held.contains("newest"),
            "{case}: nothing is missing, so this showed nothing"
        );
    }
}

/// What DNA 0.1.0 captured last has no note, so the file alone opens as it is.
///
/// copy#R1127
#[test]
fn a_store_without_a_note_opens_with_what_its_file_holds() {
    let (place, said) = Place::new();
    place.stop();
    // Only the log holds this.
    place.say("a/x.dna", "newest", 2).unwrap();
    place.kill("a/x.dna");
    place.moves("a/x.dna", "b/x.dna", FILE);
    let old = rusqlite::Connection::open(place.at("b/x.dna")).unwrap();
    old.execute_batch("drop table fold").unwrap();
    drop(old);
    place.holds("b/x.dna", &said);
    let held = place
        .dna("b/x.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!(
        !held.contains("newest 1."),
        "the log was not needed, so this showed nothing"
    );
}

/// Two names of one store, and programs that begin at the same moment.
///
/// reach#R1104
#[test]
fn many_programs_that_begin_at_once_keep_one_service() {
    for _ in 0..3 {
        let (place, mut said) = Place::new();
        place.stop();
        fs::hard_link(place.at("a/x.dna"), place.at("b/x.dna")).unwrap();
        let place = &place;
        let more: Vec<Said> = thread::scope(|scope| {
            let asked = (0..8).map(|one| {
                let store = ["a/x.dna", "b/x.dna"][one % 2];
                // A refusal is fine here. What counts is that nothing which was confirmed is lost.
                scope.spawn(move || {
                    let texts = (0..3).map(|at| format!("program {one}, {at}."));
                    texts
                        .filter(|text| place.dna(store, &["datum", "add", text, "--by", "Ada"]).is_ok())
                        .collect()
                })
            });
            let asked: Vec<_> = asked.collect();
            asked.into_iter().map(|one| one.join().unwrap()).collect()
        });
        said.extend(more.into_iter().flatten());
        assert!(said.len() > 5, "nothing was confirmed");
        place.holds("a/x.dna", &said);
    }
}

/// Captures go on while the store is moved to and fro.
///
/// reach#R1103
#[test]
fn a_capture_that_is_confirmed_during_a_move_is_kept() {
    let (place, mut said) = Place::new();
    // It was at both places before, so neither gets a new store.
    for (from, to) in [("a/x.dna", "b/x.dna"), ("b/x.dna", "a/x.dna")] {
        place.moves(from, to, FILE);
        said.extend(place.say(to, &format!("in {to}"), 1).unwrap());
    }
    let (place, is_over, confirmed) = (&place, &AtomicBool::new(false), &AtomicUsize::new(0));
    let more: Vec<Said> = thread::scope(|scope| {
        let asked: Vec<_> = (0..4)
            .map(|one| {
                scope.spawn(move || {
                    let mut said = vec![];
                    for at in 0.. {
                        if is_over.load(Ordering::SeqCst) {
                            break;
                        }
                        let text = format!("program {one}, {at}.");
                        let store = ["a/x.dna", "b/x.dna"][at % 2];
                        if place.dna(store, &["datum", "add", &text, "--by", "Ada"]).is_ok() {
                            said.push(text);
                            confirmed.fetch_add(1, Ordering::SeqCst);
                        }
                    }
                    said
                })
            })
            .collect();
        // Two moves at a time, so it ends where it began. A busy machine needs more of them.
        let since = Instant::now();
        for round in 0.. {
            let is_enough = round >= 10 && confirmed.load(Ordering::SeqCst) > 20;
            if round % 2 == 0 && (is_enough || since.elapsed() > Duration::from_secs(90)) {
                break;
            }
            thread::sleep(Duration::from_millis(300));
            let (from, to) = [("a/x.dna", "b/x.dna"), ("b/x.dna", "a/x.dna")][round % 2];
            if fs::metadata(place.at(to)).is_ok() {
                is_over.store(true, Ordering::SeqCst);
                panic!("a new store is at {to}");
            }
            place.moves(from, to, FILE);
        }
        is_over.store(true, Ordering::SeqCst);
        asked.into_iter().map(|one| one.join().unwrap()).collect()
    });
    said.extend(more.into_iter().flatten());
    assert!(said.len() > 10, "only {} were confirmed", said.len());
    place.holds("a/x.dna", &said);
}

/// Nothing that a service of an earlier DNA does not know may be needed. This one does not answer, and has no door.
///
/// reach#R1107
#[test]
fn a_service_that_cannot_be_reached_is_waited_for_and_then_named() {
    let (place, mut said) = Place::new();
    let process = place.process("a/x.dna").to_string();
    let tell = |signal: &str| {
        assert!(Command::new("kill")
            .args([signal, &process])
            .status()
            .unwrap()
            .success())
    };
    tell("-STOP");
    fs::remove_file(place.at("a/x.dna.door")).unwrap();
    place.moves("a/x.dna", "b/x.dna", FILE);
    let (before, since) = (fs::read(place.at("b/x.dna")).unwrap(), Instant::now());
    let refused = place.say("b/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    assert!(since.elapsed() < Duration::from_secs(20));
    assert!(fs::read(place.at("b/x.dna")).unwrap() == before);
    let stop = format!("dna --store '{}' service stop", place.text("a/x.dna"));
    for says in [&*process, &stop] {
        assert!(message(&refused).contains(says), "{says}: {refused}");
    }
    controls(&place, "b/x.dna");
    // One that lets go in time is waited for.
    thread::scope(|scope| {
        let asked = scope.spawn(|| place.say("b/x.dna", "waited", 1));
        thread::sleep(Duration::from_secs(1));
        assert!(!asked.is_finished());
        tell("-CONT");
        said.extend(asked.join().unwrap().unwrap());
    });
    place.holds("b/x.dna", &said);
}

/// A drive that is another one than that of the temporary folder, where there is one.
///
/// copy#R1109
#[test]
fn a_store_really_moves_between_two_drives() {
    let other = Path::new("/dev/shm");
    let (place, mut said) = Place::new();
    let device = |path: &Path| fs::metadata(path).map(|path| path.dev()).ok();
    if device(other).is_none_or(|other| Some(other) == device(&place.at("a"))) {
        let _ = writeln!(std::io::stderr(), "no second drive here, so this showed nothing");
        return;
    }
    let there = tempfile::tempdir_in(other).unwrap();
    let moved = there.path().join("x.dna");
    for ending in WITH_LOG {
        let from = place.at(&format!("a/x.dna{ending}"));
        assert!(Command::new("mv")
            .arg(from)
            .arg(there.path())
            .status()
            .unwrap()
            .success());
    }
    let store = moved.to_str().unwrap();
    said.extend(place.say(store, "after", 5).unwrap());
    place.stop();
    place.dna(store, &["service", "stop"]).unwrap();
    let held = place
        .dna(store, &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    place.dna(store, &["service", "stop"]).unwrap();
    assert!(said.iter().all(|text| held.contains(text)));
}

/// The service of a deleted store goes on, and once it stopped, a log that holds something is neither thrown away nor
/// hidden by a new store.
///
/// reach#R1101, copy#R1112
#[test]
fn a_service_whose_store_was_deleted_goes_on_and_leaves_the_log() {
    for holds_captures in [true, false] {
        let (place, _) = Place::new();
        place.stop();
        place.dna("a/x.dna", &["service", "start"]).unwrap();
        if holds_captures {
            place.say("a/x.dna", "newest", 3).unwrap();
        }
        let (service, log) = (place.process("a/x.dna"), place.log("a/x.dna"));
        fs::remove_file(place.at("a/x.dna")).unwrap();
        // A file that was moved is seen within a second.
        thread::sleep(Duration::from_secs(3));
        assert_eq!(place.process("a/x.dna"), service);
        assert_eq!(place.say("a/x.dna", "lost", 1).unwrap_err()["cause"], "store-gone");
        place.dna("a/x.dna", &["service", "stop"]).unwrap();
        ends(service);
        assert_eq!(place.log("a/x.dna"), log);
        let shown = place.shown("a/x.dna", &["service"]);
        assert_eq!(shown.contains("but its log is"), holds_captures, "R1373: {shown}");
        assert_eq!(shown.contains("service start"), !holds_captures, "R1373: {shown}");
        let begins = place.dna("a/x.dna", &["view", "add", "home", "--by", "Ada"]);
        if holds_captures {
            assert!(log > 0);
            assert_eq!(begins.unwrap_err()["cause"], "leftovers");
            assert_eq!(place.log("a/x.dna"), log);
            assert!(fs::metadata(place.at("a/x.dna")).is_err());
        } else {
            begins.unwrap();
        }
    }
}

/// The file of a store is gone, and something of it is left. A command that does not say who acts tells that, as one that
/// says it does, and offers no `init`, which would be refused.
///
/// reach#R1184
#[test]
fn a_store_whose_file_is_gone_is_not_told_as_new() {
    type Goes = fn(&Place);
    let ways: [(Goes, &str); 3] = [
        (
            |place| {
                let process = place.process("a/x.dna");
                place.moves("a/x.dna", "b/x.dna", FILE);
                ends(process);
            },
            "store-moved",
        ),
        (|place| fs::remove_file(place.at("a/x.dna")).unwrap(), "store-gone"),
        (
            |place| {
                place.kill("a/x.dna");
                place.moves("a/x.dna", "b/x.dna", FILE);
            },
            "leftovers",
        ),
    ];
    for (goes, cause) in ways {
        let (place, _) = Place::new();
        goes(&place);
        let refused = place.dna("a/x.dna", &["init", "--by", "Ada"]).unwrap_err();
        assert_eq!(refused["cause"], cause, "{refused}");
        let told = place.dna("a/x.dna", &["datum", "add", "x"]).unwrap_err();
        assert_eq!(told, refused, "R1184: {cause}");
        assert!(!place.at("a/x.dna").exists(), "R1184: {cause}");
    }
    // The same where no store can be: in a folder that is not there.
    let place = Place::empty();
    let refused = place.dna("no/x.dna", &["init", "--by", "Ada"]).unwrap_err();
    let told = place.dna("no/x.dna", &["datum", "add", "x"]).unwrap_err();
    assert_eq!(told, refused, "R1184");
}

/// A service that was stopped leaves its lock and an empty log. Without the file, a new store can be made there.
///
/// reach#R1184
#[test]
fn a_store_that_was_deleted_after_its_service_stopped_can_be_new() {
    let (place, _) = Place::new();
    place.dna("a/x.dna", &["service", "stop"]).unwrap();
    fs::remove_file(place.at("a/x.dna")).unwrap();
    assert!(place.at("a/x.dna.lock").exists());
    let shown = place.shown("a/x.dna", &["service"]);
    assert!(
        shown.contains("service start") && !shown.contains("trouble"),
        "R1373: {shown}"
    );
    let told = place.dna("a/x.dna", &["datum", "add", "x"]).unwrap_err();
    assert!(message(&told).contains("has no view yet"), "R1184: {told}");
    assert!(!place.at("a/x.dna").exists(), "R1184: it makes no file");
    place.dna("a/x.dna", &["init", "--by", "Ada"]).unwrap();
}
