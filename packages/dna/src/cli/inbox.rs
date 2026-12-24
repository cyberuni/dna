//! The messages that wait for a person (K36): the question that the dashboard asks too.

use super::{
    run::{Cli, Stop, SHOWN},
    view::{self, View},
};
use clap::Args;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

#[derive(Args)]
pub struct Inbox {
    /// Whose inbox
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The instance in use, by name or identity
    #[arg(long, short, env = "DNA_INSTANCE")]
    pub instance: Option<String>,
}

impl Inbox {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.instance.as_deref());
        let instance = names.instance()?.to_owned();
        let person = names.person(&self.by)?;
        let mut voices = names.voices()?;
        if !voices.contains(&person) {
            voices.push(person.clone());
        }
        let asked = json!({ "instance": instance, "voices": voices });
        // A wait ends when the one who is waited for answers, or it is dealt with. An answer by anyone else leaves it.
        let waits = names.ask(&json!({
            "do": "connecting",
            "connects": [{ "role": "value", "to": person }, { "role": "field", "to": "awaits" }],
            "without": [
                { "role": "answers", "step": "subject", "author": "value" },
                { "role": "subject", "connects": [{ "role": "field", "to": "dealt with" }] },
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
            let got = names.ask(&json!({ "do": "get", "ids": [message], "instance": instance }))?;
            let datum = &got["datums"][0];
            let state = names.ask(&json!({ "do": "state", "thing": message, "field": "text", "asked": asked }))?;
            let facts = state["state"][0]["facts"].as_array().cloned().unwrap_or_default();
            let mut texts: Vec<String> = facts
                .iter()
                .filter_map(|fact| fact["content"].as_str().map(Into::into))
                .collect();
            texts.dedup();
            let text = match texts.is_empty() {
                true => datum["content"].clone(),
                false => texts.join(" / ").into(),
            };
            let mut marks = view::marks(datum);
            if state["state"][0]["disagree"] == true {
                marks.push("disagree".into());
            }
            marks.extend(facts.iter().flat_map(view::marks));
            marks.sort();
            marks.dedup();
            rows.push(json!({
                "id": message,
                "threads": threads(cli, message, &asked, &mut is_thread)?,
                "by": datum["recording"]["by"],
                "text": text,
                "at": datum["recording"]["at"],
                "marks": marks,
            }));
        }
        let authors = rows.iter().map(|row| &row["by"]);
        let people = cli.people_of(&names, authors.chain([&person.clone().into()]))?;
        if cli.out.is_json() {
            cli.out.json(&json!({ "messages": rows, "names": people["names"] }));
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
                item.insert("by".into(), view::who(&people, &row["by"]));
                item.insert("text".into(), view::cut(row["text"].clone()));
                item.insert("marks".into(), joined("marks").join("; ").into());
                item
            })
            .collect();
        let name = people["names"][&person]
            .as_str()
            .map_or_else(|| self.by.clone(), Into::into);
        let mut view = View::new(cli.out.steps());
        view.list(
            "messages",
            view::filled(items, &["marks"]),
            &format!("0 messages wait for {name}"),
        );
        if messages.len() > shown {
            view.put("more", true);
            view.steps.again_full();
        }
        if let Some(first) = rows.first() {
            let message = first["id"].as_str().unwrap_or_default();
            match first["threads"][0].as_str() {
                Some(thread) => {
                    view.steps.offer(
                        &[
                            "thread",
                            "post",
                            thread,
                            "<text>",
                            "--by",
                            &self.by,
                            "--answers",
                            message,
                        ],
                        Some(&instance),
                    );
                    view.steps.offer(&["thread", "read", thread], Some(&instance));
                }
                None => view.steps.offer(&["datum", "get", message], Some(&instance)),
            }
        }
        cli.out.view(view);
        Ok(())
    }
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
                    "do": "members", "set": set, "fields": ["text"], "part": { "from": "last", "most": 100 },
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
