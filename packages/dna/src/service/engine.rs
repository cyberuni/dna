//! One thread writes and a few read. Captures that wait together are kept together, with one flush.

use super::{
    door::{beside, Left},
    location::{self, typed, Kept},
    now, Door,
};
use crate::{
    api::{self, Failure, Request},
    ask::{Network, Refusal},
    copy::CopyRefusal,
    datum::{Id, Recording},
    sqlite::{logs, mark_in, read_ahead, together, Begun, OpenRefusal, Settled, Sqlite, Together, PATIENCE},
    store::Store,
};
use serde_json::Value;
use std::{
    collections::HashSet,
    panic::{catch_unwind, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, PoisonError,
    },
    thread,
    time::{Duration, Instant, SystemTime},
};
use tokio::sync::{oneshot, watch};

type Answer = Result<Value, Failure>;

struct Asked {
    request: Request,
    answer: oneshot::Sender<Answer>,
}

/// A copy that was written, or could not be.
struct Written {
    token: String,
    place: PathBuf,
    record: Id,
    recording: Recording,
    made: Result<(), CopyRefusal>,
    answer: oneshot::Sender<Answer>,
}

enum Job {
    Asked(Asked),
    Written(Written),
    /// Clears up after copies that were cut short, and tells when that was tried.
    ClearUp(oneshot::Sender<()>),
    /// The last one. Tells whether nothing is left in the log, which is put into the file when it may be.
    End(oneshot::Sender<bool>, bool),
}

/// What is known of the copies that are being made.
#[derive(Clone, Default)]
pub struct Copying {
    /// How many there are. Whoever asks for one counts it, so that none is missed before it is begun.
    pub now: Arc<AtomicUsize>,
    /// Those that are being made must end.
    pub end: Arc<AtomicBool>,
    /// The places of those that ended for that reason, unfinished.
    pub ended: Arc<Mutex<Vec<PathBuf>>>,
    /// Something of an earlier one may be left.
    left: Arc<AtomicBool>,
}

const READERS: usize = 4;
/// The most captures kept with one flush, so that the first of them does not wait long.
const TOGETHER: usize = 256;
/// The most datums made ready to find by their words in one step, so that a capture does not wait long for it.
const PREPARED_AT_ONCE: usize = 1_000;
/// How often an erasure that something held up is tried again.
const TRY_AGAIN: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub struct Engine {
    writes: Sender<Job>,
    reads: Sender<Job>,
    /// Counts what was written, so that those who follow know when to look.
    pub written: watch::Receiver<u64>,
    /// An erasure is not finished yet.
    pub erasing: Arc<AtomicBool>,
    pub copying: Copying,
    /// Another program wrote into the file, so nothing is written to the store any more.
    pub overwritten: Arc<AtomicBool>,
    seen: Seen,
    place: Arc<Path>,
    /// The store had an earlier form until now.
    pub is_raised: bool,
    /// What tells this store from its copies.
    pub mark: String,
}

/// Says why the store at this place was not opened.
fn not_opened(place: &Path, refusal: OpenRefusal) -> Failure {
    let store = place.display();
    match refusal {
        OpenRefusal::Newer => Failure::new(
            "newer-store",
            format!("a newer DNA wrote the store at {store}, and this one cannot read it"),
        ),
        OpenRefusal::BeforeRelease => Failure::new(
            "too-early-store",
            format!(
                "an early DNA, from before the first release, wrote the store at {store}, and this one cannot read it. The \
                 store is left as it was"
            ),
        ),
        OpenRefusal::NotAStore => Failure::new("not-a-store", format!("the file at {store} is not a store of DNA")),
        OpenRefusal::Leftovers(files) => {
            let files = named(&files);
            Failure::new(
                "leftovers",
                format!(
                    "an earlier store left {files} beside the copy that is at {store} now. Move that away first, and keep it \
                     with that store, because it can hold captures that are nowhere else"
                ),
            )
        }
        OpenRefusal::Damaged(why) => with_a_way_on(
            place,
            Failure::new("damaged", format!("the store at {store} is damaged: {why}")),
        ),
        OpenRefusal::OtherLog(log) => {
            let log = log.display();
            Failure::new(
                "leftovers",
                format!(
                    "{log} does not fit the store that is at {store} now. It is the log of another store, or of this one at \
                     another time. Nothing was read from it. Move it away, and keep it, because it can hold captures that \
                     are nowhere else. Then the store opens with what its file holds, or DNA says what the file lacks"
                ),
            )
        }
        OpenRefusal::InUse => Failure::new("in-use", format!("another process has the file at {store} open")),
        OpenRefusal::Trouble(why) => Failure::new("trouble", format!("the store at {store} cannot be opened: {why}")),
    }
}

