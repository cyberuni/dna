//! Which views include a thing, and whether the view in use takes it out (reach#R1310, R1312).

use super::{
    facts::{command, with_by},
    names::Names,
    run::{Cli, Stop, SHOWN},
    shown::{who, Shown},
    steps::{called, Steps, Word, IDENTITY},
};
use serde_json::{json, Value};

/// What the views say of one thing.
#[derive(Default)]
pub struct Placed {
    /// The answer that names those that are named here.
    answer: Value,
    datum: Value,
}

impl Placed {
    pub fn of(names: &Names<'_>, id: &str) -> Result<Self, Stop> {
        let answer = names.ask(&json!({ "do": "get", "ids": [id], "view": names.view_if_any(), "views_too": true }))?;
        Ok(Self::told(&answer))
    }

    /// The same, from an answer that has it already.
    pub fn told(answer: &Value) -> Self {
        Placed {
            datum: answer["datums"][0].clone(),
            answer: answer.clone(),
        }
    }

    pub fn is_taken_out(&self) -> bool {
        !self.datum["excluded_at"].is_null()
    }

    /// Each line with what it holds, by identity.
    pub fn lines(&self) -> Vec<(&'static str, Value)> {
        let mut lines = vec![];
        if self.datum["included_in"][0].is_string() {
            lines.push(("included_in", self.datum["included_in"].clone()));
        }
        if self.is_taken_out() {
            for part in ["excluded_by", "excluded_at"] {
                lines.push((part, self.datum[part].clone()));
            }
        }
        lines
    }

    pub fn put_json(&self, answer: &mut Value) {
        for (name, value) in self.lines() {
            answer[name] = value;
        }
    }

    /// Shows them, and offers what takes the thing in again.
    pub fn put(&self, told: &mut Shown<'_>, view: Option<&str>) {
        for (name, value) in self.lines() {
            match name {
                "included_in" => put_included_in(told, &self.answer, &value),
                "excluded_by" => told.put(name, who(&self.answer, &value)),
                _ => told.put(name, value),
            }
        }
        if let Some(words) = self.take_in(view, None) {
            told.steps.command(&words, None);
        }
    }

    /// The command that includes the thing again, when the view takes it out.
    fn take_in(&self, view: Option<&str>, by: Option<&str>) -> Option<Vec<Word>> {
        let (view, id) = (view?, self.datum["id"].as_str()?);
        let words = command(&["view", "change"]);
        let words = [words, vec![super::steps::written(view)], command(&["--include", id])].concat();
        self.is_taken_out().then(|| match by {
            Some(by) => with_by(words, by),
            None => [words, vec!["--by".into(), IDENTITY.into()]].concat(),
        })
    }
}

/// Names at most so many views, and tells how many there are when there are more. Without any, nothing is said.
pub fn put_included_in(told: &mut Shown<'_>, answer: &Value, views: &Value) {
    let all = views.as_array().map(Vec::as_slice).unwrap_or_default();
    let shown: Vec<Value> = all.iter().take(SHOWN).map(|view| who(answer, view)).collect();
    match shown.as_slice() {
        [] => return,
        [one] => told.put("included_in", one.clone()),
        _ => told.put("included_in", shown),
    }
    if all.len() > SHOWN {
        told.put("included_in_count", all.len());
    }
}

impl Cli<'_> {
    /// Says of each thing about which something was recorded that the view in use takes it out all the same. It is told
    /// after the write, so what cannot be asked is left out.
    pub fn tell_taken_out(
        &self,
        names: &Names<'_>,
        (things, by): (&[&str], &str),
        lead: &mut Vec<(&str, Value)>,
        answer: &mut Value,
        steps: &mut Steps<'_>,
    ) {
        let Ok(entry) = names.view_entry() else { return };
        let view = called(&entry).unwrap_or_default();
        for thing in things {
            let Ok(placed) = Placed::of(names, thing) else { continue };
            let Some(words) = placed.take_in(Some(view), Some(by)) else {
                continue;
            };
            let name = |id: &Value| {
                let id = id.as_str().unwrap_or_default();
                placed.answer["names"][id].as_str().unwrap_or(id).to_owned()
            };
            let (of, who) = (name(&placed.datum["id"]), name(&placed.datum["excluded_by"]));
            let note = match who.is_empty() {
                true => format!("{of} is not in {view}. This does not bring {of} back"),
                false => format!("{of} is not in {view}, because {who} took {of} out. This does not bring {of} back"),
            };
            add_note(lead, answer, &note);
            steps.command(&words, None);
        }
    }
}

/// Puts a note into an answer, after the one that it has.
pub fn add_note(lead: &mut Vec<(&str, Value)>, answer: &mut Value, note: &str) {
    let note = match answer["note"].as_str() {
        Some(before) => format!("{before}. {note}"),
        None => note.to_owned(),
    };
    lead.retain(|(name, _)| *name != "note");
    lead.push(("note", note.clone().into()));
    answer["note"] = note.into();
}
