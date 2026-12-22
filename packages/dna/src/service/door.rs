//! How a process finds the service of a store: a file beside it that only the same user can read.

use super::location::refused;
use crate::api::Failure;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Door {
    pub port: u16,
    /// Every request carries it, so a web page or another user cannot reach the store.
    pub key: String,
    pub process: u32,
    /// The version of the DNA that serves.
    #[serde(default)]
    pub version: String,
}

/// The parts of a version, in order. What is no version is older than any.
fn parts(version: &str) -> Vec<u64> {
    let release = version.split(['-', '+']).next().unwrap_or_default();
    release.split('.').map_while(|part| part.parse().ok()).collect()
}

fn beside(store: &Path, ending: &str) -> PathBuf {
    let mut name = store.as_os_str().to_owned();
    name.push(ending);
    name.into()
}

fn private() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).create(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

impl Door {
    pub fn new(port: u16, key: String) -> Self {
        let version = env!("CARGO_PKG_VERSION").into();
        Door {
            port,
            key,
            process: std::process::id(),
            version,
        }
    }

    /// An older DNA than this one serves the store.
    pub fn is_older(&self) -> bool {
        parts(&self.version) < parts(env!("CARGO_PKG_VERSION"))
    }

    /// Only the process that owns the store may do this.
    pub fn take_down(store: &Path) {
        let _ = fs::remove_file(beside(store, ".door"));
    }

    pub fn find(store: &Path) -> Option<Door> {
        serde_json::from_slice(&fs::read(beside(store, ".door")).ok()?).ok()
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
