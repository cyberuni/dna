//! `fact show`: the facts about a thing, those of one field, or one fact, and with `--history` also what no longer
//! holds and what became of it (reach#R1024 to R1029).

use super::{command, fact, is_removal, replaced_by, rule, scope_of, value_of};
use crate::cli::{
    names::{is_identity, Names},
    run::{Cli, Stop, Told, SHOWN},
    shown::{self, Shown},
    steps::Word,
    Asked,
};
use clap::Args;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};

#[derive(Args)]
pub struct Show {
    /// The thing, and a field of it when only that one is asked about; or one fact by its identity or alias
    #[arg(value_name = "WORD", required = true)]
    words: Vec<String>,
    /// Also what no longer holds, newest first, and what became of each
    #[arg(long)]
    history: bool,
    #[command(flatten)]
    asked: Asked,
}

/// What became of a fact. Each is one word, the same in TOON and JSON, and every command that tells it is to use
/// them (reach#R1026).
#[derive(Clone, PartialEq)]
enum Became {
    Holds,
    /// Another value took its place from a time on.
    Changed(Vec<String>),
    /// Another value took its place from no later than it started itself.
    NeverHeld(Vec<String>),
    /// It was recorded wrongly, so it never held.
    Corrected(Vec<String>),
    Removed(String),
    /// It reached the end that it was recorded with.
    Ended,
    /// It no longer holds, and nothing in what DNA gives says why.
    Gone,
    NotYet,
    NotCounted,
    Unplaced,
}

impl Became {
    fn word(&self) -> &'static str {
        match self {
            Became::Holds => "holds",
            Became::Changed(_) => "changed",
            Became::NeverHeld(_) => "never-held",
            Became::Corrected(_) => "corrected",
            Became::Removed(_) => "removed",
            Became::Ended => "ended",
            Became::Gone => "gone",
            Became::NotYet => "not-yet",
            Became::NotCounted => "not-counted",
            Became::Unplaced => "unplaced",
        }
    }

    /// The facts that took its place.
    fn replacements(&self) -> &[String] {
        match self {
            Became::Changed(into) | Became::NeverHeld(into) | Became::Corrected(into) => into,
            _ => &[],
        }
    }
}

/// One fact and what became of it.
struct Row {
    fact: String,
    field: String,
    value: Value,
    by: Value,
    from: Option<String>,
    until: Option<String>,
    became: Became,
    scope: Value,
    marks: Vec<String>,
}

/// What a row is read with.
struct Question<'q> {
    asked: &'q Value,
    /// Those whose datums count, or none for everyone.
    counted: Option<HashSet<String>>,
    scopes: Vec<Value>,
}

impl Show {
    pub(super) fn understood(&self) -> Result<(), Stop> {
        if !(1..=2).contains(&self.words.len()) {
            return Err(Stop::NotUnderstood("fact show takes <datum> <field>, or <fact>".into()));
        }
        if self.history && self.at_a_moment() {
            return Err(self.only_as_it_is_now(true));
        }
        Ok(())
    }

    fn at_a_moment(&self) -> bool {
        self.asked.at.is_some() || self.asked.recorded_by.is_some()
    }

    /// Refuses a moment where it would say nothing. `can_ask_then` when the words ask what holds, which has moments.
    fn only_as_it_is_now(&self, can_ask_then: bool) -> Stop {
        let message =
            "`--at` and `--recorded-by` ask what held at one moment, and what became of a fact is told as it \
                       is now";
        let refused = json!({ "cause": "not-understood", "message": message });
        let mut offered = vec![self.typed(&self.words, self.history)];
        if can_ask_then {
            let mut then = self.typed(&self.words, false);
            for (flag, value) in [("--at", &self.asked.at), ("--recorded-by", &self.asked.recorded_by)] {
                if let Some(value) = value {
                    then.extend(command(&[flag, value]));
                }
            }
            offered.push(then);
        }
        Stop::misread(refused, Told::Commands(offered, self.asked.view.clone()))
    }

    /// This command on these words, with the options that say whose datums are read, and in which scopes.
    fn typed(&self, words: &[String], history: bool) -> Vec<Word> {
        let mut all = command(&["fact", "show"]);
        all.extend(command(&words.iter().map(String::as_str).collect::<Vec<_>>()));
        if history {
            all.extend(command(&["--history"]));
        }
        for scope in &self.asked.scopes {
            all.extend(command(&["--scope", scope]));
        }
        for one in &self.asked.only {
            all.extend(command(&["--only", one]));
        }
        if self.asked.include_all {
            all.extend(command(&["--include-all"]));
        }
        all
    }

