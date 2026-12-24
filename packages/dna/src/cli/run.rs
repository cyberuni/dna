//! Does what was typed: asks the service, and prints what it answers or why it refused.

use super::{
    browser, encode,
    steps::{self, called, Steps, IDENTITY, YOU},
    view::{self, How, View},
    ChangeDo, Control, DatumDo, DerivedDo, FactDo, Format, InstanceDo, StoreDo, ThreadDo, Typed, What,
};
use crate::{
    agents, install,
    service::{place, serve, usual_place, Client, Failure, Program},
};
use clap::{error::ErrorKind, CommandFactory, Parser};
use serde_json::{json, Map, Value};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};

/// The most items of a list that are shown, when the command says nothing of how many.
const SHOWN: usize = 30;
/// The newest changes that `dna` alone, and a group alone, show.
const NEWEST: usize = 5;
/// The most changes that DNA gives at once when a request does not say.
const MOST_CHANGES: usize = 1000;
/// The exit status of a command that the command line did not understand, and sent nothing for.
const NOT_UNDERSTOOD: u8 = 2;

/// Why a command failed.
enum Stop {
    /// Nothing was sent.
    NotUnderstood(String),
    Refused(Value),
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
struct Out<'a> {
    format: Format,
    full: bool,
    typed: steps::Typed<'a>,
}

