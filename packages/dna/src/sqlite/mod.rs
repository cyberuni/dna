//! A store in one SQLite file. It finds and keeps datums, and decides nothing about what they mean.

mod bringing;
mod checking;
mod copying;
mod erasing;
mod fields;
mod folding;
mod linking;
mod names;
mod newest;
mod packed;
mod raising;
mod stating;
mod stored;
mod words;

pub use copying::{Begun, Settled};
pub use folding::{known_to_others, together, Known, Together, Watched, PATIENCE};

use self::{
    folding::{Folding, Gate},
    stored::{restored, stored},
};
use crate::{
    ask::{
        inside::EntriesOf, words::caseless, Is, Linking, Network, Place, Proposed, Refusal, Telling, Toward, Which,
        Words,
    },
    capture::{as_datum, prepare, Capture, CaptureRefusal, Written},
    check::Checked,
    datum::{vocabulary as v, Body, Content, Datum, Id, Recording},
    follow::{Change, BEGINNING},
    forget::{plan_drop, plan_erasure, DropRefusal, Dropped, EraseRefusal, Erased, Erasure, Request},
    store::Store,
};
use rusqlite::{
    config::DbConfig,
    ffi::ErrorCode,
    params, params_from_iter,
    types::{Value, ValueRef},
    Connection, OpenFlags, OptionalExtension, Row,
};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashSet},
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

/// The form of the file. A store written in a later form is refused and left alone (R10).
pub const FORM: i64 = 9;
/// The oldest form that is read. Every form before 5 was written only before the first release. Form 4 is given the newest
/// one, and forms 1 to 3 are refused (R26, D117).
const EARLIEST_FORM: i64 = 4;

/// After so many steps of SQLite, far less than a millisecond, a question looks whether somebody waits for it.
const LOOKS_AFTER: i32 = 1000;

const TABLES: &str = "
create table datum (id integer primary key, kind integer not null, content, links blob not null);
create table attached (target integer, role integer, field integer, datum integer, primary key (target, role, field, datum)) without rowid;
create table place (target integer, unplaced integer, position real, datum integer, primary key (target, unplaced, position, datum)) without rowid;
create table newest (target integer primary key, membership integer not null);
create index newest_first on newest (membership, target);
create table recording (id integer primary key, first integer not null, at integer not null unique, by integer not null, source integer, why integer);
create table handle (text text, datum integer, primary key (text, datum)) without rowid;
create table erasing (datum integer primary key);
create table mark (mark text not null, first integer not null);
create table copying (token text primary key, place text not null, device integer, record integer, finished integer not null default 0) without rowid;
";

/// The form that brought the view of a recording, and what each entry brings into it.
const VIEWS_FORM: i64 = 7;
/// The form in which a view is what is seen, and no more a list of authors.
const SEEN_FORM: i64 = 8;
/// The form that brought the word `dna:description`, and the list of the fields.
const FIELDS_FORM: i64 = 9;

/// Holds only the few datums that connect something in the role `derived_from`. SQLite keeps it up by itself, also for an
/// older DNA that does not know it, so it needs no later form.
fn derivations_index() -> String {
    let role = stored(v::DERIVED_FROM);
    format!("create index if not exists derivation on attached (datum) where role = {role}")
}

/// `attached.field` is the field that the pointing datum names, so one field of a thing with many facts is found at
/// once. A datum that names several is looked at itself. Neither number is that of a datum.
const NO_FIELD: i64 = 0;
const SEVERAL_FIELDS: i64 = i64::MIN;

/// The facts of a field that say a text.
const SAYING: &str = "select datum.id from attached cross join datum on datum.id = attached.datum \
                      where attached.target = ? and attached.role = ? and datum.kind = ? and datum.content = ?";

/// The facts of a field with their texts. A comparison without regard to letter case reads them all, but for the field
/// `name`, which has an index.
const EVERY_SAYING: &str =
    "select datum.id, datum.content from attached cross join datum on datum.id = attached.datum \
                            where attached.target = ? and attached.role = ? and datum.kind = ?";

const LAST: &str = "select * from recording order by id desc limit 1";

/// A capture is seldom larger than this many datums.
const LONG_RUN: i64 = 100_000;

const MARKS: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

const HELD_EMPTY: i64 = 0;
const TEXT: i64 = 1;
const WHOLE: i64 = 2;
const FRACTION: i64 = 3;
const TRUTH: i64 = 4;
const ERASED: i64 = 5;
const DROPPED: i64 = 6;

#[derive(Clone, Debug, PartialEq)]
pub enum OpenRefusal {
    /// A newer DNA wrote this store.
    Newer,
    /// A DNA from before the first release wrote this store.
    BeforeRelease,
    /// Some other file is there.
    NotAStore,
    /// This is a copy that was never opened, and these files of an earlier store are beside it.
    Leftovers(Vec<PathBuf>),
    /// Another process has the file open with another log.
    InUse,
    /// The log beside the store is not its own.
    OtherLog(PathBuf),
    Damaged(String),
    Trouble(String),
}

pub struct Sqlite {
    file: Connection,
    path: PathBuf,
    /// It had an earlier form until it was opened.
    pub is_raised: bool,
    /// For the thread of a service that writes. A program that opens a store for a moment leaves no log behind when it
    /// closes the store, so its file needs no note about it.
    folding: Option<Folding>,
    /// Whoever reads in this process goes through it.
    gate: Arc<Gate>,
    /// Whether a question that this one answers was broken off, because the first write waited for it.
    gave_way: Arc<AtomicBool>,
    /// So many datums are read one by one before a quicker way is looked for. It changes no answer, and a test makes it
    /// small, so that small stores take the quicker way too.
    pub few: usize,
    /// What something bears on, as it was read last.
    bearing: RefCell<Option<Arc<linking::Bearing>>>,
    /// The last recording of an older DNA, once it was looked up. It never changes while the store is open.
    last_before: Cell<Option<Option<Id>>>,
}

/// Opens a file that may be written. What SQLite flushes then is on the disk itself, and not only in the memory of the
/// drive. Only macOS tells the two apart, and [SQLite has to be told](https://www.sqlite.org/pragma.html#pragma_fullfsync).
///
/// Unless `may_make`, the file has to be there. A store can be moved at any moment, and a new file would take its place.
fn to_write(path: &Path, may_make: bool) -> Result<Connection, rusqlite::Error> {
    let mut flags = OpenFlags::default();
    flags.set(OpenFlags::SQLITE_OPEN_CREATE, may_make);
    let file = Connection::open_with_flags(path, flags)?;
    file.pragma_update(None, "fullfsync", "on")?;
    Ok(file)
}

/// Closing the last connection empties the log into the file and removes it. Nothing may do that to a store that is refused,
/// because the two may not belong together.
fn keep_log(file: &Connection, is_kept: bool) -> Result<(), rusqlite::Error> {
    file.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, is_kept)?;
    Ok(())
}

/// The form of the store at a place. `None` when there is none. It changes nothing in the store.
pub fn form_of(path: &Path) -> Result<Option<i64>, OpenRefusal> {
    if !path
        .try_exists()
        .map_err(|error| OpenRefusal::Trouble(error.to_string()))?
    {
        return Ok(None);
    }
    let form = || {
        let file = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        file.pragma_query_value(None, "user_version", |row| row.get(0))
    };
    match form().map_err(OpenRefusal::from) {
        Err(OpenRefusal::NotAStore) => Ok(None),
        form => form.map(Some),
    }
}

impl From<rusqlite::Error> for Refusal {
    fn from(error: rusqlite::Error) -> Self {
        if let rusqlite::Error::IntegralValueOutOfRange(_, number) = error {
            return Refusal::Damaged(format!("it names a datum by {number}, which is no identity"));
        }
        match error.sqlite_error_code() {
            Some(ErrorCode::DiskFull) => Refusal::Full,
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Refusal::Damaged(error.to_string()),
            _ => Refusal::Trouble(error.to_string()),
        }
    }
}

impl From<rusqlite::Error> for OpenRefusal {
    fn from(error: rusqlite::Error) -> Self {
        if error.sqlite_error_code() == Some(ErrorCode::NotADatabase) {
            return OpenRefusal::NotAStore;
        }
        Refusal::from(error).into()
    }
}

impl From<Refusal> for OpenRefusal {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::Damaged(why) => OpenRefusal::Damaged(why),
            other => OpenRefusal::Trouble(format!("{other:?}")),
        }
    }
}

impl Sqlite {
    pub fn open(path: &Path) -> Result<Self, OpenRefusal> {
        Self::open_as(path, FORM, true, &|| true, false)
    }