    pub(super) fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.asked.view.as_deref());
        let view = names.view()?.to_owned();
        let asked = self.asked.resolved(&names)?;
        let thing = names.datum(&self.words[0])?;
        let field = match self.words.get(1) {
            Some(field) => Some(names.field(field)?),
            // A fact that is named alone is shown itself. Those said about it are asked for with their field.
            None => {
                if let Some(datum) = fact(&names, &thing)? {
                    if self.at_a_moment() {
                        return Err(self.only_as_it_is_now(false));
                    }
                    return self.one(cli, &names, &view, &asked, thing, datum);
                }
                None
            }
        };
        match self.history {
            true => self.past(cli, &names, &view, &asked, &thing, field.as_deref()),
            false => self.now(cli, &names, &view, &asked, &thing, field.as_deref()),
        }
    }

    /// What holds, with who said it and since when.
    fn now(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        view: &str,
        asked: &Value,
        thing: &str,
        field: Option<&str>,
    ) -> Result<(), Stop> {
        let request = json!({ "do": "state", "thing": thing, "field": field, "asked": asked });
        let mut answer = names.ask(&request)?;
        let mut gathered = Gathered {
            names,
            facts: BTreeMap::new(),
            dates: BTreeMap::new(),
        };
        let mut rows: Vec<Map<String, Value>> = vec![];
        let mut dropped = false;
        let mut people: Vec<Value> = vec![];
        let mut detail = vec![];
        for state in answer["state"].as_array().into_iter().flatten() {
            dropped |= state["history_dropped"] == true;
            let mut of_field = shown::marks(state);
            if state["rule_set"] == false {
                of_field.retain(|mark| mark != "disagree");
            }
            let facts = state["facts"].as_array().cloned().unwrap_or_default();
            let mut put = |value: Value, since: Value, by: Value, fact: Value, marks: Vec<String>| {
                let mut row = Map::new();
                if field.is_none() {
                    row.insert("field".into(), shown::who(&answer, &state["field"]));
                }
                row.insert("value".into(), value);
                // A start that is not known is left out.
                row.insert("since".into(), if since.is_null() { "".into() } else { since });
                row.insert("by".into(), by);
                row.insert("fact".into(), fact);
                row.insert("marks".into(), marks.join("; ").into());
                if !state["scope"].is_null() {
                    row.insert("scope".into(), state["scope"].clone());
                }
                rows.push(row);
            };
            if !state["total"].is_null() {
                put(
                    state["total"].clone(),
                    Value::Null,
                    Value::Null,
                    Value::Null,
                    of_field.clone(),
                );
            }
            for one in facts {
                let chain = replaced_by(names, &one)?;
                let since = match chain.iter().find_map(|one| first(one, "starts at")) {
                    Some(point) => gathered.date(point)?,
                    None => None,
                };
                let mut marks = of_field.clone();
                marks.extend(shown::marks(&one));
                let (value, linked) = said(&one);
                if linked {
                    people.push(value.clone());
                }
                let by = one["recording"]["by"].clone();
                people.push(by.clone());
                detail.push(json!({
                    "field": state["field"], "value": value, "since": since, "until": Value::Null, "became": "holds",
                    "into": [], "by": by, "removed_by": Value::Null, "fact": one["id"], "marks": marks,
                }));
                put(value, since.into(), by, one["id"].clone(), marks);
            }
        }
        if cli.out.is_json() {
            answer["facts"] = detail.into();
            cli.out.json(&answer);
            return Ok(());
        }
        let people = cli.people_of(names, people.iter())?;
        for row in &mut rows {
            for column in ["value", "by"] {
                let shown = match row[column].as_str() {
                    Some(id) if !people["names"][id].is_null() => shown::who(&people, &row[column]),
                    _ => shown::cut(row[column].clone()),
                };
                row[column] = if cli.out.full { row[column].clone() } else { shown };
            }
        }
        if rows.iter().any(|row| row.contains_key("scope")) {
            for row in &mut rows {
                row.entry("scope").or_insert(Value::Null);
            }
        }
        let count = rows.len();
        let most = if cli.out.full { count } else { count.min(SHOWN) };
        rows.truncate(most);
        let mut listing = Shown::new(cli.out.steps());
        listing.list(
            "facts",
            shown::filled(rows, &["since", "by", "fact", "marks"]),
            &match self.words.get(1) {
                Some(field) => format!("0 facts hold in {field:?} for {:?}", self.words[0]),
                None => format!("0 facts hold about {:?}", self.words[0]),
            },
        );
        if dropped {
            listing.put("history_dropped", true);
        }
        if count > most {
            listing.put("more", true);
            listing.steps.again_full();
        }
        listing.steps.command(&self.typed(&self.words, true), Some(view));
        cli.out.shown(listing);
        Ok(())
    }

    /// Who counts in the question, and the scopes that it is about.
    fn question<'q>(&self, names: &Names<'_>, asked: &'q Value) -> Result<Question<'q>, Stop> {
        let counted = match &asked["only"] {
            Value::String(_) => None,
            Value::Array(only) => Some(only.iter().filter_map(|one| one.as_str().map(Into::into)).collect()),
            _ => Some(names.included()?.into_iter().collect()),
        };
        let scopes = asked["scopes"].as_array().cloned().unwrap_or_else(|| vec![Value::Null]);
        Ok(Question { asked, counted, scopes })
    }

    fn past(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        view: &str,
        asked: &Value,
        thing: &str,
        field: Option<&str>,
    ) -> Result<(), Stop> {
        let question = self.question(names, asked)?;
        let mut history = History::read(names, thing, field, &question)?;
        let fields = match field {
            Some(field) => vec![field.to_owned()],
            None => history.fields(),
        };
        let mut rows = vec![];
        let mut nothing = vec![];
        for field in fields {
            history.look_at(&field)?;
            let listed = history.listed(&question)?;
            let of_field = history.rows(&listed, &question)?;
            if !of_field.is_empty() && !of_field.iter().any(|row| row.became == Became::Holds) {
                nothing.push(match self.words.get(1) {
                    Some(said) => format!("{said:?}"),
                    None => cli.labels(names, std::slice::from_ref(&field))?,
                });
            }
            rows.extend(of_field);
        }
        let empty =
            (!nothing.is_empty()).then(|| format!("0 facts hold in {} for {:?}", nothing.join(", "), self.words[0]));
        let none = match self.words.get(1) {
            Some(field) => format!("0 facts of {field:?} about {:?}", self.words[0]),
            None => format!("0 facts about {:?}", self.words[0]),
        };
        let words: Vec<&str> = self.words.iter().map(String::as_str).collect();
        let mut next = command(&["fact", "show"]);
        next.extend(command(&words));
        let account = Account {
            of: (thing, field),
            rows,
            dropped: history.dropped,
            history: true,
            empty,
            about_it: 0,
            none,
            next: vec![next],
        };
        tell(cli, names, view, account)
    }

    /// One fact, and with `--history` also those that gave way to it.
    fn one(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        view: &str,
        asked: &Value,
        mut id: String,
        mut datum: Value,
    ) -> Result<(), Stop> {
        let word = self.words[0].as_str();
        // A removal is not a value of its own: what it ended is shown.
        if is_removal(&datum) {
            let ended = first(&datum, "replaces").unwrap_or_default().to_owned();
            if let Some(before) = fact(names, &ended)? {
                (id, datum) = (ended, before);
            }
        }
        let chain = replaced_by(names, &datum)?;
        let scope = scope_of(&chain);
        let thing = first(&datum, "subject").unwrap_or_default().to_owned();
        let field = first(&datum, "field").unwrap_or_default().to_owned();
        let mut question = self.question(names, asked)?;
        if !scope.is_null() {
            question.scopes = vec![scope];
        }
        let mut history = History::read(names, &thing, Some(&field), &question)?;
        history.look_at(&field)?;
        let listed = history.listed(&question)?;
        let rows = match listed.contains(&id) {
            true => {
                let mut wanted = vec![id.clone()];
                let mut at = 0;
                while self.history && at < wanted.len() {
                    for role in ["replaces", "follows"] {
                        if let Some(before) = history.gathered.taken(&wanted[at], role) {
                            if listed.contains(&before) && !wanted.contains(&before) {
                                wanted.push(before);
                            }
                        }
                    }
                    at += 1;
                }
                let mut rows = history.rows(&listed, &question)?;
                rows.retain(|row| wanted.contains(&row.fact));
                rows
            }
            false => vec![history.unlisted(&datum, &chain, &question)?],
        };
        let into: Vec<String> = rows.iter().flat_map(|row| row.became.replacements().to_vec()).collect();
        let mut next = vec![match self.history {
            true => command(&["fact", "show", &names.said(&thing), &names.typed(&field)]),
            false => command(&["fact", "show", word, "--history"]),
        }];
        // What is said about the fact itself is not about the thing, so it is told apart.
        let about = names.ask(&json!({ "do": "state", "thing": id, "asked": asked }))?;
        let said_about = about["state"].as_array().is_some_and(|all| !all.is_empty());
        let about_it: usize = about["state"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|state| state["facts"].as_array().map_or(1, Vec::len))
            .sum();
        if said_about {
            next.push(command(&["datum", "show", &id]));
        }
        if !self.history {
            next.extend(into.iter().map(|one| command(&["fact", "show", one])));
        }
        let account = Account {
            of: (&thing, Some(&field)),
            rows,
            dropped: history.dropped,
            history: self.history,
            empty: None,
            about_it,
            none: format!("0 facts of {word:?}"),
            next,
        };
        tell(cli, names, view, account)
    }
}