impl Out<'_> {
    fn steps(&self) -> Steps<'_> {
        Steps::new(self.typed)
    }

    fn print(&self, value: &Value, steps: Vec<String>) {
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

    fn view(&self, view: View<'_>) {
        let (value, steps) = view.value();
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
            if matches!(word.as_str(), "--store" | "--format" | "--instance" | "-i") {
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
    let typed = match Typed::try_parse() {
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
            let said = said.strip_prefix("error: ").unwrap_or(&said).to_owned();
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

/// The commands that may help after a refusal, each of which is not refused itself.
fn after_refusal(refused: &Value, store: Option<&str>) -> Vec<String> {
    let mut steps = Steps::new(steps::Typed {
        words: &[],
        store,
        sent: None,
    });
    match refused["cause"].as_str().unwrap_or_default() {
        "no-instance" | "not-an-instance" | "not-an-instance-yet" | "name-in-use" => {
            steps.offer(&["instance", "list"], None)
        }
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

/// A number or a truth when it reads as one. Quote it twice, as in `'"12"'`, to keep it as text.
fn content(text: &str) -> Value {
    match serde_json::from_str(text) {
        Ok(value @ (Value::Number(_) | Value::Bool(_) | Value::String(_))) => value,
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

/// A command that asks one request.
struct Command {
    request: Value,
}

impl Command {
    fn of(request: Value) -> Result<Option<Self>, Stop> {
        Ok(Some(Command { request }))
    }
}

/// The request of a command of a group, or `None` when the group was typed alone.
fn command_of(what: &What) -> Result<Option<Command>, Stop> {
    match what {
        What::Store { what: Some(what) } => match what {
            StoreDo::Show => Command::of(json!({ "do": "about" })),
            StoreDo::Check => Command::of(json!({ "do": "check" })),
            StoreDo::Copy { place, by, why } => {
                // From here, because the service runs in another folder (R708).
                let full = std::path::absolute(place).map_err(|error| Stop::NotUnderstood(error.to_string()))?;
                let full = full
                    .to_str()
                    .ok_or_else(|| Stop::NotUnderstood("the place is not plain text".into()))?;
                Command::of(json!({ "do": "copy", "place": full, "by": by, "why": why }))
            }
        },
        What::Instance { what: Some(what) } => match what {
            InstanceDo::List => Command::of(json!({ "do": "instances" })),
            InstanceDo::SetUp { name, by, voices } => {
                let voices = if voices.is_empty() {
                    std::slice::from_ref(by)
                } else {
                    voices
                };
                Command::of(json!({ "do": "set-up", "name": name, "by": by, "voices": voices }))
            }
        },
        What::Datum { what: Some(what) } => datum_command(what),
        What::Fact { what: Some(what) } => match what {
            FactDo::Edit {
                fact,
                content: new,
                by,
                meaning,
                starts,
                instance,
            } => Command::of(json!({
                "do": "edit", "fact": fact, "content": content(new), "by": by,
                "meaning": meaning, "starts": starts, "instance": instance,
            })),
            FactDo::Drop { by, instance } => Command::of(json!({ "do": "drop", "by": by, "instance": instance })),
        },
        What::Derived { what: Some(what), .. } => match what {
            DerivedDo::Check { answers, asked } => {
                Command::of(json!({ "do": "fresh", "answers": answers, "asked": asked.json() }))
            }
            DerivedDo::List {
                from,
                states,
                after,
                most,
                asked,
            } => Command::of(json!({
                "do": "derived", "from": (!from.is_empty()).then_some(from), "states": states, "after": after,
                "most": most, "asked": asked.json(),
            })),
        },
        What::Thread { what: Some(what), .. } => match what {
            ThreadDo::List { most, asked } => {
                Command::of(json!({ "do": "threads", "most": most, "asked": asked.json() }))
            }
            ThreadDo::Post {
                thread,
                text,
                by,
                direction,
                answers,
                awaits,
                claimed_in,
                unless,
            } => Command::of(json!({
                "do": "post", "thread": thread, "text": text, "by": by, "direction": direction,
                "answers": answers, "awaits": awaits, "claimed_in": claimed_in,
                "unless": unless.iter().map(|question| from_input(question)).collect::<Result<Vec<_>, _>>()?,
            })),
        },
        What::Change { what: Some(what) } => match what {
            ChangeDo::List {
                after, most, instance, ..
            } => Command::of(json!({ "do": "changes", "after": after, "most": most, "instance": instance })),
            ChangeDo::Recent { before, most, instance } => {
                Command::of(json!({ "do": "recent", "before": before, "most": most, "instance": instance }))
            }
        },
        What::Do { json } => Command::of(from_input(json)?),
        _ => Ok(None),
    }
}

fn datum_command(what: &DatumDo) -> Result<Option<Command>, Stop> {
    match what {
        DatumDo::Capture { json } => {
            let mut capture = from_input(json)?;
            if !capture.is_object() {
                return Err(Stop::NotUnderstood("a capture is an object with datums".into()));
            }
            capture["do"] = "capture".into();
            Command::of(capture)
        }
        DatumDo::Add { text, by, connects } => {
            let mut all = Map::new();
            for (role, to) in connects {
                if let Value::Array(already) = all.entry(role.clone()).or_insert_with(|| json!([])) {
                    already.push(to.as_str().into());
                }
            }
            Command::of(json!({ "do": "capture", "by": by, "datums": [{ "content": content(text), "connects": all }] }))
        }
        DatumDo::Get { ids, instance } => Command::of(json!({ "do": "get", "ids": ids, "instance": instance })),
        DatumDo::State { thing, field, asked } => {
            Command::of(json!({ "do": "state", "thing": thing, "field": field, "asked": asked.json() }))
        }
        DatumDo::Members {
            set,
            fields,
            only,
            part,
            asked,
        } => {
            let mut request = json!({
                "do": "members", "set": set, "fields": fields, "part": part.json(), "asked": asked.json(),
            });
            only.put(&mut request, from_input)?;
            Command::of(request)
        }
        DatumDo::Find { handle, asked } => {
            Command::of(json!({ "do": "handle", "handle": handle, "asked": asked.json() }))
        }
        DatumDo::Connections {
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
            only.put(&mut request, from_input)?;
            Command::of(request)
        }
        DatumDo::Erase {
            ids,
            fields,
            by,
            instance,
        } => Command::of(json!({ "do": "erase", "datums": ids, "fields": fields, "by": by, "instance": instance })),
    }
}

/// Asks for no more than is shown, when the command says nothing of how many.
fn limit(request: &mut Value) {
    match request["do"].as_str() {
        Some("members" | "connecting") if request["part"].is_null() => request["part"] = json!({ "most": SHOWN }),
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
        Value::Null => json!({ "instance": request["instance"] }),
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
fn answer(client: &Client, out: &Out<'_>, command: Command, as_written: bool) -> Result<(), Stop> {
    let mut request = command.request;
    let shows = out.format != Format::Json;
    if shows && !as_written {
        if !out.full {
            limit(&mut request);
        }
        // What a member is called and what it says are facts, which are asked for with it.
        if request["do"] == "members" && request["fields"].as_array().is_none_or(Vec::is_empty) {
            request["fields"] = json!(["name", "text"]);
        }
    }
    let mut answer = client.ask(&request, Duration::ZERO)?;
    if !shows {
        say(&pretty(&answer));
        return Ok(());
    }
    and_more(client, &request, &mut answer)?;
    let action = request["do"].as_str().unwrap_or_default().to_owned();
    let said = |id: &str| text_of(client, &request, id);
    let how = How {
        full: out.full,
        request: &request,
        said: &said,
    };
    let sent = steps::Typed {
        sent: as_written.then_some(&request),
        ..out.typed
    };
    let mut view = View::new(Steps::new(sent));
    view::show(&action, &answer, &how, &mut view);
    out.view(view);
    Ok(())
}

/// The first datum of the newest changes that is a fact: what gives a field a value.
fn fact_in(recent: &Value) -> Option<&str> {
    recent["changes"]
        .as_array()?
        .iter()
        .filter(|change| change["kind"] == "captured")
        .flat_map(|change| change["datums"].as_array().into_iter().flatten())
        .find(|datum| datum["connects"]["field"].is_array() && !datum["content"].is_null())
        .and_then(|datum| datum["id"].as_str())
}

/// A group typed alone: data of the store, and then the commands of the group.
fn group(client: &Client, store: &Path, out: &Out<'_>, what: &What) -> Result<(), Stop> {
    let ask = |request: &Value| client.ask(request, Duration::ZERO);
    let (request, instance) = match what {
        What::Store { .. } => (json!({ "do": "about" }), None),
        What::Instance { .. } => (json!({ "do": "instances" }), None),
        What::Datum { .. } | What::Fact { .. } | What::Change { .. } => {
            (json!({ "do": "recent", "most": NEWEST }), None)
        }
        What::Derived {
            instance: Some(instance),
            ..
        } => (
            json!({ "do": "derived", "states": ["stale"], "most": SHOWN, "asked": { "instance": instance } }),
            Some(instance.as_str()),
        ),
        What::Thread {
            instance: Some(instance),
            ..
        } => (
            json!({ "do": "threads", "most": SHOWN, "asked": { "instance": instance } }),
            Some(instance.as_str()),
        ),
        What::Derived { .. } | What::Thread { .. } => (json!({ "do": "instances" }), None),
        _ => return control(client, store, out, &Control::Status),
    };
    let answer = ask(&request)?;
    if out.format == Format::Json {
        say(&pretty(&answer));
        return Ok(());
    }
    let action = request["do"].as_str().unwrap_or_default();
    let said = |id: &str| text_of(client, &request, id);
    let how = How {
        full: out.full,
        request: &request,
        said: &said,
    };
    let mut view = View::new(out.steps());
    view::show(action, &answer, &how, &mut view);
    let mut steps = out.steps();
    match what {
        What::Store { .. } => {
            steps.offer(&["store", "show"], None);
            steps.offer(&["store", "check"], None);
            // A copy is made by somebody the store holds, and a new store holds nobody.
            if !answer["runner"].is_null() {
                steps.offer(&["store", "copy", "<file>", "--by", IDENTITY], None);
            }
        }
        What::Instance { .. } => {
            steps.offer(&["instance", "list"], None);
            steps.offer(&["instance", "set-up", "<name>", "--by", YOU], None);
        }
        What::Datum { .. } | What::Change { .. } | What::Fact { .. } => {
            match what {
                What::Datum { .. } => {
                    match answer["changes"][0].is_null() {
                        true => steps.offer(&["datum", "capture", "--help"], None),
                        false => steps.offer(&["datum", "add", "<text>", "--by", IDENTITY], None),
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
                What::Fact { .. } => {
                    // A fact is edited in an instance, which decides what an edit means.
                    let instances = ask(&json!({ "do": "instances" }))?;
                    match (fact_in(&answer), called(&instances["instances"][0])) {
                        (Some(fact), Some(instance)) => steps.offer(
                            &[
                                "fact",
                                "edit",
                                fact,
                                "<value>",
                                "--by",
                                IDENTITY,
                                "--meaning",
                                "recorded-wrongly",
                            ],
                            Some(instance),
                        ),
                        _ => steps.offer(&["fact", "edit", "--help"], None),
                    }
                }
                _ => {
                    steps.offer(&["change", "recent"], None);
                    steps.offer(&["change", "list"], None);
                }
            }
            if let (true, Some(point)) = (answer["more"] == true, answer["point"].as_str()) {
                steps.offer(&["change", "recent", "--before", point], None);
            }
        }
        What::Derived { .. } | What::Thread { .. } if instance.is_none() => {
            let group = if matches!(what, What::Derived { .. }) {
                "derived"
            } else {
                "thread"
            };
            match called(&answer["instances"][0]) {
                Some(first) => steps.offer(&[group], Some(first)),
                None => view.put(
                    "note",
                    "name an instance with --instance, once one is set up with `dna instance set-up <name> --by <you>`",
                ),
            }
        }
        What::Derived { .. } => {
            steps.offer(&["derived", "list"], instance);
            if let Some(first) = answer["answers"][0]["id"].as_str() {
                steps.offer(&["derived", "check", first], instance);
            }
        }
        _ => {
            steps.offer(&["thread", "list"], instance);
            if let Some(first) = answer["answers"][0]["threads"][0]["id"].as_str() {
                steps.offer(&["thread", "post", first, "<text>", "--by", YOU], None);
            }
        }
    }
    view.steps = steps;
    out.view(view);
    Ok(())
}

/// `dna` alone: what the store holds.
fn home(client: &Client, store: &Path, out: &Out<'_>) -> Result<(), Stop> {
    let ask = |request: Value| client.ask(&request, Duration::ZERO);
    let about = ask(json!({ "do": "about" }))?;
    let instances = ask(json!({ "do": "instances" }))?;
    let recent_request = json!({ "do": "recent", "most": NEWEST });
    let recent = ask(recent_request.clone())?;
    if out.format == Format::Json {
        say(&pretty(
            &json!({ "store": about, "instances": instances, "changes": recent }),
        ));
        return Ok(());
    }
    let said = |id: &str| text_of(client, &recent_request, id);
    let how = How {
        full: out.full,
        request: &recent_request,
        said: &said,
    };
    let mut view = View::new(out.steps());
    view.put("dna", place()?.display().to_string());
    view.put(
        "about",
        "Remember anything as datums, connect them, and ask what holds.",
    );
    view.put("file", store.display().to_string());
    let mut told = View::new(out.steps());
    view::show("about", &about, &how, &mut told);
    view.put("last", told.value().0["last"].clone());
    view::show("instances", &instances, &how, &mut view);
    view::show("recent", &recent, &how, &mut view);
    let mut steps = out.steps();
    let first = &instances["instances"][0];
    match called(first) {
        Some(first) => steps.offer(&["thread", "list"], Some(first)),
        None => steps.offer(&["instance", "set-up", "<name>", "--by", YOU], None),
    }
    steps.offer(&["change", "recent"], None);
    if !about["runner"].is_null() {
        steps.offer(&["datum", "add", "<text>", "--by", IDENTITY], None);
    }
    steps.offer(&["--help"], None);
    view.steps = steps;
    out.view(view);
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
    let command = typed.what.as_ref().map(command_of).transpose()?.flatten();
    let view_of_dashboard = match &typed.what {
        Some(What::Open { view: Some(view), .. }) => match view.find('#') {
            Some(at) => &view[at..],
            None => return Err(Stop::NotUnderstood("the address of a view has a # in it".into())),
        },
        _ => "",
    };
    let store = store_of(typed)?;
    match &typed.what {
        Some(What::Serve { idle_minutes }) => {
            return Ok(serve(&store, Duration::from_secs(idle_minutes * 60))?);
        }
        Some(What::Mcp { by, instance }) => {
            agents::attend(
                Client::of(&store)?,
                agents::Agent {
                    by: by.clone(),
                    instance: instance.clone(),
                },
            );
            return Ok(());
        }
        Some(What::Change {
            what:
                Some(ChangeDo::List {
                    after,
                    follow: true,
                    instance,
                    ..
                }),
        }) => return Ok(follow(&Client::of(&store)?, after, instance.as_deref())?),
        _ => {}
    }
    let client = Client::of(&store)?;
    if let Some(command) = command {
        return answer(&client, out, command, matches!(typed.what, Some(What::Do { .. })));
    }
    match &typed.what {
        None => home(&client, &store, out),
        Some(What::Open { no_browser, .. }) => open(&client, out, view_of_dashboard, *no_browser),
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

/// Opens the dashboard, at a view when its address is given. Only the part after `#` names the view.
fn open(client: &Client, out: &Out<'_>, view: &str, no_browser: bool) -> Result<(), Stop> {
    let address = format!("{}{view}", client.address()?);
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
