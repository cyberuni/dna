//! Kept answers: what was worked out from datums, and whether it still stands.

use super::{
    names::Names,
    run::{Cli, Stop, Told},
    steps::{DATUM, IDENTITY, TEXT},
    view::View,
    Asked,
};
use clap::Subcommand;
use serde_json::{json, Value};
use std::collections::HashSet;

/// The roles by which a datum takes an answer out of use.
const TAKES_AWAY: [&str; 2] = ["replaces", "withdraws"];

#[derive(Subcommand)]
pub enum AnswerDo {
    /// Keep what was worked out, naming what it was worked out from
    Keep {
        /// The answer, such as a summary
        text: String,
        /// A datum it was worked out from
        #[arg(long = "from", required = true, value_name = "DATUM")]
        from: Vec<String>,
        /// An older answer that this one takes the place of
        #[arg(long, value_name = "ANSWER")]
        replaces: Option<String>,
        /// Who says it
        #[arg(long, env = "DNA_BY")]
        by: String,
        /// The instance in use, by name or identity
        #[arg(long, short, env = "DNA_INSTANCE")]
        instance: Option<String>,
    },
    /// Find what was derived from some datums, and whether each still stands. Without any, everything that was derived
    List {
        from: Vec<String>,
        /// Only what is `stale`, `unknown` or `fresh`
        #[arg(long = "state")]
        states: Vec<String>,
        /// Go on after this one, the `next` of the last answer
        #[arg(long)]
        after: Option<String>,
        /// At most this many
        #[arg(long)]
        most: Option<usize>,
        #[command(flatten)]
        asked: Asked,
    },
    /// Ask whether something worked out earlier, such as a summary, still stands. It must name what it was `derived from`
    Check {
        #[arg(required = true)]
        answers: Vec<String>,
        #[command(flatten)]
        asked: Asked,
    },
}

impl AnswerDo {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            AnswerDo::Keep {
                text,
                from,
                replaces,
                by,
                instance,
            } => {
                let names = cli.names(instance.as_deref());
                let by = names.person(by)?;
                let from = names.datums(from)?;
                let mut connects = json!({ "derived from": from });
                let mut unless = vec![];
                if let Some(replaces) = replaces {
                    let asked = names.now()?;
                    let older = names.datum(replaces)?;
                    if let Some(refused) = not_replaceable(&names, &older)? {
                        return Err(refused.stop(replaces, &asked));
                    }
                    // Asked again with the capture, so that one that came since is seen.
                    for role in TAKES_AWAY {
                        let connects = json!([{ "role": role, "to": older }]);
                        unless.push(json!({ "do": "connecting", "connects": connects, "asked": asked }));
                    }
                    keep_what_the_fact_names(&names, &older, &mut connects)?;
                    connects["replaces"] = older.into();
                }
                let capture = json!({
                    "do": "capture", "by": by, "unless": unless,
                    "datums": [{ "key": "answer", "content": text, "connects": connects }],
                });
                let answer = names.ask(&capture).map_err(|stop| match (replaces, names.now()) {
                    (Some(replaces), Ok(asked)) => {
                        stop.map_refused(|refused| match refused["cause"] == "already-there" {
                            true => No::Replaced.stop(replaces, &asked),
                            false => refused.into(),
                        })
                    }
                    _ => stop,
                })?;
                let id = answer["keys"]["answer"].as_str().unwrap_or_default().to_owned();
                let mut steps = cli.out.steps();
                match names.instance_if_any() {
                    Some(instance) => steps.offer(&["answer", "check", &id], Some(instance)),
                    None => steps.offer(&["datum", "get", &id], None),
                }
                cli.captured(&answer, &[("answer", id.as_str().into())], steps);
                Ok(())
            }
            AnswerDo::List {
                from,
                states,
                after,
                most,
                asked,
            } => {
                let names = cli.names(asked.instance.as_deref());
                let from = names.datums(from)?;
                let after = names.optional(after.as_ref())?;
                let request = json!({
                    "do": "derived", "from": (!from.is_empty()).then_some(from), "states": states, "after": after,
                    "most": most, "asked": asked.resolved(&names)?,
                });
                cli.answer(request, &names, false)
            }
            AnswerDo::Check { answers, asked } => {
                let names = cli.names(asked.instance.as_deref());
                let answers = names.datums(answers)?;
                let request = json!({ "do": "fresh", "answers": answers, "asked": asked.resolved(&names)? });
                cli.answer(request, &names, false)
            }
        }
    }
}

