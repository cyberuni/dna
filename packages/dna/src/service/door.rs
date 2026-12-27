//! How a process finds the service of a store: a file beside it that only the same user can read.

use super::{location::refused, processes, Program};
use crate::api::Failure;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::Write,
    net::{Ipv4Addr, TcpStream},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// What tells a file from every other one on its drive. The number of a file that is gone can be given again, so the
/// moment when it was made counts too, where the system knows it. The number of the drive does not count, because it can
/// change when the machine starts again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Which {
    number: u64,
    made: Option<u64>,
}

impl Which {
    /// Asks the system itself. The standard library tells no moment in a program that is linked with musl, as the
    /// released ones for Linux are.
    #[cfg(target_os = "linux")]
    fn asked(folder: impl std::os::fd::AsFd, name: &Path, flags: rustix::fs::AtFlags) -> Option<Which> {
        use rustix::fs::{statx, StatxFlags};
        let told = statx(folder, name, flags, StatxFlags::INO | StatxFlags::BTIME).ok()?;
        let made = &told.stx_btime;
        let is_known = StatxFlags::from_bits_retain(told.stx_mask).contains(StatxFlags::BTIME);
        let since = || {
            u64::try_from(made.tv_sec)
                .ok()?
                .checked_mul(1_000_000_000)?
                .checked_add(made.tv_nsec.into())
        };
        Some(Which {
            number: told.stx_ino,
            made: is_known.then(since).flatten(),
        })
    }

    #[cfg(target_os = "linux")]
    fn at(place: &Path) -> Option<Which> {
        Which::asked(rustix::fs::CWD, place, rustix::fs::AtFlags::empty())
    }

    #[cfg(target_os = "linux")]
    fn of(file: &File) -> Option<Which> {
        Which::asked(file, Path::new(""), rustix::fs::AtFlags::EMPTY_PATH)
    }

    #[cfg(not(target_os = "linux"))]
    fn at(place: &Path) -> Option<Which> {
        Which::told(&fs::metadata(place).ok()?)
    }

    #[cfg(not(target_os = "linux"))]
    fn of(file: &File) -> Option<Which> {
        Which::told(&file.metadata().ok()?)
    }

    #[cfg(all(unix, not(target_os = "linux")))]
    fn told(file: &fs::Metadata) -> Option<Which> {
        let made = file.created().ok();
        let made = made.and_then(|made| made.duration_since(std::time::SystemTime::UNIX_EPOCH).ok());
        Some(Which {
            number: std::os::unix::fs::MetadataExt::ino(file),
            made: made.and_then(|made| u64::try_from(made.as_nanos()).ok()),
        })
    }

    #[cfg(not(unix))]
    fn told(_: &fs::Metadata) -> Option<Which> {
        None
    }

    fn is_at(&self, place: &Path) -> bool {
        let there = Which::at(place);
        there.is_some_and(|there| {
            self.number == there.number && (self.made.is_none() || there.made.is_none() || self.made == there.made)
        })
    }
}

/// The files of a service. SQLite keeps one log for as long as a service has the store open.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Files {
    store: Which,
    log: Which,
    /// What SQLite shares between the programs that have the store open.
    #[serde(default)]
    shared: Option<Which>,
    door: Which,
}

impl Left {
    fn is_unsaid(&self) -> bool {
        *self == Left::Unsaid
    }
}

/// Whether one of these files is the one at a place.
pub fn is_open_among(files: &[PathBuf], place: &Path) -> bool {
    Which::at(place).is_some_and(|there| files.iter().any(|file| there.is_at(file)))
}

/// Why a service left its door, when it ended by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Left {
    #[default]
    Unsaid,
    /// The file of the store was moved away. Everything is in it.
    Moved,
}

/// Which files of a service that is gone are still at their places.
pub struct Still {
    pub store: bool,
    pub log: bool,
    pub shared: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Door {
    pub port: u16,
    /// Every request carries it, so a web page or another user cannot reach the store.
    pub key: String,
    pub process: u32,
    /// The mark of the store that is served. A door that was left tells whose log is beside it.
    #[serde(default)]
    pub mark: String,
    /// `None` where the system does not tell files apart, and from a DNA that did not write it.
    #[serde(default)]
    files: Option<Files>,
    #[serde(default, skip_serializing_if = "Left::is_unsaid")]
    pub left: Left,
    /// What the DNA that serves tells of itself.
    #[serde(flatten)]
    pub program: Program,
}

pub fn beside(store: &Path, ending: &str) -> PathBuf {
    let mut name = store.as_os_str().to_owned();
    name.push(ending);
    name.into()
}

pub fn private() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

impl Door {
    pub fn new(port: u16, key: String, mark: String) -> Self {
        Door {
            port,
            key,
            process: std::process::id(),
            mark,
            files: None,
            left: Left::Unsaid,
            program: Program::this(),
        }
    }

    /// Removes the door of this process. Another one can be in its place.
    pub fn take_down(store: &Path) {
        if Door::is_mine(store) {
            let _ = fs::remove_file(beside(store, ".door"));
        }
    }

    pub fn is_mine(store: &Path) -> bool {
        Door::find(store).is_some_and(|door| door.process == std::process::id())
    }

    /// For a service that ends before it has a door, because the store was moved away just now. Without this, the next one
    /// would make a new store there.
    pub fn says_moved(store: &Path) {
        if Door::find(store).is_none() {
            let _ = Door::new(0, String::new(), String::new()).put_up(store, || false);
            Door::leave(store, Left::Moved);
        }
    }

