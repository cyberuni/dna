//! What another program shares with DNA, and who waits for whom.

use super::{any_order, place::*};
use rusqlite::Connection;
use serde_json::json;
use std::{
    fs,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant, SystemTime},
};

fn reads(place: &Place, store: &str) -> Connection {
    let reader = Connection::open(place.at(store)).unwrap();
    reader.execute_batch("begin; select count(*) from datum").unwrap();
    reader
}

fn by(place: &Place, store: &str) -> String {
    let found = place.dna(store, &["view", "show", "home"]).unwrap();
    found["recording"]["by"].as_str().unwrap().into()
}

fn touches(place: &Place, store: &str) {
    let file = fs::OpenOptions::new().append(true).open(place.at(store)).unwrap();
    file.set_modified(SystemTime::now() - Duration::from_secs(60)).unwrap();
}

/// Many datums in one capture.
fn fills(place: &Place, store: &str, many: usize, long: usize) {
    let long = "x".repeat(long);
    let datums: Vec<_> = (0..many)
        .map(|at| json!({ "content": format!("{at} {long}") }))
        .collect();
    let request = json!({ "do": "capture", "by": by(place, store), "view": "home", "datums": datums }).to_string();
    fs::write(place.at("request"), request).unwrap();
    let mut fill = Command::new(env!("CARGO_BIN_EXE_dna"));
    fill.arg("--store").arg(place.at(store)).args(["request", "-"]);
    fill.stdin(fs::File::open(place.at("request")).unwrap())
        .stdout(Stdio::null());
    assert!(fill.status().unwrap().success());
}

/// SQLite finds what the programs share by its name. Once another file has that name, a program that opens the store knows
/// nothing of what the service writes, and the next one would write over it.
///
/// reach#R1119
#[test]
fn nothing_is_confirmed_that_another_program_would_not_know() {
    for (is_older, is_killed) in [(false, false), (false, true), (true, false), (true, true)] {
        let case = format!("an older one: {is_older}, killed: {is_killed}");
        let (place, mut said) = Place::new();
        let other = if is_older {
            // One that another program had open when it was at another place.
            place.copies("a/x.dna", "b/x.dna", WITH_LOG);
            let other = Connection::open(place.at("b/x.dna")).unwrap();
            other.query_row("select count(*) from datum", [], |_| Ok(())).unwrap();
            place.moves("b/x.dna", "a/x.dna", &["-shm"]);
            other
        } else {
            fs::remove_file(place.at("a/x.dna-shm")).unwrap();
            let other = Connection::open(place.at("a/x.dna")).unwrap();
            other.query_row("select count(*) from datum", [], |_| Ok(())).unwrap();
            other
        };
        let two = place.say("a/x.dna", "two", 1);
        said.extend(two.unwrap_or_default());
        if is_killed {
            // It can have ended by itself.
            let process = place.process("a/x.dna").to_string();
            let _ = Command::new("kill")
                .args(["-9", &process])
                .stderr(Stdio::null())
                .status();
            ends(process.parse().unwrap());
        } else {
            touches(&place, "a/x.dna");
            said.extend(place.say("a/x.dna", "three", 1).unwrap_or_default());
        }
        match place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]) {
            Ok(held) => {
                let held = held.to_string();
                let lost: Vec<_> = said.iter().filter(|text| !held.contains(text.as_str())).collect();
                assert!(lost.is_empty(), "{case}: {lost:?} lost without a word");
            }
            Err(refused) => assert_eq!(refused["cause"], "in-use", "{case}: {refused}"),
        }
        drop(other);
        place.holds("a/x.dna", &said);
    }
}

/// What the programs of another store share was put beside this one. SQLite reads the log by it, and the log seems to be
/// another one. Nobody is told to move away the right log.
///
/// reach#R1120
#[test]
fn a_log_is_not_judged_by_what_another_store_shares() {
    let (place, mut said) = Place::new();
    place.stop();
    said.extend(place.say("a/x.dna", "newest", 2).unwrap());
    place.dna("b/x.dna", &["view", "add", "home", "--by", "Ada"]).unwrap();
    place.say("b/x.dna", &"y".repeat(20_000), 9).unwrap();
    let other = Connection::open(place.at("b/x.dna")).unwrap();
    other.query_row("select count(*) from datum", [], |_| Ok(())).unwrap();
    place.kill("a/x.dna");
    place.kill("b/x.dna");
    place.moves("b/x.dna", "a/x.dna", &["-shm"]);
    let refused = place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    drop(other);
    place.holds("a/x.dna", &said);
}

