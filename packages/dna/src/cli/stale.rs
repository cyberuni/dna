//! Whether what was worked out from something still stands, and why not, in words that name what changed (reach#R1081).

use super::{
    links,
    names::Names,
    run::{Cli, Stop},
};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

/// How many reasons are told without `--full`.
const TOLD: usize = 3;
/// The longest value that is told as it is without `--full`.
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
        if cli.out.full {
            return Some(self.whole())
                .filter(|all| !all.is_null())
                .unwrap_or_else(|| "".into());
        }
        let told = || self.lines.iter().take(TOLD);
        let first: Vec<&str> = told().map(|one| one.short.as_str()).collect();
        let more = self.lines.len().saturating_sub(TOLD);
        match (first.is_empty(), more) {
            (true, _) => "".into(),
            (false, 0) if told().any(|one| one.leaves_out) => format!("{}; --full shows all", first.join("; ")).into(),
            (false, 0) => first.join("; ").into(),
            (false, more) => format!("{}; and {more} more, --full shows all", first.join("; ")).into(),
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
    let sources = |one: &Value| one["connects"]["derived from"].as_array().map_or(0, Vec::len);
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

fn strings(all: &Value) -> impl Iterator<Item = &str> {
    all.as_array().into_iter().flatten().filter_map(Value::as_str)
}

fn each(all: &Value) -> impl Iterator<Item = &Value> {
    all.as_array().into_iter().flatten()
}

/// A field of a thing in a scope, of which the values are told together.
type Field = (String, String, String);

/// The datums that the reports name, with their names.
struct Known<'n, 'a> {
    names: &'n Names<'a>,
    asked: &'n Value,
    datums: HashMap<String, Value>,
    called: Value,
    /// What holds now in a field, asked once.
    holding: HashMap<Field, Vec<Value>>,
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
            holding: HashMap::new(),
        };
        if !ids.is_empty() {
            let got = names.ask(&json!({ "do": "get", "ids": ids, "view": asked["view"] }))?;
            for one in each(&got["datums"]) {
                known
                    .datums
                    .insert(one["id"].as_str().unwrap_or_default().to_owned(), one.clone());
            }
            known.called = got;
        }
        Ok(known)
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
        let scope = self.connects(id, "claimed in").unwrap_or_default();
        Some((
            self.connects(id, "subject")?.to_owned(),
            self.connects(id, "field")?.to_owned(),
            scope.to_owned(),
        ))
    }

    /// The value of a fact in words.
    fn value(&self, fact: &Value) -> String {
        let (value, links_to) = links::columns(fact);
        let linked = match &links_to {
            Value::Array(all) => all.iter().filter_map(Value::as_str).map(|id| self.name(id)).collect(),
            Value::String(id) => vec![self.name(id)],
            _ => vec![],
        };
        if !linked.is_empty() {
            return linked.join(" / ");
        }
        match value {
            Value::Null => "something that was erased".into(),
            Value::String(text) => text,
            other => other.to_string(),
        }
    }

    fn values(&self, facts: &[&str]) -> Vec<String> {
        let mut all: Vec<String> = vec![];
        for fact in facts {
            let value = self.datums.get(*fact).map(|one| self.value(one)).unwrap_or_default();
            if !all.contains(&value) {
                all.push(value);
            }
        }
        all
    }

    /// The facts of a field that held when the sources of a text were read.
    fn held_then(&self, text: &str, field: &Field) -> Result<HashSet<String>, Stop> {
        let Some((recorded_by, at)) = self.read_at(text)? else {
            return Ok(HashSet::new());
        };
        let mut asked = self.asked.clone();
        asked["scopes"] = json!([(!field.2.is_empty()).then_some(&field.2)]);
        asked["recorded_by"] = json!(recorded_by);
        let mut request = json!({ "do": "state", "thing": field.0, "field": field.1, "asked": asked });
        request["asked"]["at"] = json!(at);
        // A scope with its own timeline has no place for a date. Without one, its last point counts.
        let answer = self.names.ask(&request).or_else(|_| {
            request["asked"]["at"] = Value::Null;
            self.names.ask(&request)
        });
        // It only tells old values from new ones, so what cannot be asked is left out.
        let answer = answer.unwrap_or_default();
        let ids = each(&answer["state"][0]["facts"]).filter_map(|one| one["id"].as_str());
        Ok(ids.map(str::to_owned).collect())
    }

    /// When the sources of a text were read: the last recording that was read, and the time. A text that took the place of
    /// another without sources of its own has those of the other, as of then (R815).
    fn read_at(&self, text: &str) -> Result<Option<(String, String)>, Stop> {
        let got = |id: &str| -> Result<Value, Stop> {
            let mut got = self
                .names
                .ask(&json!({ "do": "get", "ids": [id], "view": self.asked["view"] }))?;
            Ok(got["datums"][0].take())
        };
        let (mut at, mut seen) = (text.to_owned(), HashSet::new());
        while seen.insert(at.clone()) {
            let one = got(&at)?;
            let connects = |role: &str| one["connects"][role][0].as_str().map(str::to_owned);
            if connects("derived from").is_none() {
                match connects("replaces") {
                    Some(replaced) => at = replaced,
                    None => return Ok(None),
                }
                continue;
            }
            let time = |one: &Value| one["recording"]["at"].as_str().map(str::to_owned);
            let Some(named) = connects("seen at") else {
                return Ok(time(&one).map(|time| (at, time)));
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

    /// The values that hold now in a field and that are not among `new`: they held before as well.
    fn beside(&mut self, field: &Field, new: &[&str]) -> Result<Vec<String>, Stop> {
        if !self.holding.contains_key(field) {
            let mut asked = self.asked.clone();
            asked["scopes"] = match field.2.as_str() {
                "" => json!([null]),
                scope => json!([scope]),
            };
            let request = json!({ "do": "state", "thing": field.0, "field": field.1, "asked": asked });
            // It only adds to what is told, so what cannot be asked is left out.
            let answer = self.names.ask(&request).unwrap_or_default();
            let named = answer["names"].as_object().cloned().unwrap_or_default();
            if let Some(names) = self.called["names"].as_object_mut() {
                for (id, name) in named {
                    names.entry(id).or_insert(name);
                }
            }
            let facts = each(&answer["state"][0]["facts"]).cloned().collect();
            self.holding.insert(field.clone(), facts);
        }
        let held = self.holding[field].iter();
        let held = held.filter(|one| !one["id"].as_str().is_some_and(|id| new.contains(&id)));
        let mut all: Vec<String> = vec![];
        for value in held.map(|one| self.value(one)) {
            if !all.contains(&value) {
                all.push(value);
            }
        }
        Ok(all)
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
        // Of a thing that was erased as a whole, nothing else needs to be told.
        let erased = each(&report.because).filter(|reason| reason["cause"] == "erased");
        let erased: HashSet<&str> = erased.flat_map(|reason| strings(&reason["was"])).collect();
        all.retain(|line| line.is_named || !erased.contains(line.thing.as_str()));
        let things: HashSet<&str> = all.iter().map(|line| line.thing.as_str()).collect();
        let is_own = things.iter().all(|thing| *thing == own);
        let mut lines: Vec<Reason> = vec![];
        for line in &all {
            let with = |words: &str, long: bool| match is_own || line.is_named {
                true => words.to_owned(),
                false => {
                    let name = self.name(&line.thing);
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
                    true => format!("{} of {}", self.told(source), short(&self.name(&about))),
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

    /// A datum in the words of a reason.
    fn told(&self, id: &str) -> String {
        short(&self.label(id))
    }

    /// A datum by its name. A fact is told by its field and value, and a reading by what it is of.
    fn label(&self, id: &str) -> String {
        if let (Some((_, field, _)), Some(fact)) = (self.field_of(id), self.datums.get(id)) {
            return format!("{} {}", self.name(&field), self.value(fact));
        }
        match self.connects(id, "of") {
            Some(of) => format!("a reading of {}", self.name(of)),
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
        let content = |value: &Value| match value {
            Value::Null => "nothing".to_owned(),
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        for total in each(totals) {
            let of = |part: &str| total[part].as_str().unwrap_or_default().to_owned();
            let field = (of("thing"), of("field"), of("scope"));
            let words = format!("was {}, now {}", content(&total["was"]), content(&total["now"]));
            lines.push(self.line(&field.0, &field.1, |_| words.clone(), ""));
            summed.insert((field.0, field.1));
        }
        // The facts of one field are told together, in the order of the fields.
        let mut fields: BTreeMap<Field, (Vec<&str>, Vec<&str>)> = BTreeMap::new();
        let (mut gone, mut new) = (vec![], vec![]);
        for (all, is_now) in [(was, false), (now, true)] {
            for one in all {
                match (self.field_of(one), is_now) {
                    (Some(field), false) => fields.entry(field).or_default().0.push(one),
                    (Some(field), true) => fields.entry(field).or_default().1.push(one),
                    (None, false) => gone.push(*one),
                    (None, true) => new.push(*one),
                }
            }
        }
        for (field, (was, now)) in fields {
            if summed.contains(&(field.0.clone(), field.1.clone())) {
                continue;
            }
            // What held then and holds now is in neither list, but where the source is a fact that gave way, `now` can have it.
            // A plan that was given up lists only what took its place.
            let beside = self.beside(&field, &now)?;
            let (beside, now) = match was.contains(&source) {
                true => {
                    let holding = self.holding[&field].clone();
                    let mut all: Vec<&str> = holding.iter().filter_map(|one| one["id"].as_str()).collect();
                    all.extend(now.iter().filter(|one| !all.contains(*one)).collect::<Vec<_>>());
                    for one in &holding {
                        let id = one["id"].as_str().unwrap_or_default();
                        self.datums.entry(id.to_owned()).or_insert_with(|| one.clone());
                    }
                    let held = self.held_then(text, &field)?;
                    let (before, now): (Vec<&str>, Vec<&str>) = all.into_iter().partition(|one| held.contains(*one));
                    (self.values(&before), self.values(&now))
                }
                false => (beside, self.values(&now)),
            };
            let (gone, is_said_again) = (was.len(), !now.is_empty());
            let with = |values: Vec<String>| {
                let mut all = beside.clone();
                all.extend(values.into_iter().filter(|value| !beside.contains(value)));
                all
            };
            let (was, now) = (with(self.values(&was)), with(now));
            let is_same = was.len() == now.len() && was.iter().all(|value| now.contains(value));
            if is_same {
                let why = match (is_said_again, gone) {
                    (true, _) => "was said again".to_owned(),
                    (false, 1) => "a fact that said so is gone".to_owned(),
                    (false, gone) => format!("{gone} facts that said so are gone"),
                };
                let words = format!("is {} still, and {why}", joined(&was, true));
                let whole = format!("is {} still, and {why}", joined(&was, false));
                let name = self.name(&field.1);
                lines.push(Line {
                    thing: field.0,
                    is_named: false,
                    leaves_out: was.len() > TOLD,
                    short: format!("{name} {words}"),
                    whole: format!("{name} {whole}"),
                });
                continue;
            }
            let name = self.name(&field.1);
            let (short, leaves_out) = turned(&was, &now, true);
            let (whole, _) = turned(&was, &now, false);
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
                short: words(&self.told(set), &self.told(member)),
                whole: words(&self.label(set), &self.label(member)),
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
        Line {
            thing: about.to_owned(),
            is_named: one == about || self.connects(one, "of") == Some(about),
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

/// What a field held and holds, and whether some values are left out. Of one that holds many values, what is new and what
/// is gone is counted.
fn turned(was: &[String], now: &[String], cut: bool) -> (String, bool) {
    let is_new_list = was.is_empty() && now.len() > 1;
    if !is_new_list && was.len().max(now.len()) <= TOLD {
        return (format!(" was {}, now {}", joined(was, cut), joined(now, cut)), false);
    }
    let mut leaves_out = false;
    let mut differ = |all: &[String], other: &[String], what: &str| {
        let other: HashSet<&String> = other.iter().collect();
        let all: Vec<String> = all.iter().filter(|one| !other.contains(one)).cloned().collect();
        let first = &all[..if cut { all.len().min(TOLD) } else { all.len() }];
        leaves_out |= first.len() < all.len();
        let such_as = if first.len() < all.len() { "such as " } else { "" };
        (!all.is_empty()).then(|| format!("{} {what}, {such_as}{}", all.len(), joined(first, cut)))
    };
    let both = [differ(now, was, "new"), differ(was, now, "gone")];
    let both: Vec<String> = both.into_iter().flatten().collect();
    (format!(": {}", both.join(", ")), leaves_out)
}

/// Values beside each other. Told short, of many only the first ones, and how many there are.
fn joined(values: &[String], cut: bool) -> String {
    if values.is_empty() {
        return "nothing".into();
    }
    let most = if cut { TOLD } else { values.len() };
    let each = values
        .iter()
        .take(most)
        .map(|one| if cut { short(one) } else { one.clone() });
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
        "not-counted" => format!("the view does not include who recorded {name}"),
        "nothing-known" => format!("nothing is recorded about {name}"),
        "unused-part" => format!("{name} names a field that nothing uses"),
        "another-store" => format!("{name} is about another store"),
        "ended-before" => format!("{name} had ended before this was said"),
        "unclear-moment" => format!("{name} does not say clearly when it was read"),
        "history-dropped" => format!("a part of the history of {name} was dropped"),
        other => format!("{name}: {other}"),
    }
}
