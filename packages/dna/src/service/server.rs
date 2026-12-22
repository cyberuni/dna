//! The service on this machine's own address. It carries requests and holds no rules.

use super::{
    door::{keep_private, make_private, own, Door},
    engine::Engine,
    location, LARGEST, LONGEST_WAIT,
};
use crate::api::{Failure, Request};
use axum::{
    body::{to_bytes, Body},
    extract::{Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    net::Ipv4Addr,
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex, MutexGuard, PoisonError,
    },
    time::{Duration, Instant},
};
use tokio::sync::watch;

/// How long a service that stops still tells latecomers so. They then start the next one.
const GRACE: Duration = Duration::from_millis(300);
const LOOK_AGAIN: Duration = Duration::from_millis(20);

#[derive(Clone)]
struct Service {
    engine: Engine,
    key: Arc<str>,
    life: Arc<Life>,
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

/// Serves a store until nobody has used it for `idle`. Returns at once when another process already does.
pub fn serve(store: &Path, idle: Duration) -> Result<(), Failure> {
    let store = location::checked(store)?;
    let Some(_owned) = own(&store)? else {
        return Ok(());
    };
    keep_private(&store)?;
    let engine = Engine::start(&store)?;
    make_private(&store)?;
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
        let mut random = [0u8; 32];
        getrandom::fill(&mut random).map_err(|error| Failure::new("trouble", error.to_string()))?;
        let key: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        let port = listener.local_addr().map_err(trouble)?.port();
        let used = Use {
            last: Instant::now(),
            taken: 0,
        };
        let life = Arc::new(Life {
            use_of: Mutex::new(used),
            leaving: watch::channel(false).0,
        });
        let erasing = engine.erasing.clone();
        let service = Service {
            engine,
            key: key.as_str().into(),
            life: life.clone(),
        };
        let app = Router::new()
            .route("/do", post(answer))
            .route("/leave", post(leave))
            .with_state(service);
        Door::new(port, key).put_up(&store)?;
        let place = store.clone();
        let until_unused = async move {
            unused(&life, &erasing, idle).await;
            Door::take_down(&place);
            tokio::time::sleep(GRACE).await;
        };
        axum::serve(listener, app)
            .with_graceful_shutdown(until_unused)
            .await
            .map_err(trouble)
    })
}

/// Waits until the service was unused for so long with no erasure left to finish, or until it is told to leave.
async fn unused(life: &Life, erasing: &AtomicBool, idle: Duration) {
    let mut leaving = life.leaving.subscribe();
    loop {
        let left = idle.saturating_sub(life.now().last.elapsed()).max(LOOK_AGAIN);
        if tokio::time::timeout(left, leaving.wait_for(|leaving| *leaving))
            .await
            .is_ok()
        {
            return;
        }
        let is_erasing = erasing.load(Ordering::SeqCst);
        life.leave(|used| used.taken == 0 && used.last.elapsed() >= idle && !is_erasing);
    }
}

/// Compares every byte, so the time taken tells nothing about the key.
fn same(one: &[u8], other: &[u8]) -> bool {
    one.len() == other.len() && one.iter().zip(other).fold(0, |differ, (a, b)| differ | (a ^ b)) == 0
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
}

/// A newer DNA asks this one to make room (R506).
async fn leave(State(service): State<Service>, headers: HeaderMap) -> Response {
    if let Err(refusal) = service.admits(&headers) {
        return refusal;
    }
    service.life.leave(|_| true);
    Json(json!({})).into_response()
}

// Everything before the body is read happens before the client sends it, so a request refused here did nothing.
async fn answer(
    State(service): State<Service>,
    Query(waiting): Query<Waiting>,
    headers: HeaderMap,
    body: Body,
) -> Response {
    if let Err(refusal) = service.admits(&headers) {
        return refusal;
    }
    let length = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|length| length.to_str().ok())
        .and_then(|length| length.parse::<usize>().ok());
    if length.is_some_and(|length| length > LARGEST) {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, &Failure::too_large(LARGEST));
    }
    let Some(_taken) = service.life.take() else {
        let failure = Failure::new("leaving", "this service is stopping, and the next one answers");
        return refuse(StatusCode::SERVICE_UNAVAILABLE, &failure);
    };
    let Ok(body) = to_bytes(body, LARGEST).await else {
        return refuse(StatusCode::PAYLOAD_TOO_LARGE, &Failure::too_large(LARGEST));
    };
    let request: Request = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(error) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                &Failure::new("not-understood", error.to_string()),
            )
        }
    };
    match until_changed(&service, request, Duration::from_millis(waiting.wait).min(LONGEST_WAIT)).await {
        Ok(told) => Json(told).into_response(),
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