/// `cp` writes the log of another store into the one that a service has open. Nothing of it gets into the store.
///
/// copy#R724
#[test]
fn a_log_that_was_written_over_goes_into_no_store() {
    for is_moved in [true, false] {
        let (place, said) = Place::new();
        place.dna("b/x.dna", &["view", "add", "home", "--by", "Ada"]).unwrap();
        place.say("b/x.dna", "other", 5).unwrap();
        let service = place.process("a/x.dna");
        let store = if is_moved { "c/x.dna" } else { "a/x.dna" };
        if is_moved {
            fs::create_dir(place.at("c")).unwrap();
            place.moves("a/x.dna", store, FILE);
        }
        place.copies("b/x.dna", "a/x.dna", &["-wal"]);
        if !is_moved {
            let _ = place.dna(store, &["service", "stop"]);
        }
        ends(service);
        match place.dna(store, &["request", r#"{"do":"changes"}"#]) {
            Ok(held) => {
                let held = held.to_string();
                assert!(!held.contains("other"), "it holds what is of another store");
                assert!(
                    said.iter().all(|text| held.contains(text)),
                    "it lacks something without a word"
                );
            }
            Err(refused) => assert_eq!(refused["cause"], "leftovers", "{refused}"),
        }
    }
}

/// Whoever asks in that time gets nothing of the other store either.
///
/// copy#R724
#[test]
fn questions_show_nothing_of_a_log_that_was_written_over() {
    let (place, _) = Place::new();
    place.dna("b/x.dna", &["view", "add", "home", "--by", "Ada"]).unwrap();
    place.say("b/x.dna", "other", 12).unwrap();
    place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
    place.copies("b/x.dna", "a/x.dna", &["-wal"]);
    let since = Instant::now();
    while since.elapsed() < Duration::from_secs(8) {
        match place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]) {
            Ok(held) => assert!(!held.to_string().contains("other"), "{:?}: {held}", since.elapsed()),
            Err(refused) => {
                let causes = ["leftovers", "in-use", "result-not-known"];
                assert!(
                    causes.iter().any(|cause| refused["cause"] == *cause),
                    "{:?}: {refused}",
                    since.elapsed()
                );
            }
        }
    }
}

/// A copy that is refused leaves nothing to clear up, so nobody waits for that.
///
/// copy#R1116
#[test]
fn a_copy_that_was_refused_holds_nobody_up() {
    let (place, mut said) = Place::new();
    let by = by(&place, "a/x.dna");
    place.stop();
    let reader = reads(&place, "a/x.dna");
    let to = place.text("b/k.dna");
    let refused = place.dna("a/x.dna", &["store", "copy", &to, "--by", &by]).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    // Of several causes, the author and a bad place come before the program that reads, and what is at the place after it.
    fs::write(place.at("b/k.dna"), "something").unwrap();
    let nowhere = place.text("none/k.dna");
    let causes = [
        (&*format!("{by}99"), &to, "not-held"),
        (&*by, &nowhere, "bad-location"),
        (&*by, &to, "in-use"),
    ];
    for (author, to, cause) in causes {
        let refused = place
            .dna("a/x.dna", &["store", "copy", to, "--by", author])
            .unwrap_err();
        assert_eq!(refused["cause"], cause, "{refused}");
    }
    for _ in 0..3 {
        let asked = Instant::now();
        place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
        assert!(asked.elapsed() < Duration::from_secs(2), "{:?}", asked.elapsed());
    }
    let asked = Instant::now();
    let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    assert!(asked.elapsed() < Duration::from_secs(8), "{:?}", asked.elapsed());
    drop(reader);
    said.extend(place.say("a/x.dna", "after", 1).unwrap());
    place.holds("a/x.dna", &said);
}

