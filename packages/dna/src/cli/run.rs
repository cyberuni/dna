//! Does what was typed: asks the service, and prints what it answers or why it refused.

use super::{
    browser, encode, examples, facts, gone,
    gone_commands::{self, Here},
    gone_options,
    included::Placed,
    init, lists, log,
    names::{is_identity, Names},
    offers,
    paging::{Limit, Page, Paged, Texts, EVERY},
    setting::{self, Setting, UNSET},
    shown::{self, who, How, Shown},
    steps::{self, called, Steps, Word, ALIAS, FILE, IDENTITY, NAME, VALUE, VIEW},
    teach, views,
    was_member::{self, Before},
    Control, DatumDo, Format, StoreDo, Typed, ViewDo, What,
};
use crate::{
    agents, install,
    service::{for_a_reader, place, renamed, serve, usual_place, Client, Failure, Program, Trial, NO_VIEW_YET},
};
use clap::{
    error::{ContextKind, ContextValue, ErrorKind},
    parser::ValueSource,
    ArgMatches, CommandFactory, FromArgMatches, ValueEnum,
};
use serde_json::{json, Map, Value};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{Arc, OnceLock},
    time::Duration,
};

/// The most items of a list that are shown, when the command says nothing of how many.
pub const SHOWN: usize = 30;
/// The most rows of a table in JSON, and of the newest things and notes with `--limit all`.
pub const LISTED: usize = 100;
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
    /// Nothing was sent, and what was likely meant may be typed.
    Misread(Value, Box<Told>),
}

/// What may be typed after a refusal of a command that this command line composed.
pub enum Told {
    /// Datums to show, and the view.
    Datums(Vec<String>, Option<String>),
    /// What a text leads to, the one of them to give an alias, and the view.
    Several(Vec<String>, String, String),
    Recent,
    /// The aliases of the view.
    Aliases(String),
    /// The datum, to show what holds for it and its aliases, and the view.
    Aliased(String, String),
    /// What a taken alias leads to, the alias, the author, and the view.
    Taken(Vec<String>, String, String, String),
    /// The alias, one of those it leads to, the author, and the view.
    Remove(String, String, String, String),
    /// The alias and the new one, one of those it leads to, the author, and the view.
    Change([String; 2], String, String, String),
    /// The text that leads to nothing in the view in use, and what it leads to elsewhere, each with the views that have it.
    Elsewhere(String, Vec<(String, Vec<String>)>),
    /// The words of the command that needs a view, and one of the views, or none when there are too many to choose for
    /// the one who asks.
    InView(Vec<String>, Option<String>),
    /// The words of a command as they should have been typed, and the view.
    Again(Vec<String>, Option<String>),
    /// Commands as their words, and the view.
    Commands(Vec<Vec<Word>>, Option<String>),
    /// The variable that is wrong.
    Unset(&'static str),
    /// The topics that are near the one that no page has.
    Pages(Vec<&'static str>),
    /// The words that name nothing, the view, and whether something that is removed had this name.
    Search(String, String, bool),
}

impl Stop {
    pub fn refused(cause: &str, message: impl Into<String>) -> Self {
        Stop::Refused(json!({ "cause": cause, "message": message.into() }))
    }

    pub fn offered(refused: Value, next: Told) -> Self {
        Stop::Offered(refused, next.into())
    }

    pub fn misread(refused: Value, next: Told) -> Self {
        Stop::Misread(refused, next.into())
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
    pub limit: Option<Limit>,
    pub texts: Texts,
    typed: steps::Typed<'a>,
    /// `DNA_VIEW`, for a command that looks at it.
    setting: RefCell<Option<Setting>>,
    /// Whether something was left out that `--limit all` shows, beside what the answer offers itself.
    pub leaves_out: Cell<bool>,
    /// The store, and the view in use, to look at what an answer shows.
    asks: RefCell<Option<(Client, Option<String>)>>,
    /// Whether the command can be done again to see more of its answer, because it records nothing.
    only_reads: bool,
    /// Whether the command takes `--view`.
    takes_a_view: bool,
    /// The command is only tried: it prints nothing and records nothing.
    trial: Option<Arc<Trial>>,
}

/// Adds a note to what is told, after the one that is there.
fn noted(value: &mut Value, note: &str) {
    if note.is_empty() || !value.is_object() {
        return;
    }
    value["note"] = match value["note"].as_str() {
        Some(said) => format!("{said}. {note}").into(),
        None => note.into(),
    };
}

impl Out<'_> {
    pub fn is_json(&self) -> bool {
        self.format == Format::Json
    }

    pub fn json(&self, value: &Value) {
        if self.trial.is_some() {
            return;
        }
        let mut value = for_a_reader(value.clone());
        if let Some(note) = self.setting.borrow().as_ref().and_then(Setting::note) {
            noted(&mut value, &note);
        }
        say(&pretty(&value));
    }

    /// Whether `DNA_VIEW` names nothing that can be used, for a command that looks at it.
    fn has_wrong_setting(&self) -> bool {
        self.setting.borrow().as_ref().is_some_and(Setting::is_wrong)
    }

    /// Whether the command itself names the view, and not only the environment or the store.
    pub fn names_a_view(&self) -> bool {
        steps::names_a_view(self.typed.words)
    }

    /// The words that were typed.
    pub fn words(&self) -> &[String] {
        self.typed.words
    }

    pub fn steps(&self) -> Steps<'_> {
        Steps::new(self.typed)
    }

    /// A long text as it is shown.
    pub fn cut(&self, value: Value) -> Value {
        self.texts.cut(value)
    }

    /// Text that is its own form, such as a page.
    pub fn text(&self, text: &str) {
        say(text);
    }

    pub(super) fn print(&self, value: &Value, steps: Vec<String>) {
        self.print_with(value, steps, &[]);
    }

    /// The same, of which these columns are fields.
    fn print_with(&self, value: &Value, mut steps: Vec<String>, fields: &[String]) {
        if self.trial.is_some() {
            return;
        }
        let mut value = value.clone();
        if let Some(note) = self.setting.borrow().as_ref().and_then(Setting::note) {
            noted(&mut value, &note);
            if !steps.is_empty() || !note.is_empty() {
                steps.insert(0, UNSET.into());
            }
        }
        let mut lines = match self.format {
            Format::Json => {
                say(&pretty(&value));
                return;
            }
            Format::Toon => encode::toon(&value),
            Format::Text => encode::text(&value, fields),
        };
        if !steps.is_empty() {
            lines.push(format!("help[{}]:", steps.len()));
            lines.extend(steps.into_iter().map(|step| format!("  {step}")));
        }
        say(&lines.join("\n"));
    }

    /// What is told is about this view.
    pub fn is_about(&self, view: &str) {
        if let Some((_, used)) = &mut *self.asks.borrow_mut() {
            *used = Some(view.to_owned());
        }
    }

    pub fn shown(&self, shown: Shown<'_>) {
        self.shown_beside(shown, None);
    }

    /// The same for what a command changed, with a part that also shows what it did not change. Nothing is offered for a
    /// removed view or list that is only there.
    pub fn shown_beside(&self, mut shown: Shown<'_>, beside: Option<&str>) {
        let fields = std::mem::take(&mut shown.fields);
        let (value, mut steps) = shown.value();
        if self.only_reads {
            let view = self.asks.borrow().as_ref().and_then(|(_, view)| view.clone());
            let view = view.as_deref().filter(|_| self.takes_a_view);
            if self.leaves_out.get() {
                steps.again_whole(view);
            }
            if self.texts.was_cut.get() {
                steps.again_uncut(view);
            }
        }
        if let Some((client, view)) = &*self.asks.borrow() {
            let mut of_it = value.clone();
            if let (Some(of_it), Some(beside)) = (of_it.as_object_mut(), beside) {
                of_it.shift_remove(beside);
            }
            gone::offer(&Names::new(client, None), &of_it, view.as_deref(), &mut steps);
        }
        self.print_with(&value, steps.all(), &fields);
    }
}

/// The options of any command that take a value, so that the value is not taken for a command.
pub fn valued() -> &'static HashSet<String> {
    fn add(command: &clap::Command, found: &mut HashSet<String>) {
        for arg in command.get_arguments().filter(|arg| arg.get_action().takes_values()) {
            let all = arg.get_long_and_visible_aliases().into_iter().flatten();
            found.extend(all.map(|long| format!("--{long}")));
            found.extend(arg.get_short().map(|short| format!("-{short}")));
        }
        command.get_subcommands().for_each(|one| add(one, found));
    }
    static VALUED: OnceLock<HashSet<String>> = OnceLock::new();
    VALUED.get_or_init(|| {
        let mut found = HashSet::from(["--instance".to_owned(), "--voice".to_owned()]);
        add(&Typed::command(), &mut found);
        add(&gone_commands::tree(), &mut found);
        found
    })
}

/// What the words name in a tree of commands, as far as they are understood, and whether that is a command with none under
/// it. A word that is the value of an option names nothing.
pub fn walk(tree: &clap::Command, words: &[String]) -> (Vec<String>, bool) {
    let mut at = tree;
    let mut path = vec![];
    let mut words = words.iter().take_while(|word| *word != "--");
    while let Some(word) = words.next() {
        if word.starts_with('-') {
            if valued().contains(word) {
                words.next();
            }
            continue;
        }
        let Some(next) = at.find_subcommand(word) else {
            break;
        };
        at = next;
        path.push(word.clone());
    }
    (path, !at.has_subcommands())
}

fn node(words: &[String]) -> Vec<String> {
    walk(&Typed::command(), words).0
}

/// The commands that programs run. They keep their forms.
fn is_for_programs(path: &[String], words: &[String]) -> bool {
    match path.first().map(String::as_str) {
        Some("door" | "speaks" | "serve" | "mcp" | "install-this") => true,
        Some("log") => words
            .iter()
            .take_while(|word| *word != "--")
            .any(|word| word == "--follow"),
        _ => false,
    }
}

/// The variable that says how answers are written, for a command without `--format` (commands#R575).
const FORM: &str = "DNA_FORMAT";

/// The form that the variable names. It is refused when it names none. An empty text says nothing.
fn form_set() -> Result<Option<Format>, Stop> {
    let Some(set) = std::env::var_os(FORM).filter(|set| !set.is_empty()) else {
        return Ok(None);
    };
    let set = set.to_string_lossy();
    Format::from_str(&set, false).map(Some).map_err(|_| {
        let message = format!("DNA_FORMAT is {set:?}, and an answer is written as toon, json, or text");
        let refused = json!({ "cause": "not-understood", "message": message });
        Stop::misread(refused, Told::Unset(FORM))
    })
}

