//! The service on this machine's own address. It carries requests and holds no rules.

use super::{
    door::Left,
    door::{keep_private, make_private, own, same, Door},
    elsewhere::{self, shares_its_log},
    engine::{moved_just_now, not_opened, opens, Copying, Engine, Opens},
    listed, location,
    location::Kept,
    visits::Visits,
    LARGEST, LONGEST_WAIT, LOOK_AGAIN,
};
use crate::{
    api::renamed,
    api::{Failure, Request},
    browse,
    sqlite::OpenRefusal,
};
use axum::{
    body::{to_bytes, Body},
    extract::{Path as InPath, Query, State},
    http::{header, HeaderMap, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    future::IntoFuture,
    net::Ipv4Addr,
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex, MutexGuard, PoisonError,
    },
    time::{Duration, Instant},
};
use tokio::sync::watch;

/// How long an unused service goes on when its file was deleted for good. It is the last that holds the data, so somebody
/// who deleted the file by mistake still gets an answer that says so (D156).
const ONCE_DELETED: Duration = Duration::from_secs(5 * 60);

/// How long a service that stops still tells latecomers so. They then start the next one.
const GRACE: Duration = Duration::from_millis(300);

/// How long a service that ends waits for a program that does not finish what it sends, or does not take its answer, such as
/// one that a person suspended. Whoever asks next waits for that service to end, so it is much shorter than they wait.
const UNFINISHED: Duration = Duration::from_secs(3);

/// How often a service looks whether its file is still at its place.
const LOOK_FOR_THE_FILE: Duration = Duration::from_secs(1);

#[derive(Clone)]
struct Service {
    engine: Engine,
    key: Arc<str>,
    life: Arc<Life>,
    port: u16,
    file: Arc<Kept>,
    visits: Arc<Visits>,
    /// How many wait to be told that everything is answered, once they asked the service to end.
    waiting: Arc<AtomicUsize>,
}

/// Knows when nobody needs the service any more.
struct Life {
    use_of: Mutex<Use>,
    leaving: watch::Sender<bool>,
}

struct Use {
    last: Instant,
    /// Requests that were taken and not answered yet, those that wait for a change included.
    taken: usize,
}

struct Taken(Arc<Life>);