/// The value of a fact, and whether it is a datum that the fact connects.
fn said(fact: &Value) -> (Value, bool) {
    let linked = fact["content"].is_null() && !fact["connects"]["value"][0].is_null();
    (value_of(fact), linked)
}

/// The facts of one field of a thing, as they were recorded.
struct History<'n, 'a> {
    gathered: Gathered<'n, 'a>,
    held: HashSet<String>,
    /// For each fact that was removed: who removed it, and when, where the removal says it.
    removed: BTreeMap<String, (String, Option<String>)>,
    /// For each fact that was corrected: the facts that say what it should have said.
    corrected: BTreeMap<String, Vec<String>>,
    rule: String,
    /// The one field that is looked at.
    field: String,
    dropped: bool,
}

impl<'n, 'a> History<'n, 'a> {
    /// Reads the facts of one field of a thing, or of every field.
    fn read(names: &'n Names<'a>, thing: &str, field: Option<&str>, question: &Question<'_>) -> Result<Self, Stop> {
        let things = merged(names, thing)?;
        let mut gathered = Gathered {
            names,
            facts: BTreeMap::new(),
            dates: BTreeMap::new(),
        };
        let (mut dropped, mut held) = (false, HashSet::new());
        let mut doubted = BTreeSet::new();
        // What holds, and what was corrected, as DNA judges it.
        for thing in &things {
            let mut connects = vec![json!({ "role": "subject", "to": thing })];
            connects.extend(field.map(|field| json!({ "role": "field", "to": field })));
            let answer = names.ask(&json!({
                "do": "connecting", "connects": connects, "corrected_too": true, "asked": question.asked,
            }))?;
            for found in answer["answers"].as_array().into_iter().flatten() {
                dropped |= found["history_dropped"] == true;
                for one in found["datums"].as_array().into_iter().flatten() {
                    let id = one["id"].as_str().unwrap_or_default().to_owned();
                    let corrected_by = one["corrected_by"].as_array().into_iter().flatten();
                    let past = Past {
                        fact: one.clone(),
                        by: one["recording"]["by"].clone(),
                        corrected_by: corrected_by.filter_map(|by| by.as_str().map(Into::into)).collect(),
                        in_doubt: false,
                        ended: false,
                    };
                    gathered.facts.insert(number(&id), (id, past));
                }
            }
            let state =
                names.ask(&json!({ "do": "state", "thing": thing, "field": field, "asked": question.asked }))?;
            for state in state["state"].as_array().into_iter().flatten() {
                dropped |= state["history_dropped"] == true;
                if let Some(facts) = state["facts"].as_array() {
                    for fact in facts {
                        let id = fact["id"].as_str().unwrap_or_default().to_owned();
                        if fact["in_doubt"] == true {
                            doubted.insert(id.clone());
                        }
                        held.insert(id);
                    }
                    continue;
                }
                // A total names none of the facts that make it.
                let connects = json!([
                    { "role": "subject", "to": thing },
                    { "role": "field", "to": state["field"] },
                ]);
                let answer =
                    names.ask(&json!({ "do": "connecting", "connects": connects, "asked": question.asked }))?;
                for found in answer["answers"].as_array().into_iter().flatten() {
                    let all = found["datums"].as_array().into_iter().flatten();
                    held.extend(all.filter_map(|one| one["id"].as_str().map(str::to_owned)));
                }
            }
        }
        // What ended without being corrected is named by no question, so what changed since the thing is read through.
        let mut after = point_before(names, &things)?;
        loop {
            let answer = names.ask(&json!({ "do": "changes", "after": after }))?;
            let changes = answer["changes"].as_array().cloned().unwrap_or_default();
            if changes.is_empty() {
                break;
            }
            for change in changes.iter().filter(|change| change["kind"] == "captured") {
                let by = &change["recording"]["by"];
                let counts = |counted: &HashSet<String>| by.as_str().is_some_and(|by| counted.contains(by));
                if !question.counted.as_ref().is_none_or(counts) {
                    continue;
                }
                for datum in change["datums"].as_array().into_iter().flatten() {
                    let is_of = |role: &str, to: &str| {
                        datum["connects"][role]
                            .as_array()
                            .is_some_and(|all| all.iter().any(|one| one == to))
                    };
                    if field.is_some_and(|field| !is_of("field", field))
                        || !things.iter().any(|thing| is_of("subject", thing))
                    {
                        continue;
                    }
                    if datum["connects"]["field"].is_null() {
                        continue;
                    }
                    let id = datum["id"].as_str().unwrap_or_default().to_owned();
                    let mut fact = datum.clone();
                    fact["recording"] = change["recording"].clone();
                    gathered.facts.entry(number(&id)).or_insert((
                        id,
                        Past {
                            fact,
                            by: by.clone(),
                            ended: true,
                            ..Past::default()
                        },
                    ));
                }
            }
            after = answer["point"].clone();
        }
        for id in doubted {
            if let Some((_, past)) = gathered.facts.get_mut(&number(&id)) {
                past.in_doubt = true;
            }
        }
        let mut history = History {
            gathered,
            held,
            removed: BTreeMap::new(),
            corrected: BTreeMap::new(),
            rule: String::new(),
            field: String::new(),
            dropped,
        };
        history.read_removals()?;
        Ok(history)
    }

