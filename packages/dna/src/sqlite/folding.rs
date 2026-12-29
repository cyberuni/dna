//! Puts the log into the file of a store, so that the file alone tells whether it lacks something that was confirmed.
//!
//! A file can be moved or copied without its log. So before the first capture, the file itself gets a note that it needs
//! its log. The next change takes the note back, and that is only in the log. Whoever puts all of the log into the file,
//! be it DNA, SQLite or a backup by another program, takes the note out with it, and nobody else does.
//!
//! That holds only when the log is put into the file as a whole. So a service does that itself, when nobody reads an
//! earlier state, and between two times it reads the file in a way that keeps every program from writing to it.
//!
//! Each such time has a name. The file has the name of its last one, and the log the names of those that it goes on
//! from. That tells whether a file and a log belong together (D158).

use super::{beside, to_write, without_log, Sqlite};
use crate::ask::Refusal;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use std::{
    cell::{Cell, RefCell},
    fs::File,
    mem::ManuallyDrop,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Condvar, Mutex, PoisonError,
    },
    time::{Duration, Instant, SystemTime},
};

pub const TABLE: &str = "create table if not exists fold (place text not null, needs_log integer not null, \
                         name text not null, earlier text not null, log text not null)";

/// Without locks, SQLite reads a file and its log by itself, and not by what other programs share. That can be about another
/// log, and the right one would seem to be the wrong one.
const ALONE: &str = if cfg!(windows) { "win32-none" } else { "unix-none" };

/// Before the name of the note itself, and not before the earlier ones, so that a log can be searched for it.
const NAMED: &str = "fold:";

/// So many parts of the log are put into the file together, as SQLite does by itself.
const MANY: i64 = 1000;
/// With so many, it waits for whoever reads.
const TOO_MANY: i64 = 4 * MANY;
/// How long nobody of this process reads while another program is waited for that began just now.
const SHORT: Duration = Duration::from_millis(20);
/// After it waited in vain, it does not do so again for so long. The log grows meanwhile, and nothing is lost by that.
const REST: Duration = Duration::from_secs(60);
/// How long it waits for them.
pub const PATIENCE: Duration = Duration::from_secs(5);

/// What a store tells of the last time that its log was put into the file.
#[derive(Clone, Debug, PartialEq)]
struct Fold {
    /// Where the store was.
    place: PathBuf,
    needs_log: bool,
    name: String,
    /// The names of those before it that the same log goes on from.
    earlier: String,
    /// The log at that time, by what its beginning tells. SQLite begins it anew once all of it is in the file.
    log: String,
}

/// Whether the file of a store and the log beside it belong together.
#[derive(Debug, PartialEq)]
pub enum Together {
    /// The file holds everything, and no log is there.
    Whole,
    /// The file needs its log, which was beside this place, and none is here.
    LacksLog(PathBuf),
    /// The log goes on from this file.
    GoesOn,
    /// It does, and so does this one, which was left behind and has more.
    TwoLogs(PathBuf),
    /// The log goes on from another file, or from this one at another time.
    OtherLog,
    /// Neither tells. The log is from a DNA that made no notes, or holds nothing that was confirmed.
    Unsaid,
}

/// Looks at the files alone, and changes none. Nothing of this process may have the store open.
pub fn together(path: &Path) -> Together {
    let alone = without_log(path).and_then(|file| last(&file));
    let left = alone.as_ref().ok().and_then(Option::as_ref);
    let left = left.and_then(|fold| left_behind(path, fold));
    match (fits(path, alone), left) {
        (Together::GoesOn, Some(left)) => Together::TwoLogs(left),
        (together, _) => together,
    }
}

fn fits(path: &Path, alone: rusqlite::Result<Option<Fold>>) -> Together {
    let lacks = || match &alone {
        Ok(Some(fold)) if fold.needs_log => Some(Together::LacksLog(fold.place.clone())),
        _ => None,
    };
    if std::fs::metadata(beside(path, "-wal")).map_or(0, |log| log.len()) == 0 {
        return lacks().unwrap_or(Together::Whole);
    }
    let both = || {
        let file = Connection::open_with_flags_and_vfs(path, OpenFlags::SQLITE_OPEN_READ_ONLY, ALONE)?;
        super::keep_log(&file, true)?;
        file.pragma_update(None, "locking_mode", "exclusive")?;
        last(&file)
    };
    let both = both().unwrap_or(None);
    let Ok(alone) = alone else {
        // A process that stopped while it wrote to the file.
        return Together::Unsaid;
    };
    if both == alone {
        // The log says nothing of its own, unless it holds the very line that the file has.
        return match alone {
            Some(fold) if has_note(&beside(path, "-wal"), &fold) => Together::GoesOn,
            Some(fold) if fold.needs_log => Together::OtherLog,
            _ => Together::Unsaid,
        };
    }
    let Some(both) = both else {
        return Together::OtherLog;
    };
    // The file of a store that was just made has no name yet.
    let name = alone.map(|fold| fold.name).unwrap_or_default();
    let is_same_log = both.needs_log
        || File::open(beside(path, "-wal")).is_ok_and(|log| !both.log.is_empty() && begins(&log) == both.log);
    let goes_on = name == both.name || (is_same_log && both.earlier.split(' ').any(|one| one == name));
    if goes_on {
        Together::GoesOn
    } else {
        Together::OtherLog
    }
}

