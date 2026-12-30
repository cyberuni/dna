//! What a person asks of the service of a store itself: its state, to start, to stop, and to start anew (D107).

use super::{
    client::{as_refused, send, Heard, Refused},
    door::{beside, is_owned},
    engine::opens,
    location::{self, typed},
    processes, refused, Client, Door, Program, LOOK_AGAIN, SOON,
};
use serde_json::{json, Value};
use std::{
    fs,
    io::ErrorKind,
    net::TcpStream,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

/// How often a service that makes a copy is asked again.
const ASK_AGAIN: Duration = Duration::from_millis(100);

/// What became of a service that an update was to restart.
pub enum Renewal {
    /// One of the current program answers.
    Answers,
    /// The earlier one did not end, so none was started.
    GoesOn(Refused),
    /// The file of the store is gone. A new one would make an empty store there.
    Gone,
    /// The earlier one ended, and the new one does not answer.
    NotStarted(Refused),
}

/// What a service told when it was asked to end.
enum Left {
    Going(Value),
    /// It makes a copy, and goes on.
    Copying,
    /// It did not hear it, or was gone already.
    NotHeard,
}

impl Client {
    /// Tells whether a service runs, and what is wrong with it, such as when it and the current program cannot work with
    /// each other. With it, whether it is the last that has the data of the store.
    pub fn state(&self) -> Result<(Value, bool), Refused> {
        let lost = self.lacks_its_file();
        let door = self.running(Instant::now() + SOON)?;
        let current = Program::current(Instant::now() + SOON);
        let mut trouble: Vec<String> = vec![];
        let failed = current.as_ref().err();
        // Something of a store can be left where its file was, and then no service would start.
        let is_there = self.store.try_exists().unwrap_or(true);
        let left = match lost.is_none() && door.is_none() && !is_there {
            true => self.takes_no_new_store(),
            false => None,
        };
        let whys = lost
            .iter()
            .chain(&left)
            .chain(failed)
            .filter_map(|why| why["message"].as_str());
        trouble.extend(whys.map(Into::into));
        let current = current.ok();
        let both = door.as_ref().map(|door| &door.program).zip(current.as_ref());
        trouble.extend(both.and_then(|(service, current)| {
            let (serves, version) = (&service.version, &current.version);
            match current {
                _ if current.finds_too_old(service) => Some(format!(
                    "the service, DNA {serves}, is too old for DNA {version}, which is on the machine now"
                )),
                _ if current.is_too_old_for(service) => Some(format!(
                    "DNA {version}, which is on the machine now, is too old for the service, DNA {serves}"
                )),
                _ => None,
            }
        }));
        let newer = both.filter(|(service, current)| current.is_newer_than(service));
        let told = json!({
            "store": self.store.to_string_lossy(),
            "running": door.is_some(),
            "version": door.as_ref().map(|door| &door.program.version),
            "newer_version": newer.map(|(_, current)| &current.version),
            "trouble": (!trouble.is_empty()).then(|| trouble.join(". ")),
        });
        Ok((told, lost.is_some() && door.is_some()))
    }

    /// Starts a service when none runs.
    pub fn start_service(&self) -> Result<Value, Refused> {
        let found = self.running(Instant::now() + SOON)?;
        if let Err(mut refusal) = self.successor(found.as_ref(), Instant::now() + SOON) {
            if found.is_some() {
                let why = refusal["message"].as_str().unwrap_or_default();
                refusal["message"] = format!("{why}. The service that runs goes on").into();
            }
            return Err(refusal);
        }
        let is_started = found.is_none();
        let door = found.map_or_else(|| self.begin(), Ok)?;
        Ok(json!({
            "store": self.store.to_string_lossy(), "running": true, "started": is_started,
            "version": door.program.version,
        }))
    }

    /// Ends the service. Unless `now`, one that makes a copy goes on until that ended, and `waits` is called once.
    pub fn stop(&self, now: bool, waits: impl Fn()) -> Result<Value, Refused> {
        let ended = self.end(now, |_| true, || Ok(()), waits, Instant::now() + SOON)?;
        let told = ended.clone().unwrap_or_default();
        Ok(json!({
            "store": self.store.to_string_lossy(), "running": false, "stopped": ended.is_some(),
            "erasing": told["erasing"], "copies_ended": told["copies_ended"],
        }))
    }

    /// The refusal for a store whose file is not there because it was moved. While its service runs, that one has the file
    /// open where it is now. Later there is a note.
    fn moved(&self) -> Option<Refused> {
        if Door::find(&self.store).is_some_and(|door| door.has_its_store_elsewhere()) {
            let store = self.store.display();
            let message = format!(
                "the store that was at {store} was moved away while it was in use, and its service did not end yet. Give its \
                 new place with --store or DNA_STORE"
            );
            return Some(refused("store-moved", message));
        }
        let left = opens(&self.store).err()?;
        (left.cause == "store-moved").then(|| as_refused(&left))
    }

    /// Why the store has no file any more, though it was there: it was deleted while its service runs, or it was moved.
    pub fn lacks_its_file(&self) -> Option<Refused> {
        if self.store.try_exists().unwrap_or(true) {
            return None;
        }
        let is_running = matches!(self.running(Instant::now() + SOON), Ok(Some(_)));
        self.moved().or_else(|| {
            let store = self.store.display();
            let message = format!("the file of the store at {store} is gone, and only its service still has the data");
            is_running.then(|| refused("store-gone", message))
        })
    }

    /// Why DNA would not make a new store at this place, where no file of one is. Nothing is made or started to tell.
    pub fn takes_no_new_store(&self) -> Option<Refused> {
        match self.running(Instant::now() + SOON) {
            Ok(None) => {}
            Ok(Some(_)) => {
                let message = format!("the file of the store at {} is gone", self.store.display());
                return Some(self.moved().unwrap_or_else(|| refused("store-gone", message)));
            }
            Err(why) => return Some(why),
        }
        let folder = self
            .store
            .parent()
            .map_or(Ok(()), |folder| fs::metadata(folder).map(drop));
        let folder = folder.map_err(|error| location::refused(&beside(&self.store, ".lock"), &error.to_string()));
        let why = folder.and_then(|()| opens(&self.store).map(drop));
        why.err().map(|failure| as_refused(&failure))
    }

    /// Tells which DNA serves the store, and waits for that while a service starts or ends. `None` when none runs.
    pub fn serving(&self) -> Result<Option<Program>, Refused> {
        let until = Instant::now() + SOON;
        loop {
            if let Ok(Some(door)) = self.running(until) {
                return Ok(Some(door.program));
            }
            if !self.is_served()? {
                return Ok(None);
            }
            if Instant::now() >= until {
                // It does not answer. What it told last is still beside the store, unless it never told anything.
                return Ok(Some(
                    Door::here(&self.store).map(|door| door.program).unwrap_or_default(),
                ));
            }
            std::thread::sleep(LOOK_AGAIN);
        }
    }

    /// Whether a service that is `wanted` answers.
    pub fn answers(&self, wanted: impl Fn(&Program) -> bool) -> bool {
        let is_wanted = Door::here(&self.store).is_some_and(|door| wanted(&door.program));
        let until = Instant::now() + SOON;
        is_wanted && matches!(self.running(until), Ok(Some(door)) if wanted(&door.program))
    }

    /// Has a service of the current program take the place of one that `is_older`, for an update. It waits for a copy.
    pub fn renew(&self, is_older: impl Fn(&Program) -> bool, waits: impl Fn()) -> Renewal {
        let until = Instant::now() + SOON;
        let ended = self
            .successor(Door::here(&self.store).as_ref(), until)
            .and_then(|_| self.end(false, is_older, || self.keeps_its_file(), waits, until));
        match ended {
            Err(why) if why["cause"] == "store-gone" => Renewal::Gone,
            Err(why) => Renewal::GoesOn(self.with_a_way_on(why)),
            // It may have gone after the service agreed to end.
            Ok(_) if self.keeps_its_file().is_err() => Renewal::Gone,
            Ok(_) => self
                .start_anew()
                .map_or_else(Renewal::NotStarted, |()| Renewal::Answers),
        }
    }

    /// An update has no `--now`, so it says what a person can do about a service that does not tell of a copy.
    fn with_a_way_on(&self, mut why: Refused) -> Refused {
        if why["cause"] == "cannot-tell" {
            why["message"] = format!(
                "the service is too old to tell whether it is making a copy, so it was left as it is. When no copy is \
                 being made, run: dna --store {} service stop --now",
                typed(&self.store)
            )
            .into();
        }
        why
    }

    /// Starts a service of the current program when none runs, and sees it answer.
    pub fn start_anew(&self) -> Result<(), Refused> {
        self.begin().map(drop)
    }

    /// Ends the services that this program runs for the store and that do not answer, as abruptly as a crash, which loses
    /// nothing that was confirmed. Those that begin after this call, and those of other programs, are left alone.
    pub fn kill(&self, program: &Path) -> Result<(), Refused> {
        let until = Instant::now() + SOON;
        let mut lock = self.store.as_os_str().to_owned();
        lock.push(".lock");
        let serving = || processes::serving(&self.store, lock.as_ref(), program);
        let meant = serving();
        loop {
            // Looked at anew each time, because the number of a process that ended can become that of another one.
            let mut processes = serving();
            processes.retain(|process| meant.contains(process));
            if processes.is_empty() {
                return Ok(());
            }
            if Instant::now() >= until {
                let store = self.store.display();
                let message = format!("the service of the store at {store} does not answer, and could not be ended");
                return Err(refused("not-ended", message));
            }
            // The shell has this command itself, so no other program is needed.
            let _ = Command::new("sh")
                .args(["-c", "kill -9 \"$@\"", "sh"])
                .args(processes.iter().map(u32::to_string))
                .stderr(Stdio::null())
                .status();
            std::thread::sleep(LOOK_AGAIN);
        }
    }

    /// The door of the service, when one runs and answers. Nothing is started.
    fn running(&self, until: Instant) -> Result<Option<Door>, Refused> {
        while Instant::now() < until {
            let Some(door) = Door::here(&self.store) else {
                return Ok(None);
            };
            let line = match door.line(until) {
                Ok(line) => line,
                Err(error) if error.kind() == ErrorKind::TimedOut => break,
                Err(_) => return Ok(None),
            };
            // Every DNA answers this one, and it neither reads the store nor stops the service.
            match send(&door, line, "/open", "{}", until, Some(until)) {
                // It is stopping, or another store got its port.
                Ok(Heard::Answer(401 | 503, _)) => return Ok(None),
                Ok(Heard::Answer(..)) => return Ok(Some(door)),
                Ok(Heard::NotTaken) => std::thread::sleep(LOOK_AGAIN),
                Err(_) => break,
            }
        }
        if !self.is_served()? {
            return Ok(None);
        }
        let store = self.store.display();
        let message = format!("the service of the store at {store} runs, and does not answer");
        Err(refused("not-reached", message))
    }

    fn is_served(&self) -> Result<bool, Refused> {
        is_owned(&self.store).map_err(|failure| as_refused(&failure))
    }

    /// Starts a service, and sees it answer.
    fn begin(&self) -> Result<Door, Refused> {
        let until = Instant::now() + SOON;
        let mut left = None;
        let mut why = refused("not-reached", "it did not answer within 20 seconds");
        while Instant::now() < until {
            let started = self.connect(left.as_ref(), until).and_then(|(door, _)| {
                left = Some(door);
                self.running(until)
            });
            match started {
                Ok(Some(door)) => return Ok(door),
                Ok(None) => {}
                Err(refusal) => {
                    why = refusal;
                    break;
                }
            }
        }
        why["message"] = format!(
            "the new service did not start: {}",
            why["message"].as_str().unwrap_or_default()
        )
        .into();
        Err(why)
    }

    /// Ends the service, and waits until none owns the store. `None` when there was none that `is_meant`. `may` is asked
    /// each time before the service is asked to end.
    fn end(
        &self,
        now: bool,
        is_meant: impl Fn(&Program) -> bool,
        may: impl Fn() -> Result<(), Refused>,
        waits: impl Fn(),
        mut until: Instant,
    ) -> Result<Option<Value>, Refused> {
        if !self.is_served()? {
            return Ok(None);
        }
        let (mut going, mut is_told): (Option<(Door, Value)>, bool) = (None, false);
        while Instant::now() < until {
            // Someone may have needed the store at once, and then the next service runs already.
            let is_next = |gone: &Door| Door::here(&self.store).is_some_and(|door| door != *gone);
            if !self.is_served()? || going.as_ref().is_some_and(|(gone, _)| is_next(gone)) {
                let mut told = going.map(|(_, told)| told).unwrap_or_default();
                finished_after_all(&mut told);
                return Ok(Some(told));
            }
            let door = Door::here(&self.store).filter(|_| going.is_none());
            // Another actor restarted it meanwhile.
            if door.as_ref().is_some_and(|door| !is_meant(&door.program)) {
                return Ok(None);
            }
            if door.is_some() {
                may()?;
            }
            if let Some((door, Ok(line))) = door.map(|door| (door.clone(), door.line(until))) {
                match leave(&door, line, now, until)? {
                    Left::Going(told) => going = Some((door, told)),
                    Left::Copying => {
                        if !is_told {
                            waits();
                            is_told = true;
                        }
                        std::thread::sleep(ASK_AGAIN);
                        // The 20 seconds begin when the copy ended (R564).
                        until = Instant::now() + SOON;
                    }
                    Left::NotHeard => {}
                }
            }
            std::thread::sleep(LOOK_AGAIN);
        }
        let store = self.store.display();
        let message = format!("the service of the store at {store} did not end within 20 seconds");
        Err(refused("not-ended", message))
    }
}

/// Leaves out the copies that are at their place.
fn finished_after_all(told: &mut Value) {
    if let Some(copies) = told["copies_ended"].as_array_mut() {
        copies.retain(|place| !place.as_str().is_some_and(|place| fs::exists(place).unwrap_or(false)));
    }
}

/// Asks a service to end. One from before the numbers would end a copy without a word, so its files are looked at.
fn leave(door: &Door, line: TcpStream, now: bool, until: Instant) -> Result<Left, Refused> {
    let is_untold = door.program.speaks == 0;
    let copies = if is_untold {
        copies_of(door.process)
    } else {
        Some(vec![])
    };
    match &copies {
        None if !now => {
            let message = "the service is too old to tell whether it is making a copy. With --now it ends all the same";
            return Err(refused("cannot-tell", message));
        }
        Some(copies) if !now && !copies.is_empty() => return Ok(Left::Copying),
        _ => {}
    }
    let path = if now { "/leave" } else { "/leave?after_copies=true" };
    Ok(match send(door, line, path, "{}", until, Some(until)) {
        Ok(Heard::Answer(200, _)) if is_untold => Left::Going(json!({ "copies_ended": copies })),
        Ok(Heard::Answer(200, told)) => Left::Going(told),
        Ok(Heard::Answer(409, _)) => Left::Copying,
        _ => Left::NotHeard,
    })
}

/// The places of the copies that a process is writing. `None` when the system does not tell.
fn copies_of(process: u32) -> Option<Vec<String>> {
    let files = processes::files_of(process)?;
    let begun = files.iter().filter_map(|file| {
        let file = file.to_string_lossy();
        Some(file.rsplit_once(".copying-")?.0.to_owned())
    });
    let mut places: Vec<_> = begun.collect();
    places.sort_unstable();
    places.dedup();
    Some(places)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the system does not tell which files a process has open, which is neither Linux nor macOS as a rule.
    #[test]
    fn an_update_says_what_to_do_about_a_service_that_cannot_tell_of_a_copy() {
        let folder = tempfile::tempdir().unwrap();
        let client = Client::of(&folder.path().join("a.dna")).unwrap();
        let why = client.with_a_way_on(refused("cannot-tell", "with --now it ends"));
        let why = why["message"].as_str().unwrap();
        let store = client.store.to_str().unwrap();
        assert!(
            why.contains(&format!("dna --store '{store}' service stop --now")),
            "R862: {why}"
        );
        assert_eq!(client.with_a_way_on(refused("trouble", "x"))["message"], "x");
    }
}
