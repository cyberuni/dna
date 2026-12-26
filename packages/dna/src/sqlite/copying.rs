//! Writes a copy of the store while it stays in use. The copy is a private file under another name until it is whole.
//! Then it gets its own name in one step that replaces nothing.

use super::{beside, number_if_any, stored::stored, to_write, Sqlite};
use crate::{
    ask::Refusal,
    copy::{plan_copy, plan_withdrawal, CopyRefusal, Request},
    datum::{Id, Recording},
};
use rusqlite::{
    backup::{Backup, StepResult},
    params, Connection, OptionalExtension,
};
use std::{
    collections::HashSet,
    fs::{self, File, Metadata, OpenOptions},
    io::ErrorKind,
    path::{Path, PathBuf},
    time::Duration,
};

/// Pages copied in one go, 8 MiB. Between two of them the copy can be ended.
const AT_ONCE: i32 = 2048;
/// What the store notes of a copy: it is whole and at its place, or it failed and must not be there.
const FINISHED: i64 = 1;
const FAILED: i64 = 2;
/// Files that DNA would take for a part of the store at a place.
const BESIDE: &[&str] = &["-wal", "-shm", "-journal", ".lock", ".door"];

/// A copy that is recorded, with the store as it was at that moment.
pub struct Begun {
    pub token: String,
    pub record: Id,
    pub recording: Recording,
    pub place: PathBuf,
    from: Connection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    /// The copy is at its place.
    Finished,
    /// There is none. What was written is gone, and the record is withdrawn.
    Withdrawn,
    /// The disk of the place cannot be reached now. It has to be tried again.
    Left,
}

/// The file that is written, and the name that keeps any other store from making a copy at the same place.
fn names(place: &Path, token: &str) -> (PathBuf, PathBuf) {
    (beside(place, &format!(".copying-{token}")), beside(place, ".copying"))
}

fn folder(place: &Path) -> &Path {
    place.parent().unwrap_or(Path::new("/"))
}

#[cfg(unix)]
fn device(folder: &Path) -> Option<i64> {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(folder).ok().map(|folder| folder.dev() as i64)
}

#[cfg(not(unix))]
fn device(folder: &Path) -> Option<i64> {
    folder.exists().then_some(0)
}

#[cfg(unix)]
fn same_file(one: &Metadata, other: &Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    (one.dev(), one.ino()) == (other.dev(), other.ino())
}

#[cfg(not(unix))]
fn same_file(one: &Metadata, other: &Metadata) -> bool {
    one.len() == other.len() && one.modified().ok() == other.modified().ok()
}

/// Whether the file also has the name of the copy, or another one that the copy was moved to since.
fn is_in_place(written: &Metadata, claim: &Path, place: &Path) -> bool {
    let is_it = |path: &Path| fs::symlink_metadata(path).is_ok_and(|file| same_file(&file, written));
    #[cfg(unix)]
    {
        let own = 1 + u64::from(is_it(claim));
        std::os::unix::fs::MetadataExt::nlink(written) > own || is_it(place)
    }
    #[cfg(not(unix))]
    {
        let _ = claim;
        is_it(place)
    }
}

