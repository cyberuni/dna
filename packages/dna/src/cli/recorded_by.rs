//! `datum remove --recorded-by`, which takes back what one person recorded in a view (reach#R1343).

use super::{
    facts::{command, with_by, written},
    names::Names,
    run::{Cli, Stop},
    shown::{who, Shown},
    steps::Word,
};
use serde_json::{json, Value};

const VIEWS_SHOWN: usize = 5;
const NEWEST_SHOWN: usize = 5;

/// What the answer calls each kind of what goes: in its counts, in its list, and as a person reads them.
const KINDS: [(&str, &str, &str, &str); 4] = [
    ("things", "thing", "things and notes", "thing"),
    ("facts", "fact", "facts", "fact"),
    ("places", "place", "places on lists", "place on a list"),
    ("others", "other", "others", "other"),
];

pub struct RecordedBy<'a> {
    pub person: &'a str,
    pub yes: bool,
    pub by: &'a str,
    pub view: Option<&'a str>,
}

fn rows(all: &Value) -> impl Iterator<Item = &Value> {
    all.as_array().into_iter().flatten()
}

impl RecordedBy<'_> {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view);
        let by = names.person(self.by)?;
        let view = names.view()?.to_owned();
        let person = names.who(self.person)?;
        let request = json!({
            "do": "remove", "recorded_by": person, "view": view, "by": by, "only_tell": !self.yes,
        });
        let mut answer = names.ask(&request)?;
        if cli.out.is_json() {
            // How many there are stands beside each.
            for part in ["changes", "stays", "goes"] {
                if let Some(all) = answer[part].as_array_mut() {
                    all.truncate(cli.out.rows());
                }
            }
            cli.out.json(&answer);
            return Ok(());
        }
        let mut told = Shown::new(cli.out.steps());
        let label = |id: &Value| who(&answer, id);
        let is_done = !answer["removal"].is_null();
        let goes = answer["goes_count"].as_u64().unwrap_or_default();
        if goes == 0 {
            let called = |id: &str, given: &str| answer["names"][id].as_str().unwrap_or(given).to_owned();
            let (person, view) = (called(&person, self.person), called(&view, &view));
            told.put(
                "removed",
                format!("{person} recorded nothing in {view} that can be removed"),
            );
            self.stays(cli, &answer, &view, &mut told);
            cli.out.shown(told);
            return Ok(());
        }
        let counts = KINDS.iter().filter(|(count, ..)| answer["counts"][count] != 0);
        let counts: Vec<Value> = counts
            .map(|(count, _, words, _)| json!({ "what": words, "count": answer["counts"][count] }))
            .collect();
        if is_done {
            told.put("removed", counts);
            told.put("removal", answer["removal"].clone());
        } else {
            told.put("recorded_by", label(&answer["recorded_by"]));
            told.put("view", label(&answer["view"]));
            told.put("would_remove", counts);
            self.changes(cli, &names, &answer, &mut told)?;
        }
        if answer["more"] == true {
            told.put("more", "this is not all that can be removed. Do it again for the rest");
        }
        if !is_done {
            self.stays(cli, &answer, &view, &mut told);
        }
        if !is_done || answer["more"] == true {
            told.steps.command(&self.typed(is_done), Some(&view));
        }
        if let Some(removal) = answer["removal"].as_str() {
            told.steps
                .command(&with_by(command(&["datum", "remove", removal]), self.by), Some(&view));
        }
        cli.out.shown(told);
        Ok(())
    }

    /// This command, which tells first when it was done, and else does it.
    fn typed(&self, is_done: bool) -> Vec<Word> {
        let mut words = command(&["datum", "remove", "--recorded-by"]);
        words.extend(written(&[self.person]));
        if !is_done {
            words.extend(command(&["--yes"]));
        }
        with_by(words, self.by)
    }

    fn changes(&self, cli: &Cli<'_>, names: &Names<'_>, answer: &Value, told: &mut Shown<'_>) -> Result<(), Stop> {
        let label = |id: &Value| who(answer, id);
        let gone = rows(&answer["also_gone_from"]).take(VIEWS_SHOWN);
        let gone: Vec<Value> = gone
            .map(|one| json!({ "view": label(&one["view"]), "count": one["count"] }))
            .collect();
        if !gone.is_empty() {
            told.put("also_gone_from", gone);
        }
        let mut changes = vec![];
        for one in rows(&answer["changes"]).take(cli.out.rows()) {
            let field = match one["field"].as_str() {
                Some(field) => names.called_field(field)?,
                None => String::new(),
            };
            let field = match one["scope"].is_null() {
                true => field,
                false => format!("{field} in {}", plain(&label(&one["scope"]))),
            };
            let there = |part: &str| -> Value {
                let all: Vec<String> = rows(&one[part]).map(|one| said(answer, one)).collect();
                cli.out.cut(all.join(" / ").into())
            };
            let things = match (&one["things"], one["things_counted_all"] == false) {
                (Value::Null, _) => "".into(),
                (things, false) => things.clone(),
                (things, true) => format!("at least {things}").into(),
            };
            changes.push(json!({
                "kind": one["kind"], "about": label(&one["about"]), "field": field, "now": there("now"),
                "then": there("then"), "things": things,
            }));
        }
        listed(answer, "changes", "also_changes", changes, told);
        if answer["left_in_doubt"] != 0 {
            told.put("left_in_doubt", answer["left_in_doubt"].clone());
        }
        let mut newest = vec![];
        for one in rows(&answer["goes"]).take(NEWEST_SHOWN) {
            let datum = match one["says"].as_str() {
                Some(says) => cli.out.cut(format!("{says} ({})", plain(&one["datum"])).into()),
                None => label(&one["datum"]),
            };
            let what = KINDS.iter().find(|(_, kind, ..)| one["what"] == *kind);
            newest.push(json!({ "datum": datum, "what": what.map_or("other", |(.., words)| words) }));
        }
        told.put("newest", newest);
        Ok(())
    }

    fn stays(&self, cli: &Cli<'_>, answer: &Value, view: &str, told: &mut Shown<'_>) {
        let all = rows(&answer["stays"]).take(cli.out.rows());
        let row = |one: &Value| {
            let by = match one["by"].is_null() {
                true => "".into(),
                false => who(answer, &one["by"]),
            };
            json!({ "datum": who(answer, &one["datum"]), "by": by, "why": one["why"] })
        };
        listed(answer, "stays", "stays", all.map(row).collect(), told);
        let is_cut = |part: &str| rows(&answer[part]).count() > cli.out.rows();
        if is_cut("changes") || is_cut("stays") {
            told.steps.again_whole(Some(view));
        }
    }
}

/// A table, with the number of all when it does not show them all. One with nothing in it is left out.
fn listed(answer: &Value, part: &str, name: &str, all: Vec<Value>, told: &mut Shown<'_>) {
    let count = &answer[format!("{part}_count")];
    let shown = all.len() as u64;
    if all.is_empty() {
        return;
    }
    told.put(name, all);
    if count.as_u64().is_some_and(|count| count > shown) {
        told.put(&format!("{name}_count"), count.clone());
    }
}

fn plain(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), Into::into)
}

/// What is there, before or after: a value, a datum by its name, or a list with the position on it.
fn said(answer: &Value, one: &Value) -> String {
    if let Some(text) = one["text"].as_str() {
        return text.into();
    }
    if one["datum"].is_null() {
        return plain(&one["content"]);
    }
    let datum = plain(&who(answer, &one["datum"]));
    match one["at"].is_null() {
        true => datum,
        false => format!("{datum} at {}", plain(&one["at"])),
    }
}
