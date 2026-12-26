//! `datum show`: all about one datum, whether it is a thing, a note or a fact (reach#R1046 to R1048).

use super::{
    facts::{command, show as facts, written},
    links::{self, MOST_OFFERED},
    names::{is_identity, no_view, Names},
    run::{Cli, Stop, Told, SHOWN},
    shown::{self, Shown},
    steps::{self, Word, FIELD, IDENTITY, VALUE},
    Asked,
};
use clap::Args;
use serde_json::{json, Map, Value};

/// The most datums that DNA looks at to count those that connect one, in one role.
const COUNTED: usize = 100_000;
/// The most rows of a table in JSON.
const LISTED: usize = 100;

/// The roles by which DNA holds a thing together, and those that are told in another way. A datum that connects in one of
/// these is in no table.
const HELD_BY: [&str; 32] = [
    "added beside",
    "alias",
    "by",
    "by rule",
    "confirms",
    "copied",
    "dropped",
    "duplicate",
    "edits as",
    "ends at",
    "erased",
    "field",
    "follows",
    "from",
    "includes",
    "may drop",
    "may erase",
    "member",
    "observed",
    "of",
    "reads",
    "recorded",
    "removes",
    "replaces",
    "set",
    "starts at",
    "timeline",
    "type",
    "typed",
    "value",
    "view",
    "withdraws",
];

/// The lines that hold an identity, which is shown with its name.
const LABELLED: [&str; 8] = [
    "about",
    "field",
    "links_to",
    "merged_into",
    "removed_by",
    "by",
    "from",
    "why",
];

#[derive(Args)]
pub struct Show {
    /// The datum: a thing, a note, or a fact, by its identity, alias, or name
    #[arg(value_name = "DATUM")]
    thing: String,
    /// Also the facts about it that no longer hold, newest first, and what became of each
    #[arg(long)]
    history: bool,
    #[arg(long, hide = true)]
    field: Option<String>,
    #[command(flatten)]
    asked: Asked,
}

/// The datums that connect the one that is shown, in one or more roles.
#[derive(Default)]
struct Linking {
    datums: Vec<Value>,
    count: usize,
    /// Whether DNA looked at all that there are.
    counted_all: bool,
}

/// What the tables are read with.
struct Reading<'c, 'n> {
    cli: &'c Cli<'c>,
    names: &'c Names<'n>,
    asked: Value,
    id: String,
}

impl Reading<'_, '_> {
    /// The datums that connect it in this role, the ones recorded last, and how many there are.
    fn linking(&self, role: &str, most: usize) -> Result<Linking, Stop> {
        let answer = self.names.ask(&json!({
            "do": "connecting", "connects": [{ "role": role, "to": self.id }], "asked": self.asked,
            "part": { "from": "last", "most": most }, "count_to": COUNTED,
            // A fact about it is told with the facts.
            "without_facts": role == "subject",
        }))?;
        let mut linking = Linking {
            counted_all: true,
            ..Linking::default()
        };
        for scope in answer["answers"].as_array().into_iter().flatten() {
            linking.count += scope["count"]
                .as_u64()
                .and_then(|count| usize::try_from(count).ok())
                .unwrap_or(0);
            linking.counted_all &= scope["counted_all"] == true;
            for one in scope["datums"].as_array().into_iter().flatten() {
                let mut one = one.clone();
                one["scope"] = scope["scope"].clone();
                linking.datums.push(one);
            }
        }
        linking.newest(most);
        Ok(linking)
    }

    /// The datums that connect it in any of these roles.
    fn all(&self, roles: &[String], most: usize) -> Result<Linking, Stop> {
        let mut all = Linking {
            counted_all: true,
            ..Linking::default()
        };
        for role in roles {
            let mut some = self.linking(role, most)?;
            for one in &mut some.datums {
                one["role"] = role.as_str().into();
            }
            all.datums.append(&mut some.datums);
            all.count += some.count;
            all.counted_all &= some.counted_all;
        }
        all.newest(most);
        Ok(all)
    }