fn is_there(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn remove(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Removes the names that DNA gave the file while it wrote it, and nothing else.
fn remove_written(place: &Path, token: &str) -> std::io::Result<()> {
    let (written, claim) = names(place, token);
    if let (Ok(ours), Ok(there)) = (fs::symlink_metadata(&written), fs::symlink_metadata(&claim)) {
        if same_file(&ours, &there) {
            remove(&claim)?;
        }
    }
    for ending in ["-wal", "-shm", "-journal", ""] {
        remove(&beside(&written, ending))?;
    }
    Ok(())
}

/// Makes the file that is written, readable by its user only, and claims the place.
fn claim(place: &Path, token: &str) -> Result<(), CopyRefusal> {
    let bad = |why: &str| CopyRefusal::BadPlace(why.into());
    let (written, claim) = names(place, token);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let file = options.open(&written).map_err(|error| bad(&error.to_string()))?;
    #[cfg(unix)]
    {
        let known = file.metadata().map_err(|error| bad(&error.to_string()))?;
        if std::os::unix::fs::MetadataExt::mode(&known) & 0o077 != 0 {
            return Err(bad("files on this drive cannot be kept from other users"));
        }
    }
    drop(file);
    let there = std::iter::once(place.to_owned()).chain(BESIDE.iter().map(|ending| beside(place, ending)));
    if let Some(taken) = there.into_iter().find(|path| is_there(path)) {
        return Err(CopyRefusal::Taken(taken));
    }
    fs::hard_link(&written, &claim).map_err(|error| match error.kind() {
        ErrorKind::AlreadyExists => CopyRefusal::Taken(claim.clone()),
        _ => bad(&format!("this drive cannot put a file in place in one step: {error}")),
    })
}

impl Sqlite {
    /// Records a copy, and holds on to the store as it is then.
    pub fn begin_copy(&mut self, request: &Request, now: i64) -> Result<Begun, CopyRefusal> {
        let place = &request.place;
        let text = place
            .to_str()
            .ok_or_else(|| CopyRefusal::BadPlace("its path is not plain text".into()))?;
        let on = device(folder(place)).ok_or_else(|| CopyRefusal::BadPlace("its folder does not exist".into()))?;
        let token: String = self
            .file
            .query_row("select lower(hex(randomblob(8)))", [], |row| row.get(0))
            .map_err(Refusal::from)?;
        // Noted before there is any file, so that whatever happens next can be cleared up.
        self.file
            .execute(
                "insert into copying (token, place, device) values (?, ?, ?)",
                params![token, text, on],
            )
            .map_err(Refusal::from)?;
        let begun = claim(place, &token).and_then(|()| {
            let written = self.change(|| {
                let written = plan_copy(self, self.next()?, now, text, request.by, request.why)?;
                self.write(&written)?;
                self.file.execute(
                    "update copying set record = ? where token = ?",
                    params![stored(written.datums[0].id), token],
                )?;
                Ok::<_, Refusal>(written)
            })?;
            Ok(written)
        });
        let written = match begun {
            Ok(written) => written,
            Err(refusal) => {
                let _ = self.settle_copy(&token, now);
                return Err(refusal);
            }
        };
        // Nothing else writes to the store until this returns, so it sees the record and nothing later.
        let hold = || {
            let from = to_write(&self.path, false)?;
            from.execute_batch("begin")?;
            // Another store can be at the place by now.
            let record = [stored(written.datums[0].id)];
            from.query_row("select 1 from datum where id = ?", record, |_| Ok(()))?;
            Ok::<_, rusqlite::Error>(from)
        };
        match hold() {
            Ok(from) => Ok(Begun {
                token,
                record: written.datums[0].id,
                recording: written.recording,
                place: place.clone(),
                from,
            }),
            Err(error) => {
                let _ = self.settle_copy(&token, now);
                Err(CopyRefusal::NotFinished(error.to_string()))
            }
        }
    }

    /// Settles a copy when its writing ended. One that failed is taken away, also when it reached its place already, and
    /// that is noted first, because the disk of the place may not let it be removed now (R711).
    pub fn end_copy(&mut self, token: &str, is_made: bool, now: i64) -> Result<Settled, Refusal> {
        if !is_made {
            self.file.execute(
                "update copying set finished = ? where token = ?",
                params![FAILED, token],
            )?;
        }
        self.settle_copy(token, now)
    }

    /// Finds out whether a copy was finished, and removes what is left of it when it was not.
    pub fn settle_copy(&mut self, token: &str, now: i64) -> Result<Settled, Refusal> {
        let row = self
            .file
            .query_row(
                "select place, device, record, finished from copying where token = ?",
                [token],
                |row| {
                    Ok((
                        PathBuf::from(row.get::<_, String>(0)?),
                        row.get::<_, Option<i64>>(1)?,
                        number_if_any(row, 2)?,
                        row.get::<_, i64>(3)?,
                    ))
                },
            )
            .optional()?;
        let Some((place, on, record, noted)) = row else {
            return Ok(Settled::Withdrawn);
        };
        let (mut finished, failed) = (noted == FINISHED, noted == FAILED);
        let (written, claim) = names(&place, token);
        match fs::symlink_metadata(&written) {
            Ok(file) if failed => {
                let is_ours = fs::symlink_metadata(&place).is_ok_and(|there| same_file(&there, &file));
                if is_ours && remove(&place).is_err() {
                    return Ok(Settled::Left);
                }
            }
            Ok(file) if !finished && is_in_place(&file, &claim, &place) => {
                finished = true;
                self.file.execute(
                    "update copying set finished = ? where token = ?",
                    params![FINISHED, token],
                )?;
            }
            Ok(_) => {}
            // It is gone only when this is still the same disk. Another one may be missing from here.
            Err(_) if device(folder(&place)) != on => return Ok(Settled::Left),
            Err(error) if error.kind() != ErrorKind::NotFound => return Ok(Settled::Left),
            Err(_) => {}
        }
        if remove_written(&place, token).is_err() {
            return Ok(Settled::Left);
        }
        self.change(|| {
            if let Some(record) = record.filter(|_| !finished) {
                self.write(&plan_withdrawal(self, self.next()?, now, record)?)?;
            }
            self.file.execute("delete from copying where token = ?", [token])?;
            Ok::<_, Refusal>(())
        })?;
        Ok(if finished {
            Settled::Finished
        } else {
            Settled::Withdrawn
        })
    }

    /// Clears up after copies that were cut short, apart from those that are being made. Returns whether any is left.
    pub fn settle_copies(&mut self, being_made: &HashSet<String>, now: i64) -> Result<bool, Refusal> {
        let tokens: Vec<String> = {
            let mut find = self.file.prepare_cached("select token from copying")?;
            let found = find.query_map([], |row| row.get(0))?;
            found.collect::<Result<_, _>>()?
        };
        let mut is_left = false;
        for token in tokens.iter().filter(|token| !being_made.contains(*token)) {
            is_left |= self.settle_copy(token, now)? == Settled::Left;
        }
        Ok(is_left)
    }

    /// Empties the log into the file that is open here, also when that file was moved or replaced. `false` when another
    /// reader of the file held it up.
    pub fn fold(&self) -> Result<bool, Refusal> {
        let is_busy = "pragma wal_checkpoint(truncate)";
        Ok(self.file.query_row(is_busy, [], |row| row.get::<_, i64>(0))? == 0)
    }

    /// The same, without waiting for other programs, here and in all that follows.
    pub fn fold_at_once(&self) -> Result<bool, Refusal> {
        self.file.busy_timeout(std::time::Duration::ZERO)?;
        self.fold()
    }
}

impl Begun {
    /// Writes the copy and puts it in place. It needs nothing from the store, which goes on meanwhile.
    pub fn write(self, go_on: impl Fn() -> bool) -> Result<(), CopyRefusal> {
        let failed = |why: String| CopyRefusal::NotFinished(why);
        let in_file = |error: rusqlite::Error| failed(error.to_string());
        let on_disk = |error: std::io::Error| failed(error.to_string());
        let ended = || failed("DNA was told to stop".into());
        let (written, _) = names(&self.place, &self.token);
        let mut copy = to_write(&written, false).map_err(in_file)?;
        {
            let backup = Backup::new(&self.from, &mut copy).map_err(in_file)?;
            loop {
                if !go_on() {
                    return Err(ended());
                }
                match backup.step(AT_ONCE).map_err(in_file)? {
                    StepResult::Done => break,
                    StepResult::More => {}
                    _ => std::thread::sleep(Duration::from_millis(5)),
                }
            }
        }
        drop(self.from);
        let finish = || {
            // One file, with no log beside it.
            copy.pragma_update(None, "journal_mode", "delete")?;
            copy.pragma_update(None, "synchronous", "full")?;
            copy.pragma_update(None, "secure_delete", "on")?;
            copy.execute_batch("begin immediate; delete from copying; delete from erasing; delete from log;")?;
            // Whoever opens it first draws the mark for what it records from here on.
            copy.execute(
                "insert into mark (mark, first) values ('', ?)",
                [stored(self.recording.id.later(1))],
            )?;
            copy.execute_batch("commit")
        };
        finish().map_err(in_file)?;
        copy.close().map_err(|(_, error)| in_file(error))?;
        File::open(&written).and_then(|file| file.sync_all()).map_err(on_disk)?;
        if !go_on() {
            return Err(ended());
        }
        // Opened first, so that a folder that cannot be opened is known before the copy is at its place.
        #[cfg(unix)]
        let folder = File::open(folder(&self.place)).map_err(on_disk)?;
        fs::hard_link(&written, &self.place).map_err(|error| match error.kind() {
            ErrorKind::AlreadyExists => failed(format!("something else is at {} now", self.place.display())),
            _ => on_disk(error),
        })?;
        #[cfg(unix)]
        // Without this the copy may not outlast a power cut. Then it is not finished, and is taken away (`end_copy`).
        folder.sync_all().map_err(on_disk)?;
        Ok(())
    }
}
