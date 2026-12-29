//! Which datums were on a list and are so no longer (reach#R1313).

use super::{
    names::Names,
    run::{Cli, Stop},
    shown::who,
};
use crate::service::date_time;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};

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
/// `said` takes what the answers say of their identities: the names, and what removed those that are removed.
fn all(
    names: &Names<'_>,
    (set, asked): (&str, &Value),
    ended_too: bool,
    said: &mut Value,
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
            for part in ["names", "removed"] {
                if let (Some(said), Some(more)) = (said[part].as_object_mut(), answer[part].as_object()) {
                    said.extend(more.clone());
                }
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

/// What was on a list and is so no longer.
pub struct Before {
    pub rows: Vec<Value>,
    /// How many rows there are for what is not in the view.
    pub outside: usize,
    /// What the identities are called.
    pub known: Value,
}

impl Before {
    /// The one that ended last first.
    pub fn of(cli: &Cli<'_>, names: &Names<'_>, set: &str, asked: &Value) -> Result<Self, Stop> {
        let mut said = json!({ "names": {}, "removed": {} });
        // How something ended is the same in every view, so the whole store is asked, and the view only what it has.
        let mut everywhere = asked.clone();
        let is_in_view = everywhere["view"].is_string();
        if let Some(everywhere) = everywhere.as_object_mut() {
            everywhere.shift_remove("view");
            everywhere.insert("all".into(), true.into());
        }
        let mut rows = rows(names, set, &everywhere, &mut said)?;
        let every = rows.len();
        if is_in_view {
            let seen = all(names, (set, asked), true, &mut said)?;
            let is_seen = |row: &Value| {
                let member = row["datum"].as_str().unwrap_or_default();
                let mut of_it = seen.iter().filter(|(_, one)| one["id"] == row["membership"]);
                of_it.any(|(_, one)| has(one, "member", member))
            };
            rows.retain(is_seen);
        }
        for row in rows.iter_mut().filter_map(Value::as_object_mut) {
            row.shift_remove("membership");
        }
        let ids: Vec<&Value> = rows
            .iter()
            .flat_map(|row| [&row["datum"], &row["by"], &row["ended_by"]])
            .collect();
        let known = cli.people_of(names, ids.into_iter())?;
        Ok(Before {
            outside: every - rows.len(),
            rows,
            known,
        })
    }
}

/// Datums that were asked for one by one.
struct Known<'n, 'a> {
    names: &'n Names<'a>,
    all: HashMap<String, Value>,
}

impl Known<'_, '_> {
    /// What ended this datum: what took its place, took it back, or removed it. The record of an erasure removes too.
    fn enders(&mut self, of: &Value) -> Result<Vec<Value>, Stop> {
        let ids = ["corrected_by", "removed_by"].map(|part| of[part].as_array().into_iter().flatten());
        let ids: Vec<&str> = ids.into_iter().flatten().filter_map(Value::as_str).collect();
        let mut enders = vec![];
        for id in ids {
            enders.extend(self.first_after(of, id)?);
        }
        Ok(enders)
    }

    /// What took the place of this datum itself. An answer names what stands there now, which can be many places later:
    /// an item that went to another list and came back was away.
    fn first_after(&mut self, of: &Value, now: &str) -> Result<Vec<Value>, Stop> {
        let last = self.get(now)?;
        let id = of["id"].as_str().unwrap_or_default();
        let (mut found, mut seen, mut open) = (vec![], HashSet::new(), vec![last.clone()]);
        while let Some(one) = open.pop() {
            if has(&one, "replaces", id) {
                found.push(one);
                continue;
            }
            for older in one["connects"]["replaces"].as_array().into_iter().flatten() {
                let older = older.as_str().unwrap_or_default();
                if seen.insert(older.to_owned()) {
                    open.push(self.get(older)?);
                }
            }
        }
        Ok(if found.is_empty() { vec![last] } else { found })
    }

    /// What removed or erased a thing, which is on no list any more. Those that were merged are gone only when each is
    /// (store#K60), with the last of them.
    fn end_of(&mut self, id: &str) -> Result<Option<Value>, Stop> {
        let thing = self.get(id)?;
        let mut last: Option<Value> = None;
        let merged = thing["merged_with"].as_array().into_iter().flatten();
        for one in merged.filter_map(Value::as_str).chain([id]) {
            let removed_by = json!({ "removed_by": self.get(one)?["removed_by"] });
            let first = self
                .enders(&removed_by)?
                .into_iter()
                .min_by_key(|by| recorded_at(by).to_string());
            let Some(first) = first else { return Ok(None) };
            let is_later = |last: &Value| recorded_at(&first).as_str() > recorded_at(last).as_str();
            if last.as_ref().is_none_or(is_later) {
                last = Some(first);
            }
        }
        Ok(last)
    }

    fn get(&mut self, id: &str) -> Result<Value, Stop> {
        if let Some(known) = self.all.get(id) {
            return Ok(known.clone());
        }
        let got = self.names.ask(&json!({ "do": "get", "ids": [id], "only": "every" }))?;
        let got = got["datums"][0].clone();
        self.all.insert(id.into(), got.clone());
        Ok(got)
    }
}

/// The rows, each with its membership.
fn rows(names: &Names<'_>, set: &str, asked: &Value, said: &mut Value) -> Result<Vec<Value>, Stop> {
    let there = all(names, (set, asked), false, said)?;
    let all = all(names, (set, asked), true, said)?;
    let mut ended = Known {
        names,
        all: HashMap::new(),
    };
    let mut rows = vec![];
    for (scope, one) in &all {
        let by = &one["recording"]["by"];
        let is_asked = |only: &Vec<Value>| only.contains(by);
        if !asked["only"].as_array().is_none_or(is_asked) {
            continue;
        }
        let enders = ended.enders(one)?;
        for member in one["connects"]["member"].as_array().into_iter().flatten() {
            let id = member.as_str().unwrap_or_default();
            // A new place on the same list is no end.
            if enders.iter().any(|by| has(by, "member", id) && has(by, "set", set)) {
                continue;
            }
            let of_member = ended.end_of(id)?;
            let all_enders = enders.iter().chain(&of_member);
            let first = all_enders.min_by_key(|by| recorded_at(by).to_string());
            // An end that is still to come is none yet.
            let is_over = |_: &String| !there.iter().any(|(of, other)| of == scope && other["id"] == one["id"]);
            let own_end = moment(said, one, "ends_at").filter(is_over);
            let (until, ended_by) = match (first, own_end) {
                (Some(by), Some(end)) if Some(end.as_str()) < recorded_at(by).as_str() => (end.into(), Value::Null),
                (Some(by), _) => (recorded_at(by), by["recording"]["by"].clone()),
                (None, Some(end)) => (end.into(), Value::Null),
                (None, None) => continue,
            };
            let since = match moment(said, one, "starts_at") {
                Some(start) => start.into(),
                None => since(&all, one, id),
            };
            // What was gone before its place began was never on the list.
            let is_before = |until: &Value, since: &Value| {
                let at = |one: &Value| one.as_str().and_then(date_time);
                at(until).zip(at(since)).is_some_and(|(until, since)| until < since)
            };
            if is_before(&until, &since) {
                continue;
            }
            let mut row = json!({ "membership": one["id"], "datum": id, "since": since, "by": by, "until": until });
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
    Ok(rows)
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
