//! One process owns a store, and every other one asks it. It starts by itself when it is needed.

mod client;
mod control;
mod door;
mod elsewhere;
mod engine;
mod listed;
mod location;
pub mod processes;
mod program;
mod server;
mod visits;

/// Whether there is a word in a text, as a question for words reads it.
pub use crate::api::{
    do_not_exist, field_named_by, for_a_reader, renamed, reserved, why_no_fact, why_no_field_name, A_FIELD_NAME,
    MOST_USED, NO_VIEW_YET,
};
pub use crate::ask::moment::{format as date_time_text, parse as date_time};
pub use crate::ask::words::{caseless, has_word};

pub use client::{Client, Refused, Trial};
pub use control::Renewal;
pub use door::Door;
pub use listed::{above, known_above, running};
pub use program::{is_installed, is_newer, own_folder, place, version, Program};
pub use server::serve;

pub use crate::api::Failure;
use std::{
    path::PathBuf,
    time::{Duration, SystemTime},
};

/// The largest request, in bytes.
const LARGEST: usize = 64 * 1024 * 1024;
const LONGEST_WAIT: Duration = Duration::from_secs(60);

/// How long a service has to answer, to end, or to start.
pub const SOON: Duration = Duration::from_secs(20);

/// How often a service that is about to change is looked at again.
const LOOK_AGAIN: Duration = Duration::from_millis(20);

/// Whether a text is a word of the starting vocabulary as it is written where only such words stand, as in a role.
pub fn is_a_word(text: &str) -> bool {
    crate::datum::vocabulary::plainly(text).is_some()
}

/// Whether a text is the name of a word of DNA, with its prefix.
pub fn is_named_so(text: &str) -> bool {
    crate::datum::vocabulary::named(text).is_some()
}

/// The name of the word of DNA that a text is without its prefix, in any letter case, such as `dna:name` for `Name`.
pub fn word_without_prefix(given: &str) -> Option<&'static str> {
    use crate::datum::vocabulary as v;
    let text = caseless(given.trim()).replace(['-', ' '], "_");
    v::plainly(&text)
        .map(v::named_as)
        .or_else(|| renamed::word(&caseless(given.trim())))
}

/// Whether a text has the form of a name of DNA, which nobody gives to anything (store#R1279).
pub fn is_reserved(text: &str) -> bool {
    crate::datum::vocabulary::is_reserved(text)
}

pub fn refused(cause: &str, message: impl Into<String>) -> Refused {
    serde_json::json!({ "cause": cause, "message": message.into() })
}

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

/// Closes every file that this process was given by the one that started it, other than its input, output, and errors. A
/// service goes on for an hour, and a script that reads from a pipe waits until everybody who can write to it has ended.
/// Only for a process that has opened no file by itself yet.
#[cfg(unix)]
pub fn lets_go_of_what_it_was_given() {
    let open = std::fs::read_dir("/dev/fd").into_iter().flatten().flatten();
    let numbers = open.filter_map(|file| file.file_name().to_str()?.parse::<i32>().ok());
    // All of them are read first. One is that of the list itself, which is closed by then.
    let given: Vec<_> = numbers.filter(|number| *number > 2).collect();
    for number in given {
        let _ = nix::unistd::close(number);
    }
}

/// Not done on Windows, which DNA does not support yet (D116).
#[cfg(not(unix))]
pub fn lets_go_of_what_it_was_given() {}

/// Microseconds since 1970.
fn now() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    since.map_or(0, |since| i64::try_from(since.as_micros()).unwrap_or(i64::MAX))
}