/// How much of the file that SQLite shares tells about the log as a whole. It is there twice.
const SHARED: usize = 48;

/// Whether the last part of the log that is known of is there. It has a sum over all of the log before it.
fn ends_as_known(log: &File, known: &[u8; SHARED]) -> bool {
    let own = |at: usize| known[at..at + 4].try_into().map_or(0, u32::from_ne_bytes);
    let number = |bytes: &[u8]| bytes.try_into().map_or(0, u32::from_be_bytes);
    let size = match known[14..16].try_into().map_or(0, u16::from_ne_bytes) {
        1 => 65_536,
        size => u64::from(size),
    };
    let Some(before) = own(16).checked_sub(1) else {
        return true;
    };
    let part = read_at::<24>(log, 32 + u64::from(before) * (24 + size));
    part.is_some_and(|part| {
        let mut numbers = [(4, 20), (16, 24), (20, 28)].into_iter();
        part[8..16] == known[32..40] && numbers.all(|(in_log, at)| number(&part[in_log..in_log + 4]) == own(at))
    })
}

/// What the programs that have a store open know of the log beside it.
#[derive(Debug, PartialEq)]
pub enum Known {
    /// All of it, or nobody has the store open.
    All,
    /// Not the newest changes.
    Less,
    /// They know another log.
    Other,
}

/// SQLite has those programs share what they know in a file, and reads the log anew only when nobody has the store open. So
/// a program that opened the store at the moment of a move can know too much or too little, and what is written then would
/// be lost. Nothing of this process may have the store open.
pub fn known_to_others(path: &Path) -> Known {
    let open = |ending| File::open(beside(path, ending)).ok();
    let shared = open("-shm").filter(|shared| holder(shared, 128).is_some());
    let known = shared.and_then(|shared| read_at::<SHARED>(&shared, 0));
    let Some(known) = known else { return Known::All };
    let log = open("-wal");
    let begins = log.as_ref().and_then(|log| read_at::<32>(log, 0));
    let number = |bytes: &[u8]| bytes.try_into().map_or(0, u32::from_be_bytes);
    let own = |at: usize| known[at..at + 4].try_into().map_or(0, u32::from_ne_bytes);
    let (parts, many_pages) = (own(16), own(20));
    if parts == 0 && many_pages > 0 {
        // SQLite takes the size of the store from there too. With an older one it would write over what is in the file.
        let size = match known[14..16].try_into().map_or(0, u16::from_ne_bytes) {
            1 => 65_536,
            size => u64::from(size),
        };
        let is_as_long = |file: std::fs::Metadata| file.len() == size * u64::from(many_pages);
        if !std::fs::metadata(path).is_ok_and(is_as_long) {
            return Known::Other;
        }
    }
    let (Some(log), Some(begins)) = (log, begins) else {
        return if parts == 0 { Known::All } else { Known::Other };
    };
    let salts = &begins[16..24];
    let size = 24 + u64::from(number(&begins[8..12]));
    // The last part that they know has to be the same one here, because a copy of the log can have gone on by itself.
    if parts > 0 && (known[32..40] != *salts || !ends_as_known(&log, &known)) {
        return Known::Other;
    }
    // All of it was put into the file, and it begins anew with what is written next.
    if parts == 0 && number(&known[32..36]) == number(&salts[..4]).wrapping_add(1) {
        return Known::All;
    }
    let after = (u64::from(parts)..).map_while(|part| read_at::<24>(&log, 32 + part * size));
    // The end of a change has the size of the store.
    let mut after = after.take_while(|part| part[8..16] == *salts);
    match after.any(|part| number(&part[4..8]) > 0) {
        true => Known::Less,
        false => Known::All,
    }
}

fn last(file: &Connection) -> rusqlite::Result<Option<Fold>> {
    let is_there = "select exists (select 1 from sqlite_schema where name = 'fold')";
    if !file.query_row(is_there, [], |row| row.get(0))? {
        return Ok(None);
    }
    let read = |row: &rusqlite::Row<'_>| {
        Ok(Fold {
            place: row.get::<_, String>(0)?.into(),
            needs_log: row.get(1)?,
            name: row.get::<_, String>(2)?.trim_start_matches(NAMED).into(),
            earlier: row.get(3)?,
            log: row.get(4)?,
        })
    };
    file.query_row("select * from fold", [], read).optional()
}