/// Something of a copy is left from a service that was killed, and another program reads. It is cleared up once it can be.
///
/// copy#R711, copy#R721, copy#R1116
#[test]
fn what_is_left_of_a_copy_holds_nobody_up() {
    use dna::store::Store;
    let (place, mut said) = Place::new();
    place.kill("a/x.dna");
    let mut store = dna::sqlite::Sqlite::open_alone(&place.at("a/x.dna"), &|| true, false).unwrap();
    let by = store.changes_before(None, 1).unwrap()[0].recording.by;
    let request = dna::copy::Request {
        place: place.at("b/k.dna"),
        by,
        why: None,
    };
    let begun = store.begin_copy(&request, 0).unwrap();
    let (token, record) = (begun.token.clone(), begun.record);
    drop((begun, store));
    // This is what the copy wrote so far.
    let part = place.at(&format!("b/k.dna.copying-{token}"));
    let written = || fs::write(&part, "a part").unwrap();
    let is_left = || part.exists();
    let naming = |store| {
        let held = place.dna(store, &["request", r#"{"do":"changes"}"#]).unwrap();
        // What withdraws the record is something more that names it.
        held.to_string().matches(&format!("/{record}\"]")).count()
    };
    written();
    let reader = reads(&place, "a/x.dna");
    let first = naming("a/x.dna");
    for _ in 0..3 {
        let asked = Instant::now();
        place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
        assert!(asked.elapsed() < Duration::from_secs(3), "{:?}", asked.elapsed());
    }
    assert!(is_left());
    let before = naming("a/x.dna");
    assert_eq!(before, first);
    // A store that a person copied by hand meanwhile has the note of it too.
    place.copies("a/x.dna", "b/x.dna", WITH_LOG);
    drop(reader);
    said.extend(place.say("a/x.dna", "after", 1).unwrap());
    assert!(!is_left());
    assert!(naming("a/x.dna") > before);
    place.holds("a/x.dna", &said);
    written();
    place.dna("b/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
    assert!(!is_left());
}

/// A copy reads for as long as it is written, and so does a slow question. Meanwhile an erasure wants the log empty, or the
/// log gets long. The other questions are answered as ever.
///
/// copy#R1116
#[test]
fn questions_do_not_wait_for_a_slow_one() {
    use dna::{
        ask::Network,
        capture::*,
        forget::{Request, What},
        sqlite::Sqlite,
        store::Store,
    };
    let place = Place::empty();
    place.stop();
    let mut store = Sqlite::open_alone(&place.at("a/x.dna"), &|| true, false).unwrap();
    let by = store.changes_before(None, 1).unwrap()[0].recording.by;
    let home = store.view_called("home").unwrap();
    let capture = |text: String| Capture {
        datums: vec![NewDatum::saying(&*text)],
        by: Some(by.into()),
        view: home,
        ..Default::default()
    };
    let gone = store.capture(&capture("gone".into()), 1).unwrap().datums[0].id;
    let (slow, quick) = (store.open_again().unwrap(), store.open_again().unwrap());
    let is_over = &AtomicBool::new(false);
    let slowest = thread::scope(|scope| {
        scope.spawn(move || {
            let waits = || {
                while !is_over.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(5))
                }
            };
            slow.at_one_moment(|slow| (slow.last().unwrap(), waits())).unwrap();
        });
        let asks = scope.spawn(move || {
            let mut slowest = Duration::ZERO;
            while !is_over.load(Ordering::SeqCst) {
                let asked = Instant::now();
                quick.at_one_moment(|quick| quick.last().unwrap()).unwrap();
                slowest = slowest.max(asked.elapsed());
                thread::sleep(Duration::from_millis(1));
            }
            slowest
        });
        thread::sleep(Duration::from_millis(100));
        let request = Request {
            datums: vec![gone],
            by,
            why: None,
            fields: vec![],
            view: None,
            what: What::Content,
        };
        assert!(
            store.erase(&request, 2).unwrap().pending,
            "nobody was slow, so this showed nothing"
        );
        for at in 0..3 {
            store
                .capture(&capture(format!("{at} {}", "y".repeat(20_000_000))), 3)
                .unwrap();
        }
        is_over.store(true, Ordering::SeqCst);
        asks.join().unwrap()
    });
    assert!(slowest < Duration::from_secs(1), "{slowest:?}");
}

/// The first change of a service needs that nobody of it reads. A long question is broken off for it, and asked again.
///
/// copy#R1116
#[test]
fn the_first_change_does_not_wait_for_a_long_question() {
    use dna::{ask::Network, capture::*, sqlite::Sqlite, store::Store};
    let place = Place::empty();
    place.stop();
    let mut store = Sqlite::open_alone(&place.at("a/x.dna"), &|| true, false).unwrap();
    let by = store.changes_before(None, 1).unwrap()[0].recording.by;
    let capture = Capture {
        datums: vec![NewDatum::saying("new")],
        by: Some(by.into()),
        view: store.view_called("home").unwrap(),
        ..Default::default()
    };
    let slow = store.open_again().unwrap();
    let (tell, told) = std::sync::mpsc::channel();
    thread::scope(|scope| {
        let asks = scope.spawn(move || {
            let mut rounds = 0;
            let ask = |slow: &Sqlite| {
                rounds += 1;
                tell.send(()).unwrap();
                let begun = Instant::now();
                // What breaks off is not regarded, as some questions do.
                while rounds == 1 && begun.elapsed() < Duration::from_secs(20) && slow.last().is_ok() {}
                slow.last().ok()
            };
            let last = slow.at_one_moment(ask).unwrap();
            assert!(last.is_some(), "nothing of what was broken off is told");
            rounds
        });
        told.recv().unwrap();
        let begun = Instant::now();
        store.capture(&capture, 1).unwrap();
        assert!(begun.elapsed() < Duration::from_secs(5), "{:?}", begun.elapsed());
        assert_eq!(asks.join().unwrap(), 2, "it was asked again");
    });
    // A later change breaks no question off, and waits for none.
    let slow = store.open_again().unwrap();
    let (is_over, rounds) = (&AtomicBool::new(false), &AtomicUsize::new(0));
    thread::scope(|scope| {
        scope.spawn(move || {
            let ask = |slow: &Sqlite| {
                rounds.fetch_add(1, Ordering::SeqCst);
                while !is_over.load(Ordering::SeqCst) {
                    slow.last().unwrap();
                }
            };
            slow.at_one_moment(ask).unwrap();
        });
        while rounds.load(Ordering::SeqCst) == 0 {
            thread::sleep(Duration::from_millis(1));
        }
        let begun = Instant::now();
        let all: Vec<_> = (2..5).map(|at| store.capture(&capture, at)).collect();
        let took = begun.elapsed();
        is_over.store(true, Ordering::SeqCst);
        assert!(
            all.iter().all(Result::is_ok) && took < Duration::from_secs(5),
            "{took:?}"
        );
    });
    assert_eq!(rounds.load(Ordering::SeqCst), 1, "it went on as it began");
}

/// A store that nothing was written to since it was opened, and something to capture.
fn unwritten(place: &Place) -> (dna::sqlite::Sqlite, dna::capture::Capture) {
    use dna::{ask::Network, capture::*, sqlite::Sqlite, store::Store};
    place.stop();
    let store = Sqlite::open_alone(&place.at("a/x.dna"), &|| true, false).unwrap();
    let by = store.changes_before(None, 1).unwrap()[0].recording.by;
    let capture = Capture {
        datums: vec![NewDatum::saying("new")],
        by: Some(by.into()),
        view: store.view_called("home").unwrap(),
        ..Default::default()
    };
    (store, capture)
}

/// Asks a question that takes so long, and gives how often it was begun.
fn asks_for(slow: &dna::sqlite::Sqlite, long: Duration, begun: &AtomicUsize) -> usize {
    use dna::ask::Network;
    let mut rounds = 0;
    let ask = |slow: &dna::sqlite::Sqlite| {
        rounds += 1;
        begun.fetch_add(1, Ordering::SeqCst);
        let since = Instant::now();
        while since.elapsed() < long && slow.last().is_ok() {}
    };
    slow.at_one_moment(ask).unwrap();
    rounds
}

/// Another program kept the log out of the file at the first change, and questions overlap all the time. The next change
/// does not wait for a moment without any.
///
/// copy#R1116
#[test]
fn a_change_after_another_program_read_does_not_wait_for_questions_that_overlap() {
    use dna::store::Store;
    let place = Place::empty();
    let (mut store, capture) = unwritten(&place);
    let reader = any_order::reads(&place.at("a/x.dna"), true);
    assert!(
        store.capture(&capture, 1).is_err(),
        "nobody read, so this showed nothing"
    );
    let (is_over, begun) = (&AtomicBool::new(false), &AtomicUsize::new(0));
    thread::scope(|scope| {
        let all: Vec<_> = [1700, 2000, 2300]
            .map(|long| {
                let slow = store.open_again().unwrap();
                scope.spawn(move || {
                    let mut most = 0;
                    while !is_over.load(Ordering::SeqCst) {
                        most = most.max(asks_for(&slow, Duration::from_millis(long), begun));
                    }
                    most
                })
            })
            .into();
        while begun.load(Ordering::SeqCst) < 3 {
            thread::sleep(Duration::from_millis(1));
        }
        any_order::ends_reading(reader);
        let since = Instant::now();
        let done = store.capture(&capture, 2);
        let took = since.elapsed();
        is_over.store(true, Ordering::SeqCst);
        let most = all.into_iter().map(|one| one.join().unwrap()).max();
        assert!(done.is_ok() && took < Duration::from_secs(5), "{done:?} after {took:?}");
        assert_eq!(most, Some(2), "each was broken off once at most");
    });
}

/// The questions gave way, and then another program kept the log out of the file. The changes that try again break none off,
/// or a long one would never be answered.
///
/// copy#R1116
#[test]
fn changes_that_try_again_break_no_question_off() {
    use dna::store::Store;
    let place = Place::empty();
    let (mut store, capture) = unwritten(&place);
    let (first, slow) = (store.open_again().unwrap(), store.open_again().unwrap());
    let (is_asked, is_read) = (&AtomicBool::new(false), &AtomicBool::new(false));
    let reader = thread::scope(|scope| {
        scope.spawn(move || {
            // It asks SQLite nothing, so it cannot be broken off, and the change waits for it.
            let ask = |_: &dna::sqlite::Sqlite| {
                is_asked.store(true, Ordering::SeqCst);
                while !is_read.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(1));
                }
            };
            first.at_one_moment(ask).unwrap();
        });
        while !is_asked.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(1));
        }
        let change = scope.spawn(|| store.capture(&capture, 1).is_err());
        thread::sleep(Duration::from_millis(500));
        let reader = any_order::reads(&place.at("a/x.dna"), true);
        is_read.store(true, Ordering::SeqCst);
        assert!(change.join().unwrap(), "nobody read, so this showed nothing");
        reader
    });
    let begun = &AtomicUsize::new(0);
    thread::scope(|scope| {
        let asks = scope.spawn(move || asks_for(&slow, Duration::from_secs(2), begun));
        while begun.load(Ordering::SeqCst) == 0 {
            thread::sleep(Duration::from_millis(1));
        }
        any_order::ends_reading(reader);
        store.capture(&capture, 2).unwrap();
        assert_eq!(asks.join().unwrap(), 1, "it was broken off");
    });
}

