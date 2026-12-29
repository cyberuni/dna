//! What DNA had and has no more: the commands that are understood by nobody, each with what takes its place, made from
//! what was typed (commands#R1369). They are a tree of their own, so no help shows them, and only a path of commands
//! leads to one, never a word that is a value.

use super::{
    facts::{command, written, Old},
    gone_options,
    names::Names,
    old_answer::{self, AnswerDo},
    old_datum,
    old_thread::{self, led, ThreadDo},
    run::{walk, Stop, Told},
    steps::{Word, DATUM, REST, VIEW},
    Format, Typed, What,
};
use crate::service::Client;
use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use serde_json::json;
use std::path::PathBuf;

/// The tree of what is gone, with the settings that every command takes.
#[derive(Parser)]
#[command(name = "dna", disable_help_subcommand = true)]
struct Tree {
    #[arg(long, global = true, env = "DNA_STORE")]
    store: Option<PathBuf>,
    #[arg(long, global = true, value_enum)]
    format: Option<Format>,
    #[arg(long, global = true)]
    full: bool,
    #[arg(long, global = true)]
    no_truncate: bool,
    #[command(subcommand)]
    what: Gone,
}

#[derive(Subcommand)]
pub enum Gone {
    #[command(args_conflicts_with_subcommands = true)]
    Thread {
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        #[command(subcommand)]
        what: Option<ThreadDo>,
    },
    #[command(args_conflicts_with_subcommands = true)]
    Answer {
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        #[command(subcommand)]
        what: Option<AnswerDo>,
    },
    Inbox(Inbox),
    Do {
        json: Option<String>,
    },
    Open {
        page: Option<String>,
        #[arg(long)]
        no_browser: bool,
    },
    Service {
        #[command(subcommand)]
        what: ServiceDo,
    },
    Datum {
        #[command(subcommand)]
        what: DatumDo,
    },
    Fact {
        #[command(subcommand)]
        what: FactDo,
    },
}

#[derive(Subcommand)]
pub enum ServiceDo {
    Status,
    Restart {
        #[arg(long)]
        now: bool,
    },
}

#[derive(Subcommand)]
pub enum DatumDo {
    Find(old_datum::Find),
    Get(old_datum::Get),
    Connections(Box<old_datum::Connections>),
    Capture(old_datum::Capture),
}

#[derive(Subcommand)]
pub enum FactDo {
    History(Old),
    Edit(Old),
    Withdraw(Old),
    DropReplaced(Old),
}

#[derive(Args)]
pub struct Inbox {
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

pub fn tree() -> clap::Command {
    Tree::command()
}

/// The command that is gone which these words name, if they name one.
pub fn path(words: &[String]) -> Option<Vec<String>> {
    let (path, is_whole) = walk(&tree(), words);
    let is_group = path.len() == 1 && ["thread", "answer"].contains(&path[0].as_str());
    (is_whole || is_group).then_some(path)
}

/// The words as the command that is gone. What it never took is left out, and then it is told as if it was typed alone,
/// with the settings that were typed.
pub fn read(path: &[String], words: &[String]) -> Result<clap::ArgMatches, clap::Error> {
    let parsed = |words: &[String]| tree().try_get_matches_from([&["dna".to_owned()], words].concat());
    let alone = match path[0].as_str() {
        "thread" | "answer" => &path[..1],
        _ => path,
    };
    let with = |kept: &[&str]| [alone.to_vec(), settings(words, kept)].concat();
    parsed(words)
        .or_else(|_| parsed(&with(&["--store", "--format", "--view"])))
        .or_else(|_| parsed(&with(&["--store", "--format"])))
}

/// These options, as they were typed.
fn settings(words: &[String], kept: &[&str]) -> Vec<String> {
    let mut found = vec![];
    let mut words = words.iter().take_while(|word| *word != REST);
    while let Some(word) = words.next() {
        let flag = word.split_once('=').map_or(word.as_str(), |(flag, _)| flag);
        if kept.contains(&flag) {
            found.push(word.clone());
            if !word.contains('=') {
                found.extend(words.next().cloned());
            }
        }
    }
    found
}

pub fn typed(matches: &clap::ArgMatches) -> Result<Typed, clap::Error> {
    let tree = Tree::from_arg_matches(matches)?;
    Ok(Typed {
        store: tree.store,
        format: tree.format,
        no_truncate: tree.no_truncate || tree.full,
        was_full: tree.full,
        what: Some(What::Gone(tree.what)),
    })
}

fn gone(message: &str, offered: Vec<Vec<Word>>, view: Option<&String>) -> Stop {
    let refused = json!({ "cause": "not-understood", "message": message });
    Stop::misread(refused, Told::Commands(offered, view.cloned()))
}

/// What can be asked to tell what takes the place of a command.
pub struct Here<'n, 'a> {
    /// The store, also when its file is not there.
    pub client: Option<&'a Client>,
    pub names: Option<&'n Names<'a>>,
    /// The view that the environment names is none, so none is offered.
    pub is_aside: bool,
    /// The view that was typed is none, and a placeholder takes its place.
    pub is_lost: bool,
}

impl Gone {
    /// What is said, and offered, when nothing can be asked.
    pub fn told(&self) -> Stop {
        self.told_in(&Here {
            client: None,
            names: None,
            is_aside: false,
            is_lost: false,
        })
    }