    /// The first datum that connects it in this role.
    fn first(&self, role: &str) -> Result<Option<Value>, Stop> {
        Ok(self.linking(role, 1)?.datums.into_iter().next())
    }

    /// What became of a note, in the words that a fact has for it.
    fn became(&self, connected_as: &[&str]) -> Result<Option<(&'static str, Value)>, Stop> {
        for (role, word) in [
            ("replaces", "corrected"),
            ("withdraws", "removed"),
            ("removes", "removed"),
            ("follows", "changed"),
        ] {
            if !connected_as.contains(&role) {
                continue;
            }
            if let Some(one) = self.first(role)? {
                return Ok(Some((word, one)));
            }
        }
        Ok(None)
    }
}

impl Linking {
    fn newest(&mut self, most: usize) {
        let number = |one: &Value| {
            let id = one["id"].as_str().unwrap_or_default();
            id.rsplit('/').next().and_then(|number| number.parse::<u64>().ok())
        };
        self.datums.sort_by_key(|one| std::cmp::Reverse(number(one)));
        self.datums.truncate(most);
    }

    /// The number of them, as a line of TOON or text.
    fn told(&self) -> Value {
        match self.counted_all {
            true => self.count.into(),
            false => format!("more than {}", self.count).into(),
        }
    }
}

/// A table of the answer: its name, its rows with identities, and how many there are.
struct Table {
    name: &'static str,
    rows: Vec<Value>,
    linking: Linking,
    /// The columns that hold an identity, which is shown with its name.
    named: &'static [&'static str],
}

fn strings(all: &Value) -> Vec<&str> {
    all.as_array().into_iter().flatten().filter_map(Value::as_str).collect()
}

/// What a datum connects itself, that is told in no other way.
fn own_connections(datum: &Value, is_fact: bool) -> Vec<Value> {
    let all = datum["connects"].as_object().into_iter().flatten();
    let all = all.filter(|(role, _)| {
        let role = role.as_str();
        let is_told = is_fact && matches!(role, "subject" | "field" | "value");
        // What a datum of DNA itself connects, such as a membership or a view, is all that it says.
        let is_structure = matches!(
            role,
            "added beside" | "starts at" | "ends at" | "replaces" | "follows" | "withdraws" | "removes"
        );
        !is_told && !(is_structure && (is_fact || role == "added beside"))
    });
    all.flat_map(|(role, to)| {
        to.as_array()
            .into_iter()
            .flatten()
            .map(move |to| json!({ "role": role, "links_to": to }))
    })
    .collect()
}

impl Show {
    pub fn understood(&self) -> Result<(), Stop> {
        // What one field holds is asked of the facts.
        if let Some(field) = &self.field {
            return Err(super::field_is_a_fact_command(
                &self.thing,
                field,
                self.history,
                &self.asked,
            ));
        }
        if self.history && self.at_a_moment() {
            let message =
                "`--at` and `--recorded-by` ask what held at one moment, and what became of a fact is told as \
                           it is now";
            let refused = json!({ "cause": "not-understood", "message": message });
            let mut then = self.typed(&self.thing, false);
            for (flag, value) in [("--at", &self.asked.at), ("--recorded-by", &self.asked.recorded_by)] {
                if let Some(value) = value {
                    then.extend(command(&[flag, value]));
                }
            }
            let offered = vec![self.typed(&self.thing, true), then];
            return Err(Stop::misread(refused, Told::Commands(offered, self.asked.view.clone())));
        }
        Ok(())
    }

    fn at_a_moment(&self) -> bool {
        self.asked.at.is_some() || self.asked.recorded_by.is_some()
    }

    /// This command on another datum, with the options that say whose datums are read, and in which scopes.
    fn typed(&self, thing: &str, history: bool) -> Vec<Word> {
        let mut all = command(&["datum", "show"]);
        all.push(steps::written(thing));
        if history {
            all.extend(command(&["--history"]));
        }
        self.asked_alike(all)
    }

