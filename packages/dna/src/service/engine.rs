//! One thread writes and a few read. Captures that wait together are kept together, with one flush.

use super::now;
use crate::{
    api::{self, Failure, Request},
    sqlite::{read_ahead, OpenRefusal, Sqlite},
    store::Store,
};
use serde_json::Value;
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, PoisonError,
    },
    thread,
    time::Duration,
};
use tokio::sync::{oneshot, watch};

type Answer = Result<Value, Failure>;

struct Job {
    request: Request,
    answer: oneshot::Sender<Answer>,
}

const READERS: usize = 4;
/// The most captures kept with one flush, so that the first of them does not wait long.
const TOGETHER: usize = 256;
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
}

/// Says why the store at this place was not opened.
fn not_opened(store: &Path, refusal: OpenRefusal) -> Failure {
    let store = store.display();
    match refusal {
        OpenRefusal::Newer => Failure::new(
            "newer-store",
            format!("a newer DNA wrote the store at {store}, and this one cannot read it"),
        ),
        OpenRefusal::NotAStore => Failure::new("not-a-store", format!("the file at {store} is not a store of DNA")),
        OpenRefusal::Damaged(why) => Failure::new("damaged", format!("the store at {store} is damaged: {why}")),
        OpenRefusal::Trouble(why) => Failure::new("trouble", format!("the store at {store} cannot be opened: {why}")),
    }
}

impl Engine {
    pub fn start(store: &Path) -> Result<Engine, Failure> {
        let (writes, to_write) = mpsc::channel();
        let (reads, to_read) = mpsc::channel();
        let (count, written) = watch::channel(0);
        let open = || Sqlite::open(store).map_err(|refusal| not_opened(store, refusal));
        let mut writer = open()?;
        let erasing = Arc::new(AtomicBool::new(true));
        let pending = erasing.clone();
        thread::spawn(move || write(&mut writer, &to_write, &count, &pending));
        // Questions can be asked meanwhile. When this fails, they are only slower.
        let place = store.to_owned();
        thread::spawn(move || read_ahead(&place));
        let to_read = Arc::new(Mutex::new(to_read));
        for _ in 0..READERS {
            let (reader, to_read) = (open()?, to_read.clone());
            thread::spawn(move || read(&reader, &to_read));
        }
        Ok(Engine {
            writes,
            reads,
            written,
            erasing,
        })
    }

    pub async fn ask(&self, request: Request) -> Answer {
        let (answer, told) = oneshot::channel();
        let to = if request.changes_the_store() {
            &self.writes
        } else {
            &self.reads
        };
        let gone = || Failure::new("result-not-known", "DNA stopped before it answered");
        to.send(Job { request, answer }).map_err(|_| gone())?;
        told.await.map_err(|_| gone())?
    }
}

/// A fault in one request must not stop the service for everyone.
fn guarded(run: impl FnOnce() -> Answer) -> Answer {
    catch_unwind(AssertUnwindSafe(run)).unwrap_or_else(|_| Err(Failure::new("trouble", "DNA failed on this request")))
}

fn read(store: &Sqlite, jobs: &Mutex<Receiver<Job>>) {
    loop {
        let job = jobs.lock().unwrap_or_else(PoisonError::into_inner).recv();
        let Ok(Job { request, answer }) = job else { return };
        let ask = || store.at_one_moment(|store| guarded(|| api::read(store, &request, now())))?;
        let _ = answer.send(ask());
    }
}

fn write(store: &mut Sqlite, jobs: &Receiver<Job>, count: &watch::Sender<u64>, erasing: &AtomicBool) {
    let mut pending = store.finish_erasing().unwrap_or(true);
    loop {
        erasing.store(pending, Ordering::SeqCst);
        let first = match jobs.recv_timeout(TRY_AGAIN) {
            Ok(job) => job,
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {
                if pending {
                    pending = store.finish_erasing().unwrap_or(true);
                }
                continue;
            }
        };
        let mut waiting = vec![first];
        waiting.extend(jobs.try_iter().take(TOGETHER - 1));
        let mut captures = vec![];
        for job in waiting {
            // The order is kept: what waited before another request is written before it runs.
            if matches!(job.request, Request::Capture(_)) {
                captures.push(job);
                continue;
            }
            capture(store, std::mem::take(&mut captures));
            pending |= matches!(job.request, Request::Erase(_) | Request::Drop(_));
            // Known before the actor is told, so the service does not stop in between.
            erasing.store(pending, Ordering::SeqCst);
            let answer = guarded(|| api::run(store, &job.request, now()));
            let _ = job.answer.send(answer);
        }
        capture(store, captures);
        count.send_modify(|count| *count += 1);
        if pending {
            pending = store.finish_erasing().unwrap_or(true);
        }
    }
}

fn capture(store: &mut Sqlite, jobs: Vec<Job>) {
    let (mut captures, mut ready) = (vec![], vec![]);
    for Job { request, answer } in jobs {
        let Request::Capture(asked) = request else { continue };
        match api::to_capture(store, &asked) {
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