/// What a log holds, up to the end of its last whole change, as SQLite [reads it](https://www.sqlite.org/fileformat2.html#walformat).
/// What is after that was cut short, or is left from before the log began anew.
fn current(log: &[u8]) -> &[u8] {
    let Some(begins) = log.get(..32) else { return &[] };
    let word: fn([u8; 4]) -> u32 = if begins[3] & 1 == 1 {
        u32::from_be_bytes
    } else {
        u32::from_le_bytes
    };
    let sums = |sums: (u32, u32), bytes: &[u8]| {
        bytes.as_chunks::<8>().0.iter().fold(sums, |(one, two), pair| {
            let [first, second] = [0, 4].map(|at| pair[at..at + 4].try_into().map_or(0, word));
            let one = one.wrapping_add(first).wrapping_add(two);
            (one, two.wrapping_add(second).wrapping_add(one))
        })
    };
    let number = |bytes: &[u8]| bytes.try_into().map_or(0, u32::from_be_bytes);
    let (mut so_far, mut end) = (sums((0, 0), &begins[..24]), 32);
    let size = 24 + number(&begins[8..12]) as usize;
    for (at, part) in log[32..].chunks_exact(size).enumerate() {
        so_far = sums(sums(so_far, &part[..8]), &part[24..]);
        if part[8..16] != begins[16..24] || so_far != (number(&part[16..20]), number(&part[20..24])) {
            break;
        }
        // The end of a change has the size of the store.
        if number(&part[4..8]) > 0 {
            end = 32 + (at + 1) * size;
        }
    }
    &log[..end]
}

/// Whether the log goes on from the file with this very note. SQLite begins a log anew only once all of it is in the file,
/// so one that has begun and holds nothing yet goes on from the last note that it had before.
fn has_note(log: &Path, fold: &Fold) -> bool {
    let log = std::fs::read(log).unwrap_or_default();
    let whole = current(&log);
    if whole.len() > 32 {
        return holds(whole, &fold.name);
    }
    let Some(begins) = log.get(..32) else { return false };
    let number = |bytes: &[u8]| bytes.try_into().map_or(0, u32::from_be_bytes);
    let parts = log[32..].chunks_exact(24 + number(&begins[8..12]) as usize);
    // The log before this one was written from the start too, and parts of still earlier ones can be left after it.
    let Some((at, newest)) = parts
        .clone()
        .enumerate()
        .find(|(_, part)| part[8..16] != begins[16..24])
    else {
        return false;
    };
    // A change that was cut short can have hidden all of that log. Then only a number that is one lower tells that it is
    // the one before. Often it is, but SQLite can draw a new one too.
    if at > 0 && number(&newest[8..12]).wrapping_add(1) != number(&begins[16..20]) {
        return false;
    }
    let before = parts.filter(|part| part[8..16] == newest[8..16]);
    let long = NAMED.len() + fold.name.len();
    let is_note = |part: &&[u8]| {
        let name = part.strip_prefix(NAMED.as_bytes());
        name.is_some_and(|name| name.iter().all(u8::is_ascii_hexdigit))
    };
    let mut notes = before.rev().filter_map(|part| part.windows(long).rfind(is_note));
    notes.next().is_some_and(|last| last.ends_with(fold.name.as_bytes()))
}

fn holds(log: &[u8], name: &str) -> bool {
    log.windows(name.len().max(1)).any(|part| part == name.as_bytes())
}

/// The log at the place where the file was last, when it goes on from this file too, and has something that the one here
/// does not have. A store that is still there has that log for itself.
fn left_behind(path: &Path, fold: &Fold) -> Option<PathBuf> {
    if !fold.needs_log || fold.place == path || fold.place.exists() {
        return None;
    }
    let left = beside(&fold.place, "-wal");
    let [there, here] = [&left, &beside(path, "-wal")].map(|log| std::fs::read(log).unwrap_or_default());
    let there = current(&there);
    (holds(there, &fold.name) && !current(&here).starts_with(there)).then_some(left)
}

/// The two numbers that SQLite [gives a log](https://www.sqlite.org/fileformat2.html#walformat) each time it begins it
/// anew. Empty when it has not begun.
fn begins(log: &File) -> String {
    read_at::<8>(log, 16).map_or(String::new(), |salts| {
        salts.iter().map(|byte| format!("{byte:02x}")).collect()
    })
}

#[cfg(unix)]
fn read_at<const MANY: usize>(file: &File, at: u64) -> Option<[u8; MANY]> {
    let mut read = [0; MANY];
    std::os::unix::fs::FileExt::read_exact_at(file, &mut read, at).ok()?;
    Some(read)
}

#[cfg(windows)]
fn read_at<const MANY: usize>(file: &File, at: u64) -> Option<[u8; MANY]> {
    let mut read = [0; MANY];
    let many = std::os::windows::fs::FileExt::seek_read(file, &mut read, at).ok()?;
    (many == MANY).then_some(read)
}

/// The other process that holds this one byte of the file that SQLite shares. Those from 123 are for the readers, and 128
/// is for everybody who has the store open. 0 is a process that the system does not name. SQLite documents
/// [what is where](https://www.sqlite.org/walformat.html#the_wal_index_file_format).
#[cfg(unix)]
fn holder(shared: &File, byte: u64) -> Option<u32> {
    use rustix::process::{fcntl_getlk, Flock, FlockType};
    let mut lock = Flock::from(FlockType::WriteLock);
    (lock.start, lock.length) = (byte, 1);
    let held = fcntl_getlk(shared, &lock).ok()??;
    Some(
        held.pid
            .map_or(0, |process| process.as_raw_nonzero().get().unsigned_abs()),
    )
}

