//! `change`, which is `log` now: what takes the place of each of its commands, made from what was typed (commands#R1369).

use super::{
    facts::command,
    names::is_identity,
    paging::{limit, limit_words, Limit},
    run::{Stop, Told},
    steps::{Word, POINT, VIEW},
};
use clap::{Args, Subcommand};
use serde_json::json;

const BEGINNING: &str = "beginning";

#[derive(Subcommand)]
pub enum ChangeDo {
    List(List),
    Recent(Recent),
}

#[derive(Args)]
pub struct List {
    #[arg(long)]
    after: Option<String>,
    #[arg(long)]
    follow: bool,
    #[command(flatten)]
    how: How,
}

#[derive(Args)]
pub struct Recent {
    #[arg(long)]
    before: Option<String>,
    #[command(flatten)]
    how: How,
}

#[derive(Args)]
pub struct How {
    /// It was called `--most` in 0.1.0.
    #[arg(long, alias = "most", value_parser = limit)]
    limit: Option<Limit>,
    /// It showed the whole store, whatever `DNA_VIEW` said.
    #[arg(long)]
    view: Option<String>,
}

/// The words, with a point that was typed, or a placeholder for one that is none.
fn with(words: &[&'static str], flag: &'static str, point: &str) -> Vec<Word> {
    let mut words = command(words);
    words.push(flag.into());
    words.push(match is_identity(point) || point == BEGINNING {
        true => point.to_owned().into(),
        false => POINT.into(),
    });
    words
}

impl List {
    fn words(&self) -> Vec<Word> {
        // It went on from the beginning when nobody said from where.
        match (self.after.as_deref().unwrap_or(BEGINNING), self.follow) {
            // Alone, it gave the last point, and ended.
            ("now", false) => command(&["log", "--limit", "1"]),
            ("now", true) => command(&["log", "--follow"]),
            (after, true) => with(&["log", "--follow"], "--since", after),
            (BEGINNING, false) => command(&["log", "--reverse"]),
            (after, false) => with(&["log", "--reverse"], "--since", after),
        }
    }
}

impl Recent {
    fn words(&self) -> Vec<Word> {
        match self.before.as_deref() {
            // Nothing is before it.
            Some(BEGINNING) | None => command(&["log"]),
            Some(before) => with(&["log"], "--cursor", before),
        }
    }
}

/// What takes the place of a command, or of the group alone. It showed the whole store when no view was named.
pub fn told(what: Option<&ChangeDo>, view: Option<&String>, is_aside: bool, is_lost: bool) -> Stop {
    let (mut words, how) = match what {
        Some(ChangeDo::List(list)) => (list.words(), Some(&list.how)),
        Some(ChangeDo::Recent(recent)) => (recent.words(), Some(&recent.how)),
        None => (command(&["log"]), None),
    };
    let takes_limit = !words.iter().any(|word| word == "--follow" || word == "--limit");
    words.extend(limit_words(how.and_then(|how| how.limit).filter(|_| takes_limit)));
    let typed = how.map_or(view, |how| how.view.as_ref());
    let view = typed.filter(|_| !is_aside && !is_lost);
    match is_lost && typed.is_some() {
        // `log` can do without a view, so the placeholder is part of the command.
        true => words.extend(["--view".into(), VIEW.into()]),
        false => words.extend(view.is_none().then(|| "--all".into())),
    }
    let refused = json!({ "cause": "not-understood", "message": "`change` is now `log`" });
    Stop::misread(refused, Told::Commands(vec![words], view.cloned()))
}
