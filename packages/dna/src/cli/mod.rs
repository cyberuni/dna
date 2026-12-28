//! The `dna` command. It turns what is typed into a request, and shows the answer.

mod alias;
mod browser;
mod datum_show;
mod encode;
mod examples;
mod facts;
mod gone;
mod inbox;
mod included;
mod init;
mod links;
mod names;
mod new_datum;
mod offers;
mod old_answer;
mod old_datum;
#[cfg(test)]
mod options;
mod remove;
mod run;
mod search;
mod sets;
mod setting;
mod shown;
mod stale;
mod steps;
mod teach;
mod views;
mod word_beside;

pub use run::run;

use crate::service::version;
use clap::{Args, Parser, Subcommand, ValueEnum};
use facts::FactDo;
use names::Names;
use old_answer::AnswerDo;
use run::Stop;
use serde_json::{json, Map, Value};
use sets::SetDo;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Toon,
    Json,
    Text,
}

/// A database with one building block, the datum. A person, an event and the connection between them are each a datum
#[derive(Parser)]
#[command(name = "dna", version = version(), disable_help_subcommand = true)]
struct Typed {
    /// The file of the store. Without it, your own store is used.
    #[arg(long, global = true, env = "DNA_STORE")]
    store: Option<PathBuf>,
    /// How the answer is written. TOON without it, and text for `open`, `update`, and `service`
    #[arg(long, global = true, value_enum)]
    format: Option<Format>,
    /// Show every part of each item, cut no text, and do not stop at 30 items
    #[arg(long, global = true)]
    full: bool,
    #[command(subcommand)]
    what: Option<What>,
}

/// Without either, the whole list is shown.
#[derive(Args)]
struct Part {
    /// Show a part of the list: from the `first`, from the `last` back, or on from the `next` of an earlier part
    #[arg(long = "part", value_name = "FROM")]
    from: Option<String>,
    /// Show at most this many
    #[arg(long)]
    most: Option<usize>,
}

impl Part {
    fn json(&self) -> Value {
        if self.from.is_none() && self.most.is_none() {
            return Value::Null;
        }
        json!({ "from": self.from, "most": self.most })
    }
}

/// What is left: for what still needs someone.
#[derive(Args)]
struct Only {
    /// Leave out what some datum connects in this role, such as `answers`. For more, write the condition as JSON, such
    /// as '{"role":"subject","connects":[{"role":"field","to":"<field>"}]}' for what has a fact in that field
    #[arg(long, value_name = "ROLE")]
    without: Vec<String>,
    /// Begin after this datum, such as the last message you read
    #[arg(long, value_name = "DATUM")]
    after: Option<String>,
}

impl Only {
    /// The conditions that are written as JSON, which are read before anything is asked.
    fn written(&self) -> impl Iterator<Item = &String> {
        self.without.iter().filter(|text| text.starts_with('{'))
    }

    fn put(&self, request: &mut Value, names: &Names<'_>, written: &[Value]) -> Result<(), Stop> {
        let mut written = written.iter();
        let condition = |text: &String| match text.starts_with('{') {
            true => Ok(written.next().cloned().unwrap_or_default()),
            false => Ok(json!({ "role": names.role(text)? })),
        };
        request["without"] = self
            .without
            .iter()
            .map(condition)
            .collect::<Result<Vec<_>, Stop>>()?
            .into();
        request["after"] = names.optional(self.after.as_ref())?.into();
        Ok(())
    }
}

