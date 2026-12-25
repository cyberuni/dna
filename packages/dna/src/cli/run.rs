//! Does what was typed: asks the service, and prints what it answers or why it refused.

use super::{
    answers, browser, encode, examples,
    names::Names,
    shown::{self, who, How, Shown},
    steps::{self, called, Steps, ALIAS, FILE, IDENTITY, NAME, TEXT, VALUE, YOU},
    teach, ChangeDo, Control, DatumDo, Format, StoreDo, ThreadDo, Typed, ViewDo, What,
};
use crate::{
    agents, install,
    service::{place, renamed, serve, usual_place, Client, Failure, Program},
};
use clap::{
    error::{ContextKind, ContextValue, ErrorKind},
    parser::ValueSource,
    ArgMatches, CommandFactory, FromArgMatches,
};
use serde_json::{json, Map, Value};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

/// The most items of a list that are shown, when the command says nothing of how many.
pub const SHOWN: usize = 30;
/// The newest changes that `dna` alone, and a group alone, show.
const NEWEST: usize = 5;
/// The most changes that DNA gives at once when a request does not say.
const MOST_CHANGES: usize = 1000;
/// The exit status of a command that the command line did not understand, and sent nothing for.
const NOT_UNDERSTOOD: u8 = 2;

/// Why a command failed.
pub enum Stop {
    /// Nothing was sent.
    NotUnderstood(String),
    Refused(Value),
    /// Refused, with what may be typed next.
    Offered(Value, Box<Told>),
}

/// What may be typed after a refusal of a command that this command line composed.
pub enum Told {
    Get(Vec<String>),
    /// What a text leads to, the one of them to give an alias, and the view.
    Several(Vec<String>, String, String),
    Recent,
    /// The aliases of the view.
    Aliases(String),
    /// The datum, to show what holds for it and its aliases, and the view.
    Aliased(String, String),
    /// The alias, the included one whose name it is too, the one it leads to, and the view.
    Shadowed(String, String, String, String),
    /// What a taken alias leads to, the alias, the author, and the view.
    Taken(Vec<String>, String, String, String),
    /// The alias, one of those it leads to, the author, and the view.
    Remove(String, String, String, String),
    /// The alias and the new one, one of those it leads to, the author, and the view.
    Change([String; 2], String, String, String),
    /// Those that have a name and that the view does not include, and the view.
    Include(Vec<String>, String),
    Views,
    /// The kept answers of the view.
    Answers(String),
    /// The set, and the view.
    Show(String, Option<String>),
    /// The thing, field, and value; the author; and the view.
    Edit([String; 3], String, String),
    Add([String; 3], String, String),
    /// The facts, the value, the author, and the view.
    EditFact(Vec<String>, String, String, String),
    /// The thing and field, and the view.
    History([String; 2], String),
    /// The facts, the author, and the view.
    WithdrawFact(Vec<String>, String, String),
    /// The topics that are near the one that no page has.
    Pages(Vec<&'static str>),
    /// The words that name nothing, and the view.
    Search(String, String),
}

impl Stop {
    pub fn refused(cause: &str, message: impl Into<String>) -> Self {
        Stop::Refused(json!({ "cause": cause, "message": message.into() }))
    }

    pub fn offered(refused: Value, next: Told) -> Self {
        Stop::Offered(refused, next.into())
    }

    /// Says a refusal of DNA in other words.
    pub fn map_refused(self, say: impl FnOnce(Value) -> Stop) -> Stop {
        match self {
            Stop::Refused(refused) => say(refused),
            other => other,
        }
    }
}

impl From<Value> for Stop {
    fn from(refused: Value) -> Self {
        Stop::Refused(refused)
    }
}

impl From<Failure> for Stop {
    fn from(failure: Failure) -> Self {
        Stop::Refused(serde_json::to_value(failure).unwrap_or_default())
    }
}

/// How what is told is written.
pub struct Out<'a> {
    format: Format,
    pub full: bool,
    typed: steps::Typed<'a>,
}

impl Out<'_> {
    pub fn is_json(&self) -> bool {
        self.format == Format::Json
    }

    pub fn json(&self, value: &Value) {
        say(&pretty(value));
    }

    pub fn steps(&self) -> Steps<'_> {
        Steps::new(self.typed)
    }

    /// Text that is its own form, such as a page.
    pub fn text(&self, text: &str) {
        say(text);
    }

    pub(super) fn print(&self, value: &Value, steps: Vec<String>) {
        let mut lines = match self.format {
            Format::Json => {
                say(&pretty(value));
                return;
            }
            Format::Toon => encode::toon(value),
            Format::Text => encode::text(value),
        };
        if !steps.is_empty() {
            lines.push(format!("help[{}]:", steps.len()));
            lines.extend(steps.into_iter().map(|step| format!("  {step}")));
        }
        say(&lines.join("\n"));
    }

    pub fn shown(&self, shown: Shown<'_>) {
        let (value, steps) = shown.value();
        self.print(&value, steps.all());
    }
}

/// What the words name in the tree of commands, as far as they are understood.
fn node(words: &[String]) -> Vec<String> {
    let mut at = Typed::command();
    let mut path = vec![];
    let mut words = words.iter();
    while let Some(word) = words.next() {
        if word.starts_with('-') {
            if matches!(word.as_str(), "--store" | "--format" | "--view") {
                words.next();
            }
            continue;
        }
        let Some(next) = at.find_subcommand(word) else {
            break;
        };
        at = next.clone();
        path.push(word.clone());
    }
    path
}

/// The commands that programs run. They keep their forms.
fn is_for_programs(path: &[String], words: &[String]) -> bool {
    match path.first().map(String::as_str) {
        Some("door" | "speaks" | "serve" | "mcp" | "install-this") => true,
        Some("change") => path.len() == 2 && path[1] == "list" && words.iter().any(|word| word == "--follow"),
        _ => false,
    }
}

fn form_of(path: &[String], asked: Option<Format>) -> Format {
    asked.unwrap_or(match path.first().map(String::as_str) {
        Some("open" | "update" | "service") => Format::Text,
        _ => Format::Toon,
    })
}

