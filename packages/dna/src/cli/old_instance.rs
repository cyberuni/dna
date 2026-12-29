//! `instance`, which is `view` now: what takes the place of each of its commands, made from what was typed
//! (commands#R1369). `--voice` and `--instance` are read as `--only` and `--view` before they come here.

use super::{
    facts::{command, with_by, written},
    names::Names,
    old_thread::led,
    run::{Stop, Told},
    steps::{Word, DATUM, IDENTITY, NAME, VIEW},
};
use clap::{Args, Subcommand};
use serde_json::json;

#[derive(Subcommand)]
pub enum InstanceDo {
    List,
    SetUp(SetUp),
    AddVoice(AddVoice),
}

#[derive(Args)]
pub struct SetUp {
    name: Option<String>,
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long = "only")]
    voices: Vec<String>,
}

#[derive(Args)]
pub struct AddVoice {
    who: Option<String>,
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

fn held(names: Option<&Names<'_>>, text: Option<&String>, open: &'static str) -> Vec<Word> {
    match text {
        Some(text) if names.is_none_or(|names| led(names, text).is_some()) => written(&[text]),
        _ => vec![open.into()],
    }
}

fn including(names: Option<&Names<'_>>, who: Option<&String>) -> Vec<Word> {
    [vec!["--include".into()], held(names, who, DATUM)].concat()
}

fn said_by(names: Option<&Names<'_>>, words: Vec<Word>, by: Option<&String>) -> Vec<Word> {
    match by.filter(|by| names.is_none_or(|names| led(names, by).is_some())) {
        Some(by) => with_by(words, by),
        None => [words, vec!["--by".into(), IDENTITY.into()]].concat(),
    }
}

/// With `is_none`, the view that was typed or that the environment names is none, and a placeholder takes its place.
pub fn told(what: Option<&InstanceDo>, names: Option<&Names<'_>>, is_none: bool) -> Stop {
    let words = match what {
        None | Some(InstanceDo::List) => command(&["view", "list"]),
        Some(InstanceDo::SetUp(new)) => {
            let name = new
                .name
                .as_ref()
                .map_or_else(|| vec![NAME.into()], |name| written(&[name]));
            let mut words = [command(&["view", "add"]), name].concat();
            for who in &new.voices {
                words.extend(including(names, Some(who)));
            }
            said_by(names, words, new.by.as_ref())
        }
        Some(InstanceDo::AddVoice(add)) => {
            let view = add.view.as_ref().filter(|_| !is_none);
            let view = view.map_or_else(|| vec![VIEW.into()], |view| written(&[view]));
            let words = [command(&["view", "change"]), view, including(names, add.who.as_ref())];
            said_by(names, words.concat(), add.by.as_ref())
        }
    };
    let refused = json!({ "cause": "not-understood", "message": "`instance` is now `view`" });
    Stop::misread(refused, Told::Commands(vec![words], None))
}
