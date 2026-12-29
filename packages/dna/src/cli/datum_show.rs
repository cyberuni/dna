//! `datum show`: all about one datum, whether it is a thing, a note or a fact (reach#R1046 to R1048).

use super::{
    facts::{
        command, replaced_by,
        show::{self as facts, asked_in, asked_there},
        written,
    },
    included::Placed,
    links::{self, MOST_OFFERED},
    names::{is_identity, no_view, Names},
    paging::{Limited, EVERY},
    run::{hides_members, identities, tell_outside, Cli, Stop, Told, LISTED},
    shown::{self, Shown},
    stale,
    steps::{self, Word, FIELD, IDENTITY, VALUE},
    Asked,
};
use crate::service::for_a_reader;
use clap::Args;
use serde_json::{json, Map, Value};

/// The most datums that DNA looks at to count those that connect one, in one role.
pub const COUNTED: usize = 100_000;

/// The roles in which DNA connects what it holds itself: an alias, a merge, a view, a removal, the start of one, and who
/// recorded it. That it recorded something because of a datum is no such role, and is shown. What it holds so is told in another way, or belongs to no answer about a datum.
const HELD_BY: [&str; 25] = [
    "alias",
    "by",
    "by_rule",
    "copied",
    "dropped",
    "duplicate",
    "edits_as",
    "ends_at",
    "erased",
    "field",
    "from",
    "includes",
    "may_drop",
    "may_erase",
    "of",
    "reads",
    "recorded",
    "recorded_in",
    "removes",
    "starts_at",
    "timeline",
    "type",
    "typed",
    "view",
    "withdraws",
];

/// Which of those that connect a datum in a role are in the table `connected_by`. The others are in a table of their own, or they are what DNA holds itself.
fn beside_the_tables(role: &str) -> Option<(&'static str, &'static str)> {
    match role {
        "member" | "set" => Some(("not_kind", "membership")),
        "subject" | "value" => Some(("not_kind", "fact")),
        role if HELD_BY.contains(&role) => Some(("not_kind", "held")),
        _ => None,
    }
}

/// Said when a number above it was typed, or `all`, and there are more.
const MOST_ROWS: &str = "DNA shows 100 rows at most of a table other than facts. A request gives the rest";

/// The lines that hold an identity, which is shown with its name.
const LABELLED: [&str; 9] = [
    "about",
    "field",
    "links_to",
    "merged_from",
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
    limited: Limited,
    #[command(flatten)]
    asked: Asked,
}

/// Whether a thing or a note was erased with everything about it.
fn is_erased_whole(datum: &Value) -> bool {
    let is_fact = !datum["connects"]["subject"].is_null() && !datum["connects"]["field"].is_null();
    datum["gone"] == "erased" && !is_fact && !strings(&datum["removed_by"]).is_empty()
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
    /// It was erased as a whole, so nothing that was erased with it is told.
    is_erased: bool,
}

impl Reading<'_, '_> {
    /// What the datum is called. That is told whoever said it, also where only what some people recorded is shown
    /// (ask#R239).
    fn called(&self, table: &facts::Table) -> Result<Vec<Value>, Stop> {
        if self.asked["only"].is_null() {
            let named = table.detail.iter();
            let named = named.filter(|row| row["field"] == "dna:name" && row["became"] == "holds");
            return Ok(named.map(|row| row["value"].clone()).collect());
        }
        let mut asked = self.asked.clone();
        if let Some(asked) = asked.as_object_mut() {
            asked.shift_remove("only");
        }
        let request = json!({ "do": "state", "thing": self.id, "field": "dna:name", "asked": asked });
        let answer = self.names.ask(&request)?;
        let states = answer["state"].as_array().into_iter().flatten();
        let facts = states.flat_map(|state| state["facts"].as_array().into_iter().flatten());
        Ok(facts.map(|fact| links::columns(fact).0).collect())
    }