/// The form that was asked for, in words that were not understood as a whole.
fn asked_form(words: &[String]) -> Option<Format> {
    let mut words = words.iter();
    let mut asked = None;
    while let Some(word) = words.next() {
        let value = match word.strip_prefix("--format") {
            Some("") => words.next().map(String::as_str),
            Some(value) => value.strip_prefix('='),
            None => None,
        };
        asked = match value {
            Some("toon") => Some(Format::Toon),
            Some("json") => Some(Format::Json),
            Some("text") => Some(Format::Text),
            _ => asked,
        };
    }
    asked
}

pub fn run() -> ExitCode {
    // Asked first, because the file of this program can be replaced while it runs.
    let _ = place();
    let words: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let path = node(&words);
    let programs = is_for_programs(&path, &words);
    let command = examples::shown(Typed::command());
    let mut reads_old = false;
    let parsed = command.clone().try_get_matches().and_then(|matches| {
        reads_old = reads_old_variable(&command, &matches);
        Typed::from_arg_matches(&matches)
    });
    let typed = match parsed {
        Ok(typed) => typed,
        Err(error) if matches!(error.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            let _ = error.print();
            return ExitCode::SUCCESS;
        }
        Err(error) => {
            // What was wrong, without the usage, which `--help` shows.
            let said = error.render().to_string();
            let said = said.split("Usage:").next().unwrap_or_default();
            let said = said.split("For more information").next().unwrap_or_default();
            let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
            let mut said = said.strip_prefix("error: ").unwrap_or(&said).to_owned();
            if let Some(now) = old_name(&error, &words) {
                said = now;
            }
            let format = form_of(&path, asked_form(&words));
            return refuse(Stop::NotUnderstood(said), format, &path, programs, None);
        }
    };
    let format = form_of(&path, typed.format);
    let store = typed.store.as_deref().map(|store| store.display().to_string());
    // A store that the environment names is named there for the next command too.
    let named = words
        .iter()
        .any(|word| word == "--store" || word.starts_with("--store="));
    let out = Out {
        format,
        full: typed.full,
        typed: steps::Typed {
            words: &words,
            store: store.as_deref().filter(|_| named),
            sent: None,
        },
    };
    let done = match (programs, &typed) {
        _ if reads_old => Err(Stop::NotUnderstood(
            "the variable DNA_INSTANCE is now DNA_VIEW: set DNA_VIEW, or unset DNA_INSTANCE".into(),
        )),
        (true, Typed { full: true, .. }) => Err(Stop::NotUnderstood("--full is not understood by this command".into())),
        (
            true,
            Typed {
                format: Some(asked), ..
            },
        ) if !(path.first().is_some_and(|one| one == "change") && *asked == Format::Json) => {
            Err(Stop::NotUnderstood("--format is not understood by this command".into()))
        }
        _ => act(&typed, &out),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(stop) => refuse(stop, format, &path, programs, out.typed.store),
    }
}

/// The command or the option that was not understood, when it has an old name, with its new one.
fn old_name(error: &clap::Error, words: &[String]) -> Option<String> {
    [ContextKind::InvalidSubcommand, ContextKind::InvalidArg]
        .iter()
        .find_map(|kind| match error.get(*kind)? {
            ContextValue::String(old) => {
                if old == "find" && words.iter().any(|word| word == "datum") {
                    return Some(
                        "`datum find` is gone: use `datum search <text>` to find by words, or `datum show <alias>` \
                         for what an alias leads to"
                            .into(),
                    );
                }
                // This command takes the view as its argument, and no option for it.
                let changes = words.windows(2).any(|two| two == ["view", "change"]);
                let new = match old.as_str() {
                    "--view" if changes => "--view",
                    old => renamed::typed(old, words)?,
                };
                // Only what is typed after `view` was a command of that group.
                let of_group = matches!(old.as_str(), "set-up" | "add-voice");
                if of_group && !words.iter().any(|word| word == "view") {
                    return None;
                }
                if old == "add-voice" {
                    return Some("`add-voice` is now `change`: `view change <view> --include <who>`".into());
                }
                Some(match changes && new == "--view" {
                    true => format!("`{old}` is not known here: name the view first, as in `view change <view>`"),
                    false => format!("`{old}` is now `{new}`"),
                })
            }
            _ => None,
        })
}

/// Whether the command would have read `DNA_INSTANCE`, which is now `DNA_VIEW`.
fn reads_old_variable(command: &clap::Command, matches: &ArgMatches) -> bool {
    if std::env::var_os("DNA_INSTANCE").is_none() || std::env::var_os("DNA_VIEW").is_some() {
        return false;
    }
    let (mut command, mut matches) = (command, matches);
    let (mut takes, mut named) = (false, false);
    let mut path = vec![];
    loop {
        if command.get_arguments().any(|arg| arg.get_id() == "view") {
            takes = true;
            named |= matches.value_source("view") == Some(ValueSource::CommandLine);
        }
        let Some((name, of_it)) = matches.subcommand() else {
            break;
        };
        let Some(next) = command.find_subcommand(name) else {
            break;
        };
        path.push(name);
        (command, matches) = (next, of_it);
    }
    // A new view reads an alias in the view that is in use.
    (takes || path == ["view", "new"]) && !named
}