    fn asked_alike(&self, mut all: Vec<Word>) -> Vec<Word> {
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

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let Some(view) = cli.view_in_use(self.asked.view.as_deref())? else {
            return self.as_captured(cli);
        };
        let names = cli.names(Some(&view));
        let id = names.datum(&self.thing)?;
        let mut asked = self.asked.resolved(&names)?;
        asked["view"] = view.as_str().into();
        let got = names.ask(&json!({ "do": "get", "ids": [id], "view": view }))?;
        let datum = &got["datums"][0];
        let connected_as = strings(&datum["connected_as"]);
        let is_fact = !datum["connects"]["subject"].is_null() && !datum["connects"]["field"].is_null();
        let reading = Reading {
            cli,
            names: &names,
            asked,
            id: id.clone(),
        };
        let table = facts::table(
            cli,
            &names,
            &reading.asked,
            (&id, &self.thing),
            (self.history, !self.at_a_moment()),
        )?;
        let head = self.head(&reading, datum, &table, &connected_as, is_fact)?;
        let most = if cli.out.is_json() || cli.out.full {
            LISTED
        } else {
            SHOWN
        };
        let mut tables = vec![];
        let own = own_connections(datum, is_fact);
        tables.push(Table {
            name: "connects",
            linking: Linking {
                count: own.len(),
                counted_all: true,
                datums: vec![],
            },
            rows: own,
            named: &["role", "links_to"],
        });
        tables.push(linked_by(match connected_as.contains(&"value") {
            true => reading.linking("value", most)?,
            false => Linking {
                counted_all: true,
                ..Linking::default()
            },
        }));
        if connected_as.contains(&"member") {
            tables.push(member_of(reading.linking("member", most)?));
        }
        let others: Vec<String> = connected_as
            .iter()
            .filter(|role| !HELD_BY.contains(role))
            .map(|role| (*role).to_owned())
            .collect();
        tables.push(connected_by(&reading, reading.all(&others, most)?));
        let members = match connected_as.contains(&"set") {
            true => Some(reading.linking("set", 1)?).filter(|members| members.count > 0),
            false => None,
        };
        let all = All {
            head,
            facts: table,
            tables,
            members,
            is_fact,
        };
        match cli.out.is_json() {
            true => all.json(&reading),
            false => self.shown(&reading, &view, all),
        }
    }

    /// The lines that say what the datum is, each with an identity where a name goes.
    fn head(
        &self,
        reading: &Reading<'_, '_>,
        datum: &Value,
        table: &facts::Table,
        connected_as: &[&str],
        is_fact: bool,
    ) -> Result<Map<String, Value>, Stop> {
        let names = reading.names;
        let mut head = Map::new();
        let mut put = |name: &str, value: Value| {
            if !value.is_null() {
                head.insert(name.into(), value);
            }
        };
        put("datum", datum["id"].clone());
        let named = table.detail.iter();
        let named = named.filter(|row| row["field"] == "name" && row["became"] == "holds");
        put("name", shown::together(named.map(|row| row["value"].clone()).collect()));
        let request = json!({ "thing": reading.id, "asked": reading.asked });
        let aliases = names.aliases_of(&request)?;
        if !aliases.is_empty() {
            put("aliases", aliases.into());
        }
        let mut marks = shown::marks(datum);
        if is_fact {
            put("about", datum["connects"]["subject"][0].clone());
            put("field", datum["connects"]["field"][0].clone());
            let (value, links_to) = links::columns(datum);
            put("value", value);
            put("links_to", links_to);
            // What became of it is told as it is now.
            if !self.at_a_moment() {
                let row = facts::row_of(names, &reading.asked, datum)?;
                for column in ["since", "until", "became", "into", "removed_by", "scope"] {
                    let is_empty = row[column].as_array().is_some_and(Vec::is_empty);
                    if !is_empty && !(column == "became" && row[column] == "holds") {
                        put(column, row[column].clone());
                    }
                }
                marks.extend(strings(&row["marks"]).into_iter().map(str::to_owned));
                marks.sort();
                marks.dedup();
            }
        } else {
            put("content", datum["content"].clone());
            let merged = names.merged_into(&reading.id)?;
            if connected_as.contains(&"duplicate") && merged != reading.id {
                put("merged_into", merged.into());
            }
            if let Some((became, by)) = reading.became(connected_as)? {
                put("became", became.into());
                match became {
                    "removed" => put("removed_by", by["recording"]["by"].clone()),
                    _ => put("into", json!([by["id"]])),
                }
            }
        }
        for part in ["by", "at", "from", "why"] {
            put(part, datum["recording"][part].clone());
        }
        if !marks.is_empty() {
            put("marks", marks.into());
        }
        Ok(head)
    }

