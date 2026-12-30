//! What DNA had and has no more: the commands that are understood by nobody, each with what takes its place, made from
//! what was typed (commands#R1369). They are a tree of their own, so no help shows them, and only a path of commands
//! leads to one, never a word that is a value.

use super::{
    facts::{command, written, Old},
    gone_options,
    names::Names,
    old_answer::{self, AnswerDo},
    old_change::{self, ChangeDo},
    old_datum,
    old_instance::{self, InstanceDo},
    old_set::{self, SetDo},
    old_thread::{self, led, ThreadDo},
    run::{valued, walk, Stop, Told},
    steps::{Word, DATUM, IDENTITY, REST, VIEW},
    Format, Typed, What,
};
use crate::service::Client;
use clap::{
    error::{ContextKind, ContextValue},
    ArgAction, Args, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum,
};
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
    #[command(args_conflicts_with_subcommands = true)]
    Set {
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        #[command(subcommand)]
        what: Option<SetDo>,
    },
    #[command(args_conflicts_with_subcommands = true)]
    Change {
        #[arg(long)]
        view: Option<String>,
        #[command(subcommand)]
        what: Option<ChangeDo>,
    },
    #[command(args_conflicts_with_subcommands = true)]
    Instance {
        #[command(subcommand)]
        what: Option<InstanceDo>,
    },
    Inbox(Inbox),
    Do {
        json: Option<String>,
    },
    Skill,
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
    /// It never took these, so only why one leads to nothing is told.
    #[arg(long)]
    only: Vec<String>,
}

pub fn tree() -> clap::Command {
    Tree::command()
}

/// The command that is gone which these words name, if they name one.
pub fn path(words: &[String]) -> Option<Vec<String>> {
    let (path, is_whole) = walk(&tree(), words);
    let is_group = path.len() == 1 && ["thread", "answer", "set", "change", "instance"].contains(&path[0].as_str());
    (is_whole || is_group).then_some(path)
}

/// The words as the command that is gone. What it never took is left out, and all else stays, so that no offer is about
/// another person or another view than was typed.
pub fn read(path: &[String], words: &[String]) -> Result<clap::ArgMatches, clap::Error> {
    let mut tree = tree();
    tree.build();
    let gone = path
        .iter()
        .try_fold(&tree, |at, word| at.find_subcommand(word))
        .unwrap_or(&tree);
    let parsed = |words: &[String]| self::tree().try_get_matches_from([&["dna".to_owned()], words].concat());
    let words = of_today(gone, words);
    if let Ok(matches) = parsed(&words) {
        return Ok(matches);
    }
    let mut kept = Kept::of(gone, path, &words);
    // What is left can still have a value that is none, such as `--most many`.
    loop {
        let error = match parsed(&kept.words(path)) {
            Ok(matches) => return Ok(matches),
            Err(error) => error,
        };
        let wrong = match error.get(ContextKind::InvalidArg) {
            Some(ContextValue::String(wrong)) => wrong.split([' ', '=']).next().unwrap_or_default(),
            _ => "",
        };
        // Without the form that was asked for, or the store, the answer would be another one.
        if ["--format", "--store"].contains(&wrong) || !kept.drop(wrong) {
            return Err(error);
        }
    }
}

/// Each value of `--by` and `--view` that was typed for a command that is gone, where one was typed with several.
pub fn differing(words: &[String]) -> Vec<(String, String)> {
    let Some(path) = path(words) else { return vec![] };
    let mut tree = tree();
    tree.build();
    let Some(gone) = path.iter().try_fold(&tree, |at, word| at.find_subcommand(word)) else {
        return vec![];
    };
    let mut kept = Kept::of(gone, &path, &of_today(gone, words)).differing;
    kept.retain(|(flag, _)| ["--by", "--view"].contains(&flag.as_str()));
    kept
}