fn named(files: &[PathBuf]) -> String {
    let files: Vec<_> = files.iter().map(|file| file.display().to_string()).collect();
    files.join(" and ")
}

/// A backup that was written into the file of a store is mixed with the log beside it, and nothing tells that apart from
/// other damage. A service that stops empties its log, so the log has to be copied before.
fn with_a_way_on(store: &Path, mut failure: Failure) -> Failure {
    let logs = logs(store);
    if failure.cause == "damaged" && !logs.is_empty() {
        failure.message += &format!(
            ". If a backup was just written over this store: first copy {} to another place and keep it, because it can hold \
             captures that are nowhere else. Then stop the service, move away what is left of the log, and copy the backup \
             again",
            named(&logs)
        );
    } else if failure.cause == "damaged" {
        failure.message += &format!(
            ". If this file was moved or copied after DNA was cut short: it lacks what its log has. Look at its last place for \
             the file with the same name and `-wal` at the end, and move that to {}",
            beside(store, "-wal").display()
        );
    }
    failure
}

/// The log here can be a copy from before the last captures, or the store can be a copy that never had those.
fn two_logs(store: &Path, left: &Path) -> Failure {
    let own = beside(store, "-wal");
    let message = format!(
        "two logs go on from the store at {}: {} beside it, and {}, which holds captures that the first one lacks. If \
         the store was moved here without its log, move the first one away and keep it, and move the other one to its \
         place. If the store was copied here together with the first one, that copy is whole. To open it, run: touch {}",
        store.display(),
        own.display(),
        left.display(),
        typed(&sign(store))
    );
    Failure::new("leftovers", message)
}

/// The file that a person makes beside a store to open it without its log. DNA never leaves one, and an empty log is no
/// such sign, because DNA and other programs leave those.
fn sign(store: &Path) -> PathBuf {
    beside(store, ".without-log")
}

/// What to say of a store whose newest captures are in a log that is not beside it, and was at `place` last. The file can
/// be the only one left, so nobody is told to remove it.
pub fn without_its_log(store: &Path, place: &Path) -> Failure {
    let (log, own) = (beside(place, "-wal"), beside(store, "-wal"));
    let is_there = std::fs::metadata(&log).is_ok_and(|log| log.len() > 0);
    let is_other_file = place.exists() && !super::door::is_open_among(&[place.into()], store);
    let mark = mark_in(store);
    let (from, log, own) = (place.display(), log.display(), own.display());
    let way = if is_other_file && mark.is_some() && mark_in(place) == mark {
        format!(
            "It was copied by hand from {from} while that store was in use, and the store there has what is missing here. To \
             get a whole copy of it, run: dna --store {} store copy <new file>",
            typed(place)
        )
    } else if is_other_file {
        format!("Its log was {log}, and another store is at {from} now. If you kept that log, put it at {own}")
    } else if is_there {
        format!("Its log is {log}. Move that to {own}")
    } else {
        format!("Its log was {log}, and is not there. If you find it, put it at {own}")
    };
    let message = format!(
        "the file at {} is only a part of a store, and lacks its newest captures. {way}. To go on with what this file \
         holds, and without what is missing, run: touch {}",
        store.display(),
        typed(&sign(store))
    );
    Failure::new("leftovers", message)
}

pub fn moved_just_now(store: &Path) -> Failure {
    let message = format!("the store that was at {} was moved away just now", store.display());
    Failure::new("store-moved", message)
}

/// How the file of a store is to be opened.
#[derive(Clone, Copy, PartialEq)]
pub enum Opens {
    AsItIs,
    /// All of it is read first, because nothing tells whether the log beside it is its own.
    Doubtful,
    /// Its log is lost, and a person said to go on.
    WithoutLog,
}

