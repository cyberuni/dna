//! `log`: what was done, step by step, and each step as it is recorded (commands#{R1370, R1371}).

use super::{
    encode, init,
    names::Names,
    paging::Paged,
    run::{say, Cli, Stop},
    shown::{name_of, who},
    steps::called,
    Format,
};
use crate::service::Client;
use clap::Args;
use serde_json::{json, Value};
use std::time::Duration;

/// How long the service is asked to wait for the next change, before it is asked again.
const WAITS: Duration = Duration::from_secs(30);

/// The newest steps in the view that the environment names, or in the whole store, with their question.
pub fn newest(client: &Client, most: usize) -> Result<(Value, Value), Stop> {
    let asked = match init::used(&Names::new(client, None))? {
        Some(view) => json!({ "view": called(&view).map_or(view["id"].clone(), Value::from) }),
        None => json!({ "all": true }),
    };
    let request = json!({ "do": "log", "asked": asked, "part": { "most": most } });
    let answer = client.ask(&request, Duration::ZERO)?;
    Ok((request, answer))
}

/// The newest step that gave a field of a thing a value, as the fact it is.
pub fn fact_in(answer: &Value) -> Option<Value> {
    let mut steps = answer["steps"].as_array().into_iter().flatten();
    let found = steps.find(|one| {
        let is_new = ["added", "changed", "corrected"].iter().any(|did| one["did"] == *did);
        is_new && !one["value"]["content"].is_null() && one["field"].is_string() && one["field"] != "dna:alias"
    })?;
    let connects = json!({ "subject": [found["about"]], "field": [found["field"]] });
    Some(json!({ "id": found["datum"], "connects": connects }))
}

#[derive(Args)]
pub struct Log {
    /// Only what was done to this datum, or with one command, by the `point` that its answer had
    #[arg(value_name = "DATUM")]
    about: Option<String>,
    /// Only what these did
    #[arg(long)]
    only: Vec<String>,
    /// Only what was recorded from this date on, or after this point. `beginning` is before everything
    #[arg(long, value_name = "WHEN", value_parser = encode::moment)]
    since: Option<String>,
    /// Show what was done in the whole store, and not only what the view shows. It needs no view
    #[arg(long)]
    all: bool,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
    #[command(flatten)]
    paged: Paged,
    /// Keep going: write each step as it is recorded, one JSON value for each line. The first line holds only the point
    /// that it goes on from. The last step of a change has `ends_change` true: go on from the `point` of such a line
    #[arg(long)]
    pub follow: bool,
}

impl Log {
    pub fn understood(&self) -> Result<(), Stop> {
        let paged = &self.paged;
        let wrong = [
            ("--limit", paged.limit.is_some()),
            ("--cursor", paged.cursor.is_some()),
            ("--reverse", paged.reverse),
        ];
        match wrong.iter().find(|(_, is_typed)| self.follow && *is_typed) {
            Some((flag, _)) => Err(Stop::NotUnderstood(format!("{flag} is not understood with --follow"))),
            None => Ok(()),
        }
    }

    /// The question, but for the part that it asks for.
    fn request(&self, names: &Names<'_>) -> Result<Value, Stop> {
        let mut asked = json!({});
        if self.all {
            asked["all"] = true.into();
        }
        if let Some(view) = names.view_if_needed()? {
            asked["view"] = view.into();
        }
        if !self.only.is_empty() {
            asked["only"] = names.people(&self.only)?.into();
        }
        let about = self.about.as_ref().map(|about| names.datum(about)).transpose()?;
        Ok(json!({ "do": "log", "about": about, "since": self.since, "asked": asked }))
    }

