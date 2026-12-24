//! The `dna` command. It turns what is typed into a request, and prints the answer.

mod browser;

use crate::{
    agents, install,
    service::{place, serve, usual_place, version, Client, Program},
};
use clap::{Args, Parser, Subcommand};
use serde_json::{json, Map, Value};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

/// Remember anything as datums, connect them, and ask what holds.
#[derive(Parser)]
#[command(name = "dna", version = version())]
struct Typed {
    /// The file of the store. Without it, your own store is used.
    #[arg(long, global = true, env = "DNA_STORE")]
    store: Option<PathBuf>,
    #[command(subcommand)]
    what: What,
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
    fn put(&self, request: &mut Value) -> Result<(), Value> {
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
    /// Show what this store is
    About,
    /// Check whether the store is whole, such as after a crash. It reads everything, and changes nothing
    Check,
    /// List the instances of the store
    Instances,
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
    /// Capture datums, written as JSON, all or none
    Capture {
        /// The capture, or `-` to read it from standard input
        #[arg(default_value = "-")]
        json: String,
    },
    /// Capture one datum with some text
    Add {
        text: String,
        #[arg(long)]
        by: String,
        /// Connect a datum, as `role=identity`
        #[arg(long = "connect", value_parser = pair)]
        connects: Vec<(String, String)>,
    },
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
    /// Find a datum by a handle, such as `cyberuni/dna#12`
    Handle {
        handle: String,
        #[command(flatten)]
        asked: Asked,
    },
    /// Find what connects a datum
    Connecting {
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
    /// Ask whether something worked out earlier, such as a summary, still stands. It must name what it was `derived from`
    Fresh {
        #[arg(required = true)]
        answers: Vec<String>,
        #[command(flatten)]
        asked: Asked,
    },
    /// Find what was derived from some datums, and whether each still stands. Without any, everything that was derived
    Derived {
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
    /// Show what changed since a point
    Changes {
        /// A point from an earlier answer, `beginning`, or `now`
        #[arg(long, default_value = "beginning")]
        after: String,
        /// Keep going, one change for each line
        #[arg(long)]
        follow: bool,
        /// Read the names of datums as this instance does
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
    },
    /// List the threads, the one with the newest message first
    Threads {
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
    /// Drop replaced facts that nothing depends on
    Drop {
        #[arg(long)]
        by: String,
        /// It has no default, because dropping cannot be undone
        #[arg(long, short)]
        instance: String,
    },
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
        what: Control,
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
    Serve {
        /// Stop after this many minutes without a request
        #[arg(long, default_value_t = 60)]
        idle_minutes: u64,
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

fn from_input(json: &str) -> Result<Value, Value> {
    let mut text = json.to_owned();
    if json == "-" {
        text.clear();
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|error| not_understood(&error.to_string()))?;
    }
    serde_json::from_str(&text).map_err(|error| not_understood(&error.to_string()))
}

fn not_understood(why: &str) -> Value {
    json!({ "cause": "not-understood", "message": why })
}

/// A number or a truth when it reads as one. Quote it twice, as in `'"12"'`, to keep it as text.
fn content(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value @ (Value::Number(_) | Value::Bool(_) | Value::String(_))) => value,
        _ => text.into(),
    }
}

pub fn run() -> ExitCode {
    // Asked first, because the file of this program can be replaced while it runs.
    let _ = place();
    let typed = Typed::parse();
    match act(&typed) {
        Ok(()) => ExitCode::SUCCESS,
        Err(refused) => {
            match typed.what {
                // A person reads it, in the middle of what the install command says.
                What::InstallThis { .. } => note(refused["message"].as_str().unwrap_or_default()),
                _ => note(&refused.to_string()),
            }
            ExitCode::FAILURE
        }
    }
}

fn act(typed: &Typed) -> Result<(), Value> {
    let as_json = |failure| serde_json::to_value::<crate::service::Failure>(failure).unwrap_or_default();
    // These need no store, and no place for one.
    match &typed.what {
        What::Speaks => {
            say(&serde_json::to_string(&Program::this()).unwrap_or_default());
            return Ok(());
        }
        What::InstallThis { version } => {
            say(&install::install_this(version)?);
            return Ok(());
        }
        What::Update => {
            let done = install::update(note)?;
            say(&serde_json::to_string_pretty(&done.told).unwrap_or_default());
            return done.trouble.map_or(Ok(()), Err);
        }
        _ => {}
    }
    let store = match &typed.store {
        Some(store) => store.clone(),
        None => {
            let store = usual_place().map_err(as_json)?;
            store.parent().map(std::fs::create_dir_all);
            store
        }
    };
    let request = match &typed.what {
        What::Serve { idle_minutes } => return serve(&store, Duration::from_secs(idle_minutes * 60)).map_err(as_json),
        What::Mcp { by, instance } => {
            agents::attend(
                Client::of(&store)?,
                agents::Agent {
                    by: by.clone(),
                    instance: instance.clone(),
                },
            );
            return Ok(());
        }
        What::Changes {
            after,
            follow: true,
            instance,
        } => return follow(&Client::of(&store)?, after, instance.as_deref()),
        What::Changes { after, instance, .. } => json!({ "do": "changes", "after": after, "instance": instance }),
        What::Check => json!({ "do": "check" }),
        What::About => json!({ "do": "about" }),
        What::Instances => json!({ "do": "instances" }),
        What::SetUp { name, by, voices } => {
            let voices = if voices.is_empty() {
                std::slice::from_ref(by)
            } else {
                voices
            };
            json!({ "do": "set-up", "name": name, "by": by, "voices": voices })
        }
        What::Capture { json } => {
            let mut capture = from_input(json)?;
            if !capture.is_object() {
                return Err(not_understood("a capture is an object with datums"));
            }
            capture["do"] = "capture".into();
            capture
        }
        What::Add { text, by, connects } => {
            let mut all = Map::new();
            for (role, to) in connects {
                if let Value::Array(already) = all.entry(role.clone()).or_insert_with(|| json!([])) {
                    already.push(to.as_str().into());
                }
            }
            json!({ "do": "capture", "by": by, "datums": [{ "content": content(text), "connects": all }] })
        }
        What::Edit {
            fact,
            content: new,
            by,
            meaning,
            starts,
            instance,
        } => json!({
            "do": "edit", "fact": fact, "content": content(new), "by": by,
            "meaning": meaning, "starts": starts, "instance": instance,
        }),
        What::Get { ids, instance } => json!({ "do": "get", "ids": ids, "instance": instance }),
        What::State { thing, field, asked } => {
            json!({ "do": "state", "thing": thing, "field": field, "asked": asked.json() })
        }
        What::Members {
            set,
            fields,
            only,
            part,
            asked,
        } => {
            let mut request = json!({
            "do": "members", "set": set, "fields": fields, "part": part.json(), "asked": asked.json(),
            });
            only.put(&mut request)?;
            request
        }
        What::Threads { most, asked } => json!({ "do": "threads", "most": most, "asked": asked.json() }),
        What::Post {
            thread,
            text,
            by,
            direction,
            answers,
            awaits,
            claimed_in,
            unless,
        } => json!({
            "do": "post", "thread": thread, "text": text, "by": by, "direction": direction,
            "answers": answers, "awaits": awaits, "claimed_in": claimed_in,
            "unless": unless.iter().map(|question| from_input(question)).collect::<Result<Vec<_>, _>>()?,
        }),
        What::Open { view, no_browser } => return open(&Client::of(&store)?, view.as_deref(), *no_browser),
        // They were done above.
        What::Speaks | What::InstallThis { .. } | What::Update => return Ok(()),
        What::Service { what } => return control(&Client::of(&store)?, &store, what),
        What::Door { speaks, oldest_service } => {
            let client = Program {
                speaks: *speaks,
                oldest_service: *oldest_service,
                ..Program::default()
            };
            let door = Client::of(&store)?.on_behalf_of(client).door()?;
            say(&serde_json::to_string(&door).unwrap_or_default());
            return Ok(());
        }
        What::Recent { before, most, instance } => {
            json!({ "do": "recent", "before": before, "most": most, "instance": instance })
        }
        What::Handle { handle, asked } => json!({ "do": "handle", "handle": handle, "asked": asked.json() }),
        What::Connecting {
            to,
            role,
            corrected_too,
            only,
            part,
            asked,
        } => {
            let mut request = json!({
            "do": "connecting", "connects": [{ "role": role, "to": to }],
            "corrected_too": corrected_too, "part": part.json(), "asked": asked.json(),
            });
            only.put(&mut request)?;
            request
        }
        What::Fresh { answers, asked } => json!({ "do": "fresh", "answers": answers, "asked": asked.json() }),
        What::Derived {
            from,
            states,
            after,
            most,
            asked,
        } => json!({
            "do": "derived", "from": (!from.is_empty()).then_some(from), "states": states, "after": after, "most": most,
            "asked": asked.json(),
        }),
        What::Erase {
            ids,
            fields,
            by,
            instance,
        } => json!({ "do": "erase", "datums": ids, "fields": fields, "by": by, "instance": instance }),
        What::Copy { place, by, why } => {
            // From here, because the service runs in another folder (R708).
            let full = std::path::absolute(place).map_err(|error| not_understood(&error.to_string()))?;
            let full = full
                .to_str()
                .ok_or_else(|| not_understood("the place is not plain text"))?;
            json!({ "do": "copy", "place": full, "by": by, "why": why })
        }
        What::Drop { by, instance } => json!({ "do": "drop", "by": by, "instance": instance }),
        What::Do { json } => from_input(json)?,
    };
    let answer = Client::of(&store)?.ask(&request, Duration::ZERO)?;
    say(&serde_json::to_string_pretty(&answer).unwrap_or_default());
    Ok(())
}

fn control(client: &Client, store: &Path, what: &Control) -> Result<(), Value> {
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
    say(&serde_json::to_string_pretty(&told).unwrap_or_default());
    Ok(())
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

/// Opens the dashboard, at a view when its address is given. Only the part after `#` names the view.
fn open(client: &Client, view: Option<&str>, no_browser: bool) -> Result<(), Value> {
    let view = match view {
        None => "",
        Some(view) => {
            let at = view
                .find('#')
                .ok_or_else(|| not_understood("the address of a view has a # in it"))?;
            &view[at..]
        }
    };
    let address = format!("{}{view}", client.address()?);
    if !no_browser && browser::open(&address) {
        say("The dashboard opens in the browser.");
        return Ok(());
    }
    if !no_browser {
        note("No browser could be started here.");
    }
    note("This address opens the dashboard once, within 5 minutes:");
    say(&address);
    Ok(())
}

fn follow(client: &Client, after: &str, instance: Option<&str>) -> Result<(), Value> {
    let ask = |after: &Value, wait| {
        let request = json!({ "do": "changes", "after": after, "instance": instance });
        client.ask(&request, wait)
    };
    // "now" is settled first. If DNA stops later, nothing recorded since is left out.
    let mut after = if after == "now" {
        ask(&after.into(), Duration::ZERO)?["point"].clone()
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