    fn shown(&self, reading: &Reading<'_, '_>, view: &str, all: All) -> Result<(), Stop> {
        let (cli, names) = (reading.cli, reading.names);
        let known = cli.people_of(names, all.named())?;
        let mut told = Shown::new(cli.out.steps());
        for (name, value) in &all.head {
            told.put(
                name,
                match name.as_str() {
                    name if LABELLED.contains(&name) => shown::who(&known, value),
                    "into" => strings(value).join(" ").into(),
                    "marks" => strings(value).join("; ").into(),
                    _ => cli.out.cut(value.clone()),
                },
            );
        }
        let typed = names.said(&reading.id);
        let mut is_cut = false;
        let count = all.facts.detail.len();
        let none = match self.history {
            true => format!("0 facts about {:?}", self.thing),
            false => format!("0 facts hold about {:?}", self.thing),
        };
        if all.facts.shown.len() < count {
            told.put("facts_count", count);
            is_cut = true;
        }
        told.list("facts", all.facts.shown, &none);
        if let Some(empty) = all.facts.empty {
            told.put("holding", empty);
        }
        if all.facts.dropped {
            told.put("history_dropped", true);
        }
        let is_derived = all
            .tables
            .iter()
            .filter(|table| table.name == "connects")
            .any(|table| table.rows.iter().any(|row| row["role"] == "derived from"));
        for table in all.tables {
            if table.rows.is_empty() && table.name != "linked_by" {
                continue;
            }
            // One membership can put a datum in several sets, so rows are not counted.
            if table.linking.datums.len() < table.linking.count && table.name != "connects" {
                told.put(&format!("{}_count", table.name), table.linking.told());
                is_cut = true;
            }
            let mut rows: Vec<Map<String, Value>> =
                table.rows.iter().filter_map(|row| row.as_object().cloned()).collect();
            for row in &mut rows {
                for (column, value) in row.iter_mut() {
                    *value = match table.named.contains(&column.as_str()) {
                        true => shown::who(&known, value),
                        false => cli.out.cut(value.take()),
                    };
                }
            }
            let rows = shown::filled(rows, &["about", "field", "says", "scope"]);
            told.list(table.name, rows, &format!("0 facts link to {:?}", self.thing));
        }
        if let Some(members) = &all.members {
            told.put("members", members.told());
        }
        if is_cut && !cli.out.full {
            told.put("more", true);
            told.steps.again_full();
        }
        let mut next = vec![];
        for into in strings(&all.head.get("into").cloned().unwrap_or_default()) {
            next.push(self.typed(into, false));
        }
        if all.is_fact {
            let words = [command(&["fact", "show"]), written(&[&typed]), command(&["--history"])].concat();
            next.push(self.asked_alike(words));
        }
        if all.members.is_some() {
            next.push(self.asked_alike([command(&["set", "show"]), written(&[&typed])].concat()));
        }
        if is_derived {
            next.push([command(&["answer", "check"]), written(&[&typed])].concat());
        }
        if all.head.contains_key("aliases") {
            next.push([command(&["alias", "show"]), written(&[&typed])].concat());
        }
        match count {
            0 if !self.at_a_moment() => {
                let mut words = [command(&["fact", "add"]), written(&[&typed])].concat();
                words.push(format!("{FIELD}={VALUE}").into());
                words.extend([Word::from("--by"), IDENTITY.into()]);
                next.push(words);
            }
            0 => {}
            _ if !self.history => next.push(self.typed(&typed, true)),
            _ => {}
        }
        for words in next {
            told.steps.command(&words, Some(view));
        }
        cli.out.shown(told);
        Ok(())
    }

