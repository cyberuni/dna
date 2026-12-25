//! Views and whose datums count in them. Only here does a name make a new person.

use super::{
    names::{is_identity, listed, Names},
    run::{Cli, Stop, Told},
};
use crate::service::caseless;
use clap::Args;
use serde_json::{json, Value};

#[derive(Args)]
pub struct New {
    pub name: String,
    /// Who sets it up: an identity, an alias, or a name for a new person
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// Include what this one recorded, not the datum itself: an identity, an alias, or a name for a new person. Without
    /// it, the view includes what the one who sets it up recorded
    #[arg(long)]
    include: Vec<String>,
}

#[derive(Args)]
pub struct Change {
    /// The view to change, by name or identity. DNA_VIEW does not stand in for it
    view: String,
    /// Include what this one recorded, not the datum itself: an identity, an alias, or a name. A name that nobody has makes a new person. Give it
    /// again for each one. All are included, or none
    #[arg(long, required = true)]
    include: Vec<String>,
    /// Who makes the change, who must be included already
    #[arg(long, env = "DNA_BY")]
    by: String,
}

/// An identity, an alias, or a name stands for who it names, also one that the view in use does not include. Any other
/// text stays, and names a new person. Who is acting is looked for first among those that the view includes.
fn held_or_new(names: &Names<'_>, text: &str, acting: bool) -> Result<String, Stop> {
    let reads = names.view_if_any().is_some() && !is_identity(text) && names.word(text)?.is_none();
    if reads && !text.trim().is_empty() {
        for any_case in [false, true] {
            // A word of DNA is given as it is held, and is then refused as that word.
            if any_case && names.word_in_any_case(text)?.is_some() {
                return Ok(caseless(text).into_owned());
            }
            if let Some(found) = names.one_of(text, text, any_case)? {
                return Ok(found);
            }
            if acting {
                let included = names.included_named(text, any_case)?;
                if let Some(one) = names.only_one(text, included)? {
                    return Ok(one);
                }
            }
            let named = names.having(text, any_case)?;
            if let Some(one) = names.only_one(text, named)? {
                return Ok(one);
            }
        }
    }
    Ok(text.into())
}

impl New {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        // An alias is read in the view of the environment, when the store has it.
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
        let mut by = held_or_new(&names, &self.by, true)?;
        // The same text as `--by` means the same one.
        let taken = by.clone();
        let mut include = include
            .iter()
            .map(|one| match *one == self.by {
                true => Ok(taken.clone()),
                false => held_or_new(&names, one, false),
            })
            .collect::<Result<Vec<_>, _>>()?;
        // New persons whose names differ only by case are one, with the name that `--by` gives, else the first of
        // `--include`.
        let mut first: Vec<String> = vec![];
        for who in [&mut by].into_iter().chain(&mut include) {
            if is_identity(who) {
                continue;
            }
            match first.iter().find(|one| caseless(one) == caseless(who)) {
                Some(one) => *who = one.clone(),
                None => first.push(who.clone()),
            }
        }
        let mut new: Vec<&String> = vec![];
        for who in include.iter().chain([&by]) {
            if !is_identity(who) && !new.contains(&who) {
                new.push(who);
            }
        }
        let request = json!({ "do": "new-view", "name": self.name, "by": by, "include": include });
        let mut answer = names.ask(&request)?;
        let given: Vec<&String> = include.iter().chain([&by]).filter(|who| is_identity(who)).collect();
        let made = name_the_new(cli, &answer, &new, &given)?;
        if !made.is_empty() {
            answer["new"] = made.into();
        }
        let mut steps = cli.out.steps();
        steps.offer(&["thread", "list"], Some(&self.name));
        cli.new_view(&answer, &names, steps)?;
        Ok(())
    }
}

/// A new view makes a new person with the name as its content. A person is found by name by the field `name`, so each new
/// one gets that fact too. Gives the identities of the new ones. Those that were given by identity are not new.
fn name_the_new(cli: &Cli<'_>, answer: &Value, new: &[&String], given: &[&String]) -> Result<Vec<Value>, Stop> {
    if new.is_empty() {
        return Ok(vec![]);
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
    let made: Vec<&Value> = got["datums"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|one| !given.iter().any(|id| one["id"] == id.as_str()))
        .filter(|one| new.iter().any(|name| one["content"] == name.as_str()))
        .collect();
    let facts: Vec<Value> = made
        .iter()
        .map(|one| json!({ "content": one["content"], "connects": { "subject": one["id"], "field": "name" } }))
        .collect();
    if facts.is_empty() {
        return Ok(vec![]);
    }
    // Said by one that the view includes, so that it counts in the view.
    let author = match included.contains(&by) {
        true => by,
        false => included.first().cloned().unwrap_or(by),
    };
    names.ask(&json!({ "do": "capture", "by": author, "datums": facts }))?;
    Ok(made.iter().map(|one| one["id"].clone()).collect())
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
                None if new.iter().any(|one| caseless(one) == caseless(text)) => {}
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
            let same = names.named_among(&held, name, true)?;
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
        let mut answer = names.ask(&json!({ "do": "capture", "by": by, "datums": datums }))?;
        // A new one is told by the identity that the capture gave.
        let mut made = vec![];
        for one in &mut ones {
            if let Some(key) = one.as_str().and_then(|one| one.strip_prefix('#')) {
                *one = answer["keys"][key].clone();
                made.push(one.clone());
            }
        }
        let mut steps = cli.out.steps();
        steps.offer(&["view", "list"], None);
        let mut lead = vec![("included", Value::from(cli.named(&names, &ones)?))];
        // What was in the store already, apart from what this command made.
        let there: Vec<Value> = ones.iter().filter(|one| !made.contains(one)).cloned().collect();
        if !there.is_empty() {
            lead.push(("there_before", cli.named(&names, &there)?.into()));
            answer["there_before"] = there.into();
        }
        if !made.is_empty() {
            lead.push(("new", cli.named(&names, &made)?.into()));
            answer["new"] = made.into();
        }
        cli.captured(&answer, &lead, steps);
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
        let mut found = None;
        for any_case in [false, true] {
            if any_case && names.word_in_any_case(text)?.is_some() {
                return Err(Names::not_a_person(text));
            }
            found = match names.one_of(text, text, any_case)? {
                Some(one) => Some(one),
                None => names.only_one(text, names.having(text, any_case)?)?,
            };
            if found.is_some() {
                break;
            }
        }
        found
    };
    if found.as_ref().is_some_and(|found| included.contains(found)) {
        let message = format!("the view includes {text:?} already");
        let refused = json!({ "cause": "already-there", "message": message });
        return Err(Stop::offered(refused, Told::Views));
    }
    Ok(found)
}
