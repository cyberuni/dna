//! The messages that wait for a person (K36): the question that the dashboard asks too.

use super::{
    run::{Cli, Stop, SHOWN},
    shown::{self, Shown},
    steps::TEXT,
};
use clap::Args;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

#[derive(Args)]
pub struct Inbox {
    /// Whose inbox
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

impl Inbox {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let person = names.who(&self.by)?;
        let asked = json!({ "view": view });
        // A wait ends when the one who is waited for answers, or it is dealt with. An answer by anyone else leaves it.
        let waits = names.ask(&json!({
            "do": "connecting",
            "connects": [{ "role": "value", "to": person }, { "role": "field", "to": "dna:awaits" }],
            "without": [
                { "role": "answers", "step": "subject", "author": "value" },
                { "role": "subject", "connects": [{ "role": "field", "to": "dna:dealt_with" }] },
            ],
            "asked": asked,
        }))?;
        let mut messages: Vec<String> = vec![];
        for wait in waits["answers"][0]["datums"].as_array().into_iter().flatten() {
            if let Some(message) = wait["connects"]["subject"][0].as_str() {
                if !messages.iter().any(|known| known == message) {
                    messages.push(message.into());
                }
            }
        }
        let shown = match cli.out.full || cli.out.is_json() {
            true => messages.len(),
            false => messages.len().min(SHOWN),
        };
        let mut rows = vec![];
        // Whether a set is a thread is looked at once, however many messages of it wait.
        let mut is_thread = HashMap::new();
        for message in &messages[..shown] {
            let got = names.ask(&json!({ "do": "get", "ids": [message], "view": view }))?;
            let datum = &got["datums"][0];
            let state = names.ask(&json!({ "do": "state", "thing": message, "field": "dna:text", "asked": asked }))?;
            let mut facts = state["state"][0]["facts"].as_array().cloned().unwrap_or_default();
            facts.retain(|fact| fact["content"].is_string());
            for fact in &mut facts {
                let by = &fact["recording"]["by"];
                fact["who"] = match cli.out.is_json() {
                    true => state["names"][by.as_str().unwrap_or_default()].clone(),
                    false => shown::name_of(&state, by),
                };
            }
            let full = cli.out.full || cli.out.is_json();
            let text = match facts.is_empty() {
                true if full => datum["content"].clone(),
                true => shown::cut(datum["content"].clone()),
                false => shown::said_together(&facts, &datum["recording"]["by"], full),
            };
            let mut marks = shown::marks(datum);
            if state["state"][0]["disagree"] == true && state["state"][0]["rule_set"] == true {
                marks.push("disagree".into());
            }
            marks.extend(facts.iter().flat_map(shown::marks));
            marks.sort();
            marks.dedup();
            rows.push(json!({
                "id": message,
                "threads": threads(cli, message, &asked, &mut is_thread)?,
                "by": datum["recording"]["by"],
                "text": text,
                "recorded_at": datum["recording"]["at"],
                "marks": marks,
            }));
        }
        let authors = rows.iter().map(|row| &row["by"]);
        let people = cli.people_of(&names, authors.chain([&person.clone().into()]))?;
        if cli.out.is_json() {
            let mut answer = json!({ "messages": rows, "names": people["names"] });
            if !people["removed"].is_null() {
                answer["removed"] = people["removed"].clone();
            }
            cli.out.json(&answer);
            return Ok(());
        }
        let items: Vec<Map<String, Value>> = rows
            .iter()
            .map(|row| {
                let mut item = row.as_object().cloned().unwrap_or_default();
                if cli.out.full {
                    return item;
                }
                let joined = |name: &str| {
                    let all = row[name].as_array().into_iter().flatten().filter_map(Value::as_str);
                    all.collect::<Vec<_>>()
                };
                item.insert("threads".into(), joined("threads").join(" ").into());
                item.insert("by".into(), shown::who(&people, &row["by"]));
                item.insert("marks".into(), joined("marks").join("; ").into());
                item
            })
            .collect();
        let name = people["names"][&person]
            .as_str()
            .map_or_else(|| self.by.clone(), Into::into);
        let mut listing = Shown::new(cli.out.steps());
        listing.list(
            "messages",
            shown::filled(items, &["marks"]),
            &format!("0 messages wait for {name}"),
        );
        if messages.len() > shown {
            listing.put("more", true);
            listing.steps.again_full(Some(&view));
        }
        if let Some(first) = rows.first() {
            let message = first["id"].as_str().unwrap_or_default();
            match first["threads"][0].as_str() {
                Some(thread) => {
                    listing.steps.offer(&["set", "show", thread], Some(&view));
                    listing
                        .steps
                        .offer(&["do", &answered(&person, message, thread, &view).to_string()], None);
                }
                None => listing.steps.offer(&["datum", "show", message], Some(&view)),
            }
        }
        cli.out.shown(listing);
        Ok(())
    }
}

/// The request that answers a message in its thread. No command says what a datum answers (reach#R894).
fn answered(by: &str, message: &str, thread: &str, view: &str) -> Value {
    json!({ "do": "post", "by": by, "thread": thread, "answers": message, "text": TEXT, "view": view })
}

/// The threads that a message is in: the sets of its memberships that hold a message with a text.
fn threads(
    cli: &Cli<'_>,
    message: &str,
    asked: &Value,
    is_thread: &mut HashMap<String, bool>,
) -> Result<Vec<String>, Stop> {
    let names = cli.names(None);
    let places = names.ask(&json!({
        "do": "connecting", "connects": [{ "role": "member", "to": message }], "asked": asked,
    }))?;
    let mut sets: Vec<String> = vec![];
    for place in places["answers"][0]["datums"].as_array().into_iter().flatten() {
        let Some(set) = place["connects"]["set"][0].as_str() else {
            continue;
        };
        if sets.iter().any(|known| known == set) {
            continue;
        }
        let holds_text = match is_thread.get(set) {
            Some(known) => *known,
            None => {
                let members = names.ask(&json!({
                    "do": "members", "set": set, "fields": ["dna:text"], "part": { "from": "last", "most": 100 },
                    "asked": asked,
                }))?;
                let all = members["sets"][0]["members"].as_array().into_iter().flatten();
                let mut texts = all.flat_map(|member| member["state"].as_array().into_iter().flatten());
                let held = texts.any(|state| state["facts"].as_array().is_some_and(|facts| !facts.is_empty()));
                is_thread.insert(set.to_owned(), held);
                held
            }
        };
        if holds_text {
            sets.push(set.into());
        }
    }
    Ok(sets)
}
