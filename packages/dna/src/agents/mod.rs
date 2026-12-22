//! DNA for agents, over the Model Context Protocol on standard input and output.
//!
//! It speaks the protocol of 2026-07-28, where every request stands alone, and the ones before it, which open with
//! `initialize`. It holds no rules: each tool is one request to the service.

mod tools;

use crate::service::Client;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    io::{BufRead, Write},
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};

const MODERN: &str = "2026-07-28";
const LEGACY: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const GUIDE: &str = include_str!("guide.md");
/// How long a client may keep the list of tools, in milliseconds. It changes only with the program.
const KEEP: u32 = 3_600_000;

/// Who uses this endpoint.
pub struct Agent {
    /// When it is given, everything captured here is recorded as said by this one, whatever a call claims.
    pub by: Option<String>,
    pub instance: Option<String>,
}

type Fault = (i32, String, Value);

/// Answers requests until standard input closes.
pub fn attend(client: &Client, agent: &Agent) {
    let cancelled: Mutex<HashSet<String>> = Mutex::default();
    thread::scope(|scope| {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                say(
                    &json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": "this is not JSON" } }),
                );
                continue;
            };
            let Some(id) = message.get("id").filter(|id| !id.is_null()).cloned() else {
                if message["method"] == "notifications/cancelled" {
                    let id = message["params"]["requestId"].to_string();
                    cancelled.lock().unwrap_or_else(PoisonError::into_inner).insert(id);
                }
                continue;
            };
            let cancelled = &cancelled;
            // A call may wait for a change, and must not hold up the others.
            scope.spawn(move || {
                let told = match answer(client, agent, &message) {
                    Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
                    Err((code, message, data)) => {
                        json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message, "data": data } })
                    }
                };
                if !cancelled.lock().unwrap_or_else(PoisonError::into_inner).remove(&id.to_string()) {
                    say(&told);
                }
            });
        }
    });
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
    let server = json!({ "name": "dna", "version": env!("CARGO_PKG_VERSION") });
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
    if let Some(instance) = &agent.instance {
        guide += &format!("\nThe instance in use is {instance:?}, unless you name another.\n");
    }
    guide
}

fn call(client: &Client, agent: &Agent, params: &Value) -> Result<Value, Fault> {
    let name = params["name"].as_str().unwrap_or_default();
    let unknown = || (-32602, format!("Unknown tool: {name}"), Value::Null);
    let action = tools::action(name).ok_or_else(unknown)?;
    let mut request = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
    if !request.is_object() {
        return Err((-32602, "arguments must be an object".into(), Value::Null));
    }
    let seconds = request
        .as_object_mut()
        .and_then(|request| request.remove("wait_seconds"));
    let wait = Duration::from_secs(seconds.and_then(|seconds| seconds.as_u64()).unwrap_or(0));
    request["do"] = action.into();
    if let Some(by) = agent.by.as_ref().filter(|_| tools::has_author(action)) {
        request["by"] = by.as_str().into();
    }
    if let Some(instance) = &agent.instance {
        let place = match tools::place_of_instance(action) {
            tools::Place::Settings => &mut request["asked"]["instance"],
            tools::Place::Request => &mut request["instance"],
            tools::Place::None => &mut Value::Null,
        };
        if place.is_null() {
            *place = instance.as_str().into();
        }
    }
    let (told, refused) = match client.ask(&request, wait) {
        Ok(told) => (told, false),
        Err(refusal) => (refusal, true),
    };
    let text = json!([{ "type": "text", "text": told.to_string() }]);
    Ok(json!({ "content": text, "structuredContent": told, "isError": refused }))
}