/// Windows does not let a file be moved that a process has open.
#[cfg(not(unix))]
fn holder(_: &File, _: u64) -> Option<u32> {
    None
}

#[cfg(unix)]
fn which(file: &std::fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (file.dev(), file.ino())
}

#[cfg(unix)]
fn is_file(place: &Path, wanted: (u64, u64)) -> bool {
    std::fs::metadata(place).is_ok_and(|file| which(&file) == wanted)
}

/// Where an open file is now.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn place_of(file: &File) -> Option<PathBuf> {
    use std::os::fd::AsRawFd;
    std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()
}

#[cfg(target_vendor = "apple")]
fn place_of(file: &File) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    let place = rustix::fs::getpath(file).ok()?;
    Some(std::ffi::OsString::from_vec(place.into_bytes()).into())
}

#[cfg(all(unix, not(any(target_os = "linux", target_os = "android", target_vendor = "apple"))))]
fn place_of(_: &File) -> Option<PathBuf> {
    None
}

/// Keeps the readers of this process out while the log is put into the file.
#[derive(Default)]
pub struct Gate {
    /// How many read, and whether it is closed.
    now: Mutex<(usize, bool)>,
    changed: Condvar,
    /// Whether whoever asks something gives way, and asks again afterwards.
    is_wanted: AtomicBool,
}

/// Somebody who reads.
pub struct Inside(Arc<Gate>);

/// Nobody of this process reads until this is dropped.
struct Closed<'a>(&'a Gate);

impl Gate {
    pub fn enter(self: &Arc<Self>) -> Inside {
        let now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        let is_shut = |(_, is_closed): &mut (usize, bool)| *is_closed || self.is_wanted();
        let open = self.changed.wait_while(now, is_shut);
        open.unwrap_or_else(PoisonError::into_inner).0 += 1;
        Inside(self.clone())
    }

    pub fn is_wanted(&self) -> bool {
        self.is_wanted.load(Ordering::SeqCst)
    }

    /// Told while the lock is held, so that whoever waits does not miss it.
    fn want(&self, is_wanted: bool) {
        let _now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        self.is_wanted.store(is_wanted, Ordering::SeqCst);
        self.changed.notify_all();
    }

    /// `None` when somebody still reads after `patience`. Whoever wants to read waits that long too, so it is short.
    fn close(&self, patience: Duration) -> Option<Closed<'_>> {
        let mut now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        now.1 = true;
        let waited = self
            .changed
            .wait_timeout_while(now, patience, |(readers, _)| *readers > 0);
        let is_read = waited.unwrap_or_else(PoisonError::into_inner).0 .0 > 0;
        // Dropped in either case, and then it is open again.
        let closed = Closed(self);
        (!is_read).then_some(closed)
    }
}

impl Drop for Inside {
    fn drop(&mut self) {
        self.0.now.lock().unwrap_or_else(PoisonError::into_inner).0 -= 1;
        self.0.changed.notify_all();
    }
}

impl Drop for Closed<'_> {
    fn drop(&mut self) {
        self.0.now.lock().unwrap_or_else(PoisonError::into_inner).1 = false;
        self.0.changed.notify_all();
    }
}

/// The files of a store that this process has open, to notice when a person or another program changes which they are, or
/// what is in them. SQLite notices neither.
pub struct Watched {
    place: PathBuf,
    log: Option<File>,
    /// Neither is ever closed, because that would let go of the locks that SQLite has on it.
    file: Option<ManuallyDrop<File>>,
    shared: Option<ManuallyDrop<File>>,
    /// The file as this process wrote it last, and how much of the log was in it.
    written: Mutex<(Option<(u64, SystemTime)>, u32)>,
    /// Once something is not as it was, it stays so.
    is_lost: AtomicBool,
}

impl Watched {
    /// For a store that is open, so all of the files are there.
    fn of(path: &Path) -> Self {
        let watched = Watched {
            place: path.to_owned(),
            log: File::open(beside(path, "-wal")).ok(),
            file: File::open(path).ok().map(ManuallyDrop::new),
            shared: File::open(beside(path, "-shm")).ok().map(ManuallyDrop::new),
            written: Mutex::default(),
            is_lost: AtomicBool::new(false),
        };
        watched.is_folded();
        watched
    }

    /// The file itself, which can be at another place by now.
    fn now(&self) -> Option<(u64, SystemTime)> {
        let file = self.file.as_ref()?.metadata().ok()?;
        Some((file.len(), file.modified().ok()?))
    }

    /// How much of the log SQLite says to be in the file.
    fn folded(&self) -> u32 {
        let told = self.shared.as_ref().and_then(|shared| read_at::<4>(shared, 96));
        told.map_or(0, u32::from_ne_bytes)
    }

    /// The file was written by this process just now.
    fn is_folded(&self) {
        *self.written.lock().unwrap_or_else(PoisonError::into_inner) = (self.now(), self.folded());
    }

