//! The `dna` command. It turns what is typed into a request, and shows the answer.

mod browser;
mod encode;
mod run;
mod steps;
mod view;

pub use run::run;

use crate::service::version;
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{json, Map, Value};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Toon,
    Json,
    Text,
}

/// Remember anything as datums, connect them, and ask what holds.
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
    fn put<E>(&self, request: &mut Value, from_input: impl Fn(&str) -> Result<Value, E>) -> Result<(), E> {
        let condition = |text: &String| match text.starts_with('{') {
            true => from_input(text),
            false => Ok(json!({ "role": text })),
        };
        request["without"] = self.without.iter().map(condition).collect::<Result<_, _>>()?;
        request["after"] = self.after.as_deref().into();
        Ok(())
    }
}

#[derive(Subcommand)]
enum What {
    /// The store: what it is, whether it is whole, and copies of it
    Store {
        #[command(subcommand)]
        what: Option<StoreDo>,
    },
    /// The ways of using DNA that are set up
    Instance {
        #[command(subcommand)]
        what: Option<InstanceDo>,
    },
    /// Datums: capture them, and ask about them
    Datum {
        #[command(subcommand)]
        what: Option<DatumDo>,
    },
    /// Facts: give one a new value, or drop replaced ones
    Fact {
        #[command(subcommand)]
        what: Option<FactDo>,
    },
    /// What was worked out from datums, and whether it still stands
    #[command(args_conflicts_with_subcommands = true)]
    Derived {
        /// The instance in use, by name or identity
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
        #[command(subcommand)]
        what: Option<DerivedDo>,
    },
    /// Threads of messages
    #[command(args_conflicts_with_subcommands = true)]
    Thread {
        /// The instance in use, by name or identity
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
        #[command(subcommand)]
        what: Option<ThreadDo>,
    },
    /// What changed in the store
    Change {
        #[command(subcommand)]
        what: Option<ChangeDo>,
    },
    /// Open the dashboard in the browser
    Open {
        /// The address of a view, to come back to it
        view: Option<String>,
        /// Only print the address, which opens the dashboard once
        #[arg(long)]
        no_browser: bool,
    },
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
    /// Send any request, written as JSON
    Do {
        #[arg(default_value = "-")]
        json: String,
    },
    /// Give an agent this store, over MCP on standard input and output
    Mcp {
        /// Who the agent is. Everything it captures is recorded as said by this one
        #[arg(long, env = "DNA_BY")]
        by: Option<String>,
        /// The instance it uses when it names none
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
    },
    /// See or control the service of the store. It starts by itself when it is needed, so this is seldom necessary
    Service {
        #[command(subcommand)]
        what: Option<Control>,
    },
    /// Get the newest DNA, when the install command put this one here, and restart each service that is older
    Update,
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
        #[arg(long)]
        by: String,
        /// The datum that says why
        #[arg(long)]
        why: Option<String>,
    },
}

#[derive(Subcommand)]
enum InstanceDo {
    /// List the instances of the store
    List,
    /// Set up an instance: a way of using DNA
    SetUp {
        name: String,
        /// Who sets it up: an identity, or a name for a new person
        #[arg(long)]
        by: String,
        /// Whose datums count. Without it, only the one who sets it up
        #[arg(long = "voice")]
        voices: Vec<String>,
    },
}

#[derive(Subcommand)]
enum DatumDo {
    /// Capture one datum with some text
    Add {
        text: String,
        #[arg(long)]
        by: String,
        /// Connect a datum, as `role=identity`
        #[arg(long = "connect", value_parser = pair)]
        connects: Vec<(String, String)>,
    },
    /// Capture datums, written as JSON, all or none
    Capture {
        /// The capture, or `-` to read it from standard input
        #[arg(default_value = "-")]
        json: String,
    },
    /// Show datums as they were captured
    Get {
        ids: Vec<String>,
        /// Read the names of datums as this instance does
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
    },
    /// Ask what holds for a thing
    State {
        thing: String,
        #[arg(long)]
        field: Option<String>,
        #[command(flatten)]
        asked: Asked,
    },
    /// Find a datum by a handle, such as `cyberuni/dna#12`
    Find {
        handle: String,
        #[command(flatten)]
        asked: Asked,
    },
    /// Find what connects a datum
    Connections {
        to: String,
        #[arg(long)]
        role: Option<String>,
        #[arg(long)]
        corrected_too: bool,
        #[command(flatten)]
        only: Only,
        #[command(flatten)]
        part: Part,
        #[command(flatten)]
        asked: Asked,
    },
    /// List the members of a set, in order
    Members {
        set: String,
        /// Show this field of each member
        #[arg(long = "field")]
        fields: Vec<String>,
        #[command(flatten)]
        only: Only,
        #[command(flatten)]
        part: Part,
        #[command(flatten)]
        asked: Asked,
    },
    /// Erase the content of datums for good. The words of a message are a fact about it: `--field text` erases them
    /// too. The answer says what is attached and still holds content
    Erase {
        #[arg(required = true)]
        ids: Vec<String>,
        /// Erase the facts about the datums in this field too, in every version
        #[arg(long = "field")]
        fields: Vec<String>,
        #[arg(long)]
        by: String,
        /// The instance in use, by name or identity
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
    },
}