/// The words with the options that 0.1.0 had under another name, where the command takes them by the one of today.
fn of_today(gone: &clap::Command, words: &[String]) -> Vec<String> {
    let mut all = vec![];
    let mut words = words.iter();
    while let Some(word) = words.next() {
        if word == REST {
            all.push(word.clone());
            break;
        }
        let (flag, value) = match word.strip_prefix("-i").filter(|rest| !rest.is_empty()) {
            Some(rest) => ("-i", Some(rest.strip_prefix('=').unwrap_or(rest))),
            None => word
                .split_once('=')
                .map_or((word.as_str(), None), |(flag, value)| (flag, Some(value))),
        };
        let now = match flag {
            "-i" | "--instance" => "--view",
            "--voice" => "--only",
            _ => {
                all.push(word.clone());
                if valued().contains(word) {
                    all.extend(words.next().cloned());
                }
                continue;
            }
        };
        let value = value.or_else(|| words.next().map(String::as_str));
        match value {
            // Every voice counted then, which is a flag of its own now.
            Some("every") if now == "--only" && option(gone, "--all").is_some() => all.push("--all".into()),
            Some(value) if option(gone, now).is_some() => all.push(format!("{now}={value}")),
            None if option(gone, now).is_some() => all.push(now.into()),
            // The command never took it.
            _ => {}
        }
    }
    all.extend(words.cloned());
    all
}

/// The option of a command that this flag names.
fn option<'c>(command: &'c clap::Command, flag: &str) -> Option<&'c clap::Arg> {
    let long = flag.strip_prefix("--")?;
    command.get_arguments().find(|arg| {
        let is_help = matches!(arg.get_action(), ArgAction::Help | ArgAction::Version);
        !is_help && arg.get_long() == Some(long)
    })
}

/// What was typed of what a command takes.
struct Kept {
    /// Each flag, and its value when it takes one.
    options: Vec<(String, Option<String>)>,
    values: Vec<String>,
    /// Each value of an option that takes one, and was typed with several.
    differing: Vec<(String, String)>,
}

impl Kept {
    fn of(gone: &clap::Command, path: &[String], words: &[String]) -> Self {
        let mut kept = Kept {
            options: vec![],
            values: vec![],
            differing: vec![],
        };
        let mut path = path.iter().peekable();
        // After an option that nobody knows, a word can be its value, so none that follows is taken for another.
        let mut is_unsure = false;
        let mut words = words.iter().peekable();
        while let Some(word) = words.next() {
            if word == REST {
                kept.values.extend(words.by_ref().filter(|_| !is_unsure).cloned());
                break;
            }
            if !word.starts_with('-') || word == "-" {
                match path.peek() {
                    Some(next) if *next == word => drop(path.next()),
                    _ if !is_unsure => kept.values.push(word.clone()),
                    _ => {}
                }
                continue;
            }
            let (flag, value) = word
                .split_once('=')
                .map_or((word.as_str(), None), |(flag, value)| (flag, Some(value.to_owned())));
            let is_value = |next: &&String| !next.starts_with('-') || *next == "-";
            match option(gone, flag) {
                Some(arg) if arg.get_action().takes_values() => {
                    let value = value.or_else(|| words.next_if(is_value).cloned());
                    let is_many = matches!(arg.get_action(), ArgAction::Append);
                    kept.put(flag, value, is_many);
                }
                Some(_) => {
                    kept.drop(flag);
                    kept.options.push((flag.to_owned(), None));
                }
                None if value.is_some() => {}
                None if valued().contains(flag) => drop(words.next_if(is_value)),
                None => is_unsure |= words.peek().is_some_and(is_value),
            }
        }
        let most: usize = gone
            .get_positionals()
            .map(|arg| match arg.get_action() {
                ArgAction::Append => usize::MAX,
                _ => 1,
            })
            .fold(0, usize::saturating_add);
        kept.values.truncate(most);
        kept
    }

