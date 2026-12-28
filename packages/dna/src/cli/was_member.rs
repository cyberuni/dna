//! Which datums were on a list and are so no longer (reach#R1313).

use super::{
    names::Names,
    run::{Cli, Stop},
    shown::who,
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

/// The moment of a date that a membership names, which is written as text or is a point.
fn moment(answer: &Value, membership: &Value, role: &str) -> Option<String> {
    let id = membership["connects"][role][0].as_str()?;
    answer["names"][id].as_str().map(Into::into)
}

fn has(membership: &Value, role: &str, id: &str) -> bool {
    let mut all = membership["connects"][role].as_array().into_iter().flatten();
    all.any(|one| one == id)
}

fn recorded_at(datum: &Value) -> Value {
    datum["recording"]["at"].clone()
}

/// A membership with its scope.
type Scoped = (Value, Value);

/// The memberships of the list that nobody removed and that did not run out, or every one with `ended_too`, for each scope.
/// `said` takes what their identities are called.
fn all(
    names: &Names<'_>,
    (set, asked): (&str, &Value),
    ended_too: bool,
    said: &mut Map<String, Value>,
) -> Result<Vec<Scoped>, Stop> {
    let mut found = vec![];
    let scopes = asked["scopes"].as_array().cloned();
    for scope in scopes.unwrap_or_else(|| vec![Value::Null]) {
        let mut asked = asked.clone();
        // Who put it there is looked at below, because somebody else can have ended it.
        if let Some(asked) = asked.as_object_mut() {
            asked.shift_remove("only");
            asked.insert("scopes".into(), json!([scope]));
        }
        let mut part = json!({ "most": super::run::LISTED });
        loop {
            let answer = names.ask(&json!({
                "do": "connecting", "connects": [{ "role": "set", "to": set }], "kind": "membership",
                "corrected_too": ended_too, "ended_too": ended_too, "part": part, "asked": asked,
            }))?;
            if let Some(names) = answer["names"].as_object() {
                said.extend(names.clone());
            }
            let of_scope = &answer["answers"][0];
            for one in of_scope["datums"].as_array().into_iter().flatten() {
                found.push((scope.clone(), one.clone()));
            }
            match of_scope["next"].as_str() {
                Some(next) => part["from"] = next.into(),
                None => break,
            }
        }
    }
    Ok(found)
}

/// The rows, the one that ended last first, with what their identities are called.
pub fn rows(cli: &Cli<'_>, names: &Names<'_>, set: &str, asked: &Value) -> Result<(Vec<Value>, Value), Stop> {
    let mut said = Map::new();
    let there = all(names, (set, asked), false, &mut said)?;
    let all = all(names, (set, asked), true, &mut said)?;
    let known = json!({ "names": said });
    let mut ended: HashMap<String, Value> = HashMap::new();
    let mut rows = vec![];
    for (scope, one) in &all {
        let by = &one["recording"]["by"];
        let is_asked = |only: &Vec<Value>| only.contains(by);
        if !asked["only"].as_array().is_none_or(is_asked) {
            continue;
        }
        let mut enders = vec![];
        for part in ["corrected_by", "removed_by"] {
            for id in one[part].as_array().into_iter().flatten().filter_map(Value::as_str) {
                if !ended.contains_key(id) {
                    let got = names.ask(&json!({ "do": "get", "ids": [id] }))?;
                    ended.insert(id.into(), got["datums"][0].clone());
                }
                enders.push(ended[id].clone());
            }
        }
        for member in one["connects"]["member"].as_array().into_iter().flatten() {
            let id = member.as_str().unwrap_or_default();
            // A new place on the same list is no end.
            if enders.iter().any(|by| has(by, "member", id) && has(by, "set", set)) {
                continue;
            }
            let first = enders.iter().min_by_key(|by| recorded_at(by).to_string());
            // An end that is still to come is none yet.
            let is_over = |_: &String| !there.iter().any(|(of, other)| of == scope && other["id"] == one["id"]);
            let own_end = moment(&known, one, "ends_at").filter(is_over);
            let (until, ended_by) = match (first, own_end) {
                (Some(by), _) => (recorded_at(by), by["recording"]["by"].clone()),
                (None, Some(end)) => (end.into(), Value::Null),
                (None, None) => continue,
            };
            let since = match moment(&known, one, "starts_at") {
                Some(start) => start.into(),
                None => since(&all, one, id),
            };
            let mut row = json!({ "datum": id, "since": since, "by": by, "until": until });
            if !ended_by.is_null() {
                row["ended_by"] = ended_by;
            }
            if !scope.is_null() {
                row["scope"] = scope.clone();
            }
            rows.push(row);
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row["until"].as_str().unwrap_or_default().to_owned()));
    let ids: Vec<&Value> = rows
        .iter()
        .flat_map(|row| [&row["datum"], &row["by"], &row["ended_by"]])
        .collect();
    let known = cli.people_of(names, ids.into_iter())?;
    Ok((rows, known))
}

/// When a datum came on the list: with this membership, or with the one whose place this one took.
fn since(all: &[Scoped], one: &Value, id: &str) -> Value {
    let mut one = one;
    for _ in 0..all.len() {
        let older = one["connects"]["replaces"][0].as_str();
        let older = older.and_then(|older| {
            all.iter()
                .find(|(_, other)| other["id"] == older && has(other, "member", id))
        });
        match older {
            Some((_, older)) => one = older,
            None => break,
        }
    }
    recorded_at(one)
}

/// The rows as a person reads them.
pub fn told(rows: &[Value], known: &Value) -> Vec<Map<String, Value>> {
    let all = rows.iter().map(|row| {
        let mut told = Map::new();
        for column in ["datum", "since", "by", "until", "ended_by"] {
            let is_id = ["datum", "by", "ended_by"].contains(&column);
            let cell = match &row[column] {
                Value::Null => "".into(),
                id if is_id => who(known, id),
                other => other.clone(),
            };
            told.insert(column.into(), cell);
        }
        if let Some(scope) = row.get("scope") {
            told.insert("scope".into(), scope.clone());
        }
        told
    });
    all.collect()
}