    /// Whether something is not as it was, for a question before it is answered. For a moment that is so too while this
    /// process puts the log into the file. Only `is_lost` knows.
    pub fn is_changed(&self) -> bool {
        let written = self.written.lock().unwrap_or_else(PoisonError::into_inner).0;
        self.now() != written || !self.is_shared() || self.is_log_written_over()
    }

    /// For the thread that writes, before it writes and before it confirms. `cp` can write another store into the files, and
    /// the file that SQLite shares can be another one now. Nothing that is confirmed then would be kept.
    pub fn is_lost(&self) -> bool {
        let (now, folded) = (self.now(), self.folded());
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        // Another program may put the log into the file, and says so.
        if now == written.0 || (folded > 0 && folded != written.1) {
            *written = (now, folded);
        }
        let is_lost = now != written.0 || !self.is_shared() || self.is_log_written_over();
        self.is_lost.fetch_or(is_lost, Ordering::SeqCst) || is_lost
    }

    /// `cp` can write into the log too. Another program that writes to the store changes what is shared as well, and then
    /// this says nothing.
    fn is_log_written_over(&self) -> bool {
        let known = || read_at::<{ 2 * SHARED }>(self.shared.as_ref()?, 0);
        let (Some(log), Some(before)) = (&self.log, known()) else {
            return false;
        };
        let (Some(one), other) = (before.first_chunk::<SHARED>(), &before[SHARED..]) else {
            return false;
        };
        one == other && !ends_as_known(log, one) && known() == Some(before)
    }

    pub fn was_lost(&self) -> bool {
        self.is_lost.load(Ordering::SeqCst)
    }

    /// Whether no other file is where the programs that open the store find what they share. Whoever uses another one knows
    /// nothing of what is written here from now on, and writes over it. When there is none, the next program makes it from
    /// all that the log holds.
    #[cfg(unix)]
    pub fn is_shared(&self) -> bool {
        // Nobody can open a log that is in no folder any more.
        let log = self.log.as_ref().and_then(|log| log.metadata().ok());
        if log.is_some_and(|log| std::os::unix::fs::MetadataExt::nlink(&log) == 0) {
            return true;
        }
        let place = self.place_of_log();
        let there = std::fs::metadata(beside(place.as_deref().unwrap_or(&self.place), "-shm"));
        let own = self.shared.as_ref().and_then(|shared| shared.metadata().ok());
        there.map_or(true, |there| own.is_some_and(|own| which(&own) == which(&there)))
    }

    /// Windows does not let a file be moved that a process has open.
    #[cfg(not(unix))]
    pub fn is_shared(&self) -> bool {
        true
    }

    /// The place of a store that this log is beside now.
    #[cfg(unix)]
    fn place_of_log(&self) -> Option<PathBuf> {
        let log = place_of(self.log.as_ref()?)?;
        Some(PathBuf::from(log.to_str()?.strip_suffix("-wal")?))
    }

    /// Whether a program that opens the store at its place gets this log.
    #[cfg(unix)]
    fn has_log_in_place(&self) -> bool {
        let log = self.log.as_ref().and_then(|log| log.metadata().ok());
        log.is_some_and(|log| is_file(&beside(&self.place, "-wal"), which(&log)))
    }

    /// Windows does not let a file be moved that a process has open.
    #[cfg(not(unix))]
    fn has_log_in_place(&self) -> bool {
        true
    }

    /// Whether nobody else can have this log. The file and the log can be moved apart, and then the log can be beside
    /// another file, and the service of that one goes on with it. Nobody else begins at the place of this service.
    #[cfg(unix)]
    fn has_its_log(&self) -> bool {
        let Some(log) = self.log.as_ref().and_then(|log| log.metadata().ok()) else {
            return false;
        };
        if std::os::unix::fs::MetadataExt::nlink(&log) == 0 || self.has_log_in_place() {
            return true;
        }
        let file = self.file.as_ref().and_then(|file| file.metadata().ok());
        let file = file.as_ref().map(which);
        self.place_of_log()
            .zip(file)
            .is_some_and(|(place, file)| is_file(&place, file))
    }

    /// Windows does not let a file be moved that a process has open.
    #[cfg(not(unix))]
    fn has_its_log(&self) -> bool {
        true
    }

    /// Another process that reads a state of the store from before `end`, which is a place in the log.
    fn reads_earlier(&self, end: i64) -> Option<u32> {
        let shared = self.shared.as_ref()?;
        (0..5).find_map(|slot| {
            let process = holder(shared, 123 + slot)?;
            // The first slot is for those that read the file alone, and keep everybody from writing to it.
            let upto = read_at::<4>(shared, 100 + 4 * slot).map_or(0, u32::from_ne_bytes);
            (slot == 0 || i64::from(upto) < end).then_some(process)
        })
    }
}

/// What a service needs to keep the note in the file.
pub struct Folding {
    /// It reads the file as it was when the log was put into it last. As long as it does, SQLite lets no program put more
    /// of the log there. It is opened while all of the log is in the file, so it reads nothing of a log that lies beside it.
    held: RefCell<Option<Connection>>,
    /// The note is in the log too, so the next change takes it back.
    is_said: Cell<bool>,
    /// Nothing was written yet, and no question was asked to give way. That is done once, or a long one could be broken off
    /// again and again.
    is_first: Cell<bool>,
    /// Another program was waited for in vain. Until then, nobody waits for it again.
    rests: Cell<Option<Instant>>,
    /// For copies, which another thread writes.
    spare: Arc<Spare>,
    watched: Arc<Watched>,
}