/// Takes one off a count when it is dropped, also when the one that asked is gone before it is answered.
struct Counted(Arc<AtomicUsize>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Life {
    fn now(&self) -> MutexGuard<'_, Use> {
        self.use_of.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes a request, unless the service is stopping. After that, nothing new is done.
    fn take(self: &Arc<Self>) -> Option<Taken> {
        let mut used = self.now();
        if *self.leaving.borrow() {
            return None;
        }
        used.taken += 1;
        Some(Taken(self.clone()))
    }

    /// Counts something that a service must not leave behind, unless it is stopping.
    fn stay_for(&self, count: &AtomicUsize) -> bool {
        let _used = self.now();
        !*self.leaving.borrow() && {
            count.fetch_add(1, Ordering::SeqCst);
            true
        }
    }

    /// Returns so long after the service began to stop.
    async fn has_left_for(&self, long: Duration) {
        let mut leaving = self.leaving.subscribe();
        // It fails only when nothing can stop the service any more, because it is gone.
        let _ = leaving.wait_for(|leaving| *leaving).await;
        tokio::time::sleep(long).await;
    }

    /// Stops taking requests, when `may` says so of the use at this moment.
    fn leave(&self, may: impl FnOnce(&Use) -> bool) -> bool {
        let used = self.now();
        may(&used) && {
            self.leaving.send_replace(true);
            true
        }
    }
}

impl Drop for Taken {
    fn drop(&mut self) {
        let mut used = self.0.now();
        used.taken -= 1;
        used.last = Instant::now();
    }
}

#[derive(Deserialize)]
struct Waiting {
    /// How long to wait for the next change when there is none yet, in milliseconds.
    #[serde(default)]
    wait: u64,
}

#[derive(Deserialize)]
struct Leaving {
    /// Stay as long as a copy is being made. Without it, that copy ends as one that cannot be finished.
    #[serde(default)]
    after_copies: bool,
    /// Whoever asks has found the file of the store under another name.
    #[serde(default)]
    is_elsewhere: bool,
}

/// Serves a store until nobody has used it for `idle`. Returns at once when another process already does.
pub fn serve(store: &Path, idle: Duration) -> Result<(), Failure> {
    let store = location::checked(store)?;
    let Some(owned) = own(&store)? else {
        return Ok(());
    };
    // Only the system lets go of it, when it has closed the files of the store too. The next service would share them.
    std::mem::forget(owned);
    // Known before anything is looked at. A store that is moved away meanwhile gets no new one in its place.
    let is_new = !store.exists();
    // First, because it changes what is in the file.
    elsewhere::make_way(&store)?;
    let mut log = elsewhere::own_log(&store)?;
    // What is found out of the file and the log counts for the file as it is now.
    let judge = || {
        (
            location::written(&store),
            opens(&store).and_then(|how| shares_its_log(&store).map(|()| how)),
        )
    };
    // Before there is a new file, because SQLite removes a log that is beside an empty one.
    let (mut judged, mut how) = judge();
    if how.is_ok() && is_new {
        keep_private(&store)?;
    } else if how.is_ok() && !store.exists() {
        Door::says_moved(&store);
        return Err(moved_just_now(&store));
    }
    // Before the store is opened, so that a file that takes its place meanwhile is noticed.
    let mut file = Arc::new(Kept::of(&store));
    // Before the store is opened, so that an update sees every store that may get a newer form (D115).
    listed::add(&store);
    let (mut tries, since) = (0, Instant::now());
    let engine = loop {
        // The service of another name of the file can have put its own log there. Then this log fits no more.
        let is_as_judged = || judged.is_none() || location::written(&store) == judged;
        let is_tried = how.is_ok();
        match how.and_then(|how| Engine::start(&store, &file, how, &is_as_judged)) {
            // Others opened it at the same moment. Once they let go, each waits for another time.
            Err(failure)
                if ((is_tried && failure.cause == "in-use") || !is_as_judged())
                    && since.elapsed() < Duration::from_secs(8) =>
            {
                tries += 1;
                std::thread::sleep(
                    LOOK_AGAIN * (std::process::id().wrapping_mul(2_654_435_761_u32.wrapping_mul(tries) | 1) >> 28),
                );
                drop(log.take());
                elsewhere::make_way(&store)?;
                log = elsewhere::own_log(&store)?;
                (judged, how) = judge();
                file = Arc::new(Kept::of(&store));
            }
            // It is too late to try once more.
            Err(failure) if !is_as_judged() => break Err(as_it_is_now(&store, failure, || judge().1)),
            started => break started,
        }
    }
    .inspect_err(|failure| {
        if !is_new && !store.exists() {
            Door::says_moved(&store);
        }
        // After any other trouble it may have a newer form.
        if failure.cause != "trouble" {
            listed::remove(&store);
        }
    })?;
    // One that was only made now is locked now. The system lets go of either when this process has ended.
    let own = log.filter(|log| elsewhere::is_at(log, &super::door::beside(&store, "-wal")));
    std::mem::forget(match own {
        None => elsewhere::own_log(&store)?,
        own => own,
    });
    let is_raised = engine.is_raised;
    serve_with(engine, file, &store, idle)?;
    // The entry of a store that got a newer form stays until its next service ends. No process owns it, so it does not
    // count as running.
    if !is_raised {
        listed::remove(&store);
    }
    Ok(())
}

/// What to say of a store whose file was written since it was judged. A file and a log that did not fit each other then are
/// not damaged, and a person who is told so may put an old backup over a store that is whole.
fn as_it_is_now(store: &Path, failure: Failure, judge: impl FnOnce() -> Result<Opens, Failure>) -> Failure {
    match failure.cause {
        "damaged" | "leftovers" => match judge() {
            Err(failure) => failure,
            Ok(_) => not_opened(store, OpenRefusal::InUse),
        },
        _ => failure,
    }
}

fn serve_with(engine: Engine, file: Arc<Kept>, store: &Path, idle: Duration) -> Result<(), Failure> {
    make_private(store)?;
    let trouble = |error: std::io::Error| Failure::new("trouble", error.to_string());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(trouble)?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(trouble)?;
        let key = random().map_err(|error| Failure::new("trouble", error.to_string()))?;
        let port = listener.local_addr().map_err(trouble)?.port();
        let used = Use {
            last: Instant::now(),
            taken: 0,
        };
        let life = Arc::new(Life {
            use_of: Mutex::new(used),
            leaving: watch::channel(false).0,
        });
        let (erasing, copying) = (engine.erasing.clone(), engine.copying.clone());
        let door = Door::new(port, key.clone(), engine.mark.clone());
        let ending = engine.clone();
        let service = Service {
            engine,
            key: key.as_str().into(),
            life: life.clone(),
            port,
            file: file.clone(),
            visits: Arc::default(),
            waiting: Arc::default(),
        };
        let (left, waiting) = (life.clone(), service.waiting.clone());
        let app = Router::new()
            .route("/do", post(answer))
            .route("/leave", post(leave))
            .route("/open", post(open))
            .route("/open/{ticket}", get(enter))
            .fallback(get(page))
            .with_state(service);
        door.put_up(store, || file.is_still_there() == Some(true))?;
        let (kept, watched) = (file.clone(), ending.watched.clone());
        // The files beside the store can be replaced while it stays, by a move that is undone. Nobody finds this service
        // then, and the next one waits for it.
        let is_lost = move |store: &Path| {
            kept.is_moved()
                || watched.was_lost()
                || !watched.is_shared()
                || (kept.is_still_there() == Some(true) && !Door::is_mine(store))
        };
        let (place, used) = (store.to_owned(), file.clone());
        let being_copied = copying.now.clone();
        // From when on nobody is waited for any more. Everything that was taken is answered then.
        let is_overdue = async move {
            left.has_left_for(GRACE).await;
            let count = |count: &AtomicUsize| count.load(Ordering::SeqCst);
            while left.now().taken > 0 || count(&waiting) > 0 || count(&being_copied) > 0 {
                tokio::time::sleep(LOOK_AGAIN).await;
            }
            tokio::time::sleep(UNFINISHED).await;
        };
        let until_unused = async move {
            tokio::select! {
                () = unused(&life, &erasing, &copying, idle, || used.is_deleted()) => {}
                () = lost_its_place(&life, &copying, || is_lost(&place)) => {}
            }
            // A copy that is being made ends as one that cannot be finished, and is cleared up (R506).
            copying.end.store(true, Ordering::SeqCst);
            while copying.now.load(Ordering::SeqCst) > 0 {
                tokio::time::sleep(LOOK_AGAIN).await;
            }
            tokio::time::sleep(GRACE).await;
        };
        let serves = axum::serve(listener, app).with_graceful_shutdown(until_unused);
        tokio::select! {
            ended = serves.into_future() => ended.map_err(trouble)?,
            () = is_overdue => {}
        }
        // Everything is answered, so this is the last that is written. When it fails, the door stays, as after a crash.
        // The log of a file that was deleted can be all that is left of the newest captures.
        let is_only_log = file.is_deleted() && file.is_still_there().is_none();
        let is_empty = ending.end(!is_only_log).await;
        // A store that is back already can be moved away again before its next service starts. One that was moved with its
        // log has all of it there, also when nothing was put into the file.
        if !is_only_log && (file.is_still_there().is_none() || file.was_moved()) {
            Door::leave(store, Left::Moved);
        } else if is_empty {
            Door::take_down(store);
        }
        Ok(())
    })
}