    /// Shows a datum as it was captured, where no view says what counts.
    fn as_captured(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(None);
        let asks_more = self.history
            || self.at_a_moment()
            || self.asked.include_all
            || !self.asked.only.is_empty()
            || !self.asked.scopes.is_empty();
        if asks_more || !(is_identity(&self.thing) || names.word(&self.thing)?.is_some()) {
            return Err(no_view());
        }
        let got = names.ask(&json!({ "do": "get", "ids": [self.thing] }))?;
        let datum = &got["datums"][0];
        let mut head = Map::new();
        for (name, value) in [
            ("datum", datum["id"].clone()),
            ("content", datum["content"].clone()),
            ("by", datum["recording"]["by"].clone()),
            ("at", datum["recording"]["at"].clone()),
        ] {
            if !value.is_null() {
                head.insert(name.into(), value);
            }
        }
        let marks = shown::marks(datum);
        if !marks.is_empty() || cli.out.is_json() {
            head.insert("marks".into(), marks.into());
        }
        let connects = own_connections(datum, false);
        let views = names.ask(&json!({ "do": "views" }))?;
        let views: Vec<&str> = views["views"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(steps::called)
            .collect();
        let note = match views.is_empty() {
            true => "the store has no view, so this is the datum as it was captured",
            false => "no view is named, so this is the datum as it was captured. A view tells what holds for it",
        };
        if cli.out.is_json() {
            head.insert("connects".into(), connects.into());
            head.insert("note".into(), note.into());
            head.insert("names".into(), got["names"].clone());
            cli.out.json(&head.into());
            return Ok(());
        }
        let known = cli.people_of(
            &names,
            connects.iter().map(|row| &row["links_to"]).chain(head.get("by")),
        )?;
        let mut told = Shown::new(cli.out.steps());
        for (name, value) in head {
            let value = match name.as_str() {
                "by" => shown::who(&known, &value),
                "marks" => strings(&value).join("; ").into(),
                _ => cli.out.cut(value),
            };
            told.put(&name, value);
        }
        if !connects.is_empty() {
            let rows = connects
                .iter()
                .map(|row| json!({ "role": row["role"], "links_to": shown::who(&known, &row["links_to"]) }));
            told.put("connects", rows.collect::<Vec<_>>());
        }
        told.put("note", note);
        for view in views.into_iter().take(MOST_OFFERED) {
            told.steps.offer(&["datum", "show", &self.thing], Some(view));
        }
        if told.steps.is_empty() {
            told.steps.offer(&["change", "recent"], None);
        }
        cli.out.shown(told);
        Ok(())
    }
}

/// All that is told of a datum.
struct All {
    head: Map<String, Value>,
    facts: facts::Table,
    tables: Vec<Table>,
    members: Option<Linking>,
    is_fact: bool,
}

impl All {
    /// Every identity that is shown with its name.
    fn named(&self) -> impl Iterator<Item = &Value> {
        let rows = self.tables.iter().flat_map(|table| {
            table
                .rows
                .iter()
                .flat_map(|row| table.named.iter().map(move |column| &row[*column]))
        });
        self.head
            .iter()
            .filter(|(name, _)| LABELLED.contains(&name.as_str()))
            .map(|(_, value)| value)
            .chain(rows)
    }

