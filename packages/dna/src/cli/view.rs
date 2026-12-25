//! What an answer shows as TOON and as text: the few parts of each item, or all of them with `--full`.

use super::steps::{called, Steps, IDENTITY, NAME, TEXT, YOU};
use crate::service::has_word;
use serde_json::{json, Map, Value};

/// The most of a content that is shown without `--full`.
const LONGEST: usize = 500;

/// How an answer is to be shown.
pub struct How<'a> {
    /// Every part of each item, and no text cut.
    pub full: bool,
    /// The request that was answered.
    pub request: &'a Value,
    /// Gives the facts in the field `text` of a datum, for a datum that has no content.
    pub said: &'a dyn Fn(&str) -> Vec<Value>,
    /// How the command named a datum, to name it the same way in the next one.
    pub typed: &'a dyn Fn(&str) -> String,
    /// The members are read as a thread.
    pub thread: bool,
}

/// What is shown, and what may be typed next.
pub struct View<'s> {
    shown: Map<String, Value>,
    pub steps: Steps<'s>,
}

impl<'s> View<'s> {
    pub fn new(steps: Steps<'s>) -> Self {
        View {
            shown: Map::new(),
            steps,
        }
    }

    pub fn put(&mut self, name: &str, value: impl Into<Value>) {
        self.shown.insert(name.into(), value.into());
    }

    /// A list, or words that say that it has nothing.
    pub fn list(&mut self, name: &str, items: Vec<Value>, none: &str) {
        match items.is_empty() {
            true => self.put(name, none),
            false => self.put(name, items),
        }
    }

    pub fn value(self) -> (Value, Steps<'s>) {
        (self.shown.into(), self.steps)
    }
}

/// Fills the view of the answer of an action.
pub fn show(action: &str, answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    match action {
        "about" => about(answer, view),
        "instances" => instances(answer, how, view),
        "threads" => threads(answer, how, view),
        "members" => members(answer, how, view),
        "connecting" => connecting(answer, how, view),
        "handle" => handle(answer, how, view),
        "words" => words(answer, how, view),
        "state" => state(answer, how, view),
        "get" => get(answer, how, view),
        "derived" | "fresh" => derived(action, answer, how, view),
        "changes" | "recent" => changes(action, answer, how, view),
        "check" => whole(answer, &[("problems", "0 problems")], view),
        "set-up" => {
            whole(answer, &[], view);
            let name = text(&how.request["name"]);
            view.steps.offer(&["thread", "list"], Some(&name));
        }
        "capture" => {
            whole(answer, &[("ids", "0 datums captured")], view);
            if answer["keys"].as_object().is_some_and(Map::is_empty) {
                view.put("keys", "0 keys");
            }
            if let Some(first) = answer["ids"][0].as_str() {
                view.steps.offer(&["datum", "get", first], None);
            }
        }
        "post" => {
            whole(answer, &[], view);
            // The members of a thread are asked in an instance, which a post does not name.
            view.steps.offer(&["datum", "get", &text(&answer["message"])], None);
        }
        "edit" => {
            whole(answer, &[], view);
            view.steps.offer(&["datum", "get", &text(&answer["fact"])], None);
        }
        "erase" => {
            whole(
                answer,
                &[
                    ("erased", "0 datums erased"),
                    ("already_erased", "0 datums erased before"),
                    ("already_dropped", "0 datums dropped before"),
                    ("left", "0 datums still hold content"),
                    ("copies", "0 copies may still hold the content"),
                ],
                view,
            );
            if let Some(first) = answer["erased"][0].as_str() {
                view.steps.offer(&["datum", "get", first], None);
            }
        }
        "drop" => whole(answer, &[("dropped", "0 datums dropped")], view),
        "copy" => {
            whole(answer, &[], view);
            let copy = text(&answer["copy"]);
            view.steps.offer_in(&copy, &["change", "recent"]);
        }
        _ => whole(answer, &[], view),
    }
    if how.full {
        if let Some(names) = answer
            .get("names")
            .filter(|names| names.as_object().is_some_and(|names| !names.is_empty()))
        {
            view.put("names", names.clone());
        }
    }
}

/// Everything that was answered, with words for each list that has nothing.
fn whole(answer: &Value, lists: &[(&str, &str)], view: &mut View<'_>) {
    let Some(all) = answer.as_object() else {
        view.put("answer", answer.clone());
        return;
    };
    for (name, value) in all.iter().filter(|(name, _)| *name != "names") {
        let none = lists.iter().find(|(list, _)| list == name);
        match (value.as_array(), none) {
            (Some(items), Some((_, none))) if items.is_empty() => view.put(name, *none),
            _ => view.put(name, value.clone()),
        }
    }
}