/// The commands that may help after a refusal, each of which is not refused itself.
fn after_refusal(refused: &Value, store: Option<&str>) -> Vec<String> {
    let mut steps = Steps::new(steps::Typed {
        words: &[],
        store,
        sent: None,
    });
    match refused["cause"].as_str().unwrap_or_default() {
        "no-view" | "not-a-view" | "not-a-view-yet" | "name-in-use" => steps.offer(&["view", "list"], None),
        "not-held" | "another-store" | "not-an-identity" | "result-not-known" => {
            steps.offer(&["change", "recent"], None)
        }
        "damaged" => steps.offer(&["store", "check"], None),
        "store-gone" => steps.offer(&["service", "stop"], None),
        "already-there" => {
            let found: Vec<_> = refused["found"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            if !found.is_empty() {
                steps.offer(&[&["datum", "get"][..], &found].concat(), None);
            }
        }
        _ => {}
    }
    steps.all()
}

/// The commands that are offered after a refusal of a composed command.
fn next_steps(next: Told, store: Option<&str>) -> Vec<String> {
    let mut steps = Steps::new(steps::Typed {
        words: &[],
        store,
        sent: None,
    });
    let meanings = ["happened", "recorded-wrongly"];
    match next {
        Told::Get(found) => {
            let found: Vec<_> = found.iter().map(String::as_str).collect();
            steps.offer(&[&["datum", "get"][..], &found].concat(), None);
        }
        Told::Several(found, other, view) => {
            let found: Vec<_> = found.iter().map(String::as_str).collect();
            steps.offer(&[&["datum", "get"][..], &found].concat(), None);
            steps.offer(&["alias", "add", &other, ALIAS, "--by", IDENTITY], Some(&view));
        }
        Told::Include(found, view) => {
            let ids: Vec<_> = found.iter().map(String::as_str).collect();
            steps.offer(&[&["datum", "get"][..], &ids].concat(), None);
            if let Some(first) = ids.first() {
                steps.offer(&["view", "change", &view, "--include", first, "--by", IDENTITY], None);
            }
        }
        Told::Recent => steps.offer(&["change", "recent"], None),
        Told::Aliases(view) => steps.offer(&["alias", "list"], Some(&view)),
        Told::Aliased(datum, view) => steps.offer(&["datum", "show", &datum], Some(&view)),
        Told::Shadowed(alias, named, other, view) => {
            steps.offer(&["alias", "remove", &alias, "--by", &named], Some(&view));
            steps.offer(&["view", "change", &view, "--include", &other, "--by", &named], None);
        }
        Told::Taken(found, alias, by, view) => {
            let ids: Vec<_> = found.iter().map(String::as_str).collect();
            steps.offer(&[&["datum", "get"][..], &ids].concat(), None);
            let mut words = vec!["alias", "remove", &alias];
            if let [first, _, ..] = ids.as_slice() {
                words.extend(["--of", first]);
            }
            words.extend(["--by", &by]);
            steps.offer(&words, Some(&view));
        }
        Told::Remove(alias, of, by, view) => {
            steps.offer(&["alias", "remove", &alias, "--of", &of, "--by", &by], Some(&view));
        }
        Told::Change([alias, new], of, by, view) => {
            steps.offer(
                &["alias", "change", &alias, &new, "--of", &of, "--by", &by],
                Some(&view),
            );
        }
        Told::Views => steps.offer(&["view", "list"], None),
        Told::Answers(view) => steps.offer(&["answer", "list"], Some(&view)),
        Told::Show(set, view) => steps.offer(&["set", "show", &set], view.as_deref()),
        Told::Edit([thing, field, value], by, view) => {
            for meaning in meanings {
                let words = [
                    "fact",
                    "edit",
                    &thing,
                    &field,
                    &value,
                    "--by",
                    &by,
                    "--meaning",
                    meaning,
                ];
                steps.offer(&words, Some(&view));
            }
        }
        Told::EditFact(facts, value, by, view) => {
            for fact in facts {
                for meaning in meanings {
                    let words = [
                        "fact",
                        "edit",
                        "--fact",
                        &fact,
                        &value,
                        "--by",
                        &by,
                        "--meaning",
                        meaning,
                    ];
                    steps.offer(&words, Some(&view));
                }
            }
        }
        Told::Add([thing, field, value], by, view) => {
            steps.offer(&["fact", "add", &thing, &field, &value, "--by", &by], Some(&view));
        }
        Told::Search(words, view) => steps.search(&words, &view),
        Told::History([thing, field], view) => {
            steps.offer(&["fact", "history", &thing, &field], Some(&view));
        }
        // A next step of `docs` names no store.
        Told::Pages(near) => {
            let mut steps = Steps::new(steps::Typed {
                words: &[],
                store: None,
                sent: None,
            });
            steps.offer(&["docs"], None);
            for topic in near {
                steps.offer(&["docs", topic], None);
            }
            return steps.all();
        }
        Told::WithdrawFact(facts, by, view) => {
            for fact in facts {
                steps.offer(&["fact", "withdraw", "--fact", &fact, "--by", &by], Some(&view));
            }
        }
    }
    steps.all()
}

fn refuse(stop: Stop, format: Format, path: &[String], programs: bool, store: Option<&str>) -> ExitCode {
    let is_install = path.first().is_some_and(|one| one == "install-this");
    let (mut refused, status, steps) = match stop {
        Stop::NotUnderstood(why) => {
            let mut help = vec!["dna"];
            help.extend(path.iter().map(String::as_str));
            help.push("--help");
            (
                json!({ "cause": "not-understood", "message": why }),
                ExitCode::from(NOT_UNDERSTOOD),
                vec![help.join(" ")],
            )
        }
        Stop::Refused(refused) => {
            let steps = after_refusal(&refused, store);
            (refused, ExitCode::FAILURE, steps)
        }
        Stop::Offered(refused, next) => (refused, ExitCode::FAILURE, next_steps(*next, store)),
    };
    let message = refused["message"].as_str().unwrap_or_default().to_owned();
    if is_install {
        // A person reads it, in the middle of what the install command says.
        note(&message);
    } else if programs {
        note(&refused.to_string());
    } else if format == Format::Json {
        if !steps.is_empty() {
            refused["help"] = steps.into();
        }
        note(&refused.to_string());
    } else {
        let mut shown = Map::new();
        shown.insert("error".into(), message.into());
        let rest = refused.as_object().into_iter().flatten();
        shown.extend(
            rest.filter(|(name, _)| *name != "message")
                .map(|(name, value)| (name.clone(), value.clone())),
        );
        let out = Out {
            format,
            full: false,
            typed: steps::Typed {
                words: &[],
                store,
                sent: None,
            },
        };
        out.print(&shown.into(), steps);
    }
    status
}

fn from_input(json: &str) -> Result<Value, Stop> {
    let mut text = json.to_owned();
    if json == "-" {
        text.clear();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| Stop::NotUnderstood(error.to_string()))?;
    }
    serde_json::from_str(&text).map_err(|error| Stop::NotUnderstood(error.to_string()))
}

/// A number or a truth when it is written back exactly as typed, so that no character of a text is lost. A JSON string,
/// quote to quote, is the text that JSON reads in it, so `'"12"'` is the text 12. Anything else is taken as typed.
pub fn content(text: &str) -> Value {
    match serde_json::from_str::<Value>(text) {
        Ok(value @ Value::String(_)) if text.starts_with('"') && text.ends_with('"') => value,
        Ok(value @ (Value::Number(_) | Value::Bool(_))) if value.to_string().as_str() == text => value,
        _ => text.into(),
    }
}