    /// The fields that have facts, the one that had a fact first first.
    fn fields(&mut self) -> Vec<String> {
        let ids: Vec<String> = self.gathered.facts.values().map(|(id, _)| id.clone()).collect();
        let mut all: Vec<String> = vec![];
        for id in ids {
            if let Some(field) = self.gathered.taken(&id, "field") {
                if !all.contains(&field) {
                    all.push(field);
                }
            }
        }
        all
    }

    /// Looks at the facts of one field, which is read by its own rule.
    fn look_at(&mut self, field: &str) -> Result<(), Stop> {
        self.rule = rule(self.gathered.names, field)?;
        self.field = field.to_owned();
        Ok(())
    }

    /// Reads what replaced or withdrew each fact, and tells a removal from a correction. This is the one place that
    /// knows how `fact remove` records an end: as a replacement that ends at its own recording (`is_removal`), or,
    /// where a field keeps what has ended, as a withdrawal.
    fn read_removals(&mut self) -> Result<(), Stop> {
        let all: Vec<(String, Vec<String>)> = self
            .gathered
            .facts
            .values()
            .map(|(id, past)| (id.clone(), past.corrected_by.clone()))
            .collect();
        for (id, correctors) in all {
            for corrector in correctors {
                let got = self.gathered.names.ask(&json!({ "do": "get", "ids": [&corrector] }))?;
                let one = &got["datums"][0];
                let by = one["recording"]["by"].as_str().unwrap_or_default().to_owned();
                if !one["connects"]["withdraws"].is_null() {
                    self.removed.entry(id.clone()).or_insert((by, None));
                } else if !is_removal(one) {
                    self.corrected.entry(id.clone()).or_default().push(corrector);
                } else if !self.taken_back(&corrector) {
                    let at = one["recording"]["at"].as_str().map(str::to_owned);
                    self.removed.insert(id.clone(), (by, at));
                }
            }
        }
        Ok(())
    }