/// Waits until the service was unused for so long with no erasure or copy left to finish, or until it is told to leave.
/// When its file is deleted, it is unused sooner.
async fn unused(life: &Life, erasing: &AtomicBool, copying: &Copying, idle: Duration, is_deleted: impl Fn() -> bool) {
    let mut leaving = life.leaving.subscribe();
    let sooner = idle.min(ONCE_DELETED);
    loop {
        let unused = life.now().last.elapsed();
        // The file is looked at once it matters, and then again as often.
        let left = match unused < sooner {
            true => sooner - unused,
            false => idle.saturating_sub(unused).clamp(LOOK_AGAIN, ONCE_DELETED),
        };
        if tokio::time::timeout(left, leaving.wait_for(|leaving| *leaving))
            .await
            .is_ok()
        {
            return;
        }
        let long = if is_deleted() { sooner } else { idle };
        let is_busy = || erasing.load(Ordering::SeqCst) || copying.now.load(Ordering::SeqCst) > 0;
        life.leave(|used| used.taken == 0 && used.last.elapsed() >= long && !is_busy());
    }
}

/// Waits until the file of the store was moved away, or another program wrote into it, and then has the service end. It
/// waits for a copy, which would be cut short.
async fn lost_its_place(life: &Life, copying: &Copying, is_lost: impl Fn() -> bool) {
    while !(is_lost() && life.leave(|_| copying.now.load(Ordering::SeqCst) == 0)) {
        tokio::time::sleep(LOOK_FOR_THE_FILE).await;
    }
}

