//! Views and whose datums count in them. Only here does a name make a new person.

use super::{
    names::{is_identity, Names},
    run::{Cli, Stop, Told},
};
use clap::Args;
use serde_json::{json, Value};

#[derive(Args)]
pub struct New {
    pub name: String,
    /// Who sets it up: an identity, a handle, or a name for a new person
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// Whose datums count. Without it, only the one who sets it up
    #[arg(long = "viewpoint")]
    viewpoints: Vec<String>,
}

#[derive(Args)]
pub struct AddViewpoint {
    /// An identity or a handle of a person, or a name for a new one
    who: String,
    /// Who adds the viewpoint, who must be a viewpoint already
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

/// An identity or a handle stands for who it names. Any other text stays, and names a new person.
fn held_or_new(names: &Names<'_>, text: &str) -> Result<String, Stop> {
    let reads = names.view_if_any().is_some() && !is_identity(text) && names.word(text)?.is_none();
    if reads && !text.trim().is_empty() {
        let found = names.handle(text)?;
        if found.len() > 1 {
            return names.person(text);
        }
        if let Some(found) = found.into_iter().next() {
            return Ok(found);
        }
    }
    Ok(text.into())
}

impl New {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        // A handle is read in the view of the environment, when the store has it.
        let looking = cli.names(None);
        let used = std::env::var("DNA_VIEW").ok();
        let used = used.filter(|used| {
            let names = cli.names(Some(used));
            names.view_entry().is_ok()
        });
        let names = match &used {
            Some(used) => cli.names(Some(used)),
            None => looking,
        };
        let viewpoints = if self.viewpoints.is_empty() {
            std::slice::from_ref(&self.by)
        } else {
            &self.viewpoints
        };
        let by = held_or_new(&names, &self.by)?;
        let viewpoints = viewpoints
            .iter()
            .map(|viewpoint| held_or_new(&names, viewpoint))
            .collect::<Result<Vec<_>, _>>()?;
        let mut new: Vec<&String> = vec![];
        for who in viewpoints.iter().chain([&by]) {
            if !is_identity(who) && !new.contains(&who) {
                new.push(who);
            }
        }
        let request = json!({ "do": "new-view", "name": self.name, "by": by, "viewpoints": viewpoints });
        let answer = names.ask(&request)?;
        name_the_new(cli, &answer, &new)?;
        let mut steps = cli.out.steps();
        steps.offer(&["thread", "list"], Some(&self.name));
        cli.told(&answer, steps);
        Ok(())
    }
}

/// A new view makes a new person with the name as its content. A person is found by name by the field `name`, so each new
/// one gets that fact too.
fn name_the_new(cli: &Cli<'_>, answer: &Value, new: &[&String]) -> Result<(), Stop> {
    if new.is_empty() {
        return Ok(());
    }
    let view = answer["view"].as_str().unwrap_or_default();
    let names = cli.names(Some(view));
    let viewpoints = names.viewpoints()?;
    let by = answer["by"].as_str().unwrap_or_default().to_owned();
    let mut people = viewpoints.clone();
    if !people.contains(&by) {
        people.push(by.clone());
    }
    let got = names.ask(&json!({ "do": "get", "ids": people }))?;
    let facts: Vec<Value> = got["datums"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|one| new.iter().any(|name| one["content"] == name.as_str()))
        .map(|one| json!({ "content": one["content"], "connects": { "subject": one["id"], "field": "name" } }))
        .collect();
    if facts.is_empty() {
        return Ok(());
    }
    // Said by a viewpoint, so that it counts in the view.
    let author = match viewpoints.contains(&by) {
        true => by,
        false => viewpoints.first().cloned().unwrap_or(by),
    };
    names.ask(&json!({ "do": "capture", "by": author, "datums": facts }))?;
    Ok(())
}

impl AddViewpoint {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view_entry()?["id"].clone();
        let viewpoints = names.viewpoints()?;
        let by = names.person(&self.by)?;
        if !viewpoints.contains(&by) {
            let message = format!("{:?} is no viewpoint of the view, so adds none", self.by);
            let refused = json!({ "cause": "not-a-viewpoint", "message": message });
            return Err(Stop::offered(refused, Told::Views));
        }
        let text = &self.who;
        let found = if is_identity(text) {
            names.ask(&json!({ "do": "get", "ids": [text] }))?;
            Some(text.clone())
        } else if names.word(text)?.is_some() {
            return Err(Names::not_a_person(text));
        } else if text.trim().is_empty() {
            return Err(Stop::refused("not-a-name", "an empty text is no name"));
        } else {
            let mut handled = names.handle(text)?;
            if handled.len() > 1 {
                names.person(text)?;
            }
            handled.pop()
        };
        let there = match &found {
            Some(found) => viewpoints.contains(found),
            None => !names.viewpoints_named(text)?.is_empty(),
        };
        if there {
            let message = format!("{text:?} is a viewpoint of the view already");
            let refused = json!({ "cause": "already-there", "message": message });
            return Err(Stop::offered(refused, Told::Views));
        }
        let viewpoint = found.clone().unwrap_or_else(|| "#who".into());
        let mut datums = vec![];
        if found.is_none() {
            datums.push(json!({ "key": "who", "content": text }));
            datums.push(json!({ "content": text, "connects": { "subject": "#who", "field": "name" } }));
        }
        datums.push(json!({ "connects": { "view": view, "viewpoint": viewpoint } }));
        let answer = names.ask(&json!({ "do": "capture", "by": by, "datums": datums }))?;
        let viewpoint = found.map_or_else(|| answer["keys"]["who"].clone(), Value::from);
        let mut steps = cli.out.steps();
        steps.offer(&["view", "list"], None);
        cli.captured(&answer, &[("viewpoint", viewpoint)], steps);
        Ok(())
    }
}