    /// The facts that a history lists: those of the scopes asked about that have started. A removal is not one of them,
    /// unless what it ended is gone from the store.
    fn listed(&mut self, question: &Question<'_>) -> Result<Vec<String>, Stop> {
        let ids: Vec<String> = self.gathered.facts.values().map(|(id, _)| id.clone()).collect();
        let mut listed = vec![];
        for id in ids {
            let scope = self.gathered.taken(&id, "claimed in").map_or(Value::Null, Value::from);
            let field = self.gathered.taken(&id, "field");
            if field.is_some_and(|field| field == self.field)
                && question.scopes.contains(&scope)
                // One that was recorded wrongly is told also when it was to start later.
                && (self.corrected.contains_key(&id) || self.gathered.started(&id)?)
            {
                listed.push(id);
            }
        }
        let all = listed.clone();
        listed.retain(|id| {
            let fact = &self.gathered.facts[&number(id)].1.fact;
            !is_removal(fact) || !all.iter().any(|one| Some(one.as_str()) == first(fact, "replaces"))
        });
        listed.retain(|id| !self.taken_back(id));
        Ok(listed)
    }

    /// A removal that was withdrawn ended nothing.
    fn taken_back(&self, id: &str) -> bool {
        let past = &self.gathered.facts.get(&number(id));
        past.is_some_and(|(_, past)| is_removal(&past.fact) && !past.corrected_by.is_empty())
    }

    /// The rows of these facts, newest first.
    fn rows(&mut self, listed: &[String], question: &Question<'_>) -> Result<Vec<Row>, Stop> {
        let ordered = order(&mut self.gathered, listed, self.rule == "current")?;
        ordered.iter().map(|id| self.row(id, question)).collect()
    }

    fn row(&mut self, id: &str, question: &Question<'_>) -> Result<Row, Stop> {
        let from = self.gathered.since(id)?;
        let past = &self.gathered.facts[&number(id)].1;
        let (datum, by, in_doubt) = (past.fact.clone(), past.by.clone(), past.in_doubt);
        let (became, until) = self.became(id, question)?;
        let mut marks = shown::marks(&datum);
        marks.retain(|mark| mark != "corrected");
        if in_doubt {
            marks.push("in-doubt".into());
        }
        let scope = self.gathered.taken(id, "claimed in").map_or(Value::Null, Value::from);
        // A removal that stays stands for a value that is gone, so who said it is not known.
        let by = if is_removal(&datum) { Value::Null } else { by };
        Ok(Row {
            fact: id.to_owned(),
            field: self.field.clone(),
            value: datum,
            by,
            from,
            until,
            became,
            scope,
            marks,
        })
    }

