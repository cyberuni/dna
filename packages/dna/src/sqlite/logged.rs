//! Notes in the file of a store that a part of it may be in the log beside it. The file can be moved or copied without
//! its log, and nothing else would tell that the newest captures are missing then.

use super::{without_log, Sqlite};
use crate::ask::Refusal;
use std::path::{Path, PathBuf};

pub const TABLE: &str = "create table if not exists log (place text not null)";

/// Where the store was whose log this file needs. `None` when the file holds everything by itself, and for a store of a
/// DNA that made no such note. Nothing may have the store open here, but for this process.
pub fn place_of_log(path: &Path) -> Option<PathBuf> {
    let file = without_log(path).ok()?;
    let place: String = file.query_row("select place from log", [], |row| row.get(0)).ok()?;
    Some(place.into())
}

impl Sqlite {
    /// Notes it in the change that is being made, unless the file says so already.
    pub(super) fn note_log(&self) -> Result<(), Refusal> {
        let here = self.path.to_string_lossy();
        if place_of_log(&self.path).is_none_or(|place| place.to_string_lossy() != here) {
            self.file.execute("delete from log", [])?;
            self.file.execute("insert into log values (?)", [&here])?;
        }
        Ok(())
    }

    /// Puts the note into the file itself, with the rest of the change. When another program reads the store at this
    /// moment, that waits for the next change.
    pub(super) fn put_note(&self) -> Result<(), Refusal> {
        let folds = "pragma wal_checkpoint(passive)";
        let told = |row: &rusqlite::Row<'_>| Ok((row.get::<_, i64>(1)?, row.get::<_, i64>(2)?));
        let (all, folded) = self.file.query_row(folds, [], told)?;
        self.is_noted.set(all == folded);
        Ok(())
    }

    pub fn is_noted(&self) -> bool {
        self.is_noted.get()
    }

    /// How much of the log is in the file already. It changes whenever this process writes to the file, but for an erasure,
    /// after which it is 0. It writes nothing.
    pub fn folded(&self) -> i64 {
        let look = "pragma wal_checkpoint(noop)";
        self.file.query_row(look, [], |row| row.get(2)).unwrap_or(0)
    }

    /// Takes the note back. It is in the log, so it reaches the file only together with everything else.
    pub fn needs_no_log(&self) -> Result<(), Refusal> {
        self.file.execute("delete from log", [])?;
        Ok(())
    }
}
