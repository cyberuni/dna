//! The options that DNA has no more, each with what takes its place in the command that was typed (commands#R1369). They are
//! told by the command and the option, and never by a word that is a value.

use super::{
    run::{valued, walk, Stop, Told},
    steps::REST,
    Typed,
};
use clap::CommandFactory;
use serde_json::json;

/// Whether the command that these words name takes an option.
pub fn takes(words: &[String], option: &str) -> bool {
    let tree = Typed::command();
    let (path, _) = walk(&tree, words);
    let at = path.iter().try_fold(&tree, |at, word| at.find_subcommand(word));
    at.is_some_and(|at| at.get_arguments().any(|arg| arg.get_long() == Some(option)))
}

const FULL: &str =
    "`--full` is gone: `--limit all` shows every row, `--no-truncate` cuts no text, and `--format json` has \
                    every field";

/// What is said of the options that are gone among these words, and the words with what takes their place. `None` when
/// there is none that this command had.
pub fn told(words: &[String]) -> Option<Stop> {
    let (has_limit, has_cursor) = (takes(words, "limit"), takes(words, "cursor"));
    let is_datum_alone = walk(&Typed::command(), words).0 == ["datum"];
    let end = words.iter().position(|word| word == REST).unwrap_or(words.len());
    let (mut said, mut kept): (Vec<String>, Vec<String>) = (vec![], vec![]);
    let (mut limit, mut whole) = (None, false);
    let mut front = words[..end].iter();
    while let Some(word) = front.next() {
        let (flag, joined) = match word.split_once('=') {
            Some((flag, value)) if flag.starts_with("--") => (flag, Some(value.to_owned())),
            _ => (word.as_str(), None),
        };
        let mut value = || joined.clone().or_else(|| front.next().cloned()).unwrap_or_default();
        match flag {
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