/// The one place that says what becomes of a file and the log beside it. The lines of the table are those of D158.
///
/// | The file | The log | What DNA does |
/// | --- | --- | --- |
/// | 1. missing or empty | holds something | refuses, so that SQLite does not remove the log |
/// | 2. missing, and a door says that it was moved | missing or empty | refuses, so that no new store hides that |
/// | 3. missing | missing or empty | makes a new store |
/// | 4. has no note that it needs its log | missing or empty | opens it |
/// | 5. has the note | missing or empty | refuses, and opens it once a person made the sign |
/// | 6. any | goes on from this file | opens both |
/// | 7. any | goes on from another file, or from this one at another time | refuses, and reads nothing from it |
/// | 8. any | tells nothing | refuses when a door tells that it is of another store; otherwise reads all of both first |
/// | 9. has the note | goes on from this file, as a longer one does that was left at its last place, with no store | refuses, names both, and opens it once a person made the sign |
///
/// The door tells nothing in the lines 4 to 7 and 9, whosever it is. It is needed only where neither file tells anything.
pub fn opens(store: &Path) -> Result<Opens, Failure> {
    let left = logs(store);
    let is_missing = store.try_exists().is_ok_and(|is_there| !is_there);
    let is_empty = std::fs::metadata(store).is_ok_and(|file| file.len() == 0);
    if !left.is_empty() && (is_empty || is_missing) {
        let (left, store) = (named(&left), store.display());
        let message = format!(
            "no store is at {store}, but its log is: {left}. The log can hold captures that are nowhere else, so do not \
             delete it. Put the store back beside it, or move the log away and keep it"
        );
        return Err(Failure::new("leftovers", message));
    }
    let door = Door::find(store);
    if is_missing {
        if door.is_none_or(|door| door.left != Left::Moved) {
            return Ok(Opens::AsItIs);
        }
        let message = format!(
            "the store that was at {} was moved away while it was in use. Give its new place with --store or DNA_STORE. \
             To make a new store here, run: rm {}",
            store.display(),
            typed(&beside(store, ".door"))
        );
        return Err(Failure::new("store-moved", message));
    }
    let opens = match together(store) {
        // A store of another program, or of SQLite before it had such logs, has a journal.
        Together::Whole if left.is_empty() => Opens::AsItIs,
        Together::GoesOn => Opens::AsItIs,
        Together::LacksLog(_) if sign(store).exists() => Opens::WithoutLog,
        Together::TwoLogs(_) if sign(store).exists() => Opens::AsItIs,
        Together::TwoLogs(left) => return Err(two_logs(store, &left)),
        Together::LacksLog(place) => return Err(without_its_log(store, &place)),
        Together::OtherLog => return Err(not_opened(store, OpenRefusal::OtherLog(beside(store, "-wal")))),
        Together::Whole | Together::Unsaid => {
            let still = door.as_ref().and_then(|door| door.still_there(store));
            // The log came here with the store.
            let is_new_log = still.as_ref().is_some_and(|still| !still.log);
            let mark = mark_in(store);
            // The file of a new store has no mark yet, and a door from before the marks tells none.
            let is_of_another = door
                .is_some_and(|door| !door.mark.is_empty() && mark.is_some_and(|mark| mark != door.mark))
                || still.is_some_and(|still| !still.store);
            if is_of_another && !is_new_log {
                return Err(may_be_mixed(store, &left));
            }
            match left.contains(&beside(store, "-wal")) {
                true => Opens::Doubtful,
                false => Opens::AsItIs,
            }
        }
    };
    if !store.exists() {
        return Err(moved_just_now(store));
    }
    Ok(opens)
}

fn may_be_mixed(store: &Path, left: &[PathBuf]) -> Failure {
    let (left, door, store) = (named(left), typed(&beside(store, ".door")), store.display());
    let message = format!(
        "{left} may belong to an earlier store that was at {store}, and would then be mixed into the one that is there \
         now. It can hold captures that are nowhere else, so do not delete it. If it is from the earlier store, move \
         it away and keep it with that store. If it came here together with the store that is there now, leave it, \
         and run: rm {door}"
    );
    Failure::new("leftovers", message)
}

