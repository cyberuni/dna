//! What becomes of a store whose file a person moves, copies, links or replaces while its service has it open. Each test
//! counts what was confirmed, and what is found once no service of before runs any more.
#![cfg(unix)]

use serde_json::{json, Value};
use std::{
    fs,
    io::Write,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

struct Place {
    folder: tempfile::TempDir,
}

/// A name, and how a file is put in the place of a store.
type Way = (&'static str, fn(&Place));
/// What was confirmed, in the order it was.
type Said = Vec<String>;

impl Place {
    /// Two folders. `a/x.dna` is a store in use, with five captures confirmed.
    fn new() -> (Self, Said) {
        let place = Place::empty();
        let said = place.say("a/x.dna", "before", 5).unwrap();
        (place, said)
    }

    fn empty() -> Self {
        let place = Place {
            folder: tempfile::tempdir().unwrap(),
        };
        for name in ["a", "b"] {
            fs::create_dir(place.at(name)).unwrap();
        }
        place.dna("a/x.dna", &["view", "new", "home", "--by", "Ada"]).unwrap();
        place
    }

    fn at(&self, name: &str) -> PathBuf {
        // The real path, because a message names that one.
        self.folder.path().canonicalize().unwrap().join(name)
    }

    fn text(&self, name: &str) -> String {
        self.at(name).to_str().unwrap().into()
    }

    fn dna(&self, store: &str, typed: &[&str]) -> Result<Value, Value> {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dna"));
        command
            .env("HOME", concat!(env!("CARGO_TARGET_TMPDIR"), "/home"))
            .env_remove("XDG_DATA_HOME")
            .env_remove("DNA_VIEW")
            .env_remove("DNA_BY")
            .arg("--store")
            .arg(self.at(store))
            .args(["--format", "json"])
            .args(typed);
        let output = command.stdin(Stdio::null()).output().unwrap();
        let read = |bytes: &[u8]| serde_json::from_slice(bytes).unwrap_or_else(|_| panic!("{typed:?}: {output:?}"));
        match output.status.success() {
            true => Ok(read(&output.stdout)),
            false => Err(read(&output.stderr)),
        }
    }

    /// Captures one text after another, and gives those that were confirmed. The first refusal ends it.
    fn say(&self, store: &str, what: &str, many: usize) -> Result<Said, Value> {
        let texts = (0..many).map(|at| format!("{what} {at}."));
        let said = texts.map(|text| {
            self.dna(store, &["datum", "add", &text, "--by", "Ada"])?;
            Ok(text)
        });
        said.collect()
    }

    /// Fails unless the store holds everything that was said, is whole, and takes one more. Every service is stopped
    /// before, so that nothing is told from what a service still has open.
    fn holds(&self, store: &str, said: &Said) {
        self.stop();
        for _ in 0..2 {
            let held = self
                .dna(store, &["change", "list"])
                .unwrap_or_else(|why| panic!("{store}: {why}"));
            let held = held.to_string();
            let lost: Vec<_> = said.iter().filter(|text| !held.contains(text.as_str())).collect();
            assert!(
                lost.is_empty(),
                "{store}: {} of {} lost: {lost:?}",
                lost.len(),
                said.len()
            );
            assert_eq!(self.dna(store, &["store", "check"]).unwrap()["whole"], true, "{store}");
            self.say(store, "one more", 1)
                .unwrap_or_else(|why| panic!("{store}: {why}"));
            self.stop();
        }
    }

    fn doors(&self) -> Vec<PathBuf> {
        let mut found = vec![];
        let mut folders = vec![self.at("")];
        while let Some(folder) = folders.pop() {
            for file in fs::read_dir(folder).unwrap().flatten().map(|file| file.path()) {
                match file {
                    link if link.is_symlink() => {}
                    folder if folder.is_dir() => folders.push(folder),
                    door if door.extension().is_some_and(|ending| ending == "door") => found.push(door),
                    _ => {}
                }
            }
        }
        found
    }

    /// Stops every service, as a person does, whatever they answer.
    fn stop(&self) {
        for door in self.doors() {
            let store = door.with_extension("");
            let _ = self.dna(store.to_str().unwrap(), &["service", "stop"]);
        }
    }

    fn process(&self, store: &str) -> u64 {
        let door: Value = serde_json::from_slice(&fs::read(self.at(&format!("{store}.door"))).unwrap()).unwrap();
        door["process"].as_u64().unwrap()
    }

    fn kill(&self, store: &str) {
        let process = self.process(store);
        let killed = Command::new("kill")
            .args(["-9", &process.to_string()])
            .status()
            .unwrap();
        assert!(killed.success());
        ends(process);
    }

    fn moves(&self, from: &str, to: &str, endings: &[&str]) {
        for ending in endings {
            fs::rename(self.at(&format!("{from}{ending}")), self.at(&format!("{to}{ending}"))).unwrap();
        }
    }

    fn copies(&self, from: &str, to: &str, endings: &[&str]) {
        for ending in endings {
            fs::copy(self.at(&format!("{from}{ending}")), self.at(&format!("{to}{ending}"))).unwrap();
        }
    }

    /// What `mv` does between two drives.
    fn moves_to_another_drive(&self, from: &str, to: &str, endings: &[&str]) {
        for ending in endings {
            self.copies(from, to, &[ending]);
            fs::remove_file(self.at(&format!("{from}{ending}"))).unwrap();
        }
    }

    fn log(&self, store: &str) -> u64 {
        fs::metadata(self.at(&format!("{store}-wal"))).map_or(0, |log| log.len())
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        for door in self.doors() {
            let Ok(door) = serde_json::from_slice::<Value>(&fs::read(door).unwrap_or_default()) else {
                continue;
            };
            let _ = Command::new("kill")
                .args(["-9", &door["process"].to_string()])
                .stderr(Stdio::null())
                .status();
        }
    }
}

/// Waits until a process is gone, as long as reach#R1105 allows.
fn ends(process: u64) {
    let until = Instant::now() + Duration::from_secs(10);
    let runs = || {
        let mut asked = Command::new("kill");
        asked.args(["-0", &process.to_string()]).stderr(Stdio::null());
        asked.status().unwrap().success()
    };
    while runs() {
        assert!(Instant::now() < until, "{process} goes on");
        thread::sleep(Duration::from_millis(10));
    }
}

/// The state of a service is told, and it is stopped, also where every other request is refused.
fn controls(place: &Place, store: &str) {
    for asks in ["status", "stop"] {
        let told = place.dna(store, &["service", asks]).unwrap();
        assert_eq!(told["running"], false, "{told}");
    }
}

fn message(refused: &Value) -> &str {
    refused["message"].as_str().unwrap()
}

const FILE: &[&str] = &[""];
const WITH_LOG: &[&str] = &["", "-wal"];
const EVERY: &[&str] = &["", "-wal", "-shm", ".lock", ".door"];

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

/// A copy takes a while, and is not cut short by the move.
///
/// reach#R1105
#[test]
fn a_store_that_is_moved_while_a_copy_is_made_finishes_the_copy() {
    let (place, mut said) = Place::new();
    let found = place.dna("a/x.dna", &["view", "list"]).unwrap();
    let by = found["views"][0]["includes"][0].as_str().unwrap().to_owned();
    let long = "x".repeat(2000);
    let datums: Vec<Value> = (0..20_000)
        .map(|at| json!({ "content": format!("{at} {long}") }))
        .collect();
    let request = json!({ "do": "capture", "by": by, "datums": datums }).to_string();
    fs::write(place.at("request"), &request).unwrap();
    let mut fill = Command::new(env!("CARGO_BIN_EXE_dna"));
    fill.arg("--store").arg(place.at("a/x.dna")).args(["do", "-"]);
    fill.stdin(fs::File::open(place.at("request")).unwrap())
        .stdout(Stdio::null());
    assert!(fill.status().unwrap().success());
    let service = place.process("a/x.dna");
    let (to, place_of) = (place.text("b/copy.dna"), &place);
    thread::scope(|scope| {
        let copy = scope.spawn(move || place_of.dna("a/x.dna", &["store", "copy", &to, "--by", &by]));
        let is_begun = || {
            let mut all = fs::read_dir(place.at("b")).unwrap().flatten();
            let is_written = |one: &fs::DirEntry| one.metadata().is_ok_and(|file| file.len() > 0);
            all.any(|one| one.file_name().to_string_lossy().starts_with("copy.dna.copying-") && is_written(&one))
        };
        while !is_begun() {
            assert!(!copy.is_finished(), "no copy was seen");
        }
        place.moves("a/x.dna", "b/x.dna", FILE);
        assert!(
            !place.at("b/copy.dna").exists(),
            "the copy was done before the move, so this showed nothing"
        );
        copy.join().unwrap().unwrap();
        ends(service);
    });
    said.extend(place.say("b/x.dna", "after", 3).unwrap());
    place.holds("b/x.dna", &said);
    assert_eq!(place.dna("b/copy.dna", &["store", "check"]).unwrap()["whole"], true);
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
        for asks in ["start", "restart"] {
            let refused = place.dna("a/x.dna", &["service", asks]).unwrap_err();
            assert!(message(&refused).contains("was moved away"), "{refused}");
            assert!(!place.at("a/x.dna").exists());
        }
        place.holds("b/x.dna", &said);
        // What it says to do for a new store.
        fs::remove_file(place.at("a/x.dna.door")).unwrap();
        let new = place.dna("a/x.dna", &["view", "new", "home", "--by", "Ada"]);
        assert!(new.is_ok(), "{new:?}");
        assert!(place.say("a/x.dna", "new", 1).is_ok());
    }
}

/// The new file is another one, so the service of before cannot help. The files hold everything when both came.
///
/// copy#R1111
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
        for says in [
            &*place.text("a/x.dna-wal"),
            &place.text(&format!("{store}-wal")),
            "empty file",
        ] {
            assert!(message(&refused).contains(says), "{says}: {refused}");
        }
        fs::write(place.at(&format!("{store}-wal")), "").unwrap();
        said.extend(place.say(store, "after", 3).unwrap());
        place.holds(store, &said);
    }
}

