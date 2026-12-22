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
    private()
        .open(store)
        .map(drop)
        .map_err(|error| refused(store, &error.to_string()))
}