#[derive(Subcommand)]
enum What {
    /// Things and notes: add one with its facts, and see all about it. Alone, it lists the newest
    #[command(args_conflicts_with_subcommands = true)]
    Datum {
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        /// Go on before this datum, to see the ones recorded earlier
        #[arg(long, value_name = "DATUM")]
        before: Option<String>,
        #[command(subcommand)]
        what: Option<DatumDo>,
    },
    /// Aliases: texts that stand for a datum wherever a command takes one
    #[command(args_conflicts_with_subcommands = true)]
    Alias {
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        #[command(subcommand)]
        what: Option<alias::AliasDo>,
    },
    /// Facts: add, change, correct and remove what a thing holds in a field, and see how it changed
    Fact {
        #[command(subcommand)]
        what: Option<FactDo>,
    },
    /// Sets and their members, such as a list or an outline
    Set {
        #[command(subcommand)]
        what: Option<SetDo>,
    },
    /// Threads of messages
    #[command(args_conflicts_with_subcommands = true)]
    Thread {
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        #[command(subcommand)]
        what: Option<ThreadDo>,
    },
    /// The messages that wait for a person
    Inbox(inbox::Inbox),
    /// The group of 0.1.0 for what was worked out from datums
    #[command(args_conflicts_with_subcommands = true, hide = true)]
    Answer {
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        #[command(subcommand)]
        what: Option<AnswerDo>,
    },
    /// What changed in the store
    Change {
        #[command(subcommand)]
        what: Option<ChangeDo>,
    },
    /// Open the dashboard in the browser
    Open {
        /// The address of a page of the dashboard, to come back to it
        page: Option<String>,
        /// Only print the address, which opens the dashboard once
        #[arg(long)]
        no_browser: bool,
    },
    /// Make yourself and the first view of a store, `general`. Start here
    Init(init::Init),
    /// Views: what each has in it, and how it reads that
    View {
        #[command(subcommand)]
        what: Option<ViewDo>,
    },
    /// The store: what it is, whether it is whole, and copies of it
    Store {
        #[command(subcommand)]
        what: Option<StoreDo>,
    },
    /// Give an agent this store, over MCP on standard input and output
    Mcp {
        /// Who the agent is: a name, an alias, or an identity. All it captures is recorded as said by this one
        #[arg(long, env = "DNA_BY")]
        by: Option<String>,
        /// The view it uses when it names none
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
    },
    /// Send any request, written as JSON
    Do {
        #[arg(default_value = "-")]
        json: String,
    },
    /// See or control the service of the store. It starts by itself when it is needed, so this is seldom necessary
    Service {
        #[command(subcommand)]
        what: Option<Control>,
    },
    /// Get the newest DNA, when the install command put this one here, and restart each service that is older
    Update,
    /// Read the documentation of this version. It needs no store and no network
    Docs {
        /// The page to read. Without it, the pages are listed
        #[arg(conflicts_with = "find")]
        topic: Option<String>,
        /// List the pages that hold every one of these words
        #[arg(long, value_name = "WORDS", num_args = 1..)]
        find: Vec<String>,
    },
    /// Read how an agent is to use this version
    Skill,
    /// Start the service when none runs, and tell a client library how to reach it. The answer holds a secret
    #[command(hide = true)]
    Door {
        /// The protocol number of the client. It comes from the environment, which a DNA that does not know it ignores
        #[arg(long, env = "DNA_CLIENT_SPEAKS", default_value_t = 0)]
        speaks: u32,
        /// The lowest number of a service that the client can work with
        #[arg(long, env = "DNA_CLIENT_OLDEST_SERVICE", default_value_t = 0)]
        oldest_service: u32,
    },
    /// Tell the version and the numbers of this DNA, by which programs know whether they can work with it
    #[command(hide = true)]
    Speaks,
    /// Put this program in place, for the install command. `apps/web/public/install.sh` types this to every DNA that is
    /// released after it, so it cannot change
    #[command(hide = true)]
    InstallThis {
        /// The version that this program was offered as
        version: String,
    },
    /// Run the service of the store. Any other command starts it when needed
    #[command(hide = true)]
    Serve {
        /// Stop after this many minutes without a request
        #[arg(long, default_value_t = 60)]
        idle_minutes: u64,
    },
}

#[derive(Subcommand)]
enum StoreDo {
    /// Show what this store is
    Show,
    /// Check whether the store is whole, such as after a crash. It reads everything, and changes nothing
    Check,
    /// Make a copy of the store, which is a store itself. The store stays in use meanwhile
    Copy {
        /// The file to make. Nothing may be there yet
        place: PathBuf,
        /// Who makes it
        #[arg(long, env = "DNA_BY")]
        by: String,
        /// The datum that says why
        #[arg(long)]
        why: Option<String>,
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
    },
}