/// R112
#[test]
fn a_killed_service_loses_nothing_of_a_store_that_moves_with_its_log() {
    let (place, mut said) = Place::new();
    place.kill("a/x.dna");
    place.moves("a/x.dna", "b/x.dna", WITH_LOG);
    said.extend(place.say("b/x.dna", "after", 5).unwrap());
    place.holds("b/x.dna", &said);
}

/// `cp` of a store in use. The store itself goes on, whatever becomes of what was copied.
///
/// copy#R1108, copy#R1110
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
/// copy#R1110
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
    assert_eq!(refused["cause"], "damaged", "{refused}");
    assert_eq!(place.dna("a/x.dna", &["store", "check"]).unwrap()["whole"], true);
    let held = place
        .dna("a/x.dna", &["change", "list", "--most", "200"])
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
                let held = place.dna(store, &["change", "list"]).unwrap().to_string();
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
        let found = place.dna("a/x.dna", &["view", "list"]).unwrap();
        let by = found["views"][0]["includes"][0].as_str().unwrap();
        place.dna("a/x.dna", &["store", "copy", &to, "--by", by]).unwrap();
        before
    } else if new == "a copy by hand" {
        place.stop();
        place.copies("a/x.dna", "b/new.dna", FILE);
        before
    } else {
        place.dna("b/new.dna", &["view", "new", "home", "--by", "Ada"]).unwrap();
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
    let held = place.dna("a/x.dna", &["change", "list"]).unwrap().to_string();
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
        let found = place.dna("a/x.dna", &["view", "list"]).unwrap();
        let by = found["views"][0]["includes"][0].as_str().unwrap();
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
        let found = other.dna("a/x.dna", &["view", "list"]).unwrap();
        let by = &found["views"][0]["includes"][0];
        for at in 0..many {
            let text = format!("many {at}.");
            let datums: Vec<Value> = (0..20).map(|_| json!({ "content": text })).collect();
            let request = json!({ "do": "capture", "by": by, "datums": datums });
            other.dna("a/x.dna", &["do", &request.to_string()]).unwrap();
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
            &["change", "list"][..],
            &["store", "check"],
            &["datum", "add", "lost", "--by", "Ada"],
        ] {
            let refused = place.dna("a/x.dna", typed).unwrap_err();
            assert_eq!(refused["cause"], "leftovers", "{case}: {refused}");
            for says in [&*place.text("a/x.dna-wal"), "Move it away, and keep it"] {
                assert!(message(&refused).contains(says), "{case}: {refused}");
            }
        }
        assert!(bytes() == before, "{case}");
        fs::rename(place.at("a/x.dna-wal"), place.at("b/kept-wal")).unwrap();
        place.holds("a/x.dna", &said);
        let held = place.dna("a/x.dna", &["change", "list"]).unwrap().to_string();
        assert!(!held.contains("before 0."), "{case}");
    }
}