    pub fn told_in(&self, here: &Here<'_, '_>) -> Stop {
        match self {
            Gone::Thread { what: Some(what), .. } => what.told(here.names, here.is_aside, here.is_lost),
            Gone::Thread { view, .. } => {
                let lost = VIEW.to_owned();
                let view = if here.is_lost { Some(&lost) } else { view.as_ref() };
                old_thread::alone(view.filter(|_| !here.is_aside))
            }
            Gone::Answer { what: Some(what), .. } => what.told(),
            Gone::Answer { view, .. } => old_answer::alone(view.as_ref()),
            Gone::Inbox(inbox) => inbox.told(here),
            Gone::Do { json } => {
                let offered = match json {
                    // Without one it is read from standard input, as `-` says too.
                    Some(json) if json == "-" => command(&["request"]),
                    Some(json) => [command(&["request"]), written(&[json])].concat(),
                    None => command(&["request", "--help"]),
                };
                gone("`do` is now `request`", vec![offered], None)
            }
            Gone::Open { page, no_browser } => {
                let mut words = command(&["gui"]);
                // Only what follows a `#` names a page, so any other text named none.
                if let Some(page) = page.as_ref().filter(|page| page.contains('#')) {
                    words.extend(written(&[page]));
                }
                if *no_browser {
                    words.push("--no-browser".into());
                }
                gone("`open` is now `gui`", vec![words], None)
            }
            Gone::Service { what } => what.told(here),
            Gone::Datum { what } => match what {
                DatumDo::Find(old) => old.told(),
                DatumDo::Get(old) => old.told(),
                DatumDo::Connections(old) => old.told(),
                DatumDo::Capture(old) => old.told(),
            },
            Gone::Fact { what } => match what {
                FactDo::History(old) => old.told("fact history"),
                FactDo::Edit(old) => old.told("fact edit"),
                FactDo::Withdraw(old) => old.told("fact withdraw"),
                FactDo::DropReplaced(_) => Old::dropped(),
            },
        }
    }
}

impl ServiceDo {
    fn told(&self, here: &Here<'_, '_>) -> Stop {
        let ServiceDo::Restart { now } = self else {
            return gone(
                "`service status` is now `service`, with nothing after it",
                vec![command(&["service"])],
                None,
            );
        };
        let message = "`service restart` is gone: after `service stop` the next command starts a service of the DNA \
                       that is on the machine now";
        // The service is then the last that has the data, and must not end.
        if let Some(why) = here.client.and_then(Client::lacks_its_file) {
            let why = why["message"].as_str().unwrap_or_default();
            let message = format!("{message}. But {why}");
            return gone(&message, vec![command(&["service"])], None);
        }
        let mut words = command(&["service", "stop"]);
        words.extend(now.then(|| "--now".into()));
        gone(message, vec![words], None)
    }
}

impl Inbox {
    fn told(&self, here: &Here<'_, '_>) -> Stop {
        let message =
            "`inbox` is gone: `datum search` finds each message that was to wait for somebody, also those that \
                       were answered already, and the inbox in the GUI has only those that still wait";
        // Two `@` begin a text, so somebody whose name begins with one is named by identity.
        let person = self.by.as_ref().and_then(|by| match here.names {
            Some(names) => led(names, by).map(|id| if by.starts_with('@') { id } else { by.clone() }),
            None => Some(by.clone()),
        });
        let waits = match person {
            Some(person) => written(&[&format!("dna:awaits=@{person}")]),
            None => vec![format!("dna:awaits=@{DATUM}").into()],
        };
        let mut search = [command(&["datum", "search"]), waits].concat();
        if let Some(view) = self.view.as_ref().filter(|_| !here.is_aside) {
            search.push("--view".into());
            search.push(match here.is_lost {
                true => VIEW.into(),
                false => written(&[view]).remove(0),
            });
        }
        gone(message, vec![search, command(&["gui"])], None)
    }
}

/// The offered commands with the options for any command that were typed.
pub fn keeping(next: Told, typed: &Typed) -> Told {
    let Told::Commands(mut commands, view) = next else {
        return next;
    };
    let mut kept: Vec<Word> = vec![];
    if let Some(format) = typed.format.and_then(|format| format.to_possible_value()) {
        kept.extend(["--format".into(), format.get_name().to_owned().into()]);
    }
    kept.extend(typed.no_truncate.then(|| "--no-truncate".into()));
    for words in &mut commands {
        if words.iter().any(|word| word == "--help") {
            continue;
        }
        let at = words.iter().position(|word| word.as_ref() == REST);
        let at = at.unwrap_or(words.len());
        words.splice(at..at, kept.iter().cloned());
        let plain: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        if typed.was_full && gone_options::takes(&plain, "limit") && !plain.iter().any(|word| word == "--limit") {
            words.splice(at..at, command(&["--limit", "all"]));
        }
    }
    Told::Commands(commands, view)
}