fn each<'v>(value: &'v Value, part: &str) -> impl Iterator<Item = &'v Value> {
    value[part].as_array().into_iter().flatten()
}

/// A text as it is, and anything else as JSON writes it.
fn text(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), Into::into)
}

pub(super) fn cut(value: Value) -> Value {
    match value.as_str() {
        Some(said) if said.chars().count() > LONGEST => {
            let first: String = said.chars().take(LONGEST).collect();
            let all = said.chars().count();
            format!("{first}… ({all} characters, --full shows all)").into()
        }
        _ => value,
    }
}

/// Several contents as one: one alone keeps its kind, so the number 12 and the text "12" stay apart.
pub(super) fn together(mut all: Vec<Value>) -> Value {
    all.dedup();
    match all.len() {
        0 => Value::Null,
        1 => all.remove(0),
        _ => all.iter().map(text).collect::<Vec<_>>().join(" / ").into(),
    }
}

/// What a datum says: its content, or, when it has none, what its field `text` holds. With it come the marks of the
/// datum, and of the facts that say it.
fn says(datum: &Value, how: &How<'_>) -> (Value, Vec<String>) {
    let mut all = marks(datum);
    let own = datum["content"].clone();
    if !own.is_null() {
        return (cut(own), all);
    }
    let facts = datum["id"].as_str().map(how.said).unwrap_or_default();
    all.extend(facts.iter().flat_map(marks));
    all.sort();
    all.dedup();
    let held = facts.into_iter().map(|fact| fact["content"].clone()).collect();
    (cut(together(held)), all)
}

/// A datum by its name and its identity, because only the identity can be typed back.
pub(super) fn who(answer: &Value, id: &Value) -> Value {
    match id.as_str() {
        Some(id) => match answer["names"][id].as_str() {
            Some(name) if name != id => format!("{name} ({id})").into(),
            _ => id.into(),
        },
        None => Value::Null,
    }
}

fn joined<'v>(all: impl Iterator<Item = &'v Value>) -> String {
    all.map(text).collect::<Vec<_>>().join(" ")
}

