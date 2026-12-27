//! DNA for agents, over the Model Context Protocol on standard input and output.
//!
//! It speaks the protocol of 2026-07-28, where every request stands alone, and the ones before it, which open with
//! `initialize`. It holds no rules: each tool is one request to the service.

mod tools;

use crate::service::{for_a_reader, renamed, version, Client};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{BufRead, Write},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

const MODERN: &str = "2026-07-28";
const LEGACY: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
/// The rules of use that the command line instructions give too (D126), and then how to follow them with the tools.
const GUIDE: &str = concat!(include_str!("rules.md"), "\n", include_str!("guide.md"));
/// How long a client may keep the list of tools, in milliseconds. It changes only with the program.
const KEEP: u32 = 3_600_000;

/// Who uses this endpoint.
pub struct Agent {
    /// When it is given, everything captured here is recorded as said by this one, whatever a call claims.
    pub by: Option<String>,
    pub view: Option<String>,
}

type Fault = (i32, String, Value);

/// How long the endpoint finishes calls after its agent is gone. A call that only waits is left at once.
const FINISH: Duration = Duration::from_secs(4);

struct Desk {
    client: Client,
    agent: Agent,
    /// Calls that run now, those that only wait for a change left out.
    busy: Mutex<usize>,
    done: Condvar,
    /// Calls that were not answered yet, and whether the agent cancelled them.
    open: Mutex<HashMap<String, bool>>,
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Answers requests until standard input closes.
pub fn attend(client: Client, agent: Agent) {
    let desk = Arc::new(Desk {
        client,
        agent,
        busy: Mutex::default(),
        done: Condvar::new(),
        open: Mutex::default(),
    });
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            say(&json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "this is not JSON" } }));
            continue;
        };
        let messages = match &message {
            Value::Array(batch) => batch.as_slice(),
            one => std::slice::from_ref(one),
        };
        for message in messages {
            desk.note(message);
        }
        // A call may wait for a change, and must not hold up the others.
        let waits = messages.iter().any(only_waits);
        if !waits {
            *held(&desk.busy) += 1;
        }
        let desk = desk.clone();
        thread::spawn(move || {
            match &message {
                Value::Array(batch) => {
                    let answers: Vec<Value> = batch.iter().filter_map(|message| desk.answer(message)).collect();
                    if !answers.is_empty() {
                        say(&answers.into());
                    }
                }
                one => {
                    desk.answer(one).iter().for_each(say);
                }
            }
            if !waits {
                *held(&desk.busy) -= 1;
                desk.done.notify_all();
            }
        });
    }
    let busy = held(&desk.busy);
    drop(desk.done.wait_timeout_while(busy, FINISH, |busy| *busy > 0));
}

fn only_waits(message: &Value) -> bool {
    message["params"]["arguments"].get("wait_seconds").is_some()
}

fn id_of(message: &Value) -> Option<&Value> {
    message.get("id").filter(|id| !id.is_null())
}

impl Desk {
    /// Notes in the order they came what is asked, and what is cancelled.
    fn note(&self, message: &Value) {
        let mut open = held(&self.open);
        if let Some(id) = id_of(message) {
            open.insert(id.to_string(), false);
        } else if message["method"] == "notifications/cancelled" {
            if let Some(cancelled) = open.get_mut(&message["params"]["requestId"].to_string()) {
                *cancelled = true;
            }
        }
    }

    /// The answer to a request. A notification has none, and neither has a call that was cancelled.
    fn answer(&self, message: &Value) -> Option<Value> {
        let id = id_of(message)?;
        let told = match answer(&self.client, &self.agent, message) {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err((code, message, data)) => {
                json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message, "data": data } })
            }
        };
        let cancelled = held(&self.open).remove(&id.to_string());
        (cancelled != Some(true)).then_some(told)
    }
}

fn say(message: &Value) {
    let mut out = std::io::stdout().lock();
    // A client that is gone hears nothing. Its input closes too, which ends the loop.
    let _ = writeln!(out, "{message}").and_then(|()| out.flush());
}