/// An answer that replaces a fact is a fact of the same things and fields (R908).
fn keep_what_the_fact_names(names: &Names<'_>, older: &str, connects: &mut Value) -> Result<(), Stop> {
    let got = names.ask(&json!({ "do": "get", "ids": [older], "instance": names.instance_if_any() }))?;
    let old = &got["datums"][0]["connects"];
    if old["subject"].is_array() && old["field"].is_array() {
        connects["subject"] = old["subject"].clone();
        connects["field"] = old["field"].clone();
    }
    Ok(())
}

/// Offers to write again the first stale answer shown that `answer keep` would not refuse.
pub fn offer_again(names: &Names<'_>, answer: &Value, view: &mut View<'_>) -> Result<(), Stop> {
    let Some(instance) = names.instance_if_any() else {
        return Ok(());
    };
    let shown = answer["answers"].as_array().into_iter().flatten();
    for stale in shown.filter(|one| one["state"] == "stale") {
        let id = stale["id"].as_str().unwrap_or_default();
        if not_replaceable(names, id)?.is_none() {
            let typed = names.typed(id);
            let words = [
                "answer",
                "keep",
                TEXT,
                "--replaces",
                &typed,
                "--from",
                DATUM,
                "--by",
                IDENTITY,
            ];
            view.steps.offer(&words, Some(instance));
            break;
        }
    }
    Ok(())
}

/// Why an answer cannot be replaced.
pub enum No {
    NotKept,
    Replaced,
}

impl No {
    fn stop(&self, named: &str, asked: &Value) -> Stop {
        let (cause, message) = match self {
            No::NotKept => (
                "not-a-kept-answer",
                format!("{named:?} is no kept answer: it names nothing that it was derived from"),
            ),
            No::Replaced => (
                "already-replaced",
                format!("{named:?} was replaced or withdrawn already"),
            ),
        };
        let instance = asked["instance"].as_str().unwrap_or_default().to_owned();
        let refused = json!({ "cause": cause, "message": message });
        Stop::offered(refused, Told::Answers(instance))
    }
}

/// Why `answer keep` would not put an answer in the place of this one, when it would not.
pub fn not_replaceable(names: &Names<'_>, answer: &str) -> Result<Option<No>, Stop> {
    if !is_kept(names, answer)? {
        return Ok(Some(No::NotKept));
    }
    for role in TAKES_AWAY {
        // What was corrected since counts too.
        let question = json!({
            "do": "connecting", "connects": [{ "role": role, "to": answer }],
            "corrected_too": true, "asked": names.now()?,
        });
        let found = names.ask(&question)?;
        let mut scopes = found["answers"].as_array().into_iter().flatten();
        if scopes.any(|scope| scope["datums"].as_array().is_some_and(|datums| !datums.is_empty())) {
            return Ok(Some(No::Replaced));
        }
    }
    Ok(None)
}

/// A kept answer names what it was derived from, or replaces one that is kept and names nothing (K38).
fn is_kept(names: &Names<'_>, answer: &str) -> Result<bool, Stop> {
    let mut seen = HashSet::new();
    let mut to_read = vec![answer.to_owned()];
    while let Some(id) = to_read.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let got = names.ask(&json!({ "do": "get", "ids": [id], "instance": names.instance_if_any() }))?;
        let connects = &got["datums"][0]["connects"];
        if connects["derived from"]
            .as_array()
            .is_some_and(|sources| !sources.is_empty())
        {
            return Ok(true);
        }
        let replaced = connects["replaces"].as_array().into_iter().flatten();
        to_read.extend(replaced.filter_map(Value::as_str).map(Into::into));
    }
    Ok(false)
}
