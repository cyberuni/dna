//! One thread writes and a few read. Captures that wait together are kept together, with one flush.

use super::{
    door::{beside, Left},
    location,
    location::Kept,
    now, Door,
};
use crate::{
    api::{self, Failure, Request},
    ask::Network,
    copy::CopyRefusal,
    datum::{Id, Recording},
    sqlite::{logs, mark_in, place_of_log, read_ahead, Begun, OpenRefusal, Settled, Sqlite},
    store::Store,
};
use serde_json::Value;
use std::{
    collections::HashSet,
    panic::{catch_unwind, AssertUnwindSafe},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering},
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
    /// The file says that it needs its log.
    pub noted: Arc<AtomicBool>,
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
                    "{log} does not fit the store that is at {store} now, so it is the log of another one. Nothing was read from it. \
                     Move it away, and keep it with the store that it belongs to, because it can hold captures that are \
                     nowhere else"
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
    }
    failure
}

/// What to say of a store whose newest captures are in a log that is not beside it, and was at `place` last.
pub fn without_its_log(store: &Path, place: &Path) -> Failure {
    let (log, own) = (beside(place, "-wal"), beside(store, "-wal"));
    let is_there = std::fs::metadata(&log).is_ok_and(|log| log.len() > 0);
    let is_by_hand = is_other_file(store, place);
    let (store, place, log, own) = (store.display(), place.display(), log.display(), own.display());
    let way = if is_by_hand {
        format!(
            "It was copied by hand from {place} while that store was in use. Remove it, and make a copy with `dna --store \
             '{place}' store copy <file>`"
        )
    } else if is_there {
        format!("Its log is {log}. Move that to {own}")
    } else {
        format!(
            "Its log was {log}, and is not there. Look for it, and put it at {own}. When it is lost, or when another program \
             has put it into the file since, make an empty file at {own}, and the store opens with what its file holds"
        )
    };
    let message = format!("the file at {store} is only a part of a store, and lacks its newest captures. {way}");
    Failure::new("leftovers", message)
}

/// Whether there is a store at a place that is not the one at another.
fn is_other_file(one: &Path, place: &Path) -> bool {
    place.exists() && !super::door::is_open_among(&[place.into()], one)
}

pub fn moved_just_now(store: &Path) -> Failure {
    let message = format!("the store that was at {} was moved away just now", store.display());
    Failure::new("store-moved", message)
}

/// Refuses a store beside which a log is left that may be that of an earlier one, and not its own. SQLite would mix the two.
/// A service that was killed, or could not empty its log, leaves its door, which tells whose log it was.
///
/// Refuses one too whose own log is missing. Tells whether the log may not fit the file all the same.
pub fn has_its_own_log(store: &Path) -> Result<bool, Failure> {
    let mut left = logs(store);
    let is_log_left = left.iter().any(|log| *log == beside(store, "-wal"));
    // SQLite would remove a log that is beside an empty file.
    let is_empty = std::fs::metadata(store).is_ok_and(|file| file.len() == 0);
    if !left.is_empty() && (is_empty || store.try_exists().is_ok_and(|is_there| !is_there)) {
        let (left, store) = (named(&left), store.display());
        let message = format!(
            "no store is at {store}, but its log is: {left}. The log can hold captures that are nowhere else, so do not \
             delete it. Put the store back beside it, or move the log away and keep it"
        );
        return Err(Failure::new("leftovers", message));
    }
    let door = Door::find(store);
    let left_as = door.as_ref().map(|door| door.left).unwrap_or_default();
    if left_as == Left::Moved && store.try_exists().is_ok_and(|is_there| !is_there) {
        let store = store.display();
        let message = format!(
            "the store that was at {store} was moved away while it was in use. Give its new place with --store or DNA_STORE. \
             To make a new store here, remove {store}.door"
        );
        return Err(Failure::new("store-moved", message));
    }
    let needed = place_of_log(store);
    if let Some(place) = needed.as_ref().filter(|_| !is_log_left) {
        lacks_no_log(store, place)?;
    }
    // It said so before another program wrote into it. That the log fits an earlier state of the same store changes nothing.
    if is_log_left && left_as == Left::OverwrittenWithNote && needed.is_none() && mark_in(store).is_some() {
        return Err(not_opened(store, OpenRefusal::OtherLog(beside(store, "-wal"))));
    }
    let is_by_hand = needed.is_some_and(|place| place != store && is_other_file(store, &place));
    let still = door.as_ref().and_then(|door| door.still_there(store));
    // Only the door of the service that wrote the log tells that both belong together.
    let is_unknown = door.is_none() || still.as_ref().is_some_and(|still| !still.log || !still.store);
    let is_doubtful =
        is_log_left && (is_by_hand || is_unknown || matches!(left_as, Left::Overwritten | Left::OverwrittenWithNote));
    let Some(door) = door else {
        return Ok(is_doubtful);
    };
    let mark = mark_in(store);
    // The file of a new store has no mark yet, and a door from before the marks tells none.
    let has_other_mark = !door.mark.is_empty() && mark.as_ref().is_some_and(|mark| *mark != door.mark);
    if !has_other_mark && still.as_ref().is_none_or(|still| still.store) {
        return Ok(is_doubtful);
    }
    // Another log than the one of that service came here with the store.
    if still.is_some_and(|still| !still.log) {
        left.retain(|log| !log.to_string_lossy().ends_with("-wal"));
    }
    // Every log beside a copy that was never opened is refused later.
    if !left.is_empty() && mark.as_deref() != Some("") {
        let (left, store) = (named(&left), store.display());
        let message = format!(
            "{left} may belong to an earlier store that was at {store}, and would then be mixed into the one that is there \
             now. It can hold captures that are nowhere else, so do not delete it. If it is from the earlier store, move \
             it away and keep it with that store. If it came here together with the store that is there now, leave it, \
             and remove {store}.door"
        );
        return Err(Failure::new("leftovers", message));
    }
    if !store.exists() {
        return Err(moved_just_now(store));
    }
    // What is written from here on belongs to this store.
    Door::take_down(store);
    Ok(is_doubtful)
}