/// The log is long, and another program reads one state all the time. DNA waits for it once, and then captures go on.
///
/// copy#R1116
#[test]
fn captures_do_not_wait_each_time_for_a_program_that_reads() {
    let (place, said) = Place::new();
    let reader = reads(&place, "a/x.dna");
    fills(&place, "a/x.dna", 12_000, 2000);
    let times: Vec<_> = (0..6)
        .map(|at| {
            let asked = Instant::now();
            place.say("a/x.dna", &format!("long {at}"), 1).unwrap();
            asked.elapsed()
        })
        .collect();
    let slow = times.iter().filter(|time| **time > Duration::from_secs(3)).count();
    assert!(slow <= 1, "{times:?}");
    drop(reader);
    place.holds("a/x.dna", &said);
}

/// Whoever gets the file of a store does not learn from it where it was.
///
/// decisions#D158
#[test]
fn a_store_that_nobody_uses_does_not_tell_where_it_was() {
    let (place, _) = Place::new();
    let folder = place.text("a");
    let has = || {
        let file = fs::read(place.at("a/x.dna")).unwrap();
        file.windows(folder.len()).any(|part| part == folder.as_bytes())
    };
    assert!(has(), "it is needed while the log is, so this showed nothing");
    place.stop();
    assert!(!has());
}