/// How an answer is written, or a refusal when nothing says it in a way that is understood.
fn form_of(asked: Option<Format>) -> Format {
    asked.or_else(|| form_set().ok().flatten()).unwrap_or(Format::Toon)
}

/// The form for words that were not understood as a whole. A form that is none is written as TOON.
fn asked_form(words: &[String]) -> Format {
    let mut words = words.iter().take_while(|word| *word != "--");
    let mut asked = None;
    while let Some(word) = words.next() {
        let value = match word.strip_prefix("--format") {
            Some("") => words.next().map(String::as_str),
            Some(value) => value.strip_prefix('='),
            None => None,
        };
        if let Some(value) = value {
            match Format::from_str(value, false) {
                Ok(form) => asked = Some(form),
                Err(_) => return Format::Toon,
            }
        }
    }
    form_of(asked)
}

/// Whether help or the version is all that is asked for, which no form changes.
fn is_a_question_of_help(words: &[String]) -> bool {
    let mut words = words.iter().take_while(|word| *word != "--");
    words.any(|word| ["--help", "-h", "--version", "-V"].contains(&word.as_str()))
}

pub fn run() -> ExitCode {
    // Asked first, because the file of this program can be replaced while it runs.
    let _ = place();
    // No view has an empty name, so a variable that is empty names none (reach#R883).
    if std::env::var_os("DNA_VIEW").is_some_and(|view| view.is_empty()) {
        std::env::remove_var("DNA_VIEW");
    }
    let words: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let in_full = encode::as_of_now(&words);
    let is_as_typed = in_full.is_none();
    let words = in_full.unwrap_or(words);
    let gone = gone_commands::path(&words);
    let path = gone.clone().unwrap_or_else(|| node(&words));
    let programs = is_for_programs(&path, &words);
    if !programs && !is_a_question_of_help(&words) {
        if let Err(stop) = form_set() {
            return refuse(stop, Format::Toon, &path, false, (&words, None), false);
        }
    }
    let gone_path = gone.clone();
    let command = match gone {
        Some(_) => gone_commands::tree(),
        None => examples::shown(Typed::command()),
    };
    let (mut reads_old, mut view, mut by, mut limit) = (false, None, None, None);
    let parsed = match &gone {
        Some(path) => gone_commands::read(path, &words),
        None if is_as_typed => command.clone().try_get_matches(),
        None => command
            .clone()
            .try_get_matches_from(["dna".to_owned()].iter().chain(&words)),
    };
    let parsed = parsed.and_then(|matches| {
        reads_old = reads_old_variable(&command, &matches);
        view = view_typed(&matches);
        by = by_typed(&matches);
        limit = limit_typed(&matches);
        match gone {
            Some(_) => gone_commands::typed(&matches),
            None => Typed::from_arg_matches(&matches),
        }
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
            let format = asked_form(&words);
            let is_unknown = error.kind() == ErrorKind::UnknownArgument;
            let follows = path == ["log"];
            let can_be_gone = is_unknown && gone_path.is_none() && (!programs || follows);
            if let Some(stop) = gone_options::told(&words).filter(|_| can_be_gone) {
                let store = typed_store(&words);
                // The store is only asked when it is there.
                let place = store.clone().map(PathBuf::from).or_else(|| usual_place().ok());
                let client = place.filter(|place| place.exists());
                let client = client.and_then(|place| Client::of(&place).ok());
                let client = client.map(|client| client.on_trial(Trial::within(ASKED_FOR)));
                let stop = gone_options::settled(stop, client.as_ref());
                return refuse(stop, format, &path, programs, (&words, store.as_deref()), false);
            }
            if lacks_who(&error) {
                let store = typed_store(&words);
                let message = "say who does this with --by, or set DNA_BY";
                let stop = match is_new(store.clone().map(PathBuf::from)) {
                    Err(refused) => {
                        let next = match refused["cause"] == "store-gone" {
                            true => vec![vec!["service".into()]],
                            false => vec![],
                        };
                        Stop::misread(refused, Told::Commands(next, None))
                    }
                    Ok(true) => {
                        let message = format!("{message}. The store has no view yet: `dna init` makes the first one");
                        let refused = json!({ "cause": "not-understood", "message": message });
                        let help = path.iter().map(|word| word.clone().into()).chain(["--help".into()]);
                        Stop::misread(refused, Told::Commands(vec![init::command(), help.collect()], None))
                    }
                    Ok(false) => Stop::NotUnderstood(message.into()),
                };
                let named = words
                    .iter()
                    .any(|word| word == "--store" || word.starts_with("--store="));
                return refuse(
                    stop,
                    format,
                    &path,
                    programs,
                    (&words, store.as_deref().filter(|_| named)),
                    false,
                );
            }
            return refuse(
                Stop::NotUnderstood(said),
                format,
                &path,
                programs,
                (&words, None),
                false,
            );
        }
    };
    let format = form_of(typed.format);
    let store = typed.store.as_deref().map(|store| store.display().to_string());
    // A store that the environment names is named there for the next command too.
    let named = words
        .iter()
        .any(|word| word == "--store" || word.starts_with("--store="));
    let out = Out {
        format,
        limit,
        texts: Texts {
            whole: typed.no_truncate,
            ..Texts::default()
        },
        typed: steps::Typed {
            words: &words,
            store: store.as_deref().filter(|_| named),
            sent: None,
        },
        setting: RefCell::default(),
        asks: RefCell::default(),
        leaves_out: Cell::default(),
        only_reads: only_reads(&path),
        takes_a_view: view.is_some(),
        trial: None,
    };
    let done = match (programs, &typed) {
        _ if reads_old => Err(Stop::NotUnderstood(
            "the variable DNA_INSTANCE is now DNA_VIEW: set DNA_VIEW, or unset DNA_INSTANCE".into(),
        )),
        (true, Typed { no_truncate: true, .. }) => {
            let why = "--no-truncate is not understood by this command";
            Err(Stop::NotUnderstood(why.into()))
        }
        (
            true,
            Typed {
                format: Some(asked), ..
            },
        ) if !(path.first().is_some_and(|one| one == "log") && *asked != Format::Toon) => {
            let why = match path.first().is_some_and(|one| one == "log") {
                true => "--format toon is not understood with --follow, because it says first how many rows come",
                false => "--format is not understood by this command",
            };
            Err(Stop::NotUnderstood(why.into()))
        }
        _ => act(&typed, &out, view, by.as_deref()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(stop) => {
            let is_wrong = out
                .setting
                .borrow()
                .as_ref()
                .is_some_and(|setting| setting.is_wrong_after(&stop));
            refuse(stop, format, &path, programs, (&words, out.typed.store), is_wrong)
        }
    }
}

/// The command or the option that was not understood, when it has an old name, with its new one.
fn old_name(error: &clap::Error, words: &[String]) -> Option<String> {
    [ContextKind::InvalidSubcommand, ContextKind::InvalidArg]
        .iter()
        .find_map(|kind| match error.get(*kind)? {
            ContextValue::String(old) => {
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
    takes && !named
}

/// The commands that may help after a refusal, each of which is not refused itself.
fn after_refusal(refused: &Value, store: Option<&str>) -> Vec<String> {
    let mut steps = Steps::new(steps::Typed {
        words: &[],
        store,
        sent: None,
    });
    match refused["cause"].as_str().unwrap_or_default() {
        "no-view" | "not-a-view" | "not-a-view-yet" | "name-in-use" | "view-stays" => {
            steps.offer(&["view", "list"], None)
        }
        "not-held" | "another-store" | "not-an-identity" | "result-not-known" | "later-than-now" => {
            steps.offer(&["log", "--all"], None)
        }
        "removed-view" => {
            if let Some(view) = refused["found"][0].as_str() {
                steps.offer(&["view", "show", view], None);
            }
            steps.offer(&["view", "list"], None);
        }
        "damaged" => steps.offer(&["store", "check"], None),
        // Its service is the last that has the data, so none is told to end it.
        "store-gone" => steps.offer(&["service"], None),
        "already-there" => {
            let found = refused["found"].as_array().into_iter().flatten();
            let found: Vec<String> = found.filter_map(Value::as_str).map(Into::into).collect();
            steps.datums(&found, None);
        }
        _ => {}
    }
    steps.all()
}

/// The commands that are offered after a refusal of a composed command.
fn next_steps(next: Told, words: &[String], store: Option<&str>) -> Vec<String> {
    use steps::written;
    let mut steps = Steps::new(steps::Typed {
        words: &[],
        store,
        sent: None,
    });
    match next {
        Told::Datums(found, view) => steps.datums(&found, view.as_deref()),
        Told::Several(found, other, view) => {
            steps.datums(&found, Some(&view));
            // An alias is given in a view, so with none in use the command would be refused.
            if !view.is_empty() {
                steps.offer(&["alias", "add", &other, ALIAS, "--by", IDENTITY], Some(&view));
            }
        }
        Told::Recent => steps.offer(&["log", "--all"], None),
        Told::Aliases(view) => steps.offer(&["alias", "list"], Some(&view)),
        Told::Aliased(datum, view) => steps.offer(&["datum", "show", &datum], Some(&view)),
        Told::Taken(found, alias, by, view) => {
            let ids: Vec<_> = found.iter().map(String::as_str).collect();
            steps.datums(&found, Some(&view));
            let alias = written(&alias);
            let mut words = vec!["alias", "remove", &alias];
            if let [first, _, ..] = ids.as_slice() {
                words.extend(["--of", first]);
            }
            words.extend(["--by", &by]);
            steps.offer(&words, Some(&view));
        }
        Told::Remove(alias, of, by, view) => {
            let alias = written(&alias);
            steps.offer(&["alias", "remove", &alias, "--of", &of, "--by", &by], Some(&view));
        }
        Told::Change([alias, new], of, by, view) => {
            let [alias, new] = [written(&alias), written(&new)];
            steps.offer(
                &["alias", "change", &alias, &new, "--of", &of, "--by", &by],
                Some(&view),
            );
        }
        Told::Elsewhere(text, each) => {
            for (id, views) in each {
                match views.as_slice() {
                    // Its identity is taken in every view.
                    [] => steps.again_as(words, &text, &id),
                    [one] => steps.again_within(words, one),
                    _ => steps.again_within(words, VIEW),
                }
            }
        }
        Told::InView(words, view) => {
            let view = view.as_deref().unwrap_or(VIEW);
            steps.export("DNA_VIEW", view);
            steps.again_in(words, view);
            steps.offer(&["view", "list"], None);
        }
        Told::Again(words, view) => steps.again_with(words, view.as_deref()),
        Told::Commands(commands, view) => {
            for words in commands {
                let words: Vec<&str> = words.iter().map(|word| word.as_ref()).collect();
                steps.offer(&words, view.as_deref());
            }
        }
        Told::Search(words, view, is_removed) => {
            if is_removed {
                steps.search(&words, &view, true);
            }
            steps.search(&words, &view, false);
        }
        Told::Unset(name) => return vec![format!("unset {name}")],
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
    }
    steps.all()
}

/// How long the questions that a refusal asks take together at most, before its trials. It is long enough for a busy
/// machine, because some of them decide how the refusal is worded.
const ASKED_FOR: Duration = Duration::from_secs(3);

/// How long the trials of one refusal take together at most.
const TRIED_FOR: Duration = Duration::from_secs(1);

/// What came of one offered command that was tried.
enum Tried {
    /// It would be done, or cannot be tried.
    Done,
    Refused(Value),
}

/// The offered commands that would be done, and those that would not. Each is tried, and records nothing (reach#R583). Once
/// the service does not answer in time, the rest is offered as it is.
fn tried(steps: Vec<String>) -> (Vec<String>, Vec<(String, Value)>) {
    let trial = Trial::within(TRIED_FOR);
    let (mut good, mut dropped) = (vec![], vec![]);
    for line in steps {
        match would_be_done(&line, &trial) {
            Tried::Refused(why) if !trial.is_lost() => dropped.push((line, why)),
            _ => good.push(line),
        }
    }
    (good, dropped)
}

/// The commands to offer after a refusal, and those of them that were left out. The typed command in a view that is not
/// named yet is offered as it is (reach#R1183).
fn next_steps_that_can_be(
    next: Told,
    words: &[String],
    store: Option<&str>,
    is_wrong: bool,
) -> (Vec<String>, Vec<(String, Value)>) {
    let is_tried = !matches!(next, Told::InView(..) | Told::Pages(_) | Told::Unset(_));
    let steps = next_steps(next, words, store);
    if !is_tried {
        return (steps, vec![]);
    }
    if is_wrong {
        std::env::remove_var("DNA_VIEW");
    }
    tried(steps)
}

fn path_of(line: &str) -> Vec<String> {
    steps::read(line, &|_| Some("x".into())).map_or_else(Vec::new, |words| node(&words))
}

/// The view that a command is done in: the one it names, or that of the environment. A request names its own.
fn view_of(words: &[String]) -> Option<String> {
    if node(words).first().is_some_and(|group| group == "request") {
        let request: Value = words.iter().find_map(|word| serde_json::from_str(word).ok())?;
        let named = request["view"].as_str().or_else(|| request["asked"]["view"].as_str());
        return named.map(Into::into);
    }
    let mut before = words.iter().take_while(|word| *word != "--");
    let mut found = None;
    while let Some(word) = before.next() {
        match word.strip_prefix("--view") {
            Some("") => found = before.next().cloned(),
            Some(value) if value.starts_with('=') => found = Some(value[1..].into()),
            _ => {}
        }
    }
    found.or_else(setting::named)
}

/// Whether an offered command names another view than the typed one is done in. What is wrong there is not told, whatever
/// made the offer (reach#R1318).
fn is_in_another_view(line: &str, typed: &[String]) -> bool {
    let words = steps::read(line, &|_| Some("x".into())).unwrap_or_default();
    let Some(there) = view_of(&words) else { return false };
    let Some(here) = view_of(typed) else { return true };
    if there == here {
        return false;
    }
    let store = typed_store(typed).map(PathBuf::from).or_else(|| usual_place().ok());
    let client = store.and_then(|store| Client::of(&store).ok());
    let client = client.map(|client| client.on_trial(Trial::within(TRIED_FOR)));
    let id = |view: &str| {
        let view = client
            .as_ref()?
            .ask(&json!({ "do": "view", "view": view }), Duration::ZERO);
        view.ok()?["view"].as_str().map(str::to_owned)
    };
    id(&there).is_none_or(|there| id(&here) != Some(there))
}

/// Adds to a refusal what else is wrong: why the typed command was not offered in a mended form (reach#R1318).
fn tells_the_rest(refused: &mut Value, dropped: &[(String, Value)]) {
    let said = refused["message"].as_str().unwrap_or_default().to_owned();
    // The text that stands for several, in quotes, with which such a refusal begins.
    let several = serde_json::Deserializer::from_str(&said).into_iter::<String>().next();
    let several = several
        .and_then(Result::ok)
        .filter(|_| refused["cause"] == "several-named");
    let found: Vec<&str> = refused["found"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    let once = |all: Vec<String>| {
        let mut each: Vec<String> = vec![];
        for one in all {
            if !each.contains(&one) && !said.contains(&one) {
                each.push(one);
            }
        }
        each
    };
    let whys = dropped.iter().filter_map(|(_, why)| why["message"].as_str());
    let as_told: Vec<String> = whys.map(Into::into).collect();
    let mut all = once(as_told.clone());
    if let Some(text) = several {
        // What is so for each of them is told once, of the text.
        let of_text = as_told.iter().map(|why| {
            found.iter().fold(why.clone(), |why, id| {
                let quoted = format!("{text:?}");
                named_as(&why.replace(&format!("{id:?}"), &quoted), id, &quoted)
            })
        });
        let of_text = once(of_text.collect());
        if all.len() > 1 && of_text.len() == 1 && dropped.len() == found.len() {
            all = of_text;
        }
    }
    // Each stands as it is, since it can begin with an identity or a word of DNA.
    let all: Vec<String> = all.iter().map(|why| format!("Besides, {why}")).collect();
    if !all.is_empty() {
        refused["message"] = [vec![said], all].concat().join(". ").into();
    }
}

/// The text with a name in place of an identity, but not of a longer one that begins the same.
fn named_as(text: &str, id: &str, name: &str) -> String {
    let mut parts = text.split(id);
    let mut told = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        told += if part.starts_with(|one: char| one.is_ascii_digit()) {
            id
        } else {
            name
        };
        told += part;
    }
    told
}

/// Whether an offered command would be done, as far as it can be tried: one that has a placeholder for something that has to
/// be there cannot, nor one of a group that does more than ask and record.
fn would_be_done(line: &str, trial: &Arc<Trial>) -> Tried {
    if trial.is_lost() {
        return Tried::Done;
    }
    let person = || {
        let store = steps::read(line, &|_| Some("x".into())).and_then(|words| typed_store(&words));
        let client = Client::of(&store.map(PathBuf::from).or_else(|| usual_place().ok())?).ok()?;
        let client = client.on_trial(trial.clone());
        let views = client.ask(&json!({ "do": "views", "most": 1 }), Duration::ZERO).ok()?;
        let view = client.ask(
            &json!({ "do": "view", "view": views["views"][0]["id"] }),
            Duration::ZERO,
        );
        view.ok()?["recording"]["by"].as_str().map(Into::into)
    };
    let fill = |word: &str| match word {
        _ if word == IDENTITY => person(),
        _ if word == NAME || word == steps::TEXT => Some("something new".into()),
        _ => None,
    };
    let Some(words) = steps::read(line, &fill) else {
        return Tried::Done;
    };
    if words.iter().any(|word| word == "--follow") {
        return Tried::Done;
    }
    let path = node(&words);
    let can_be_tried = [
        "datum", "fact", "field", "alias", "list", "view", "log", "request", "gui",
    ];
    if !path.first().is_some_and(|group| can_be_tried.contains(&group.as_str())) || is_for_programs(&path, &words) {
        return Tried::Done;
    }
    let (mut view, mut by, mut limit) = (None, None, None);
    let named = [vec!["dna".to_owned()], words.clone()].concat();
    let parsed = examples::shown(Typed::command()).try_get_matches_from(named);
    let parsed = parsed.and_then(|matches| {
        view = view_typed(&matches);
        by = by_typed(&matches);
        limit = limit_typed(&matches);
        Typed::from_arg_matches(&matches)
    });
    let typed = match parsed {
        Ok(typed) => typed,
        Err(error) if error.use_stderr() => return Tried::Refused(Value::Null),
        Err(_) => return Tried::Done,
    };
    // It would read what somebody types.
    if matches!(&typed.what, Some(What::Request { json }) if json == "-") {
        return Tried::Done;
    }
    // To try it in a store that is not there would make one.
    let store = typed.store.clone().map_or_else(|| usual_place().ok(), Some);
    if !store.as_ref().is_some_and(|store| store.exists()) {
        return Tried::Done;
    }
    let out = Out {
        format: Format::Toon,
        limit,
        texts: Texts::default(),
        typed: steps::Typed {
            words: &words,
            store: None,
            sent: None,
        },
        setting: RefCell::default(),
        asks: RefCell::default(),
        leaves_out: Cell::default(),
        only_reads: false,
        takes_a_view: false,
        trial: Some(trial.clone()),
    };
    let done = match &typed.what {
        // It would open the browser, so only its page is looked up.
        Some(What::Gui { page, view, .. }) => {
            let client = store.and_then(|store| Client::of(&store).ok());
            let page = page.as_deref().zip(client.map(|client| client.on_trial(trial.clone())));
            page.map_or(Ok(()), |(page, client)| {
                page_of(&client, page, view.as_deref()).map(drop)
            })
        }
        _ => act(&typed, &out, view, by.as_deref()),
    };
    match done {
        _ if trial.take_reached() => Tried::Done,
        Ok(()) => Tried::Done,
        Err(Stop::Refused(refused) | Stop::Offered(refused, _) | Stop::Misread(refused, _)) => Tried::Refused(refused),
        Err(Stop::NotUnderstood(why)) => Tried::Refused(json!({ "message": why })),
    }
}

/// Whether `DNA_VIEW` alone keeps one of these commands from being done, after a command that does not look at it. It is
/// set aside then.
fn is_only_done_without_a_view(refused: &Value, steps: &[String]) -> bool {
    // After these the store is not asked again.
    let is_quiet = ["result-not-known", "store-gone", "damaged"]
        .iter()
        .any(|cause| refused["cause"] == *cause);
    let Some(named) = setting::named().filter(|_| !is_quiet && !steps.is_empty()) else {
        return false;
    };
    if tried(steps.to_vec()).1.is_empty() {
        return false;
    }
    std::env::remove_var("DNA_VIEW");
    let is_it = tried(steps.to_vec()).1.is_empty();
    if !is_it {
        std::env::set_var("DNA_VIEW", named);
    }
    is_it
}

fn refuse(
    stop: Stop,
    format: Format,
    path: &[String],
    programs: bool,
    (words, store): (&[String], Option<&str>),
    mut is_wrong: bool,
) -> ExitCode {
    let is_install = path.first().is_some_and(|one| one == "install-this");
    let help = |dropped: &[(String, Value)]| {
        // A command that is gone has no help of its own, but the one in its place has.
        if let Some((line, _)) = dropped.first() {
            return vec![format!("dna {} --help", path_of(line).join(" "))];
        }
        let path = if gone_commands::path(words).is_some() {
            &[]
        } else {
            path
        };
        vec![format!("dna {} --help", path.join(" ")).replace("  ", " ")]
    };
    let (mut refused, status, mut steps) = match stop {
        Stop::NotUnderstood(why) => (
            json!({ "cause": "not-understood", "message": why }),
            ExitCode::from(NOT_UNDERSTOOD),
            help(&[]),
        ),
        Stop::Refused(refused) => {
            let steps = after_refusal(&refused, store);
            if !is_wrong {
                is_wrong = is_only_done_without_a_view(&refused, &steps);
            }
            (refused, ExitCode::FAILURE, steps)
        }
        Stop::Offered(mut refused, next) => {
            let (steps, mut dropped) = next_steps_that_can_be(*next, words, store, is_wrong);
            offers::say_of_offers(&mut refused, !steps.is_empty());
            dropped.retain(|(line, _)| path_of(line) == path && !is_in_another_view(line, words));
            if !steps.iter().any(|line| path_of(line) == path) {
                tells_the_rest(&mut refused, &dropped);
            }
            (refused, ExitCode::FAILURE, steps)
        }
        Stop::Misread(mut refused, next) => {
            let (steps, dropped) = next_steps_that_can_be(*next, words, store, is_wrong);
            offers::say_of_offers(&mut refused, !steps.is_empty());
            if steps.is_empty() {
                let here = dropped.iter().filter(|(line, _)| !is_in_another_view(line, words));
                tells_the_rest(&mut refused, &here.cloned().collect::<Vec<_>>());
            }
            let steps = match steps.is_empty() && refused["cause"] == "not-understood" {
                true => help(&dropped),
                false => steps,
            };
            (refused, ExitCode::from(NOT_UNDERSTOOD), steps)
        }
    };
    // Each other step is offered as it is without that setting (reach#R583).
    if is_wrong && !steps.is_empty() {
        steps.insert(0, UNSET.into());
    }
    let message = refused["message"].as_str().unwrap_or_default().to_owned();
    if is_install {
        // A person reads it, in the middle of what the install command says.
        note(&message);
    } else if programs && !path.first().is_some_and(|one| one == "log") {
        note(&refused.to_string());
    } else if programs || format == Format::Json {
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
                .map(|(name, value)| (name.clone(), in_rows(value))),
        );
        let out = Out {
            format,
            limit: None,
            texts: Texts::default(),
            typed: steps::Typed {
                words: &[],
                store,
                sent: None,
            },
            setting: RefCell::default(),
            asks: RefCell::default(),
            leaves_out: Cell::default(),
            only_reads: false,
            takes_a_view: false,
            trial: None,
        };
        out.print(&shown.into(), steps);
    }
    status
}

/// What was found, as rows whose cells are texts.
fn in_rows(value: &Value) -> Value {
    let mut value = value.clone();
    for row in value.as_array_mut().into_iter().flatten() {
        for (_, cell) in row.as_object_mut().into_iter().flatten() {
            if let Some(all) = cell.as_array() {
                let all: Vec<&str> = all.iter().filter_map(Value::as_str).collect();
                *cell = all.join("; ").into();
            }
        }
    }
    value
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
}

/// Finds what is not understood, without looking at the store.
fn understood(what: &What) -> Result<Input, Stop> {
    let mut input = Input::default();
    match what {
        What::Datum { what: Some(what), .. } => match what {
            DatumDo::Add(add) => add.understood()?,
            DatumDo::Show(show) => show.understood()?,
            DatumDo::Search(search) => search.understood()?,
            _ => {}
        },
        What::Gone(gone) => return Err(gone.told()),
        What::Fact { what: Some(what) } => what.understood()?,
        What::Field { what: Some(what), .. } => what.understood()?,
        What::View {
            what: Some(ViewDo::New(old)),
        } => return Err(old.told()),
        What::Init(init) => drop(init.understood()?),
        What::List { what: Some(what), .. } => what.understood()?,
        What::Log(log) => log.understood()?,
        What::Request { json } => input.request = Some(from_input(json)?),
        What::Gui { page: Some(page), .. } if is_an_address(page) && !page.contains('#') => {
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

/// The view of the command that was typed: `None` for one that takes none, and an empty one inside when nobody named it.
/// The commands of `view` say themselves which one they use, and what goes on for long only uses one that is named
/// (reach#R883).
fn view_typed(matches: &ArgMatches) -> Option<Option<String>> {
    let mut at = matches;
    match at.subcommand() {
        Some(("view", _)) => return None,
        // Only the page of a datum is in a view.
        Some(("gui", of_it)) => {
            let page = of_it.try_get_one::<String>("page").ok().flatten();
            page.filter(|page| !is_an_address(page))?;
        }
        _ => {}
    }
    while let Some((_, of_it)) = at.subcommand() {
        at = of_it;
    }
    at.try_get_one::<String>("view").ok().map(Option::<&String>::cloned)
}

/// How many rows the command asks for.
fn limit_typed(matches: &ArgMatches) -> Option<Limit> {
    let mut at = matches;
    while let Some((_, of_it)) = at.subcommand() {
        at = of_it;
    }
    at.try_get_one::<Limit>("limit").ok().flatten().copied()
}

/// Whether a command records nothing, by its path. A request can record.
fn only_reads(path: &[String]) -> bool {
    match path.last().map(String::as_str) {
        None | Some("show" | "search" | "list" | "request") => true,
        Some(alone) => path.len() == 1 && alone != "init",
    }
}

/// Who acts, when the command or the environment says it.
fn by_typed(matches: &ArgMatches) -> Option<String> {
    let mut at = matches;
    while let Some((_, of_it)) = at.subcommand() {
        at = of_it;
    }
    let typed = at.try_get_one::<String>("by").ok().flatten().cloned();
    typed
        .or_else(|| std::env::var("DNA_BY").ok())
        .filter(|by| !by.trim().is_empty())
}

/// In a store without a view, a refusal for want of one says how to make the first (reach#R1184).
fn without_a_view(client: &Client, named: Option<&str>, stop: Stop) -> Stop {
    let refused = match &stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) => refused.clone(),
        _ => return stop,
    };
    if !["no-view", "not-a-view"].iter().any(|cause| refused["cause"] == *cause) {
        return stop;
    }
    let views = client
        .ask(&json!({ "do": "views", "most": 1 }), Duration::ZERO)
        .unwrap_or_default();
    if !views["views"].as_array().is_some_and(Vec::is_empty) {
        return stop;
    }
    let mut commands = vec![init::command()];
    if let Some(named) = named.filter(|named| !is_identity(named)) {
        commands.push(vec![
            "view".into(),
            "add".into(),
            steps::written(named),
            "--by".into(),
            steps::YOU.into(),
        ]);
    }
    let refused = json!({ "cause": refused["cause"], "message": NO_VIEW_YET });
    Stop::offered(refused, Told::Commands(commands, None))
}

/// How many views a refusal names, however many the store has.
pub const NAMED: usize = 3;

/// A few of the views of a store, for one who named none (reach#R1183).
pub struct SomeViews {
    pub count: usize,
    /// All of them, the one that was set up first first, or, when they are too many, the newest first.
    named: Vec<String>,
    /// The only one.
    pub only: Option<Value>,
}

impl SomeViews {
    pub fn of(names: &Names<'_>) -> Result<Self, Stop> {
        let mut views = names.ask(&json!({ "do": "views", "most": NAMED }))?;
        let count = views["count"].as_u64().unwrap_or_default() as usize;
        if count > NAMED {
            views = names.ask(&json!({ "do": "views", "most": NAMED, "newest_first": true }))?;
        }
        let all = views["views"].as_array().map(Vec::as_slice).unwrap_or_default();
        Ok(SomeViews {
            count,
            named: all.iter().filter_map(called).map(Into::into).collect(),
            only: all.first().filter(|_| count == 1).cloned(),
        })
    }

    /// Tells them in an answer or a refusal.
    pub fn put(&self, told: &mut Value) {
        if self.count <= NAMED {
            told["views"] = self.named.clone().into();
            return;
        }
        told["views_count"] = self.count.into();
        told["newest"] = self.named.clone().into();
    }
}

/// Where views are there and none is in use, names a few, and says how to use one (reach#R1183).
fn which_view(client: &Client, words: &[String], stop: Stop) -> Stop {
    match &stop {
        Stop::Refused(refused) if refused["cause"] == "no-view" => {}
        _ => return stop,
    }
    let some = match SomeViews::of(&Names::new(client, None)) {
        Ok(some) if some.count > 0 => some,
        _ => return stop,
    };
    let message = "say which view to use: set DNA_VIEW, or give --view";
    let mut refused = json!({ "cause": "no-view", "message": message });
    some.put(&mut refused);
    let only = some.only.as_ref().and_then(called).map(Into::into);
    Stop::offered(refused, Told::InView(words.to_vec(), only))
}

/// A text that stands for a point and names none, in the words for every text that leads to nothing (reach#R881).
fn no_point(client: &Client, stop: Stop) -> Stop {
    stop.map_refused(|mut refused| {
        let said = refused["message"].as_str().unwrap_or_default();
        let text = said
            .strip_suffix(" is not an identity")
            .and_then(|text| serde_json::from_str::<String>(text).ok());
        if let (Some(text), true) = (text, refused["cause"] == "not-an-identity") {
            let is_nothing = match Names::new(client, None).of_all().datum(&text) {
                Err(stop) => views::cause(&stop) == "not-named",
                Ok(_) => false,
            };
            refused["message"] = match is_nothing {
                true => format!("{text:?} does not exist"),
                false => format!("{text:?} is no point"),
            }
            .into();
        }
        refused.into()
    })
}

/// The view that a command names which is offered where none is in use: the only one, or a placeholder, so that DNA picks
/// none of several (reach#R1183).
fn only_or_any(views: &Value) -> Option<&str> {
    // The view of erasures is part of every store, and nothing is recorded in it.
    let mut all = views
        .as_array()
        .into_iter()
        .flatten()
        .filter(|one| one["id"] != steps::ERASURES);
    match (all.next(), all.next()) {
        (Some(only), None) => called(only),
        (Some(_), Some(_)) => Some(VIEW),
        _ => None,
    }
}

/// A view that was removed, with what brings it back, and what shows it (reach#R1185).
fn removed_view(client: &Client, by: Option<&str>, stop: Stop) -> Stop {
    let refused = match &stop {
        Stop::Refused(refused) if refused["cause"] == "removed-view" => refused.clone(),
        _ => return stop,
    };
    let Some(id) = refused["found"][0].as_str() else {
        return stop;
    };
    let mut commands = views::bring_back(&Names::new(client, None), id, by);
    commands.push(vec!["view".into(), "show".into(), id.to_owned().into()]);
    commands.push(vec!["view".into(), "list".into()]);
    Stop::offered(refused, Told::Commands(commands, None))
}

/// Whether a store has no view yet. It makes no file, and says no when it cannot tell. Where no file is, it is refused
/// when a new store would be, because something of a store is left there, or none can be kept there (reach#R1184).
fn is_new(store: Option<PathBuf>) -> Result<bool, Value> {
    let is_usual = store.is_none();
    let Some(store) = store.or_else(|| usual_place().ok()) else {
        return Ok(false);
    };
    // The folder of the usual place is made with the store.
    if is_usual && store.parent().is_some_and(|folder| !folder.exists()) {
        return Ok(true);
    }
    let is_there = store.exists();
    let client = match Client::of(&store) {
        Ok(client) => client,
        Err(_) if is_there => return Ok(false),
        Err(refused) => return Err(refused),
    };
    if !is_there {
        return client.takes_no_new_store().map_or(Ok(true), Err);
    }
    let views = client.ask(&json!({ "do": "views", "most": 1 }), Duration::ZERO);
    Ok(views.is_ok_and(|views| views["views"].as_array().is_some_and(Vec::is_empty)))
}

/// The store that is named in words that were not understood as a whole.
fn typed_store(words: &[String]) -> Option<String> {
    let mut words = words.iter().take_while(|word| *word != "--");
    let mut found = std::env::var("DNA_STORE").ok().filter(|store| !store.is_empty());
    while let Some(word) = words.next() {
        match word.strip_prefix("--store") {
            Some("") => found = words.next().cloned(),
            Some(value) if value.starts_with('=') => found = Some(value[1..].into()),
            _ => {}
        }
    }
    found
}

/// What says who acts, when only that was left out.
fn lacks_who(error: &clap::Error) -> bool {
    let missing = match error.get(ContextKind::InvalidArg) {
        Some(ContextValue::Strings(missing)) if error.kind() == ErrorKind::MissingRequiredArgument => missing,
        _ => return false,
    };
    missing.len() == 1 && missing[0].starts_with("--by ")
}

/// What a command needs to do its work.
pub struct Cli<'a> {
    client: &'a Client,
    pub out: &'a Out<'a>,
}

impl<'a> Cli<'a> {
    pub fn names(&self, view: Option<&str>) -> Names<'a> {
        Names::new(self.client, view)
    }

    /// What a datum says, read with these settings: its content, or, when it has none, what its field `text` holds, or
    /// else what it is called.
    pub fn says(&self, asked: &Value, datum: &Value) -> Value {
        if !datum["content"].is_null() {
            return datum["content"].clone();
        }
        let (_, links_to) = super::links::columns(datum);
        if !links_to.is_null() {
            return links_to;
        }
        let id = datum["id"].as_str().unwrap_or_default();
        let request = json!({ "asked": asked });
        // It is cut where it is shown.
        let uncut = Texts {
            whole: true,
            ..Texts::default()
        };
        ["dna:text", "dna:name"]
            .iter()
            .map(|field| {
                let facts = facts_in(self.client, &request, id, field);
                shown::said_together(&facts, &datum["recording"]["by"], &uncut)
            })
            .find(|said| !said.is_null())
            .unwrap_or_default()
    }

    /// What the texts of a question name. With `--all`, it needs no view.
    pub(super) fn asking(&self, asked: &super::Asked) -> Names<'a> {
        let names = self.names(asked.view.as_deref());
        match asked.all {
            true => names.of_all(),
            false => names,
        }
    }

    /// Asks one request, and shows the answer.
    pub fn answer(&self, request: Value, names: &Names<'_>) -> Result<(), Stop> {
        answer(self.client, self.out, request, false, Some(names), None, None)
    }

    /// The same for a list with what was on it before, or for a page of a list.
    pub fn answer_with(
        &self,
        request: Value,
        names: &Names<'_>,
        page: Option<Page>,
        before: Option<Before>,
    ) -> Result<(), Stop> {
        answer(self.client, self.out, request, false, Some(names), page, before)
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

    /// Says of what a command asked about that it is not in the view, so that it is shown only because it was named
    /// (store#R12).
    pub fn tell_outside_of_view(&self, names: &Names<'_>, id: &str, told: &mut Shown<'_>) -> Result<(), Stop> {
        let outside = names.not_in_view(&[id.to_owned()])?;
        if !outside.is_empty() {
            told.put("not_in_view", self.labels(names, &outside)?);
        }
        Ok(())
    }

    /// Says what was not in the view and is now, because something was recorded about it there (reach#R880). It is told
    /// after the write, so what cannot be asked is left out.
    pub fn tell_entered(&self, names: &Names<'_>, lead: &mut Vec<(&str, Value)>, answer: &mut Value) {
        let mut entered = names.entered().unwrap_or_default();
        // The request can say it of what it recorded again.
        for one in answer["now_in_view"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if !entered.iter().any(|known| known == one) {
                entered.push(one.to_owned());
            }
        }
        if entered.is_empty() {
            return;
        }
        if let Ok(all) = self.labels(names, &entered) {
            let is = if entered.len() == 1 {
                "was not in the view, and is now"
            } else {
                "were not in the view, and are now"
            };
            lead.push(("now_in_view", format!("{all} {is}").into()));
        }
        answer["now_in_view"] = entered.into();
    }

    /// Shows what a capture made: first what each part of it is, and then every identity and the point.
    pub fn captured(&self, answer: &Value, parts: &[(&str, Value)], steps: Steps<'_>) {
        self.capture(answer, parts, &["ids", "point", "recorded_at"], steps);
    }

    /// The same where the parts already name each datum that a person can ask about. The identities of the others, such
    /// as of an alias, are only in JSON.
    pub fn told_apart(&self, answer: &Value, parts: &[(&str, Value)], steps: Steps<'_>) {
        self.capture(answer, parts, &["point", "recorded_at"], steps);
    }

    fn capture(&self, answer: &Value, parts: &[(&str, Value)], rest: &[&str], steps: Steps<'_>) {
        if self.out.is_json() {
            return self.out.json(answer);
        }
        let mut shown = Shown::new(steps);
        for (name, value) in parts {
            shown.put(name, value.clone());
        }
        let answer = for_a_reader(answer.clone());
        // An edit does not tell when it was recorded.
        for name in rest.iter().filter(|name| !answer[**name].is_null()) {
            shown.put(name, answer[*name].clone());
        }
        self.out.shown(shown);
    }

    /// Puts the names of some datums into an answer that a program reads, and what removed those that are removed.
    pub fn name_all(&self, names: &Names<'_>, answer: &mut Value, ids: &[Value]) -> Result<(), Stop> {
        let known = self.people_of(names, ids.iter())?;
        for part in ["names", "removed"] {
            if !known[part].is_null() {
                answer[part] = known[part].clone();
            }
        }
        Ok(())
    }

    /// The names of some people, as an answer of DNA carries them.
    pub fn people_of<'v>(&self, names: &Names<'_>, people: impl Iterator<Item = &'v Value>) -> Result<Value, Stop> {
        let each = people.flat_map(|one| match one.as_array() {
            Some(all) => all.iter().collect(),
            None => vec![one],
        });
        // A word of DNA says itself, as a role without its prefix.
        let mut ids: Vec<&str> = each.filter_map(Value::as_str).filter(|id| is_identity(id)).collect();
        ids.sort_unstable();
        ids.dedup();
        if ids.is_empty() {
            return Ok(json!({ "names": {} }));
        }
        names.ask(&json!({ "do": "get", "ids": ids, "view": names.view_if_any(), "only_names": true }))
    }
}

/// The identities that an answer names, and not what only looks like one in what somebody wrote.
pub fn identities(answer: &Value) -> Vec<Value> {
    const WRITTEN: [&str; 9] = [
        "content", "value", "name", "aliases", "says", "names", "marks", "stale", "unsure",
    ];
    // What a total was and is now is written by somebody. Of anything else, `was` and `now` name facts.
    let is_total = |all: &Map<String, Value>| all.contains_key("thing") && all.contains_key("was");
    let mut found = vec![];
    let mut open = vec![answer];
    while let Some(at) = open.pop() {
        match at {
            Value::String(text) if is_identity(text) => found.push(at.clone()),
            Value::Array(all) => open.extend(all),
            Value::Object(all) => open.extend(
                all.iter()
                    .filter(|(name, _)| {
                        !WRITTEN.contains(&name.as_str()) && !(is_total(all) && ["was", "now"].contains(&name.as_str()))
                    })
                    .map(|(_, one)| one),
            ),
            _ => {}
        }
    }
    found
}

/// Does the command, or gives `false` when a group was typed alone.
fn perform(cli: &Cli<'_>, what: &What, input: Input) -> Result<bool, Stop> {
    // A request that names nobody and nothing.
    let plain = |request: Value| answer(cli.client, cli.out, request, false, None, None, None);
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
                // It uses no view of the environment that is not there (reach#R883).
                let view = view.as_deref().filter(|_| !cli.out.has_wrong_setting());
                let names = cli.names(view);
                let names = if view.is_none() { names.of_all() } else { names };
                let by = names.person(by)?;
                let why = names.optional(why.as_ref())?;
                cli.answer(json!({ "do": "copy", "place": full, "by": by, "why": why }), &names)?;
            }
        },
        What::View { what: Some(what) } => match what {
            ViewDo::List { .. } => plain(all_views())?,
            ViewDo::Add(add) => add.run(cli)?,
            ViewDo::Change(change) => change.run(cli)?,
            ViewDo::Remove(remove) => remove.run(cli)?,
            ViewDo::Show(show) => show.run(cli)?,
            // Refused before anything is asked.
            ViewDo::New(old) => return Err(old.told()),
        },
        What::Datum { what: Some(what), .. } => datum_command(cli, what)?,
        What::Datum {
            what: None,
            view,
            paged,
        } => newest_datums(cli, view.as_deref(), paged)?,
        What::Fact { what: Some(what) } => what.run(cli)?,
        What::Alias { what: Some(what), .. } => what.run(cli)?,
        What::Field { what: Some(what), .. } => what.run(cli)?,
        What::Field { what: None, list } => list.run(cli)?,
        What::List { what: Some(what), .. } => what.run(cli)?,
        What::List { what: None, listed } => listed.run(cli)?,
        // Refused before anything is asked.
        What::Gone(gone) => return Err(gone.told()),
        What::Log(log) => log.run(cli)?,
        What::Request { .. } => answer(
            cli.client,
            cli.out,
            input.request.unwrap_or_default(),
            true,
            None,
            None,
            None,
        )?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn datum_command(cli: &Cli<'_>, what: &DatumDo) -> Result<(), Stop> {
    match what {
        DatumDo::Add(add) => add.run(cli),
        DatumDo::Show(show) => show.run(cli),
        DatumDo::Search(search) => search.run(cli),
        DatumDo::Remove(remove) => remove.run(cli),
        DatumDo::Erase(erase) => erase.run(cli),
    }
}

