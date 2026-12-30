//! What DNA, SQLite, other programs and a person leave beside a store, or do to it at a bad moment.

use super::place::*;
use rusqlite::Connection;
use std::{
    fs,
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, Instant},
};

/// Another program that is in the middle of reading a store. The file must not be opened here in any other way until it is
/// dropped, because that would let go of its locks.
fn reads(place: &Place, store: &str) -> Connection {
    let reader = Connection::open(place.at(store)).unwrap();
    reader.execute_batch("begin; select count(*) from datum").unwrap();
    reader
}

/// Refused, and once a person did what is said, it holds what was in the file.
fn lacks_its_log(place: &Place, store: &str, said: &Said) {
    let refused = place.dna(store, &["request", r#"{"do":"changes"}"#]).unwrap_err();
    assert_eq!(refused["cause"], "leftovers", "{refused}");
    assert!(message(&refused).contains("lacks its newest captures"), "{refused}");
    assert!(!message(&refused).to_lowercase().contains("remove"), "{refused}");
    place.does_what_it_says(&refused);
    place.holds(store, said);
}

/// The end of a service is held up by a reader, or cut short. What comes after it is as safe as before.
///
/// copy#R1108, copy#R1116
#[test]
fn an_end_that_failed_leaves_the_note() {
    let (place, said) = Place::new();
    place.stop();
    place.say("a/x.dna", "newest", 1).unwrap();
    let reader = reads(&place, "a/x.dna");
    place.dna("a/x.dna", &["service", "stop"]).unwrap();
    drop(reader);
    place.say("a/x.dna", "newest", 5).unwrap();
    place.kill("a/x.dna");
    place.moves("a/x.dna", "b/x.dna", FILE);
    lacks_its_log(&place, "b/x.dna", &said);
    thread::scope(|scope| {
        for at in 0..24 {
            scope.spawn(move || {
                let (place, _) = Place::new();
                thread::scope(|scope| {
                    let stop = scope.spawn(|| place.dna("a/x.dna", &["service", "stop"]));
                    thread::sleep(Duration::from_millis(300 + at));
                    let door = fs::read(place.at("a/x.dna.door")).unwrap_or_default();
                    if let Ok(door) = serde_json::from_slice::<serde_json::Value>(&door) {
                        let mut kill = Command::new("kill");
                        kill.args(["-9", &door["process"].to_string()]);
                        let _ = kill.stderr(std::process::Stdio::null()).status();
                    }
                    let _ = stop.join();
                });
                place.say("a/x.dna", "newest", 5).unwrap();
                place.kill("a/x.dna");
                place.moves("a/x.dna", "b/x.dna", FILE);
                let refused = place.dna("b/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap_err();
                assert_eq!(refused["cause"], "leftovers", "{refused}");
                // The log that it names is there.
                place.moves("a/x.dna", "b/x.dna", &["-wal"]);
                let held = place
                    .dna("b/x.dna", &["request", r#"{"do":"changes"}"#])
                    .unwrap()
                    .to_string();
                assert!(held.contains("newest 4.") && held.contains("before 4."));
            });
        }
    });
}

/// SQLite itself can copy a store that is in use, and that copy lacks nothing.
///
/// copy#R1117
#[test]
fn a_whole_copy_by_another_program_opens() {
    let (place, said) = Place::new();
    let to = place.text("b/vacuum.dna");
    let from = Connection::open(place.at("a/x.dna")).unwrap();
    from.execute("vacuum into ?", [&to]).unwrap();
    let is_told = None::<fn(rusqlite::backup::Progress)>;
    from.backup("main", place.at("b/backup.dna"), is_told).unwrap();
    drop(from);
    // A program that reads the store of a killed service puts the log into the file when it ends, and removes it.
    place.kill("a/x.dna");
    let other = Connection::open(place.at("a/x.dna")).unwrap();
    other.query_row("select count(*) from datum", [], |_| Ok(())).unwrap();
    drop(other);
    assert!(!place.at("a/x.dna-wal").exists());
    for store in ["b/vacuum.dna", "b/backup.dna", "a/x.dna"] {
        place.holds(store, &said);
    }
}

/// The copy by hand is all that is left. The store that is at the old place now is another one.
///
/// copy#R1109
#[test]
fn a_copy_that_is_the_only_one_left_is_never_to_be_removed() {
    let (place, said) = Place::new();
    place.stop();
    place.say("a/x.dna", "newest", 3).unwrap();
    place.copies("a/x.dna", "b/backup.dna", FILE);
    // While its store is there, the whole copy that it names can be made.
    let refused = place.dna("b/backup.dna", &["store", "show"]).unwrap_err();
    let copy = commands(&refused)[0].replace("<new file>", &place.text("b/whole.dna"));
    let found = place.dna("a/x.dna", &["view", "show", "home"]).unwrap();
    runs(&format!("{copy} --by {}", found["recording"]["by"]));
    let held = place
        .dna("b/whole.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!(held.contains("newest 2."));
    place.kill("a/x.dna");
    fs::remove_dir_all(place.at("a")).unwrap();
    fs::create_dir(place.at("a")).unwrap();
    place.dna("a/x.dna", &["view", "add", "home", "--by", "Ada"]).unwrap();
    place.say("a/x.dna", "of another", 2).unwrap();
    let refused = place.dna("b/backup.dna", &["store", "show"]).unwrap_err();
    assert!(!message(&refused).contains("store copy"), "{refused}");
    lacks_its_log(&place, "b/backup.dna", &said);
}

/// An older copy is put over a store, whose log goes on from a later state.
///
/// copy#R1113
#[test]
fn an_older_copy_is_never_mixed_with_a_later_log() {
    for wait in [None, Some(0), Some(1500)] {
        let (place, said) = Place::new();
        place.stop();
        place.copies("a/x.dna", "b/bak.dna", FILE);
        place.say("a/x.dna", "later", 60).unwrap();
        let kill = || place.kill("a/x.dna");
        if let Some(wait) = wait {
            let service = place.process("a/x.dna");
            place.copies("b/bak.dna", "a/x.dna", FILE);
            thread::sleep(Duration::from_millis(wait));
            let mut kill = Command::new("kill");
            kill.args(["-9", &service.to_string()]);
            let _ = kill.stderr(std::process::Stdio::null()).status();
            ends(service);
        } else {
            kill();
            place.copies("b/bak.dna", "a/x.dna", FILE);
        }
        let refused = place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "{wait:?}: {refused}");
        assert!(message(&refused).contains("Move it away, and keep it"), "{refused}");
        fs::rename(place.at("a/x.dna-wal"), place.at("b/kept-wal")).unwrap();
        place.holds("a/x.dna", &said);
    }
}

/// `cp -r` copies the door of the service too, which leads to the store that was copied.
///
/// reach#R1118
#[test]
fn a_copy_of_a_folder_is_a_store_of_its_own() {
    let (place, mut said) = Place::new();
    let mut copy = Command::new("cp");
    copy.arg("-r").args([place.at("a"), place.at("c")]);
    assert!(copy.status().unwrap().success());
    let told = place.dna("c/x.dna", &["service"]).unwrap();
    assert_eq!(told["running"], false, "{told}");
    let before = said.clone();
    said.extend(place.say("c/x.dna", "in the copy", 5).unwrap());
    let held = place
        .dna("a/x.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!(!held.contains("in the copy"));
    assert!(before.iter().all(|text| held.contains(text)));
    place.kill("a/x.dna");
    fs::remove_dir_all(place.at("a")).unwrap();
    place.holds("c/x.dna", &said);
}

/// The files that a store left at another place come back with it, over those of the service that runs.
///
/// reach#R1119
#[test]
fn a_move_that_is_undone_at_once_keeps_nobody_away() {
    let (place, mut said) = Place::new();
    place.moves("a/x.dna", "b/x.dna", FILE);
    said.extend(place.say("b/x.dna", "moved", 3).unwrap());
    let service = place.process("b/x.dna");
    place.moves("b/x.dna", "a/x.dna", WITH_LOG);
    for file in fs::read_dir(place.at("a")).unwrap().flatten() {
        fs::rename(file.path(), place.at("b").join(file.file_name())).unwrap();
    }
    said.extend(place.say("b/x.dna", "back", 5).unwrap());
    ends(service);
    place.holds("b/x.dna", &said);
}

/// Any program may read a store, also in the middle of a transaction, and at a place that the store was moved to.
///
/// reach#R1120
#[test]
fn a_program_that_reads_keeps_nobody_from_a_store() {
    for (is_reading, is_moved) in [(false, false), (true, false), (false, true), (true, true)] {
        // When DNA waits for that program, it does so for 5 seconds each time. A Mac with much to do can take as long to
        // tell which programs have the store open, but not three times in a row.
        let mut took = (0..3).map(|_| goes_on_beside_one_that_reads(is_reading, is_moved));
        let is_quick = took.any(|took| took < Duration::from_secs(5));
        assert!(is_quick, "{is_reading}, {is_moved}");
    }
}

/// How long a question and three captures took.
fn goes_on_beside_one_that_reads(is_reading: bool, is_moved: bool) -> Duration {
    let (place, mut said) = Place::new();
    place.kill("a/x.dna");
    let reader = reads(&place, "a/x.dna");
    if !is_reading {
        reader.execute_batch("commit").unwrap();
    }
    let store = if is_moved { "b/x.dna" } else { "a/x.dna" };
    if is_moved {
        place.moves("a/x.dna", store, WITH_LOG);
    }
    let since = Instant::now();
    let held = place
        .dna(store, &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    let mut took = since.elapsed();
    assert!(said.iter().all(|text| held.contains(text)));
    if is_reading && !is_moved {
        // An older copy of the log would fit the note that is in the file (copy#R1116).
        let refused = place.say(store, "lost", 1).unwrap_err();
        assert_eq!(refused["cause"], "in-use", "{refused}");
    } else {
        said.extend(place.say(store, "read", 3).unwrap());
        took = since.elapsed();
    }
    place.kill(store);
    drop(reader);
    place.holds(store, &said);
    took
}

/// A copy of the log from before the last captures is beside the store, and goes on from it as well.
///
/// copy#R1121
#[test]
fn a_log_that_was_left_behind_is_not_forgotten_for_an_older_one() {
    for is_moved in [true, false] {
        let (place, mut said) = Place::new();
        for ending in WITH_LOG {
            fs::copy(
                place.at(&format!("a/x.dna{ending}")),
                place.at(&format!("b/x.dna{ending}")),
            )
            .unwrap();
        }
        let copied = said.clone();
        said.extend(place.say("a/x.dna", "later", 3).unwrap());
        place.kill("a/x.dna");
        // The one at the old place is moved here, or to a third place. The files here are the same in both cases.
        place.moves("a/x.dna", if is_moved { "b/x.dna" } else { "kept" }, FILE);
        let files = ["b/x.dna", "b/x.dna-wal", "a/x.dna-wal"];
        let bytes = || files.map(|file| fs::read(place.at(file)).unwrap());
        let before = bytes();
        let refused = place.dna("b/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "{refused}");
        for log in &files[1..] {
            assert!(message(&refused).contains(&place.text(log)), "{refused}");
        }
        controls(&place, "b/x.dna");
        assert!(bytes() == before, "{is_moved}");
        if is_moved {
            place.moves("b/x.dna", "older", &["-wal"]);
            place.moves("a/x.dna", "b/x.dna", &["-wal"]);
            place.holds("b/x.dna", &said);
        } else {
            place.does_what_it_says(&refused);
            place.holds("b/x.dna", &copied);
        }
    }
}

/// A service was killed after SQLite began the log anew, and before the first change was in it. What the log held before is
/// still after its head, under a number that has nothing to do with the new one.
///
/// copy#R1109
#[test]
fn a_log_that_only_began_is_not_taken_for_another_one() {
    let (place, said) = Place::new();
    place.stop();
    place.say("a/x.dna", "cut", 1).unwrap();
    place.kill("a/x.dna");
    let [file, log] = ["a/x.dna", "a/x.dna-wal"].map(|file| fs::read(place.at(file)).unwrap());
    let size = u32::from_be_bytes(log[8..12].try_into().unwrap()) as usize;
    let mut notes = file.chunks_exact(size);
    let note = notes.find(|part| part.windows(5).any(|word| word == b"fold:")).unwrap();
    let mut older = [0; 24];
    older[8..16].copy_from_slice(&[7; 8]);
    fs::write(place.at("a/x.dna-wal"), [&log[..32], &older, note].concat()).unwrap();
    place.holds("a/x.dna", &said);
}

/// SQLite takes the size of a store from what the programs share. With an older size it writes over the store.
///
/// reach#R1120
#[test]
fn a_program_that_knows_an_older_size_is_named_until_it_ends() {
    let (place, mut said) = Place::new();
    let reader = reads(&place, "a/x.dna");
    reader.execute_batch("commit").unwrap();
    // Everything is in the file then, and what the programs share still has the size.
    place.dna("a/x.dna", &["service", "stop"]).unwrap();
    place.moves("a/x.dna", "b/x.dna", WITH_LOG);
    let long = "x".repeat(50_000);
    said.extend(place.say("b/x.dna", &long, 4).unwrap());
    place.dna("b/x.dna", &["service", "stop"]).unwrap();
    place.moves("b/x.dna", "a/x.dna", WITH_LOG);
    let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    assert!(message(&refused).contains(&std::process::id().to_string()), "{refused}");
    drop(reader);
    said.extend(place.say("a/x.dna", "after", 1).unwrap());
    place.holds("a/x.dna", &said);
}

/// While another program reads, the file cannot say that it needs its log. So nothing is confirmed before it does.
///
/// copy#R1116
#[test]
fn a_capture_that_could_be_lost_is_refused() {
    let (place, mut said) = Place::new();
    place.stop();
    let reader = reads(&place, "a/x.dna");
    let held = place
        .dna("a/x.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!(said.iter().all(|text| held.contains(text)), "questions are answered");
    let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    assert!(message(&refused).contains(&std::process::id().to_string()), "{refused}");
    // What it says to do.
    drop(reader);
    said.extend(place.say("a/x.dna", "kept", 1).unwrap());
    let held = place
        .dna("a/x.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!(!held.contains("lost 0."));
    place.holds("a/x.dna", &said);
}

/// Questions that come all the time do not keep the note out of the file.
///
/// copy#R1116
#[test]
fn the_first_capture_is_as_safe_as_the_others() {
    let (place, said) = Place::new();
    for round in 0..8 {
        place.stop();
        let (place, is_over) = (&place, &AtomicBool::new(false));
        thread::scope(|scope| {
            for _ in 0..6 {
                scope.spawn(|| {
                    while !is_over.load(Ordering::SeqCst) {
                        let _ = place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]);
                    }
                });
            }
            place.say("a/x.dna", &format!("round {round}"), 1).unwrap();
            is_over.store(true, Ordering::SeqCst);
        });
        place.kill("a/x.dna");
        place.moves("a/x.dna", "b/x.dna", FILE);
        let refused = place.dna("b/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap_err();
        assert_eq!(refused["cause"], "leftovers", "{refused}");
        place.moves("b/x.dna", "a/x.dna", FILE);
    }
    let held = place
        .dna("a/x.dna", &["request", r#"{"do":"changes"}"#])
        .unwrap()
        .to_string();
    assert!((0..8).all(|round| held.contains(&format!("round {round} 0."))));
    place.holds("a/x.dna", &said);
}

/// copy#R1109
#[test]
fn the_commands_of_a_refusal_work_in_a_folder_of_any_name() {
    let (place, said) = Place::new();
    let folder = "Ada's $HOME \"files\" `now`";
    place.stop();
    fs::rename(place.at("a"), place.at(folder)).unwrap();
    let store = format!("{folder}/x.dna");
    place.say(&store, "newest", 2).unwrap();
    place.copies(&store, "b/x.dna", FILE);
    let refused = place.dna("b/x.dna", &["store", "show"]).unwrap_err();
    let copy = commands(&refused)[0].replace("<new file>", &place.text("b/whole.dna"));
    let found = place.dna(&store, &["view", "show", "home"]).unwrap();
    runs(&format!("{copy} --by {}", found["recording"]["by"]));
    place.kill(&store);
    fs::remove_file(place.at(&format!("{store}-wal"))).unwrap();
    lacks_its_log(&place, &store, &said);
}

/// What a program shares with DNA about the log is then about the log of the store that was here before.
///
/// reach#R1120
#[test]
fn a_program_that_knows_another_log_is_named_until_it_ends() {
    let (place, mut said) = Place::new();
    place.dna("b/x.dna", &["view", "add", "home", "--by", "Ada"]).unwrap();
    place.kill("a/x.dna");
    let reader = reads(&place, "b/x.dna");
    place.kill("b/x.dna");
    place.moves("a/x.dna", "b/x.dna", WITH_LOG);
    let refused = place.say("b/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    assert!(message(&refused).contains(&std::process::id().to_string()), "{refused}");
    drop(reader);
    said.extend(place.say("b/x.dna", "after", 3).unwrap());
    place.holds("b/x.dna", &said);
}

/// A service was killed after it wrote the first part of the log into the file, and before the last.
///
/// copy#R1126
#[test]
fn a_file_that_was_cut_short_says_where_to_look_for_its_log() {
    let (place, mut said) = Place::new();
    place.stop();
    let long = "x".repeat(50_000);
    said.extend(place.say("a/x.dna", &long, 4).unwrap());
    place.kill("a/x.dna");
    let log = fs::read(place.at("a/x.dna-wal")).unwrap();
    let size = u32::from_be_bytes(log[8..12].try_into().unwrap()) as usize;
    let mut parts = log[32..].chunks_exact(24 + size).rev();
    let first = parts.find(|part| part[..4] == [0, 0, 0, 1]).unwrap();
    let mut file = fs::read(place.at("a/x.dna")).unwrap();
    file[..size].copy_from_slice(&first[24..]);
    fs::write(place.at("a/x.dna"), file).unwrap();
    place.moves("a/x.dna", "b/x.dna", FILE);
    let refused = place.dna("b/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap_err();
    assert_eq!(refused["cause"], "damaged", "{refused}");
    let own = format!("move that to {}", place.text("b/x.dna-wal"));
    assert!(message(&refused).contains(&own), "{refused}");
    let _ = place.dna("b/x.dna", &["service", "stop"]);
    place.moves("a/x.dna", "b/x.dna", &["-wal"]);
    place.holds("b/x.dna", &said);
}

/// SQLite begins a log anew when all of it is in the file. A service was killed before it wrote more than the beginning.
///
/// copy#R1117
#[test]
fn a_log_that_was_only_begun_keeps_nobody_away() {
    let (place, mut said) = Place::new();
    place.stop();
    place.say("a/x.dna", "only in the log", 1).unwrap();
    place.kill("a/x.dna");
    let log = fs::read(place.at("a/x.dna-wal")).unwrap();
    let begun = |by: u32, log: &[u8]| {
        let number = u32::from_be_bytes(log[..4].try_into().unwrap()).wrapping_sub(by);
        [&number.to_be_bytes(), &log[4..]].concat()
    };
    let size = 24 + u32::from_be_bytes(log[8..12].try_into().unwrap()) as usize;
    let mut parts: Vec<_> = log[32..].chunks_exact(size).map(<[u8]>::to_vec).collect();
    // What is left from a still longer log has a note of another time.
    let note = |part: &Vec<u8>| Some(part.windows(5).rposition(|text| text == b"fold:")? + 5);
    let mut oldest = parts.iter().find(|part| note(part).is_some()).unwrap().clone();
    let note = note(&oldest).unwrap();
    oldest[note..note + 32].copy_from_slice(&[b'0'; 32]);
    let numbered = begun(1, &oldest[8..]);
    oldest.splice(8.., numbered);
    parts.push(oldest);
    let head = [&log[..16], &begun(u32::MAX, &log[16..32])].concat();
    fs::write(place.at("a/x.dna-wal"), [head, parts.concat()].concat()).unwrap();
    assert_eq!(place.dna("a/x.dna", &["store", "check"]).unwrap()["whole"], true);
    said.extend(place.say("a/x.dna", "after", 1).unwrap());
    place.holds("a/x.dna", &said);
}

/// A store was moved with its log, and a copy of the file was put over it. The first service still has that log open.
///
/// reach#R1119
#[test]
fn a_service_that_ends_leaves_the_log_of_another_one_alone() {
    let (place, mut said) = Place::new();
    fs::copy(place.at("a/x.dna"), place.at("same")).unwrap();
    place.moves("a/x.dna", "b/x.dna", WITH_LOG);
    place.moves("same", "b/x.dna", FILE);
    said.extend(place.say("b/x.dna", "next", 3).unwrap());
    // The first service sees another store at its place, and ends.
    for ending in WITH_LOG {
        fs::copy(
            place.at(&format!("b/x.dna{ending}")),
            place.at(&format!("a/x.dna{ending}")),
        )
        .unwrap();
    }
    let _ = place.dna("a/x.dna", &["service", "stop"]);
    said.extend(place.say("b/x.dna", "last", 3).unwrap());
    place.holds("b/x.dna", &said);
}

/// `cp` writes another store into the file between two looks of the service. What is there now stays as it is.
///
/// copy#R724
#[test]
fn a_file_that_was_written_over_gets_nothing_from_the_log() {
    use dna::{sqlite::Sqlite, store::Store};
    let (place, _) = Place::new();
    place.stop();
    fs::copy(place.at("a/x.dna"), place.at("backup")).unwrap();
    place.say("a/x.dna", "later", 3).unwrap();
    place.kill("a/x.dna");
    let mut store = Sqlite::open_alone(&place.at("a/x.dna"), &|| true, false).unwrap();
    store.prepare_words(1).unwrap();
    place.copies("backup", "a/x.dna", FILE);
    let is_folded = store.fold(Instant::now() + Duration::from_secs(1)).unwrap();
    assert!(!is_folded, "nothing is put into it");
    assert!(fs::read(place.at("a/x.dna")).unwrap() == fs::read(place.at("backup")).unwrap());
    assert!(
        fs::metadata(place.at("a/x.dna-wal")).unwrap().len() > 0,
        "the log is kept"
    );
}

/// Two names lead to one file, and beside each is a log that goes on from it. Once one of them was put into the file, the
/// other one fits no more, also for a service that looked at it before.
///
/// copy#R1113
#[test]
fn a_log_is_judged_again_when_the_file_was_written_since() {
    thread::scope(|scope| {
        for _ in 0..12 {
            scope.spawn(|| {
                let (place, _) = Place::new();
                fs::copy(place.at("a/x.dna-wal"), place.at("b/x.dna-wal")).unwrap();
                // So much that the parts of the store are not where the older log has them.
                place.say("a/x.dna", &"x".repeat(50_000), 6).unwrap();
                place.kill("a/x.dna");
                fs::hard_link(place.at("a/x.dna"), place.at("b/x.dna")).unwrap();
                let place = &place;
                let confirmed = Mutex::new(vec![]);
                let kept = &confirmed;
                thread::scope(|scope| {
                    for (store, text) in [
                        ("a/x.dna", "one"),
                        ("b/x.dna", "two"),
                        ("a/x.dna", "three"),
                        ("b/x.dna", "four"),
                    ] {
                        scope.spawn(move || match place.say(store, text, 1) {
                            Ok(said) => {
                                kept.lock().unwrap().extend(said.clone());
                                match place.dna(store, &["request", r#"{"do":"changes"}"#]) {
                                    Ok(held) => assert!(held.to_string().contains(&said[0]), "{store}"),
                                    Err(refused) => assert_eq!(refused["cause"], "leftovers", "{refused}"),
                                }
                            }
                            Err(refused) => {
                                let causes = ["leftovers", "in-use", "result-not-known", "not-reached"];
                                assert!(causes.iter().any(|cause| refused["cause"] == *cause), "{refused}");
                            }
                        });
                    }
                });
                for store in ["a/x.dna", "b/x.dna"] {
                    match place.dna(store, &["store", "check"]) {
                        Ok(told) => assert_eq!(told["whole"], true, "{store}"),
                        Err(refused) => {
                            assert_eq!(refused["cause"], "leftovers", "{refused}");
                            // As the refusal says. The log of the other name is the right one, or is in the file.
                            place.stop();
                            fs::rename(place.at(&format!("{store}-wal")), place.at(&format!("{store}-kept"))).unwrap();
                        }
                    }
                }
                let confirmed = confirmed.lock().unwrap().clone();
                for store in ["a/x.dna", "b/x.dna"] {
                    place.holds(store, &confirmed);
                }
            });
        }
    });
}

/// The same while the first service is ending, at any moment of it.
///
/// reach#R1119
#[test]
fn a_log_has_one_service_at_a_time() {
    thread::scope(|scope| {
        for at in 0..16 {
            scope.spawn(move || {
                let (place, mut said) = Place::new();
                fs::copy(place.at("a/x.dna"), place.at("same")).unwrap();
                place.moves("a/x.dna", "b/x.dna", WITH_LOG);
                let place = &place;
                thread::scope(|scope| {
                    scope.spawn(|| place.dna("a/x.dna", &["service", "stop"]));
                    // It answers for so long, and then puts the log into the file.
                    thread::sleep(Duration::from_millis(290 + 3 * at));
                    place.moves("same", "b/x.dna", FILE);
                    // The first one can have put the log into its own file before. Then the other file says what it lacks.
                    match place.say("b/x.dna", "next", 3) {
                        Ok(next) => said.extend(next),
                        Err(refused) => {
                            assert_eq!(refused["cause"], "leftovers", "{refused}");
                            said.clear();
                        }
                    }
                });
                if !said.is_empty() {
                    said.extend(place.say("b/x.dna", "last", 3).unwrap());
                    place.holds("b/x.dna", &said);
                }
            });
        }
    });
}

/// Something is to be put into the file, and another program reads. Whoever asks does not wait for that program.
///
/// copy#R1116
#[test]
fn questions_do_not_wait_for_another_program() {
    let (place, _) = Place::new();
    place.stop();
    let reader = reads(&place, "a/x.dna");
    place.dna("a/x.dna", &["service", "start"]).unwrap();
    let place = &place;
    thread::scope(|scope| {
        let refused = scope.spawn(|| place.say("a/x.dna", "lost", 1).unwrap_err());
        thread::sleep(Duration::from_millis(500));
        let since = Instant::now();
        while !refused.is_finished() {
            let asked = Instant::now();
            place.dna("a/x.dna", &["request", r#"{"do":"changes"}"#]).unwrap();
            assert!(asked.elapsed() < Duration::from_secs(3), "{:?}", asked.elapsed());
        }
        assert!(since.elapsed() > Duration::from_secs(3), "it waited meanwhile");
        assert_eq!(refused.join().unwrap()["cause"], "in-use");
    });
    drop(reader);
}

/// A service is asked to leave because its file is at another place, and the file is back before it looks. It was moved all
/// the same, and nobody gets a new store when it is moved once more.
///
/// reach#R1106
#[cfg(target_os = "linux")]
#[test]
fn a_store_that_is_back_already_was_moved() {
    let (place, mut said) = Place::new();
    let process = place.process("a/x.dna");
    let signals = |what: &str| {
        let mut kill = Command::new("kill");
        assert!(kill.args([what, &process.to_string()]).status().unwrap().success());
    };
    signals("-STOP");
    place.moves("a/x.dna", "b/x.dna", FILE);
    thread::scope(|scope| {
        let asks = scope.spawn(|| place.say("b/x.dna", "in b", 1));
        thread::sleep(Duration::from_secs(2));
        place.moves("b/x.dna", "a/x.dna", FILE);
        signals("-CONT");
        said.extend(asks.join().unwrap().unwrap_or_default());
    });
    ends(process);
    place.moves("a/x.dna", "b/x.dna", FILE);
    let refused = place
        .dna("a/x.dna", &["view", "add", "home", "--by", "Ada"])
        .unwrap_err();
    assert_eq!(refused["cause"], "store-moved", "{refused}");
    assert!(fs::metadata(place.at("a/x.dna")).is_err());
    place.holds("b/x.dna", &said);
}