    /// What became of a fact, and until when it held, where that is known.
    fn became(&mut self, id: &str, question: &Question<'_>) -> Result<(Became, Option<String>), Stop> {
        let past = &self.gathered.facts[&number(id)].1;
        // A removal is listed only when what it ended is gone, and then it stands for that.
        if is_removal(&past.fact) {
            let by = past.by.as_str().unwrap_or_default().to_owned();
            return Ok((
                Became::Removed(by),
                past.fact["recording"]["at"].as_str().map(Into::into),
            ));
        }
        if self.held.contains(id) {
            return Ok((Became::Holds, None));
        }
        if let Some(into) = self.corrected.get(id) {
            return Ok((Became::Corrected(into.clone()), None));
        }
        if let Some((by, at)) = self.removed.get(id) {
            return Ok((Became::Removed(by.clone()), at.clone()));
        }
        // What this fact replaced, and itself: a change can name any of them.
        let mut chain = vec![id.to_owned()];
        while let Some(before) = self.gathered.taken_own(&chain[chain.len() - 1], "replaces") {
            chain.push(before);
        }
        let all = self.listed(question)?;
        // One that was not recorded wrongly did follow, also when it was removed since.
        let stands = |history: &Self, one: &String| history.held.contains(one) || !history.corrected.contains_key(one);
        let mut followers = vec![];
        for one in &all {
            let follows = self.gathered.taken(one, "follows");
            if follows.is_some_and(|followed| chain.contains(&followed)) && stands(self, one) {
                followers.push(one.clone());
            }
        }
        if !followers.is_empty() {
            let mut until = None;
            for one in &followers {
                let since = self.gathered.since(one)?;
                until = match (until, since) {
                    (Some(known), Some(since)) => Some(std::cmp::min(known, since)),
                    (known, since) => known.or(since),
                };
            }
            return self.changed(id, followers, until);
        }
        if let Some(point) = self.gathered.taken(id, "ends at") {
            return Ok((Became::Ended, self.gathered.date(&point)?));
        }
        // Read as one value, a later fact from the same source ends the earlier one without saying that it follows it.
        if self.rule == "current" {
            let source = |history: &Self, one: &str| {
                let past = &history.gathered.facts[&number(one)].1;
                let from = past.fact["recording"]["from"].as_str().map(Value::from);
                from.unwrap_or_else(|| past.by.clone())
            };
            let own = (self.gathered.since(id)?, number(id));
            let mut later: Option<((Option<String>, u64), String)> = None;
            for one in &all {
                let place = (self.gathered.since(one)?, number(one));
                if place > own
                    && source(self, one) == source(self, id)
                    && stands(self, one)
                    && later.as_ref().is_none_or(|(known, _)| place < *known)
                {
                    later = Some((place, one.clone()));
                }
            }
            if let Some(((since, _), one)) = later {
                return self.changed(id, vec![one], since);
            }
        }
        Ok((Became::Gone, None))
    }

    /// What became of a fact that others followed, the first of them from `until`.
    fn changed(
        &mut self,
        id: &str,
        into: Vec<String>,
        until: Option<String>,
    ) -> Result<(Became, Option<String>), Stop> {
        let since = self.gathered.since(id)?;
        if since.is_some_and(|since| until.as_ref().is_some_and(|until| *until <= since)) {
            return Ok((Became::NeverHeld(into), None));
        }
        Ok((Became::Changed(into), until))
    }

    /// The row of one fact that no history lists, and why it does not.
    fn unlisted(&mut self, datum: &Value, chain: &[Value], question: &Question<'_>) -> Result<Row, Stop> {
        let id = datum["id"].as_str().unwrap_or_default().to_owned();
        let by = datum["recording"]["by"].clone();
        let from = match chain.iter().find_map(|one| first(one, "starts at")) {
            Some(point) => self.gathered.date(point)?,
            None => None,
        };
        let counted = question
            .counted
            .as_ref()
            .is_none_or(|counted| by.as_str().is_some_and(|by| counted.contains(by)));
        let became = if !counted {
            Became::NotCounted
        } else if from.is_some() {
            Became::NotYet
        } else if chain.iter().any(|one| first(one, "starts at").is_some()) {
            Became::Unplaced
        } else {
            Became::Gone
        };
        Ok(Row {
            fact: id,
            field: self.field.clone(),
            value: datum.clone(),
            by,
            from,
            until: None,
            became,
            scope: scope_of(chain),
            marks: shown::marks(datum),
        })
    }
}

/// What is to be written about the past.
struct Account<'o> {
    /// The thing, and the field when one is asked about.
    of: (&'o str, Option<&'o str>),
    rows: Vec<Row>,
    dropped: bool,
    /// Whether the past was asked for. Without it, one fact is shown in the columns that then mean something.
    history: bool,
    /// Where nothing holds, said apart from the rows of what held.
    empty: Option<String>,
    /// How many facts are said about the one fact that is shown.
    about_it: usize,
    /// What to say when there is no row.
    none: String,
    next: Vec<Vec<Word>>,
}

