//! `set`, which is `list` now: what takes the place of each of its commands, made from what was typed (commands#R1369).

use super::{
    facts::{command, with_by, written},
    names::Names,
    old_thread::{led, nowhere, settings, Part},
    run::{Stop, Told},
    steps::{reads_open, Word, FIELD, IDENTITY, ITEM, LIST, NAME, VIEW},
    views::cause,
    Asked,
};
use clap::{Args, Subcommand};
use serde_json::json;

#[derive(Subcommand)]
pub enum SetDo {
    Show(Box<Show>),
    Add(Add),
    Move(Move),
    /// `set` never had it. A list is made by a command of its own now.
    #[command(alias = "new")]
    Create(Create),
    #[command(alias = "rm", alias = "delete")]
    Remove(Remove),
}

#[derive(Args)]
pub struct Show {
    set: Option<String>,
    #[arg(long = "field")]
    fields: Vec<String>,
    #[arg(long)]
    without: Vec<String>,
    #[arg(long = "without-field")]
    without_fields: Vec<String>,
    #[arg(long)]
    history: bool,
    #[arg(long)]
    depth: Option<String>,
    #[arg(long)]
    after: Option<String>,
    #[arg(long)]
    limit: Option<String>,
    #[arg(long)]
    cursor: Option<String>,
    #[arg(long)]
    reverse: bool,
    #[command(flatten)]
    part: Part,
    #[command(flatten)]
    asked: Asked,
}

#[derive(Args)]
pub struct Add {
    set: Option<String>,
    datum: Option<String>,
    #[arg(long)]
    name: Option<String>,
    #[arg(long = "alias")]
    aliases: Vec<String>,
    #[command(flatten)]
    who: Who,
}

#[derive(Args)]
pub struct Create {
    name: Option<String>,
    #[command(flatten)]
    who: Who,
}

#[derive(Args)]
pub struct Move {
    datum: Option<String>,
    /// It never took more, so of these only is told why one leads to nothing.
    more: Vec<String>,
    #[arg(long)]
    from: Option<String>,
    #[arg(long)]
    to: Option<String>,
    #[command(flatten)]
    who: Who,
}

#[derive(Args)]
pub struct Remove {
    set: Option<String>,
    items: Vec<String>,
    #[command(flatten)]
    who: Who,
}