#[derive(Subcommand)]
enum ViewDo {
    /// List the views of the store
    List,
    /// Make another view. It has nothing in it but what it includes, and is a part of the view in use
    Add(views::Add),
    /// Put something in a view, or take it out
    Change(views::Change),
    /// Take a view away. Nothing that was recorded is deleted
    Remove(views::Remove),
    /// Show what a view includes, since when, and how it reads
    Show(views::Show),
    /// What `add` was called before it was released
    #[command(hide = true)]
    New(views::New),
}

#[derive(Subcommand)]
enum DatumDo {
    /// Capture one datum, with its name and aliases
    Add(new_datum::Add),
    /// Show all about one datum: a thing, a note, or a fact. Its name, aliases and facts, who recorded it, and what links to it
    Show(datum_show::Show),
    /// Find things and notes by words, by facts, and by what they were derived from
    ///
    /// All that is given has to fit, and each result says what fitted. Those that are called so come first, and then the
    /// newest. Everything after `--` is words, also `a=b`.
    Search(search::Search),
    /// Take a datum away, or bring it back
    ///
    /// From now on it is in no search and no list, and no alias leads to it. Nothing is deleted, and its identity still
    /// shows it. To bring it back, remove the removal that the answer names.
    Remove(remove::Remove),
    /// Erase all about a datum for good
    ///
    /// That is its name, its aliases, and its facts, also old ones, whoever recorded them. Only the identity is left.
    /// Without `--yes` it erases nothing, and says what it would erase. For one fact, name the fact.
    ///
    /// What is recorded about it between the two commands goes too, and the answer says what was erased. A fact about two
    /// things stays for the other one, until that one is erased too.
    ///
    /// The answer names under `left` what stays and can still be read, with what it is to the datum: `a fact about it`,
    /// `a fact that links to it`, `an alias of it`, `the word of an alias of it`, `merged with it`, `a reason for it`, or
    /// `links to it as` and the role, such as `answers`.
    Erase(remove::Erase),
    /// What 0.1.0 found by an alias
    #[command(hide = true)]
    Find(old_datum::Find),
    /// The names that `show` and `do` had in 0.1.0
    #[command(hide = true)]
    Get(old_datum::Get),
    #[command(hide = true)]
    Connections(old_datum::Connections),
    #[command(hide = true)]
    Capture(old_datum::Capture),
}

#[derive(Subcommand)]
enum ThreadDo {
    /// List the threads, the one with the newest message first
    List {
        #[arg(long)]
        most: Option<usize>,
        #[command(flatten)]
        asked: Asked,
    },
    /// Read the messages of a thread, in order
    Read(Box<sets::Read>),
    /// Post a message at the end of a thread
    Post {
        thread: String,
        text: String,
        /// Who says it
        #[arg(long, env = "DNA_BY")]
        by: String,
        /// The view in use, by name or identity
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
        /// Agents are to act on it
        #[arg(long)]
        direction: bool,
        /// The message it answers
        #[arg(long)]
        answers: Option<String>,
        /// Somebody it waits for. It then shows in that person's inbox
        #[arg(long, value_name = "PERSON")]
        awaits: Vec<String>,
        /// The story or supposition it belongs to
        #[arg(long)]
        claimed_in: Option<String>,
        /// Post nothing when this question, written as JSON, finds something
        #[arg(long)]
        unless: Vec<String>,
    },
}

#[derive(Subcommand)]
enum ChangeDo {
    /// Show what changed since a point
    List {
        /// A point from an earlier answer, `beginning`, or `now`
        #[arg(long, default_value = "beginning")]
        after: String,
        /// Keep going, one change for each line. After `now`, the first line holds only the point
        #[arg(long)]
        follow: bool,
        /// At most this many
        #[arg(long)]
        most: Option<usize>,
        /// Read the names of datums as this view does
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
    },
    /// Show the newest changes first
    Recent {
        /// Only those before this point, such as the `point` of the last answer
        #[arg(long)]
        before: Option<String>,
        /// At most this many
        #[arg(long)]
        most: Option<usize>,
        /// Read the names of datums as this view does
        #[arg(long, env = "DNA_VIEW")]
        view: Option<String>,
    },
}