/// Writes what was asked about the past of a thing, a field, or one fact.
fn tell(cli: &Cli<'_>, names: &Names<'_>, view: &str, account: Account<'_>) -> Result<(), Stop> {
    let Account {
        of,
        rows,
        dropped,
        history,
        empty,
        about_it,
        none,
        next,
    } = account;
    let mut ids: Vec<Value> = rows.iter().map(|row| row.by.clone()).collect();
    ids.extend(rows.iter().filter_map(|row| match &row.became {
        Became::Removed(by) => Some(Value::from(by.as_str())),
        _ => None,
    }));
    ids.extend(
        rows.iter()
            .map(|row| said(&row.value))
            .filter(|(_, linked)| *linked)
            .map(|(value, _)| value),
    );
    if of.1.is_none() {
        ids.extend(rows.iter().map(|row| Value::from(row.field.as_str())));
    }
    let people = cli.people_of(names, ids.iter())?;
    let detail = |row: &Row| {
        let removed_by = match &row.became {
            Became::Removed(by) => Value::from(by.as_str()),
            _ => Value::Null,
        };
        let mut all = json!({
            "value": said(&row.value).0, "since": row.from, "until": row.until, "became": row.became.word(),
            "into": row.became.replacements(), "by": row.by, "removed_by": removed_by, "fact": row.fact, "marks": row.marks,
        });
        if !row.scope.is_null() {
            all["scope"] = row.scope.clone();
        }
        if of.1.is_none() {
            all["field"] = row.field.clone().into();
        }
        all
    };
    if cli.out.is_json() {
        let facts: Vec<Value> = rows.iter().map(detail).collect();
        let mut answer = json!({
            "thing": of.0, "field": of.1, "facts": facts, "history_dropped": dropped, "names": people["names"],
        });
        if about_it > 0 {
            answer["facts_about_it"] = about_it.into();
        }
        cli.out.json(&answer);
        return Ok(());
    }
    let shown = if cli.out.full {
        rows.len()
    } else {
        rows.len().min(SHOWN)
    };
    let mut items: Vec<Map<String, Value>> = rows[..shown]
        .iter()
        .map(|row| {
            let (value, linked) = said(&row.value);
            let value = match value.as_str() {
                Some(id) if linked => shown::who(&people, &Value::from(id)),
                _ if cli.out.full => value,
                _ => shown::cut(value),
            };
            let holds = row.became == Became::Holds;
            // Without the past, only what means something for this one fact.
            let timed = history || holds || row.became == Became::NotYet;
            let mut item = Map::new();
            let mut put = |name: &str, value: Value| {
                item.insert(name.into(), value);
            };
            if of.1.is_none() {
                put("field", shown::who(&people, &Value::from(row.field.as_str())));
            }
            put("value", value);
            if timed {
                put("since", row.from.clone().unwrap_or_default().into());
            }
            if history || row.became == Became::Ended {
                put("until", row.until.clone().unwrap_or_default().into());
            }
            if history || !holds {
                put("became", row.became.word().into());
                put("into", row.became.replacements().join(" ").into());
            }
            put("by", shown::who(&people, &row.by));
            if let Became::Removed(by) = &row.became {
                put("removed_by", shown::who(&people, &Value::from(by.as_str())));
            } else if history {
                put("removed_by", "".into());
            }
            put("fact", row.fact.clone().into());
            put("marks", row.marks.join("; ").into());
            if !row.scope.is_null() {
                put("scope", row.scope.clone());
            }
            item
        })
        .collect();
    if items.iter().any(|item| item.contains_key("scope")) {
        for item in &mut items {
            item.entry("scope").or_insert(Value::Null);
        }
    }
    let mut listing = Shown::new(cli.out.steps());
    let may_go = ["since", "until", "into", "by", "removed_by", "marks"];
    listing.list("facts", shown::filled(items, &may_go), &none);
    if let Some(empty) = empty {
        listing.put("holding", empty);
    }
    if about_it > 0 {
        listing.put("facts_about_it", about_it);
    }
    if dropped {
        listing.put("history_dropped", true);
    }
    if rows.len() > shown {
        listing.put("more", true);
        listing.steps.again_full();
    }
    for words in next {
        listing.steps.command(&words, Some(view));
    }
    cli.out.shown(listing);
    Ok(())
}

/// A fact as the history of its field has it.
#[derive(Default)]
pub(super) struct Past {
    pub(super) fact: Value,
    pub(super) by: Value,
    pub(super) corrected_by: Vec<String>,
    pub(super) in_doubt: bool,
    /// It no longer holds, though nothing corrected it.
    pub(super) ended: bool,
}

pub(super) fn first<'v>(fact: &'v Value, role: &str) -> Option<&'v str> {
    fact["connects"][role][0].as_str()
}

