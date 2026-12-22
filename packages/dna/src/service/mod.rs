//! One process owns a store, and every other one asks it. It starts by itself when it is needed.

mod client;
mod door;
mod engine;
mod location;
mod server;
mod visits;

pub use client::Client;
pub use door::Door;
pub use server::serve;

pub use crate::api::Failure;
use std::{
    path::PathBuf,
    time::{Duration, SystemTime},
};

/// The largest request, in bytes.
const LARGEST: usize = 64 * 1024 * 1024;
const LONGEST_WAIT: Duration = Duration::from_secs(60);

/// Where the store is kept when nobody says: one for each person on a machine.
pub fn usual_place() -> Result<PathBuf, Failure> {
    let set = |name| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let folder = if cfg!(windows) {
        set("LOCALAPPDATA")
    } else {
        set("XDG_DATA_HOME").or_else(|| set("HOME").map(|home| home.join(".local/share")))
    };
    let folder =
        folder.ok_or_else(|| Failure::new("no-location", "say where the store is, with --store or DNA_STORE"))?;
    Ok(folder.join("dna").join("store.dna"))
}

/// Microseconds since 1970.
fn now() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    since.map_or(0, |since| i64::try_from(since.as_micros()).unwrap_or(i64::MAX))
}
