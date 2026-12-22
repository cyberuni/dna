//! The service on this machine's own address. It carries requests and holds no rules.

use super::{
    door::{keep_private, own, Door},
    engine::Engine,
    location,
};
use crate::api::{Failure, Request};
use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    net::Ipv4Addr,
    path::Path,
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

/// The largest request, in bytes.
const LARGEST: usize = 64 * 1024 * 1024;
const LONGEST_WAIT: Duration = Duration::from_secs(60);

#[derive(Clone)]
struct Service {
    engine: Engine,
    key: Arc<str>,
    used: Arc<Mutex<Instant>>,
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
    let Some(_owned) = own(&store)? else { return Ok(()) };
    keep_private(&store)?;
    let engine = Engine::start(&store)?;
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
        let used = Arc::new(Mutex::new(Instant::now()));
        let service = Service {
            engine,
            key: key.as_str().into(),
            used: used.clone(),
        };
        let app = Router::new()
            .route("/do", post(answer))
            .layer(DefaultBodyLimit::max(LARGEST))
            .with_state(service);
        Door {
            port,
            key,
            process: std::process::id(),
        }
        .put_up(&store)?;
        axum::serve(listener, app)
            .with_graceful_shutdown(unused_for(idle, used))
            .await
            .map_err(trouble)
    })
}

async fn unused_for(idle: Duration, used: Arc<Mutex<Instant>>) {
    loop {
        let quiet = used.lock().unwrap_or_else(PoisonError::into_inner).elapsed();
        match idle.checked_sub(quiet) {
            None | Some(Duration::ZERO) => return,
            Some(left) => tokio::time::sleep(left).await,
        }
    }
}

/// Compares every byte, so the time taken tells nothing about the key.
fn same(one: &[u8], other: &[u8]) -> bool {
    one.len() == other.len() && one.iter().zip(other).fold(0, |differ, (a, b)| differ | (a ^ b)) == 0
}

async fn answer(
    State(service): State<Service>,
    Query(waiting): Query<Waiting>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let key = headers
        .get(header::AUTHORIZATION)
        .map(|key| key.as_bytes())
        .unwrap_or_default();
    if !same(key, format!("Bearer {}", service.key).as_bytes()) {
        return refuse(
            StatusCode::UNAUTHORIZED,
            &Failure::new("no-key", "the request does not carry the key of the store"),
        );
    }
    let touch = || *service.used.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
    touch();
    let mut request: Request = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(error) => {
            return refuse(
                StatusCode::BAD_REQUEST,
                &Failure::new("not-understood", error.to_string()),
            )
        }
    };
    let until = tokio::time::Instant::now() + Duration::from_millis(waiting.wait).min(LONGEST_WAIT);
    let mut written = service.engine.written.clone();
    loop {
        // Marked as seen before asking, so a change made meanwhile is not missed.
        written.borrow_and_update();
        let told = service.engine.ask(request.clone()).await;
        touch();
        let nothing_yet =
            matches!(&told, Ok(told) if told.get("changes").and_then(Value::as_array).is_some_and(Vec::is_empty));
        if nothing_yet && matches!(tokio::time::timeout_at(until, written.changed()).await, Ok(Ok(()))) {
            // "now" was the moment of the first try. The next one asks from the point that was found then.
            if let (Request::Changes { after, .. }, Ok(told)) = (&mut request, &told) {
                *after = told["point"].as_str().map(String::from);
            }
            continue;
        }
        return match told {
            Ok(told) => Json(told).into_response(),
            Err(failure) => refuse(StatusCode::UNPROCESSABLE_ENTITY, &failure),
        };
    }
}

fn refuse(status: StatusCode, failure: &Failure) -> Response {
    (status, Json(failure)).into_response()
}
