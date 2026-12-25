//! One thread writes and a few read. Captures that wait together are kept together, with one flush.

use super::{location, now, Door};
use crate::{
    api::{self, Failure, Request},
    ask::Network,
    copy::CopyRefusal,
    datum::{Id, Recording},
    sqlite::{logs, mark_in, read_ahead, Begun, OpenRefusal, Settled, Sqlite},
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
    time::{Duration, Instant},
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
    /// The last one. Tells whether nothing is left in the log.
    End(oneshot::Sender<bool>),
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

/// Refuses a store beside which a log is left that may be that of an earlier one, and not its own. SQLite would mix the two.
/// A service that was killed, or could not empty its log, leaves its door, which tells whose log it was.
pub fn has_its_own_log(store: &Path) -> Result<(), Failure> {
    let mut left = logs(store);
    if !left.is_empty() && store.try_exists().is_ok_and(|is_there| !is_there) {
        let (left, store) = (named(&left), store.display());
        let message = format!(
            "no store is at {store}, but its log is: {left}. The log can hold captures that are nowhere else, so do not \
             delete it. Put the store back beside it, or move the log away and keep it"
        );
        return Err(Failure::new("leftovers", message));
    }
    let Some(door) = Door::find(store) else {
        return Ok(());
    };
    let (mark, still) = (mark_in(store), door.still_there(store));
    // The file of a new store has no mark yet, and a door from before the marks tells none.
    let has_other_mark = !door.mark.is_empty() && mark.as_ref().is_some_and(|mark| *mark != door.mark);
    if !has_other_mark && still.as_ref().is_none_or(|still| still.store) {
        return Ok(());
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
    // What is written from here on belongs to this store.
    Door::take_down(store);
    Ok(())
}

impl Engine {
    pub fn start(store: &Path) -> Result<Engine, Failure> {
        let (writes, to_write) = mpsc::channel();
        let (reads, to_read) = mpsc::channel();
        let (count, written) = watch::channel(0);
        let open = || Sqlite::open(store).map_err(|refusal| not_opened(store, refusal));
        let mut writer = open()?;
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
        thread::spawn(move || write(&mut writer, &to_write, &count, &pending, &mut work));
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
            place: store.into(),
            is_raised,
            mark,
        })
    }

    /// Empties the log into the file that is open, whatever is at its place now, and writes nothing after that. A log that
    /// is left would be taken for that of a copy which is put there. Tells whether it is empty.
    pub async fn end(&self) -> bool {
        let (done, told) = oneshot::channel();
        self.writes.send(Job::End(done)).is_ok() && told.await.unwrap_or(false)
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
        if !request.changes_the_store() && self.copying.left.load(Ordering::SeqCst) {
            let (done, tried) = oneshot::channel();
            self.writes.send(Job::ClearUp(done)).map_err(|_| gone())?;
            let _ = tried.await;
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

fn write(store: &mut Sqlite, jobs: &Receiver<Job>, count: &watch::Sender<u64>, erasing: &AtomicBool, work: &mut Work) {
    let mut pending = store.finish_erasing().unwrap_or(true);
    let mut tried = Instant::now();
    // A store of an earlier form has datums to make ready. It is done between the requests.
    let mut preparing = true;
    loop {
        erasing.store(pending, Ordering::SeqCst);
        let wait = if preparing { Duration::ZERO } else { TRY_AGAIN };
        let first = match jobs.recv_timeout(wait) {
            Ok(job) => job,
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) if preparing => {
                preparing = prepare(store);
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {
                // After a failure to prepare, such as a full disk, it is tried again.
                preparing = true;
                if pending {
                    pending = store.finish_erasing().unwrap_or(true);
                    tried = Instant::now();
                }
                continue;
            }
        };
        let mut waiting = vec![first];
        waiting.extend(jobs.try_iter().take(TOGETHER - 1));
        let is_only_asked_to_clear_up = waiting.iter().all(|job| matches!(job, Job::ClearUp(_)));
        let mut captures = vec![];
        let before = last(store);
        work.clear_up(store);
        for job in waiting {
            let job = match job {
                Job::Asked(job) => job,
                other => {
                    capture(store, std::mem::take(&mut captures));
                    match other {
                        Job::Written(written) => work.finish(store, written),
                        Job::End(done) => {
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
            capture(store, std::mem::take(&mut captures));
            if matches!(job.request, Request::Copy(_)) {
                work.begin(store, job);
                continue;
            }
            pending |= matches!(job.request, Request::Erase(_) | Request::Drop(_));
            // Known before the actor is told, so the service does not stop in between.
            erasing.store(pending, Ordering::SeqCst);
            let answer = guarded(|| api::run(store, &job.request, now()));
            let _ = job.answer.send(answer);
        }
        capture(store, captures);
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
        }
    }
}

fn prepare(store: &mut Sqlite) -> bool {
    let step = catch_unwind(AssertUnwindSafe(|| store.prepare_words(PREPARED_AT_ONCE)));
    matches!(step, Ok(Ok(true)))
}

fn capture(store: &mut Sqlite, jobs: Vec<Asked>) {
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
    for ((asked, answer), written) in ready.into_iter().zip(written) {
        let told = written
            .map_err(|refusal| api::named(store, refusal.into()))
            .and_then(|written| api::captured(store, &asked, &written));
        let _ = answer.send(told);
    }
}