    /// The datums of some kinds that connect it in this role, the ones recorded last, and how many there are. What
    /// connects one that it was merged with connects it too.
    fn linking(&self, role: &str, kinds: Option<(&str, &str)>, most: usize) -> Result<Linking, Stop> {
        let mut request = json!({
            "do": "connecting", "connects": [{ "role": role, "to": self.id }], "asked": self.asked,
            "part": { "from": "last", "most": most }, "count_to": COUNTED, "merged_too": true,
        });
        if let Some((which, kind)) = kinds {
            request[which] = kind.into();
        }
        // To leave some out, it has to know them.
        if self.is_erased {
            request["part"]["most"] = LISTED.into();
        }
        let answer = self.names.ask(&request)?;
        let mut linking = Linking {
            counted_all: true,
            ..Linking::default()
        };
        for scope in answer["answers"].as_array().into_iter().flatten() {
            let mut found = 0;
            let count = scope["count"]
                .as_u64()
                .and_then(|count| usize::try_from(count).ok())
                .unwrap_or(0);
            linking.counted_all &= scope["counted_all"] == true;
            for one in scope["datums"].as_array().into_iter().flatten() {
                // What was looked at to count can hold fewer that count than were found from the newest on.
                found += 1;
                let mut one = one.clone();
                one["scope"] = scope["scope"].clone();
                linking.datums.push(one);
            }
            linking.count += count.max(found);
        }
        let all = linking.datums.len();
        if self.is_erased {
            linking.datums.retain(|one| one["gone"].is_null());
        } else {
            let along = self.erased_along(&linking.datums)?;
            if !along.is_empty() && most < LISTED {
                let mut all = self.linking(role, kinds, LISTED)?;
                all.newest(most);
                return Ok(all);
            }
            linking.datums.retain(|one| !along.iter().any(|id| one["id"] == **id));
        }
        linking.count -= all - linking.datums.len();
        linking.newest(most);
        Ok(linking)
    }

    /// The datums that connect it in any of these roles, and that no other table has.
    fn all(&self, roles: &[&str], most: usize) -> Result<Linking, Stop> {
        let mut all = Linking {
            counted_all: true,
            ..Linking::default()
        };
        for role in roles {
            let mut some = self.linking(role, beside_the_tables(role), most)?;
            for one in &mut some.datums {
                one["role"] = (*role).into();
            }
            all.datums.append(&mut some.datums);
            all.count += some.count;
            all.counted_all &= some.counted_all;
        }
        all.newest(most);
        Ok(all)
    }

    /// How many things and notes were worked out from it, and how many of these are stale (reach#R1082).
    fn derived(&self, stale: bool) -> Result<Linking, Stop> {
        let answer = self.names.ask(&json!({
            "do": "search", "derived_from": [self.id], "stale": stale, "most": 1, "asked": self.asked,
        }))?;
        let mut all = Linking {
            counted_all: true,
            ..Linking::default()
        };
        for scope in answer["answers"].as_array().into_iter().flatten() {
            let count = scope["count"].as_u64().and_then(|count| usize::try_from(count).ok());
            all.count += count.unwrap_or(0);
            all.counted_all &= scope["counted_all"] == true;
        }
        Ok(all)
    }

    /// Of some datums, those that are erased and are about nothing but what was erased as a whole (reach#R1176).
    fn erased_along(&self, datums: &[Value]) -> Result<Vec<String>, Stop> {
        let erased = || datums.iter().filter(|one| one["gone"] == "erased");
        let mut about: Vec<&str> = erased().flat_map(|one| strings(&one["connects"]["subject"])).collect();
        about.sort_unstable();
        about.dedup();
        if about.is_empty() {
            return Ok(vec![]);
        }
        let got = self.got(&about)?;
        let whole: Vec<&Value> = got
            .iter()
            .filter(|one| is_erased_whole(one))
            .map(|one| &one["id"])
            .collect();
        let is_whole = |of: &&str| whole.iter().any(|id| **id == **of);
        let is_along = |one: &&Value| {
            let about = strings(&one["connects"]["subject"]);
            !about.is_empty() && about.iter().all(is_whole)
        };
        let along = erased().filter(is_along);
        Ok(along.filter_map(|one| Some(one["id"].as_str()?.into())).collect())
    }

