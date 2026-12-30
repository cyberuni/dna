//! What an answer shows as TOON and as text: the few parts of each item. JSON has them all.

use super::{
    gone::REMOVED,
    log,
    names::is_identity,
    paging::Texts,
    steps::{called, written, Steps, ERASURES, IDENTITY, ITEM, NAME, VIEW},
};
use crate::service::{for_a_reader, has_word};
use serde_json::{json, Map, Value};
use std::collections::HashSet;

/// How an answer is to be shown.
pub struct How<'a> {
    pub texts: &'a Texts,
    /// The most rows of a list.
    pub most: usize,
    /// The request that was answered.
    pub request: &'a Value,
    /// Gives the facts in the field `text` of a datum, for a datum that has no content.
    pub said: &'a dyn Fn(&str) -> Vec<Value>,
    /// How the command named a datum, to name it the same way in the next one.
    pub typed: &'a dyn Fn(&str) -> String,
    /// The same for a command that is offered: as it was typed only when that leads to this datum.
    pub leads: &'a dyn Fn(&str) -> String,
    /// A person reads it, so views are shown as a tree.
    pub text: bool,
}

/// Says that nothing was found of these people, where the question names some (reach#R1291).
pub fn nothing_of(asked: &Value, typed: &dyn Fn(&str) -> String, words: String) -> String {
    let these = asked["only"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let these: Vec<String> = these.map(typed).collect();
    match these.is_empty() {
        true => words,
        false => format!("{words}, of what {} recorded", these.join(" or ")),
    }
}

/// What is shown, and what may be typed next.
pub struct Shown<'s> {
    shown: Map<String, Value>,
    /// The columns that are fields, which somebody named.
    pub fields: Vec<String>,
    pub steps: Steps<'s>,
}

impl<'s> Shown<'s> {
    pub fn new(steps: Steps<'s>) -> Self {
        Shown {
            shown: Map::new(),
            fields: vec![],
            steps,
        }
    }

    pub fn put(&mut self, name: &str, value: impl Into<Value>) {
        self.shown.insert(name.into(), value.into());
    }