impl Service {
    fn admits(&self, headers: &HeaderMap) -> Result<(), Response> {
        let key = headers.get(header::AUTHORIZATION).map(|key| key.as_bytes());
        if same(key.unwrap_or_default(), format!("Bearer {}", self.key).as_bytes()) {
            return Ok(());
        }
        let failure = Failure::new("no-key", "the request does not carry the key of the store");
        Err(refuse(StatusCode::UNAUTHORIZED, &failure))
    }

    /// The browser asked for this address by its number. A name that leads here belongs to another web page.
    fn is_asked_here(&self, headers: &HeaderMap) -> bool {
        let here = format!("127.0.0.1:{}", self.port);
        headers
            .get(header::HOST)
            .is_some_and(|host| host.as_bytes() == here.as_bytes())
    }

    /// The next service finds the store at its new place, or tells that it was moved.
    fn leaves_a_moved_store(&self) -> bool {
        self.file.is_moved() && self.life.leave(|_| self.engine.copying.now.load(Ordering::SeqCst) == 0)
    }

    fn cookie(&self) -> String {
        // Every port of a machine shares its cookies, so the name tells the services apart.
        format!("dna-{}", self.port)
    }

    fn is_visited(&self, headers: &HeaderMap) -> bool {
        let name = self.cookie();
        let cookies = headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|all| all.to_str().ok());
        let mut pairs = cookies
            .flat_map(|all| all.split(';'))
            .filter_map(|one| one.trim().split_once('='));
        self.is_asked_here(headers) && pairs.any(|(known, session)| known == name && self.visits.has(session))
    }

    /// A page of the dashboard sends the origin it came from, and another page on this machine cannot claim it.
    fn is_the_dashboard(&self, headers: &HeaderMap) -> bool {
        let here = format!("http://127.0.0.1:{}", self.port);
        let from_here = headers
            .get(header::ORIGIN)
            .is_some_and(|origin| origin.as_bytes() == here.as_bytes());
        from_here && self.is_visited(headers)
    }
}