    fn got<S: AsRef<str>>(&self, ids: &[S]) -> Result<Vec<Value>, Stop> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let ids: Vec<&str> = ids.iter().map(AsRef::as_ref).collect();
        let got = self
            .names
            .ask(&json!({ "do": "get", "ids": ids, "view": self.asked["view"] }))?;
        Ok(got["datums"].as_array().cloned().unwrap_or_default())
    }

    /// What became of a note, in the words that a fact has for it, and the datums that say so.
    /// Only what was done to this very datum counts, and not what was done to one that it was merged with.
    fn became(&self, datum: &Value) -> Result<Option<Became>, Stop> {
        // A correction stands also when the time of what it says is over, so it is not asked for as what holds is.
        let corrected_by = strings(&datum["corrected_by"]);
        if !corrected_by.is_empty() {
            let by = self.got(&corrected_by)?;
            let (into, withdrawn): (Vec<Value>, Vec<Value>) =
                by.into_iter().partition(|one| one["connects"]["withdraws"].is_null());
            return Ok(Some(match into.is_empty() {
                true => Became {
                    word: "removed",
                    by: withdrawn,
                },
                false => Became {
                    word: "corrected",
                    by: into,
                },
            }));
        }
        // What was removed takes what replaced it along, so the removal need not name this one.
        let removed_by = strings(&datum["removed_by"]);
        if !removed_by.is_empty() {
            return Ok(Some(Became {
                word: "removed",
                by: self.got(&removed_by)?,
            }));
        }
        let followed_by = strings(&datum["followed_by"]);
        if !followed_by.is_empty() {
            return Ok(Some(Became {
                word: "changed",
                by: self.got(&followed_by)?,
            }));
        }
        Ok(None)
    }
}

struct Became {
    word: &'static str,
    by: Vec<Value>,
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

    /// The number of them with what is counted: a thing can have several texts that were worked out from one datum.
    fn told_things(&self) -> Value {
        let what = if self.count == 1 {
            "thing or note"
        } else {
            "things or notes"
        };
        match (self.count, self.counted_all) {
            (0, false) => "none found, but DNA did not look at all of them".into(),
            (count, true) => format!("{count} {what}").into(),
            (count, false) => format!("at least {count} {what}").into(),
        }
    }