#[derive(Subcommand)]
enum FactDo {
    /// Give a fact a new value
    Edit {
        fact: String,
        content: String,
        #[arg(long)]
        by: String,
        /// `happened` or `recorded-wrongly`. Without it, the schema decides
        #[arg(long)]
        meaning: Option<String>,
        /// When it happened: a date, or a point on a timeline
        #[arg(long)]
        starts: Option<String>,
        /// The instance in use, by name or identity
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
    },
    /// Drop replaced facts that nothing depends on
    Drop {
        #[arg(long)]
        by: String,
        /// It has no default, because dropping cannot be undone
        #[arg(long, short)]
        instance: String,
    },
}

#[derive(Subcommand)]
enum DerivedDo {
    /// Find what was derived from some datums, and whether each still stands. Without any, everything that was derived
    List {
        from: Vec<String>,
        /// Only what is `stale`, `unknown` or `fresh`
        #[arg(long = "state")]
        states: Vec<String>,
        /// Go on after this one, the `next` of the last answer
        #[arg(long)]
        after: Option<String>,
        /// At most this many
        #[arg(long)]
        most: Option<usize>,
        #[command(flatten)]
        asked: Asked,
    },
    /// Ask whether something worked out earlier, such as a summary, still stands. It must name what it was `derived from`
    Check {
        #[arg(required = true)]
        answers: Vec<String>,
        #[command(flatten)]
        asked: Asked,
    },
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
    /// Post a message at the end of a thread
    Post {
        thread: String,
        text: String,
        /// Who says it: an identity, or the name of a new person
        #[arg(long)]
        by: String,
        /// Agents are to act on it
        #[arg(long)]
        direction: bool,
        /// The message it answers
        #[arg(long)]
        answers: Option<String>,
        /// Somebody it waits for, by identity. It then shows in that person's inbox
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
        /// Keep going, one change for each line
        #[arg(long)]
        follow: bool,
        /// At most this many
        #[arg(long)]
        most: Option<usize>,
        /// Read the names of datums as this instance does
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
    },
    /// Show the newest changes first
    Recent {
        /// Only those before this point, such as the `point` of the last answer
        #[arg(long)]
        before: Option<String>,
        /// At most this many
        #[arg(long)]
        most: Option<usize>,
        /// Read the names of datums as this instance does
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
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

#[derive(Args)]
struct Asked {
    /// The instance in use, by name or identity
    #[arg(long, short, env = "DNA_INSTANCE")]
    instance: Option<String>,
    /// As recorded by a time, or by a point
    #[arg(long)]
    recorded_by: Option<String>,
    /// As it was in the world at a date, or at a point on a timeline
    #[arg(long)]
    at: Option<String>,
    /// Ask in this scope, such as a story. `none` stands for facts in no scope
    #[arg(long = "scope")]
    scopes: Vec<String>,
    /// Count only these voices, or `every` one
    #[arg(long = "voice")]
    voices: Vec<String>,
}

impl Asked {
    fn json(&self) -> Value {
        let mut asked = Map::new();
        let mut put = |name: &str, value: Value| drop(asked.insert(name.into(), value));
        put("instance", json!(self.instance));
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
        match self.voices.as_slice() {
            [] => {}
            [every] if every == "every" => put("voices", json!("every")),
            voices => put("voices", json!(voices)),
        }
        asked.into()
    }
}

fn pair(text: &str) -> Result<(String, String), String> {
    let (role, to) = text.split_once('=').ok_or("write it as role=identity")?;
    Ok((role.into(), to.into()))
}