#[derive(Args)]
pub struct Who {
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

const GONE: &str = "`set` is now `list`";

fn gone(offered: Vec<Vec<Word>>, view: Option<&String>) -> Stop {
    let refused = json!({ "cause": "not-understood", "message": GONE });
    Stop::misread(refused, Told::Commands(offered, view.cloned()))
}

/// The view of a command that is offered. With `is_aside`, the view that the environment names is none, so none is
/// offered. With `is_lost`, the view that was typed is none, and a placeholder takes its place.
fn placed<'v>(view: Option<&'v String>, is_aside: bool, is_lost: bool, open: &'v String) -> Option<&'v String> {
    match (is_aside, is_lost) {
        (_, true) => Some(open),
        (true, false) => None,
        _ => view,
    }
}

/// A text that has to lead to one datum, or a placeholder.
fn held(names: Option<&Names<'_>>, text: Option<&String>, open: &'static str) -> Word {
    match text {
        Some(text) if names.is_none_or(|names| led(names, text).is_some()) => written(&[text]).remove(0),
        _ => open.into(),
    }
}

/// What `--add` takes: a text that leads to nothing stays, because a thing of that name is made of it.
fn added(names: Option<&Names<'_>>, text: Option<&String>) -> Word {
    let Some(text) = text.filter(|text| !reads_open(text)) else {
        return ITEM.into();
    };
    let leads = names.map(|names| match names.view_if_any() {
        Some(_) => names.held(text),
        None => names.of_whole_store().held(text),
    });
    match leads {
        None | Some(Ok(_)) => written(&[text]).remove(0),
        Some(Err(stop)) if cause(&stop) == "not-named" => written(&[text]).remove(0),
        Some(Err(stop)) => {
            if let Some(names) = names {
                nowhere(names, text, stop);
            }
            ITEM.into()
        }
    }
}

impl Who {
    /// The command with who does it, by a placeholder when that cannot be told.
    fn by(&self, names: Option<&Names<'_>>, words: Vec<Word>) -> Vec<Word> {
        let by = self
            .by
            .as_ref()
            .filter(|by| names.is_none_or(|names| led(names, by).is_some()));
        match by {
            Some(by) => with_by(words, by),
            None => [words, vec!["--by".into(), IDENTITY.into()]].concat(),
        }
    }
}

/// `set` alone, or with what it never took.
pub fn alone(view: Option<&String>) -> Stop {
    gone(vec![command(&["list"])], view)
}

impl SetDo {
    pub fn told(&self, names: Option<&Names<'_>>, is_aside: bool, is_lost: bool) -> Stop {
        let open = VIEW.to_owned();
        let of = |who: Option<&String>| placed(who, is_aside, is_lost, &open).cloned();
        match self {
            SetDo::Show(show) => show.told(names, of(show.asked.view.as_ref()).as_ref()),
            SetDo::Add(add) => add.told(names, of(add.who.view.as_ref()).as_ref()),
            SetDo::Move(mv) => mv.told(names, of(mv.who.view.as_ref()).as_ref()),
            SetDo::Create(create) => create.told(names, of(create.who.view.as_ref()).as_ref()),
            SetDo::Remove(remove) => remove.told(names, of(remove.who.view.as_ref()).as_ref()),
        }
    }
}

impl Show {
    fn told(&self, names: Option<&Names<'_>>, view: Option<&String>) -> Stop {
        if self.set.is_none() {
            return gone(vec![command(&["list", "show", "--help"])], None);
        }
        let mut words = [command(&["list", "show"]), vec![held(names, self.set.as_ref(), LIST)]].concat();
        for field in &self.fields {
            let is_there = !reads_open(field)
                && names.is_none_or(|names| {
                    let found = names
                        .field(field)
                        .and_then(|id| names.held(&id))
                        .map_err(|stop| nowhere(names, field, stop));
                    found.is_ok()
                });
            words.push("--field".into());
            words.push(if is_there {
                written(&[field]).remove(0)
            } else {
                FIELD.into()
            });
        }
        for one in self.without.iter().chain(&self.without_fields) {
            words.push("--without".into());
            words.extend(written(&[one]));
        }
        for (flag, value) in [
            ("--depth", &self.depth),
            ("--limit", &self.limit),
            ("--cursor", &self.cursor),
        ] {
            if let Some(value) = value {
                words.extend(command(&[flag, value]));
            }
        }
        if self.after.is_some() {
            words.extend(["--after".into(), held(names, self.after.as_ref(), ITEM)]);
        }
        words.extend(self.history.then(|| "--history".into()));
        words.extend(self.reverse.then(|| "--reverse".into()));
        words.extend(self.part.words());
        words.extend(settings(&self.asked, names));
        gone(vec![words], view)
    }
}

impl Add {
    fn told(&self, names: Option<&Names<'_>>, view: Option<&String>) -> Stop {
        if self.set.is_none() {
            return gone(vec![command(&["list", "change", "--help"])], None);
        }
        let change = |item: Word| {
            let words = [
                command(&["list", "change"]),
                vec![held(names, self.set.as_ref(), LIST), "--add".into(), item],
            ];
            self.who.by(names, words.concat())
        };
        let new = self.name.as_ref().or(self.datum.as_ref());
        if self.aliases.is_empty() {
            return gone(vec![change(added(names, new))], view);
        }
        // `--add` takes no alias, so the thing is made first.
        let mut make = [command(&["datum", "add"]), vec![added(names, new)]].concat();
        if new.is_none() {
            make = [command(&["datum", "add"]), vec![NAME.into()]].concat();
        }
        for alias in &self.aliases {
            make.push("--alias".into());
            make.extend(written(&[alias]));
        }
        let first = written(&[&self.aliases[0]]).remove(0);
        gone(vec![self.who.by(names, make), change(first)], view)
    }
}

impl Create {
    fn told(&self, names: Option<&Names<'_>>, view: Option<&String>) -> Stop {
        let name = self
            .name
            .as_ref()
            .map_or_else(|| vec![NAME.into()], |name| written(&[name]));
        let words = [command(&["list", "add"]), name].concat();
        gone(vec![self.who.by(names, words)], view)
    }
}

impl Move {
    fn told(&self, names: Option<&Names<'_>>, view: Option<&String>) -> Stop {
        if self.datum.is_none() {
            return gone(vec![command(&["list", "move", "--help"])], None);
        }
        for text in &self.more {
            names.and_then(|names| led(names, text));
        }
        let words = [
            command(&["list", "move"]),
            vec![held(names, self.datum.as_ref(), ITEM), "--from".into()],
            vec![held(names, self.from.as_ref(), LIST), "--to".into()],
            vec![held(names, self.to.as_ref(), LIST)],
        ];
        gone(vec![self.who.by(names, words.concat())], view)
    }
}

impl Remove {
    /// A command that takes something away is offered only for what was typed, so never `list remove`.
    fn told(&self, names: Option<&Names<'_>>, view: Option<&String>) -> Stop {
        if self.set.is_none() {
            return alone(view);
        }
        let mut words = [command(&["list", "change"]), vec![held(names, self.set.as_ref(), LIST)]].concat();
        for item in &self.items {
            words.extend(["--remove".into(), held(names, Some(item), ITEM)]);
        }
        if self.items.is_empty() {
            words.extend(["--remove".into(), ITEM.into()]);
        }
        gone(vec![self.who.by(names, words)], view)
    }
}