/// Identities of one store are in the order they were recorded in.
pub(super) fn number(id: &str) -> u64 {
    id.rsplit('/')
        .next()
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

pub(super) struct Gathered<'n, 'a> {
    pub(super) names: &'n Names<'a>,
    pub(super) facts: BTreeMap<u64, (String, Past)>,
    pub(super) dates: BTreeMap<String, Option<String>>,
}

impl Gathered<'_, '_> {
    /// What a fact says in a role, or what the one that it replaced says (K18).
    pub(super) fn taken(&self, id: &str, role: &str) -> Option<String> {
        let mut at = id.to_owned();
        while let Some((_, past)) = self.facts.get(&number(&at)) {
            if let Some(to) = first(&past.fact, role) {
                return Some(to.into());
            }
            at = first(&past.fact, "replaces")?.into();
        }
        None
    }

    fn date(&mut self, point: &str) -> Result<Option<String>, Stop> {
        if let Some(date) = self.dates.get(point) {
            return Ok(date.clone());
        }
        let got = self.names.ask(&json!({ "do": "get", "ids": [point] }))?;
        let date = got["datums"][0]["content"].as_str().map(str::to_owned);
        self.dates.insert(point.into(), date.clone());
        Ok(date)
    }

    /// What a fact says itself in a role.
    pub(super) fn taken_own(&self, id: &str, role: &str) -> Option<String> {
        let (_, past) = self.facts.get(&number(id))?;
        first(&past.fact, role).map(Into::into)
    }

    pub(super) fn since(&mut self, id: &str) -> Result<Option<String>, Stop> {
        match self.taken(id, "starts at") {
            Some(point) => self.date(&point),
            None => Ok(None),
        }
    }

    /// Whether it has started. A fact that starts later, or not on the timeline of dates, never held yet.
    pub(super) fn started(&mut self, id: &str) -> Result<bool, Stop> {
        let Some(point) = self.taken(id, "starts at") else {
            return Ok(true);
        };
        let Some(date) = self.date(&point)? else {
            return Ok(false);
        };
        // DNA refuses to say what was recorded by a time that has not come.
        let question =
            json!({ "do": "alias", "alias": "", "asked": { "view": self.names.view()?, "recorded_by": date } });
        match self.names.ask(&question) {
            Ok(_) => Ok(true),
            Err(Stop::Refused(refused)) if refused["cause"] == "later-than-now" => Ok(false),
            Err(Stop::Refused(refused)) if refused["cause"] == "not-an-identity" => Ok(false),
            // A time before the view was set up has passed all the same.
            Err(Stop::Refused(refused)) if refused["cause"] == "not-a-view-yet" => Ok(true),
            Err(stop) => Err(stop),
        }
    }
}

/// The datums merged with a thing, itself included.
fn merged(names: &Names<'_>, thing: &str) -> Result<Vec<String>, Stop> {
    let mut all = vec![thing.to_owned()];
    let mut at = 0;
    while at < all.len() {
        for (role, other) in [("duplicate", "of"), ("of", "duplicate")] {
            let question = json!({
                "do": "connecting", "connects": [{ "role": role, "to": all[at] }], "asked": names.now()?,
            });
            let answer = names.ask(&question)?;
            for merge in answer["answers"][0]["datums"].as_array().into_iter().flatten() {
                if merge["connects"]["duplicate"].is_null() {
                    continue;
                }
                let joined = merge["connects"][other].as_array().into_iter().flatten();
                for one in joined.filter_map(Value::as_str) {
                    if !all.iter().any(|known| known == one) {
                        all.push(one.into());
                    }
                }
            }
        }
        at += 1;
    }
    Ok(all)
}

/// The point from which every change is at or after the capture of the oldest of these datums: a fact about one of
/// them cannot be older.
fn point_before(names: &Names<'_>, things: &[String]) -> Result<Value, Stop> {
    let beginning = Value::from("beginning");
    let Some(oldest) = things.iter().min_by_key(|thing| number(thing)) else {
        return Ok(beginning);
    };
    if !things.iter().all(|thing| is_identity(thing)) {
        return Ok(beginning);
    }
    let got = names.ask(&json!({ "do": "get", "ids": [oldest] }))?;
    let recording = &got["datums"][0]["recording"]["id"];
    let before = names.ask(&json!({ "do": "recent", "before": recording, "most": 1, "within": 0 }))?;
    let point = &before["changes"][0]["point"];
    Ok(match point.is_null() {
        true => beginning,
        false => point.clone(),
    })
}

/// The next one listed is the one recorded last among those that no fact still to be listed followed, replaced, or
/// ended. When there is none such, it is the one recorded last.
fn order(gathered: &mut Gathered<'_, '_>, listed: &[String], is_current: bool) -> Result<Vec<String>, Stop> {
    let mut starts = BTreeMap::new();
    let mut sources = BTreeMap::new();
    for id in listed {
        starts.insert(id.clone(), gathered.since(id)?);
        let (_, past) = &gathered.facts[&number(id)];
        let from = past.fact["recording"]["from"].as_str().map(str::to_owned);
        sources.insert(id.clone(), from.map_or_else(|| past.by.clone(), Value::from));
    }
    // Whether the first one followed, replaced, or ended the second.
    let is_over = |later: &str, earlier: &str| {
        let (_, one) = &gathered.facts[&number(later)];
        let names = |role: &str| first(&one.fact, role) == Some(earlier);
        let (_, other) = &gathered.facts[&number(earlier)];
        names("follows")
            || names("replaces")
            || (is_current && other.ended && sources[later] == sources[earlier] && starts[later] > starts[earlier])
    };
    let mut left: Vec<String> = listed.to_vec();
    let mut ordered = vec![];
    while !left.is_empty() {
        let free = |id: &&String| !left.iter().any(|other| other != *id && is_over(other, id));
        let next = left
            .iter()
            .filter(free)
            .max_by_key(|id| number(id))
            .or_else(|| left.iter().max_by_key(|id| number(id)))
            .cloned()
            .unwrap_or_default();
        left.retain(|id| *id != next);
        ordered.push(next);
    }
    Ok(ordered)
}
