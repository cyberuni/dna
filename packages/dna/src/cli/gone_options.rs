//! The options that DNA has no more, each with what takes its place in the command that was typed (commands#R1369). They are
//! told by the command and the option, and never by a word that is a value.

use super::{
    names::Names,
    run::{valued, walk, Stop, Told},
    setting,
    steps::{self, DATUM, IDENTITY, REST, VIEW},
    Typed,
};
use crate::service::{renamed, Client};
use clap::CommandFactory;
use serde_json::json;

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

/// What a view, or somebody, that an option names leads to nothing for, in the words of the refusal.
fn why_none(client: &Client, view: Option<&str>, flag: &str, value: &str) -> Option<String> {
    let refused = match flag {
        "--view" => Names::new(client, Some(value)).view_entry().err()?,
        _ => {
            let names = Names::new(client, view);
            let names = if view.is_some() { names } else { names.of_whole_store() };
            names.datum(value).err()?
        }
    };
    let (Stop::Refused(why) | Stop::Offered(why, _) | Stop::Misread(why, _)) = refused else {
        return None;
    };
    let is_none = [
        "not-named",
        "not-in-view",
        "several-named",
        "not-a-view",
        "removed-view",
        "not-held",
    ];
    is_none
        .contains(&why["cause"].as_str()?)
        .then(|| why["message"].as_str().unwrap_or_default().to_owned())
}

/// The words with a placeholder for each value of an option that leads to nothing in this store (commands#R1369), and why
/// each of them does.
fn opened(words: Vec<String>, client: &Client) -> (Vec<String>, Vec<String>) {
    let end = words.iter().position(|word| word == REST).unwrap_or(words.len());
    let is_there = |view: &String| why_none(client, None, "--view", view).is_none();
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
    let (mut kept, mut why): (Vec<String>, Vec<String>) = (vec![], vec![]);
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
        let none = open_for(flag).zip(value);
        let none = none.and_then(|(open, value)| Some((open, why_none(client, view.as_deref(), flag, value)?)));
        if let Some((open, said)) = none {
            kept.extend([flag.to_owned(), steps::open(open)]);
            // An empty text is no name that somebody typed.
            if !value.unwrap_or_default().is_empty() && !why.contains(&said) {
                why.push(said);
            }
            continue;
        }
        kept.push(word.clone());
        kept.extend(value.filter(|_| joined.is_none()).map(Into::into));
    }
    kept.extend_from_slice(&words[end..]);
    (kept, why)
}

/// The refusal, with a placeholder for what an option names and this store does not have.
pub fn settled(stop: Stop, client: &Client) -> Stop {
    let Stop::Misread(mut refused, next) = stop else {
        return stop;
    };
    let Told::Again(words, view) = *next else {
        return Stop::Misread(refused, next);
    };
    let (words, why) = opened(words, client);
    let mut said = refused["message"].as_str().unwrap_or_default().to_owned();
    for why in why {
        said += &format!(". Besides, {why}");
    }
    refused["message"] = said.into();
    Stop::misread(refused, Told::Again(words, view))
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