/// Connections that were opened together with the store. SQLite finds a log by its name, but this process shares what it
/// knows of the log by the file. So one that is opened after the log was moved reads the parts of the right log in
/// whatever lies at its place: nothing, or the log of another store.
#[derive(Default)]
struct Spare(Mutex<Vec<Connection>>);

/// A connection that goes back once it is dropped, and reads nothing then. One that was opened later is closed.
pub(super) struct Lent {
    file: Option<Connection>,
    to: Arc<Spare>,
}

/// So many copies can be made at once after the log was moved.
const SPARE: usize = 2;

impl Spare {
    /// For a store that is open.
    fn of(path: &Path) -> Result<Self, rusqlite::Error> {
        let files = (0..SPARE).map(|_| open_whole(path)).collect::<Result<_, _>>()?;
        Ok(Spare(Mutex::new(files)))
    }

    fn lend(self: &Arc<Self>) -> Option<Lent> {
        let file = self.0.lock().unwrap_or_else(PoisonError::into_inner).pop()?;
        Some(Lent {
            file: Some(file),
            to: self.clone(),
        })
    }
}

impl std::ops::Deref for Lent {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.file.as_ref().expect("it goes back only when this is dropped")
    }
}

impl Drop for Lent {
    fn drop(&mut self) {
        let Some(file) = self.file.take() else { return };
        // It must hold no state of the store, because then the log could not be put into the file.
        if !file.is_autocommit() && file.execute_batch("rollback").is_err() {
            return;
        }
        let _ = file.execute_batch("pragma shrink_memory");
        let mut files = self.to.0.lock().unwrap_or_else(PoisonError::into_inner);
        if files.len() < SPARE {
            files.push(file);
        }
    }
}

/// SQLite opens the log with the first question, so one is asked.
fn open_whole(path: &Path) -> Result<Connection, rusqlite::Error> {
    let file = to_write(path, false)?;
    super::keep_log(&file, true)?;
    file.query_row("select count(*) from mark", [], |_| Ok(()))?;
    Ok(file)
}

impl Folding {
    /// For a store that is open.
    pub fn of(path: &Path) -> Result<Self, rusqlite::Error> {
        Ok(Folding {
            held: RefCell::default(),
            is_said: Cell::default(),
            is_first: Cell::new(true),
            rests: Cell::default(),
            spare: Arc::new(Spare::of(path)?),
            watched: Arc::new(Watched::of(path)),
        })
    }
}

impl Sqlite {
    /// A connection for a copy. `None` when all are lent, and one that is opened now would not have the log of this store.
    pub(super) fn to_copy(&self) -> Result<Option<Lent>, rusqlite::Error> {
        let spare = self
            .folding
            .as_ref()
            .map(|folding| folding.spare.clone())
            .unwrap_or_default();
        if let Some(lent) = spare.lend() {
            return Ok(Some(lent));
        }
        // Asked before and after, because the log can be moved in between.
        let is_own = || self.folding.as_ref().is_none_or(|one| one.watched.has_log_in_place());
        if !is_own() {
            return Ok(None);
        }
        let file = open_whole(&self.path)?;
        // It goes back to nobody. Only those that were opened together with the store are lent again.
        Ok(is_own().then(|| Lent {
            file: Some(file),
            to: Arc::default(),
        }))
    }

    /// Has the file say that it needs its log, before anything is confirmed that only the log holds. Another program that
    /// reads is waited for so long, and the questions of this process are waited for longer.
    fn begin_log(&self, patience: Duration) -> Result<(), Refusal> {
        let Some(folding) = self.folding.as_ref().filter(|one| one.held.borrow().is_none()) else {
            return Ok(());
        };
        let until = Instant::now() + patience;
        // Not even when a service of before left a note. An older copy of the log would fit that one.
        let folded = self.fold_whole(folding, until, until + 12 * patience);
        self.want_no_more(folding);
        if folded?.is_none() {
            let process = folding.watched.reads_earlier(i64::MAX).unwrap_or(0);
            return Err(Refusal::Read(process));
        }
        folding.is_first.set(false);
        self.hold(folding)
    }

    /// Lets questions go on. When they were asked to give way, they are not asked again.
    fn want_no_more(&self, folding: &Folding) {
        if self.gate.is_wanted() {
            folding.is_first.set(false);
            self.gate.want(false);
        }
    }

    pub(super) fn begins_log(&self) -> Result<(), Refusal> {
        self.begin_log(PATIENCE)
    }

    /// Whether something can be written now, without waiting for whoever reads.
    pub fn may_write_now(&self) -> bool {
        self.begin_log(Duration::ZERO).is_ok()
    }