/// Refuses a store that needs a log which holds nothing here, unless nothing was in it. `place` is where the log was last.
fn lacks_no_log(store: &Path, place: &Path) -> Result<(), Failure> {
    let is_beside = beside(store, "-wal").exists();
    if place != store && !is_other_file(store, place) {
        let there = std::fs::metadata(beside(place, "-wal")).map(|log| log.len());
        match there {
            // It was put into the file.
            Ok(0) => return Ok(()),
            Ok(_) => return Err(without_its_log(store, place)),
            Err(_) => {}
        }
    }
    // An empty log can be the one of a service that was killed, or a person made it to go on without the lost one.
    match is_beside {
        true => Ok(()),
        false => Err(without_its_log(store, place)),
    }
}

impl Engine {
    /// `file` is the one that the store is opened from. With `is_doubtful`, all of it is read first.
    pub fn start(store: &Path, file: &Arc<Kept>, is_doubtful: bool) -> Result<Engine, Failure> {
        let (writes, to_write) = mpsc::channel();
        let (reads, to_read) = mpsc::channel();
        let (count, written) = watch::channel(0);
        let open = || Sqlite::open_again(store).map_err(|refusal| not_opened(store, refusal));
        let mut writer = Sqlite::open_alone(store, &|| file.is_alone(), is_doubtful)
            .map_err(|refusal| not_opened(store, refusal))?;
        let seen = Seen::new(file.clone(), store);
        // Before anything is written. An erasure that another program holds up keeps the file locked for seconds, and a
        // reader that opens it meanwhile would give up.
        let readers = (0..READERS).map(|_| open()).collect::<Result<Vec<_>, _>>()?;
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
        let (overwritten, noted) = (seen.is_overwritten.clone(), seen.is_noted.clone());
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
            noted,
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
    place: PathBuf,
    file: Arc<Mutex<Option<(u64, SystemTime)>>>,
    folded: Arc<AtomicI64>,
    is_overwritten: Arc<AtomicBool>,
    is_noted: Arc<AtomicBool>,
}

impl Seen {
    fn new(kept: Arc<Kept>, place: &Path) -> Self {
        let seen = Seen {
            kept,
            place: place.into(),
            file: Arc::default(),
            folded: Arc::default(),
            is_overwritten: Arc::default(),
            is_noted: Arc::default(),
        };
        seen.keep(seen.now(), 0);
        seen
    }

    fn now(&self) -> Option<(u64, SystemTime)> {
        let file = std::fs::metadata(&self.place).ok()?;
        Some((file.len(), file.modified().ok()?))
    }

    /// Whatever became of the file, this process did it.
    fn look(&self, store: &Sqlite) {
        self.keep(self.now(), store.folded());
    }

    fn keep(&self, file: Option<(u64, SystemTime)>, folded: i64) {
        *self.file.lock().unwrap_or_else(PoisonError::into_inner) = file;
        self.folded.store(folded, Ordering::SeqCst);
    }

    /// The same as `is_overwritten`, after a change to the store that erased nothing. SQLite may have put a part of the log
    /// into the file, and it tells whether it did.
    fn is_overwritten_meanwhile(&self, store: &Sqlite) -> bool {
        let folded = store.folded();
        if folded > 0 && folded != self.folded.load(Ordering::SeqCst) {
            self.keep(self.now(), folded);
        }
        let is_overwritten = self.is_overwritten();
        self.is_noted.store(store.is_noted(), Ordering::SeqCst);
        self.folded.store(folded, Ordering::SeqCst);
        is_overwritten
    }

    /// Whether the file is not as it was. For a moment that is so too while this process writes to it itself.
    fn is_changed(&self) -> bool {
        let before = *self.file.lock().unwrap_or_else(PoisonError::into_inner);
        let is_other = self.now().zip(before).is_some_and(|(now, before)| now != before);
        is_other && self.kept.is_still_there() == Some(true)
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
                            let _ = store.needs_no_log();
                            // While an erasure is pending, this was tried for 5 seconds a moment ago.
                            let is_empty = if pending { store.fold_at_once() } else { store.fold() };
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