impl Engine {
    /// `file` is the one that the store is opened from. `opens` counts as long as the file `is_as_judged`.
    pub fn start(
        store: &Path,
        file: &Arc<Kept>,
        opens: Opens,
        is_as_judged: &dyn Fn() -> bool,
    ) -> Result<Engine, Failure> {
        let (writes, to_write) = mpsc::channel();
        let (reads, to_read) = mpsc::channel();
        let (count, written) = watch::channel(0);
        // A store that is only made now, or a copy that gets its mark, is written before this is asked, and has no log.
        let had_log = !logs(store).is_empty();
        let is_alone = || file.is_alone() && (!had_log || is_as_judged());
        let mut writer = Sqlite::open_alone(store, &is_alone, opens == Opens::Doubtful)
            .map_err(|refusal| not_opened(store, refusal))?;
        if opens == Opens::WithoutLog && !writer.fold(Instant::now() + PATIENCE).map_err(Failure::from)? {
            return Err(Refusal::Read(0).into());
        }
        // It counts once. The next log that is lost is another one.
        match std::fs::remove_file(sign(store)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(location::refused(&sign(store), &error.to_string()));
            }
            _ => {}
        }
        let seen = Seen::new(file.clone());
        // Before anything is written. An erasure that another program holds up keeps the file locked for seconds, and a
        // reader that opens it meanwhile would give up.
        let readers = (0..READERS).map(|_| writer.open_again()).collect::<Result<Vec<_>, _>>();
        let readers = readers.map_err(|refusal| not_opened(store, refusal))?;
        let is_raised = writer.is_raised;
        let marks = writer.marks().map_err(|refusal| not_opened(store, refusal.into()))?;
        let mark = marks.last().map(|(_, mark)| mark.clone()).unwrap_or_default();
        let erasing = Arc::new(AtomicBool::new(true));
        let pending = erasing.clone();
        let copying = Copying::default();
        copying.left.store(true, Ordering::SeqCst);
        let mut work = Work {
            back: writes.clone(),
            copying: copying.clone(),
            being_made: HashSet::new(),
            failed: vec![],
        };
        // Before the first request, so that no question has to ask for it, and then wait for a step of preparing.
        work.clear_up(&mut writer);
        let overwritten = seen.is_overwritten.clone();
        let written_as = seen.clone();
        thread::spawn(move || write(&mut writer, &to_write, &count, &pending, &mut work, &written_as));
        // Questions can be asked meanwhile. When this fails, they are only slower.
        let place = store.to_owned();
        thread::spawn(move || read_ahead(&place));
        let to_read = Arc::new(Mutex::new(to_read));
        for reader in readers {
            let to_read = to_read.clone();
            thread::spawn(move || read(&reader, &to_read));
        }
        Ok(Engine {
            writes,
            reads,
            written,
            erasing,
            copying,
            overwritten,
            seen,
            place: store.into(),
            is_raised,
            mark,
        })
    }

    /// Empties the log into the file that is open, whatever is at its place now, and writes nothing after that. A log that
    /// is left would be taken for that of a copy which is put there. Unless `may_fold`, the log stays as it is. Tells whether
    /// it is empty.
    pub async fn end(&self, may_fold: bool) -> bool {
        let (done, told) = oneshot::channel();
        self.writes.send(Job::End(done, may_fold)).is_ok() && told.await.unwrap_or(false)
    }

    /// Whether an erasure is still pending after everything that was asked before.
    pub async fn is_erasing(&self) -> bool {
        let (done, tried) = oneshot::channel();
        if self.writes.send(Job::ClearUp(done)).is_ok() {
            let _ = tried.await;
        }
        self.erasing.load(Ordering::SeqCst)
    }

    /// Asks for one thing. A copy is counted in `copying` before.
    pub async fn ask(&self, request: Request) -> Answer {
        let (answer, told) = oneshot::channel();
        let to = if request.changes_the_store() {
            &self.writes
        } else {
            &self.reads
        };
        let gone = || Failure::new("result-not-known", "DNA stopped before it answered");
        let is_changed = self.seen.is_changed();
        if !request.changes_the_store() && (is_changed || self.copying.left.load(Ordering::SeqCst)) {
            let (done, tried) = oneshot::channel();
            self.writes.send(Job::ClearUp(done)).map_err(|_| gone())?;
            let _ = tried.await;
            // The thread that writes knows whether it was this process.
            if self.overwritten.load(Ordering::SeqCst) {
                return Err(leaving());
            }
        }
        to.send(Job::Asked(Asked { request, answer })).map_err(|_| gone())?;
        let told = told.await.map_err(|_| gone())?;
        told.map_err(|failure| with_a_way_on(&self.place, failure))
    }
}

/// A fault in one request must not stop the service for everyone.
fn guarded(run: impl FnOnce() -> Answer) -> Answer {
    catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|_| Err(Failure::new("trouble", "DNA failed on this request")))
}

