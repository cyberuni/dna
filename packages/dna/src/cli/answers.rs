//! Kept answers: what was worked out from datums, and whether it still stands.

use super::{
    run::{Cli, Stop},
    Asked,
};
use clap::Subcommand;
use serde_json::json;

#[derive(Subcommand)]
pub enum AnswerDo {
    /// Keep what was worked out, naming what it was worked out from
    Keep {
        /// The answer, such as a summary
        text: String,
        /// A datum it was worked out from
        #[arg(long = "from", required = true, value_name = "DATUM")]
        from: Vec<String>,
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
                by,
                instance,
            } => {
                let names = cli.names(instance.as_deref());
                let by = names.person(by)?;
                let from = names.datums(from)?;
                let capture = json!({
                    "do": "capture", "by": by,
                    "datums": [{ "key": "answer", "content": text, "connects": { "derived from": from } }],
                });
                let answer = names.ask(&capture)?;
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