    fn json(self, reading: &Reading<'_, '_>) -> Result<(), Stop> {
        let facts = &self.facts.detail;
        let of_facts = facts
            .iter()
            .flat_map(|row| [&row["field"], &row["links_to"], &row["by"], &row["removed_by"]]);
        let known = reading.cli.people_of(reading.names, self.named().chain(of_facts))?;
        let mut answer = self.head.clone();
        for name in ["name", "content"] {
            answer.entry(name).or_insert(Value::Null);
        }
        for name in ["aliases", "marks"] {
            answer.entry(name).or_insert(json!([]));
        }
        answer.insert("facts_count".into(), facts.len().into());
        answer.insert("history_dropped".into(), self.facts.dropped.into());
        answer.insert("facts".into(), facts.clone().into());
        let mut put = |name: &str, linking: &Linking| {
            answer.insert(format!("{name}_count"), linking.count.into());
            if !linking.counted_all {
                answer.insert(format!("{name}_counted_all"), false.into());
            }
        };
        let mut rows = vec![];
        let mut of_a_set = false;
        for table in self.tables {
            put(table.name, &table.linking);
            of_a_set |= table.name == "member_of";
            rows.push((table.name, table.rows));
        }
        if !of_a_set {
            put(
                "member_of",
                &Linking {
                    counted_all: true,
                    ..Linking::default()
                },
            );
            rows.push(("member_of", vec![]));
        }
        put(
            "members",
            &self.members.unwrap_or(Linking {
                counted_all: true,
                ..Linking::default()
            }),
        );
        for (name, rows) in rows {
            answer.insert(name.into(), rows.into());
        }
        answer.insert("names".into(), known["names"].clone());
        reading.cli.out.json(&answer.into());
        Ok(())
    }
}

/// A row, with the scope when it has one.
fn in_scope(mut row: Value, one: &Value) -> Value {
    if !one["scope"].is_null() {
        row["scope"] = one["scope"].clone();
    }
    row
}

fn alike(mut rows: Vec<Value>) -> Vec<Value> {
    if rows.iter().any(|row| !row["scope"].is_null()) {
        for row in &mut rows {
            row["scope"] = row["scope"].take();
        }
    }
    rows
}

/// The facts whose value links to it.
fn linked_by(linking: Linking) -> Table {
    let row = |one: &Value| {
        let row = json!({
            "from": one["connects"]["subject"][0], "field": one["connects"]["field"][0],
            "by": one["recording"]["by"], "fact": one["id"],
        });
        in_scope(row, one)
    };
    Table {
        name: "linked_by",
        rows: alike(linking.datums.iter().map(row).collect()),
        linking,
        named: &["from", "field", "by"],
    }
}

/// The sets that it is in.
fn member_of(linking: Linking) -> Table {
    let rows = linking.datums.iter().flat_map(|one| {
        let sets = one["connects"]["set"].as_array().into_iter().flatten();
        sets.map(move |set| {
            let row = json!({ "set": set, "by": one["recording"]["by"], "membership": one["id"] });
            in_scope(row, one)
        })
    });
    Table {
        name: "member_of",
        rows: alike(rows.collect()),
        linking,
        named: &["set", "by"],
    }
}

/// Every other datum that connects it, such as an answer to it, a fact because of it, or a note about it.
fn connected_by(reading: &Reading<'_, '_>, linking: Linking) -> Table {
    let row = |one: &Value| {
        let is_fact = !one["connects"]["field"].is_null();
        let about = if is_fact {
            one["connects"]["subject"][0].clone()
        } else {
            Value::Null
        };
        let row = json!({
            "role": one["role"], "datum": one["id"], "about": about, "field": one["connects"]["field"][0],
            "says": reading.cli.says(&reading.asked, one), "by": one["recording"]["by"],
        });
        in_scope(row, one)
    };
    Table {
        name: "connected_by",
        rows: alike(linking.datums.iter().map(row).collect()),
        linking,
        named: &["role", "about", "field", "by"],
    }
}

#[cfg(test)]
mod tests {
    use super::HELD_BY;
    use crate::service::is_a_word;

    #[test]
    fn each_role_that_holds_a_thing_together_is_a_word_of_dna() {
        for role in HELD_BY {
            assert!(is_a_word(role), "R1046: {role}");
        }
    }
}
