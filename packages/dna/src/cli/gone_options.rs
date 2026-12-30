//! The options that DNA has no more, each with what takes its place in the command that was typed (commands#R1369). They are
//! told by the command and the option, and never by a word that is a value.

use super::{
    names::Names,
    paging::reads_as_cursor,
    run::{valued, walk, Stop, Told},
    setting,
    steps::{self, DATUM, IDENTITY, REST, VIEW},
    Typed,
};
use crate::service::{renamed, Client};
use clap::CommandFactory;
use serde_json::{json, Value};

/// Whether the command that these words name takes an option.
pub fn takes(words: &[String], option: &str) -> bool {
    let tree = Typed::command();
    let (path, _) = walk(&tree, words);
    let at = path.iter().try_fold(&tree, |at, word| at.find_subcommand(word));
    at.is_some_and(|at| at.get_arguments().any(|arg| arg.get_long() == Some(option)))
}

pub const FULL: &str =
    "`--full` is gone: `--limit all` shows every row, `--no-truncate` cuts no text, and `--format json` has \
                    every field";

/// The placeholder for the value of an option that names a datum.
fn open_for(flag: &str) -> Option<&'static str> {
    match flag {
        "--view" => Some(VIEW),
        "--only" | "--include" => Some(DATUM),
        "--by" => Some(IDENTITY),
        _ => None,
    }
}

/// Why a text leads to no single thing here, in the words of the refusal. `None` when it was refused for something else.
pub fn why_none(stop: Stop) -> Option<String> {
    let (Stop::Refused(why) | Stop::Offered(why, _) | Stop::Misread(why, _)) = stop else {
        return None;
    };
    let is_none = [
        "not-named",
        "not-in-view",
        "several-named",
        "not-a-view",
        "removed-view",
        "not-held",
        "another-store",
    ];
    is_none
        .contains(&why["cause"].as_str()?)
        .then(|| why["message"].as_str().unwrap_or_default().to_owned())
}

/// The same of the value of an option that names a view or somebody. Nothing is said of a placeholder.
pub fn leads_nowhere(client: &Client, view: Option<&str>, flag: &str, value: &str) -> Option<String> {
    if steps::reads_open(value) {
        return None;
    }
    let names = match flag {
        "--view" => return why_none(Names::new(client, Some(value)).view_entry().err()?),
        _ if view.is_some() => Names::new(client, view),
        _ => Names::new(client, None).of_whole_store(),
    };
    why_none(names.held(value).err()?)
}

/// The refusal, which also says each of these reasons once, but for that of an empty text, which nobody typed as a name.
pub fn besides(refused: &mut Value, whys: impl IntoIterator<Item = (String, String)>) {
    let mut said = refused["message"].as_str().unwrap_or_default().to_owned();
    for (_, why) in whys.into_iter().filter(|(text, _)| !text.is_empty()) {
        if !said.contains(&why) {
            said += &format!(". Besides, {why}");
        }
    }
    refused["message"] = said.into();
}

/// The view is named once: as it was typed when each says the same, and else by a placeholder.
fn with_one_view(words: Vec<String>) -> Vec<String> {
    let end = words.iter().position(|word| word == REST).unwrap_or(words.len());
    let (mut views, mut kept, mut at) = (vec![], vec![], None);
    let mut front = words[..end].iter();
    while let Some(word) = front.next() {
        let view = match word.strip_prefix("--view=") {
            Some(view) => Some(view.to_owned()),
            None if word == "--view" => front.next().cloned(),
            None => {
                kept.push(word.clone());
                if valued().contains(word.as_str()) {
                    kept.extend(front.next().cloned());
                }
                continue;
            }
        };
        at.get_or_insert(kept.len());
        views.extend(view);
    }
    if views.len() < 2 {
        return words;
    }
    let is_one = views.windows(2).all(|two| two[0] == two[1]);
    let view = if is_one { views.remove(0) } else { steps::open(VIEW) };
    let at = at.unwrap_or(kept.len());
    kept.splice(at..at, ["--view".to_owned(), view]);
    kept.extend_from_slice(&words[end..]);
    kept
}

/// The words with a placeholder for each value of an option that leads to nothing in this store (commands#R1369), and why
/// each of them does.
fn opened(words: Vec<String>, client: &Client) -> (Vec<String>, Vec<(String, String)>) {
    let end = words.iter().position(|word| word == REST).unwrap_or(words.len());
    let is_there = |view: &String| !steps::reads_open(view) && leads_nowhere(client, None, "--view", view).is_none();
    let mut front = words[..end].iter();
    let mut named = setting::named();
    while let Some(word) = front.next() {
        match word.split_once('=') {
            Some(("--view", view)) => named = Some(view.to_owned()),
            None if word == "--view" => named = front.next().cloned(),
            _ => {}
        }
    }
    let view = named.filter(is_there);
    // `datum` goes on from a datum too, which is named as any other.
    let goes_on_from = walk(&Typed::command(), &words).0 == ["datum"];
    let open_for = |flag: &str, value: &str| match flag {
        "--cursor" if goes_on_from && !reads_as_cursor(value) => Some(DATUM),
        _ => open_for(flag),
    };
    let (mut kept, mut why) = (vec![], vec![]);
    let mut front = words[..end].iter();
    while let Some(word) = front.next() {
        let (flag, joined) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value)),
            _ => (word.as_str(), None),
        };
        let value = match joined {
            Some(value) => Some(value),
            None if valued().contains(flag) => front.next().map(String::as_str),
            None => None,
        };
        if let Some((open, value)) = value.and_then(|value| Some((open_for(flag, value)?, value))) {
            let said = leads_nowhere(client, view.as_deref(), flag, value);
            if said.is_some() || steps::reads_open(value) {
                kept.extend([flag.to_owned(), steps::open(open)]);
                why.extend(said.map(|said| (value.to_owned(), said)));
                continue;
            }
        }
        kept.push(word.clone());
        kept.extend(value.filter(|_| joined.is_none()).map(Into::into));
    }
    kept.extend_from_slice(&words[end..]);
    (kept, why)
}