/// Each role with what it connects, on one line.
fn connections(datum: &Value) -> String {
    let all = datum["connects"].as_object().into_iter().flatten();
    let each = all.flat_map(|(role, to)| to.as_array().into_iter().flatten().map(move |to| (role, to)));
    each.map(|(role, to)| format!("{role}={}", text(to)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// What says that something is not to be taken as whole, or as it looks. It is shown whenever it is there.
pub(super) fn marks(item: &Value) -> Vec<String> {
    let mut all = vec![];
    for (part, mark) in [
        ("disagree", "disagree"),
        ("in_doubt", "in-doubt"),
        ("rule_unusable", "rule-unusable"),
        ("history_dropped", "history-dropped"),
        ("corrected", "corrected"),
    ] {
        if item[part] == true {
            all.push(mark.to_owned());
        }
    }
    if let Some(gone) = item["gone"].as_str() {
        all.push(gone.to_owned());
    }
    if item["erasure"] == "pending" {
        all.push("erasure-pending".to_owned());
    }
    let unplaced = joined(each(item, "unplaced"));
    if !unplaced.is_empty() {
        all.push(format!("unplaced {unplaced}"));
    }
    all
}

/// Drops the columns that no item fills, so that each table has only what it says.
pub(super) fn filled(mut items: Vec<Map<String, Value>>, may_go: &[&str]) -> Vec<Value> {
    for column in may_go {
        if items.iter().all(|item| item.get(*column).is_none_or(is_nothing)) {
            for item in &mut items {
                item.shift_remove(*column);
            }
        }
    }
    items.into_iter().map(Value::Object).collect()
}

fn is_nothing(value: &Value) -> bool {
    value.is_null() || value.as_str() == Some("")
}

fn row<const N: usize>(parts: [(&str, Value); N]) -> Map<String, Value> {
    parts
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

fn about(answer: &Value, view: &mut View<'_>) {
    view.put("store", answer["store"].clone());
    let last = &answer["last"];
    match last.is_null() {
        true => view.put("last", "nothing is recorded yet"),
        false => view.put(
            "last",
            json!({ "point": last["id"], "at": last["at"], "by": who(answer, &last["by"]) }),
        ),
    }
    view.put("runner", who(answer, &answer["runner"]));
    view.steps.offer(&["instance", "list"], None);
    view.steps.offer(&["change", "recent"], None);
}

fn instances(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let items: Vec<Value> = each(answer, "instances")
        .map(|one| {
            if how.full {
                return one.clone();
            }
            let voices: Vec<_> = each(one, "voices").map(|id| text(&who(answer, id))).collect();
            json!({ "id": one["id"], "name": one["name"], "voices": voices.join("; ") })
        })
        .collect();
    match each(answer, "instances").next() {
        Some(first) => {
            let name = called(first).unwrap_or_default();
            view.steps.offer(&["thread", "list"], Some(name));
        }
        None => view.steps.offer(&["instance", "set-up", NAME, "--by", YOU], None),
    }
    view.list("instances", items, "0 instances in this store");
}

fn threads(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let mut items = vec![];
    let mut more = false;
    for scope in each(answer, "answers") {
        more |= scope["more"] == true;
        for one in each(scope, "threads") {
            let mut item = match how.full {
                true => one.as_object().cloned().unwrap_or_default(),
                false => row([
                    ("id", one["id"].clone()),
                    ("name", answer["names"][one["id"].as_str().unwrap_or_default()].clone()),
                    ("by", who(answer, &one["recording"]["by"])),
                    ("at", one["recording"]["at"].clone()),
                ]),
            };
            if !scope["scope"].is_null() {
                item.insert("scope".into(), scope["scope"].clone());
            }
            items.push(item);
        }
    }
    let instance = how.request["asked"]["instance"].as_str();
    let none = match instance {
        Some(instance) => format!("0 threads in the instance {instance}"),
        None => "0 threads in this store".into(),
    };
    let first = items.first().map(|item| text(&item["id"]));
    let count = items.len();
    view.list("threads", filled(items, &["name"]), &none);
    if more {
        view.put("more", true);
        view.steps.larger(count);
    }
    match first {
        Some(first) => {
            view.steps.offer(&["thread", "read", &first], instance);
            view.steps
                .offer(&["thread", "post", &first, TEXT, "--by", IDENTITY], instance);
        }
        None => view.steps.offer(&["datum", "add", TEXT, "--by", IDENTITY], None),
    }
}

/// What the facts of a field of a member hold.
fn field_of(member: &Value, field: &str) -> Value {
    let states = each(member, "state").filter(|state| state["field"] == field);
    let mut held = vec![];
    for state in states {
        match state.get("total") {
            Some(total) => held.push(total.clone()),
            None => held.extend(each(state, "facts").map(|fact| fact["content"].clone())),
        }
    }
    together(held)
}

/// The columns that a row has of itself.
const COLUMNS: [&str; 7] = ["id", "by", "content", "depth", "set", "scope", "marks"];

/// The column of a field, which is not one that the row has of itself.
pub(super) fn column(field: String) -> String {
    match COLUMNS.contains(&field.as_str()) {
        true => format!("field:{field}"),
        false => field,
    }
}

/// What one member shows beside its identity: who captured it, and what its fields hold.
pub(super) fn member_row(
    member: &Value,
    answer: &Value,
    fields: &[String],
    typed: &dyn Fn(&str) -> String,
) -> Map<String, Value> {
    let mut item = row([("by", who(answer, &member["recording"]["by"]))]);
    if !member["content"].is_null() {
        item.insert("content".into(), cut(member["content"].clone()));
    }
    for field in fields {
        item.insert(column(typed(field)), cut(field_of(member, field)));
    }
    let mut all = marks(member);
    all.extend(each(member, "state").flat_map(marks));
    all.extend(
        each(member, "state")
            .flat_map(|state| each(state, "facts"))
            .flat_map(marks),
    );
    all.sort();
    all.dedup();
    item.insert("marks".into(), all.join("; ").into());
    item
}

/// Gives every row the column `content` when one has it, because a table has the same columns in every row.
pub(super) fn alike(mut items: Vec<Map<String, Value>>) -> Vec<Map<String, Value>> {
    if items.iter().any(|item| item.contains_key("content")) {
        for item in &mut items {
            if !item.contains_key("content") {
                let at = item
                    .keys()
                    .position(|name| name == "by")
                    .map_or(item.len(), |at| at + 1);
                item.shift_insert(at, "content".into(), Value::Null);
            }
        }
    }
    items
}

fn members(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let set = text(&how.request["set"]);
    let instance = how.request["asked"]["instance"].as_str();
    let fields: Vec<String> = each(how.request, "fields").map(text).collect();
    let mut items = vec![];
    let mut nexts = vec![];
    let mut more = false;
    for scope in each(answer, "sets") {
        more |= scope["more"] == true;
        nexts.extend(scope["next"].as_str());
        for member in each(scope, "members") {
            let mut item = match how.full {
                true => member.as_object().cloned().unwrap_or_default(),
                false => {
                    let mut item = row([("id", member["id"].clone())]);
                    item.extend(member_row(member, answer, &fields, how.typed));
                    item
                }
            };
            if !scope["scope"].is_null() {
                item.insert("scope".into(), scope["scope"].clone());
            }
            items.push(item);
        }
    }
    if !how.full {
        items = alike(items);
    }
    // From the member, because a field can be called like a column.
    let first = each(answer, "sets")
        .flat_map(|scope| each(scope, "members"))
        .next()
        .map(|member| text(&member["id"]));
    let mut may_go: Vec<&str> = vec!["marks", "content"];
    let labels: Vec<String> = fields.iter().map(|field| column((how.typed)(field))).collect();
    may_go.extend(labels.iter().map(String::as_str));
    view.list("members", filled(items, &may_go), &format!("0 members of {set}"));
    if more {
        view.put("more", true);
        for next in nexts {
            view.steps.go_on("--part", next);
        }
    }
    if let Some(first) = first {
        view.steps.offer(&["datum", "get", &first], instance);
    }
    let set = (how.typed)(&set);
    match how.thread {
        true => view
            .steps
            .offer(&["thread", "post", &set, TEXT, "--by", IDENTITY], instance),
        false => view
            .steps
            .offer(&["set", "add", &set, "--name", NAME, "--by", IDENTITY], instance),
    }
}

fn connecting(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let to = text(&how.request["connects"][0]["to"]);
    let instance = how.request["asked"]["instance"].as_str();
    let mut items = vec![];
    let mut nexts = vec![];
    let (mut more, mut dropped) = (false, false);
    for scope in each(answer, "answers") {
        more |= scope["more"] == true;
        dropped |= scope["history_dropped"] == true;
        nexts.extend(scope["next"].as_str());
        for one in each(scope, "datums") {
            let mut item = match how.full {
                true => one.as_object().cloned().unwrap_or_default(),
                false => {
                    let (said, marks) = says(one, how);
                    row([
                        ("id", one["id"].clone()),
                        (
                            "roles",
                            joined(one["all_roles"][0].as_array().into_iter().flatten()).into(),
                        ),
                        ("says", said),
                        ("marks", marks.join("; ").into()),
                    ])
                }
            };
            if !scope["scope"].is_null() {
                item.insert("scope".into(), scope["scope"].clone());
            }
            items.push(item);
        }
    }
    let first = items.first().map(|item| text(&item["id"]));
    view.list("datums", filled(items, &["marks"]), &format!("0 datums connect {to}"));
    if dropped {
        view.put("history_dropped", true);
    }
    if more {
        view.put("more", true);
        for next in nexts {
            view.steps.go_on("--part", next);
        }
    }
    if let Some(first) = first {
        view.steps.offer(&["datum", "get", &first], instance);
    }
}

/// The datums that say some words. A fact is shown with the thing it is about.
fn words(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let asked = text(&how.request["words"]);
    let instance = how.request["asked"]["instance"].as_str();
    let mut items = vec![];
    let mut nexts = vec![];
    let (mut more, mut dropped, mut first) = (false, false, None);
    for scope in each(answer, "answers") {
        more |= scope["more"] == true;
        dropped |= scope["history_dropped"] == true;
        nexts.extend(scope["next"].as_str());
        for one in each(scope, "datums") {
            let of = |role: &str| &one["connects"][role][0];
            let is_fact = !of("subject").is_null() && !of("field").is_null();
            let thing = if is_fact { of("subject") } else { &one["id"] };
            first = first.or_else(|| thing.as_str().map(str::to_owned));
            let mut item = match how.full {
                true => one.as_object().cloned().unwrap_or_default(),
                false => row([
                    ("id", one["id"].clone()),
                    (
                        "thing",
                        if is_fact {
                            who(answer, of("subject"))
                        } else {
                            Value::Null
                        },
                    ),
                    ("field", if is_fact { who(answer, of("field")) } else { Value::Null }),
                    ("text", cut(one["content"].clone())),
                    ("by", who(answer, &one["recording"]["by"])),
                    ("at", one["recording"]["at"].clone()),
                    ("marks", marks(one).join("; ").into()),
                ]),
            };
            if !scope["scope"].is_null() {
                item.insert("scope".into(), scope["scope"].clone());
            }
            items.push(item);
        }
    }
    if items.iter().any(|item| item.contains_key("scope")) {
        for item in &mut items {
            item.entry("scope").or_insert(Value::Null);
        }
    }
    let none = match more {
        true => format!("0 datums say {asked} among those looked at so far"),
        false => format!("0 datums say {asked}"),
    };
    view.list("datums", filled(items, &["thing", "field", "marks"]), &none);
    if dropped {
        view.put("history_dropped", true);
    }
    if let Some(first) = first {
        view.steps.offer(&["datum", "show", &(how.typed)(&first)], instance);
    }
    if more {
        view.put("more", true);
        for next in nexts {
            view.steps.go_on("--part", next);
        }
    }
}

fn handle(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let items: Vec<Value> = each(answer, "datums")
        .map(|id| json!({ "id": id, "name": answer["names"][id.as_str().unwrap_or_default()] }))
        .collect();
    if let Some(first) = each(answer, "datums").next().and_then(Value::as_str) {
        view.steps
            .offer(&["datum", "show", first], how.request["asked"]["instance"].as_str());
    } else {
        let text = text(&how.request["handle"]);
        match how.request["asked"]["instance"].as_str() {
            Some(instance) if has_word(&text) => view.steps.search(&text, instance),
            _ => view.steps.offer(&["change", "recent"], None),
        }
    }
    view.list("datums", items, "0 datums have this handle");
}

fn state(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let thing = text(&how.request["thing"]);
    let mut items = vec![];
    for state in each(answer, "state") {
        let in_scope = |item: &mut Map<String, Value>| {
            if !state["scope"].is_null() {
                item.insert("scope".into(), state["scope"].clone());
            }
        };
        let facts: Vec<&Value> = each(state, "facts").collect();
        if how.full {
            items.push(state.as_object().cloned().unwrap_or_default());
            continue;
        }
        let field = who(answer, &state["field"]);
        let item = |value: Value, by: Value, id: Value, marks: Vec<String>| {
            row([
                ("field", field.clone()),
                ("value", value),
                ("by", by),
                ("fact", id),
                ("marks", marks.join("; ").into()),
            ])
        };
        for fact in &facts {
            let mut all = marks(state);
            all.extend(marks(fact));
            let mut one = item(
                cut(fact["content"].clone()),
                who(answer, &fact["recording"]["by"]),
                fact["id"].clone(),
                all,
            );
            // A fact can connect its value, and hold no content.
            if fact["content"].is_null() {
                if let Some(value) = fact["connects"]["value"][0].as_str() {
                    one.insert("value".into(), who(answer, &value.into()));
                }
            }
            in_scope(&mut one);
            items.push(one);
        }
        if facts.is_empty() {
            let mut all = marks(state);
            let why = joined(each(state, "no_total_because_of"));
            if !why.is_empty() {
                all.push(format!("no total because of {why}"));
            }
            let doubt = joined(each(state, "total_in_doubt_because_of"));
            if !doubt.is_empty() {
                all.push(format!("total in doubt because of {doubt}"));
            }
            let mut one = item(state["total"].clone(), Value::Null, Value::Null, all);
            in_scope(&mut one);
            items.push(one);
        }
    }
    if items.iter().any(|item| item.contains_key("scope")) {
        for item in &mut items {
            item.entry("scope").or_insert(Value::Null);
        }
    }
    view.list(
        "state",
        filled(items, &["by", "fact", "marks"]),
        &format!("0 facts about {thing}"),
    );
    view.steps.offer(
        &["datum", "connections", &(how.typed)(&thing)],
        how.request["asked"]["instance"].as_str(),
    );
}

fn get(answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let all: Vec<&Value> = each(answer, "datums").collect();
    let instance = how.request["instance"].as_str();
    if let [one] = all[..] {
        let (said, marks) = says(one, how);
        if how.full {
            for (name, value) in one.as_object().into_iter().flatten() {
                view.put(name, value.clone());
            }
        } else {
            view.put("id", one["id"].clone());
            view.put("content", cut(one["content"].clone()));
        }
        if one["content"].is_null() && !said.is_null() {
            view.put("text", said);
        }
        if !how.full {
            match one["connects"].as_object().filter(|all| !all.is_empty()) {
                Some(connects) => view.put("connects", connects.clone()),
                None => view.put("connects", "0 connections"),
            }
        }
        if !marks.is_empty() {
            view.put("marks", marks.join("; "));
        }
        // What connects a datum is asked in an instance.
        if instance.is_some() {
            view.steps
                .offer(&["datum", "connections", &(how.typed)(&text(&one["id"]))], instance);
        }
        return;
    }
    let items = all.iter().map(|one| match how.full {
        true => one.as_object().cloned().unwrap_or_default(),
        false => {
            let (said, marks) = says(one, how);
            row([
                ("id", one["id"].clone()),
                ("says", said),
                ("connects", connections(one).into()),
                ("marks", marks.join("; ").into()),
            ])
        }
    });
    let items: Vec<_> = items.collect();
    view.list("datums", filled(items, &["marks"]), "0 datums were asked for");
}

fn derived(action: &str, answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let items: Vec<_> = each(answer, "answers")
        .map(|one| {
            if how.full {
                return one.as_object().cloned().unwrap_or_default();
            }
            let because: Vec<_> = each(one, "because")
                .map(|reason| {
                    let why = reason["why"].as_str().map_or(String::new(), |why| format!(" ({why})"));
                    format!("{}{why} {}", text(&reason["cause"]), text(&reason["source"]))
                })
                .collect();
            let (said, marks) = says(one, how);
            row([
                ("id", one["id"].clone()),
                ("state", one["state"].clone()),
                ("says", said),
                ("because", because.join("; ").into()),
                ("marks", marks.join("; ").into()),
            ])
        })
        .collect();
    let first = items.first().map(|item| text(&item["id"]));
    let states: Vec<_> = each(how.request, "states").map(text).collect();
    let kind = match states.is_empty() {
        true => String::new(),
        false => format!("{} ", states.join(" or ")),
    };
    let none = format!("0 {kind}derived answers in this part of the store");
    view.list("answers", filled(items, &["because", "marks"]), &none);
    if answer["history_dropped"] == true {
        view.put("history_dropped", true);
    }
    let instance = how.request["asked"]["instance"].as_str();
    if answer["more"] == true {
        view.put("more", true);
        if let Some(next) = answer["next"].as_str() {
            view.steps.go_on("--after", next);
        }
    }
    if let Some(first) = first {
        if action == "derived" {
            view.steps.offer(&["answer", "check", &first], instance);
        }
        view.steps.offer(&["datum", "get", &first], instance);
    }
}

fn changes(action: &str, answer: &Value, how: &How<'_>, view: &mut View<'_>) {
    let items: Vec<_> = each(answer, "changes")
        .map(|one| {
            if how.full {
                return one.as_object().cloned().unwrap_or_default();
            }
            let held = each(one, "datums").map(|datum| datum["content"].clone());
            let said = held.filter(|content| !content.is_null()).collect();
            let gone = joined(each(one, "gone"));
            row([
                ("kind", one["kind"].clone()),
                ("point", one["point"].clone()),
                ("by", who(answer, &one["recording"]["by"])),
                ("count", one["count"].clone()),
                ("says", cut(together(said))),
                ("gone", gone.into()),
                (
                    "marks",
                    each(one, "datums")
                        .flat_map(marks)
                        .collect::<Vec<_>>()
                        .join("; ")
                        .into(),
                ),
            ])
        })
        .collect();
    let none = match action {
        "changes" => format!(
            "0 changes after {}",
            how.request["after"].as_str().unwrap_or("beginning")
        ),
        _ => match how.request["before"].as_str() {
            Some(before) => format!("0 changes before {before}"),
            None => "0 changes in this store".into(),
        },
    };
    view.list("changes", filled(items, &["gone", "marks"]), &none);
    if !answer["point"].is_null() {
        view.put("point", answer["point"].clone());
    }
    let instance = how.request["instance"].as_str();
    let point = answer["point"].as_str();
    if answer["more"] == true {
        view.put("more", true);
        if let Some(point) = point {
            let flag = if action == "changes" { "--after" } else { "--before" };
            view.steps.go_on(flag, point);
        }
    }
    let first = each(answer, "changes")
        .filter(|one| one["kind"] == "captured")
        .find_map(|one| one["datums"][0]["id"].as_str());
    if let Some(first) = first {
        view.steps.offer(&["datum", "get", first], instance);
    }
}