fn store_of(typed: &Typed) -> Result<PathBuf, Stop> {
    Ok(match &typed.store {
        Some(store) => store.clone(),
        None => {
            let store = usual_place()?;
            store.parent().map(std::fs::create_dir_all);
            store
        }
    })
}

/// What a command was given as JSON. It is read before anything is asked, so that what is not understood sends nothing.
#[derive(Default)]
struct Input {
    request: Option<Value>,
    conditions: Vec<Value>,
}

/// Finds what is not understood, without looking at the store.
fn understood(what: &What) -> Result<Input, Stop> {
    let mut input = Input::default();
    let written = |only: &super::Only| {
        only.written()
            .map(|text| from_input(text))
            .collect::<Result<Vec<_>, _>>()
    };
    match what {
        What::Datum { what: Some(what) } => match what {
            DatumDo::Add(add) => add.understood()?,
            DatumDo::Capture { json } => {
                let mut capture = from_input(json)?;
                if !capture.is_object() {
                    return Err(Stop::NotUnderstood("a capture is an object with datums".into()));
                }
                capture["do"] = "capture".into();
                input.request = Some(capture);
            }
            DatumDo::Connections { only, .. } => input.conditions = written(only)?,
            _ => {}
        },
        What::Fact { what: Some(what) } => what.understood()?,
        What::Set { what: Some(what) } => {
            what.understood()?;
            if let Some(only) = what.conditions() {
                input.conditions = written(only)?;
            }
        }
        What::Thread {
            what: Some(ThreadDo::Post { unless, .. }),
            ..
        } => {
            input.conditions = unless
                .iter()
                .map(|question| from_input(question))
                .collect::<Result<_, _>>()?;
        }
        What::Do { json } => input.request = Some(from_input(json)?),
        What::Open { page: Some(page), .. } if !page.contains('#') => {
            return Err(Stop::NotUnderstood("the address of a page has a # in it".into()));
        }
        What::Docs { find, .. } if !find.is_empty() && teach::words(find).is_empty() => {
            return Err(Stop::NotUnderstood("--find takes at least one word".into()));
        }
        _ => {}
    }
    Ok(input)
}

/// Whether these words are a command that the command line understands, when `DNA_BY` and `DNA_VIEW` are set.
#[cfg(test)]
pub fn is_understood(words: &[String]) -> bool {
    fn as_set(command: clap::Command) -> clap::Command {
        let command = command.mut_args(|arg| match arg.get_env().and_then(|name| name.to_str()) {
            Some("DNA_BY") => arg.required(false).default_value("Ann"),
            Some("DNA_VIEW") => arg.required(false).default_value("notebook"),
            _ => arg,
        });
        command.mut_subcommands(as_set)
    }
    let parsed = as_set(examples::shown(Typed::command()))
        .try_get_matches_from(words)
        .and_then(|matches| Typed::from_arg_matches(&matches));
    match parsed {
        Ok(typed) => typed.what.as_ref().is_none_or(|what| understood(what).is_ok()),
        Err(error) => matches!(error.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion),
    }
}

/// What a command needs to do its work.
pub struct Cli<'a> {
    client: &'a Client,
    pub out: &'a Out<'a>,
    /// The conditions that were written as JSON.
    pub conditions: Vec<Value>,
}

impl<'a> Cli<'a> {
    pub fn names(&self, view: Option<&str>) -> Names<'a> {
        Names::new(self.client, view)
    }

    /// Asks one request, and shows the answer.
    pub fn answer(&self, request: Value, names: &Names<'_>, thread: bool) -> Result<(), Stop> {
        answer(self.client, self.out, request, false, Some(names), thread)
    }

    /// Shows all of an answer of a command that changed the store.
    pub fn told(&self, answer: &Value, steps: Steps<'_>) {
        if self.out.is_json() {
            return self.out.json(answer);
        }
        let mut shown = Shown::new(steps);
        for (name, value) in answer.as_object().into_iter().flatten() {
            shown.put(name, value.clone());
        }
        self.out.shown(shown);
    }

    /// Shows a new view, and names all that it includes. A name is read in the view in use, where the text was read. The new
    /// view gives the name of a new person, and may not include who named another one.
    pub fn new_view(&self, answer: &Value, used: &Names<'_>, steps: Steps<'_>) -> Result<(), Stop> {
        if self.out.is_json() {
            self.out.json(answer);
            return Ok(());
        }
        let names = self.names(answer["view"].as_str());
        let included: Vec<Value> = names.included()?.into_iter().map(Value::from).collect();
        let named = |ids: &[Value]| -> Result<Vec<Value>, Stop> {
            let new = self.named(&names, ids)?;
            if used.view_if_any().is_none() {
                return Ok(new);
            }
            let held = self.named(used, ids)?;
            let each = ids.iter().zip(held).zip(new);
            Ok(each
                .map(|((id, held), new)| if held == *id { new } else { held })
                .collect())
        };
        let mut shown = Shown::new(steps);
        for (name, value) in answer.as_object().into_iter().flatten() {
            if name == "by" {
                let by = named(std::slice::from_ref(value))?;
                shown.put(name, by.into_iter().next().unwrap_or_default());
            } else if name != "new" {
                shown.put(name, value.clone());
            }
        }
        let includes = named(&included)?;
        shown.put("includes", Value::Array(includes));
        if let Some(made) = answer["new"].as_array() {
            shown.put("new", Value::Array(named(made)?));
        }
        self.out.shown(shown);
        Ok(())
    }

    /// Datums with their names, as a list shows them.
    pub fn named(&self, names: &Names<'_>, ids: &[Value]) -> Result<Vec<Value>, Stop> {
        let known = self.people_of(names, ids.iter())?;
        Ok(ids.iter().map(|id| who(&known, id)).collect())
    }

    /// Datums with their names, on one line.
    pub fn labels(&self, names: &Names<'_>, ids: &[String]) -> Result<String, Stop> {
        let ids: Vec<Value> = ids.iter().map(|id| id.as_str().into()).collect();
        let all = self.named(names, &ids)?;
        let all: Vec<&str> = all.iter().filter_map(Value::as_str).collect();
        Ok(all.join(", "))
    }

    /// Shows what a capture made: first what each part of it is, and then every identity and the point.
    pub fn captured(&self, answer: &Value, parts: &[(&str, Value)], steps: Steps<'_>) {
        if self.out.is_json() {
            return self.out.json(answer);
        }
        let mut shown = Shown::new(steps);
        for (name, value) in parts {
            shown.put(name, value.clone());
        }
        for name in ["ids", "point", "at"] {
            shown.put(name, answer[name].clone());
        }
        self.out.shown(shown);
    }

    /// The names of some people, as an answer of DNA carries them.
    pub fn people_of<'v>(&self, names: &Names<'_>, people: impl Iterator<Item = &'v Value>) -> Result<Value, Stop> {
        let mut ids: Vec<&str> = people.filter_map(Value::as_str).collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() {
            return Ok(json!({ "names": {} }));
        }
        names.ask(&json!({ "do": "get", "ids": ids, "view": names.view_if_any() }))
    }
}