/// A new secret of 256 bits.
pub(super) fn random() -> Result<String, getrandom::Error> {
    let mut random = [0u8; 32];
    getrandom::fill(&mut random)?;
    Ok(random.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Gives an address that opens the dashboard once.
async fn open(State(service): State<Service>, headers: HeaderMap) -> Response {
    if let Err(refusal) = service.admits(&headers) {
        return refusal;
    }
    // Someone is about to come, so the service does not stop now.
    let Some(_taken) = service.life.take() else {
        return leaving();
    };
    if service.leaves_a_moved_store() {
        return leaving();
    }
    // The dashboard could show nothing. To ask whether a service answers, this answer is as good as any (R572).
    if service.file.is_still_there().is_none() {
        return refuse(StatusCode::UNPROCESSABLE_ENTITY, &service.file.gone());
    }
    match service.visits.ticket() {
        Ok(ticket) => {
            Json(json!({ "address": format!("http://127.0.0.1:{}/open/{ticket}", service.port) })).into_response()
        }
        Err(error) => refuse(
            StatusCode::INTERNAL_SERVER_ERROR,
            &Failure::new("trouble", error.to_string()),
        ),
    }
}

async fn enter(State(service): State<Service>, InPath(ticket): InPath<String>, headers: HeaderMap) -> Response {
    let session = service
        .is_asked_here(&headers)
        .then(|| service.visits.enter(&ticket))
        .flatten();
    let Some(session) = session else {
        return shown(StatusCode::FORBIDDEN, &browse::CLOSED);
    };
    let cookie = format!("{}={session}; Path=/; HttpOnly; SameSite=Strict", service.cookie());
    let mut to = (
        StatusCode::SEE_OTHER,
        [(header::LOCATION, "/".to_owned()), (header::SET_COOKIE, cookie)],
    )
        .into_response();
    guard(&mut to);
    to
}

async fn page(State(service): State<Service>, uri: Uri, headers: HeaderMap) -> Response {
    if !service.is_visited(&headers) {
        return shown(StatusCode::FORBIDDEN, &browse::CLOSED);
    }
    match browse::file(uri.path()) {
        Some(file) => shown(StatusCode::OK, file),
        None => shown(StatusCode::NOT_FOUND, &browse::CLOSED),
    }
}

fn shown(status: StatusCode, file: &browse::File) -> Response {
    let mut shown = (status, [(header::CONTENT_TYPE, file.kind)], file.text).into_response();
    guard(&mut shown);
    shown
}

/// Nothing but the dashboard's own files runs, nothing leaves this machine, and no other page can hold it.
fn guard(response: &mut Response) {
    const RULES: &str = "default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self'; \
         base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
    let headers = response.headers_mut();
    for (name, value) in [
        (header::CONTENT_SECURITY_POLICY, RULES),
        (header::X_FRAME_OPTIONS, "DENY"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::CACHE_CONTROL, "no-store"),
    ] {
        headers.insert(name, header::HeaderValue::from_static(value));
    }
}

/// The current program is to take the place of this one, or a person or an update stops it (R553). It is told once
/// everything that was taken is answered.
async fn leave(State(service): State<Service>, Query(asked): Query<Leaving>, headers: HeaderMap) -> Response {
    if let Err(refusal) = service.admits(&headers) {
        return refusal;
    }
    // It can be back at its place already when this is read.
    if asked.is_elsewhere {
        service.file.is_found_elsewhere();
    }
    let copying = &service.engine.copying;
    let is_copying = || copying.now.load(Ordering::SeqCst) > 0;
    if !service.life.leave(|_| !(asked.after_copies && is_copying())) {
        let failure = Failure::new("copying", "this service is making a copy");
        return refuse(StatusCode::CONFLICT, &failure);
    }
    service.waiting.fetch_add(1, Ordering::SeqCst);
    let _counted = Counted(service.waiting.clone());
    while service.life.now().taken > 0 || is_copying() {
        tokio::time::sleep(LOOK_AGAIN).await;
    }
    let erasing = service.engine.is_erasing().await;
    let ended = copying.ended.lock().unwrap_or_else(PoisonError::into_inner);
    let ended: Vec<_> = ended.iter().map(|place| place.to_string_lossy()).collect();
    Json(json!({ "erasing": erasing, "copies_ended": ended })).into_response()
}

fn leaving() -> Response {
    let failure = Failure::new("leaving", "this service is stopping, and the next one answers");
    refuse(StatusCode::SERVICE_UNAVAILABLE, &failure)
}

// Everything before the body is read happens before the client sends it, so a request refused here did nothing.
async fn answer(
    State(service): State<Service>,
    Query(waiting): Query<Waiting>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    let from_dashboard = service.is_the_dashboard(&headers);
    if !from_dashboard {
        if let Err(refusal) = service.admits(&headers) {
            return refusal;
        }
    }
    let length = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|length| length.to_str().ok())
        .and_then(|length| length.parse::<usize>().ok());
    if length.is_some_and(|length| length > LARGEST) {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, &Failure::too_large(LARGEST));
    }
    let Some(_taken) = service.life.take() else {
        return leaving();
    };
    if service.leaves_a_moved_store() {
        return leaving();
    }
    // Another file is at the place of the store now, so this service must not answer for it (R724).
    match service.file.is_still_there() {
        Some(true) => {}
        Some(false) => {
            service.life.leave(|_| true);
            return leaving();
        }
        None => return refuse(StatusCode::UNPROCESSABLE_ENTITY, &service.file.gone()),
    }
    let body = tokio::select! {
        body = to_bytes(body, LARGEST) => body,
        // Nothing of it was done.
        () = service.life.has_left_for(UNFINISHED) => return leaving(),
    };
    let Ok(body) = body else {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, &Failure::too_large(LARGEST));
    };
    let request: Request = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(error) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                &Failure::new("not-understood", renamed::told(error.to_string())),
            )
        }
    };
    if from_dashboard && matches!(request, Request::Copy(_)) {
        let failure = Failure::new("not-allowed", "a copy is made from the command line, not from the GUI");
        return refuse(StatusCode::FORBIDDEN, &failure);
    }
    if matches!(request, Request::Copy(_)) && !service.life.stay_for(&service.engine.copying.now) {
        return leaving();
    }
    let changes = request.changes_the_store();
    // What was written is in the file that was moved, when that is all that happened.
    let is_kept = || match service.file.is_still_there() {
        Some(is_it) => is_it,
        None => service.file.is_moved(),
    };
    let told = until_changed(&service, request, Duration::from_millis(waiting.wait).min(LONGEST_WAIT)).await;
    if changes && told.is_ok() && !is_kept() {
        let failure = Failure::new("result-not-known", "the file of the store was replaced meanwhile");
        return refuse(StatusCode::UNPROCESSABLE_ENTITY, &failure);
    }
    match told {
        Ok(told) => Json(told).into_response(),
        // Another program wrote into the file. Nothing was done, and the next service looks at what is there.
        Err(failure) if failure.cause == "leaving" => {
            service.life.leave(|_| true);
            refuse(StatusCode::SERVICE_UNAVAILABLE, &failure)
        }
        Err(failure) => refuse(StatusCode::UNPROCESSABLE_ENTITY, &failure),
    }
}