#[derive(Subcommand)]
enum Control {
    /// Tell whether the service runs, its version, and the version that a restart would bring
    Status,
    /// Start the service, when none runs
    Start,
    /// Stop the service. The next request to the store starts one again
    Stop {
        /// Do not wait for a copy that is being made. It ends unfinished
        #[arg(long)]
        now: bool,
    },
    /// Stop the service, and start one from the current DNA
    Restart {
        /// Do not wait for a copy that is being made. It ends unfinished
        #[arg(long)]
        now: bool,
    },
}

/// `datum show --field` is `fact show` now, with the other options kept.
fn field_is_a_fact_command(thing: &str, field: &str, history: bool, asked: &Asked) -> run::Stop {
    let word = |text: &str| steps::Word::from(text.to_owned());
    let mut words: Vec<_> = ["fact", "show", thing, field].into_iter().map(word).collect();
    for (flag, value) in [("--at", &asked.at), ("--recorded-by", &asked.recorded_by)] {
        if let Some(value) = value {
            words.extend([word(flag), word(value)]);
        }
    }
    for (flag, all) in [("--scope", &asked.scopes), ("--only", &asked.only)] {
        for value in all {
            words.extend([word(flag), word(value)]);
        }
    }
    if asked.all {
        words.push(word("--all"));
    }
    if history {
        words.push(word("--history"));
    }
    let message = "`datum show --field` is now `fact show <datum> <field>`";
    let refused = serde_json::json!({ "cause": "not-understood", "message": message });
    run::Stop::misread(refused, run::Told::Commands(vec![words], asked.view.clone()))
}

#[derive(Args)]
struct Asked {
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
    /// As recorded by a time, or by a point
    #[arg(long)]
    recorded_by: Option<String>,
    /// As it was in the world at a date, or at a point on a timeline
    #[arg(long)]
    at: Option<String>,
    /// Ask in this scope, such as a story. `none` stands for facts in no scope
    #[arg(long = "scope")]
    scopes: Vec<String>,
    /// Show only what these recorded
    #[arg(long)]
    only: Vec<String>,
    /// Show what is in the whole store, and not only what is in the view. It needs no view
    #[arg(long)]
    all: bool,
}

impl Asked {
    /// What `--only` names, as it was typed: `what Ann or Ben recorded`.
    fn recorded_by_these(&self) -> Option<String> {
        (!self.only.is_empty()).then(|| format!("what {} recorded", self.only.join(" or ")))
    }

    /// Says that nothing was found of these people, where `--only` names some (reach#R1291).
    fn nothing(&self, words: String) -> String {
        match self.recorded_by_these() {
            Some(theirs) => format!("{words}, of {theirs}"),
            None => words,
        }
    }

    fn json(&self) -> Value {
        let mut asked = Map::new();
        let mut put = |name: &str, value: Value| drop(asked.insert(name.into(), value));
        put("view", json!(self.view));
        put("recorded_by", json!(self.recorded_by));
        put("at", json!(self.at));
        if !self.scopes.is_empty() {
            let scopes: Vec<_> = self
                .scopes
                .iter()
                .map(|scope| (scope != "none").then_some(scope))
                .collect();
            put("scopes", json!(scopes));
        }
        if self.all {
            put("all", true.into());
        }
        if !self.only.is_empty() {
            put("only", json!(self.only));
        }
        asked.into()
    }

    /// The settings with each scope and person named by identity. The point and the date are no datums.
    fn resolved(&self, names: &Names<'_>) -> Result<Value, Stop> {
        let mut asked = self.json();
        if !self.only.is_empty() {
            asked["only"] = names.people(&self.only)?.into();
        }
        if !self.scopes.is_empty() {
            let scope = |scope: &String| match scope == "none" {
                true => Ok(Value::Null),
                false => names.datum(scope).map(Value::from),
            };
            asked["scopes"] = self.scopes.iter().map(scope).collect::<Result<Vec<_>, Stop>>()?.into();
        }
        Ok(asked)
    }
}
