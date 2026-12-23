//! How a process finds the service of a store: a file beside it that only the same user can read.

use super::{location::refused, Program};
use crate::api::Failure;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::Write,
    net::{Ipv4Addr, TcpStream},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Door {
    pub port: u16,
    /// Every request carries it, so a web page or another user cannot reach the store.
    pub key: String,
    pub process: u32,
    /// The mark of the store that is served. A door that was left tells whose log is beside it.
    #[serde(default)]
    pub mark: String,
    /// What the DNA that serves tells of itself.
    #[serde(flatten)]
    pub program: Program,
}

fn beside(store: &Path, ending: &str) -> PathBuf {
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
            program: Program::this(),
        }
    }

    /// Only the process that owns the store may do this.
    pub fn take_down(store: &Path) {
        let _ = fs::remove_file(beside(store, ".door"));
    }

    pub fn find(store: &Path) -> Option<Door> {
        serde_json::from_slice(&fs::read(beside(store, ".door")).ok()?).ok()
    }

    /// A line to the service. One that takes nothing any more may leave its callers waiting, so it ends by `until`.
    pub fn line(&self, until: Instant) -> Result<TcpStream, std::io::Error> {
        let left = until.saturating_duration_since(Instant::now());
        let place = (Ipv4Addr::LOCALHOST, self.port).into();
        TcpStream::connect_timeout(&place, left.max(Duration::from_millis(1)))
    }

    /// Puts the door up in one move, so nobody reads half of it.
    pub fn put_up(&self, store: &Path) -> Result<(), Failure> {
        let (new, place) = (beside(store, ".door.new"), beside(store, ".door"));
        let write = || {
            let _ = fs::remove_file(&new);
            private().open(&new)?.write_all(&serde_json::to_vec(self)?)?;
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