    fn hold(&self, folding: &Folding) -> Result<(), Refusal> {
        let held = to_write(&self.path, false)?;
        super::keep_log(&held, true)?;
        held.execute_batch("begin")?;
        held.query_row("select count(*) from fold", [], |_| Ok(()))?;
        *folding.held.borrow_mut() = Some(held);
        Ok(())
    }

    /// In the change that is being made: from here on, whoever has all of the log lacks nothing.
    pub(super) fn end_note(&self) -> Result<(), Refusal> {
        // Where the store is has to be known only while its log is needed. Whoever gets the file later does not learn it.
        let end = "update fold set needs_log = 0, log = ?, place = '' where needs_log";
        match &self.folding {
            Some(folding) if folding.is_said.replace(false) => {
                let log = folding.watched.log.as_ref().map(begins).unwrap_or_default();
                self.file.execute(end, [log])?;
            }
            Some(_) => {}
            None => drop(self.file.execute(end, [""])?),
        }
        Ok(())
    }

    fn end_note_now(&self) -> Result<(), Refusal> {
        self.file.execute_batch("begin immediate")?;
        self.end_note()
            .and_then(|()| Ok(self.file.execute_batch("commit")?))
            .inspect_err(|_| drop(self.file.execute_batch("rollback")))
    }