    pub fn has(&self, name: &str) -> bool {
        self.shown.contains_key(name)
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

/// Fills the shown of the answer of an action.
pub fn show(action: &str, answer: Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let answer = &for_a_reader(answer);
    match action {
        "about" => about(answer, shown),
        "views" => views(answer, how, shown),
        "threads" => threads(answer, how, shown),
        "members" => members(answer, how, shown),
        "lists" => lists(answer, &how.request["asked"], how.typed, shown),
        "change-list" => {
            let added = change_parts(answer).into_iter();
            added.for_each(|(name, value)| shown.put(name, value));
            for part in ["only_told", "point", "recorded_at"] {
                if !answer[part].is_null() {
                    shown.put(part, answer[part].clone());
                }
            }
        }
        "connecting" => connecting(answer, how, shown),
        "alias" => alias(answer, how, shown),
        "named" => named(answer, how, shown),
        "aliases" => aliases(answer, how, shown),
        "words" => words(answer, how, shown),
        "state" => state(answer, how, shown),
        "get" => get(answer, how, shown),
        "derived" | "fresh" => derived(answer, how, shown),
        "newest" => newest(answer, shown, how),
        "log" => steps_of(answer, how, shown),
        "changes" | "recent" => changes(action, answer, how, shown),
        "check" => whole(answer, &[("problems", "0 problems")], shown),
        "new-view" => {
            whole(answer, &[], shown);
            let name = text(&how.request["name"]);
            shown.steps.offer(&["datum"], Some(&name));
        }
        "capture" => {
            whole(answer, &[("ids", "0 datums captured")], shown);
            if answer["keys"].as_object().is_some_and(Map::is_empty) {
                shown.put("keys", "0 keys");
            }
            if let Some(first) = answer["ids"][0].as_str() {
                shown.steps.offer(&["datum", "show", first], None);
            }
        }
        "post" => {
            whole(answer, &[], shown);
            // The members of a thread are asked in a view, which a post does not name.
            shown.steps.offer(&["datum", "show", &text(&answer["message"])], None);
        }
        "edit" => {
            whole(answer, &[], shown);
            shown.steps.offer(&["datum", "show", &text(&answer["fact"])], None);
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
                shown,
            );
            if let Some(first) = answer["erased"][0].as_str() {
                shown.steps.offer(&["datum", "show", first], None);
            }
        }
        "drop" => whole(answer, &[("dropped", "0 datums dropped")], shown),
        "copy" => {
            whole(answer, &[], shown);
            let copy = text(&answer["copy"]);
            shown.steps.offer_in(&copy, &["log", "--all"]);
        }
        _ => whole(answer, &[], shown),
    }
}

/// Everything that was answered, with words for each list that has nothing.
fn whole(answer: &Value, lists: &[(&str, &str)], shown: &mut Shown<'_>) {
    let Some(all) = answer.as_object() else {
        shown.put("answer", answer.clone());
        return;
    };
    for (name, value) in all.iter().filter(|(name, _)| *name != "names") {
        let none = lists.iter().find(|(list, _)| list == name);
        match (value.as_array(), none) {
            (Some(items), Some((_, none))) if items.is_empty() => shown.put(name, *none),
            _ => shown.put(name, value.clone()),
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

/// Several contents as one: one alone keeps its kind, so the number 12 and the text "12" stay apart.
pub(super) fn together(mut all: Vec<Value>) -> Value {
    all.dedup();
    match all.len() {
        0 => Value::Null,
        1 => all.remove(0),
        _ => all.iter().map(text).collect::<Vec<_>>().join(" / ").into(),
    }
}

/// What facts say, as one cell. Where they are not all of the one who is shown with it, `author`, each value says who
/// said it, so that nobody is shown as saying what another said (reach#R1018). A long value is cut before the names are put
/// to it, so that a name stays.
pub(super) fn said_together(facts: &[Value], author: &Value, texts: &Texts) -> Value {
    let by = |fact: &Value| fact["recording"]["by"].clone();
    let others = match author.is_null() {
        true => facts.windows(2).any(|two| by(&two[0]) != by(&two[1])),
        false => facts.iter().any(|fact| !by(fact).is_null() && by(fact) != *author),
    };
    if !others {
        return texts.cut(together(facts.iter().map(|fact| fact["content"].clone()).collect()));
    }
    // One value that several said is shown once, with all of them.
    let mut all: Vec<(Value, Vec<String>)> = vec![];
    for fact in facts {
        let who = fact["who"].as_str().map_or_else(|| text(&by(fact)), Into::into);
        match all.iter_mut().find(|(value, _)| *value == fact["content"]) {
            Some((_, said)) if !said.contains(&who) => said.push(who),
            Some(_) => {}
            None => all.push((fact["content"].clone(), vec![who])),
        }
    }
    let each = all
        .into_iter()
        .map(|(value, said)| format!("{} ({})", text(&texts.cut(value)), said.join(", ")));
    each.collect::<Vec<_>>().join(" / ").into()
}

/// What a datum says: its content, or, when it has none, what its field `text` holds. With it come the marks of the
/// datum, and of the facts that say it.
fn says(datum: &Value, how: &How<'_>) -> (Value, Vec<String>) {
    let mut all = marks(datum);
    let own = datum["content"].clone();
    if !own.is_null() {
        return (how.texts.cut(own), all);
    }
    let facts = datum["id"].as_str().map(how.said).unwrap_or_default();
    all.extend(facts.iter().flat_map(marks));
    all.sort();
    all.dedup();
    (said_together(&facts, &datum["recording"]["by"], how.texts), all)
}

/// A datum by its name and its identity, because only the identity can be typed back. Several are on one line.
pub(super) fn who(answer: &Value, id: &Value) -> Value {
    if let Some(all) = id.as_array().filter(|all| !all.is_empty()) {
        let all: Vec<String> = all.iter().map(|one| text(&who(answer, one))).collect();
        return all.join(" / ").into();
    }
    match id.as_str() {
        Some(id) => match name_of(answer, &id.into()).as_str() {
            Some(name) if name != id => format!("{name} ({id})").into(),
            _ if is_removed(answer, id) => format!("{id}{REMOVED}").into(),
            _ => id.into(),
        },
        None => Value::Null,
    }
}

fn is_removed(answer: &Value, id: &str) -> bool {
    !answer["removed"][id].is_null()
}

/// The name of a datum for a person to read, or null when the answer has none.
pub(super) fn name_of(answer: &Value, id: &Value) -> Value {
    let id = id.as_str().unwrap_or_default();
    match answer["names"][id].as_str() {
        Some(name) if name != id && is_removed(answer, id) => format!("{name}{REMOVED}").into(),
        _ => answer["names"][id].clone(),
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
    if !item["removed_by"][0].is_null() {
        all.push("removed".to_owned());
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

fn about(answer: &Value, shown: &mut Shown<'_>) {
    shown.put("store", answer["store"].clone());
    let last = &answer["last"];
    match last.is_null() {
        true => shown.put("last", "nothing is recorded yet"),
        false => shown.put(
            "last",
            json!({ "point": last["id"], "recorded_at": last["recorded_at"], "by": who(answer, &last["by"]) }),
        ),
    }
    shown.steps.offer(&["view", "list"], None);
    shown.steps.offer(&["log", "--all"], None);
}

fn views(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let mut items = match how.text {
        true => tree(answer),
        false => each(answer, "views").map(|one| listed_view(one, 0)).collect(),
    };
    let is_erasures = |one: &Value| one["id"] == ERASURES;
    if leaves_out(answer, how) {
        // The view of erasures is not counted, so it is shown beside the others.
        let last = items.pop_if(|one| is_erasures(one));
        items.truncate(how.most);
        items.extend(last);
    }
    if how.text {
        let is_marked = |one: &Value| !is_nothing(&one["built_in"]);
        if !items.iter().any(is_marked) {
            items
                .iter_mut()
                .filter_map(Value::as_object_mut)
                .for_each(|one| drop(one.shift_remove("built_in")));
        }
    }
    match each(answer, "views").next() {
        Some(first) => {
            let name = called(first).unwrap_or_default();
            shown.steps.offer(&["view", "show", &written(name)], None);
        }
        None => shown.steps.command(&super::init::command(), None),
    }
    if leaves_out(answer, how) {
        let counted = each(answer, "views").filter(|one| !is_erasures(one)).count();
        let count = answer["count"].as_u64().unwrap_or(counted as u64);
        shown.put("views_count", count);
        shown.list("views", items, "");
        shown.put("more", true);
        shown.steps.offer(&["view", "list", "--limit", "all"], None);
        return;
    }
    shown.list("views", items, "0 views in this store");
}

/// A view as a row of the list, so many levels down.
fn listed_view(one: &Value, depth: usize) -> Value {
    let name = called(one).unwrap_or_default();
    let within = each(one, "included_in").map(|id| text(&names_only(one, id)));
    json!({
        "id": one["id"],
        "name": format!("{}{name}", "  ".repeat(depth)),
        "included_in": within.collect::<Vec<_>>().join("; "),
        "built_in": match one["built_in"] == true {
            true => true.into(),
            false => Value::from(""),
        },
    })
}

/// The name of a view by itself, or its identity when it has none that can be written.
fn names_only(answer: &Value, id: &Value) -> Value {
    match answer["names"][id.as_str().unwrap_or_default()].as_str() {
        Some(name) if !name.chars().any(char::is_control) => name.into(),
        _ => id.clone(),
    }
}

/// The views as a tree: each that no view includes, followed by those that it includes, whose names are set further in
/// (reach#R1311). A view is gone into once.
fn tree(answer: &Value) -> Vec<Value> {
    let all: Vec<&Value> = each(answer, "views").collect();
    let place = |id: &Value| all.iter().position(|one| one["id"] == *id);
    let within: Vec<Vec<usize>> = all
        .iter()
        .map(|one| each(one, "included_in").filter_map(place).collect())
        .collect();
    let under = |at: usize| -> Vec<usize> { (0..all.len()).filter(|one| within[*one].contains(&at)).collect() };
    let is_top = |at: &usize| within[*at].is_empty() && all[*at]["id"] != ERASURES;
    let (mut rows, mut gone_into) = (vec![], HashSet::new());
    // Those that are left over include each other, and the first of them comes next.
    let left = (0..all.len()).filter(|at| all[*at]["id"] != ERASURES);
    for start in (0..all.len()).filter(is_top).chain(left) {
        let mut open = vec![(start, 0)];
        if gone_into.contains(&start) {
            continue;
        }
        while let Some((at, depth)) = open.pop() {
            let mut row = listed_view(all[at], depth);
            if let Some(row) = row.as_object_mut() {
                row.shift_remove("included_in");
                // A person reads the name first.
                if let Some(id) = row.shift_remove("id") {
                    row.shift_insert(1, "id".into(), id);
                }
            }
            rows.push(row);
            if gone_into.insert(at) {
                open.extend(under(at).into_iter().rev().map(|one| (one, depth + 1)));
            }
        }
    }
    if let Some(last) = all.iter().find(|one| one["id"] == ERASURES) {
        let mut row = json!({ "name": ERASURES });
        row["id"] = last["id"].clone();
        row["built_in"] = true.into();
        rows.push(row);
    }
    rows
}

/// Whether the list of views is shown without some of them.
pub fn leaves_out(views: &Value, how: &How<'_>) -> bool {
    let rows = |all: &Value| tree(all).iter().filter(|one| one["id"] != ERASURES).count();
    is_cut(views) || (how.text && rows(views) > how.most)
}

/// Whether a list of views leaves some out.
pub fn is_cut(views: &Value) -> bool {
    let given = each(views, "views").filter(|one| one["id"] != ERASURES).count();
    views["count"].as_u64().is_some_and(|all| all > given as u64)
}

fn threads(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let mut items = vec![];
    let mut more = false;
    for scope in each(answer, "answers") {
        more |= scope["more"] == true;
        for one in each(scope, "threads") {
            let mut item = row([
                ("id", one["id"].clone()),
                ("name", name_of(answer, &one["id"])),
                ("by", who(answer, &one["recording"]["by"])),
                ("recorded_at", one["recording"]["recorded_at"].clone()),
            ]);
            if !scope["scope"].is_null() {
                item.insert("scope".into(), scope["scope"].clone());
            }
            items.push(item);
        }
    }
    let view = how.request["asked"]["view"].as_str();
    let none = match view {
        Some(view) => format!("0 threads in the view {view}"),
        None => "0 threads in this store".into(),
    };
    let first = items.first().map(|item| text(&item["id"]));
    let count = items.len();
    shown.list("threads", filled(items, &["name"]), &none);
    if more {
        shown.put("more", true);
        shown.steps.larger(count, view);
    }
    match first {
        Some(first) => {
            shown.steps.offer(&["list", "show", &first], view.or(Some(VIEW)));
            shown.steps.offer(
                &["list", "change", &first, "--add", ITEM, "--by", IDENTITY],
                view.or(Some(VIEW)),
            );
        }
        None => shown
            .steps
            .offer(&["datum", "add", NAME, "--by", IDENTITY], view.or(Some(VIEW))),
    }
}

/// What the facts of a field of a member hold.
fn field_of(answer: &Value, member: &Value, field: &str, texts: &Texts) -> Value {
    let states = each(member, "state").filter(|state| state["field"] == field);
    let (mut totals, mut facts) = (vec![], vec![]);
    for state in states {
        match state.get("total") {
            Some(total) => totals.push(total.clone()),
            None => facts.extend(each(state, "facts").map(|fact| {
                let mut fact = fact.clone();
                fact["who"] = name_of(answer, &fact["recording"]["by"]);
                fact
            })),
        }
    }
    // A field can link, and then says to which datum.
    for fact in &mut facts {
        if fact["content"].is_null() && !fact["connects"]["value"][0].is_null() {
            fact["content"] = who(answer, &fact["connects"]["value"][0]);
        }
    }
    match totals.is_empty() {
        true => said_together(&facts, &member["recording"]["by"], texts),
        false => texts.cut(together(totals)),
    }
}

/// The columns that a row has of itself.
const COLUMNS: [&str; 8] = ["item", "name", "text", "by", "depth", "list", "scope", "marks"];

/// The column of a field, which is not one that the row has of itself.
pub(super) fn column(field: String) -> String {
    match COLUMNS.contains(&field.as_str()) {
        true => format!("field:{field}"),
        false => field,
    }
}

/// The columns of the fields that were named. What an item is called and says have columns of their own.
pub(super) fn columns_of(fields: &[String], typed: &dyn Fn(&str) -> String) -> Vec<String> {
    let named = fields
        .iter()
        .filter(|field| !["dna:name", "dna:text"].contains(&field.as_str()));
    named.map(|field| column(typed(field))).collect()
}

/// What one item of a list shows (commands#R578): what it is, what it is called, what it says, the fields that were
/// named, and who recorded it. One with no name is called by what it says.
pub(super) fn item_row(
    member: &Value,
    answer: &Value,
    fields: &[String],
    typed: &dyn Fn(&str) -> String,
    texts: &Texts,
) -> Map<String, Value> {
    let said = match fields.iter().any(|field| field == "dna:text") {
        true => field_of(answer, member, "dna:text", texts),
        false => Value::Null,
    };
    let content = match member["content"].is_null() {
        true => said.clone(),
        false => texts.cut(member["content"].clone()),
    };
    let called = match fields.iter().any(|field| field == "dna:name") {
        true => field_of(answer, member, "dna:name", texts),
        false => name_of(answer, &member["id"]),
    };
    // What it says takes the place of a name, and is not told twice.
    let (called, said) = match is_nothing(&called) {
        true if member["content"].is_null() => (content, Value::Null),
        true => (content, said),
        false => (called, said),
    };
    let mut item = row([("item", member["id"].clone()), ("name", called), ("text", said)]);
    for field in fields {
        if !["dna:name", "dna:text"].contains(&field.as_str()) {
            item.insert(column(typed(field)), field_of(answer, member, field, texts));
        }
    }
    item.insert("by".into(), who(answer, &member["recording"]["by"]));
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

fn members(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let set = text(&how.request["set"]);
    let view = how.request["asked"]["view"].as_str();
    let fields: Vec<String> = each(how.request, "fields").map(text).collect();
    let mut items = vec![];
    let mut nexts = vec![];
    let mut more = false;
    for scope in each(answer, "sets") {
        more |= scope["more"] == true;
        nexts.extend(scope["next"].as_str());
        for member in each(scope, "members") {
            let mut item = item_row(member, answer, &fields, how.typed, how.texts);
            if !scope["scope"].is_null() {
                item.insert("scope".into(), scope["scope"].clone());
            }
            items.push(item);
        }
    }
    let first = items.first().map(|item| text(&item["item"]));
    let labels = columns_of(&fields, how.typed);
    let mut may_go: Vec<&str> = vec!["marks", "text"];
    may_go.extend(labels.iter().map(String::as_str));
    shown.fields = labels.clone();
    let list = (how.leads)(&set);
    shown.list(
        "items",
        filled(items, &may_go),
        &nothing_of(&how.request["asked"], how.typed, format!("0 items on {list}")),
    );
    on_merged_lists(answer, &set, shown);
    if more {
        shown.put("more", true);
        for next in nexts {
            shown.steps.go_on("--cursor", next, view);
        }
    }
    offer_merged(answer, view, shown);
    if let Some(first) = first {
        shown.steps.offer(&["datum", "show", &first], view);
    }
    if view.is_none() {
        // Without a view, what everybody recorded can be read, and nothing said into it.
        return;
    }
    let list = written(&list);
    shown
        .steps
        .offer(&["list", "change", &list, "--add", ITEM, "--by", IDENTITY], view);
}

/// The lists that this one, or one that is shown below it, was merged with, where they have items that it has not
/// (lists#R899).
pub(super) fn on_merged_lists(answer: &Value, root: &str, shown: &mut Shown<'_>) {
    let one_of = |one: &Value| {
        let of = one["set"].as_str().filter(|of| *of != root);
        row([
            ("list", one["id"].clone()),
            ("items", one["items"].clone()),
            ("merged_with", of.map_or(Value::Null, |of| who(answer, &of.into()))),
        ])
    };
    let merged: Vec<_> = each(answer, "merged").map(one_of).collect();
    if !merged.is_empty() {
        shown.list("on_merged_lists", filled(merged, &["merged_with"]), "");
    }
}

/// Offers the first of those lists.
pub(super) fn offer_merged(answer: &Value, view: Option<&str>, shown: &mut Shown<'_>) {
    let Some(other) = answer["merged"][0]["id"].as_str() else {
        return;
    };
    match view {
        Some(_) => shown.steps.offer(&["list", "show", other], view),
        None => shown.steps.offer(&["list", "show", other, "--all"], None),
    }
}

/// The lists that there are (lists#R1361).
pub(super) fn lists(answer: &Value, asked: &Value, typed: &dyn Fn(&str) -> String, shown: &mut Shown<'_>) {
    let view = asked["view"].as_str();
    let mut items = vec![];
    for one in each(answer, "lists") {
        let count = match one["counted_all"] == false {
            true => "more than 1000".into(),
            false => one["items"].clone(),
        };
        let merged = each(one, "merged").filter_map(|one| one["items"].as_u64()).sum::<u64>();
        items.push(row([
            ("list", one["id"].clone()),
            ("name", name_of(answer, &one["id"])),
            ("items", count),
            ("on_merged_lists", if merged == 0 { Value::Null } else { merged.into() }),
            ("by", who(answer, &one["recording"]["by"])),
        ]));
    }
    let first = items.first().map(|item| text(&item["list"]));
    let nothing = match view {
        Some(view) => format!("0 lists in the view {}", typed(view)),
        None => "0 lists in the store".into(),
    };
    shown.list("lists", filled(items, &["on_merged_lists"]), &nothing);
    if answer["more"] == true {
        shown.put("more", true);
        if let Some(next) = answer["next"].as_str() {
            shown.steps.go_on("--cursor", next, view);
        }
    }
    if let Some(first) = first {
        let first = typed(&first);
        let first = written(&first);
        match view {
            Some(_) => shown.steps.offer(&["list", "show", &first], view),
            None => shown.steps.offer(&["list", "show", &first, "--all"], None),
        }
    }
    if view.is_some() {
        shown.steps.offer(&["list", "add", NAME, "--by", IDENTITY], view);
    }
}

/// The lines of what a change of a list did, as `change-list` answers it.
pub(super) fn change_parts(answer: &Value) -> Vec<(&'static str, Value)> {
    let mut parts = vec![];
    match answer["name"].as_str() {
        Some(name) => {
            parts.push(("list", answer["list"].clone()));
            parts.push(("name", name.into()));
        }
        None => parts.push(("list", who(answer, &answer["list"]))),
    }
    if !answer["from"].is_null() {
        parts.push(("from", who(answer, &answer["from"])));
    }
    for part in ["added", "moved", "removed"] {
        let rows: Vec<Value> = each(answer, part)
            .map(|one| {
                let mut found = row([("item", one["item"].clone()), ("name", name_of(answer, &one["item"]))]);
                if part == "added" && each(answer, "added").any(|one| one["new"] == true) {
                    found.insert("new".into(), one["new"].clone());
                }
                Value::Object(found)
            })
            .collect();
        if !rows.is_empty() {
            parts.push((part, rows.into()));
        }
    }
    if !answer["removal"].is_null() {
        parts.push(("removal", answer["removal"].clone()));
    }
    parts
}

fn connecting(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let to = text(&how.request["connects"][0]["to"]);
    let view = how.request["asked"]["view"].as_str();
    let mut items = vec![];
    let mut nexts = vec![];
    let (mut more, mut dropped) = (false, false);
    for scope in each(answer, "answers") {
        more |= scope["more"] == true;
        dropped |= scope["history_dropped"] == true;
        nexts.extend(scope["next"].as_str());
        for one in each(scope, "datums") {
            let (said, marks) = says(one, how);
            let mut item = row([
                ("id", one["id"].clone()),
                (
                    "roles",
                    joined(one["all_roles"][0].as_array().into_iter().flatten()).into(),
                ),
                ("says", said),
                ("marks", marks.join("; ").into()),
            ]);
            if !scope["scope"].is_null() {
                item.insert("scope".into(), scope["scope"].clone());
            }
            items.push(item);
        }
    }
    let first = items.first().map(|item| text(&item["id"]));
    shown.list("datums", filled(items, &["marks"]), &format!("0 datums connect {to}"));
    if dropped {
        shown.put("history_dropped", true);
    }
    if more {
        shown.put("more", true);
        for next in nexts {
            shown.steps.go_on("--cursor", next, view);
        }
    }
    if let Some(first) = first {
        shown.steps.offer(&["datum", "show", &first], view);
    }
}

/// The rows that a match of words gives, each with what the next command shows. A match that leads to datums lists
/// those that no other match lists, each with its aliases that hold the words (R1005).
fn said(answer: &Value, one: &Value, texts: &Texts) -> Vec<(Map<String, Value>, Value)> {
    let of = |role: &str| &one["connects"][role][0];
    let is_fact = !of("subject").is_null() && !of("field").is_null();
    let thing = if is_fact { of("subject") } else { &one["id"] };
    let name = |id: &Value| name_of(answer, id);
    let own = |lead: Option<&Value>| {
        let mut item = row([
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
            ("text", texts.cut(one["content"].clone())),
            ("by", who(answer, &one["recording"]["by"])),
            ("recorded_at", one["recording"]["recorded_at"].clone()),
            ("marks", marks(one).join("; ").into()),
        ]);
        let Some(lead) = lead else {
            item.insert("alias".into(), Value::Null);
            return (item, thing.clone());
        };
        let datum = &lead["datum"];
        // The match is of a datum that was merged into the one that is listed.
        if is_fact && datum != of("subject") {
            item.insert("thing".into(), who(answer, datum));
        } else if !is_fact && *datum != one["id"] {
            item.insert("id".into(), datum.clone());
            item.insert("thing".into(), name(datum));
        }
        item.insert("alias".into(), aliases_of(lead));
        (item, datum.clone())
    };
    let Some(leads) = one["leads_to"].as_array() else {
        return vec![own(None)];
    };
    let listed = leads.iter().filter(|lead| lead["listed"] == true);
    listed
        .map(|lead| {
            let datum = &lead["datum"];
            // The match only holds the text of an alias, so the datum that it leads to is listed for it.
            let is_alias_text = !is_fact && *datum != one["id"] && each(lead, "aliases").any(|a| *a == one["content"]);
            if !is_alias_text {
                return own(Some(lead));
            }
            let item = row([
                ("id", datum.clone()),
                ("thing", name(datum)),
                ("field", Value::Null),
                ("text", Value::Null),
                ("by", who(answer, &one["recording"]["by"])),
                ("recorded_at", one["recording"]["recorded_at"].clone()),
                ("marks", Value::Null),
                ("alias", aliases_of(lead)),
            ]);
            (item, datum.clone())
        })
        .collect()
}

/// The aliases of a datum that hold the words, on one line.
fn aliases_of(lead: &Value) -> Value {
    let all = joined(each(lead, "aliases"));
    if all.is_empty() {
        Value::Null
    } else {
        all.into()
    }
}

/// The datums that say some words. A fact is shown with the thing it is about.
fn words(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let asked = text(&how.request["words"]);
    let view = how.request["asked"]["view"].as_str();
    let mut items = vec![];
    let mut nexts = vec![];
    let (mut more, mut dropped, mut first) = (false, false, None);
    for scope in each(answer, "answers") {
        more |= scope["more"] == true;
        dropped |= scope["history_dropped"] == true;
        nexts.extend(scope["next"].as_str());
        for one in each(scope, "datums") {
            for (mut item, thing) in said(answer, one, how.texts) {
                first = first.or_else(|| thing.as_str().map(str::to_owned));
                if !scope["scope"].is_null() {
                    item.insert("scope".into(), scope["scope"].clone());
                }
                items.push(item);
            }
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
    shown.list(
        "datums",
        filled(items, &["thing", "field", "text", "marks", "alias"]),
        &none,
    );
    if dropped {
        shown.put("history_dropped", true);
    }
    if let Some(first) = first {
        shown
            .steps
            .offer(&["datum", "show", &written(&(how.leads)(&first))], view);
    }
    if more {
        shown.put("more", true);
        for next in nexts {
            shown.steps.go_on("--cursor", next, view);
        }
    }
}

fn alias(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let items: Vec<Value> = each(answer, "datums")
        .map(|id| json!({ "id": id, "name": name_of(answer, id) }))
        .collect();
    if let Some(first) = each(answer, "datums").next().and_then(Value::as_str) {
        shown
            .steps
            .offer(&["datum", "show", first], how.request["asked"]["view"].as_str());
    } else {
        let text = text(&how.request["alias"]);
        match how.request["asked"]["view"].as_str() {
            Some(view) if has_word(&text) => shown.steps.search(&text, view, false),
            _ => shown.steps.offer(&["log", "--all"], None),
        }
    }
    shown.list("datums", items, "0 datums have this alias");
}

fn named(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let items: Vec<Value> = each(answer, "datums")
        .map(|id| json!({ "id": id, "name": name_of(answer, id) }))
        .collect();
    if let Some(first) = each(answer, "datums").next().and_then(Value::as_str) {
        shown
            .steps
            .offer(&["datum", "show", first], how.request["asked"]["view"].as_str());
    }
    shown.list("datums", items, "0 datums have this name");
}

fn aliases(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let items: Vec<Value> = each(answer, "aliases")
        .map(|one| {
            let id = one["of"].clone();
            json!({ "alias": one["alias"], "datum": id, "name": name_of(answer, &id) })
        })
        .collect();
    shown.put("count", answer["count"].clone());
    if let Some(many) = answer["for_fields"].as_u64() {
        let what = if many == 1 {
            "alias that DNA made for a field"
        } else {
            "aliases that DNA made for fields"
        };
        shown.put("not_shown", format!("{many} {what}"));
    }
    shown.list("aliases", items, "0 aliases");
    if let Some(next) = answer["next"].as_str() {
        shown.put("more", true);
        shown
            .steps
            .go_on("--cursor", next, how.request["asked"]["view"].as_str());
    }
}

fn state(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let thing = text(&how.request["thing"]);
    let mut items = vec![];
    for state in each(answer, "state") {
        let in_scope = |item: &mut Map<String, Value>| {
            if !state["scope"].is_null() {
                item.insert("scope".into(), state["scope"].clone());
            }
        };
        let facts: Vec<&Value> = each(state, "facts").collect();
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
                how.texts.cut(fact["content"].clone()),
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
    shown.list(
        "state",
        filled(items, &["by", "fact", "marks"]),
        &format!("0 facts about {thing}"),
    );
    shown.steps.offer(
        &["datum", "show", &written(&(how.leads)(&thing))],
        how.request["asked"]["view"].as_str(),
    );
}

fn get(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let all: Vec<&Value> = each(answer, "datums").collect();
    let view = how.request["view"].as_str();
    if let [one] = all[..] {
        let (said, marks) = says(one, how);
        shown.put("id", one["id"].clone());
        shown.put("content", how.texts.cut(one["content"].clone()));
        if one["content"].is_null() && !said.is_null() {
            shown.put("text", said);
        }
        match one["connects"].as_object().filter(|all| !all.is_empty()) {
            Some(connects) => shown.put("connects", connects.clone()),
            None => shown.put("connects", "0 connections"),
        }
        if !marks.is_empty() {
            shown.put("marks", marks.join("; "));
        }
        // What connects a datum is asked in a view.
        if view.is_some() {
            shown
                .steps
                .offer(&["datum", "show", &written(&(how.leads)(&text(&one["id"])))], view);
        }
        return;
    }
    let items = all.iter().map(|one| {
        let (said, marks) = says(one, how);
        row([
            ("id", one["id"].clone()),
            ("says", said),
            ("connects", connections(one).into()),
            ("marks", marks.join("; ").into()),
        ])
    });
    let items: Vec<_> = items.collect();
    shown.list("datums", filled(items, &["marks"]), "0 datums were asked for");
}

/// The things and notes that were recorded last. What a thing is called and what it says are asked for with it.
fn newest(answer: &Value, shown: &mut Shown<'_>, how: &How<'_>) {
    let items: Vec<_> = each(answer, "datums")
        .map(|one| {
            let content = one["content"].clone();
            let name = field_of(answer, one, "dna:name", how.texts);
            let content = how.texts.cut(content);
            // A person is made with the name as the content too.
            let content = if content == name { Value::Null } else { content };
            let mut all = marks(one);
            all.extend(each(one, "state").flat_map(marks));
            all.sort();
            all.dedup();
            row([
                ("datum", one["id"].clone()),
                ("name", name),
                (
                    "says",
                    if content.is_null() {
                        field_of(answer, one, "dna:text", how.texts)
                    } else {
                        content
                    },
                ),
                ("by", who(answer, &one["recording"]["by"])),
                ("recorded_at", one["recording"]["recorded_at"].clone()),
                ("marks", all.join("; ").into()),
            ])
        })
        .collect();
    shown.list(
        "datums",
        filled(items, &["name", "says", "marks"]),
        "0 things and notes",
    );
    if answer["more"] == true {
        shown.put("more", true);
    }
}

fn derived(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let items: Vec<_> = each(answer, "answers")
        .map(|one| {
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
    shown.list("answers", filled(items, &["because", "marks"]), &none);
    if answer["history_dropped"] == true {
        shown.put("history_dropped", true);
    }
    let view = how.request["asked"]["view"].as_str();
    if answer["more"] == true {
        shown.put("more", true);
        if let Some(next) = answer["next"].as_str() {
            shown.steps.go_on("--after", next, view);
        }
    }
    if let Some(first) = first {
        shown.steps.offer(&["datum", "show", &first], view);
    }
}

/// Steps in columns (commands#R1370).
fn steps_of(answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let value = |one: &Value| how.texts.cut(log::said(answer, one));
    let items: Vec<_> = each(answer, "steps")
        .map(|one| {
            row([
                ("recorded_at", one["recorded_at"].clone()),
                ("by", who(answer, &one["by"])),
                ("did", one["did"].clone()),
                ("about", who(answer, &one["about"])),
                ("field", who(answer, &one["field"])),
                ("value", value(&one["value"])),
                ("was", value(&one["was"])),
                ("point", one["point"].clone()),
            ])
        })
        .collect();
    let (request, view) = (how.request, how.request["asked"]["view"].as_str());
    let is_all = view.is_none() || request["asked"]["all"] == true;
    let mut none = "0 steps".to_owned();
    if let Some(about) = request["about"].as_str() {
        none.push_str(&format!(" about {}", (how.typed)(about)));
    }
    if let Some(since) = request["since"].as_str() {
        none.push_str(&format!(" since {since}"));
    }
    let from = request["part"]["from"].as_str().filter(|from| is_identity(from));
    if let Some(from) = from {
        let way = if request["oldest_first"] == true {
            "after"
        } else {
            "before"
        };
        none.push_str(&format!(" {way} {from}"));
    }
    match view.filter(|_| !is_all) {
        Some(view) => none.push_str(&format!(" in {}", (how.typed)(view))),
        None => none.push_str(" in this store"),
    }
    let none = nothing_of(&request["asked"], how.typed, none);
    let first = each(answer, "steps").find_map(|one| one["about"].as_str());
    shown.list("steps", filled(items, &["about", "field", "value", "was"]), &none);
    if answer["more"] == true {
        shown.put(
            "more",
            match answer["looked_at"].as_u64() {
                Some(many) => json!(format!(
                    "DNA looked at {many} changes and stopped, so there may be more"
                )),
                None => json!(true),
            },
        );
        if let Some(next) = answer["next"].as_str() {
            shown.steps.go_on("--cursor", next, view);
        }
    }
    if answer["not_in_view"].as_u64().is_some_and(|many| many > 0) {
        shown.put("not_in_view", answer["not_in_view"].clone());
        shown.steps.widened(view);
    }
    if let Some(first) = first.filter(|_| shown.steps.is_empty()) {
        let words = match request["about"].is_null() {
            true => vec!["log", first],
            false => vec!["datum", "show", first],
        };
        let all = if is_all { &["--all"][..] } else { &[] };
        shown.steps.offer(&[words.as_slice(), all].concat(), view);
    }
}

fn changes(action: &str, answer: &Value, how: &How<'_>, shown: &mut Shown<'_>) {
    let items: Vec<_> = each(answer, "changes")
        .map(|one| {
            let held = each(one, "datums").map(|datum| datum["content"].clone());
            let said = held.filter(|content| !content.is_null()).collect();
            let gone = joined(each(one, "gone"));
            row([
                ("kind", one["kind"].clone()),
                ("point", one["point"].clone()),
                ("by", who(answer, &one["recording"]["by"])),
                ("count", one["count"].clone()),
                ("says", how.texts.cut(together(said))),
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
    shown.list("changes", filled(items, &["gone", "marks"]), &none);
    if !answer["point"].is_null() {
        shown.put("point", answer["point"].clone());
    }
    let view = how.request["view"].as_str();
    let point = answer["point"].as_str();
    if answer["more"] == true {
        shown.put("more", true);
        if let Some(point) = point {
            let flag = if action == "changes" { "--after" } else { "--before" };
            shown.steps.go_on(flag, point, view);
        }
    }
    let first = each(answer, "changes")
        .filter(|one| one["kind"] == "captured")
        .find_map(|one| one["datums"][0]["id"].as_str());
    if let Some(first) = first {
        shown.steps.offer(&["datum", "show", first], view);
    }
}