    /// Notes in the door of this process, when it is still there, why the service ends.
    pub fn leave(store: &Path, left: Left) {
        let mine = Door::find(store).filter(|door| door.process == std::process::id());
        if let Some(mut door) = mine {
            let (new, place) = (beside(store, ".door.new"), beside(store, ".door"));
            door.left = left;
            let write = || {
                let _ = fs::remove_file(&new);
                private().open(&new)?.write_all(&serde_json::to_vec(&door)?)?;
                fs::rename(&new, &place)
            };
            let _ = write();
        }
    }

    pub fn find(store: &Path) -> Option<Door> {
        serde_json::from_slice(&fs::read(beside(store, ".door")).ok()?).ok()
    }

    /// The door of a service that serves this very store. A copy of a folder has a copy of the door too, and that leads to
    /// the store that was copied (D158).
    pub fn here(store: &Path) -> Option<Door> {
        let door = Door::find(store)?;
        let serves = || match processes::store_of(door.process) {
            Some(place) if place.is_absolute() => {
                place == store || Which::at(&place).is_some_and(|which| which.is_at(store))
            }
            // Started by hand, or on a system that tells nothing of its processes. An older DNA did not tell its files.
            _ => door.files.is_none() || is_owned(store).unwrap_or(true),
        };
        (door.still_there(store).is_some() || serves()).then_some(door)
    }

    /// Whether the process still has the store open, and that has a name. For a store that is not at its place any more.
    pub fn has_its_store_elsewhere(&self) -> bool {
        let open = processes::files_of(self.process).unwrap_or_default();
        let store = self.files.as_ref().map(|files| &files.store);
        store.is_some_and(|store| open.iter().any(|file| store.is_at(file)))
    }

    /// A line to the service. One that takes nothing any more may leave its callers waiting, so it ends by `until`.
    pub fn line(&self, until: Instant) -> Result<TcpStream, std::io::Error> {
        let left = until.saturating_duration_since(Instant::now());
        let place = (Ipv4Addr::LOCALHOST, self.port).into();
        TcpStream::connect_timeout(&place, left.max(Duration::from_millis(1)))
    }

    /// `None` when it cannot be known. The door itself is looked at too: when it is another file than it was, a whole folder
    /// was put back from a backup, or the drive gives its files new numbers each time.
    pub fn still_there(&self, store: &Path) -> Option<Still> {
        let files = self.files.as_ref()?;
        files.door.is_at(&beside(store, ".door")).then(|| Still {
            store: files.store.is_at(store),
            log: files.log.is_at(&beside(store, "-wal")),
            shared: files
                .shared
                .as_ref()
                .is_some_and(|which| which.is_at(&beside(store, "-shm"))),
        })
    }

    /// Puts the door up in one move, so nobody reads half of it. `is_open` tells whether the store that is open is the one
    /// at its place.
    pub fn put_up(mut self, store: &Path, is_open: impl Fn() -> bool) -> Result<(), Failure> {
        let (new, place) = (beside(store, ".door.new"), beside(store, ".door"));
        let mut write = || {
            let _ = fs::remove_file(&new);
            let mut door = private().open(&new)?;
            let files = || {
                Some(Files {
                    store: Which::at(store)?,
                    log: Which::at(&beside(store, "-wal"))?,
                    shared: Which::at(&beside(store, "-shm")),
                    door: Which::of(&door)?,
                })
            };
            self.files = files().filter(|_| is_open());
            door.write_all(&serde_json::to_vec(&self)?)?;
            fs::rename(&new, &place)
        };
        write().map_err(|error: std::io::Error| refused(&place, &error.to_string()))
    }
}

/// Compares every byte, so the time taken tells nothing about the key.
pub fn same(one: &[u8], other: &[u8]) -> bool {
    one.len() == other.len() && one.iter().zip(other).fold(0, |differ, (a, b)| differ | (a ^ b)) == 0
}

/// Makes this process the only owner of a store, until the file is closed. `None` when another one is.
pub fn own(store: &Path) -> Result<Option<File>, Failure> {
    let place = beside(store, ".lock");
    let file = private()
        .open(&place)
        .map_err(|error| refused(&place, &error.to_string()))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(refused(&place, &error.to_string())),
    }
}

/// Whether a process owns a store now. It makes no file.
pub fn is_owned(store: &Path) -> Result<bool, Failure> {
    let place = beside(store, ".lock");
    let file = match OpenOptions::new().write(true).open(&place) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        file => file.map_err(|error| refused(&place, &error.to_string()))?,
    };
    match file.try_lock() {
        Ok(()) => Ok(false),
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(error)) => Err(refused(&place, &error.to_string())),
    }
}

/// Makes a new store readable by its user only. SQLite gives the files beside it the same permissions.
pub fn keep_private(store: &Path) -> Result<(), Failure> {
    if store.exists() {
        return Ok(());
    }
    private()
        .open(store)
        .map(drop)
        .map_err(|error| refused(store, &error.to_string()))
}

/// Closes a store that others could read, once it is known to be one (R518). It changes the files without opening them,
/// because closing a file that SQLite has open would let go of its locks.
pub fn make_private(store: &Path) -> Result<(), Failure> {
    #[cfg(unix)]
    for ending in ["", "-wal", "-shm", ".lock"] {
        use std::os::unix::fs::PermissionsExt;
        let file = beside(store, ending);
        match fs::set_permissions(&file, fs::Permissions::from_mode(0o600)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(refused(&file, &error.to_string()));
            }
            _ => {}
        }
    }
    let _ = store;
    Ok(())
}
