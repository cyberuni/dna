//! Whether what was worked out from something still stands, and why not, in words that name what changed (reach#R1081).

use super::{
    links,
    names::Names,
    paging::Limit,
    run::{Cli, Stop},
};
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    rc::Rc,
};

/// How many reasons are told without `--limit all`.
const TOLD: usize = 3;
/// The longest value that is told as it is without `--limit all`.
const LONGEST: usize = 60;

/// What DNA says of one kept answer.
pub struct Report {
    /// The kept answer, by its identity.
    pub id: String,
    pub state: Value,
    pub because: Value,
}

/// What is told of one kept answer. Without a reason it is fresh.
#[derive(Clone, Default)]
pub struct Told {
    state: Value,
    because: Value,
    lines: Vec<Reason>,
}

/// A reason in words, short and whole.
#[derive(Clone)]
struct Reason {
    short: String,
    whole: String,
    /// The short words leave out values, so that the whole ones say more.
    leaves_out: bool,
}

/// The two states that are told, as a person reads them.
const STATES: [&str; 2] = ["stale", "unsure"];

/// The columns of a table for one that is no kept answer.
pub fn untold() -> [(&'static str, Value); 2] {
    STATES.map(|state| (state, "".into()))
}

impl Told {
    /// The state as a person reads it. Programs have `unknown` for `unsure`.
    fn state(&self) -> &str {
        match self.state.as_str() {
            Some("unknown") => "unsure",
            state => state.unwrap_or_default(),
        }
    }

    /// The columns `stale` and `unsure` of a table, of which one at most has words.
    pub fn columns(&self, cli: &Cli<'_>) -> [(&'static str, Value); 2] {
        STATES.map(|state| {
            (
                state,
                if state == self.state() {
                    self.words(cli)
                } else {
                    "".into()
                },
            )
        })
    }

    /// The first reasons, or all of them.
    fn words(&self, cli: &Cli<'_>) -> Value {
        if cli.out.limit == Some(Limit::All) {
            return Some(self.whole())
                .filter(|all| !all.is_null())
                .unwrap_or_else(|| "".into());
        }
        let told = || self.lines.iter().take(TOLD);
        let first: Vec<&str> = told().map(|one| one.short.as_str()).collect();
        let more = self.lines.len().saturating_sub(TOLD);
        let leaves_out = more > 0 || told().any(|one| one.leaves_out);
        if leaves_out {
            cli.out.leaves_out.set(true);
        }
        match (first.is_empty(), more) {
            (true, _) => "".into(),
            (false, 0) if leaves_out => format!("{}; --limit all shows all", first.join("; ")).into(),
            (false, 0) => first.join("; ").into(),
            (false, more) => format!("{}; and {more} more, --limit all shows all", first.join("; ")).into(),
        }
    }

    fn whole(&self) -> Value {
        let all: Vec<&str> = self.lines.iter().map(|one| one.whole.as_str()).collect();
        if all.is_empty() {
            return Value::Null;
        }
        all.join("; ").into()
    }

    /// Puts what JSON has of it into a row or an answer.
    pub fn put(&self, row: &mut Map<String, Value>) {
        for state in STATES {
            let words = if state == self.state() {
                self.whole()
            } else {
                Value::Null
            };
            row.insert(state.into(), words);
        }
        row.insert("state".into(), self.state().into());
        row.insert("because".into(), self.because.clone());
    }
}

/// Whether a datum is a kept answer (K38): it names what it was derived from, or takes the place of one that is kept.
pub fn is_kept(chain: &[Value]) -> bool {
    let sources = |one: &Value| one["connects"]["derived_from"].as_array().map_or(0, Vec::len);
    chain.iter().any(|one| sources(one) > 0)
}

/// Asks of each of these kept answers whether it stands. The settings name no world time.
pub fn of(names: &Names<'_>, asked: &Value, ids: &[String]) -> Result<HashMap<String, Told>, Stop> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let answer = names.ask(&json!({ "do": "fresh", "answers": ids, "asked": asked }))?;
    let reports = answer["answers"].as_array().into_iter().flatten();
    let reports: Vec<Report> = reports
        .zip(ids)
        .map(|(one, id)| Report {
            id: id.clone(),
            state: one["state"].clone(),
            because: one["because"].clone(),
        })
        .collect();
    Ok(ids.iter().cloned().zip(told(names, asked, reports)?).collect())
}

/// Says each report in words.
pub fn told(names: &Names<'_>, asked: &Value, reports: Vec<Report>) -> Result<Vec<Told>, Stop> {
    let mut known = Known::of(names, asked, &reports)?;
    reports
        .into_iter()
        .map(|report| {
            let lines = known.lines(&report)?;
            Ok(Told {
                state: report.state,
                because: report.because,
                lines,
            })
        })
        .collect()
}