fn read(store: &Sqlite, jobs: &Mutex<Receiver<Job>>) {
    loop {
        let job = jobs.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let Ok(Job::Asked(Asked { request, answer })) = job else {
            return;
        };
        let ask = || store.at_one_moment(|store| guarded(|| api::read(store, &request, now())))?;
        let _ = answer.send(ask());
    }
}

fn last(store: &Sqlite) -> Option<Id> {
    store.last().ok().flatten().map(|recording| recording.id)
}

/// What the thread that writes knows of copies.
struct Work {
    back: Sender<Job>,
    copying: Copying,
    being_made: HashSet<String>,
    /// Copies that failed, while the store could not note it.
    failed: Vec<String>,
}

impl Work {
    fn clear_up(&mut self, store: &mut Sqlite) {
        if self.copying.left.load(Ordering::SeqCst) {
            for token in std::mem::take(&mut self.failed) {
                self.end(store, token, false);
            }
            let is_left = store.settle_copies(&self.being_made, now()).unwrap_or(true) || !self.failed.is_empty();
            self.copying.left.store(is_left, Ordering::SeqCst);
        }
    }

    /// Settles a copy whose writing ended. A failure that the store cannot note now is noted later. Until then nothing else
    /// may settle the copy, because it would take one that is at its place for a finished one.
    fn end(&mut self, store: &mut Sqlite, token: String, is_made: bool) -> Option<Settled> {
        let settled = store.end_copy(&token, is_made, now()).ok();
        if settled.is_none() && !is_made {
            self.failed.push(token);
        } else {
            self.being_made.remove(&token);
        }
        settled
    }

    /// Begins a copy. Another thread writes it, so that captures go on.
    fn begin(&mut self, store: &mut Sqlite, Asked { request, answer }: Asked) {
        let Request::Copy(asked) = request else { return };
        let mut begun = || {
            // Who asks comes first, then the place, then what is there (R707).
            let mut request = api::to_copy(store, &asked).map_err(|failure| api::named(store, failure))?;
            if !request.place.is_absolute() {
                return Err(location::refused(&request.place, "give its full path"));
            }
            request.place = location::checked(&request.place)?;
            let place = request.place.clone();
            store.begin_copy(&request, now()).map_err(|refusal| match refusal {
                CopyRefusal::BadPlace(why) => location::refused(&place, &why),
                other => api::named(store, other.into()),
            })
        };
        let begun: Result<Begun, Failure> = begun();
        // A refusal can also leave a file that could not be removed.
        self.copying.left.store(true, Ordering::SeqCst);
        let begun = match begun {
            Ok(begun) => begun,
            Err(failure) => {
                let _ = answer.send(Err(failure));
                self.copying.now.fetch_sub(1, Ordering::SeqCst);
                return;
            }
        };
        self.being_made.insert(begun.token.clone());
        let (back, end) = (self.back.clone(), self.copying.end.clone());
        thread::spawn(move || {
            let (token, place) = (begun.token.clone(), begun.place.clone());
            let (record, recording) = (begun.record, begun.recording.clone());
            let write = AssertUnwindSafe(|| begun.write(|| !end.load(Ordering::SeqCst)));
            let made = catch_unwind(write).unwrap_or_else(|_| Err(CopyRefusal::NotFinished("DNA failed".into())));
            let _ = back.send(Job::Written(Written {
                token,
                place,
                record,
                recording,
                made,
                answer,
            }));
        });
    }

    /// Does nothing of it, because the file of the store is not the one it was. Tells whether it was the last job.
    fn refuse(&self, job: Job) -> bool {
        match job {
            Job::Asked(Asked { request, answer }) => {
                if matches!(request, Request::Copy(_)) {
                    self.copying.now.fetch_sub(1, Ordering::SeqCst);
                }
                let _ = answer.send(Err(leaving()));
            }
            Job::Written(written) => {
                self.copying.now.fetch_sub(1, Ordering::SeqCst);
                let _ = written.answer.send(Err(leaving()));
            }
            Job::ClearUp(done) => drop(done.send(())),
            Job::End(done, _) => {
                let _ = done.send(false);
                return true;
            }
        }
        false
    }