    /// Opens once more a store that this process has open, to read it.
    pub fn open_again(&self) -> Result<Self, OpenRefusal> {
        let mut store = Self::open_as(&self.path, FORM, false, &|| true, false)?;
        keep_log(&store.file, true)?;
        let (gate, gave_way) = (self.gate.clone(), store.gave_way.clone());
        // SQLite asks this between its own steps, so that a long question gives way at once.
        let gives_way = move || {
            let is_wanted = gate.is_wanted();
            gave_way.fetch_or(is_wanted, Ordering::SeqCst);
            is_wanted
        };
        store.file.progress_handler(LOOKS_AFTER, Some(gives_way))?;
        Ok(Sqlite {
            gate: self.gate.clone(),
            ..store
        })
    }

    /// Opens a store before any other process that asks the same. `is_alone` is asked once this process has its lock on
    /// the file, so one of two that open it at the same moment sees the other. With `is_doubtful`, the whole file is read,
    /// because its log may not belong to it.
    pub fn open_alone(path: &Path, is_alone: &dyn Fn() -> bool, is_doubtful: bool) -> Result<Self, OpenRefusal> {
        let opened = Self::open_as(path, FORM, false, is_alone, is_doubtful);
        let mut store = opened.map_err(|refusal| match refusal {
            OpenRefusal::Damaged(why) if is_doubtful => {
                let log = beside(path, "-wal");
                match mark_in(path) {
                    // The file can be read without it.
                    Some(_) => OpenRefusal::OtherLog(log),
                    None => OpenRefusal::Damaged(format!(
                        "{why}. Its log, {}, can be the one of another store. If it is, move it away and keep it",
                        log.display()
                    )),
                }
            }
            other => other,
        })?;
        // The log is put into the file only as a whole.
        store.file.pragma_update(None, "wal_autocheckpoint", 0)?;
        // When it ends, the files of another store can be at this place. SQLite would remove that log by its name.
        keep_log(&store.file, true)?;
        store.folding = Some(Folding::of(path)?);
        Ok(store)
    }