/// `dna datum` alone: the things and notes that were recorded last (reach#R1049).
fn newest_datums(cli: &Cli<'_>, view: Option<&str>, paged: &Paged) -> Result<(), Stop> {
    let names = cli.names(view);
    let page = paged.page_of_datums(&names, cli.out)?;
    let most = match cli.out.limit {
        None if cli.out.is_json() => LISTED,
        _ => cli.out.rows(),
    };
    let mut request =
        json!({ "do": "newest", "before": page.from(), "oldest_first": page.is_reversed(), "most": most, "asked": {} });
    if let Some(view) = view {
        request["fields"] = json!(["dna:name", "dna:text"]);
        request["asked"] = json!({ "view": view });
    }
    let answer = page.ask(&names, cli.out, &mut request, &[])?;
    if cli.out.is_json() {
        cli.out.json(&answer);
        return Ok(());
    }
    let mut shown = Shown::new(cli.out.steps());
    show_newest(cli.client, cli.out, &request, &answer, &mut shown);
    let first = answer["datums"][0]["id"].as_str();
    let mut has_views = true;
    if view.is_none() {
        let views = names.ask(&json!({ "do": "views", "most": NAMED }))?;
        has_views = views["count"] != 0;
        match shown::is_cut(&views) {
            true => shown.steps.offer(&["datum"], Some(VIEW)),
            false => {
                for one in views["views"].as_array().into_iter().flatten().filter_map(called) {
                    shown.steps.offer(&["datum"], Some(one));
                }
            }
        }
    }
    if let (true, Some(last)) = (answer["more"] == true, answer["next"].as_str()) {
        shown.steps.go_on("--cursor", last, view);
    }
    // Nothing is recorded in a view that was removed.
    let is_removed = view.is_some() && names.view_entry().is_err();
    if let Some(first) = first {
        shown.steps.offer(&["datum", "show", first], view);
    }
    match (has_views, view) {
        (_, Some(view)) if is_removed => shown.steps.offer(&["view", "show", &steps::written(view)], None),
        (true, view) if view.is_some() || first.is_some() => shown
            .steps
            .offer(&["datum", "add", NAME, "--by", IDENTITY], view.or(Some(VIEW))),
        (false, _) if first.is_some() => shown.steps.command(&init::command(), None),
        // In a new store there is nobody yet who could say something.
        _ if shown.steps.is_empty() => shown.steps.command(&init::command(), None),
        _ => {}
    }
    cli.out.shown(shown);
    Ok(())
}