    fn names<'a>(&self, names: Names<'a>) -> Names<'a> {
        match self.all {
            true => names.of_all(),
            false => names,
        }
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = self.names(cli.names(self.view.as_deref()));
        let mut request = self.request(&names)?;
        let page = self.paged.page_of_steps(&names, cli.out)?;
        request["oldest_first"] = page.is_reversed().into();
        let mut part = json!({ "from": page.from() });
        // A program gets as many as DNA gives when nobody says how many.
        if !cli.out.is_json() || self.paged.limit.is_some() {
            part["most"] = cli.out.rows().into();
        }
        request["part"] = part;
        cli.answer_with(request, &names, Some(page), None)
    }

    /// Writes each step as it is recorded, until nobody reads it any more.
    pub fn follow(&self, client: &Client, format: Format) -> Result<(), Stop> {
        let names = self.names(Names::new(client, self.view.as_deref()));
        let mut request = self.request(&names)?;
        if request["asked"]["view"].is_string() {
            // Nothing else is asked in the view before the first step comes.
            names.view_entry()?;
        }
        request["oldest_first"] = true.into();
        let now = || changed(client, &json!("now"), Duration::ZERO);
        let from = match &self.since {
            // It is told as a point, from which somebody can go on who stops before the first step.
            Some(_) => {
                let mut first = request.clone();
                first["part"] = json!({ "most": 1 });
                asked(client, &first, Duration::ZERO)?["since"].clone()
            }
            None => now()?,
        };
        let is_read = match format {
            Format::Text => say(&format!("point: {}", from.as_str().unwrap_or_default())),
            _ => say(&json!({ "point": from }).to_string()),
        };
        if !is_read {
            return Ok(());
        }
        request["since"] = from;
        // Asked for after the point from which it goes on, so it is never before that.
        let mut upto = now()?;
        loop {
            if request["since"] != upto && !self.told(client, &request, &upto, format)? {
                return Ok(());
            }
            request["since"] = upto.clone();
            upto = changed(client, &upto, WAITS)?;
        }
    }

    /// Writes the steps up to a point, and whether somebody still reads them.
    fn told(&self, client: &Client, request: &Value, upto: &Value, format: Format) -> Result<bool, Stop> {
        let mut request = request.clone();
        request["asked"]["recorded_by"] = upto.clone();
        loop {
            let answer = asked(client, &request, Duration::ZERO)?;
            for step in answer["steps"].as_array().into_iter().flatten() {
                let line = match format {
                    Format::Text => sentence(&answer, step),
                    _ => with_names(&answer, step).to_string(),
                };
                if !say(&line) {
                    return Ok(false);
                }
            }
            match &answer["next"] {
                Value::Null => return Ok(true),
                next => request["part"] = json!({ "from": next }),
            }
        }
    }
}

/// Asks what changes nothing, so it is safe to ask again when the answer was lost.
fn asked(client: &Client, request: &Value, wait: Duration) -> Result<Value, Stop> {
    loop {
        match client.ask(request, wait) {
            Err(refused) if refused["cause"] == "result-not-known" => {}
            answer => return Ok(answer?),
        }
    }
}

/// The last point there is, once something was recorded after this one or the wait is over.
fn changed(client: &Client, after: &Value, wait: Duration) -> Result<Value, Stop> {
    let request = json!({ "do": "changes", "after": after, "within": 0 });
    Ok(asked(client, &request, wait)?["point"].clone())
}

fn ids_of(step: &Value) -> impl Iterator<Item = &Value> {
    let named = [&step["by"], &step["about"], &step["field"]];
    named.into_iter().chain([&step["value"]["id"], &step["was"]["id"]])
}

/// A step with the names of the datums in it.
fn with_names(answer: &Value, step: &Value) -> Value {
    let mut step = step.clone();
    let mut names = json!({});
    for id in ids_of(&step).filter_map(Value::as_str) {
        let name = name_of(answer, &id.into());
        if !name.is_null() {
            names[id] = name;
        }
    }
    step["names"] = names;
    step
}

/// What stands in `value` or `was`: a datum by its name, and anything else as it is.
pub fn said(answer: &Value, said: &Value) -> Value {
    match said["id"].is_string() {
        true => who(answer, &said["id"]),
        false => said["content"].clone(),
    }
}

/// A step on one line for a person.
fn sentence(answer: &Value, step: &Value) -> String {
    let word = |name: &str, value: &Value| encode::word_of(name, value, &[]);
    let mut line = vec![
        word("recorded_at", &step["recorded_at"]),
        word("by", &who(answer, &step["by"])),
        word("did", &step["did"]),
    ];
    for name in ["about", "field"] {
        if !step[name].is_null() {
            line.push(word(name, &who(answer, &step[name])));
        }
    }
    for name in ["value", "was"] {
        if !step[name].is_null() {
            line.push(format!("{name}: {}", word(name, &said(answer, &step[name]))));
        }
    }
    line.join("  ")
}