async fn until_changed(service: &Service, mut request: Request, wait: Duration) -> Result<Value, Failure> {
    let until = tokio::time::Instant::now() + wait;
    let mut written = service.engine.written.clone();
    let mut leaving = service.life.leaving.subscribe();
    loop {
        // Marked as seen before asking, so a change made meanwhile is not missed.
        written.borrow_and_update();
        let told = service.engine.ask(request.clone()).await?;
        let nothing_yet = told.get("changes").and_then(Value::as_array).is_some_and(Vec::is_empty);
        let Request::Changes { after, .. } = &mut request else {
            return Ok(told);
        };
        if !nothing_yet {
            return Ok(told);
        }
        // "now" was the moment of the first try. The next one asks from the point that was found then.
        *after = told["point"].as_str().map(String::from);
        tokio::select! {
            changed = written.changed() => if changed.is_err() { return Ok(told) },
            _ = leaving.wait_for(|leaving| *leaving) => return Ok(told),
            () = tokio::time::sleep_until(until) => return Ok(told),
        }
    }
}

fn refuse(status: StatusCode, failure: &Failure) -> Response {
    (status, Json(failure)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_service_that_makes_a_copy_does_not_stop_for_lack_of_use() {
        let life = Life {
            use_of: Mutex::new(Use {
                last: Instant::now(),
                taken: 0,
            }),
            leaving: watch::channel(false).0,
        };
        let (erasing, copying) = (AtomicBool::new(false), Copying::default());
        assert!(life.stay_for(&copying.now));
        let stops = || unused(&life, &erasing, &copying, Duration::ZERO, || false);
        let waited = tokio::time::timeout(Duration::from_millis(500), stops()).await;
        assert!(waited.is_err(), "R570: it goes on");
        copying.now.store(0, Ordering::SeqCst);
        let waited = tokio::time::timeout(Duration::from_secs(5), stops()).await;
        assert!(waited.is_ok(), "R570: it stops once the copy ended");
        assert!(!life.stay_for(&copying.now), "R553: no copy is begun any more");
    }

    /// The clock stands still while anything runs, and jumps to the next moment that something waits for.
    #[tokio::test(start_paused = true)]
    async fn a_wait_that_is_longer_than_a_minute_ends_after_a_minute() {
        let folder = tempfile::tempdir().unwrap();
        let store = folder.path().join("a.dna");
        std::fs::File::create(&store).unwrap();
        let file = Arc::new(Kept::of(&store));
        let engine = Engine::start(&store, &file, Opens::AsItIs, &|| true).unwrap();
        let used = Use {
            last: Instant::now(),
            taken: 0,
        };
        let service = Service {
            engine,
            key: "key".into(),
            life: Arc::new(Life {
                use_of: Mutex::new(used),
                leaving: watch::channel(false).0,
            }),
            port: 1,
            file,
            visits: Arc::default(),
            waiting: Arc::default(),
        };
        for (asked, waits) in [(600, 60), (61, 60), (59, 59)] {
            let mut headers = HeaderMap::new();
            headers.insert(header::HOST, "127.0.0.1:1".parse().unwrap());
            headers.insert(header::AUTHORIZATION, "Bearer key".parse().unwrap());
            let since = tokio::time::Instant::now();
            let answered = answer(
                State(service.clone()),
                Query(Waiting { wait: asked * 1000 }),
                headers,
                Body::from(r#"{"do":"changes","after":"now"}"#),
            )
            .await;
            assert_eq!(answered.status(), StatusCode::OK, "R546");
            assert_eq!(since.elapsed().as_secs(), waits, "R546: {asked}");
            let told = to_bytes(answered.into_body(), LARGEST).await.unwrap();
            let told: Value = serde_json::from_slice(&told).unwrap();
            assert_eq!(told["changes"], json!([]), "R546");
        }
    }

    /// Whether a service that nobody asked for so long stops within a moment.
    async fn stops(unused_for: Duration, taken: usize, erasing: bool, is_deleted: bool) -> bool {
        let used = Use {
            last: Instant::now().checked_sub(unused_for).unwrap(),
            taken,
        };
        let life = Life {
            use_of: Mutex::new(used),
            leaving: watch::channel(false).0,
        };
        let (erasing, copying) = (AtomicBool::new(erasing), Copying::default());
        let hour = Duration::from_secs(60 * 60);
        let ends = unused(&life, &erasing, &copying, hour, || is_deleted);
        tokio::time::timeout(Duration::from_millis(300), ends).await.is_ok()
    }

    #[tokio::test]
    async fn a_service_whose_file_is_deleted_is_unused_sooner() {
        let (short, long) = (Duration::from_secs(4 * 60), Duration::from_millis(5 * 60 * 1000 - 100));
        assert!(stops(long, 0, false, true).await, "R1101");
        assert!(!stops(long, 0, false, false).await, "R503");
        assert!(!stops(short, 0, false, true).await, "R1101");
        // Somebody waits for a change, or an erasure is not done.
        assert!(!stops(long, 1, false, true).await, "R1101");
        assert!(!stops(long, 0, true, true).await, "R504");
        let hour = Duration::from_millis(60 * 60 * 1000 - 100);
        assert!(stops(hour, 0, false, false).await, "R503");
    }

    /// The service of another name of the file put its own log there, after this log was judged and before it was read.
    /// There was no time left to try again.
    ///
    /// copy#R1113
    #[cfg(unix)]
    #[tokio::test]
    async fn a_file_that_was_written_since_it_was_judged_is_not_called_damaged() {
        let folder = tempfile::tempdir().unwrap();
        let [ours, theirs] = ["a.dna", "b.dna"].map(|name| folder.path().join(name));
        let log = |store: &Path| super::super::door::beside(store, "-wal");
        keep_private(&theirs).unwrap();
        let other = Engine::start(&theirs, &Arc::new(Kept::of(&theirs)), Opens::AsItIs, &|| true).unwrap();
        let say = async |text: String| {
            let new = json!({ "do": "new-view", "name": text, "by": "Ada", "name_new": true });
            other.ask(serde_json::from_value(new).unwrap()).await.unwrap();
        };
        say("before".into()).await;
        std::fs::copy(&theirs, &ours).unwrap();
        std::fs::copy(log(&theirs), log(&ours)).unwrap();
        assert!(opens(&ours).is_ok(), "the log fits the file");
        // So much that the parts of the store are not where the older log has them.
        for at in 0..20 {
            say(format!("{at} {}", "x".repeat(20_000))).await;
        }
        assert!(other.end(true).await);
        std::fs::copy(&theirs, &ours).unwrap();

        let start = |is_as_judged| Engine::start(&ours, &Arc::new(Kept::of(&ours)), Opens::AsItIs, &|| is_as_judged);
        let failure = start(false).err().unwrap();
        assert_eq!(failure.cause, "damaged", "{}", failure.message);
        let told = as_it_is_now(&ours, failure.clone(), || opens(&ours));
        assert_eq!(told.cause, "leftovers", "{}", told.message);
        assert!(
            told.message.contains(&log(&ours).display().to_string()),
            "{}",
            told.message
        );
        // The file changed once more, and nothing is known to be wrong with it now.
        assert_eq!(as_it_is_now(&ours, failure, || Ok(Opens::AsItIs)).cause, "in-use");
        // Nothing was done to either file.
        std::fs::remove_file(log(&ours)).unwrap();
        assert!(opens(&ours).is_ok());
        assert!(std::fs::read(&ours).unwrap() == std::fs::read(&theirs).unwrap());
    }
}