/// The refusal, with a placeholder for what an option names and this store does not have, when there is one to ask.
pub fn settled(stop: Stop, client: Option<&Client>) -> Stop {
    let Stop::Misread(mut refused, next) = stop else {
        return stop;
    };
    let Told::Again(mut words, view) = *next else {
        return Stop::Misread(refused, next);
    };
    if let Some(client) = client {
        let (with_open, why) = opened(words, client);
        words = with_open;
        besides(&mut refused, why);
    }
    Stop::misread(refused, Told::Again(with_one_view(words), view))
}

/// What is said of the options that are gone among these words, and the words with what takes their place. `None` when
/// there is none that this command had.
pub fn told(words: &[String]) -> Option<Stop> {
    let end = words.iter().position(|word| word == REST).unwrap_or(words.len());
    let path = walk(&Typed::command(), words).0;
    let is_datum_alone = path == ["datum"];
    let follows = path == ["log"] && words[..end].iter().any(|word| word == "--follow");
    let (has_limit, has_cursor) = (takes(words, "limit") && !follows, takes(words, "cursor") && !follows);
    let (mut said, mut kept): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let (mut limit, mut whole) = (None, false);
    let mut front = words[..end].iter();
    while let Some(word) = front.next() {
        let (flag, joined) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_owned())),
            // The value can stand in the same word as a short option.
            _ => match word.strip_prefix("-i").filter(|rest| !rest.is_empty()) {
                Some(rest) => ("-i", Some(rest.strip_prefix('=').unwrap_or(rest).to_owned())),
                None => (word.as_str(), None),
            },
        };
        let mut value = || joined.clone().or_else(|| front.next().cloned()).unwrap_or_default();
        match flag {
            "--full" if follows => said.push(
                "`--full` is gone: `--follow` writes every field of each step, cuts nothing, and stops at no number"
                    .into(),
            ),
            "--most" | "--part" if follows => {
                value();
                said.push(format!("`{flag}` is gone, and `--follow` stops at no number"));
            }
            "--instance" | "-i" | "--voice" | "--handle" if !(path == ["view", "change"] && flag != "--voice") => {
                let new = renamed::typed(flag, words).unwrap_or_default();
                let value = value();
                let is_taken = takes(words, new.trim_start_matches('-'));
                said.push(match is_taken {
                    true => format!("`{flag}` is now `{new}`"),
                    false => format!("`{flag}` is now `{new}`, which this command does not take"),
                });
                match new {
                    _ if !is_taken => {}
                    "--all" => kept.push(new.into()),
                    _ => kept.extend([new.into(), value]),
                }
            }
            "--full" => {
                said.push(FULL.into());
                whole = true;
            }
            "--most" if has_limit => {
                said.push("`--most` is now `--limit`".into());
                limit = Some(value());
            }
            "--part" if has_cursor => match value().as_str() {
                "first" => said.push("`--part first` is gone: a list begins there without an option".into()),
                "last" => {
                    said.push("`--part last` is now `--reverse`".into());
                    kept.push("--reverse".into());
                }
                next => {
                    said.push("`--part` is now `--cursor`".into());
                    kept.extend(["--cursor".into(), next.into()]);
                }
            },
            // A search does not go on from a place.
            "--part" if has_limit => {
                value();
                said.push("`--part` is gone here: `--limit` shows more".into());
                limit.get_or_insert("all".into());
            }
            "--without-field" if takes(words, "without") => {
                said.push("`--without-field` is now `--without`".into());
                kept.extend(["--without".into(), value()]);
            }
            "--before" if is_datum_alone => {
                said.push("`--before` is now `--cursor`".into());
                kept.extend(["--cursor".into(), value()]);
            }
            flag => {
                let takes_next = joined.is_none() && valued().contains(flag);
                kept.push(word.clone());
                if takes_next {
                    kept.extend(front.next().cloned());
                }
            }
        }
    }
    said.dedup();
    if said.is_empty() {
        return None;
    }
    if whole && has_limit {
        limit.get_or_insert("all".into());
    }
    // A number that was none is not offered again.
    if let Some(limit) = limit.filter(|limit| super::paging::limit(limit).is_ok()) {
        if !kept.iter().any(|word| word == "--limit") {
            kept.extend(["--limit".into(), limit]);
        }
    }
    if whole && !kept.iter().any(|word| word == "--no-truncate") {
        kept.push("--no-truncate".into());
    }
    kept.extend_from_slice(&words[end..]);
    let refused = json!({ "cause": "not-understood", "message": said.join(". ") });
    Some(Stop::misread(refused, Told::Again(kept, None)))
}