fn answer(client: &Client, agent: &Agent, message: &Value) -> Result<Value, Fault> {
    let params = &message["params"];
    if let Some(version) = params["_meta"].get(VERSION_KEY) {
        if version != MODERN && !LEGACY.iter().any(|known| version == known) {
            let supported: Vec<_> = std::iter::once(&MODERN).chain(LEGACY).collect();
            let data = json!({ "supported": supported, "requested": version });
            return Err((-32022, "Unsupported protocol version".into(), data));
        }
    }
    let server = json!({ "name": "dna", "version": version() });
    let mut result = match message["method"].as_str().unwrap_or_default() {
        "server/discover" => json!({
            "supportedVersions": [MODERN],
            "capabilities": { "tools": {} },
            "instructions": guide(agent),
            "ttlMs": KEEP,
            "cacheScope": "private",
        }),
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or_default();
            let version = if LEGACY.contains(&asked) { asked } else { LEGACY[0] };
            return Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": server,
                "instructions": guide(agent),
            }));
        }
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools::all(), "ttlMs": KEEP, "cacheScope": "private" }),
        "tools/call" => call(client, agent, params)?,
        method => return Err((-32601, format!("Unknown method: {method}"), Value::Null)),
    };
    result["resultType"] = "complete".into();
    result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": server });
    Ok(result)
}

fn guide(agent: &Agent) -> String {
    let mut guide = GUIDE.to_owned();
    if let Some(by) = &agent.by {
        guide += &format!("\nYou are {by} here. What you capture is recorded as said by you.\n");
    }
    if let Some(view) = &agent.view {
        guide += &format!("\nThe view in use is {view:?}, unless you name another.\n");
    }
    guide
}

fn call(client: &Client, agent: &Agent, params: &Value) -> Result<Value, Fault> {
    let name = params["name"].as_str().unwrap_or_default();
    let unknown = || {
        let now = renamed::tool(name).map_or_else(String::new, |new| format!(". It is now {new}"));
        (-32602, format!("Unknown tool: {name}{now}"), Value::Null)
    };
    let action = tools::action(name).ok_or_else(unknown)?;
    let mut request = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    if let Err(message) = tools::check(name, &request) {
        return Ok(result(&json!({ "cause": "not-understood", "message": message }), true));
    }
    let seconds = request
        .as_object_mut()
        .and_then(|request| request.remove("wait_seconds"));
    let wait = Duration::from_secs(seconds.and_then(|seconds| seconds.as_u64()).unwrap_or(0));
    request["do"] = action.into();
    if let Some(by) = agent.by.as_ref().filter(|_| tools::has_author(action)) {
        request["by"] = by.as_str().into();
    }
    let mut filled_in = false;
    if let Some(view) = &agent.view {
        // Somebody can name the new view when they start the agent, before it is there.
        let is_new = action == "new-view" && request["name"] == view.as_str();
        let place = match tools::place_of_view(action) {
            tools::Place::Settings => &mut request["asked"]["view"],
            tools::Place::Request => &mut request["view"],
            tools::Place::None => &mut Value::Null,
        };
        if place.is_null() && !is_new {
            *place = view.as_str().into();
            filled_in = true;
        }
    }
    if let (Some(view), Some(questions)) = (&agent.view, request.get_mut("unless").and_then(Value::as_array_mut)) {
        for question in questions.iter_mut().filter(|question| question.is_object()) {
            let asked = &mut question["asked"];
            if (asked.is_null() || asked.is_object()) && asked["view"].is_null() {
                asked["view"] = view.as_str().into();
            }
        }
    }
    let mut told = client.ask(&request, wait);
    // The first view of a store is made, and things are captured before it, by an agent that was told its name already.
    if filled_in && tools::needs_no_view(action) && told.as_ref().is_err_and(|refusal| refusal["cause"] == "not-a-view")
    {
        let views = client.ask(&json!({ "do": "views", "most": 1 }), Duration::ZERO);
        if views.is_ok_and(|views| views["count"] == 0) {
            request["view"] = Value::Null;
            told = client.ask(&request, wait);
        }
    }
    Ok(match told {
        Ok(told) => result(&for_a_reader(told), false),
        Err(refusal) => result(&refusal, true),
    })
}

fn result(told: &Value, refused: bool) -> Value {
    let text = json!([{ "type": "text", "text": told.to_string() }]);
    json!({ "content": text, "structuredContent": told, "isError": refused })
}
