//! Views and whose datums count in them. Only here does a name make a new person.

use super::{
    names::{is_identity, listed, Names},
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
    /// Include what this one recorded, not the datum itself: an identity, a handle, or a name for a new person. Without
    /// it, the view includes what the one who sets it up recorded
    #[arg(long)]
    include: Vec<String>,
}

#[derive(Args)]
pub struct Change {
    /// The view to change, by name or identity. DNA_VIEW does not stand in for it
    view: String,
    /// Include what this one recorded, not the datum itself: an identity, a handle, or a name for a new person. Give it
    /// again for each one. All are included, or none
    #[arg(long, required = true)]
    include: Vec<String>,
    /// Who makes the change, who must be included already
    #[arg(long, env = "DNA_BY")]
    by: String,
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
        let include = if self.include.is_empty() {
            std::slice::from_ref(&self.by)
        } else {
            &self.include
        };
        let by = held_or_new(&names, &self.by)?;
        let include = include
            .iter()
            .map(|one| held_or_new(&names, one))
            .collect::<Result<Vec<_>, _>>()?;
        let mut new: Vec<&String> = vec![];
        for who in include.iter().chain([&by]) {
            if !is_identity(who) && !new.contains(&who) {
                new.push(who);
            }
        }
        let request = json!({ "do": "new-view", "name": self.name, "by": by, "include": include });
        let answer = names.ask(&request)?;
        name_the_new(cli, &answer, &new)?;
        let mut steps = cli.out.steps();
        steps.offer(&["thread", "list"], Some(&self.name));
        cli.new_view(&answer, steps)?;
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
    let included = names.included()?;
    let by = answer["by"].as_str().unwrap_or_default().to_owned();
    let mut people = included.clone();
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
    // Said by one that the view includes, so that it counts in the view.
    let author = match included.contains(&by) {
        true => by,
        false => included.first().cloned().unwrap_or(by),
    };
    names.ask(&json!({ "do": "capture", "by": author, "datums": facts }))?;
    Ok(())
}

impl Change {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(Some(&self.view));
        let view = names.view_entry()?["id"].clone();
        let included = names.included()?;
        let by = names.person(&self.by)?;
        if !included.contains(&by) {
            let message = format!(
                "the view does not include {:?}, so {:?} cannot change it",
                self.by, self.by
            );
            let refused = json!({ "cause": "not-included", "message": message });
            return Err(Stop::offered(refused, Told::Views));
        }
        // Every one is read before anything is captured, so that all are included or none.
        let mut ones: Vec<Value> = vec![];
        let mut new: Vec<&String> = vec![];
        let mut datums = vec![];
        for text in &self.include {
            match to_include(&names, &included, text)? {
                Some(found) => {
                    let found = Value::from(found);
                    if !ones.contains(&found) {
                        ones.push(found);
                    }
                }
                // A name that is given twice is one new person.
                None if new.contains(&text) => {}
                None => {
                    new.push(text);
                    let key = format!("who{}", new.len());
                    let who = format!("#{key}");
                    datums.push(json!({ "key": key, "content": text }));
                    datums.push(json!({ "content": text, "connects": { "subject": who, "field": "name" } }));
                    ones.push(who.into());
                }
            }
        }
        // Two of one name could not be told apart by it later.
        let held: Vec<String> = ones
            .iter()
            .filter_map(|one| one.as_str().filter(|one| !one.starts_with('#')).map(Into::into))
            .collect();
        for name in new {
            let same = names.named_among(&held, name)?;
            if !same.is_empty() {
                let message = format!("{name:?} is also the name of {}, which is given too", listed(&same));
                return Err(Stop::offered(
                    json!({ "cause": "already-there", "message": message }),
                    Told::Views,
                ));
            }
        }
        for one in &ones {
            datums.push(json!({ "connects": { "view": view, "includes": one } }));
        }
        let answer = names.ask(&json!({ "do": "capture", "by": by, "datums": datums }))?;
        // A new one is told by the identity that the capture gave.
        for one in &mut ones {
            if let Some(key) = one.as_str().and_then(|one| one.strip_prefix('#')) {
                *one = answer["keys"][key].clone();
            }
        }
        let mut steps = cli.out.steps();
        steps.offer(&["view", "list"], None);
        let shown = cli.named(&names, &ones)?;
        cli.captured(&answer, &[("included", shown.into())], steps);
        Ok(())
    }
}

/// The datum that a text names, to include it in the view, or `None` when it is the name of a new person.
fn to_include(names: &Names<'_>, included: &[String], text: &str) -> Result<Option<String>, Stop> {
    let found = if is_identity(text) {
        names.ask(&json!({ "do": "get", "ids": [text] }))?;
        Some(text.to_owned())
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
        Some(found) => included.contains(found),
        None => !names.included_named(text)?.is_empty(),
    };
    if there {
        let message = format!("the view includes {text:?} already");
        let refused = json!({ "cause": "already-there", "message": message });
        return Err(Stop::offered(refused, Told::Views));
    }
    Ok(found)
}