/// Shows the newest things and notes.
fn show_newest(client: &Client, out: &Out<'_>, request: &Value, answer: &Value, shown: &mut Shown<'_>) {
    let said = |id: &str| text_of(client, request, id);
    let typed = str::to_owned;
    let how = How {
        leads: &typed,
        texts: &out.texts,
        most: out.rows(),
        request,
        said: &said,
        typed: &typed,
        text: out.format == Format::Text,
    };
    shown::show("newest", answer.clone(), &how, shown);
}

/// The request for the views as `view list` shows them, with the one of erasures (reach#R1311).
fn all_views() -> Value {
    json!({ "do": "views", "built_in_too": true })
}

/// Asks for as many as are shown.
fn limit(request: &mut Value, out: &Out<'_>) {
    let most = out.rows();
    match request["do"].as_str() {
        // A tree has to know every view, to have each in its place.
        Some("views") if out.format == Format::Text => {}
        Some("views") if most < EVERY => request["most"] = most.into(),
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

/// Takes away that facts disagree where only DNA reads the field as one value, because it cannot know whether they are
/// one. An application that sets a rule for the field says that they are.
fn not_a_dispute(answer: &mut Value) {
    match answer {
        Value::Array(all) => all.iter_mut().for_each(not_a_dispute),
        Value::Object(all) => {
            if all.get("rule_set") == Some(&Value::Bool(false)) {
                all.shift_remove("disagree");
            }
            all.values_mut().for_each(not_a_dispute);
        }
        _ => {}
    }
}

/// The facts in the field `text` of a datum, read as the request that was answered reads.
fn text_of(client: &Client, request: &Value, id: &str) -> Vec<Value> {
    facts_in(client, request, id, "dna:text")
}

fn facts_in(client: &Client, request: &Value, id: &str, field: &str) -> Vec<Value> {
    let asked = match &request["asked"] {
        Value::Null => json!({ "view": request["view"] }),
        asked => asked.clone(),
    };
    let question = json!({ "do": "state", "thing": id, "field": field, "asked": asked });
    // A datum without that field, or one that cannot be read, says nothing.
    let answer = client.ask(&question, Duration::ZERO).unwrap_or_default();
    let states = answer["state"].as_array().into_iter().flatten();
    states
        .flat_map(|state| {
            let facts = state["facts"].as_array().into_iter().flatten();
            facts.map(|fact| {
                let mut fact = fact.clone();
                fact["who"] = shown::name_of(&answer, &fact["recording"]["by"]);
                fact["disagree"] = (state["rule_set"] == true && state["disagree"] == true).into();
                fact
            })
        })
        .collect()
}

/// Asks, and shows the answer. A command that `request` sends is sent as it was written.
fn answer(
    client: &Client,
    out: &Out<'_>,
    mut request: Value,
    as_written: bool,
    names: Option<&Names<'_>>,
    page: Option<Page>,
    before: Option<Before>,
) -> Result<(), Stop> {
    let shows = out.format != Format::Json;
    if !as_written {
        limit(&mut request, out);
    }
    if shows && !as_written {
        // What a member is called and what it says are facts, which are asked for with it.
        if request["do"] == "members" {
            request["fields"] = lists::with_name_and_text(&request["fields"]).into();
        }
    }
    let mut answer = match (names, page) {
        (Some(names), Some(page)) => page.ask(names, out, &mut request, &["sets"])?,
        _ => client.ask(&request, Duration::ZERO)?,
    };
    // What a thing holds is shown with its aliases, which are no facts.
    let aliases = match names {
        Some(names) if !as_written && request["do"] == "state" => Some(names.aliases_of(&request)?),
        _ => None,
    };
    let aliases = aliases.filter(|all| !all.is_empty()).map(Value::from);
    if let (false, Some(aliases)) = (shows, &aliases) {
        answer["aliases"] = aliases.clone();
    }
    if let Some(names) = names.filter(|_| !as_written && request["do"] == "members" && answer["is_list"] == false) {
        let typed = names.typed(request["set"].as_str().unwrap_or_default());
        return Err(lists::no_list(
            &typed,
            &["datum", "show"],
            request["asked"]["view"].as_str(),
        ));
    }
    let note = names.map(|names| names.words_beside(None)).transpose()?.flatten();
    if let (false, Some(note)) = (shows, &note) {
        answer["note"] = note.as_str().into();
    }
    // Of a list that was named, it tells which views include it (reach#R1310).
    let placed = match names {
        Some(names) if !as_written && request["do"] == "members" => {
            Some(Placed::of(names, request["set"].as_str().unwrap_or_default())?)
        }
        _ => None,
    };
    if let (false, Some(placed)) = (shows, &placed) {
        placed.put_json(&mut answer);
    }
    if let (false, Some(Before { rows, outside, known })) = (shows, &before) {
        let most = rows.len().min(out.rows());
        answer["before"] = rows[..most].to_vec().into();
        if most < rows.len() {
            answer["before_count"] = rows.len().into();
        }
        if *outside > 0 {
            answer["before_outside"] = (*outside).into();
        }
        if let (Some(all), Some(known)) = (answer["names"].as_object_mut(), known["names"].as_object()) {
            all.extend(known.clone());
        }
    }
    if let (false, true) = (shows, request["do"] == "views" && shown::is_cut(&answer)) {
        answer["more"] = true.into();
    }
    if !shows {
        // Whoever sends a request of their own is a program, and gets what the service answers.
        if as_written {
            say(&pretty(&answer));
        } else {
            out.json(&answer);
        }
        return Ok(());
    }
    and_more(client, &request, &mut answer)?;
    not_a_dispute(&mut answer);
    let action = request["do"].as_str().unwrap_or_default().to_owned();
    let said = |id: &str| text_of(client, &request, id);
    let typed = |id: &str| names.map_or_else(|| id.to_owned(), |names| names.typed(id));
    let leads = |id: &str| names.map_or_else(|| id.to_owned(), |names| names.said(id));
    let how = How {
        leads: &leads,
        texts: &out.texts,
        most: out.rows(),
        request: &request,
        said: &said,
        typed: &typed,
        text: out.format == Format::Text,
    };
    let sent = steps::Typed {
        sent: as_written.then_some(&request),
        ..out.typed
    };
    let mut shown = Shown::new(Steps::new(sent));
    if let Some(placed) = &placed {
        placed.put(&mut shown, request["asked"]["view"].as_str());
    }
    if let Some(aliases) = &aliases {
        shown.put("aliases", aliases.clone());
    }
    let is_cut_off = action == "members" && hides_members(&answer);
    // A field is no part of what the question is about.
    let part = match answer["not_in_view"].is_number() {
        true => "named_not_in_view",
        false => "not_in_view",
    };
    let mut outside = answer[part].as_array().cloned().unwrap_or_default();
    outside.retain(|id| {
        let of_fields = [&request["fields"], &request["field"]];
        !of_fields
            .iter()
            .any(|all| *all == id || all.as_array().is_some_and(|all| all.contains(id)))
    });
    let outside: Vec<Value> = outside.iter().map(|id| shown::who(&answer, id)).collect();
    // What `--without` leaves out is not counted apart.
    if action == "members" && !as_written {
        let mut scopes = answer["sets"].as_array().into_iter().flatten();
        let count: u64 = scopes.clone().filter_map(|scope| scope["count"].as_u64()).sum();
        if count > 0 && scopes.any(|scope| scope["more"] == true) {
            shown.put("items_count", count);
        }
    }
    shown::show(&action, answer, &how, &mut shown);
    if let Some(Before { rows, outside, known }) = &before {
        let all = was_member::told(rows, known);
        let count = all.len();
        let most = out.rows();
        let told = shown::filled(all.into_iter().take(most).collect(), &["ended_by"]);
        let none = match outside {
            0 => "nothing else was on it",
            _ => "nothing that is in this view",
        };
        shown.list("before", told, none);
        if *outside > 0 {
            let more = if *outside == 1 {
                "1 more is"
            } else {
                &format!("{outside} more are")
            };
            shown.put("before_outside", format!("{more} not in this view"));
            shown.steps.again_of_all(out.typed.words);
        }
        if count > most {
            shown.put("before_count", count);
            shown.steps.again_whole(names.and_then(Names::view_if_any));
        }
    }
    if !outside.is_empty() {
        shown.put(part, outside);
    }
    if let Some(note) = note {
        shown.put("note", note);
    }
    if let (Some(_), Some(names), Some(set)) = (&placed, names, request["set"].as_str()) {
        gone::offer_back(names, set, request["asked"]["view"].as_str(), &mut shown.steps);
    }
    if let (true, Some(names)) = (is_cut_off, names) {
        let set = request["set"].as_str().unwrap_or_default();
        tell_outside(names, out.typed.words, set, &request["asked"], &mut shown)?;
    }
    if let (true, Some(view)) = (aliases.is_some(), request["asked"]["view"].as_str()) {
        let thing = request["thing"].as_str().unwrap_or_default();
        shown
            .steps
            .offer(&["alias", "show", &steps::written(thing)], Some(view));
    }
    out.shown(shown);
    Ok(())
}

/// Says that a list has members that the view in use leaves out, and offers the command where they are (reach#R899).
pub fn tell_outside(
    names: &Names<'_>,
    words: &[String],
    set: &str,
    asked: &Value,
    shown: &mut Shown<'_>,
) -> Result<(), Stop> {
    let views = names.views_with_more(set, asked)?;
    let of = names.typed(set);
    // It stands beside the number of members in the answer about a datum.
    let part = match shown.has("members") {
        true => "members_outside",
        false => "items_outside",
    };
    shown.put(
        part,
        match views.is_empty() {
            true => format!("{of} has items that are not in this view, and in no other"),
            false => format!(
                "{of} has items that are not in this view. They are in {}",
                views.join(", ")
            ),
        },
    );
    match views.as_slice() {
        [] => shown.steps.again_of_all(words),
        [one] => shown.steps.again_within(words, one),
        _ => shown.steps.again_within(words, VIEW),
    }
    Ok(())
}

/// Whether the view leaves out members of a list, by the answer to a question for them.
pub fn hides_members(answer: &Value) -> bool {
    let mut sets = answer["sets"].as_array().into_iter().flatten();
    sets.any(|one| one["members_outside"] == true)
}

/// Offers what was done, in a view, or in the whole store when there is none.
fn the_log(steps: &mut Steps<'_>, view: Option<&str>) {
    match view {
        Some(_) => steps.offer(&["log"], view),
        None => steps.offer(&["log", "--all"], None),
    }
}

/// A group typed alone: data of the store, and then the commands of the group.
fn group(client: &Client, out: &Out<'_>, what: &What) -> Result<(), Stop> {
    let ask = |request: &Value| client.ask(request, Duration::ZERO);
    let (request, view) = match what {
        What::Store { .. } => (json!({ "do": "about" }), None),
        What::View { .. } => (all_views(), None),
        What::Fact { .. } => (Value::Null, None),
        What::Alias { view: Some(view), .. } => (
            json!({ "do": "aliases", "without_fields": true, "part": { "most": SHOWN }, "asked": { "view": view } }),
            Some(view.as_str()),
        ),
        What::Alias { .. } => (json!({ "do": "views" }), None),
        _ => {
            state(client, out)?;
            return Ok(());
        }
    };
    let mut request = request;
    if request["do"] == "views" {
        limit(&mut request, out);
    }
    let answer = match what {
        What::Fact { .. } => {
            let (asked, answer) = log::newest(client, NEWEST)?;
            request = asked;
            answer
        }
        _ => ask(&request)?,
    };
    if out.format == Format::Json {
        out.json(&answer);
        return Ok(());
    }
    let action = request["do"].as_str().unwrap_or_default();
    let said = |id: &str| text_of(client, &request, id);
    let typed = str::to_owned;
    let how = How {
        leads: &typed,
        texts: &out.texts,
        most: out.rows(),
        request: &request,
        said: &said,
        typed: &typed,
        text: out.format == Format::Text,
    };
    let mut shown = Shown::new(out.steps());
    shown::show(action, answer.clone(), &how, &mut shown);
    let mut steps = out.steps();
    match what {
        What::Store { .. } => {
            steps.offer(&["store", "show"], None);
            steps.offer(&["store", "check"], None);
            // A copy is made by somebody the store holds, and a new store holds nobody.
            if !answer["last"].is_null() {
                steps.offer(&["store", "copy", FILE, "--by", IDENTITY], None);
            }
        }
        What::View { .. } => match called(&answer["views"][0]) {
            Some(first) => {
                steps.offer(&["view", "show", &steps::written(first)], None);
                steps.offer(&["view", "add", NAME, "--by", IDENTITY], None);
            }
            None => steps.command(&init::command(), None),
        },
        What::Fact { .. } => {
            // Facts are read in a view, so the next command names one.
            let views = ask(&json!({ "do": "views", "most": 1 }))?;
            let view = request["asked"]["view"].as_str().or_else(|| called(&views["views"][0]));
            match (log::fact_in(&answer), view) {
                (Some(fact), Some(view)) => {
                    let thing = fact["connects"]["subject"][0].as_str().unwrap_or_default();
                    let field = fact["connects"]["field"][0].as_str().unwrap_or_default();
                    steps.offer(&["fact", "show", thing, field, "--history"], Some(view));
                    // The newest fact can be one that was changed or removed since.
                    if facts::holds(&Names::new(client, Some(view)), &fact)? {
                        let id = fact["id"].as_str().unwrap_or_default();
                        steps.offer(&["fact", "correct", id, VALUE, "--by", IDENTITY], Some(view));
                    }
                }
                _ => steps.offer(&["fact", "add", "--help"], None),
            }
            the_log(&mut steps, view);
        }
        What::Alias { .. } if view.is_none() => match only_or_any(&answer["views"]) {
            Some(view) => steps.offer(&["alias"], Some(view)),
            None => steps.command(&init::command(), None),
        },
        What::Alias { .. } => match answer["aliases"][0]["alias"].as_str() {
            Some(first) => {
                steps.offer(&["alias", "show", &steps::written(first)], view);
                steps.offer(&["alias", "list"], view);
            }
            _ => steps.offer(&["alias", "add", "--help"], None),
        },
        _ => {}
    }
    if matches!(what, What::View { .. }) && shown::leaves_out(&answer, &how) {
        steps.offer(&["view", "list", "--limit", "all"], None);
    }
    shown.steps = steps;
    out.shown(shown);
    Ok(())
}

/// `dna` alone: what the store holds.
fn home(client: &Client, store: &Path, out: &Out<'_>) -> Result<(), Stop> {
    let ask = |request: Value| client.ask(&request, Duration::ZERO);
    let about = ask(json!({ "do": "about" }))?;
    let mut views_request = all_views();
    limit(&mut views_request, out);
    let views = ask(views_request)?;
    let (recent_request, recent) = log::newest(client, NEWEST)?;
    if out.format == Format::Json {
        out.json(&json!({ "store": about, "views": views, "steps": recent }));
        return Ok(());
    }
    let said = |id: &str| text_of(client, &recent_request, id);
    let typed = str::to_owned;
    let how = How {
        leads: &typed,
        texts: &out.texts,
        most: out.rows(),
        request: &recent_request,
        said: &said,
        typed: &typed,
        text: out.format == Format::Text,
    };
    let mut shown = Shown::new(out.steps());
    shown.put("dna", place()?.display().to_string());
    shown.put(
        "about",
        "A database with one building block, the datum. A person, an event and the connection between them are each a datum.",
    );
    shown.put("file", store.display().to_string());
    let mut told = Shown::new(out.steps());
    shown::show("about", about.clone(), &how, &mut told);
    shown.put("last", told.value().0["last"].clone());
    if let Some(used) = init::used(&Names::new(client, None))? {
        shown.put(
            "view",
            who(
                &json!({ "names": { used["id"].as_str().unwrap_or_default(): used["name"] } }),
                &used["id"],
            ),
        );
    }
    shown::show("views", views.clone(), &how, &mut shown);
    shown::show("log", recent.clone(), &how, &mut shown);
    let mut steps = out.steps();
    let view = only_or_any(&views["views"]);
    match view {
        Some(view) => steps.offer(&["datum"], Some(view)),
        None => steps.command(&init::command(), None),
    }
    the_log(&mut steps, recent_request["asked"]["view"].as_str());
    if shown::leaves_out(&views, &how) {
        steps.offer(&["view", "list", "--limit", "all"], None);
    }
    if view.is_some() {
        steps.offer(&["datum", "add", NAME, "--by", IDENTITY], view);
    }
    steps.offer(&["--help"], None);
    shown.steps = steps;
    out.shown(shown);
    Ok(())
}

fn act(typed: &Typed, out: &Out<'_>, view: Option<Option<String>>, by: Option<&str>) -> Result<(), Stop> {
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
    let input = typed.what.as_ref().map(understood).transpose();
    let input = input
        .map_err(|stop| meant_in(typed, out, stop, view.as_ref()))?
        .unwrap_or_default();
    if let Some(What::Gui { page, .. }) = &typed.what {
        if out.names_a_view() && page.as_ref().is_none_or(|page| is_an_address(page)) {
            return Err(Stop::NotUnderstood(
                "--view goes with a datum, as in `gui <datum> --view <view>`".into(),
            ));
        }
    }
    // Answered from the program itself.
    if let Some(What::Docs { topic, find }) = &typed.what {
        return teach::docs(topic.as_deref(), find, out);
    }
    let store = store_of(typed)?;
    match &typed.what {
        Some(What::Serve { idle_minutes }) => {
            return Ok(serve(&store, Duration::from_secs(idle_minutes * 60))?);
        }
        Some(What::Mcp { by, view }) => {
            let client = Client::of(&store)?;
            // Read once, so that what the text leads to later does not change who speaks. An identity is taken as it is,
            // also with no view in use and with no store yet (reach#R907).
            let by = match by {
                Some(by) if is_identity(by) => Some(by.clone()),
                Some(by) => {
                    let person = Names::new(&client, view.as_deref()).person(by);
                    Some(person.map_err(|stop| without_a_view(&client, None, stop))?)
                }
                None => None,
            };
            agents::attend(client, agents::Agent::new(by, view.clone()));
            return Ok(());
        }
        Some(What::Log(log)) if log.follow => {
            log.understood()?;
            let client = Client::of(&store)?;
            Setting::of(&client, typed.what.as_ref(), out.names_a_view()).map_or(Ok(()), |setting| setting.check())?;
            // Nothing but the command itself says that it is not JSON.
            return log.follow(&client, typed.format.unwrap_or(Format::Json));
        }
        _ => {}
    }
    let mut client = Client::of(&store)?;
    if let Some(trial) = &out.trial {
        client = client.on_trial(trial.clone());
    }
    let setting = Setting::of(&client, typed.what.as_ref(), out.names_a_view());
    let can_be_used = setting.as_ref().map_or(Ok(()), Setting::check);
    let is_refused = can_be_used.is_err();
    out.setting.replace(setting);
    out.asks.replace(Some((client.clone(), view.clone().flatten())));
    let done = can_be_used.and_then(|()| done(typed, out, &client, &store, input));
    done.map_err(|stop| {
        let client = for_a_refusal(client.clone(), out);
        let stop = match &typed.what {
            Some(What::Request { .. }) => stop,
            _ => no_point(&client, stop),
        };
        let named = view.as_ref().and_then(Option::as_deref);
        let stop = offers::settled_in(Some(&client), named, out.typed.words, stop);
        let stop = match &view {
            Some(None) => which_view(&client, out.typed.words, stop),
            _ => stop,
        };
        // A view that only the environment names is not the one to make (reach#R583).
        let named = named.filter(|_| !is_refused);
        without_a_view(&client, named, removed_view(&client, by, stop))
    })
}

/// The client that asks for what a refusal tells beside its cause, and for what it offers. A service that stops answering
/// does not hold the refusal up.
fn for_a_refusal(client: Client, out: &Out<'_>) -> Client {
    match out.trial {
        // It has its own end.
        Some(_) => client,
        None => client.on_trial(Trial::within(ASKED_FOR)),
    }
}

/// What was not understood, with what is offered as it can be done in this store. The store is only asked, and only when
/// it is there. A view that `DNA_VIEW` names and nobody made is set aside first, so no offer names it (reach#R583).
fn meant_in(typed: &Typed, out: &Out<'_>, stop: Stop, view: Option<&Option<String>>) -> Stop {
    if !matches!(stop, Stop::Misread(..)) {
        return stop;
    }
    let store = typed.store.clone().map_or_else(|| usual_place().ok(), Some);
    let of_any = store.as_deref().and_then(|store| Client::of(store).ok());
    let of_any = of_any.map(|client| for_a_refusal(client, out));
    let client = of_any.clone().filter(|_| store.is_some_and(|store| store.exists()));
    let wrong = client.as_ref().filter(|_| !out.names_a_view());
    let wrong = wrong.and_then(Setting::if_wrong);
    let set = setting::named();
    let named = view.and_then(Option::as_deref).or(set.as_deref());
    let named = named.filter(|_| wrong.is_none());
    let entry = |view: &str| Names::new(client.as_ref()?, Some(view)).view_entry().err();
    let is_open = named.is_some_and(steps::reads_open);
    let not_there = named.filter(|_| !is_open).and_then(entry);
    let is_lost = is_open || not_there.is_some();
    let lost = not_there.and_then(gone_options::why_none);
    let named = named.filter(|_| !is_lost);
    let names = client.as_ref().map(|client| Names::new(client, named));
    let lost = lost.zip(view.and_then(Option::clone)).map(|(why, view)| (view, why));
    let nowhere = || names.iter().flat_map(|names| names.led_nowhere.take());
    let stop = match &typed.what {
        // What it names is told by identity where a request has it.
        Some(What::Gone(gone)) => {
            let stop = gone.told_in(&Here {
                client: of_any.as_ref(),
                names: names.as_ref(),
                is_aside: wrong.is_some(),
                is_lost,
            });
            // A placeholder took the place of these, so nothing looked them up.
            let differing = gone_commands::differing(out.typed.words).into_iter();
            let differing = differing.filter_map(|(flag, value)| {
                let why = gone_options::leads_nowhere(client.as_ref()?, named, &flag, &value)?;
                Some((value, why))
            });
            let stop = gone_commands::saying_why(stop, lost.into_iter().chain(differing).chain(nowhere()));
            gone_commands::keeping(stop, typed)
        }
        what => {
            let stop = match what {
                Some(What::Datum {
                    what: Some(DatumDo::Add(add)),
                    ..
                }) if add.is_old() => add.is_now(names.as_ref()),
                _ => stop,
            };
            gone_commands::saying_why(stop, lost.into_iter().chain(nowhere()))
        }
    };
    let stop = match stop {
        Stop::Misread(refused, next) => Stop::Misread(refused, Box::new(within(*next, named))),
        other => other,
    };
    if wrong.is_some() {
        out.setting.replace(wrong);
    }
    offers::settled_in(client.as_ref(), named, out.typed.words, stop)
}

/// What is offered, where only this view is in use. Without one, each command that needs a view has a placeholder for it.
fn within(next: Told, named: Option<&str>) -> Told {
    let (Told::Commands(commands, _), None) = (&next, named) else {
        return next;
    };
    let commands = commands.iter().cloned().map(|mut words| {
        if needs_a_view(&words) {
            // A `--` ends what is read as an option.
            let at = words.iter().position(|word| word.as_ref() == steps::REST);
            let at = at.unwrap_or(words.len());
            words.splice(at..at, ["--view".into(), VIEW.into()]);
        }
        words
    });
    Told::Commands(commands.collect(), None)
}

/// Whether a command reads a name or records something, and names neither a view nor the whole store.
fn needs_a_view(words: &[Word]) -> bool {
    let all: Vec<&str> = words.iter().map(AsRef::as_ref).collect();
    let is_of_view = ["datum", "fact", "field", "alias", "list"].contains(all.first().unwrap_or(&""));
    let is_told = ["--view", "--all", "--help"].iter().any(|flag| all.contains(flag));
    let is_shown = all.get(1) == Some(&"show") && all.len() == 3 && super::names::is_identity(all[2]);
    is_of_view && !is_told && !is_shown
}

/// Does a command that needs the store.
fn done(typed: &Typed, out: &Out<'_>, client: &Client, store: &Path, input: Input) -> Result<(), Stop> {
    if let Some(What::Init(init)) = &typed.what {
        let cli = Cli { client, out };
        return init.run(&cli, store);
    }
    if let Some(what) = &typed.what {
        let cli = Cli { client, out };
        if perform(&cli, what, input)? {
            return Ok(());
        }
    }
    match &typed.what {
        None => home(client, store, out),
        Some(What::Gui { page, no_browser, view }) => {
            let page = page.as_deref().map(|page| page_of(client, page, view.as_deref()));
            gui(client, out, &page.transpose()?.unwrap_or_default(), *no_browser)
        }
        Some(What::Door { speaks, oldest_service }) => {
            let program = Program {
                speaks: *speaks,
                oldest_service: *oldest_service,
                ..Program::default()
            };
            let door = client.clone().on_behalf_of(program).door()?;
            say(&serde_json::to_string(&door).unwrap_or_default());
            Ok(())
        }
        Some(What::Service { what: Some(what) }) => control(client, store, out, what),
        Some(what) => group(client, out, what),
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
        Control::Start => client.start_service(),
        Control::Stop { now } => client.stop(*now, waits),
    }?;
    if told["erasing"] == true {
        note("An erasure is not finished. It goes on when a service runs again.");
    }
    out.print(&told, vec![]);
    Ok(())
}

/// The service of the store as it is, and what may be done with it (commands#R1373).
fn state(client: &Client, out: &Out<'_>) -> Result<(), Stop> {
    let (mut told, is_last) = client.state()?;
    let mut steps = out.steps();
    if told["running"] == false && told["trouble"].is_null() {
        steps.offer(&["service", "start"], None);
    }
    // A service whose store has no file any more is the last that has the data.
    if !told["newer_version"].is_null() && !is_last {
        steps.offer(&["service", "stop"], None);
    }
    if let Some(told) = told.as_object_mut().filter(|_| !out.is_json()) {
        told.retain(|_, value| !value.is_null());
    }
    out.print(&told, steps.all());
    Ok(())
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default()
}

/// Prints a line. A reader that stopped, such as `head`, is not a failure.
pub(super) fn say(line: &str) -> bool {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").and_then(|()| out.flush()).is_ok()
}

/// Tells a person something beside the answer. What DNA does goes on when nobody reads it any more, such as after `head`.
fn note(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// Whether a text that `gui` takes is the address of a page, and no datum.
fn is_an_address(page: &str) -> bool {
    ["http://", "https://", "#"].iter().any(|start| page.starts_with(start))
}

/// What follows the address of the GUI, for the page of an address or of a datum. Only what follows a `#` names a page.
fn page_of(client: &Client, page: &str, view: Option<&str>) -> Result<String, Stop> {
    if is_an_address(page) {
        return Ok(page[page.find('#').unwrap_or_default()..].to_owned());
    }
    let names = Names::new(client, view);
    let id = names.datum(page)?;
    let view = names.view_entry()?["id"].as_str().unwrap_or_default().to_owned();
    Ok(format!("#/datum/{id}?view={}", view.replace('/', "%2F")))
}

/// Opens the GUI, at a page when one is named.
fn gui(client: &Client, out: &Out<'_>, page: &str, no_browser: bool) -> Result<(), Stop> {
    let address = format!("{}{page}", client.address()?);
    if !no_browser && browser::open(&address) {
        out.print(&json!({ "gui": "opens in the browser" }), vec![]);
        return Ok(());
    }
    if !no_browser {
        note("No browser could be started here.");
    }
    note("This address opens the GUI once, within 5 minutes:");
    out.print(&json!({ "address": address }), vec![]);
    Ok(())
}