/// Does the command, or gives `false` when a group was typed alone.
fn perform(cli: &Cli<'_>, what: &What, input: Input) -> Result<bool, Stop> {
    // A request that names nobody and nothing.
    let plain = |request: Value| answer(cli.client, cli.out, request, false, None, false);
    match what {
        What::Store { what: Some(what) } => match what {
            StoreDo::Show => plain(json!({ "do": "about" }))?,
            StoreDo::Check => plain(json!({ "do": "check" }))?,
            StoreDo::Copy { place, by, why, view } => {
                // From here, because the service runs in another folder (R708).
                let full = std::path::absolute(place).map_err(|error| Stop::NotUnderstood(error.to_string()))?;
                let full = full
                    .to_str()
                    .ok_or_else(|| Stop::NotUnderstood("the place is not plain text".into()))?;
                let names = cli.names(view.as_deref());
                let by = names.person(by)?;
                let why = names.optional(why.as_ref())?;
                cli.answer(
                    json!({ "do": "copy", "place": full, "by": by, "why": why }),
                    &names,
                    false,
                )?;
            }
        },
        What::View { what: Some(what) } => match what {
            ViewDo::List => plain(json!({ "do": "views" }))?,
            ViewDo::New(new) => new.run(cli)?,
            ViewDo::Change(change) => change.run(cli)?,
        },
        What::Datum { what: Some(what) } => datum_command(cli, what, input)?,
        What::Fact { what: Some(what) } => what.run(cli)?,
        What::Alias { what: Some(what), .. } => what.run(cli)?,
        What::Set { what: Some(what) } => what.run(cli)?,
        What::Answer { what: Some(what), .. } => what.run(cli)?,
        What::Inbox(inbox) => inbox.run(cli)?,
        What::Thread { what: Some(what), .. } => match what {
            ThreadDo::List { most, asked } => {
                let names = cli.names(asked.view.as_deref());
                let request = json!({ "do": "threads", "most": most, "asked": asked.resolved(&names)? });
                cli.answer(request, &names, false)?;
            }
            ThreadDo::Read(read) => read.run(cli)?,
            ThreadDo::Post {
                thread,
                text,
                by,
                view,
                direction,
                answers,
                awaits,
                claimed_in,
                ..
            } => {
                let names = cli.names(view.as_deref());
                let by = names.person(by)?;
                let thread = names.datum(thread)?;
                let answers = names.optional(answers.as_ref())?;
                let awaits = names.people(awaits)?;
                let claimed_in = names.optional(claimed_in.as_ref())?;
                let request = json!({
                    "do": "post", "thread": thread, "text": text, "by": by, "direction": direction,
                    "answers": answers, "awaits": awaits, "claimed_in": claimed_in, "unless": input.conditions,
                });
                let answer = names.ask(&request)?;
                let mut steps = cli.out.steps();
                match names.view_if_any() {
                    Some(view) => steps.offer(&["thread", "read", &names.typed(&thread)], Some(view)),
                    None => steps.offer(&["datum", "get", answer["message"].as_str().unwrap_or_default()], None),
                }
                cli.told(&answer, steps);
            }
        },
        What::Change { what: Some(what) } => match what {
            ChangeDo::List { after, most, view, .. } => {
                plain(json!({ "do": "changes", "after": after, "most": most, "view": view }))?
            }
            ChangeDo::Recent { before, most, view } => {
                plain(json!({ "do": "recent", "before": before, "most": most, "view": view }))?
            }
        },
        What::Do { .. } => answer(
            cli.client,
            cli.out,
            input.request.unwrap_or_default(),
            true,
            None,
            false,
        )?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn datum_command(cli: &Cli<'_>, what: &DatumDo, input: Input) -> Result<(), Stop> {
    match what {
        DatumDo::Capture { .. } => answer(
            cli.client,
            cli.out,
            input.request.unwrap_or_default(),
            false,
            None,
            false,
        ),
        DatumDo::Add(add) => add.run(cli),
        DatumDo::Get { ids, view } => {
            let names = cli.names(view.as_deref());
            let ids = names.datums(ids)?;
            cli.answer(json!({ "do": "get", "ids": ids, "view": view }), &names, false)
        }
        DatumDo::Show { thing, field, asked } => {
            let names = cli.names(asked.view.as_deref());
            let thing = names.datum(thing)?;
            let field = field.as_ref().map(|field| names.field(field)).transpose()?;
            let request = json!({ "do": "state", "thing": thing, "field": field, "asked": asked.resolved(&names)? });
            cli.answer(request, &names, false)
        }
        DatumDo::Search {
            words,
            corrected_too,
            part,
            asked,
        } => {
            let names = cli.names(asked.view.as_deref());
            let request = json!({
                "do": "words", "words": words.join(" "), "corrected_too": corrected_too, "part": part.json(),
                "asked": asked.resolved(&names)?,
            });
            cli.answer(request, &names, false)
        }
        DatumDo::Connections {
            to,
            role,
            corrected_too,
            only,
            part,
            asked,
        } => {
            let names = cli.names(asked.view.as_deref());
            let to = names.datum(to)?;
            let role = names.optional(role.as_ref())?;
            let mut request = json!({
                "do": "connecting", "connects": [{ "role": role, "to": to }],
                "corrected_too": corrected_too, "part": part.json(), "asked": asked.resolved(&names)?,
            });
            only.put(&mut request, &names, &input.conditions)?;
            cli.answer(request, &names, false)
        }
        DatumDo::Erase { ids, fields, by, view } => {
            let names = cli.names(view.as_deref());
            let by = names.person(by)?;
            let ids = names.datums(ids)?;
            let fields = names.fields(fields)?;
            let request = json!({ "do": "erase", "datums": ids, "fields": fields, "by": by, "view": view });
            cli.answer(request, &names, false)
        }
    }
}

/// Asks for no more than is shown, when the command says nothing of how many.
fn limit(request: &mut Value) {
    match request["do"].as_str() {
        Some("members" | "connecting" | "words") if request["part"].is_null() => {
            request["part"] = json!({ "most": SHOWN })
        }
        Some("threads" | "derived" | "recent" | "changes") if request["most"].is_null() => {
            request["most"] = SHOWN.into()
        }
        _ => {}
    }
}

/// DNA does not say whether there are changes after those it gave, so it is asked for one more.
fn and_more(client: &Client, request: &Value, answer: &mut Value) -> Result<(), Value> {
    if request["do"] != "changes" {
        return Ok(());
    }
    let asked = request["most"]
        .as_u64()
        .map_or(MOST_CHANGES, |most| usize::try_from(most).unwrap_or(MOST_CHANGES));
    if answer["changes"].as_array().is_some_and(|all| all.len() >= asked) {
        let mut next = request.clone();
        next["after"] = answer["point"].clone();
        next["most"] = 1.into();
        next["within"] = 0.into();
        let further = client.ask(&next, Duration::ZERO)?;
        answer["more"] = further["changes"].as_array().is_some_and(|all| !all.is_empty()).into();
    }
    Ok(())
}

/// The facts in the field `text` of a datum, read as the request that was answered reads.
fn text_of(client: &Client, request: &Value, id: &str) -> Vec<Value> {
    let asked = match &request["asked"] {
        Value::Null => json!({ "view": request["view"] }),
        asked => asked.clone(),
    };
    let question = json!({ "do": "state", "thing": id, "field": "text", "asked": asked });
    // A datum without that field, or one that cannot be read, says nothing.
    let answer = client.ask(&question, Duration::ZERO).unwrap_or_default();
    let states = answer["state"].as_array().into_iter().flatten();
    states
        .flat_map(|state| {
            let facts = state["facts"].as_array().into_iter().flatten();
            facts.map(|fact| {
                let mut fact = fact.clone();
                fact["disagree"] = state["disagree"].clone();
                fact
            })
        })
        .collect()
}

/// Asks, and shows the answer. A command that `do` sends is sent as it was written.
fn answer(
    client: &Client,
    out: &Out<'_>,
    mut request: Value,
    as_written: bool,
    names: Option<&Names<'_>>,
    thread: bool,
) -> Result<(), Stop> {
    let shows = out.format != Format::Json;
    if shows && !as_written {
        if !out.full {
            limit(&mut request);
        }
        // A part of a search then lists as many as it is asked for.
        if request["do"] == "words" {
            request["listed_only"] = true.into();
        }
        // What a member is called and what it says are facts, which are asked for with it.
        if request["do"] == "members" && request["fields"].as_array().is_none_or(Vec::is_empty) {
            request["fields"] = json!(["name", "text"]);
        }
    }
    let mut answer = client.ask(&request, Duration::ZERO)?;
    // What a thing holds is shown with its aliases, which are no facts.
    let aliases = match names {
        Some(names) if !as_written && request["do"] == "state" => Some(names.aliases_of(&request)?),
        _ => None,
    };
    let aliases = aliases.filter(|all| !all.is_empty()).map(Value::from);
    if let (false, Some(aliases)) = (shows, &aliases) {
        answer["aliases"] = aliases.clone();
    }
    if !shows {
        say(&pretty(&answer));
        return Ok(());
    }
    and_more(client, &request, &mut answer)?;
    let action = request["do"].as_str().unwrap_or_default().to_owned();
    let said = |id: &str| text_of(client, &request, id);
    let typed = |id: &str| names.map_or_else(|| id.to_owned(), |names| names.typed(id));
    let how = How {
        full: out.full,
        request: &request,
        said: &said,
        typed: &typed,
        thread,
    };
    let sent = steps::Typed {
        sent: as_written.then_some(&request),
        ..out.typed
    };
    let mut shown = Shown::new(Steps::new(sent));
    if let Some(aliases) = &aliases {
        shown.put("aliases", aliases.clone());
    }
    shown::show(&action, &answer, &how, &mut shown);
    if let (Some(names), false, "derived" | "fresh") = (names, as_written, action.as_str()) {
        answers::offer_again(names, &answer, &mut shown)?;
    }
    if aliases.is_some() {
        let thing = request["thing"].as_str().unwrap_or_default();
        shown
            .steps
            .offer(&["alias", "show", thing], request["asked"]["view"].as_str());
    }
    out.shown(shown);
    Ok(())
}

/// The datums of the newest changes that are captured.
fn newest(recent: &Value) -> impl Iterator<Item = &Value> {
    let changes = recent["changes"].as_array().into_iter().flatten();
    let captured = changes.filter(|change| change["kind"] == "captured");
    captured.flat_map(|change| change["datums"].as_array().into_iter().flatten())
}

/// The first of them that is a fact: what gives a field of a thing a value.
fn fact_in(recent: &Value) -> Option<&Value> {
    newest(recent).find(|datum| {
        let connects = &datum["connects"];
        connects["subject"].is_array() && connects["field"].is_array() && !datum["content"].is_null()
    })
}

/// The set of the first membership among them.
fn set_in(recent: &Value) -> Option<&str> {
    newest(recent)
        .filter(|datum| datum["connects"]["member"].is_array())
        .find_map(|datum| datum["connects"]["set"][0].as_str())
}

/// A group typed alone: data of the store, and then the commands of the group.
fn group(client: &Client, store: &Path, out: &Out<'_>, what: &What) -> Result<(), Stop> {
    let ask = |request: &Value| client.ask(request, Duration::ZERO);
    let (request, view) = match what {
        What::Store { .. } => (json!({ "do": "about" }), None),
        What::View { .. } => (json!({ "do": "views" }), None),
        What::Datum { .. } | What::Fact { .. } | What::Set { .. } | What::Change { .. } => {
            (json!({ "do": "recent", "most": NEWEST }), None)
        }
        What::Alias { view: Some(view), .. } => (
            json!({ "do": "aliases", "without_fields": true, "part": { "most": SHOWN }, "asked": { "view": view } }),
            Some(view.as_str()),
        ),
        What::Answer { view: Some(view), .. } => (
            json!({ "do": "derived", "states": ["stale"], "most": SHOWN, "asked": { "view": view } }),
            Some(view.as_str()),
        ),
        What::Thread { view: Some(view), .. } => (
            json!({ "do": "threads", "most": SHOWN, "asked": { "view": view } }),
            Some(view.as_str()),
        ),
        What::Alias { .. } | What::Answer { .. } | What::Thread { .. } => (json!({ "do": "views" }), None),
        _ => return control(client, store, out, &Control::Status),
    };
    let answer = ask(&request)?;
    if out.format == Format::Json {
        say(&pretty(&answer));
        return Ok(());
    }
    let action = request["do"].as_str().unwrap_or_default();
    let said = |id: &str| text_of(client, &request, id);
    let typed = str::to_owned;
    let how = How {
        full: out.full,
        request: &request,
        said: &said,
        typed: &typed,
        thread: false,
    };
    let mut shown = Shown::new(out.steps());
    shown::show(action, &answer, &how, &mut shown);
    let mut steps = out.steps();
    match what {
        What::Store { .. } => {
            steps.offer(&["store", "show"], None);
            steps.offer(&["store", "check"], None);
            // A copy is made by somebody the store holds, and a new store holds nobody.
            if !answer["runner"].is_null() {
                steps.offer(&["store", "copy", FILE, "--by", IDENTITY], None);
            }
        }
        What::View { .. } => {
            steps.offer(&["view", "list"], None);
            steps.offer(&["view", "new", NAME, "--by", YOU], None);
        }
        What::Datum { .. } | What::Change { .. } | What::Fact { .. } | What::Set { .. } => {
            // Facts and members are read in a view, so the next command names one.
            let views = ask(&json!({ "do": "views" }))?;
            let first_view = called(&views["views"][0]);
            match what {
                What::Datum { .. } => {
                    match answer["changes"][0].is_null() {
                        true => steps.offer(&["datum", "capture", "--help"], None),
                        false => steps.offer(&["datum", "add", TEXT, "--by", IDENTITY], None),
                    }
                    let first = answer["changes"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|change| change["kind"] == "captured")
                        .find_map(|change| change["datums"][0]["id"].as_str());
                    if let Some(first) = first {
                        steps.offer(&["datum", "get", first], None);
                    }
                }
                What::Fact { .. } => match (fact_in(&answer), first_view) {
                    (Some(fact), Some(view)) => {
                        let thing = fact["connects"]["subject"][0].as_str().unwrap_or_default();
                        let field = fact["connects"]["field"][0].as_str().unwrap_or_default();
                        steps.offer(&["fact", "history", thing, field], Some(view));
                        let id = fact["id"].as_str().unwrap_or_default();
                        let words = [
                            "fact",
                            "edit",
                            "--fact",
                            id,
                            VALUE,
                            "--by",
                            IDENTITY,
                            "--meaning",
                            "recorded-wrongly",
                        ];
                        steps.offer(&words, Some(view));
                    }
                    _ => steps.offer(&["fact", "add", "--help"], None),
                },
                What::Set { .. } => match (set_in(&answer), first_view) {
                    (Some(set), Some(view)) => {
                        steps.offer(&["set", "show", set], Some(view));
                        let words = ["set", "add", set, "--name", NAME, "--by", IDENTITY];
                        steps.offer(&words, Some(view));
                    }
                    _ => steps.offer(&["set", "show", "--help"], None),
                },
                _ => {
                    steps.offer(&["change", "recent"], None);
                    steps.offer(&["change", "list"], None);
                }
            }
            if let (true, Some(point)) = (answer["more"] == true, answer["point"].as_str()) {
                steps.offer(&["change", "recent", "--before", point], None);
            }
        }
        What::Alias { .. } | What::Answer { .. } | What::Thread { .. } if view.is_none() => {
            let group = match what {
                What::Alias { .. } => "alias",
                What::Answer { .. } => "answer",
                _ => "thread",
            };
            match called(&answer["views"][0]) {
                Some(first) => steps.offer(&[group], Some(first)),
                None => shown.put(
                    "note",
                    "name a view with --view, once one is set up with `dna view new <name> --by <you>`",
                ),
            }
        }
        What::Alias { .. } => match answer["aliases"][0]["alias"].as_str() {
            Some(first) => {
                steps.offer(&["alias", "show", first], view);
                steps.offer(&["alias", "list"], view);
            }
            _ => steps.offer(&["alias", "add", "--help"], None),
        },
        What::Answer { .. } => {
            steps.offer(&["answer", "list"], view);
            if let Some(first) = answer["answers"][0]["id"].as_str() {
                steps.offer(&["answer", "check", first], view);
            }
        }
        _ => {
            steps.offer(&["thread", "list"], view);
            if let Some(first) = answer["answers"][0]["threads"][0]["id"].as_str() {
                steps.offer(&["thread", "post", first, TEXT, "--by", IDENTITY], view);
            }
        }
    }
    shown.steps = steps;
    out.shown(shown);
    Ok(())
}

/// `dna` alone: what the store holds.
fn home(client: &Client, store: &Path, out: &Out<'_>) -> Result<(), Stop> {
    let ask = |request: Value| client.ask(&request, Duration::ZERO);
    let about = ask(json!({ "do": "about" }))?;
    let views = ask(json!({ "do": "views" }))?;
    let recent_request = json!({ "do": "recent", "most": NEWEST });
    let recent = ask(recent_request.clone())?;
    if out.format == Format::Json {
        say(&pretty(&json!({ "store": about, "views": views, "changes": recent })));
        return Ok(());
    }
    let said = |id: &str| text_of(client, &recent_request, id);
    let typed = str::to_owned;
    let how = How {
        full: out.full,
        request: &recent_request,
        said: &said,
        typed: &typed,
        thread: false,
    };
    let mut shown = Shown::new(out.steps());
    shown.put("dna", place()?.display().to_string());
    shown.put(
        "about",
        "A database with one building block, the datum. A person, an event and the connection between them are each a datum.",
    );
    shown.put("file", store.display().to_string());
    let mut told = Shown::new(out.steps());
    shown::show("about", &about, &how, &mut told);
    shown.put("last", told.value().0["last"].clone());
    shown::show("views", &views, &how, &mut shown);
    shown::show("recent", &recent, &how, &mut shown);
    let mut steps = out.steps();
    let first = &views["views"][0];
    match called(first) {
        Some(first) => steps.offer(&["thread", "list"], Some(first)),
        None => steps.offer(&["view", "new", NAME, "--by", YOU], None),
    }
    steps.offer(&["change", "recent"], None);
    if !about["runner"].is_null() {
        steps.offer(&["datum", "add", TEXT, "--by", IDENTITY], None);
    }
    steps.offer(&["--help"], None);
    shown.steps = steps;
    out.shown(shown);
    Ok(())
}

fn act(typed: &Typed, out: &Out<'_>) -> Result<(), Stop> {
    // These need no store, and no place for one.
    match &typed.what {
        Some(What::Speaks) => {
            say(&serde_json::to_string(&Program::this()).unwrap_or_default());
            return Ok(());
        }
        Some(What::InstallThis { version }) => {
            say(&install::install_this(version)?);
            return Ok(());
        }
        Some(What::Update) => {
            let done = install::update(note)?;
            let told = serde_json::to_value(&done.told).unwrap_or_default();
            out.print(&told, vec![]);
            return done.trouble.map_or(Ok(()), |trouble| Err(Stop::from(trouble)));
        }
        _ => {}
    }
    // What is not understood is found before the store is touched.
    let input = typed.what.as_ref().map(understood).transpose()?.unwrap_or_default();
    // These are answered from the program itself.
    match &typed.what {
        Some(What::Docs { topic, find }) => return teach::docs(topic.as_deref(), find, out),
        Some(What::Skill) => {
            teach::skill(out);
            return Ok(());
        }
        _ => {}
    }
    let page = match &typed.what {
        Some(What::Open { page: Some(page), .. }) => &page[page.find('#').unwrap_or_default()..],
        _ => "",
    };
    let store = store_of(typed)?;
    match &typed.what {
        Some(What::Serve { idle_minutes }) => {
            return Ok(serve(&store, Duration::from_secs(idle_minutes * 60))?);
        }
        Some(What::Mcp { by, view }) => {
            let client = Client::of(&store)?;
            // Read once, so that what the text leads to later does not change who speaks.
            let by = by
                .as_deref()
                .map(|by| Names::new(&client, view.as_deref()).person(by))
                .transpose()?;
            agents::attend(client, agents::Agent { by, view: view.clone() });
            return Ok(());
        }
        Some(What::Change {
            what:
                Some(ChangeDo::List {
                    after,
                    follow: true,
                    view,
                    ..
                }),
        }) => return Ok(follow(&Client::of(&store)?, after, view.as_deref())?),
        _ => {}
    }
    let client = Client::of(&store)?;
    if let Some(what) = &typed.what {
        let cli = Cli {
            client: &client,
            out,
            conditions: input.conditions.clone(),
        };
        if perform(&cli, what, input)? {
            return Ok(());
        }
    }
    match &typed.what {
        None => home(&client, &store, out),
        Some(What::Open { no_browser, .. }) => open(&client, out, page, *no_browser),
        Some(What::Door { speaks, oldest_service }) => {
            let program = Program {
                speaks: *speaks,
                oldest_service: *oldest_service,
                ..Program::default()
            };
            let door = client.on_behalf_of(program).door()?;
            say(&serde_json::to_string(&door).unwrap_or_default());
            Ok(())
        }
        Some(What::Service { what: Some(what) }) => control(&client, &store, out, what),
        Some(what) => group(&client, &store, out, what),
    }
}

fn control(client: &Client, store: &Path, out: &Out<'_>, what: &Control) -> Result<(), Stop> {
    let waits = || {
        note(&format!(
            "The service of the store at {} is making a copy. DNA waits until it ended. --now ends it instead.",
            store.display()
        ));
    };
    let told = match what {
        Control::Status => client.state(),
        Control::Start => client.start_service(),
        Control::Stop { now } => client.stop(*now, waits),
        Control::Restart { now } => client.restart(*now, waits),
    }?;
    if told["erasing"] == true {
        note("An erasure is not finished. It goes on when a service runs again.");
    }
    out.print(&told, vec![]);
    Ok(())
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

/// Prints a line. A reader that stopped, such as `head`, is not a failure.
fn say(line: &str) -> bool {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").and_then(|()| out.flush()).is_ok()
}

/// Tells a person something beside the answer. What DNA does goes on when nobody reads it any more, such as after `head`.
fn note(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// Opens the dashboard, at a page when its address is given. Only the part after `#` names the page.
fn open(client: &Client, out: &Out<'_>, page: &str, no_browser: bool) -> Result<(), Stop> {
    let address = format!("{}{page}", client.address()?);
    if !no_browser && browser::open(&address) {
        out.print(&json!({ "dashboard": "opens in the browser" }), vec![]);
        return Ok(());
    }
    if !no_browser {
        note("No browser could be started here.");
    }
    note("This address opens the dashboard once, within 5 minutes:");
    out.print(&json!({ "address": address }), vec![]);
    Ok(())
}

fn follow(client: &Client, after: &str, view: Option<&str>) -> Result<(), Value> {
    let ask = |after: &Value, wait| {
        let request = json!({ "do": "changes", "after": after, "view": view });
        client.ask(&request, wait)
    };
    // "now" is settled first, and told at once. Whoever stops before the first change can go on from there (R303).
    let mut after = if after == "now" {
        let point = ask(&after.into(), Duration::ZERO)?["point"].clone();
        if !say(&json!({ "point": point }).to_string()) {
            return Ok(());
        }
        point
    } else {
        after.into()
    };
    loop {
        let answer = match ask(&after, Duration::from_secs(30)) {
            // Asking for changes changes nothing, so it is safe to ask again.
            Err(refused) if refused["cause"] == "result-not-known" => continue,
            answer => answer?,
        };
        for change in answer["changes"].as_array().into_iter().flatten() {
            if !say(&change.to_string()) {
                return Ok(());
            }
        }
        after = answer["point"].clone();
    }
}