    fn finish(&mut self, store: &mut Sqlite, written: Written) {
        let settled = self.end(store, written.token, written.made.is_ok());
        if !matches!(settled, Some(Settled::Finished | Settled::Withdrawn)) {
            self.copying.left.store(true, Ordering::SeqCst);
        }
        let is_ended = written.made.is_err() && self.copying.end.load(Ordering::SeqCst);
        if is_ended && !matches!(settled, Some(Settled::Finished)) {
            let mut ended = self.copying.ended.lock().unwrap_or_else(PoisonError::into_inner);
            ended.push(written.place);
        }
        let told = match written.made {
            Ok(()) => api::copied(store, written.record, &written.recording),
            Err(refusal) => Err(refusal.into()),
        };
        let _ = written.answer.send(told);
        self.copying.now.fetch_sub(1, Ordering::SeqCst);
    }
}

fn written_over() -> Failure {
    Failure::new(
        "result-not-known",
        "another program wrote into the file of the store meanwhile",
    )
}

fn leaving() -> Failure {
    Failure::new("leaving", "another program wrote into the file of the store")
}

/// The file of the store as this process wrote it last. `cp` can write another store into it, and then nothing that is
/// confirmed would be kept. Only the thread that writes to the store writes to the file.
#[derive(Clone)]
struct Seen {
    kept: Arc<Kept>,
    file: Arc<Mutex<Option<(u64, SystemTime)>>>,
    folded: Arc<Mutex<(u64, i64)>>,
    is_overwritten: Arc<AtomicBool>,
}

impl Seen {
    fn new(kept: Arc<Kept>) -> Self {
        let seen = Seen {
            kept,
            file: Arc::default(),
            folded: Arc::default(),
            is_overwritten: Arc::default(),
        };
        seen.keep(seen.now(), (0, 0));
        seen
    }

    /// Of the file itself, which can be at another place by now.
    fn now(&self) -> Option<(u64, SystemTime)> {
        let file = self.kept.metadata()?;
        Some((file.len(), file.modified().ok()?))
    }

    /// Whatever became of the file, this process did it.
    fn look(&self, store: &Sqlite) {
        self.keep(self.now(), store.folded());
    }

    fn keep(&self, file: Option<(u64, SystemTime)>, folded: (u64, i64)) {
        *self.file.lock().unwrap_or_else(PoisonError::into_inner) = file;
        *self.folded.lock().unwrap_or_else(PoisonError::into_inner) = folded;
    }

    /// The same as `is_overwritten`, after a change to the store. The log may have been put into the file, and the store
    /// tells whether it was.
    fn is_overwritten_meanwhile(&self, store: &Sqlite) -> bool {
        let folded = store.folded();
        let before = *self.folded.lock().unwrap_or_else(PoisonError::into_inner);
        if folded.0 != before.0 || (folded.1 > 0 && folded.1 != before.1) {
            self.keep(self.now(), folded);
        }
        *self.folded.lock().unwrap_or_else(PoisonError::into_inner) = folded;
        self.is_overwritten()
    }

    /// Whether the file is not as it was. For a moment that is so too while this process writes to it itself.
    fn is_changed(&self) -> bool {
        let before = *self.file.lock().unwrap_or_else(PoisonError::into_inner);
        self.now().zip(before).is_some_and(|(now, before)| now != before)
    }

    /// For the thread that writes. Once it was, it stays so. That another file is there, or none, is found out by whoever
    /// answers.
    fn is_overwritten(&self) -> bool {
        let is_other = self.is_changed();
        self.is_overwritten.fetch_or(is_other, Ordering::SeqCst) || is_other
    }
}