    /// Opens a store as a DNA does whose form is `newest`. A store of an earlier form is given that one.
    fn open_as(
        path: &Path,
        newest: i64,
        may_make: bool,
        is_alone: &dyn Fn() -> bool,
        is_doubtful: bool,
    ) -> Result<Self, OpenRefusal> {
        let is_new = std::fs::metadata(path).map_or(true, |file| file.len() == 0);
        // A copy that was not opened yet. It draws its own mark, however often the file was duplicated before (R716).
        let mut is_new_copy = false;
        if !is_new {
            let short = match whole(path) {
                Ok(unopened) => {
                    is_new_copy = unopened;
                    None
                }
                Err(short) => Some(short),
            };
            if is_new_copy {
                // SQLite would take the log of an earlier store for the log of this one.
                let left = logs(path);
                if !left.is_empty() {
                    return Err(OpenRefusal::Leftovers(left));
                }
            }
            // Look before opening to write, so a store of a later form is not touched.
            let mut file = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
            let form = |file: &Connection| file.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0));
            let form = match form(&file) {
                // A process that stopped while it made the store left a change half done. SQLite must undo it first.
                Err(error) if error.sqlite_error_code() == Some(ErrorCode::ReadOnly) => {
                    file = to_write(path, false)?;
                    keep_log(&file, true)?;
                    form(&file)?
                }
                form => form?,
            };
            // SQLite holds the files of many programs. One with no table yet is a store that was not finished.
            let tables = "select count(*), count(*) filter (where name = 'mark') from sqlite_schema";
            let (tables, marked): (i64, i64) = file.query_row(tables, [], |row| Ok((row.get(0)?, row.get(1)?)))?;
            if marked == 0 && (tables > 0 || form != 0) {
                return Err(OpenRefusal::NotAStore);
            }
            if form > newest {
                return Err(OpenRefusal::Newer);
            }
            if (1..EARLIEST_FORM).contains(&form) {
                return Err(OpenRefusal::BeforeRelease);
            }
            // A process that stopped while it folded the log into the file leaves the file short, and loses nothing.
            // SQLite reads both, so it can tell that from a file that was cut.
            if let Some(short) = short {
                let found: String = file.query_row("pragma quick_check(1)", [], |row| row.get(0))?;
                if found != "ok" {
                    return Err(short);
                }
            }
        }
        let file = to_write(path, may_make)?;
        keep_log(&file, true)?;
        file.busy_timeout(Duration::from_secs(5))?;
        file.set_prepared_statement_cache_capacity(64);
        rusqlite::vtab::array::load_module(&file)?;
        // The index `derivation` is for one role. Without this, SQLite compiles a prepared question again whenever it is
        // asked for another role, to see whether that index fits now. The question that needs the index writes the role out.
        file.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_QPSG, true)?;
        // A capture is confirmed only when it is safe on disk (D31).
        file.pragma_update(None, "synchronous", "full")?;
        if is_new_copy {
            // Into the file itself and with nothing beside it, so what is beside a copy without a mark is never its own.
            file.pragma_update(None, "journal_mode", "memory")?;
            file.execute_batch("begin immediate")?;
            file.execute("update mark set mark = ? where mark = ''", [new_mark(&file)?])?;
            file.execute_batch("commit")?;
        }
        file.pragma_update(None, "journal_mode", "wal")?;
        file.pragma_update(None, "secure_delete", "on")?;
        file.pragma_update(None, "temp_store", "memory")?;
        file.pragma_update(None, "cache_size", -262_144)?;
        file.execute_batch("begin immediate")?;
        if !is_alone() {
            return Err(OpenRefusal::InUse);
        }
        if is_doubtful {
            if !holds_all_of(&file, path) {
                return Err(OpenRefusal::OtherLog(beside(path, "-wal")));
            }
            let found: String = file.query_row("pragma integrity_check(1)", [], |row| row.get(0))?;
            if found != "ok" {
                return Err(OpenRefusal::Damaged(found));
            }
        }
        let form: i64 = file.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if form == 0 {
            file.execute_batch(TABLES)?;
            let first = params![new_mark(&file)?, stored(Id::FIRST_MINTED)];
            file.execute("insert into mark (mark, first) values (?, ?)", first)?;
        }
        if form < VIEWS_FORM && newest >= VIEWS_FORM {
            file.execute_batch(bringing::COLUMN)?;
            file.execute_batch(bringing::TABLES)?;
        }
        if form < SEEN_FORM && newest >= SEEN_FORM {
            file.execute_batch(raising::TABLES)?;
        }
        if form < FIELDS_FORM && newest >= FIELDS_FORM {
            file.execute_batch(fields::TABLE)?;
        }
        if form < newest {
            // A store of an earlier form lacks the words that came later, and has older names for the others. A word keeps its
            // identity, whatever its name.
            for (id, name) in v::ALL {
                file.execute(
                    "insert into datum values (?, ?, ?, x'') on conflict (id) do update set content = excluded.content",
                    params![stored(*id), TEXT, name],
                )?;
                // A word that is somebody's alias is found by its name of today.
                file.execute("update handle set text = ? where datum = ?", params![name, stored(*id)])?;
            }
        }
        file.execute_batch(folding::TABLE)?;
        file.execute_batch(&derivations_index())?;
        file.execute_batch(&linking::index())?;
        file.execute_batch(&newest::indexes())?;
        file.execute_batch(&names::indexes())?;
        file.execute_batch(&stating::indexes())?;
        // Since form 5. What an earlier form captured is prepared while the store is used.
        if words::is_set_up(&file)? {
            words::keep_to_the_rule(&file)?;
        } else {
            words::set_up(&file)?;
        }
        let store = Sqlite {
            file,
            path: path.to_owned(),
            is_raised: form > 0 && form < newest,
            folding: None,
            gate: Arc::default(),
            gave_way: Arc::default(),
            few: 1000,
            bearing: RefCell::default(),
            last_before: Cell::default(),
        };
        if form > 0 && form < SEEN_FORM && newest >= SEEN_FORM {
            store.raise_views()?;
        }
        if form > 0 && form < FIELDS_FORM && newest >= FIELDS_FORM {
            store.list_fields()?;
        }
        if form < newest {
            store.file.pragma_update(None, "user_version", newest)?;
        }
        store.file.execute_batch("commit")?;
        // Nothing can be done with a store whose marks cannot be read, so it is refused here.
        store.marks()?;
        keep_log(&store.file, false)?;
        Ok(store)
    }

    /// Runs a question against one unchanging state of the store, whatever is captured meanwhile. The first write of a service
    /// needs that nobody reads. A long question gives way to it, and is asked again from the beginning.
    pub fn at_one_moment<T>(&self, mut ask: impl FnMut(&Self) -> T) -> Result<T, Refusal> {
        loop {
            let _inside = self.gate.enter();
            self.gave_way.store(false, Ordering::SeqCst);
            let asked = self.file.execute_batch("begin").map(|()| ask(self));
            let ended = match self.file.is_autocommit() {
                true => Ok(()),
                false => self.file.execute_batch("rollback"),
            };
            // What was broken off can have left a part out of the answer, so nothing of it is told.
            if !self.gave_way.load(Ordering::SeqCst) {
                ended?;
                return Ok(asked?);
            }
        }
    }

    fn next(&self) -> Result<Id, Refusal> {
        let last = self.recordings(LAST, [])?;
        let Some((last, first)) = last.first() else {
            return Ok(Id::FIRST_MINTED);
        };
        // Nothing is written after a number that only damage can have given.
        self.run(*first, last.id).map(drop)?;
        Ok(last.id.later(1))
    }

    /// Runs one change to the file, all or none.
    fn change<T, E: From<Refusal>>(&self, change: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
        let run = |sql| self.file.execute_batch(sql).map_err(|error| E::from(error.into()));
        self.begins_log()?;
        run("begin immediate")?;
        let done = change().and_then(|done| {
            self.end_note()?;
            run("commit").map(|()| done)
        });
        if done.is_err() && !self.file.is_autocommit() {
            run("rollback")?;
        }
        if let Some(folding) = self.folding.as_ref().filter(|_| done.is_ok()) {
            // The change is kept, whatever becomes of this.
            let _ = self.fold_when_long(folding);
        }
        done
    }

    fn write(&self, written: &Written) -> Result<(), Refusal> {
        let Recording {
            id,
            at,
            by,
            from,
            why,
            view,
        } = &written.recording;
        let first = written.datums.first().map_or(*id, |datum| datum.id);
        let number = |id: &Option<Id>| id.map(stored);
        let mut keep = self.file.prepare_cached("insert into datum values (?, ?, ?, ?)")?;
        let mut attach = self
            .file
            .prepare_cached("insert or ignore into attached values (?, ?, ?, ?)")?;
        for datum in &written.datums {
            let mut fields = datum.all(v::FIELD);
            let field = match (fields.next(), fields.next()) {
                (None, _) => NO_FIELD,
                (Some(field), None) => stored(field),
                _ => SEVERAL_FIELDS,
            };
            for link in datum.links.iter().filter(|link| link.role != v::RECORDED) {
                attach.execute(params![stored(link.to), stored(link.role), field, stored(datum.id)])?;
            }
            // The recording is kept in its own table, and read back as the datum it is.
            if datum.id == *id {
                continue;
            }
            // Most are no membership.
            if datum.all(v::SET).next().is_some() {
                self.place(datum)?;
                let mut says = false;
                for member in datum.all(v::MEMBER) {
                    says |= self.says_something(member)?;
                }
                if datum.one(v::MEMBER).is_some() {
                    let known = "update newest set membership = ? where target = ?";
                    let new = "insert or replace into newest (membership, target) values (?, ?)";
                    let mut newest = self.file.prepare_cached(if says { new } else { known })?;
                    for set in datum.all(v::SET) {
                        newest.execute([stored(datum.id), stored(set)])?;
                    }
                }
            }
            let is_said = datum.all(v::FIELD).any(|field| field == v::TEXT) || field == SEVERAL_FIELDS;
            let links = packed::pack(&datum.links);
            let id = stored(datum.id);
            match datum.content() {
                None => keep.execute(params![id, HELD_EMPTY, None::<i64>, links])?,
                Some(Content::Text(text)) => {
                    self.index_text(id, text)?;
                    keep.execute(params![id, TEXT, text, links])?
                }
                Some(Content::Whole(number)) => keep.execute(params![id, WHOLE, number, links])?,
                Some(Content::Fraction(number)) => keep.execute(params![id, FRACTION, number.to_be_bytes(), links])?,
                Some(Content::Truth(truth)) => keep.execute(params![id, TRUTH, truth, links])?,
            };
            if is_said {
                for thing in datum.all(v::SUBJECT) {
                    self.may_be_threads(thing)?;
                }
            }
        }
        self.file
            .prepare_cached("insert into recording values (?, ?, ?, ?, ?, ?, ?)")?
            .execute(params![
                stored(*id),
                stored(first),
                at,
                stored(*by),
                number(from),
                number(why),
                number(view)
            ])?;
        self.bring(written)?;
        for datum in &written.datums {
            self.name_view(datum)?;
        }
        for alias in written.datums.iter().flat_map(|datum| datum.all(v::ALIAS)) {
            if let Some(Content::Text(text)) = self.find(alias)?.and_then(|datum| datum.content().cloned()) {
                let mut keep = self.file.prepare_cached("insert or ignore into handle values (?, ?)")?;
                keep.execute(params![text, stored(alias)])?;
            }
        }
        for datum in &written.datums {
            self.note_fields(datum)?;
        }
        Ok(())
    }

    /// Whether a fact about it has the field `text`, or several fields, of which one may be that.
    fn says_something(&self, id: Id) -> Result<bool, Refusal> {
        let facts = "select 1 from attached where target = ? and role = ? and field in (?, ?)";
        let mut find = self.file.prepare_cached(facts)?;
        Ok(find.exists([stored(id), stored(v::SUBJECT), stored(v::TEXT), SEVERAL_FIELDS])?)
    }

    /// Notes the sets that something is in, now that it says something. `newest` holds no other sets, so a list of
    /// threads does not have to walk past every set of a store. Whether one is a thread is for the question to say.
    fn may_be_threads(&self, member: Id) -> Result<(), Refusal> {
        let connecting = "select datum from attached where target = ? and role = ? order by datum desc";
        let mut memberships = self.file.prepare_cached(connecting)?;
        let memberships = memberships.query_map([stored(member), stored(v::MEMBER)], |row| number(row, 0))?;
        // Collected, because what follows writes to the store.
        for membership in memberships.collect::<Result<Vec<_>, _>>()? {
            let Some(membership) = self.find(membership)? else {
                continue;
            };
            for set in membership.all(v::SET) {
                self.may_be_thread(set)?;
            }
        }
        Ok(())
    }

    fn may_be_thread(&self, set: Id) -> Result<(), Refusal> {
        let mut known = self.file.prepare_cached("select 1 from newest where target = ?")?;
        if known.exists([stored(set)])? {
            return Ok(());
        }
        let connecting = "select datum from attached where target = ? and role = ? order by datum desc";
        let mut find = self.file.prepare_cached(connecting)?;
        // Read one by one: a set can have millions of members, and mostly the first will do.
        for id in find.query_map([stored(set), stored(v::SET)], |row| number(row, 0))? {
            let id = id?;
            if self.find(id)?.is_some_and(|one| one.one(v::MEMBER).is_some()) {
                let mut keep = self.file.prepare_cached("insert into newest values (?, ?)")?;
                keep.execute([stored(set), stored(id)])?;
                break;
            }
        }
        Ok(())
    }

    /// Removes content. `secure_delete` writes zeros over it, and `finish_erasing` clears the log.
    fn empty(&self, ids: &[Id], left: i64) -> Result<(), Refusal> {
        self.taking_out(ids, |gone| self.empty_each(ids, left, gone))
    }

    fn empty_each(&self, ids: &[Id], left: i64, gone: &mut BTreeSet<String>) -> Result<(), Refusal> {
        for one in ids {
            let id = stored(*one);
            let text: Option<String> = self
                .file
                .query_row(
                    "select content from datum where id = ? and kind = ?",
                    params![id, TEXT],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(text) = text {
                self.unindex_text(id, &text, gone)?;
                self.file
                    .execute("delete from handle where text = ? and datum = ?", params![text, id])?;
                self.file
                    .execute("delete from view_name where text = ? and view = ?", params![text, id])?;
            }
            if let Some(was) = self.find(*one)? {
                self.unplace(&was)?;
                if left == ERASED {
                    self.unlink(&was)?;
                }
            }
            self.file.execute(
                "update datum set kind = ?, content = null where id = ?",
                params![left, id],
            )?;
            self.file.execute("insert or ignore into erasing values (?)", [id])?;
            if left == DROPPED {
                self.note_dropped(id)?;
            }
            if let Some(datum) = self.find(*one)? {
                self.place(&datum)?;
            }
        }
        Ok(())
    }

    fn recordings(&self, sql: &str, values: impl rusqlite::Params) -> Result<Vec<(Recording, Id)>, Refusal> {
        let mut find = self.file.prepare_cached(sql)?;
        let found = find.query_map(values, |row| {
            let (from, why, view) = (number_if_any(row, 4)?, number_if_any(row, 5)?, number_if_any(row, 6)?);
            let recording = Recording {
                id: number(row, 0)?,
                at: row.get(2)?,
                by: number(row, 3)?,
                from,
                why,
                view,
            };
            Ok((recording, number(row, 1)?))
        })?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    /// The datums that a recording names, from the first one up to itself. Whoever goes through them gets them here, because
    /// damage can make them more than fit in memory. A question that only wants the recording does not pay for it.
    fn run(&self, first: Id, id: Id) -> Result<impl Iterator<Item = Id>, Refusal> {
        let long = stored(id).saturating_sub(stored(first));
        if long > LONG_RUN {
            // None of these takes longer when the run is longer. Every datum takes some bytes, so the file bounds it too.
            let mut is_whole = self.file.prepare_cached(
                "select exists (select 1 from datum where id = ?2 - 1)
                 and not exists (select 1 from recording where id >= ?1 and id < ?2)
                 and ?2 - ?1 < (select page_count * page_size from pragma_page_count, pragma_page_size)",
            )?;
            if !is_whole.query_row([stored(first), stored(id)], |row| row.get(0))? {
                let why = format!("the recording {id} names {long} datums, and they are not all its own");
                return Err(Refusal::Damaged(why));
            }
        }
        Ok(first.until(id))
    }

    fn is_point(&self, point: Id) -> Result<(), Refusal> {
        let given = point == BEGINNING || self.recording(point)?.is_some_and(|recording| recording.id == point);
        given.then_some(()).ok_or(Refusal::NotHeld(point))
    }

    fn whole_changes(&self, found: Vec<(Recording, Id)>) -> Result<Vec<Change>, Refusal> {
        let mut changes = Vec::with_capacity(found.len());
        for (recording, first) in found {
            let mut datums = vec![];
            for id in self.run(first, recording.id)? {
                datums.extend(self.find(id)?);
            }
            changes.push(Change::new(recording, datums));
        }
        Ok(changes)
    }

    /// Notes where a new membership puts its members.
    fn place(&self, membership: &Datum) -> Result<(), Refusal> {
        let mut keep = self
            .file
            .prepare_cached("insert or ignore into place values (?, ?, ?, ?)")?;
        for set in membership.all(v::SET) {
            keep.execute(place_key(set, &Place::of(membership)))?;
        }
        Ok(())
    }

    /// Forgets that place. It is named whole, because a set can have a million others.
    fn unplace(&self, membership: &Datum) -> Result<(), Refusal> {
        let mut forget = self
            .file
            .prepare_cached("delete from place where target = ? and unplaced = ? and position = ? and datum = ?")?;
        for set in membership.all(v::SET) {
            forget.execute(place_key(set, &Place::of(membership)))?;
        }
        Ok(())
    }

    /// The shortest of some lists. Each is counted only a little further than the shortest one is long.
    fn fewest<'e>(&self, entries: &'e [Entries]) -> Result<Option<&'e Entries>, Refusal> {
        if entries.len() < 2 {
            return Ok(entries.first());
        }
        let mut most = 100;
        loop {
            for one in entries {
                let (sql, mut values) = one.select("1");
                values.push(most);
                let mut count = self
                    .file
                    .prepare_cached(&format!("select count(*) from ({sql} limit ?)"))?;
                let count: i64 = count.query_row(params_from_iter(values), |row| row.get(0))?;
                if count < most {
                    return Ok(Some(one));
                }
            }
            most *= 10;
        }
    }

    fn capture_each(&self, captures: &[Capture], now: i64) -> Result<Vec<Result<Written, CaptureRefusal>>, Refusal> {
        self.change(|| {
            let mut results = Vec::with_capacity(captures.len());
            for capture in captures {
                let written = prepare(self, self.next()?, now, capture);
                if let Ok(written) = &written {
                    self.write(written)?;
                }
                results.push(written);
            }
            Ok(results)
        })
    }
}