    /// The number of them, as a line of TOON or text.
    fn told(&self) -> Value {
        match self.counted_all {
            true => self.count.into(),
            false => format!("at least {}", self.count).into(),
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

/// What a datum connects itself, that no line of it tells already. Without lines, that is everything.
fn own_connections(datum: &Value, told: Option<&Map<String, Value>>) -> Vec<Value> {
    let is_line = |line: &str| told.is_some_and(|head| head.contains_key(line));
    // The line names the first, and a fact that a program made can have more.
    let is_told = |role: &str, to: &Value| match role {
        "subject" => is_line("about") && *to == datum["connects"][role][0],
        "field" => is_line("field") && *to == datum["connects"][role][0],
        "starts_at" => is_line("since") && *to == datum["connects"][role][0],
        "ends_at" => is_line("until") && *to == datum["connects"][role][0],
        "claimed_in" => told.is_some_and(|head| head.get("scope") == Some(to)),
        "value" => is_line("links_to"),
        // A fact that was said as one value beside the others names its own field for that.
        "added_beside" => told.is_some() && *to == datum["connects"]["field"][0],
        _ => false,
    };
    let all = datum["connects"].as_object().into_iter().flatten();
    all.flat_map(|(role, all)| all.as_array().into_iter().flatten().map(move |to| (role, to)))
        .filter(|(role, to)| !is_told(role, to))
        .map(|(role, to)| json!({ "role": role, "links_to": to }))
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

    /// This command on another datum, with the options that say what is seen, and in which scopes.
    fn typed(&self, thing: &str, history: bool) -> Vec<Word> {
        let mut all = command(&["datum", "show"]);
        all.push(steps::written(thing));
        if history {
            all.extend(command(&["--history"]));
        }
        self.asked_alike(all)
    }

    /// This command, about what holds in another scope.
    fn typed_in(&self, thing: &str, scope: &str) -> Vec<Word> {
        let mut words = [command(&["datum", "show"]), vec![steps::written(thing)]].concat();
        if self.history {
            words.extend(command(&["--history"]));
        }
        asked_there(words, &self.asked, scope)
    }

    /// Another command that asks this, also as of the moment that was typed.
    fn asked_as_then(&self, mut all: Vec<Word>) -> Vec<Word> {
        if let Some(moment) = &self.asked.recorded_by {
            all.extend(command(&["--recorded-by", moment]));
        }
        self.asked_alike(all)
    }

    fn asked_alike(&self, all: Vec<Word>) -> Vec<Word> {
        asked_in(all, &self.asked, &self.asked.scopes)
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.asking(&self.asked);
        let Ok(view) = names.view_if_needed() else {
            return self.as_captured(cli);
        };
        // The view says how a name is read, so it comes first.
        let mut asked = self.asked.resolved(&names)?;
        let id = names.datum(&self.thing)?;
        asked["view"] = view.into();
        let got = names.ask(&json!({
            "do": "get", "ids": [id], "view": view, "takes_over": ["starts_at", "claimed_in", "derived_from"],
            "views_too": true,
        }))?;
        let datum = &got["datums"][0];
        // What connects one that it was merged with is told here too.
        let mut connected_as = strings(&datum["connected_as"]);
        connected_as.extend(strings(&datum["merged_connected_as"]));
        connected_as.sort_unstable();
        connected_as.dedup();
        let is_fact = !datum["connects"]["subject"].is_null() && !datum["connects"]["field"].is_null();
        let is_erased = is_erased_whole(datum);
        let reading = Reading {
            cli,
            names: &names,
            asked,
            id: id.clone(),
            is_erased,
        };
        let mut table = facts::table(
            cli,
            &names,
            &reading.asked,
            (&id, &self.thing),
            (self.history, !self.at_a_moment()),
        )?;
        let erased = table.erased();
        table.leave_out(&match is_erased {
            true => erased,
            false => reading.erased_along(&reading.got(&erased)?)?,
        });
        // What became of a fact is told as the facts tell it.
        let became = match is_fact {
            true => None,
            // It is told as it is now, as of a fact.
            false if self.at_a_moment() => None,
            false => reading.became(datum)?,
        };
        // What replaced a kept answer is one too, also when it does not say again what it was made from.
        let is_kept = !self.at_a_moment() && became.is_none() && stale::is_kept(&replaced_by(&names, datum)?);
        let head = self.head(&reading, datum, &table, became.as_ref(), (is_fact, is_kept))?;
        let most = cli.out.rows().min(LISTED);
        let mut tables = vec![];
        let own = own_connections(datum, Some(&head));
        tables.push(Table {
            name: "connects",
            linking: Linking {
                count: own.len(),
                counted_all: true,
                datums: vec![],
            },
            rows: own.into_iter().take(most).collect(),
            named: &["role", "links_to"],
        });
        tables.push(linked_by(match connected_as.contains(&"value") {
            true => reading.linking("value", Some(("kind", "fact")), most)?,
            false => Linking {
                counted_all: true,
                ..Linking::default()
            },
        }));
        if connected_as.contains(&"member") {
            tables.push(member_of(reading.linking(
                "member",
                Some(("kind", "membership")),
                most,
            )?));
        }
        let others: Vec<&str> = connected_as.to_vec();
        tables.push(connected_by(&reading, reading.all(&others, most)?));
        let of_it = json!({ "do": "members", "set": id, "part": { "most": 1 }, "asked": reading.asked });
        let of_it = names.ask(&of_it)?;
        let hides_members = hides_members(&of_it);
        // A list tells how many are on it, also when that is none (datums#R1046).
        let members = match of_it["is_list"] == true {
            true => Some(reading.linking("set", Some(("kind", "membership")), 1)?),
            false => None,
        };
        let derived = match reading.asked["at"].is_null() {
            true => {
                let all = reading.derived(false)?;
                let stale = match all.count == 0 && all.counted_all {
                    true => Linking {
                        counted_all: true,
                        ..Linking::default()
                    },
                    false => reading.derived(true)?,
                };
                Some([all, stale])
            }
            false => None,
        };
        // A view has its name as its content. Its own command shows what it includes (reach#R1243).
        let view_shown_as = match datum["content"].is_string() && !cli.out.is_json() {
            true => names.view_shown_as(&id)?,
            false => None,
        };
        let all = All {
            view_shown_as,
            placed: Placed::told(&got),
            head,
            facts: table,
            tables,
            members,
            hides_members,
            is_fact,
            derived,
        };
        match cli.out.is_json() {
            true => all.json(&reading),
            false => self.shown(&reading, view, all),
        }
    }

    /// The lines that say what the datum is, each with an identity where a name goes.
    fn head(
        &self,
        reading: &Reading<'_, '_>,
        datum: &Value,
        table: &facts::Table,
        became: Option<&Became>,
        (is_fact, is_kept): (bool, bool),
    ) -> Result<Map<String, Value>, Stop> {
        let names = reading.names;
        let mut head = Map::new();
        let mut put = |name: &str, value: Value| {
            if !value.is_null() {
                head.insert(name.into(), value);
            }
        };
        put("datum", datum["id"].clone());
        put("name", shown::together(reading.called(table)?));
        let request = json!({ "thing": reading.id, "asked": reading.asked });
        let aliases = names.aliases_of(&request)?;
        if !aliases.is_empty() {
            put("aliases", aliases.into());
        }
        let mut marks = shown::marks(datum);
        // The line `became` tells it.
        marks.retain(|mark| mark != "removed");
        if is_fact {
            put("about", datum["connects"]["subject"][0].clone());
            put("field", datum["connects"]["field"][0].clone());
            let (value, links_to) = links::columns(datum);
            put("value", value);
            put("links_to", links_to);
            // What became of it is told as it is now.
            if self.at_a_moment() {
                let (since, scope) = facts::since_and_scope(names, &reading.asked, datum)?;
                put("since", since);
                put("scope", scope);
            } else {
                let row = facts::row_of(names, &reading.asked, datum)?;
                for column in ["since", "until", "became", "into", "removed_by", "scope"] {
                    let is_empty = row[column].as_array().is_some_and(Vec::is_empty);
                    if !is_empty && !(column == "became" && row[column] == "holds") {
                        put(column, row[column].clone());
                    }
                }
                // Without an identity here it was withdrawn, which nobody can take back so.
                if row["became"] == "removed" {
                    put("removal", datum["removed_by"][0].clone());
                }
                marks.extend(strings(&row["marks"]).into_iter().map(str::to_owned));
                marks.sort();
                marks.dedup();
            }
        } else {
            put("content", datum["content"].clone());
            if let Some(became) = became {
                put("became", became.word.into());
                match became.word {
                    "removed" => {
                        // Of what was erased as a whole, the erasure is told.
                        let is_erasure = |one: &&Value| !one["connects"]["erased"].is_null();
                        let removal = became.by.iter().find(is_erasure).unwrap_or(&became.by[0]);
                        put("removed_by", removal["recording"]["by"].clone());
                        put("removed_at", removal["recording"]["at"].clone());
                        if !reading.is_erased && !removal["connects"]["removes"].is_null() {
                            put("removal", removal["id"].clone());
                        }
                    }
                    _ => put("into", became.by.iter().map(|one| one["id"].clone()).collect()),
                }
            }
        }
        let holds = !head.contains_key("became");
        let told = match is_kept && holds {
            true => stale::of(names, &reading.asked, std::slice::from_ref(&reading.id))?.remove(&reading.id),
            // Else what is told of the fact that gives its name.
            false => {
                let mut rows = table.detail.iter();
                let name = rows.find(|row| {
                    let is_name = row["field"] == "dna:name" && row["became"] == "holds";
                    is_name && row["fact"].as_str().is_some_and(|fact| table.stale.contains_key(fact))
                });
                name.and_then(|row| table.stale.get(row["fact"].as_str()?)).cloned()
            }
        };
        if let Some(told) = told {
            match reading.cli.out.is_json() {
                true => told.put(&mut head),
                false => {
                    let columns = told.columns(reading.cli).into_iter();
                    let columns = columns.filter(|(_, words)| words != "");
                    head.extend(columns.map(|(name, words)| (name.to_owned(), words)));
                }
            }
        }
        let mut put = |name: &str, value: Value| {
            if !value.is_null() {
                head.insert(name.into(), value);
            }
        };
        if !self.history {
            put(
                "note",
                facts::left_out(names, &self.asked, &reading.asked, &reading.id, None)?.into(),
            );
        }
        if !datum["merged_with"].is_null() {
            match &datum["merged_into"] {
                into if *into != reading.id => put("merged_into", into.clone()),
                _ => put("merged_from", datum["merged_with"].clone()),
            }
        }
        let recorded: &[&str] = if reading.is_erased {
            &[]
        } else {
            &["by", "recorded_at", "from", "why"]
        };
        let recording = for_a_reader(datum["recording"].clone());
        for part in recorded.iter().copied() {
            put(part, recording[part].clone());
        }
        if !marks.is_empty() {
            put("marks", marks.into());
        }
        Ok(head)
    }

    fn shown(&self, reading: &Reading<'_, '_>, view: Option<&str>, mut all: All) -> Result<(), Stop> {
        let (cli, names) = (reading.cli, reading.names);
        let mut merged_count = None;
        if let Some(Value::Array(merged)) = all.head.get_mut("merged_from") {
            if merged.len() > cli.out.rows() {
                merged_count = Some(merged.len());
                merged.truncate(cli.out.rows());
            }
        }
        let known = cli.people_of(names, all.named())?;
        let mut told = Shown::new(cli.out.steps());
        for (name, value) in &all.head {
            told.put(
                name,
                match name.as_str() {
                    name if LABELLED.contains(&name) => shown::who(&known, value),
                    "into" => strings(value).join(" ").into(),
                    "marks" => strings(value).join("; ").into(),
                    // It is short already.
                    "stale" | "unsure" => value.clone(),
                    _ => cli.out.cut(value.clone()),
                },
            );
        }
        all.placed.put(&mut told, view);
        cli.tell_outside_of_view(names, &reading.id, &mut told)?;
        let typed = names.said(&reading.id);
        let mut is_cut = false;
        if let Some(count) = merged_count {
            told.put("merged_from_count", count);
            is_cut = true;
        }
        let count = all.facts.count;
        let none = match self.history {
            true => format!("0 facts about {:?}", self.thing),
            false => format!("0 facts hold about {:?}", self.thing),
        };
        let none = self.asked.nothing(none);
        if all.facts.shown.len() < count || !all.facts.counted_all {
            let counted = Linking {
                datums: vec![],
                count,
                counted_all: all.facts.counted_all,
            };
            told.put("facts_count", counted.told());
            is_cut = true;
        }
        if !reading.is_erased || count > 0 {
            told.list("facts", all.facts.shown, &none);
        }
        if let Some(empty) = all.facts.empty {
            told.put("holding", self.asked.nothing(empty));
        }
        if all.facts.dropped {
            told.put("history_dropped", true);
        }
        let also_in = all.facts.also_in.clone();
        if !also_in.is_empty() {
            told.put("also_holds_in", cli.named(names, &also_in)?);
        }
        for table in all.tables {
            let says_none = table.name == "linked_by" && !reading.is_erased;
            if table.rows.is_empty() && table.linking.counted_all && !says_none {
                continue;
            }
            // One membership can put a datum in several sets, so its rows are not counted.
            let listed = match table.name {
                "connects" => table.rows.len(),
                _ => table.linking.datums.len(),
            };
            if listed < table.linking.count || !table.linking.counted_all {
                told.put(&format!("{}_count", table.name), table.linking.told());
                is_cut = true;
            }
            // Only the count says something, when none was found among as many as DNA looks at.
            if table.rows.is_empty() && table.name != "linked_by" {
                continue;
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
            told.list(
                table.name,
                rows,
                &self.asked.nothing(format!("0 facts link to {:?}", self.thing)),
            );
        }
        if let Some(members) = &all.members {
            told.put("members", members.told());
        }
        if all.hides_members {
            tell_outside(reading.names, cli.out.words(), &reading.id, &reading.asked, &mut told)?;
        }
        let mut searches = vec![];
        if let Some([derived, stale]) = &all.derived {
            let mut search = command(&["datum", "search", "--derived-from", &typed]);
            for (name, linking) in [("derived_from_it", derived), ("stale_from_it", stale)] {
                if linking.count > 0 || !linking.counted_all {
                    told.put(name, linking.told_things());
                }
                if linking.count > 0 {
                    searches.push(self.asked_as_then(search.clone()));
                }
                search.extend(command(&["--stale"]));
            }
        }
        if is_cut {
            told.put("more", true);
            // It would show no more than `--limit all`, which was typed.
            if cli.out.rows() < EVERY {
                told.steps.again_whole(view);
            }
            if cli.out.rows() > LISTED {
                told.put("note", MOST_ROWS);
            }
        }
        let mut next: Vec<Vec<Word>> = also_in
            .iter()
            .filter_map(Value::as_str)
            .take(MOST_OFFERED)
            .map(|scope| self.typed_in(&typed, scope))
            .collect();
        for into in strings(&all.head.get("into").cloned().unwrap_or_default()) {
            next.push(self.typed(into, false));
        }
        if let Some(removal) = all.head.get("removal").and_then(Value::as_str) {
            if names.stays(removal).is_none() {
                next.push(
                    [
                        command(&["datum", "remove", removal]),
                        vec!["--by".into(), IDENTITY.into()],
                    ]
                    .concat(),
                );
            }
        }
        if all.is_fact {
            let words = [command(&["fact", "show"]), written(&[&typed]), command(&["--history"])].concat();
            next.push(self.asked_alike(words));
        }
        if all.members.is_some() {
            next.push(self.asked_alike([command(&["list", "show"]), written(&[&typed])].concat()));
        }
        next.append(&mut searches);
        if all.head.contains_key("aliases") {
            next.push([command(&["alias", "show"]), written(&[&typed])].concat());
        }
        match count {
            // Nothing more is said of what is removed.
            0 if all.head.get("became") == Some(&"removed".into()) => {}
            0 if !self.at_a_moment() => {
                if !self.history && !self.asked.only.is_empty() {
                    next.push(self.typed(&typed, true));
                }
                let mut words = [command(&["fact", "add"]), written(&[&typed])].concat();
                words.push(format!("{FIELD}={VALUE}").into());
                words.extend([Word::from("--by"), IDENTITY.into()]);
                next.push(words);
            }
            0 => {}
            _ if !self.history => next.push(self.typed(&typed, true)),
            _ => {}
        }
        if view.is_none() {
            // The others need a view, and none is in use.
            next.retain(|words| words.contains(&Word::from("--all")));
        }
        if let Some(shown_as) = &all.view_shown_as {
            let words = [command(&["view", "show"]), written(&[shown_as])].concat();
            told.steps.command(&words, None);
        }
        for words in next {
            told.steps.command(&words, view);
        }
        if told.steps.is_empty() {
            told.steps.offer(&["datum"], view);
        }
        cli.out.shown(told);
        Ok(())
    }

    /// Shows a datum as it was captured, where no view says what counts.
    fn as_captured(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(None);
        let asks_more =
            self.history || self.at_a_moment() || !self.asked.only.is_empty() || !self.asked.scopes.is_empty();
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
            ("recorded_at", datum["recording"]["at"].clone()),
        ] {
            if !value.is_null() {
                head.insert(name.into(), value);
            }
        }
        let marks = shown::marks(datum);
        if !marks.is_empty() || cli.out.is_json() {
            head.insert("marks".into(), marks.into());
        }
        let mut connects = own_connections(datum, None);
        let count = connects.len();
        connects.truncate(cli.out.rows().min(LISTED));
        let views = names.ask(&json!({ "do": "views", "most": MOST_OFFERED }))?;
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
            head.insert("connects_count".into(), count.into());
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
            if connects.len() < count {
                told.put("connects_count", count);
            }
            told.put("connects", rows.collect::<Vec<_>>());
            if connects.len() < count {
                told.put("more", true);
                if cli.out.rows() < LISTED {
                    told.steps.again_whole(None);
                }
            }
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
    /// What `view show` takes for this datum, when it is a view.
    view_shown_as: Option<String>,
    /// Which views include it, and whether this one takes it out.
    placed: Placed,
    head: Map<String, Value>,
    facts: facts::Table,
    tables: Vec<Table>,
    members: Option<Linking>,
    /// Whether it has members that the view leaves out.
    hides_members: bool,
    is_fact: bool,
    /// What was derived from it, and what of that is stale.
    derived: Option<[Linking; 2]>,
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
        let rows = reading.cli.out.rows();
        let facts = &self.facts.detail;
        let facts = &facts[..facts.len().min(rows)];
        let mut answer = self.head.clone();
        if let Some(Value::Array(merged)) = answer.get_mut("merged_from") {
            let count = merged.len();
            merged.truncate(rows);
            if count > rows {
                answer.insert("merged_from_count".into(), count.into());
            }
        }
        for name in ["name", "content"] {
            answer.entry(name).or_insert(Value::Null);
        }
        for name in ["aliases", "marks"] {
            answer.entry(name).or_insert(json!([]));
        }
        answer.insert("facts_count".into(), self.facts.detail.len().into());
        answer.insert("history_dropped".into(), self.facts.dropped.into());
        answer.insert("facts".into(), facts.to_vec().into());
        answer.insert("also_holds_in".into(), self.facts.also_in.clone().into());
        let mut put = |name: &str, linking: &Linking| {
            answer.insert(format!("{name}_count"), linking.count.into());
            if !linking.counted_all {
                answer.insert(format!("{name}_counted_all"), false.into());
            }
        };
        if let Some([derived, stale]) = &self.derived {
            put("derived_from_it", derived);
            put("stale_from_it", stale);
        }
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
        let outside = reading.names.not_in_view(std::slice::from_ref(&reading.id))?;
        if !outside.is_empty() {
            answer.insert("not_in_view".into(), outside.into());
        }
        if self.hides_members {
            answer.insert("members_outside".into(), true.into());
        }
        let mut answer = Value::from(answer);
        self.placed.put_json(&mut answer);
        let ids = identities(&answer);
        reading.cli.name_all(reading.names, &mut answer, &ids)?;
        reading.cli.out.json(&answer);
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
        for role in HELD_BY.into_iter() {
            assert!(is_a_word(role), "R1046: {role}");
        }
    }
}