fn write(
    store: &mut Sqlite,
    jobs: &Receiver<Job>,
    count: &watch::Sender<u64>,
    erasing: &AtomicBool,
    work: &mut Work,
    seen: &Seen,
) {
    let mut pending = store.finish_erasing().unwrap_or(true);
    let mut tried = Instant::now();
    // A store of an earlier form has datums to make ready. It is done between the requests.
    let mut preparing = true;
    seen.look(store);
    loop {
        erasing.store(pending, Ordering::SeqCst);
        let wait = if preparing { Duration::ZERO } else { TRY_AGAIN };
        let first = match jobs.recv_timeout(wait) {
            Ok(job) => job,
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) if seen.is_overwritten() => {
                preparing = false;
                continue;
            }
            Err(RecvTimeoutError::Timeout) if preparing => {
                preparing = prepare(store);
                seen.is_overwritten_meanwhile(store);
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {
                // After a failure to prepare, such as a full disk, it is tried again.
                preparing = true;
                if pending {
                    pending = store.finish_erasing().unwrap_or(true);
                    tried = Instant::now();
                    seen.look(store);
                }
                continue;
            }
        };
        let mut waiting = vec![first];
        waiting.extend(jobs.try_iter().take(TOGETHER - 1));
        if seen.is_overwritten() {
            if waiting.into_iter().any(|job| work.refuse(job)) {
                return;
            }
            continue;
        }
        let is_only_asked_to_clear_up = waiting.iter().all(|job| matches!(job, Job::ClearUp(_)));
        let mut captures = vec![];
        let before = last(store);
        work.clear_up(store);
        for job in waiting {
            let job = match job {
                Job::Asked(job) => job,
                other => {
                    capture(store, std::mem::take(&mut captures), seen);
                    match other {
                        Job::Written(written) => work.finish(store, written),
                        // The log can be all that is left.
                        Job::End(done, false) => {
                            let _ = done.send(false);
                            return;
                        }
                        Job::End(done, true) => {
                            // While an erasure is pending, this was tried for 5 seconds a moment ago.
                            let patience = if pending { Duration::ZERO } else { PATIENCE };
                            let is_empty = match store.has_empty_log() {
                                true => Ok(true),
                                false => store.fold(Instant::now() + patience),
                            };
                            let _ = done.send(is_empty.unwrap_or(false));
                            return;
                        }
                        // It was tried above.
                        Job::ClearUp(done) => drop(done.send(())),
                        Job::Asked(_) => {}
                    }
                    continue;
                }
            };
            // The order is kept: what waited before another request is written before it runs.
            if matches!(job.request, Request::Capture(_)) {
                captures.push(job);
                continue;
            }
            capture(store, std::mem::take(&mut captures), seen);
            if matches!(job.request, Request::Copy(_)) {
                work.begin(store, job);
                continue;
            }
            let erases = matches!(job.request, Request::Erase(_) | Request::Drop(_));
            pending |= erases;
            // Known before the actor is told, so the service does not stop in between.
            erasing.store(pending, Ordering::SeqCst);
            let mut answer = guarded(|| api::run(store, &job.request, now()));
            if erases {
                seen.look(store);
            } else if seen.is_overwritten_meanwhile(store) {
                answer = Err(written_over());
            }
            let _ = job.answer.send(answer);
        }
        capture(store, captures, seen);
        // Requests that keep coming do not stop it.
        preparing = preparing && prepare(store);
        // Every change ends with a recording. Those who follow are not woken for nothing.
        if last(store) != before {
            count.send_modify(|count| *count += 1);
        }
        // Each try can take 5 seconds or more, and a service that is told to stop would wait for one more.
        if pending && !(is_only_asked_to_clear_up && tried.elapsed() < TRY_AGAIN) {
            pending = store.finish_erasing().unwrap_or(true);
            tried = Instant::now();
            seen.look(store);
        }
        seen.is_overwritten_meanwhile(store);
    }
}

fn prepare(store: &mut Sqlite) -> bool {
    let step = catch_unwind(AssertUnwindSafe(|| store.prepare_words(PREPARED_AT_ONCE)));
    matches!(step, Ok(Ok(true)))
}

fn capture(store: &mut Sqlite, jobs: Vec<Asked>, seen: &Seen) {
    let (mut captures, mut ready) = (vec![], vec![]);
    for Asked { request, answer } in jobs {
        let Request::Capture(asked) = request else { continue };
        match api::to_capture(store, &asked, now()) {
            Ok(capture) => {
                captures.push(capture);
                ready.push((asked, answer));
            }
            Err(failure) => drop(answer.send(Err(api::named(store, failure)))),
        }
    }
    if captures.is_empty() {
        return;
    }
    let written = catch_unwind(AssertUnwindSafe(|| store.capture_all(&captures, now())));
    let Ok(written) = written else { return };
    let is_overwritten = seen.is_overwritten_meanwhile(store);
    for ((asked, answer), written) in ready.into_iter().zip(written) {
        let told = written
            .map_err(|refusal| api::named(store, refusal.into()))
            .and_then(|written| api::captured(store, &asked, &written));
        let told = if is_overwritten { Err(written_over()) } else { told };
        let _ = answer.send(told);
    }
}
