//! Whether another process has the file of a store open under another name, because the file was moved or has two names.
//! Each of the two would keep a log of its own, and then one writes over what the other confirmed (D157).
//!
//! SQLite holds a lock on the file itself for as long as a process has the store open. That lock goes with the file
//! wherever it is moved, and every DNA has it, also one that knows nothing of this.

use super::{client::send, processes, Door};
use crate::{api::Failure, sqlite::logs};
use std::{
    fs::File,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// How long a process has to let go of the file. The one that waits is itself waited for, 15 seconds long.
const PATIENCE: Duration = Duration::from_secs(10);

/// How often it is looked whether they did. A service that ends lets go of the file a moment after its lock.
const SOON_GONE: Duration = Duration::from_millis(5);

/// A process that has the file open.
enum Holder {
    /// Another program that uses the same log, which SQLite is made for.
    SharesTheLog,
    /// The service of a store at another place, and its door.
    Service(PathBuf, Box<Door>),
    /// Nobody can say what it does with the file.
    Unknown,
}

/// Whether this process may write to the store: no other one has the file open with another log. `file` stays open for as
/// long as this process has the store open.
pub fn is_alone(file: &File, store: &Path) -> bool {
    let mut holders = holding(file).into_iter();
    holders.all(|process| matches!(known(process, store), Holder::SharesTheLog))
}

/// Has the service of an earlier place of this file put everything into it and end. Refused when a process goes on.
pub fn make_way(store: &Path) -> Result<(), Failure> {
    // Nothing of this process has the store open yet, so the file may be closed again.
    let Ok(file) = File::open(store) else {
        return Ok(());
    };
    let until = Instant::now() + PATIENCE;
    let mut before = None;
    while let Some((process, holder)) = holding(&file)
        .into_iter()
        .map(|process| (process, known(process, store)))
        .find(|(_, holder)| !matches!(holder, Holder::SharesTheLog))
    {
        if Instant::now() >= until {
            return Err(in_use(store, process, before.as_deref()));
        }
        if let Holder::Service(place, door) = holder {
            if let Ok(line) = door.line(until) {
                // It goes on while it makes a copy, and is asked again.
                let _ = send(&door, line, "/leave?after_copies=true", "{}", until, Some(until));
            }
            before = Some(place);
        }
        std::thread::sleep(SOON_GONE);
    }
    // One from before D157 does not note that its log is needed, so what it could not put into the file is looked for.
    match before.filter(|before| before != store && logs(store).is_empty()) {
        Some(before) if !logs(&before).is_empty() => Err(super::engine::without_its_log(store, &before)),
        _ => Ok(()),
    }
}

fn in_use(store: &Path, process: u32, before: Option<&Path>) -> Failure {
    let store = store.display();
    let stop = before.map_or_else(
        || "If that is DNA, it ends by itself when nobody used it for an hour".to_owned(),
        |before| {
            format!(
                "It is the service of the store at {0}. Stop it with `dna --store '{0}' service stop`",
                before.display()
            )
        },
    );
    Failure::new(
        "in-use",
        format!(
            "process {process} has the file at {store} open under another name, and can hold captures that are not in the \
             file yet. {stop}. Do not kill it, because they would be lost"
        ),
    )
}

/// The other processes that SQLite holds a lock on the file for.
#[cfg(unix)]
fn holding(file: &File) -> Vec<u32> {
    use rustix::process::{fcntl_getlk, Flock, FlockType};
    // A lock that nobody else could hold meanwhile.
    let Ok(Some(held)) = fcntl_getlk(file, &Flock::from(FlockType::WriteLock)) else {
        return vec![];
    };
    // The system names one of them. Linux has a list of the others.
    let first = held
        .pid
        .map_or(0, |process| process.as_raw_nonzero().get().unsigned_abs());
    let mut all = vec![first];
    if let Ok(number) = file.metadata().map(|file| std::os::unix::fs::MetadataExt::ino(&file)) {
        let list = std::fs::read_to_string("/proc/locks").unwrap_or_default();
        let theirs = list.lines().filter_map(|line| {
            let mut parts = line.split_whitespace().skip_while(|part| *part != "POSIX").skip(3);
            let process = parts.next()?.parse().ok()?;
            let is_it = parts.next()?.rsplit_once(':')?.1 == number.to_string();
            // A file on another drive can have the same number.
            (is_it && process != std::process::id() && has_open(process, file)).then_some(process)
        });
        all.extend(theirs);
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

/// Windows does not let a file be moved that a process has open.
#[cfg(not(unix))]
fn holding(_: &File) -> Vec<u32> {
    vec![]
}

fn known(process: u32, store: &Path) -> Holder {
    let Some(files) = processes::files_of(process) else {
        return Holder::Unknown;
    };
    // The system tells the names that the files have now, so its store is looked for by each of them.
    let mut places = processes::store_of(process).into_iter().collect::<Vec<_>>();
    for file in &files {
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
    // Those that share this file see each other's part of the log.
    let shares = || super::door::is_open_among(&files, &super::door::beside(store, "-shm"));
    served.unwrap_or_else(|| match processes::store_of(process).is_none() && shares() {
        true => Holder::SharesTheLog,
        false => Holder::Unknown,
    })
}

/// What a client does when the service that it reached says that its store is gone, while the store is there. The folder
/// was renamed, and the service knows only the old name. Tells whether it goes.
pub fn leaves(door: &Door, until: Instant) -> bool {
    let Ok(line) = door.line(until) else {
        return true;
    };
    match send(door, line, "/leave?after_copies=true", "{}", until, Some(until)) {
        Ok(super::client::Heard::Answer(status, _)) => status != 409,
        Ok(super::client::Heard::NotTaken) => false,
        Err(refusal) => refusal["cause"] == "result-not-known",
    }
}