/// A person moves the two files that hold everything, and not the door.
///
/// copy#R1114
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

/// SQLite removes a log that is beside an empty file.
///
/// copy#R1112
#[test]
fn an_empty_file_does_not_take_a_log_away() {
    let (place, said) = Place::new();
    place.kill("a/x.dna");
    place.moves("a/x.dna", "b/x.dna", FILE);
    fs::remove_file(place.at("a/x.dna.door")).unwrap();
    fs::File::create(place.at("a/x.dna")).unwrap();
    let refused = place.say("a/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "leftovers", "{refused}");
    fs::rename(place.at("a/x.dna-wal"), place.at("b/x.dna-wal")).unwrap();
    place.holds("b/x.dna", &said);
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
    said.extend(place.say("a/x.dna", "read after a kill", 2).unwrap());
    drop(reader);
    place.holds("a/x.dna", &said);
}

/// A program that uses DNA as a library writes to the store of a killed service, and leaves no log behind.
///
/// R112
#[test]
fn a_store_that_a_library_wrote_to_needs_no_log() {
    use dna::{capture::*, sqlite::Sqlite, store::Store};
    let (place, mut said) = Place::new();
    place.kill("a/x.dna");
    let mut store = Sqlite::open(&place.at("a/x.dna")).unwrap();
    let by = store.changes_before(None, 1).unwrap()[0].recording.by;
    let capture = Capture {
        datums: vec![NewDatum::saying("from a library.")],
        by: Some(by.into()),
        ..Default::default()
    };
    store.capture(&capture, 1).unwrap();
    drop(store);
    said.push("from a library.".into());
    assert!(!place.at("a/x.dna-wal").exists());
    place.moves("a/x.dna", "b/x.dna", FILE);
    place.holds("b/x.dna", &said);
}

/// What DNA 0.1.0 captured last has no note, so the file alone opens as it is.
///
/// copy#R1108
#[test]
fn a_store_without_a_note_opens_with_what_its_file_holds() {
    let (place, said) = Place::new();
    place.stop();
    // Only the log holds this.
    place.say("a/x.dna", "newest", 2).unwrap();
    place.kill("a/x.dna");
    place.moves("a/x.dna", "b/x.dna", FILE);
    let old = rusqlite::Connection::open(place.at("b/x.dna")).unwrap();
    old.execute_batch("drop table log").unwrap();
    drop(old);
    place.holds("b/x.dna", &said);
    let held = place.dna("b/x.dna", &["change", "list"]).unwrap().to_string();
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

/// Nothing that a service of an earlier DNA does not know may be needed. It has no note in the store, and its door tells
/// nothing of a move.
///
/// reach#R1107
#[test]
fn a_service_that_cannot_be_reached_is_waited_for_and_then_named() {
    let (place, mut said) = Place::new();
    // Another process has the file open under its old name, and holds its lock as SQLite does.
    place.stop();
    let old = rusqlite::Connection::open(place.at("a/x.dna")).unwrap();
    old.execute_batch("begin; select count(*) from datum; commit").unwrap();
    place.moves("a/x.dna", "b/x.dna", FILE);
    // To read the file here would take its lock from this process.
    let bytes = || Command::new("cat").arg(place.at("b/x.dna")).output().unwrap().stdout;
    let (before, since) = (bytes(), Instant::now());
    let refused = place.say("b/x.dna", "lost", 1).unwrap_err();
    assert_eq!(refused["cause"], "in-use", "{refused}");
    assert!(since.elapsed() < Duration::from_secs(20));
    assert!(!before.is_empty() && bytes() == before);
    assert!(message(&refused).contains(&std::process::id().to_string()), "{refused}");
    controls(&place, "b/x.dna");
    // One that lets go in time is waited for.
    thread::scope(|scope| {
        let asked = scope.spawn(|| place.say("b/x.dna", "waited", 1));
        thread::sleep(Duration::from_secs(1));
        assert!(!asked.is_finished());
        drop(old);
        said.extend(asked.join().unwrap().unwrap());
    });
    place.holds("b/x.dna", &said);
}

/// A drive that is another one than that of the temporary folder, where there is one.
///
/// copy#R1111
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
    let held = place.dna(store, &["change", "list"]).unwrap().to_string();
    place.dna(store, &["service", "stop"]).unwrap();
    assert!(said.iter().all(|text| held.contains(text)));
}