    /// Puts everything into the file, together with a note that it needs its log. `None` when another program still reads
    /// after `until`, or this process after `until_own`. Questions are answered while it waits for that,
    /// but once, before the first change, they give way for as long as `PATIENCE`.
    fn fold_whole<'a>(
        &'a self,
        folding: &Folding,
        until: Instant,
        until_own: Instant,
    ) -> Result<Option<Closed<'a>>, Refusal> {
        // Until when questions give way, once they were asked to.
        let mut give_way: Option<Instant> = None;
        loop {
            let mut waits_for_own = false;
            if folding.watched.reads_earlier(i64::MAX).is_none() {
                let left = until_own.saturating_duration_since(Instant::now());
                match self.gate.close(left.min(SHORT)) {
                    Some(closed) if self.fold_now(folding)? => return Ok(Some(closed)),
                    Some(_) => {}
                    None if left.is_zero() => return Ok(None),
                    None => {
                        waits_for_own = true;
                        let now = Instant::now();
                        if folding.is_first.get() && now < *give_way.get_or_insert(now + PATIENCE) {
                            self.gate.want(true);
                        } else {
                            self.want_no_more(folding);
                        }
                    }
                }
            } else {
                // For another program nobody has to give way.
                self.want_no_more(folding);
            }
            if folding.watched.is_lost() || (Instant::now() >= until && !waits_for_own) {
                return Ok(None);
            }
            std::thread::sleep(if waits_for_own { SHORT } else { Duration::from_millis(5) });
        }
    }

    /// Nothing is confirmed until the note is taken back in the log. A file that is written only in part has a note all the
    /// same, the one of before or this one. `false` when somebody began to read just now. Nobody of this process reads.
    fn fold_now(&self, folding: &Folding) -> Result<bool, Refusal> {
        let before = last(&self.file)?;
        let log = folding.watched.log.as_ref().map(begins).unwrap_or_default();
        let earlier = before.map_or(String::new(), |fold| {
            match !log.is_empty() && (fold.needs_log || fold.log == log) {
                true => format!("{} {}", fold.earlier, fold.name),
                false => fold.name,
            }
        });
        self.file.execute_batch("begin immediate; delete from fold")?;
        folding.is_said.set(true);
        let place = self.path.to_string_lossy();
        self.file
            .execute(
                "insert into fold values (?, 1, 'fold:' || lower(hex(randomblob(16))), ?, '')",
                params![place, earlier],
            )
            .and_then(|_| self.file.execute_batch("commit"))
            .inspect_err(|_| drop(self.file.execute_batch("rollback")))?;
        let (end, until) = (self.parts(), Instant::now() + SHORT);
        while !folding.watched.is_lost() {
            if folding.watched.reads_earlier(end).is_none() {
                folding.held.take();
                let told = |row: &rusqlite::Row<'_>| Ok((row.get::<_, i64>(1)?, row.get::<_, i64>(2)?));
                let (all, folded) = self.file.query_row("pragma wal_checkpoint(passive)", [], told)?;
                folding.watched.is_folded();
                if all == folded {
                    return Ok(true);
                }
            }
            if Instant::now() >= until {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        // Before anybody reads again, so that no state with the note is copied.
        self.end_note_now()?;
        Ok(false)
    }

    /// Does so again once the log is long, as SQLite does by itself for other programs.
    pub(super) fn fold_when_long(&self, folding: &Folding) -> Result<(), Refusal> {
        let parts = self.parts();
        if parts < MANY {
            return Ok(());
        }
        let now = Instant::now();
        let waits = parts >= TOO_MANY && folding.rests.get().is_none_or(|rests| now >= rests);
        // A copy of this process can read for minutes, so that is not waited for.
        let (until, until_own) = if waits {
            (now + PATIENCE, now + SHORT)
        } else {
            (now, now)
        };
        let closed = self.fold_whole(folding, until, until_own)?;
        if closed.is_some() {
            self.hold(folding)?;
        } else if waits {
            folding.rests.set(Some(Instant::now() + REST));
        }
        // Before anybody reads again, so that no state with the note is copied.
        self.end_note_now()
    }

    /// Empties the log into the file that is open here, also when that file was moved or replaced. The file holds everything
    /// by itself then. `false` when somebody reads an earlier state until `until`.
    pub fn fold(&self, until: Instant) -> Result<bool, Refusal> {
        let empty = || {
            let left = until.saturating_duration_since(Instant::now());
            self.file.busy_timeout(left)?;
            let is_busy = self
                .file
                .query_row("pragma wal_checkpoint(truncate)", [], |row| row.get::<_, i64>(0));
            self.file.busy_timeout(PATIENCE)?;
            Ok::<_, Refusal>(is_busy? == 0)
        };
        let Some(folding) = &self.folding else {
            return empty();
        };
        let watched = &folding.watched;
        if !watched.has_its_log() || watched.is_lost() {
            return Ok(false);
        }
        // What was asked before the end is answered (R553).
        folding.is_first.set(false);
        let Some(_closed) = self.fold_whole(folding, until, until)? else {
            return Ok(false);
        };
        // Only this is left to be written. It is in one piece, so the file is never without a part and without a note.
        self.end_note_now()?;
        if watched.is_lost() {
            return Ok(false);
        }
        let is_empty = empty();
        watched.is_folded();
        is_empty
    }

    /// Whether there is nothing to put into the file.
    pub fn has_empty_log(&self) -> bool {
        let log = self.folding.as_ref().and_then(|folding| folding.watched.log.as_ref());
        log.is_some_and(|log| log.metadata().is_ok_and(|log| log.len() == 0))
    }

    /// How much is in the log. It writes nothing.
    fn parts(&self) -> i64 {
        let look = "pragma wal_checkpoint(noop)";
        self.file.query_row(look, [], |row| row.get(1)).unwrap_or(0)
    }

    /// What a service looks at before it writes and before it confirms.
    pub fn watched(&self) -> Arc<Watched> {
        match &self.folding {
            Some(folding) => folding.watched.clone(),
            None => Arc::new(Watched::of(&self.path)),
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::{
        capture::{NewView, Who},
        store::Store,
    };

    fn open(path: &Path) -> Sqlite {
        Sqlite::open_alone(path, &|| true, false).unwrap()
    }

    fn say(store: &mut Sqlite, text: &str) {
        let new = NewView {
            name: text.into(),
            by: Some(Who::Named("me".into())),
            ..Default::default()
        };
        store.capture(&new.capture(&*store).unwrap(), 1).unwrap();
    }

    fn said(file: &Connection) -> Vec<String> {
        let mut find = file
            .prepare("select content from datum where content like 'said%' order by id")
            .unwrap();
        let found = find.query_map([], |row| row.get(0)).unwrap();
        found.collect::<Result<_, _>>().unwrap()
    }

    /// The log of another store, which began as a duplicate of this one, is at the place of the log when a third copy
    /// begins. That one is refused, and leaves nothing that a later copy could read with.
    ///
    /// copy#R700
    #[test]
    fn a_connection_that_was_opened_after_the_log_was_moved_is_never_lent() {
        let folder = tempfile::tempdir().unwrap();
        let place = |name: &str| folder.path().join(name);
        Sqlite::open(&place("a.dna")).unwrap();
        let mut ours = open(&place("a.dna"));
        say(&mut ours, "said before");
        assert!(ours.fold(Instant::now() + PATIENCE).unwrap());
        drop(ours);
        std::fs::copy(place("a.dna"), place("b.dna")).unwrap();
        let (mut ours, mut theirs) = (open(&place("a.dna")), open(&place("b.dna")));
        say(&mut ours, "said by us");
        say(&mut theirs, "said by them");
        assert_eq!(said(&theirs.file), ["said before", "said by them"]);

        let lent = [ours.to_copy().unwrap().unwrap(), ours.to_copy().unwrap().unwrap()];
        std::fs::rename(place("a.dna-wal"), place("kept-wal")).unwrap();
        std::fs::copy(place("b.dna-wal"), place("a.dna-wal")).unwrap();
        // The other store would be read in place of this one.
        assert_eq!(said(&open_whole(&place("a.dna")).unwrap()), said(&theirs.file));
        assert!(ours.to_copy().unwrap().is_none());
        drop(lent);
        let again = [ours.to_copy().unwrap().unwrap(), ours.to_copy().unwrap().unwrap()];
        for file in &again {
            assert_eq!(said(file), ["said before", "said by us"]);
        }
        assert_eq!(said(&ours.file), ["said before", "said by us"]);

        // With its log back, a third is made, and that one is not lent again either.
        std::fs::rename(place("kept-wal"), place("a.dna-wal")).unwrap();
        let third = ours.to_copy().unwrap().unwrap();
        assert_eq!(said(&third), ["said before", "said by us"]);
        drop(again);
        drop(third);
        let spare = &ours.folding.as_ref().unwrap().spare;
        assert_eq!(spare.0.lock().unwrap().len(), SPARE);
    }
}
