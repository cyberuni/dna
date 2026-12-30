//! Two folders with stores, and what a person does to them.

use serde_json::Value;
use std::{
    fs,
    io::{Read, Seek},
    path::PathBuf,
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

pub struct Place {
    pub folder: tempfile::TempDir,
}

/// Whether a command needs a view and names none.
fn needs_a_view(typed: &[&str]) -> bool {
    let of_view = ["datum", "fact", "alias", "set", "thread", "inbox"];
    typed.first().is_some_and(|first| of_view.contains(first))
        && !typed.iter().any(|one| ["--view", "--all"].contains(one))
}

/// Runs a command to its end. It writes to files, because on macOS a program that another test starts at the same moment can
/// get a pipe of this one too, and then the end of the pipe comes only when that program ends.
fn answer(command: &mut Command) -> Output {
    let [mut out, mut err] = [(); 2].map(|()| tempfile::tempfile().unwrap());
    let status = command
        .stdout(out.try_clone().unwrap())
        .stderr(err.try_clone().unwrap())
        .status()
        .unwrap();
    let [stdout, stderr] = [&mut out, &mut err].map(|file| {
        let mut said = vec![];
        file.rewind().unwrap();
        file.read_to_end(&mut said).unwrap();
        said
    });
    Output { status, stdout, stderr }
}

/// What was confirmed, in the order it was.
pub type Said = Vec<String>;

impl Place {
    /// Two folders. `a/x.dna` is a store in use, with five captures confirmed.
    pub fn new() -> (Self, Said) {
        let place = Place::empty();
        let said = place.say("a/x.dna", "before", 5).unwrap();
        (place, said)
    }

    pub fn empty() -> Self {
        let place = Place {
            folder: tempfile::tempdir().unwrap(),
        };
        for name in ["a", "b"] {
            fs::create_dir(place.at(name)).unwrap();
        }
        place
            .reaches("a/x.dna", &["view", "add", "home", "--by", "Ada"])
            .unwrap();
        place
    }

    pub fn at(&self, name: &str) -> PathBuf {
        // The real path, because a message names that one.
        self.folder.path().canonicalize().unwrap().join(name)
    }

    pub fn text(&self, name: &str) -> String {
        self.at(name).to_str().unwrap().into()
    }

    pub fn dna(&self, store: &str, typed: &[&str]) -> Result<Value, Value> {
        let asked = Instant::now();
        let output = answer(self.command(store, "json", typed).stdin(Stdio::null()));
        // DNA waits for others, and says when that is in vain.
        assert!(
            asked.elapsed() < Duration::from_secs(60),
            "{typed:?} took {:?}",
            asked.elapsed()
        );
        let read = |bytes: &[u8]| serde_json::from_slice(bytes).unwrap_or_else(|_| panic!("{typed:?}: {output:?}"));
        match output.status.success() {
            true => Ok(read(&output.stdout)),
            false => Err(read(&output.stderr)),
        }
    }

    /// What a person reads.
    pub fn shown(&self, store: &str, typed: &[&str]) -> String {
        let output = answer(&mut self.command(store, "toon", typed));
        String::from_utf8(output.stdout).unwrap()
    }

    fn command(&self, store: &str, form: &str, typed: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dna"));
        command
            .env("HOME", concat!(env!("CARGO_TARGET_TMPDIR"), "/home"))
            .env_remove("XDG_DATA_HOME")
            .env_remove("DNA_VIEW")
            .env_remove("DNA_FORMAT")
            .env_remove("DNA_BY")
            .arg("--store")
            .arg(self.at(store))
            .args(["--format", form])
            .args(typed);
        if needs_a_view(typed) {
            command.env("DNA_VIEW", "home");
        }
        command
    }

    /// Asks again when the service did not begin in time. A machine with much to do can take longer than DNA waits for one,
    /// and nothing was asked of it then.
    fn reaches(&self, store: &str, typed: &[&str]) -> Result<Value, Value> {
        let is_late = |told: &Result<Value, Value>| told.as_ref().is_err_and(|why| why["cause"] == "not-reached");
        let mut told = self.dna(store, typed);
        for _ in 0..4 {
            if is_late(&told) {
                told = self.dna(store, typed);
            }
        }
        told
    }

    /// Captures one text after another, and gives those that were confirmed. The first refusal ends it.
    pub fn say(&self, store: &str, what: &str, many: usize) -> Result<Said, Value> {
        let texts = (0..many).map(|at| format!("{what} {at}."));
        let said = texts.map(|text| {
            let told = self.reaches(store, &["datum", "add", &text, "--by", "Ada"]);
            told.map(|_| text)
        });
        said.collect()
    }

    /// Fails unless the store holds everything that was said, is whole, and takes one more. Every service is stopped
    /// before, so that nothing is told from what a service still has open.
    pub fn holds(&self, store: &str, said: &Said) {
        self.stop();
        for _ in 0..2 {
            let held = self
                .dna(store, &["request", r#"{"do":"changes"}"#])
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

    /// Runs the last command that a refusal names, word by word, as a person does in a shell.
    pub fn does_what_it_says(&self, refused: &Value) {
        let told = commands(refused);
        runs(told.last().unwrap_or_else(|| panic!("no command: {refused}")));
    }

    pub fn doors(&self) -> Vec<PathBuf> {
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
    pub fn stop(&self) {
        for door in self.doors() {
            let store = door.with_extension("");
            let _ = self.dna(store.to_str().unwrap(), &["service", "stop"]);
        }
    }

    pub fn process(&self, store: &str) -> u64 {
        let door: Value = serde_json::from_slice(&fs::read(self.at(&format!("{store}.door"))).unwrap()).unwrap();
        door["process"].as_u64().unwrap()
    }

    pub fn kill(&self, store: &str) {
        let process = self.process(store);
        let killed = Command::new("kill")
            .args(["-9", &process.to_string()])
            .status()
            .unwrap();
        assert!(killed.success());
        ends(process);
    }

    pub fn moves(&self, from: &str, to: &str, endings: &[&str]) {
        for ending in endings {
            fs::rename(self.at(&format!("{from}{ending}")), self.at(&format!("{to}{ending}"))).unwrap();
        }
    }

    pub fn copies(&self, from: &str, to: &str, endings: &[&str]) {
        for ending in endings {
            fs::copy(self.at(&format!("{from}{ending}")), self.at(&format!("{to}{ending}"))).unwrap();
        }
    }

    /// What `mv` does between two drives.
    pub fn moves_to_another_drive(&self, from: &str, to: &str, endings: &[&str]) {
        for ending in endings {
            self.copies(from, to, &[ending]);
            fs::remove_file(self.at(&format!("{from}{ending}"))).unwrap();
        }
    }

    pub fn log(&self, store: &str) -> u64 {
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
pub fn ends(process: u64) {
    ends_within(process, Duration::from_secs(10));
}

pub fn ends_within(process: u64, time: Duration) {
    let until = Instant::now() + time;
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
pub fn controls(place: &Place, store: &str) {
    for asks in [&["service"][..], &["service", "stop"]] {
        let told = place.dna(store, asks).unwrap();
        assert_eq!(told["running"], false, "{told}");
    }
}

pub fn message(refused: &Value) -> &str {
    refused["message"].as_str().unwrap()
}

pub const FILE: &[&str] = &[""];
pub const WITH_LOG: &[&str] = &["", "-wal"];
pub const EVERY: &[&str] = &["", "-wal", "-shm", ".lock", ".door"];

/// The commands that a refusal names.
pub fn commands(refused: &Value) -> Vec<String> {
    let told = message(refused).split("run: ").skip(1);
    let ends = |told: &str| {
        told.split_once(". To go on")
            .map_or(told, |(command, _)| command)
            .to_owned()
    };
    told.map(ends).collect()
}

/// In a shell where `dna` is this DNA.
pub fn runs(command: &str) {
    let dna = PathBuf::from(env!("CARGO_BIN_EXE_dna"));
    let path = format!("{}:/usr/bin:/bin", dna.parent().unwrap().display());
    let done = Command::new("sh")
        .args(["-c", command])
        .env("PATH", path)
        .env("HOME", concat!(env!("CARGO_TARGET_TMPDIR"), "/home"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{command}: {done:?}");
}