fn place_key(set: Id, place: &Place) -> (i64, bool, f64, i64) {
    let position = place.position;
    (
        stored(set),
        position.is_none(),
        position.unwrap_or(0.0),
        stored(place.membership),
    )
}

/// The entries of `attached` for one datum: all of them, or those in one role, or those in one role and one field.
struct Entries {
    to: Id,
    role: Option<Id>,
    field: Option<Id>,
}

impl Entries {
    /// The columns are named one after another as the index has them, so only the entries wanted are read.
    fn select(&self, what: &str) -> (String, Vec<i64>) {
        let mut sql = format!("select {what} from attached where target = ?");
        let mut values = vec![stored(self.to)];
        if let Some(role) = self.role {
            sql += " and role = ?";
            values.push(stored(role));
            if let Some(field) = self.field {
                sql += " and field in (?, ?)";
                values.extend([stored(field), SEVERAL_FIELDS]);
            }
        }
        (sql, values)
    }
}

fn number(row: &Row<'_>, at: usize) -> rusqlite::Result<Id> {
    let number = row.get(at)?;
    restored(number).ok_or(rusqlite::Error::IntegralValueOutOfRange(at, number))
}

fn number_if_any(row: &Row<'_>, at: usize) -> rusqlite::Result<Option<Id>> {
    let is_none = row.get_ref(at)? == ValueRef::Null;
    (!is_none).then(|| number(row, at)).transpose()
}

/// A file that lost its end is found here, before anything is captured into it (R9).
///
/// It reads through SQLite, which looks at the file alone and not at its log. It must not open the file by itself. A
/// process loses all its locks on a file when it closes that file anywhere, also those of the connections it already
/// has. Another program could then delete the log while DNA still writes to it, and lose captures that were confirmed.
///
/// Returns whether it is a copy that was never opened.
fn whole(path: &Path) -> Result<bool, OpenRefusal> {
    let file = without_log(path)?;
    file.query_row("select count(*) from sqlite_schema", [], |_| Ok(()))?;
    // Other files have no such table. Whether they are stores is found out later.
    let unopened = file.query_row("select exists (select 1 from mark where mark = '')", [], |row| {
        row.get(0)
    });
    Ok(unopened.unwrap_or(false))
}

/// The mark that the file of a store holds itself, without its log. `None` when it is still in the log, so the store is
/// no copy. Nothing may have the store open here, for the same reason as in `whole`.
pub fn mark_in(path: &Path) -> Option<String> {
    let file = without_log(path).ok()?;
    let last = "select mark from mark order by rowid desc limit 1";
    file.query_row(last, [], |row| row.get(0)).ok()
}

/// Whether a store that is read with the log beside it still has every mark and every recording that its file has alone.
/// DNA takes none of them away, so a log without them is not that of this store.
fn holds_all_of(store: &Connection, path: &Path) -> bool {
    let holds = |all: &str, one: &str| {
        let file = without_log(path)?;
        let mut all = file.prepare(all)?;
        let mut one = store.prepare(one)?;
        let mut rows = all.query([])?;
        while let Some(row) = rows.next()? {
            if !one.exists((
                row.get::<_, Value>(0)?,
                row.get::<_, Value>(1)?,
                row.get::<_, Value>(2)?,
            ))? {
                return Ok(false);
            }
        }
        Ok::<_, rusqlite::Error>(true)
    };
    let marks = holds(
        "select mark, first, 0 from mark",
        "select 1 from mark where mark = ? and first = ? and 0 = ?",
    );
    let recordings = holds(
        "select id, first, at from recording",
        "select 1 from recording where id = ? and first = ? and at = ?",
    );
    // A process that stopped while it folded the log leaves a file that cannot be read alone.
    marks.unwrap_or(true) && recordings.unwrap_or(true)
}

/// The logs beside a store that hold something.
pub fn logs(path: &Path) -> Vec<PathBuf> {
    let all = ["-wal", "-journal"].map(|ending| beside(path, ending));
    let holds = |file: &PathBuf| std::fs::metadata(file).is_ok_and(|file| file.len() > 0);
    all.into_iter().filter(holds).collect()
}

/// Opens the file alone, whatever is beside it.
fn without_log(path: &Path) -> rusqlite::Result<Connection> {
    let mut name = String::from("file:");
    for byte in path.as_os_str().as_encoded_bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'.' | b'-' | b'_' => name.push(*byte as char),
            _ => name += &format!("%{byte:02x}"),
        }
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI;
    Connection::open_with_flags(name + "?immutable=1", flags)
}

fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(ending);
    name.into()
}

/// 40 random bits, in letters and digits that are not mistaken for each other.
fn new_mark(file: &Connection) -> rusqlite::Result<String> {
    let random: Vec<u8> = file.query_row("select randomblob(8)", [], |row| row.get(0))?;
    Ok(random
        .iter()
        .map(|byte| MARKS[usize::from(byte % 32)] as char)
        .collect())
}

/// Reads the whole file once, so that the system holds it in memory. A question that goes to a disk for each of thousands
/// of datums takes most of a second, and reading 10 million datums in order takes less than that.
pub fn read_ahead(path: &Path) -> std::io::Result<()> {
    let mut file = File::open(path)?;
    let mut part = vec![0; 1 << 20];
    while file.read(&mut part)? > 0 {}
    // It stays open for as long as the process runs, because closing it would drop the locks of the store (see `whole`).
    std::mem::forget(file);
    Ok(())
}