fn content(value: &Value) -> String {
    match value {
        Value::Null => "nothing".to_owned(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// The datums that a fact links to as its value.
fn linked_to(fact: &Value) -> Vec<String> {
    match links::columns(fact).1 {
        Value::Array(all) => all.iter().filter_map(Value::as_str).map(str::to_owned).collect(),
        Value::String(id) => vec![id],
        _ => vec![],
    }
}

fn strings(all: &Value) -> impl Iterator<Item = &str> {
    all.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn each(all: &Value) -> impl Iterator<Item = &Value> {
    all.as_array().into_iter().flatten()
}

/// A value as it is told. Two are the same when they say the same, or link to the same, whatever they are called.
#[derive(Clone, Debug)]
struct Said {
    /// What tells it from another one: its kind, and what it says or links to.
    key: String,
    words: String,
    /// What is told beside the words when another value has the same words.
    is: Is,
    is_told_apart: bool,
}

#[derive(Clone, Debug)]
enum Is {
    Text,
    /// The identities that it links to.
    Links(String),
    Other,
}

impl Said {
    fn plain(words: String) -> Self {
        Said {
            key: format!("plain {words}"),
            words,
            is: Is::Other,
            is_told_apart: false,
        }
    }

    fn told(&self, cut: bool) -> String {
        let words = if cut { short(&self.words) } else { self.words.clone() };
        match &self.is {
            Is::Text if self.is_told_apart => format!("\"{words}\""),
            Is::Links(to) if self.is_told_apart => format!("{words} ({to})"),
            _ => words,
        }
    }
}

impl PartialEq for Said {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Said {}

impl std::hash::Hash for Said {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

/// Marks the values that are called the same as another one, among all that are told together.
fn tell_apart(all: &mut [&mut Vec<Said>]) {
    let mut called: HashMap<String, String> = HashMap::new();
    let mut alike: HashSet<String> = HashSet::new();
    for one in all.iter().flat_map(|some| some.iter()) {
        let known = called.entry(one.words.clone()).or_insert_with(|| one.key.clone());
        if *known != one.key {
            alike.insert(one.words.clone());
        }
    }
    for one in all.iter_mut().flat_map(|some| some.iter_mut()) {
        one.is_told_apart = alike.contains(&one.words);
    }
}

/// A field of a thing in some scopes, of which the values are told together. Without a scope it is what belongs to none.
type Field = (String, String, Vec<String>);

/// The datums that the reports name, with their names.
struct Known<'n, 'a> {
    names: &'n Names<'a>,
    asked: &'n Value,
    datums: HashMap<String, Value>,
    called: Value,
    /// What held in a field at a point, or holds now, asked once.
    held: HashMap<(Field, Option<Point>), Option<Rc<Held>>>,
    /// What holds now in a field, apart by whether it was said at a point already, worked out once.
    apart: HashMap<(Field, Point), Option<Rc<Apart>>>,
    /// The first datum that was linked to of each that were merged, for one that has the name of another.
    same: HashMap<String, String>,
    /// The datums that were linked to, in the order in which they were seen, and their names.
    linked: HashMap<String, usize>,
    linked_names: HashSet<String>,
}

/// When something was read: the last recording that was read, or a time, and the time then.
type Point = (String, String);

/// What holds in a field, in words.
struct Held {
    /// Each fact with its value.
    facts: Vec<(String, Said)>,
    /// What a field that is read as a sum gives in the place of its facts.
    total: Option<String>,
}

impl Held {
    fn has(&self, fact: &str) -> bool {
        self.facts.iter().any(|(id, _)| id == fact)
    }

    /// Each value once, without the facts that are left out.
    fn without(&self, left_out: &[&str]) -> Vec<Said> {
        let left_out: HashSet<&str> = left_out.iter().copied().collect();
        let facts = self.facts.iter().filter(|(id, _)| !left_out.contains(id.as_str()));
        each_once(facts.map(|(_, value)| value))
    }

    fn told(&self) -> Vec<Said> {
        self.total
            .clone()
            .map_or_else(|| self.without(&[]), |total| vec![Said::plain(total)])
    }
}

/// The values that hold now in a field, each once, apart by whether one said the same at a point.
struct Apart {
    before: Vec<Said>,
    is_before: HashSet<Said>,
    new: Vec<Said>,
    /// The values of the facts that did not hold at that point.
    said_since: HashSet<Said>,
}

fn each_once<'v>(values: impl Iterator<Item = &'v Said>) -> Vec<Said> {
    let mut seen = HashSet::new();
    values.filter(|value| seen.insert(*value)).cloned().collect()
}

/// One reason in words: the thing that it is about, and the words, short and whole.
struct Line {
    thing: String,
    /// The words name the thing already.
    is_named: bool,
    short: String,
    whole: String,
    leaves_out: bool,
}

impl<'n, 'a> Known<'n, 'a> {
    fn of(names: &'n Names<'a>, asked: &'n Value, reports: &[Report]) -> Result<Self, Stop> {
        let mut ids: Vec<&str> = reports
            .iter()
            .filter(|report| each(&report.because).next().is_some())
            .map(|report| report.id.as_str())
            .collect();
        for because in reports.iter().flat_map(|report| each(&report.because)) {
            ids.extend(because["source"].as_str());
            ids.extend(strings(&because["was"]));
            ids.extend(strings(&because["now"]));
            for total in each(&because["totals"]) {
                ids.extend(total["thing"].as_str());
                ids.extend(total["field"].as_str());
            }
        }
        ids.sort_unstable();
        ids.dedup();
        let mut known = Known {
            names,
            asked,
            datums: HashMap::new(),
            called: json!({ "names": {} }),
            held: HashMap::new(),
            apart: HashMap::new(),
            same: HashMap::new(),
            linked: HashMap::new(),
            linked_names: HashSet::new(),
        };
        if !ids.is_empty() {
            known.look_up(&ids)?;
            known.look_up_places(reports)?;
        }
        Ok(known)
    }

    /// Looks up what has no name and is told by other datums: a place in a list, and the list and the member of that place.
    fn look_up_places(&mut self, reports: &[Report]) -> Result<(), Stop> {
        let sources = reports.iter().flat_map(|report| each(&report.because));
        let sources = sources.filter_map(|reason| reason["source"].as_str());
        let about =
            sources.filter_map(|source| self.connects(source, "subject").or_else(|| self.connects(source, "of")));
        self.look_up_unnamed(about.map(str::to_owned).collect())?;
        let places = self.datums.keys().filter_map(|id| self.place(id));
        let ends = places.flat_map(|(member, set)| [member.to_owned(), set.to_owned()]);
        self.look_up_unnamed(ends.collect())
    }

    fn look_up_unnamed(&mut self, mut ids: Vec<String>) -> Result<(), Stop> {
        ids.retain(|id| !self.has_name(id) && !self.datums.contains_key(id));
        ids.sort_unstable();
        ids.dedup();
        match ids.is_empty() {
            true => Ok(()),
            false => self.look_up(&ids.iter().map(String::as_str).collect::<Vec<_>>()),
        }
    }

    fn look_up(&mut self, ids: &[&str]) -> Result<(), Stop> {
        let mut request = json!({ "do": "get", "ids": ids, "view": self.asked["view"] });
        if !self.asked["view"].is_null() {
            request["takes_over"] = json!(["claimed_in"]);
        }
        let mut got = self.names.ask(&request)?;
        self.learn(&got);
        self.learn_links(each(&got["datums"]))?;
        for one in got["datums"].as_array_mut().into_iter().flatten() {
            let id = one["id"].as_str().unwrap_or_default().to_owned();
            self.datums.insert(id, one.take());
        }
        Ok(())
    }

    /// Keeps the names that an answer gives.
    fn learn(&mut self, answer: &Value) {
        if let (Some(names), Some(named)) = (self.called["names"].as_object_mut(), answer["names"].as_object()) {
            for (id, name) in named {
                names.entry(id).or_insert_with(|| name.clone());
            }
        }
    }

    /// Finds out of a datum that these link to, and that is called as another one, whether it was merged with it.
    fn learn_links<'v>(&mut self, facts: impl Iterator<Item = &'v Value>) -> Result<(), Stop> {
        let mut alike = vec![];
        for id in facts.flat_map(linked_to) {
            if self.linked.contains_key(&id) {
                continue;
            }
            self.linked.insert(id.clone(), self.linked.len());
            if !self.linked_names.insert(self.name(&id)) {
                alike.push(id);
            }
        }
        if alike.is_empty() || self.asked["view"].is_null() {
            return Ok(());
        }
        let got = self
            .names
            .ask(&json!({ "do": "get", "ids": alike, "view": self.asked["view"] }))?;
        for one in each(&got["datums"]) {
            let id = one["id"].as_str().unwrap_or_default();
            // Of those that were merged, the one that was seen first stands for all.
            let merged = strings(&one["merged_with"]).chain([id]);
            let first = merged.filter_map(|one| Some((self.linked.get(one)?, one))).min();
            if let Some((_, first)) = first.filter(|(_, first)| *first != id) {
                self.same.insert(id.to_owned(), first.to_owned());
            }
        }
        Ok(())
    }

    fn has_name(&self, id: &str) -> bool {
        self.called["names"][id].is_string()
    }

    /// The member and the set of a membership.
    fn place(&self, id: &str) -> Option<(&str, &str)> {
        self.connects(id, "member").zip(self.connects(id, "set"))
    }

    /// Whether it was erased and DNA has no name for it any more. One of which only the content was erased can have a name
    /// still. It is told by that name then, and so is what changes in its fields.
    fn is_nameless(&self, id: &str) -> bool {
        !self.has_name(id) && self.datums.get(id).is_some_and(|one| one["gone"] == "erased")
    }

    /// The end of a place in a list by its name, or in words when it was erased.
    fn end(&self, id: &str, what: &str) -> String {
        match self.is_nameless(id) {
            true => format!("a {what} that was erased"),
            false => self.name(id),
        }
    }

    /// A place in a list has no name, so its member and its list are named.
    fn place_name(&self, id: &str) -> Option<String> {
        let (member, set) = self.place(id)?;
        Some(format!("{} in {}", self.end(member, "member"), self.end(set, "list")))
    }

    /// What a datum is called: by its name or what it says, or else by its identity.
    fn name(&self, id: &str) -> String {
        self.called["names"][id].as_str().unwrap_or(id).to_owned()
    }

    fn connects(&self, id: &str, role: &str) -> Option<&str> {
        self.datums.get(id)?["connects"][role][0].as_str()
    }

    /// The field that a fact is in.
    fn field_of(&self, id: &str) -> Option<Field> {
        let one = self.datums.get(id)?;
        // A fact that replaced another can have the scope of that one.
        let own = strings(&one["connects"]["claimed_in"]).chain(strings(&one["takes_over"]["claimed_in"]));
        let mut scopes: Vec<String> = own.map(str::to_owned).collect();
        scopes.sort_unstable();
        scopes.dedup();
        Some((
            self.connects(id, "subject")?.to_owned(),
            self.connects(id, "field")?.to_owned(),
            scopes,
        ))
    }

    /// The value of a fact in words.
    fn value(&self, fact: &Value) -> String {
        self.said(fact).words
    }

    fn said(&self, fact: &Value) -> Said {
        let linked = linked_to(fact);
        let (key, words, is) = if !linked.is_empty() {
            let mut same: Vec<&String> = linked.iter().map(|id| self.same.get(id).unwrap_or(id)).collect();
            same.sort_unstable();
            let names: Vec<String> = linked.iter().map(|id| self.name(id)).collect();
            (json!(["link", same]), names.join(" / "), Is::Links(linked.join(" / ")))
        } else {
            match links::columns(fact).0 {
                Value::Null => (Value::Null, "something that was erased".to_owned(), Is::Other),
                Value::String(text) => (json!(["text", text]), text, Is::Text),
                other => (json!(["value", other]), other.to_string(), Is::Other),
            }
        };
        Said {
            key: key.to_string(),
            words,
            is,
            is_told_apart: false,
        }
    }

    fn values(&self, facts: &[&str]) -> Vec<Said> {
        let all: Vec<Said> = facts
            .iter()
            .filter_map(|fact| self.datums.get(*fact))
            .map(|one| self.said(one))
            .collect();
        each_once(all.iter())
    }

    /// Asks for a field at a point, or for now. `None` when it cannot be asked: it only adds to what is told.
    fn state(&mut self, field: &Field, point: Option<&Point>, planned_too: bool) -> Option<Value> {
        let mut asked = self.asked.clone();
        asked["scopes"] = match field.2.is_empty() {
            true => json!([null]),
            false => json!(field.2),
        };
        let mut request = json!({ "do": "state", "thing": field.0, "field": field.1, "asked": asked });
        if planned_too {
            request["planned_too"] = true.into();
        }
        if let Some((recorded_by, at)) = point {
            request["asked"]["recorded_by"] = json!(recorded_by);
            request["asked"]["at"] = json!(at);
        }
        let mut answer = self.names.ask(&request);
        if answer.is_err() && point.is_some() {
            // A scope with its own timeline has no place for a date. Without one, its last point counts.
            request["asked"]["at"] = Value::Null;
            answer = self.names.ask(&request);
        }
        let answer = answer.ok()?;
        self.learn(&answer);
        let facts = each(&answer["state"]).flat_map(|one| each(&one["facts"]).chain(each(&one["others"])));
        self.learn_links(facts).ok()?;
        Some(answer)
    }

    fn held_at(&mut self, field: &Field, point: Option<&Point>) -> Option<Rc<Held>> {
        let key = (field.clone(), point.cloned());
        if let Some(known) = self.held.get(&key) {
            return known.clone();
        }
        let held = self.state(field, point, false).map(|answer| {
            let facts = each(&answer["state"]).flat_map(|one| each(&one["facts"]));
            let facts = facts.map(|one| (one["id"].as_str().unwrap_or_default().to_owned(), self.said(one)));
            // A sum of what is no number has no total.
            let is_sum = |one: &&Value| one.get("total").or(one.get("no_total_because_of")).is_some();
            let totals = each(&answer["state"]).filter(is_sum);
            let totals: Vec<String> = totals.map(|one| content(&one["total"])).collect();
            Rc::new(Held {
                facts: facts.collect(),
                total: (!totals.is_empty()).then(|| totals.join(" / ")),
            })
        });
        self.held.insert(key, held.clone());
        held
    }

    /// The values that hold now in a field, apart by whether some fact said the same at a point. `now` are the facts that
    /// hold, which are the same for each text that rests on a fact of this field.
    fn apart(&mut self, field: &Field, point: &Point, now: &[&str]) -> Option<Rc<Apart>> {
        let key = (field.clone(), point.clone());
        if let Some(known) = self.apart.get(&key) {
            return known.clone();
        }
        let apart = self.held_at(field, Some(point)).map(|then| {
            let is_before: HashSet<Said> = then.facts.iter().map(|(_, value)| value.clone()).collect();
            let held: HashSet<&str> = then.facts.iter().map(|(id, _)| id.as_str()).collect();
            let since: Vec<&str> = now.iter().copied().filter(|id| !held.contains(id)).collect();
            let (before, new) = self
                .values(now)
                .into_iter()
                .partition(|value| is_before.contains(value));
            Rc::new(Apart {
                before,
                is_before,
                new,
                said_since: self.values(&since).into_iter().collect(),
            })
        });
        self.apart.insert(key, apart.clone());
        apart
    }

    /// The words for a fact that did not hold yet when it was read, or nothing when it did.
    fn plan(&mut self, source: &str, field: &Field, point: &Point) -> Result<Option<Line>, Stop> {
        let then = self.held_at(field, Some(point));
        if then.is_none_or(|then| then.has(source)) {
            return Ok(None);
        }
        let answer = self.state(field, Some(point), true).unwrap_or_default();
        let mut planned = each(&answer["state"]).flat_map(|one| each(&one["others"]));
        if !planned.any(|one| one["id"] == *source) {
            return Ok(None);
        }
        let asked = json!({ "do": "holding", "datums": [source], "asked": self.asked });
        let place = self.names.ask(&asked)?;
        let place: Vec<&str> = strings(&place["holding"][0]["now"])
            .filter(|id| *id != source)
            .collect();
        self.look_up(&place)?;
        let (mut plan, mut now) = (self.values(&[source]), self.values(&place));
        let name = self.name(&field.1);
        let became = match (place.is_empty(), plan == now) {
            (true, _) => {
                now = self.held_at(field, None).map(|held| held.told()).unwrap_or_default();
                (plan == now).then_some("the plan is gone")
            }
            (false, true) => Some(self.what_became_of_a_plan(source, field, &place)),
            (false, false) => None,
        };
        tell_apart(&mut [&mut plan, &mut now]);
        let words = |cut: bool| match became {
            Some(became) if place.is_empty() => format!("{name} is {}, and {became}", joined(&plan, cut)),
            Some(became) => format!("{name} was to be {}, and {became}", joined(&plan, cut)),
            None => format!("{name} was to be {}, now {}", joined(&plan, cut), joined(&now, cut)),
        };
        Ok(Some(Line {
            thing: field.0.clone(),
            is_named: false,
            leaves_out: now.len() > TOLD,
            short: words(true),
            whole: words(false),
        }))
    }

    /// What became of a plan when what took its place says the same.
    fn what_became_of_a_plan(&mut self, source: &str, field: &Field, place: &[&str]) -> &'static str {
        let start = |id: &str| self.connects(id, "starts_at").map(|start| self.name(start));
        if place.iter().all(|one| start(one) == start(source)) {
            return "was said again";
        }
        let now = self.held_at(field, None);
        match now.is_some_and(|now| place.iter().all(|one| now.has(one))) {
            true => "holds already",
            false => "is planned for another day",
        }
    }

    /// The words for a fact of a field that is read as a sum: a sum gives its total and not its facts (ask#R218).
    fn summed(&mut self, field: &Field, point: &Point) -> Option<Line> {
        let was = self.held_at(field, Some(point))?.total.clone()?;
        let now = self.held_at(field, None)?;
        let now = joined(&now.told(), false);
        let words = match was == now {
            true if was == content(&Value::Null) => "still has no total, and a fact about it is gone".to_owned(),
            true => format!("is {now} still, and a fact about it is gone"),
            false => format!("was {was}, now {now}"),
        };
        Some(self.line(&field.0, &field.1, |_| words.clone(), ""))
    }

    /// When the sources of a text were read: the last recording that was read, and the time. A text that took the place of
    /// another without sources of its own has those of the other, as of then (R815).
    fn read_at(&self, text: &str) -> Result<Option<Point>, Stop> {
        let got = |id: &str| -> Result<Value, Stop> {
            if let Some(known) = self.datums.get(id) {
                return Ok(known.clone());
            }
            let mut got = self
                .names
                .ask(&json!({ "do": "get", "ids": [id], "view": self.asked["view"] }))?;
            Ok(got["datums"][0].take())
        };
        let (mut at, mut seen) = (text.to_owned(), HashSet::new());
        while seen.insert(at.clone()) {
            let one = got(&at)?;
            let connects = |role: &str| one["connects"][role][0].as_str().map(str::to_owned);
            if connects("derived_from").is_none() {
                match connects("replaces") {
                    Some(replaced) => at = replaced,
                    None => return Ok(None),
                }
                continue;
            }
            let time = |one: &Value| one["recording"]["at"].as_str().map(str::to_owned);
            let Some(named) = connects("seen_at") else {
                // All that was recorded together has one recording, so what is asked at it is asked once.
                let recording = one["recording"]["id"].as_str().unwrap_or(&at).to_owned();
                return Ok(time(&one).map(|time| (recording, time)));
            };
            // What is named is a recording, or a time in words.
            let point = got(&named)?;
            let is_recording = point["recording"]["id"] == *named;
            return Ok(match point["content"].as_str().filter(|_| !is_recording) {
                Some(words) => Some((words.to_owned(), words.to_owned())),
                None => time(&point).map(|time| (named, time)),
            });
        }
        Ok(None)
    }

    /// The reasons in words, each once.
    fn lines(&mut self, report: &Report) -> Result<Vec<Reason>, Stop> {
        let mut all: Vec<Line> = vec![];
        let is_unknown = report.state == "unknown";
        // What the text itself is about needs no name, as the text stands beside it.
        let own = self.connects(&report.id, "subject").unwrap_or(&report.id).to_owned();
        for reason in each(&report.because) {
            all.extend(self.reason(reason, is_unknown, &own, &report.id)?);
        }
        // Of a thing that was erased and has no name left, or of a place in a list with one, nothing else is told.
        let erased = each(&report.because).filter(|reason| reason["cause"] == "erased");
        let erased: HashSet<&str> = erased.flat_map(|reason| strings(&reason["was"])).collect();
        let was: HashSet<&str> = each(&report.because)
            .flat_map(|reason| strings(&reason["was"]))
            .collect();
        let is_left_out = |thing: &str| {
            let is_told = |end: &str| was.contains(end) && self.is_nameless(end);
            let ends = self.place(thing);
            erased.contains(thing) && self.is_nameless(thing)
                || ends.is_some_and(|(member, set)| is_told(member) || is_told(set))
        };
        all.retain(|line| line.is_named || !is_left_out(&line.thing));
        let things: HashSet<&str> = all.iter().map(|line| line.thing.as_str()).collect();
        let is_own = things.iter().all(|thing| *thing == own);
        let mut lines: Vec<Reason> = vec![];
        for line in &all {
            let with = |words: &str, long: bool| match is_own || line.is_named {
                true => words.to_owned(),
                false => {
                    let name = self.name_or_label(&line.thing);
                    format!("{}: {words}", if long { name } else { short(&name) })
                }
            };
            let line = Reason {
                short: with(&line.short, false),
                whole: with(&line.whole, true),
                leaves_out: line.leaves_out,
            };
            if !lines.iter().any(|one| one.whole == line.whole) {
                lines.push(line);
            }
        }
        Ok(lines)
    }

    fn reason(&mut self, reason: &Value, is_unknown: bool, own: &str, text: &str) -> Result<Vec<Line>, Stop> {
        let source = reason["source"].as_str().unwrap_or_default();
        // A fact, or a reading, is about another datum than itself.
        let about = self.connects(source, "subject").or_else(|| self.connects(source, "of"));
        let about = about.unwrap_or(source).to_owned();
        let (was, now): (Vec<&str>, Vec<&str>) = (strings(&reason["was"]).collect(), strings(&reason["now"]).collect());
        let said = |thing: &str, words: String| Line {
            thing: thing.to_owned(),
            is_named: false,
            leaves_out: false,
            short: words.clone(),
            whole: words,
        };
        Ok(match reason["cause"].as_str().unwrap_or_default() {
            "erased" => was
                .iter()
                .map(|one| match self.field_of(one) {
                    Some((thing, field, _)) => said(&thing, format!("{} was erased", self.name(&field))),
                    None if *one == source => Line {
                        is_named: *one == about,
                        ..said(&about, format!("{} was erased", self.told(one)))
                    },
                    None => said(&about, format!("the value {one} was erased")),
                })
                .collect(),
            "in-doubt" => now
                .iter()
                .map(|one| match self.field_of(one) {
                    Some((thing, field, _)) => {
                        let value = self.datums.get(*one).map(|one| self.value(one)).unwrap_or_default();
                        self.line(&thing, &field, |value| format!("{value} is in doubt"), &value)
                    }
                    None => Line {
                        is_named: *one == about,
                        ..said(&about, format!("{} is in doubt", self.told(one)))
                    },
                })
                .collect(),
            "derived" => now
                .iter()
                .map(|one| {
                    let (thing, name) = match self.field_of(one) {
                        Some((thing, field, _)) => (thing, self.name(&field)),
                        None => ((*one).to_owned(), self.told(one)),
                    };
                    let state = if is_unknown { "unsure" } else { "stale" };
                    let words = format!("{name} is {state} itself");
                    Line {
                        is_named: thing == *one,
                        ..said(&thing, words)
                    }
                })
                .collect(),
            "cannot-tell" => {
                let of_another = self.connects(source, "subject").is_some_and(|thing| thing != own);
                let name = match of_another {
                    true => format!("{} of {}", self.told(source), short(&self.name_or_label(&about))),
                    false => self.told(source),
                };
                vec![Line {
                    is_named: true,
                    ..said(&about, why(&reason["why"], &name))
                }]
            }
            cause => {
                let sides = (&was[..], &now[..]);
                self.differs(source, &about, (cause == "corrected", text), sides, &reason["totals"])?
            }
        })
    }

    /// What is called by a name has that name, and anything else is told by what it says.
    fn name_or_label(&self, id: &str) -> String {
        match self.has_name(id) {
            true => self.name(id),
            false => self.label(id),
        }
    }

    /// A datum in the words of a reason.
    fn told(&self, id: &str) -> String {
        short(&self.label(id))
    }

    /// A datum by its name. A fact is told by its field and value, and a reading by what it is of.
    fn label(&self, id: &str) -> String {
        if let (Some((_, field, _)), Some(fact)) = (self.field_of(id), self.datums.get(id)) {
            return format!("{} {}", self.name(&field), self.value(fact));
        }
        if let Some(place) = self.place_name(id) {
            return place;
        }
        match self.connects(id, "of") {
            Some(of) => format!("a reading of {}", self.place_name(of).unwrap_or_else(|| self.name(of))),
            None => self.name(id),
        }
    }

    /// A line that says something of a value of a field, which is cut only where it is told short.
    fn line(&self, thing: &str, field: &str, words: impl Fn(&str) -> String, value: &str) -> Line {
        let field = self.name(field);
        Line {
            thing: thing.to_owned(),
            is_named: false,
            leaves_out: false,
            short: format!("{field} {}", words(&short(value))),
            whole: format!("{field} {}", words(value)),
        }
    }

    /// What was given only then, and what is given only now.
    fn differs(
        &mut self,
        source: &str,
        about: &str,
        (is_corrected, text): (bool, &str),
        (was, now): (&[&str], &[&str]),
        totals: &Value,
    ) -> Result<Vec<Line>, Stop> {
        let mut lines = vec![];
        let mut summed = HashSet::new();
        for total in each(totals) {
            let of = |part: &str| total[part].as_str().unwrap_or_default().to_owned();
            let field = (of("thing"), of("field"));
            let words = format!("was {}, now {}", content(&total["was"]), content(&total["now"]));
            lines.push(self.line(&field.0, &field.1, |_| words.clone(), ""));
            summed.insert(field);
        }
        // The facts of one field are told together, in the order of the fields.
        let mut fields: BTreeMap<Field, (Vec<&str>, Vec<&str>)> = BTreeMap::new();
        let (mut gone, mut new) = (vec![], vec![]);
        // Then `now` has all that holds in the field of the source, also what is said of a thing that it was merged with.
        let gave_way = self.field_of(source).filter(|_| was.contains(&source));
        for (all, is_now) in [(was, false), (now, true)] {
            for one in all {
                let field = self.field_of(one);
                let field = field.map(|field| gave_way.clone().unwrap_or(field));
                match (field, is_now) {
                    (Some(field), false) => fields.entry(field).or_default().0.push(one),
                    (Some(field), true) => fields.entry(field).or_default().1.push(one),
                    (None, false) => gone.push(*one),
                    (None, true) => new.push(*one),
                }
            }
        }
        let point = match gave_way {
            Some(_) => self.read_at(text)?,
            None => None,
        };
        for (field, (was, now)) in fields {
            if summed.contains(&(field.0.clone(), field.1.clone())) {
                continue;
            }
            if let Some(point) = &point {
                if let Some(line) = self.plan(source, &field, point)? {
                    lines.push(line);
                    continue;
                }
                if let Some(line) = self.summed(&field, point) {
                    lines.push(line);
                    continue;
                }
                // It was over already when it was read, or its author did not count.
                let held = self.held_at(&field, Some(point));
                if is_corrected && held.is_some_and(|held| !held.has(source)) {
                    lines.push(self.other(source, about, source, Turn::Corrected));
                    continue;
                }
            }
            let gone = self.values(&was);
            let name = self.name(&field.1);
            let apart = point.as_ref().and_then(|point| self.apart(&field, point, &now));
            let (mut sides, is_said_again) = match apart {
                Some(apart) => {
                    let is_said_again = gone.iter().any(|value| apart.said_since.contains(value));
                    (Sides::beside(&apart, gone), is_said_again)
                }
                None => {
                    // What held then and holds now is in neither list.
                    let held = self.held_at(&field, None);
                    let beside = held.map(|held| held.without(&now)).unwrap_or_default();
                    (Sides::of(beside, gone, self.values(&now)), !now.is_empty())
                }
            };
            tell_apart(&mut [&mut sides.still, &mut sides.gone, &mut sides.new]);
            if sides.gone.is_empty() && sides.new.is_empty() {
                let why = match (is_said_again, was.len()) {
                    (true, _) => "was said again".to_owned(),
                    (false, 1) => "a fact that said so is gone".to_owned(),
                    (false, gone) => format!("{gone} facts that said so are gone"),
                };
                let words = |cut: bool| format!("{name} is {} still, and {why}", joined(&sides.still, cut));
                lines.push(Line {
                    thing: field.0,
                    is_named: false,
                    leaves_out: sides.still.len() > TOLD,
                    short: words(true),
                    whole: words(false),
                });
                continue;
            }
            let (short, leaves_out) = sides.told(true);
            let (whole, _) = sides.told(false);
            lines.push(Line {
                thing: field.0,
                is_named: false,
                leaves_out,
                short: format!("{name}{short}"),
                whole: format!("{name}{whole}"),
            });
        }
        // What is there at both moments, such as a member at another place, is told once.
        for one in &gone {
            let is_moved = new.iter().any(|other| self.is_same_member(one, other));
            if !is_moved {
                lines.push(self.other(
                    source,
                    about,
                    one,
                    if is_corrected { Turn::Corrected } else { Turn::Gone },
                ));
            }
        }
        for one in new.iter().filter(|_| !is_corrected) {
            let is_moved = gone.iter().any(|other| self.is_same_member(one, other));
            lines.push(self.other(source, about, one, if is_moved { Turn::Moved } else { Turn::New }));
        }
        if lines.is_empty() {
            // What was given then and cannot be read any more.
            lines.push(self.other(source, about, source, Turn::Other));
        }
        Ok(lines)
    }

    /// The words for the list or the member of a place that a source tells of, when it was erased.
    fn erased_end(&self, source: &str, one: &str) -> Option<String> {
        if !self.is_nameless(one) {
            return None;
        }
        // What the source is about is followed to a place in a list. What is said of others can be a long chain.
        let (mut at, mut seen) = (source, HashSet::new());
        while seen.insert(at) {
            if let Some((member, set)) = self.place(at) {
                return match (set == one, member == one) {
                    (true, _) => Some("a list was erased".into()),
                    (_, true) if self.is_nameless(set) => Some("a member was erased".into()),
                    (_, true) => Some(format!("a member of {} was erased", short(&self.name(set)))),
                    _ => None,
                };
            }
            at = self.connects(at, "subject").or_else(|| self.connects(at, "of"))?;
        }
        None
    }

    fn is_same_member(&self, one: &str, other: &str) -> bool {
        let of = |id: &str| {
            (
                self.connects(id, "set").map(str::to_owned),
                self.connects(id, "member").map(str::to_owned),
            )
        };
        let (one, other) = (of(one), of(other));
        one.0.is_some() && one == other
    }

    /// A datum that is no fact and is new there, or there no more.
    fn other(&self, source: &str, about: &str, one: &str, turn: Turn) -> Line {
        if let (Some(set), Some(member)) = (self.connects(one, "set"), self.connects(one, "member")) {
            let words = |set: &str, member: &str| match turn {
                Turn::New => format!("{member} is new in {set}"),
                Turn::Gone => format!("{member} is no longer in {set}"),
                Turn::Moved => format!("{member} has another place in {set}"),
                Turn::Corrected => format!("that {member} is in {set} was corrected"),
                Turn::Other => format!("{member} in {set} changed"),
            };
            return Line {
                thing: set.to_owned(),
                is_named: true,
                leaves_out: false,
                short: words(&short(&self.end(set, "list")), &short(&self.end(member, "member"))),
                whole: words(&self.end(set, "list"), &self.end(member, "member")),
            };
        }
        let is_removed = self.datums.get(one).is_some_and(|one| !one["removed_by"][0].is_null());
        let words = |name: &str| match turn {
            Turn::New if one == source => format!("{name} holds only now"),
            Turn::New => format!("{name} is new there"),
            Turn::Gone if is_removed => format!("{name} was removed"),
            Turn::Gone if one == source => format!("{name} holds no longer"),
            Turn::Gone => format!("{name} is no longer there"),
            Turn::Corrected => format!("{name} was corrected"),
            Turn::Moved | Turn::Other => format!("{name} changed"),
        };
        let was_removed = is_removed && matches!(turn, Turn::Gone);
        if let Some(erased) = self.erased_end(source, one).filter(|_| was_removed) {
            return Line {
                thing: about.to_owned(),
                is_named: true,
                leaves_out: false,
                short: erased.clone(),
                whole: erased,
            };
        }
        Line {
            thing: about.to_owned(),
            // A place in a list, or what is said of it, has no name, and goes with its member and its list.
            is_named: one == about || self.connects(one, "of") == Some(about) || (was_removed && !self.has_name(about)),
            leaves_out: false,
            short: words(&self.told(one)),
            whole: words(&self.label(one)),
        }
    }
}

/// What became of a datum that a source gives.
#[derive(Clone, Copy)]
enum Turn {
    New,
    Gone,
    Moved,
    Corrected,
    Other,
}

/// The values of a field at two moments, each in one of the three.
struct Sides {
    still: Vec<Said>,
    gone: Vec<Said>,
    new: Vec<Said>,
}

impl Sides {
    /// A value can be gone from one fact, and hold beside it or be said by a new one.
    fn of(beside: Vec<Said>, gone: Vec<Said>, new: Vec<Said>) -> Self {
        let held: HashSet<&Said> = beside.iter().collect();
        let is_new: HashSet<&Said> = new.iter().collect();
        let (again, gone): (Vec<Said>, Vec<Said>) = gone
            .into_iter()
            .filter(|value| !held.contains(value))
            .partition(|value| is_new.contains(value));
        let new = new
            .iter()
            .filter(|value| !held.contains(value) && !again.contains(value));
        let new = new.cloned().collect();
        Sides {
            still: [beside, again].concat(),
            gone,
            new,
        }
    }

    /// The same for the facts of a field that gave way: what holds now was put apart already.
    fn beside(apart: &Apart, gone: Vec<Said>) -> Self {
        let is_still = |value: &Said| apart.is_before.contains(value) && apart.before.contains(value);
        Sides {
            gone: gone.into_iter().filter(|value| !is_still(value)).collect(),
            still: apart.before.clone(),
            new: apart.new.clone(),
        }
    }

    /// What the field held and holds, and whether some values are left out. Of one that holds many values, what is new and
    /// what is gone is counted.
    fn told(&self, cut: bool) -> (String, bool) {
        let still = self.still.len();
        let (was, now) = (still + self.gone.len(), still + self.new.len());
        let is_new_list = was == 0 && now > 1;
        if !is_new_list && was.max(now) <= TOLD {
            let all = |more: &[Said]| joined(&[&self.still, more].concat(), cut);
            return (format!(" was {}, now {}", all(&self.gone), all(&self.new)), false);
        }
        let mut leaves_out = false;
        let mut told = vec![];
        for (all, what) in [(&self.new, "new"), (&self.gone, "gone")] {
            let first = &all[..if cut { all.len().min(TOLD) } else { all.len() }];
            leaves_out |= first.len() < all.len();
            let such_as = if first.len() < all.len() { "such as " } else { "" };
            if !all.is_empty() {
                told.push(format!("{} {what}, {such_as}{}", all.len(), joined(first, cut)));
            }
        }
        (format!(": {}", told.join(", ")), leaves_out)
    }
}

/// Values beside each other. Told short, of many only the first ones, and how many there are.
fn joined(values: &[Said], cut: bool) -> String {
    if values.is_empty() {
        return "nothing".into();
    }
    let most = if cut { TOLD } else { values.len() };
    let each = values.iter().take(most).map(|one| one.told(cut));
    let first = each.collect::<Vec<_>>().join(" / ");
    match values.len().saturating_sub(most) {
        0 => first,
        more => format!("{first} and {more} more"),
    }
}

/// A text short enough to stand among others.
fn short(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut first: String = line.chars().take(LONGEST).collect();
    if first.len() < line.len() {
        first.push('…');
    }
    first
}

/// Why DNA cannot tell, of a source by its name.
fn why(why: &Value, name: &str) -> String {
    match why.as_str().unwrap_or_default() {
        "nothing-known" => format!("nothing is recorded about {name}"),
        "unused-part" => format!("{name} names a field that nothing uses"),
        "another-store" => format!("{name} is about another store"),
        "ended-before" => format!("{name} had ended before this was said"),
        "unclear-moment" => format!("{name} does not say clearly when it was read"),
        "history-dropped" => format!("a part of the history of {name} was dropped"),
        other => format!("{name}: {other}"),
    }
}
