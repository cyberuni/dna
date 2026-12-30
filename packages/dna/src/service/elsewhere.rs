//! Whether another process has the file of a store open under another name, because the file was moved or has two names.
//! Each of the two would keep a log of its own, and then one writes over what the other confirmed (D157).
//!
//! SQLite holds a lock on the file itself for as long as a process has the store open. That lock goes with the file
//! wherever it is moved, and every DNA has it, also one that knows nothing of this.

use super::{client::send, door::beside, location::typed, processes, Door};
use crate::{
    api::Failure,
    sqlite::{known_to_others, logs, Known},
};
use std::{
    fs::File,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// How long a process has to let go of the file. The one that waits is itself waited for, 15 seconds long.
const PATIENCE: Duration = Duration::from_secs(10);

/// How often it is looked whether they did. A service that ends lets go of the file a moment after its lock.
const SOON_GONE: Duration = Duration::from_millis(5);

/// How long one is waited for before all of them are looked for again.
const ASK_AGAIN: Duration = Duration::from_millis(200);

/// Asks a service to leave because the file of its store is under another name now.
const ELSEWHERE: &str = "/leave?after_copies=true&is_elsewhere=true";

/// A process that has the file open.
enum Holder {
    /// The service of a store at another place, and its door.
    Service(PathBuf, Box<Door>),
    /// A service that no door leads to, and the place that it was started for.
    WithoutDoor(PathBuf),
    /// The system tells only that there is one.
    Unseen,
    /// Another program, which opened the store at the moment of a move, and does not know the log that is there.
    WithAnotherLog,
}

/// Whether this process may write to the store: no service has the file open with another log. Other programs may, as
/// SQLite is made for that. `file` stays open for as long as this process has the store open.
pub fn is_alone(file: &File, store: &Path) -> bool {
    let mut holders = holding(file, store).into_iter();
    holders.all(|process| known(process, file, store).is_none())
}

fn asks_to_leave(door: &Door, path: &str, until: Instant) {
    if let Ok(line) = door.line(until) {
        // It goes on while it makes a copy, and is asked again.
        let _ = send(door, line, path, "{}", until, Some(until));
    }
}

/// Waits a moment for a process to let go of a file. Only that one is looked at, because to read the list of all locks holds
/// up every program of the machine that takes one.
fn waits_for(process: Option<u32>, file: &File) {
    let until = Instant::now() + ASK_AGAIN;
    while Instant::now() < until {
        std::thread::sleep(SOON_GONE);
        if process.is_some_and(|process| !has_open(process, file)) {
            return;
        }
    }
}

/// Has the service of an earlier place of this file put everything into it and end. Refused when a process goes on.
pub fn make_way(store: &Path) -> Result<(), Failure> {
    // Nothing of this process has the store open yet, so the file may be closed again.
    let Ok(file) = File::open(store) else {
        return Ok(());
    };
    let until = Instant::now() + PATIENCE;
    let mut before = None;
    while let Some((process, holder)) = holding(&file, store)
        .into_iter()
        .find_map(|process| Some((process, known(process, &file, store)?)))
    {
        if Instant::now() >= until {
            return Err(in_use(store, process, holder));
        }
        if let Holder::Service(place, door) = holder {
            asks_to_leave(&door, ELSEWHERE, until);
            before = Some(place);
        }
        waits_for(process, &file);
    }
    // One from before D157 does not note that its log is needed, so what it could not put into the file is looked for.
    match before.filter(|before| before != store && logs(store).is_empty()) {
        Some(before) if !logs(&before).is_empty() => Err(super::engine::without_its_log(store, &before)),
        _ => Ok(()),
    }
}

/// Refuses a store when another program shares what it knows of a log that is not the one beside the store. SQLite would
/// believe it. That program does not end for DNA, and only a moment of the last service can look the same.
pub fn shares_its_log(store: &Path) -> Result<(), Failure> {
    let until = Instant::now() + Duration::from_secs(1);
    while let Some(process) = stranger(store) {
        if Instant::now() >= until {
            return Err(in_use(store, process, Holder::WithAnotherLog));
        }
        if let Ok(shared) = File::open(beside(store, "-shm")) {
            waits_for(process, &shared);
        }
    }
    Ok(())
}

fn stranger(store: &Path) -> Option<Option<u32>> {
    // Nothing of this process has the store open yet, so the files may be closed again.
    let (file, shared) = (File::open(store).ok()?, File::open(beside(store, "-shm")).ok()?);
    let (all, sharing) = (holding(&file, store), holding(&shared, &beside(store, "-shm")));
    // One that has another store open, which was here before.
    let other = sharing.iter().find(|process| !all.contains(process));
    let any = || sharing.first().filter(|_| knows_another_log(store));
    other.or_else(any).copied()
}

/// Whether the programs that have the store open would lose what is in its log.
fn knows_another_log(store: &Path) -> bool {
    // A service that was killed here can have written a change that it had not told of yet, and did not confirm. It tells by
    // the very file that is shared now, or it told those programs nothing.
    let is_from_here = || {
        let still = Door::find(store).and_then(|door| door.still_there(store));
        still.is_some_and(|still| still.store && still.log && still.shared)
    };
    match known_to_others(store) {
        Known::All => false,
        Known::Less => !is_from_here(),
        Known::Other => true,
    }
}

fn in_use(store: &Path, process: Option<u32>, holder: Holder) -> Failure {
    let place = store.display();
    let is_with_another_log = matches!(holder, Holder::WithAnotherLog);
    let served = match holder {
        Holder::Service(place, _) | Holder::WithoutDoor(place) if place.is_absolute() => Some(place),
        _ => None,
    };
    let message = match (process, served) {
        (process, _) if is_with_another_log => format!(
            "{} has the file at {place} open since before the store was moved the last time, and does not know the log \
             that is there now. Until it ends, DNA cannot keep a capture safely. End that program, and try again",
            process.map_or("another program".into(), |process| format!("process {process}"))
        ),
        (Some(process), Some(at)) => format!(
            "process {process} has the file at {place} open. It is the service of the store at {}, and can hold captures \
             that are not in the file yet, so do not kill it. To stop it, run: dna --store {} service stop",
            at.display(),
            typed(&at)
        ),
        (Some(process), None) => format!(
            "process {process} has the file at {place} open. It is a service of DNA, and can hold captures that are not in \
             the file yet, so do not kill it. It ends by itself when nobody used it for an hour"
        ),
        (None, _) => format!(
            "a process that cannot be seen from here has the file at {place} open, such as one in a container. Nobody can \
             tell whether it is DNA, which could hold captures that are not in the file yet. Look where else this file \
             is used, stop the service there with `dna service stop`, or end the other program, and try again"
        ),
    };
    Failure::new("in-use", message)
}

/// The log beside the store, which nobody else has once this returns, for as long as it stays open. A log can be moved
/// away from its file, and then the service of the one and that of the other would both write to it, or one would empty it.
/// SQLite holds no lock on a log, so each service of DNA does. `None` when there is no log yet.
#[cfg(unix)]
pub fn own_log(store: &Path) -> Result<Option<File>, Failure> {
    let place = beside(store, "-wal");
    let until = Instant::now() + PATIENCE;
    while let Ok(log) = File::open(&place) {
        match log.try_lock() {
            Ok(()) if is_at(&log, &place) => return Ok(Some(log)),
            // Another one took its place just now.
            Ok(()) => continue,
            Err(std::fs::TryLockError::Error(_)) => return Ok(None),
            Err(std::fs::TryLockError::WouldBlock) => {}
        }
        let process = owner(&log, &place);
        let holder = process.and_then(|process| known(Some(process), &log, &place));
        if Instant::now() >= until {
            return Err(in_use(&place, process, holder.unwrap_or(Holder::Unseen)));
        }
        if let Some(Holder::Service(_, door)) = holder {
            asks_to_leave(&door, "/leave?after_copies=true", until);
        }
        waits_for(process, &log);
    }
    Ok(None)
}

/// Windows does not let a file be moved that a process has open.
#[cfg(not(unix))]
pub fn own_log(_: &Path) -> Result<Option<File>, Failure> {
    Ok(None)
}

/// Whether this open file is the one at that place.
#[cfg(unix)]
pub fn is_at(file: &File, place: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let which = |file: std::fs::Metadata| (file.dev(), file.ino());
    let there = std::fs::metadata(place).map(which);
    there.is_ok_and(|there| file.metadata().is_ok_and(|file| which(file) == there))
}

#[cfg(not(unix))]
pub fn is_at(_: &File, _: &Path) -> bool {
    true
}

/// The process that serves a store, or is about to, or is ending.
pub fn owner_of(store: &Path) -> Option<u32> {
    let lock = beside(store, ".lock");
    owner(&File::open(&lock).ok()?, &lock)
}

/// Windows does not tell.
#[cfg(not(unix))]
fn owner(_: &File, _: &Path) -> Option<u32> {
    None
}

/// The other process that has the lock on a log.
#[cfg(unix)]
fn owner(log: &File, place: &Path) -> Option<u32> {
    if !cfg!(target_os = "linux") {
        let mut users = processes::users_by_lsof(place).into_iter();
        return users.find(|process| *process != std::process::id());
    }
    let number = std::os::unix::fs::MetadataExt::ino(&log.metadata().ok()?).to_string();
    let list = std::fs::read_to_string("/proc/locks").ok()?;
    list.lines().find_map(|line| {
        let mut parts = line.split_whitespace().skip_while(|part| *part != "FLOCK").skip(3);
        let process = parts.next()?.parse().ok()?;
        // A file on another drive can have the same number.
        let is_it = parts.next()?.rsplit(':').next() == Some(&*number);
        (is_it && has_open(process, log)).then_some(process)
    })
}

/// The other processes that hold a lock on the file, as SQLite does. `None` is one that the system does not name.
#[cfg(unix)]
fn holding(file: &File, place: &Path) -> Vec<Option<u32>> {
    use rustix::process::{fcntl_getlk, Flock, FlockType};
    // A lock that nobody else could hold meanwhile.
    let Ok(Some(held)) = fcntl_getlk(file, &Flock::from(FlockType::WriteLock)) else {
        return vec![];
    };
    // The system names one of them, which can be another program. Linux has a list of the others.
    let mut all = vec![held.pid.map(|process| process.as_raw_nonzero().get().unsigned_abs())];
    if !cfg!(target_os = "linux") {
        let users = processes::users_by_lsof(place).into_iter();
        all.extend(users.filter(|process| *process != std::process::id()).map(Some));
    }
    if let Ok(number) = file.metadata().map(|file| std::os::unix::fs::MetadataExt::ino(&file)) {
        let list = std::fs::read_to_string("/proc/locks").unwrap_or_default();
        let mut has_no_owner = !cfg!(target_os = "linux");
        for line in list.lines() {
            let mut parts = line
                .split_whitespace()
                .skip_while(|part| !["POSIX", "OFDLCK"].contains(part));
            let is_owned = parts.next() == Some("POSIX");
            let (process, which) = (parts.nth(2), parts.next());
            if which.and_then(|which| which.rsplit_once(':')).map(|(_, number)| number) != Some(&*number.to_string()) {
                continue;
            }
            match process.and_then(|process| process.parse().ok()) {
                // A file on another drive can have the same number.
                Some(process) if is_owned && process != std::process::id() && has_open(process, file) => {
                    all.push(Some(process));
                }
                _ => has_no_owner |= !is_owned,
            }
        }
        // Such a lock belongs to no process. SQLite takes none, so it is not DNA.
        if has_no_owner {
            all.retain(Option::is_some);
        }
    }
    all.sort_unstable();
    all.dedup();
    all
}

#[cfg(unix)]
fn has_open(process: u32, file: &File) -> bool {
    use std::os::unix::fs::MetadataExt;
    let which = |file: std::fs::Metadata| (file.dev(), file.ino());
    let Ok(wanted) = file.metadata().map(which) else {
        return false;
    };
    let open = std::fs::read_dir(format!("/proc/{process}/fd"));
    let mut open = open.into_iter().flatten().flatten();
    open.any(|one| std::fs::metadata(one.path()).is_ok_and(|one| which(one) == wanted))
}

#[cfg(not(unix))]
fn has_open(_: u32, _: &File) -> bool {
    false
}

/// Windows does not let a file be moved that a process has open.
#[cfg(not(unix))]
fn holding(_: &File, _: &Path) -> Vec<Option<u32>> {
    vec![]
}

/// `None` for a program that is not DNA, or is one only by its library. SQLite keeps those and DNA apart.
fn known(process: Option<u32>, file: &File, store: &Path) -> Option<Holder> {
    let Some(process) = process else {
        return Some(Holder::Unseen);
    };
    let typed = processes::store_of(process)?;
    // Other programs have a command `serve` too.
    let is_dna = |file: PathBuf| {
        file.file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("dna"))
    };
    if typed.as_os_str().is_empty() && !processes::runs(process).is_some_and(is_dna) {
        return None;
    }
    // The system tells the names that the files have now, so its store is looked for by each of them.
    let mut places = vec![typed.clone()];
    for file in processes::files_of(process).unwrap_or_default() {
        let name = file.to_string_lossy();
        let name = name.strip_suffix(" (deleted)").unwrap_or(&name);
        let ending = ["-wal", "-shm", ".lock"]
            .iter()
            .find_map(|ending| name.strip_suffix(ending));
        places.push(ending.unwrap_or(name).into());
    }
    let served = places.into_iter().find_map(|place| {
        let door = Door::find(&place).filter(|door| door.process == process)?;
        Some(Holder::Service(place, Box::new(door)))
    });
    // It can have ended meanwhile, and its number says nothing then.
    served.or_else(|| {
        holding(file, store)
            .contains(&Some(process))
            .then_some(Holder::WithoutDoor(typed))
    })
}

/// What a client does when the service that it reached says that its store is gone, while the store is there. The folder
/// was renamed, and the service knows only the old name. Tells whether it goes.
pub fn leaves(door: &Door, until: Instant) -> bool {
    let Ok(line) = door.line(until) else {
        return true;
    };
    match send(door, line, ELSEWHERE, "{}", until, Some(until)) {
        Ok(super::client::Heard::Answer(status, _)) => status != 409,
        Ok(super::client::Heard::NotTaken) => false,
        Err(refusal) => refusal["cause"] == "result-not-known",
    }
}