impl Network for Sqlite {
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal> {
        let mut find = self
            .file
            .prepare_cached("select kind, content, links from datum where id = ?")?;
        let found = find
            .query_row([stored(id)], |row| {
                let body = match row.get(0)? {
                    TEXT => Body::Held(Some(Content::Text(row.get(1)?))),
                    WHOLE => Body::Held(Some(Content::Whole(row.get(1)?))),
                    FRACTION => Body::Held(Some(Content::Fraction(f64::from_be_bytes(row.get(1)?)))),
                    TRUTH => Body::Held(Some(Content::Truth(row.get(1)?))),
                    ERASED => Body::Erased,
                    DROPPED => Body::Dropped,
                    _ => Body::Held(None),
                };
                Ok((body, row.get::<_, Vec<u8>>(2)?))
            })
            .optional()?;
        if let Some((mut body, links)) = found {
            // A word of the starting vocabulary says what this DNA calls it. A store keeps the name it was made with,
            // which a later DNA may have changed (D144).
            if let (true, Body::Held(Some(Content::Text(name)))) = (id.is_vocabulary(), &mut body) {
                *name = v::named_as(id).into();
            }
            let links = packed::unpack(&links).ok_or_else(|| Refusal::Damaged(format!("datum {id} cannot be read")))?;
            return Ok(Some(Datum { id, body, links }));
        }
        let own = self.recordings("select * from recording where id = ?", [stored(id)])?;
        let own = own.first().map(|(recording, first)| {
            let run = self.run(*first, id)?;
            Ok::<_, Refusal>(as_datum(recording, run))
        });
        own.transpose()
    }

    fn fields_about(&self, thing: Id) -> Result<Vec<Id>, Refusal> {
        let about = [stored(thing), stored(v::SUBJECT)];
        // The index has them, so the datums need not be read.
        let mut find = self.file.prepare_cached(&format!(
            "select distinct field from attached
             where target = ? and role = ? and field not in ({NO_FIELD}, {SEVERAL_FIELDS})"
        ))?;
        let mut fields = find
            .query_map(about, |row| number(row, 0))?
            .collect::<Result<Vec<Id>, _>>()?;
        let mut find = self.file.prepare_cached(&format!(
            "select datum from attached where target = ? and role = ? and field = {SEVERAL_FIELDS}"
        ))?;
        for id in find.query_map(about, |row| number(row, 0))? {
            fields.extend(self.find(id?)?.and_then(|datum| datum.one(v::FIELD)));
        }
        fields.sort_unstable();
        fields.dedup();
        Ok(fields)
    }

    fn attached(&self, to: Id, role: Option<Id>) -> Result<Vec<(Id, Id)>, Refusal> {
        let mut found: Vec<(Id, Id)> = vec![];
        if let Some(role) = role {
            let mut find = self
                .file
                .prepare_cached("select datum from attached where target = ? and role = ?")?;
            for id in find.query_map([stored(to), stored(role)], |row| number(row, 0))? {
                found.push((role, id?));
            }
        } else {
            let mut find = self
                .file
                .prepare_cached("select role, datum from attached where target = ?")?;
            for link in find.query_map([stored(to)], |row| Ok((number(row, 0)?, number(row, 1)?)))? {
                found.push(link?);
            }
        }
        if role.is_none_or(|role| role == v::RECORDED) {
            found.extend(
                self.recording(to)?
                    .filter(|recording| recording.id != to)
                    .map(|recording| (v::RECORDED, recording.id)),
            );
        }
        found.sort_unstable_by_key(|(role, id)| (*id, *role));
        Ok(found)
    }

    fn go_through_views(&self, is_enough: &mut dyn FnMut(Id) -> Result<bool, Refusal>) -> Result<(), Refusal> {
        let mut find = self
            .file
            .prepare_cached("select datum from attached where target = ? and role = ?")?;
        // Read one by one, because mostly the first two will do.
        for entry in find.query_map([stored(v::VIEW), stored(v::TYPE)], |row| number(row, 0))? {
            let view = self.find(entry?)?.and_then(|datum| datum.one(v::TYPED));
            if view.map(&mut *is_enough).transpose()? == Some(true) {
                break;
            }
        }
        Ok(())
    }

    fn view_called(&self, text: &str) -> Result<Option<Id>, Refusal> {
        let mut find = self
            .file
            .prepare_cached("select view from view_name where text = ? order by entry limit 1")?;
        Ok(find.query_row([text], |row| number(row, 0)).optional()?)
    }

    /// Goes from one role to the next in the index, so a datum that millions connect takes no longer.
    fn roles(&self, to: Id) -> Result<Vec<Id>, Refusal> {
        let mut next = self
            .file
            .prepare_cached("select role from attached where target = ? and role > ? order by role limit 1")?;
        let mut roles: Vec<Id> = vec![];
        loop {
            let after = roles.last().map_or(i64::MIN, |role| stored(*role));
            match next.query_row([stored(to), after], |row| number(row, 0)).optional()? {
                Some(role) => roles.push(role),
                None => break,
            }
        }
        roles.sort_unstable();
        Ok(roles)
    }

    /// The entries for one datum lie in runs by role and field, each run by datum. So a part of the whole is found
    /// among the first few of each run, however long the runs are.
    fn together_part(
        &self,
        named: &[(Option<Id>, Id)],
        after: Option<Id>,
        way: Toward,
        most: usize,
        which: Option<Which>,
    ) -> Result<Vec<Id>, Refusal> {
        let [(role, to)] = named else {
            let mut found = self.together(named)?;
            return way.part(std::mem::take(&mut found), after, most, Id::cmp);
        };
        let passed_over = match (role, which) {
            (Some(role), Some(which)) => self.passed_over(*to, *role, which)?,
            _ => None,
        };
        let skips = |field: i64| passed_over.as_ref().is_some_and(|over| over.entries.has(field));
        let mut found = passed_over.as_ref().map_or(vec![], |over| over.but.clone());
        if role.is_none_or(|role| role == v::RECORDED) {
            let by = self.recording(*to)?.filter(|recording| recording.id != *to);
            found.extend(by.map(|recording| recording.id));
        }
        let (sql, from) = match way {
            Toward::End => ("datum > ? order by datum", after.map_or(0, stored)),
            Toward::Start => ("datum < ? order by datum desc", after.map_or(i64::MAX, stored)),
        };
        let sql = format!("select datum from attached where target = ? and role = ? and field = ? and {sql} limit ?");
        let mut find = self.file.prepare_cached(&sql)?;
        // Two questions, because SQLite goes through the whole run when both columns are compared as one.
        let mut next_field = self.file.prepare_cached(
            "select role, field from attached where target = ? and role = ? and field >= ? order by field limit 1",
        )?;
        let mut next_role = self.file.prepare_cached(
            "select role, field from attached where target = ? and role > ? order by role, field limit 1",
        )?;
        let limit = i64::try_from(most).unwrap_or(i64::MAX);
        let to = stored(*to);
        let at = |row: &Row<'_>| Ok((row.get(0)?, row.get(1)?));
        // The role, and the lowest field that was not looked at yet.
        let mut run: (i64, i64) = (role.map_or(i64::MIN, stored), i64::MIN);
        loop {
            let mut found_run = next_field.query_row([to, run.0, run.1], at).optional()?;
            if found_run.is_none() && role.is_none() {
                found_run = next_role.query_row([to, run.0], at).optional()?;
            }
            let Some((role, field)) = found_run else { break };
            if !skips(field) {
                for id in find.query_map([to, role, field, from, limit], |row| number(row, 0))? {
                    found.push(id?);
                }
            }
            let past = || Refusal::Damaged(format!("it names a field by {field}, which is no identity"));
            run = (role, field.checked_add(1).ok_or_else(past)?);
        }
        found.sort_unstable();
        found.dedup();
        way.part(found, after, most, Id::cmp)
    }

    fn stating(&self, field: Id, is: &Is, before: Id, most: usize) -> Result<Vec<Proposed>, Refusal> {
        self.find_stating(field, is, before, most)
    }

    fn aliases_among(&self, datums: &[Proposed]) -> Result<HashSet<Id>, Refusal> {
        self.find_aliases_among(datums)
    }

    fn telling(&self, datums: &[Proposed]) -> Result<Vec<Telling>, Refusal> {
        self.tell_of(datums)
    }