    /// Who acts and which view is meant are never taken from the environment when something was typed for them, so a
    /// placeholder stands for what cannot be told. The same value typed twice is that value.
    fn put(&mut self, flag: &str, value: Option<String>, is_many: bool) {
        let before = self.options.iter().find(|(one, _)| !is_many && one == flag);
        let before = before.map(|(_, value)| value.clone());
        if before.is_some() && before.as_ref() == Some(&value) {
            return;
        }
        let is_again = before.is_some();
        if is_again {
            let both = [before.flatten(), value.clone()].into_iter().flatten();
            self.differing.extend(both.map(|value| (flag.to_owned(), value)));
        }
        let open = match flag {
            "--by" => Some(IDENTITY),
            "--view" => Some(VIEW),
            _ => None,
        };
        let value = match open {
            Some(open) if is_again || value.is_none() => Some(open.to_owned()),
            _ => value,
        };
        if is_again {
            self.drop(flag);
        }
        if value.is_some() {
            self.options.push((flag.to_owned(), value));
        }
    }

    /// Whether there was such an option to leave out.
    fn drop(&mut self, flag: &str) -> bool {
        let before = self.options.len();
        self.options.retain(|(one, _)| one != flag);
        self.options.len() < before
    }

    fn words(&self, path: &[String]) -> Vec<String> {
        let options = self.options.iter().map(|(flag, value)| match value {
            Some(value) => format!("{flag}={value}"),
            None => flag.clone(),
        });
        let mut words: Vec<String> = path.iter().cloned().chain(options).collect();
        if !self.values.is_empty() {
            words.push(REST.into());
            words.extend(self.values.iter().cloned());
        }
        words
    }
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
            Gone::Set { what: Some(what), .. } => what.told(here.names, here.is_aside, here.is_lost),
            Gone::Set { view, .. } => {
                let lost = VIEW.to_owned();
                let view = if here.is_lost { Some(&lost) } else { view.as_ref() };
                old_set::alone(view.filter(|_| !here.is_aside))
            }
            Gone::Change { view, what } => old_change::told(what.as_ref(), view.as_ref(), here.is_aside, here.is_lost),
            Gone::Answer { what: Some(what), .. } => what.told(here.names),
            Gone::Answer { view, .. } => old_answer::alone(view.as_ref()),
            Gone::Instance { what } => old_instance::told(what.as_ref(), here.names, here.is_aside || here.is_lost),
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
            Gone::Skill => {
                let message =
                    "`skill` is gone: the help of `dna` says how to begin, and that of each command how to use \
                               it well";
                gone(message, vec![command(&["--help"]), command(&["docs"])], None)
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
                DatumDo::Find(old) => old.told(here.names),
                DatumDo::Get(old) => old.told(here.names),
                DatumDo::Connections(old) => old.told(here.names),
                DatumDo::Capture(old) => old.told(),
            },
            Gone::Fact { what } => match what {
                FactDo::History(old) => old.told("fact history", here.names),
                FactDo::Edit(old) => old.told("fact edit", here.names),
                FactDo::Withdraw(old) => old.told("fact withdraw", here.names),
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
        for voice in &self.only {
            here.names.and_then(|names| led(names, voice));
        }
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

/// The refusal, with why each of these texts leads to nothing. A placeholder takes the place of each.
pub fn saying_why(stop: Stop, nowhere: impl Iterator<Item = (String, String)>) -> Stop {
    let Stop::Misread(mut refused, next) = stop else {
        return stop;
    };
    // This word was no name, but stood for everybody.
    gone_options::besides(&mut refused, nowhere.filter(|(text, _)| text != "every"));
    Stop::misread(refused, *next)
}

/// The refusal, whose offered commands have the options for any command that were typed. `--full` is one of those that are
/// gone too, so what it was is told as well.
pub fn keeping(stop: Stop, typed: &Typed) -> Stop {
    let Stop::Misread(mut refused, next) = stop else {
        return stop;
    };
    if typed.was_full {
        let said = refused["message"].as_str().unwrap_or_default();
        refused["message"] = format!("{said}. {}", gone_options::FULL).into();
    }
    Stop::misread(refused, with_options(*next, typed))
}

fn with_options(next: Told, typed: &Typed) -> Told {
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