    fn derivations(&self, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        // The role is written out, because SQLite uses such an index only when it can tell that it fits.
        let role = stored(v::DERIVED_FROM);
        let (part, from) = match way {
            Toward::End => ("datum > ? order by datum", after.map_or(0, stored)),
            Toward::Start => ("datum < ? order by datum desc", after.map_or(i64::MAX, stored)),
        };
        let mut find = self.file.prepare_cached(&format!(
            "select distinct datum from attached where role = {role} and {part} limit ?"
        ))?;
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let found = find.query_map([from, most], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    fn removals(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        self.find_removals(before, most)
    }

    fn sets(&self) -> Result<Vec<Id>, Refusal> {
        // Goes from one set to the next, and never through the memberships of one, of which there can be a million.
        let mut find = self.file.prepare_cached(
            "with recursive one(target) as (
                 select min(target) from place
                 union all
                 select (select min(target) from place where target > one.target) from one where one.target is not null
             ) select target from one where target is not null",
        )?;
        let found = find.query_map([], |row| number(row, 0))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    fn newest_memberships(&self, after: Option<(Id, Id)>, most: usize) -> Result<Vec<(Id, Id)>, Refusal> {
        let mut find = self.file.prepare_cached(
            // The first condition is for the index. The sets of one membership go by identity, and `stored` turns words round.
            // `abs` would fail on the lowest number there is, which a damaged store can hold.
            "select membership, target from newest
             where membership <= ?1 and (membership, target > 0, iif(target > 0, target, -target)) < (?1, ?2 > 0, iif(?2 > 0, ?2, -?2))
             order by membership desc, target > 0 desc, iif(target > 0, target, -target) desc limit ?3",
        )?;
        let after = after.map_or((i64::MAX, 0), |(membership, set)| (stored(membership), stored(set)));
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let found = find.query_map([after.0, after.1, most], |row| Ok((number(row, 0)?, number(row, 1)?)))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    fn placed(&self, set: Id, after: Option<Place>, way: Toward, most: usize) -> Result<Vec<Place>, Refusal> {
        let (compare, order) = match way {
            Toward::End => (">", ""),
            Toward::Start => ("<", " desc"),
        };
        let from = match (after, way) {
            (Some(Place { position, membership }), _) => (
                i64::from(position.is_none()),
                position.unwrap_or(0.0),
                stored(membership),
            ),
            (None, Toward::End) => (-1, 0.0, 0),
            (None, Toward::Start) => (2, 0.0, 0),
        };
        let sql = format!(
            "select unplaced, position, datum from place where target = ? and (unplaced, position, datum) {compare} (?, ?, ?)
             order by unplaced{order}, position{order}, datum{order} limit ?"
        );
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        let mut find = self.file.prepare_cached(&sql)?;
        let found = find.query_map(params![stored(set), from.0, from.1, from.2, most], |row| {
            let position = (!row.get::<_, bool>(0)?).then(|| row.get(1)).transpose()?;
            Ok(Place {
                position,
                membership: number(row, 2)?,
            })
        })?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    fn together(&self, named: &[(Option<Id>, Id)]) -> Result<Vec<Id>, Refusal> {
        let field = named
            .iter()
            .find(|(role, _)| *role == Some(v::FIELD))
            .map(|(_, to)| *to);
        let entries: Vec<Entries> = named
            .iter()
            .map(|(role, to)| Entries {
                to: *to,
                role: *role,
                field: field.filter(|_| *role != Some(v::FIELD) && *role != Some(v::RECORDED)),
            })
            .collect();
        let narrow = |entries: &&Entries| entries.role.is_some() && entries.field.is_some();
        let first = match entries.iter().find(narrow) {
            Some(first) if entries.len() == 2 => first,
            _ => match self.fewest(&entries)? {
                Some(first) => first,
                None => return Ok(vec![]),
            },
        };
        // Each with whether the index already shows that it connects them all.
        let mut found: Vec<(Id, bool)> = if narrow(&first) {
            let (sql, values) = first.select(&format!("datum, field <> {SEVERAL_FIELDS}"));
            let mut find = self.file.prepare_cached(&sql)?;
            let found = find.query_map(params_from_iter(values), |row| {
                Ok((number(row, 0)?, row.get::<_, bool>(1)? && named.len() == 2))
            })?;
            found.collect::<Result<_, _>>()?
        } else {
            let found = self.attached(first.to, first.role)?;
            found.into_iter().map(|(_, id)| (id, named.len() == 1)).collect()
        };
        found.sort_unstable();
        found.dedup();
        let mut fitting = Vec::with_capacity(found.len());
        for (id, shown) in found {
            let fits = |datum: Datum| named.iter().all(|(role, to)| datum.connects(*role, *to));
            if shown || self.find(id)?.is_some_and(fits) {
                fitting.push(id);
            }
        }
        Ok(fitting)
    }

    fn recording(&self, id: Id) -> Result<Option<Recording>, Refusal> {
        if id.is_vocabulary() {
            return Ok(None);
        }
        let found = self.recordings(
            "select * from recording where id >= ? order by id limit 1",
            [stored(id)],
        )?;
        Ok(found.into_iter().next().map(|(recording, _)| recording))
    }

    fn recordings_by(&self, by: &[Id], before: Option<Id>, most: usize) -> Result<Vec<(Recording, Id)>, Refusal> {
        let before = before.map_or(i64::MAX, stored);
        let limit = i64::try_from(most).unwrap_or(i64::MAX);
        let mut found = vec![];
        for by in by.iter().collect::<BTreeSet<_>>() {
            found.extend(self.recordings(
                "select * from recording where by = ? and id < ? order by id desc limit ?",
                [stored(*by), before, limit],
            )?);
        }
        found.sort_unstable_by_key(|(recording, _)| std::cmp::Reverse(recording.id));
        found.truncate(most);
        Ok(found)
    }

    fn last(&self) -> Result<Option<Recording>, Refusal> {
        let found = self.recordings(LAST, [])?;
        Ok(found.into_iter().next().map(|(recording, _)| recording))
    }

    fn last_until(&self, at: i64) -> Result<Option<Recording>, Refusal> {
        let found = self.recordings("select * from recording where at <= ? order by at desc limit 1", [at])?;
        Ok(found.into_iter().next().map(|(recording, _)| recording))
    }

    /// `cross join` keeps the order: the facts of the field first, each then read by its identity. Without it, SQLite can
    /// read every datum of the store for the text.
    fn saying(&self, field: Id, text: &str) -> Result<Vec<Id>, Refusal> {
        if field == v::NAME {
            return self.find_named(text, false);
        }
        let mut find = self.file.prepare_cached(SAYING)?;
        let found = find
            .query_map(params![stored(field), stored(v::FIELD), TEXT, text], |row| {
                number(row, 0)
            })?
            .collect::<Result<_, _>>()?;
        Ok(found)
    }

    fn aliases_in_any_case(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        self.find_called(text)
    }

    fn saying_in_any_case(&self, field: Id, text: &str) -> Result<Vec<Id>, Refusal> {
        if field == v::NAME {
            return self.find_named(text, true);
        }
        let asked = caseless(text);
        let mut find = self.file.prepare_cached(EVERY_SAYING)?;
        let mut rows = find.query(params![stored(field), stored(v::FIELD), TEXT])?;
        let mut found = vec![];
        while let Some(row) = rows.next()? {
            if caseless(&row.get::<_, String>(1)?) == asked {
                found.push(number(row, 0)?);
            }
        }
        Ok(found)
    }

    fn all_aliases(&self) -> Result<Vec<Id>, Refusal> {
        // What says its time is in the table too, and is left out when nothing connects it as an alias.
        let mut find = self
            .file
            .prepare_cached("select distinct datum from handle order by datum")?;
        let found = find.query_map([], |row| number(row, 0))?.collect::<Result<_, _>>()?;
        Ok(found)
    }

    fn aliases(&self, text: &str) -> Result<Vec<Id>, Refusal> {
        let mut find = self
            .file
            .prepare_cached("select datum from handle where text = ? order by datum")?;
        let found = find
            .query_map([text], |row| number(row, 0))?
            .collect::<Result<_, _>>()?;
        Ok(found)
    }

    fn holding(&self, words: &Words, after: Option<Id>, way: Toward, most: usize) -> Result<Vec<Proposed>, Refusal> {
        self.find_holding(words, after, way, most)
    }

    fn amounting(&self, number: &Content, before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        self.find_amounting(number, before, most)
    }

    fn linking(&self, to: Id, role: Id, most: usize, which: Option<Which>) -> Result<(Vec<Linking>, bool), Refusal> {
        self.find_linking(to, role, most, which)
    }

    fn newest_for_themselves(&self, from: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        self.find_newest(from, way, most)
    }

    fn recorded_by(&self, by: &[Id], before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        self.find_recorded_by(by, before, most)
    }

    fn fields(&self) -> Result<Vec<Id>, Refusal> {
        self.find_fields()
    }

    fn newest_apart(&self, from: Id, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        self.find_newest_apart(from, way, most)
    }

    fn last_before_views(&self) -> Result<Option<Id>, Refusal> {
        self.find_last_before()
    }

    fn included_before(&self, view: Id, at: Id) -> Result<Vec<Id>, Refusal> {
        self.find_included_before(view, at)
    }

    fn without_effect(&self, view: Id) -> Result<Vec<Id>, Refusal> {
        self.find_without_effect(view)
    }

    fn entries_of(&self, recording: &Recording) -> Result<Option<EntriesOf>, Refusal> {
        if let Some(view) = recording.view {
            return Ok(Some(EntriesOf::View(view)));
        }
        if self.find_last_before()?.is_none_or(|last| last < recording.id) {
            return Ok(None);
        }
        Ok(Some(match self.is_old_erasure(recording)? {
            true => EntriesOf::View(v::ERASURES),
            false => EntriesOf::Author(recording.by),
        }))
    }

    fn sources(
        &self,
        of: EntriesOf,
        thing: Id,
        for_history: bool,
        before: Id,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        self.find_sources(of, thing, for_history, before, most)
    }

    fn brought_into(&self, thing: Id, most: usize) -> Result<Vec<EntriesOf>, Refusal> {
        self.find_brought_into(thing, most)
    }

    fn newest_in(
        &self,
        of: EntriesOf,
        for_history: bool,
        from: Id,
        way: Toward,
        most: usize,
    ) -> Result<Vec<Id>, Refusal> {
        self.find_newest_in(of, for_history, from, way, most)
    }

    fn ever_on(&self, list: Id) -> Result<Vec<(Id, Id)>, Refusal> {
        self.find_ever_on(list)
    }

    fn which_stand_alone(&self, ids: &BTreeSet<Id>) -> Result<HashSet<Id>, Refusal> {
        self.find_which_stand_alone(ids)
    }

    fn dropped(&self, after: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        self.find_dropped(after, most)
    }
}

impl Store for Sqlite {
    fn at_one_state(&self, ask: &mut dyn FnMut()) -> Result<(), Refusal> {
        // It ends when this is dropped, also after a panic, so the thread that writes can begin a change.
        let _same = self.file.unchecked_transaction()?;
        ask();
        Ok(())
    }

    fn marks(&self) -> Result<Vec<(Id, String)>, Refusal> {
        let mut find = self
            .file
            .prepare_cached("select first, mark from mark order by first")?;
        let found = find.query_map([], |row| Ok((number(row, 0)?, row.get(1)?)))?;
        Ok(found.collect::<Result<_, _>>()?)
    }

    fn capture_all(&mut self, captures: &[Capture], now: i64) -> Vec<Result<Written, CaptureRefusal>> {
        match self.capture_each(captures, now) {
            Ok(results) => results,
            // Nothing was kept, not even a capture that was fine by itself.
            Err(refusal) => captures.iter().map(|_| Err(refusal.clone().into())).collect(),
        }
    }

    fn changes(&self, after: Id, most: usize) -> Result<Vec<Change>, Refusal> {
        self.is_point(after)?;
        self.changes_between(after, Id::AFTER_ALL, Toward::End, most)
    }

    fn changes_before(&self, before: Option<Id>, most: usize) -> Result<Vec<Change>, Refusal> {
        before.map(|before| self.is_point(before)).transpose()?;
        self.changes_between(BEGINNING, before.unwrap_or(Id::AFTER_ALL), Toward::Start, most)
    }

    fn changes_between(&self, after: Id, before: Id, way: Toward, most: usize) -> Result<Vec<Change>, Refusal> {
        // Going up, damage that gave a recording the largest number is met, and told.
        let sql = match way {
            Toward::End if before == Id::AFTER_ALL => {
                "select * from recording where id > ? and id <= ? order by id limit ?"
            }
            Toward::End => "select * from recording where id > ? and id < ? order by id limit ?",
            Toward::Start => "select * from recording where id > ? and id < ? order by id desc limit ?",
        };
        let most = i64::try_from(most).unwrap_or(i64::MAX);
        self.whole_changes(self.recordings(sql, [stored(after), stored(before), most])?)
    }

    fn erase(&mut self, request: &Request, now: i64) -> Result<Erased, EraseRefusal> {
        let mut erased = self.change(|| {
            let (erased, written) = plan_erasure(self, self.next()?, now, request)?;
            self.empty(&erased.to_empty(), ERASED)?;
            written.iter().try_for_each(|written| self.write(written))?;
            Ok::<_, EraseRefusal>(erased)
        })?;
        // The erasure is accepted. A failure to finish it now leaves it pending, and is not a refusal.
        let _ = self.finish_erasing();
        for id in erased.erased.iter().chain(&erased.already_erased) {
            erased.pending |= self.erasure(*id)? == Some(Erasure::Pending);
        }
        Ok(erased)
    }

    fn erasure(&self, id: Id) -> Result<Option<Erasure>, Refusal> {
        if !self.find(id)?.is_some_and(|datum| datum.is_erased()) {
            return Ok(None);
        }
        let mut find = self.file.prepare_cached("select 1 from erasing where datum = ?")?;
        Ok(Some(if find.exists([stored(id)])? {
            Erasure::Pending
        } else {
            Erasure::Finished
        }))
    }

    fn finish_erasing(&mut self) -> Result<bool, Refusal> {
        let pending = "select exists (select 1 from erasing)";
        if !self.file.query_row(pending, [], |row| row.get::<_, bool>(0))? {
            return Ok(false);
        }
        // The log still holds the content until it is emptied.
        let is_empty = self.fold(Instant::now() + PATIENCE)?;
        if is_empty {
            self.change(|| Ok::<_, Refusal>(self.file.execute("delete from erasing", [])?))?;
        }
        Ok(!is_empty)
    }

    fn prepare_words(&mut self, most: usize) -> Result<bool, Refusal> {
        self.prepare_some(most)
    }

    fn check(&self) -> Result<Checked, Refusal> {
        self.check_all()
    }

    fn drop_replaced(&mut self, view: Option<Id>, by: Id, now: i64) -> Result<Dropped, DropRefusal> {
        let dropped = self.change(|| {
            let (dropped, written) = plan_drop(self, self.next()?, now, view, by)?;
            self.empty(&dropped.dropped, DROPPED)?;
            written.iter().try_for_each(|written| self.write(written))?;
            Ok::<_, DropRefusal>(dropped)
        })?;
        let _ = self.finish_erasing();
        Ok(dropped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ask::{
            search::{Search, LOOKED_AT},
            Reader, Settings, Toward, Words,
        },
        capture::{NewDatum, NewView, Ref, Who},
    };
    use rusqlite::StatementStatus;
    use std::sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    };

    /// Nothing here takes the power away. This sees only that SQLite was told, on any system.
    #[test]
    fn what_is_confirmed_is_flushed_to_the_disk_itself() {
        let folder = tempfile::tempdir().unwrap();
        let store = Sqlite::open(&folder.path().join("a.dna")).unwrap();
        let told = |name| store.file.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
        assert_eq!((told("fullfsync"), told("synchronous")), (Ok(1), Ok(2)), "R112");
    }

    /// SQLite compiles a question again for each role when it takes that role into account in its plan (D117).
    #[test]
    fn a_question_is_compiled_once_for_all_roles() {
        let store = Sqlite::open(Path::new("")).unwrap();
        let mut find = store
            .file
            .prepare("select datum from attached where target = ? and role = ?")
            .unwrap();
        for role in [v::SUBJECT, v::DERIVED_FROM, v::FIELD, v::DERIVED_FROM] {
            assert!(!find.exists([stored(v::TEXT), stored(role)]).unwrap());
        }
        assert_eq!(find.get_status(StatementStatus::RePrepare), 0);
    }

    /// A set of ten members, each with a text, and so many plain datums, all in one capture. Gives the view, the set and
    /// the point.
    fn one_capture_of(store: &mut Sqlite, plain: usize) -> (Id, Id, Id) {
        let me = || Who::Named("me".into());
        let new = NewView {
            name: "work".into(),
            by: Some(me()),
            include: vec![me()],
            ..Default::default()
        };
        let new_view = store.capture(&new.capture(&*store).unwrap(), 1).unwrap();
        let mut datums = vec![NewDatum::saying("the set")];
        for at in 0..10 {
            let member = Ref::New(datums.len());
            datums.push(NewDatum::new());
            datums.push(NewDatum::fact(member, v::TEXT).with("said"));
            datums.push(
                NewDatum::new()
                    .link(v::MEMBER, member)
                    .link(v::SET, Ref::New(0))
                    .with(at),
            );
            datums.push(NewDatum::fact(Ref::New(0), v::NAME).with(at));
        }
        datums.resize(datums.len() + plain, NewDatum::saying("plain"));
        let capture = Capture {
            datums,
            by: Some(new_view.recording.by.into()),
            view: new_view.recording.view,
            ..Default::default()
        };
        let written = store.capture(&capture, 2).unwrap();
        (new_view.ids()[0], written.ids()[0], written.recording.id)
    }

    /// A question for words of a script without spaces looks at every datum that has all the pairs of its characters.
    #[test]
    fn what_does_not_hold_the_words_is_not_kept() {
        let mut store = Sqlite::open(Path::new("")).unwrap();
        let (view, ..) = one_capture_of(&mut store, 0);
        let by = store.last().unwrap().unwrap().by;
        let capture = Capture {
            datums: vec![NewDatum::saying("京都と東京"); 500],
            by: Some(by.into()),
            view: Some(view),
            ..Default::default()
        };
        store.capture(&capture, 3).unwrap();
        let reader = Reader::new(&store, &Settings::of(view, 4)).unwrap();
        let words = Words::of("東京都").unwrap();
        let before = reader.kept();
        let part = reader
            .holding_part(&words, false, None, None, Toward::End, 100)
            .unwrap();
        assert!(part.matches.is_empty() && part.next.is_none());
        assert_eq!(reader.kept(), before);
    }

    /// R1069: whether more fits in a scope is found without looking at everything again for each datum, scope or thing. `many`
    /// of each are said in stories, so that nothing fits both words in one of them.
    #[test]
    fn to_look_for_other_scopes_does_not_take_the_square_of_what_fits() {
        // The stories and the things that the first word is said of and in, and the same for the other one.
        type Shape = fn(usize) -> [(usize, usize); 2];
        let shapes: [(&str, Shape); 5] = [
            ("much of one thing in two stories", |_| [(0, 0), (1, 0)]),
            ("one thing in many stories", |at| [(2 + at, 0), (0, 0)]),
            ("many things in one story", |at| [(0, 2 * at), (0, 2 * at + 1)]),
            ("many things in two stories", |at| [(0, at), (1, at)]),
            ("many things in many stories", |at| [(2 * at, at), (2 * at + 1, at)]),
        ];
        for (shape, places) in shapes {
            for named in [false, true] {
                let looked_at = [50, 200].map(|many| looked_at(many, places, named));
                assert!(
                    looked_at[1] <= looked_at[0] * 5,
                    "{shape}, names too: {named}: {looked_at:?} for 50 and 200"
                );
            }
        }
    }

    fn looked_at(many: usize, places: impl Fn(usize) -> [(usize, usize); 2], named: bool) -> usize {
        let store = &mut Sqlite::open(Path::new("")).unwrap();
        let me = || Who::Named("me".into());
        let view = NewView {
            name: "one".into(),
            by: Some(me()),
            ..Default::default()
        };
        let first = store.capture(&view.capture(&*store).unwrap(), 1).unwrap().recording;
        let field = Capture {
            datums: vec![NewDatum::saying("said")],
            by: Some(first.by.into()),
            view: first.view,
            ..Default::default()
        };
        let field = store.capture(&field, 1).unwrap().ids()[0];
        // Each fact of the field holds, however many there are.
        let view = NewView {
            name: "two".into(),
            by: Some(Who::Held(first.by)),
            reads: vec![(field, v::EVERY)],
            ..Default::default()
        };
        let view = store.capture(&view.capture(&*store).unwrap(), 1).unwrap().ids()[0];
        let mut put = |datums: Vec<NewDatum>| {
            let capture = Capture {
                datums,
                by: Some(first.by.into()),
                view: Some(view),
                ..Default::default()
            };
            store.capture(&capture, 1).unwrap().ids()
        };
        let stories = put(vec![NewDatum::saying("story"); 2 * many + 2]);
        let things = put(vec![NewDatum::saying("thing"); 2 * many + 2]);
        if named {
            // These count in every story.
            put(vec![NewDatum::saying("lion"); many]);
        }
        let facts = (0..many).flat_map(|at| {
            let said = places(at).into_iter().zip(["zebra", "lion"]);
            said.map(|((story, thing), word)| {
                let fact = NewDatum::fact(things[thing], field).with(word);
                fact.link(v::CLAIMED_IN, stories[story])
            })
        });
        let facts = facts.collect();
        put(facts);
        let search = Search {
            words: Some(("zebra lion".into(), Words::of("zebra lion").unwrap())),
            most: 10,
            ..Default::default()
        };
        LOOKED_AT.with(|all| all.set(0));
        let found = Reader::new(&*store, &Settings::of(view, 1))
            .unwrap()
            .search(&search)
            .unwrap();
        assert!(found[0].also_in.is_empty() && found[0].counted_all);
        LOOKED_AT.with(std::cell::Cell::get)
    }

    /// A service answers for days, so what one question read must not stay.
    #[test]
    fn what_a_question_about_a_view_read_is_freed_with_it() {
        let mut store = Sqlite::open(Path::new("")).unwrap();
        let (view, thing, _) = one_capture_of(&mut store, 0);
        for history in [false, true] {
            let reader = Reader::new(&store, &Settings::of(view, 4)).unwrap();
            if history {
                reader.for_history();
            }
            assert!(reader.is_shown(thing).unwrap());
            let memory = reader.memory();
            assert!(memory.upgrade().is_some());
            drop(reader);
            assert!(memory.upgrade().is_none(), "for history: {history}");
        }
    }

    /// F31. The steps that SQLite takes are counted, so this does not depend on how fast the machine is.
    #[test]
    fn a_question_does_not_go_through_all_that_was_captured_together() {
        let steps_of = |plain: usize| -> Vec<(&str, u64)> {
            let mut store = Sqlite::open(Path::new("")).unwrap();
            let (view, set, point) = one_capture_of(&mut store, plain);
            let steps = Arc::new(AtomicU64::new(0));
            let counted = steps.clone();
            let count = move || counted.fetch_add(1, Ordering::Relaxed) == u64::MAX;
            store.file.progress_handler(1, Some(count)).unwrap();
            let settings = Settings::of(view, 3);
            let mut taken = vec![];
            let mut ask = |name, question: &dyn Fn()| {
                steps.store(0, Ordering::Relaxed);
                question();
                taken.push((name, steps.load(Ordering::Relaxed)));
            };
            let reader = || Reader::new(&store, &settings).unwrap();
            ask("state", &|| assert_eq!(reader().state(set).unwrap().len(), 1));
            ask("members", &|| {
                assert_eq!(reader().members(set).unwrap()[0].members.len(), 10)
            });
            ask("recording", &|| assert!(store.recording(set).unwrap().is_some()));
            ask("last", &|| assert!(store.last().unwrap().is_some()));
            ask("last until", &|| assert!(store.last_until(2).unwrap().is_some()));
            ask("next", &|| assert_eq!(store.next().unwrap(), point.later(1)));
            // This one lists the whole run, and needs no step for each of it.
            ask("the recording as a datum", &|| {
                assert_eq!(store.find(point).unwrap().unwrap().all(v::RECORDED).count(), plain + 41);
            });
            taken
        };
        let long = usize::try_from(LONG_RUN).unwrap() + 1;
        for ((name, few), (_, many)) in steps_of(0).into_iter().zip(steps_of(long)) {
            assert!(
                few > 0 && many < few * 2 + 500,
                "{name}: {few} steps, and {many} after a large capture"
            );
        }
    }

    /// F30: a run that damage made long is refused before it is gone through, and nothing is written after it.
    #[test]
    fn a_long_run_that_is_damaged_is_refused() {
        let far = 1_i64 << 62;
        let last = "where id = (select max(id) from recording)";
        for damage in [
            format!("update recording set id = {far} {last}"),
            format!("update recording set id = {} {last}", i64::MAX),
            // With a datum right before it, so only the length tells.
            format!("insert into datum values ({far} - 1, 0, null, x''); update recording set id = {far} {last}"),
            format!("update recording set first = 1 {last}"),
        ] {
            let mut store = Sqlite::open(Path::new("")).unwrap();
            let (_, _, point) = one_capture_of(&mut store, usize::try_from(LONG_RUN).unwrap());
            assert_eq!(store.changes(BEGINNING, 9).unwrap().len(), 2);
            store.file.execute_batch(&damage).unwrap();
            let point = store.last().unwrap().map_or(point, |last| last.id);
            let is_refused = |refusal: Option<Refusal>| {
                assert!(matches!(refusal, Some(Refusal::Damaged(_))), "{damage}: {refusal:?}");
            };
            is_refused(store.find(point).err());
            is_refused(store.changes(BEGINNING, 9).err());
            // What is newest is asked for below the largest number, so a recording that has that one is not gone through.
            match store.changes_before(None, 1) {
                Ok(newest) => assert!(point == Id::AFTER_ALL && newest[0].point() < point, "{damage}"),
                Err(refusal) => is_refused(Some(refusal)),
            }
            is_refused(store.next().err());
            assert!(!store.check().unwrap().is_whole(), "{damage}");
        }
    }

    /// No form came after this one yet, so this stands for a later DNA.
    #[test]
    fn a_store_of_an_earlier_form_is_given_the_form_of_a_later_dna() {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("a.dna");
        let store = Sqlite::open(&place).unwrap();
        assert!(!store.is_raised, "D115: a new store was not raised");
        let kept = (store.marks().unwrap(), store.last().unwrap());
        // As if this word came with the later form.
        let word = stored(v::DEALT_WITH);
        store.file.execute("delete from datum where id = ?", [word]).unwrap();
        drop(store);
        assert!(!Sqlite::open(&place).unwrap().is_raised, "D115");

        let raised = Sqlite::open_as(&place, FORM + 1, true, &|| true, false).unwrap();
        assert!(raised.is_raised, "D115");
        assert!(
            raised.find(v::DEALT_WITH).unwrap().is_some(),
            "R108: it holds every word"
        );
        assert_eq!((raised.marks().unwrap(), raised.last().unwrap()), kept);
        assert!(raised.check().unwrap().is_whole());
        drop(raised);
        assert!(
            !Sqlite::open_as(&place, FORM + 1, true, &|| true, false)
                .unwrap()
                .is_raised,
            "D115"
        );
        assert_eq!(form_of(&place), Ok(Some(FORM + 1)));
        assert_eq!(Sqlite::open(&place).err(), Some(OpenRefusal::Newer), "R10");
    }
}
