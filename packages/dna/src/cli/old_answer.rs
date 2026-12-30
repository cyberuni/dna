//! The group `answer` that 0.1.0 had. Each command is refused, and tells the command of today (reach#R1083).

use super::{
    facts::{as_value, command, with_by, written},
    names::Names,
    old_thread::{saying_why, settings},
    run::{Stop, Told},
    steps::{Word, IDENTITY},
    Asked,
};
use clap::{Args, Subcommand};
use serde_json::json;

#[derive(Subcommand)]
pub enum AnswerDo {
    Keep(Keep),
    List(List),
    Check(Check),
}

#[derive(Args)]
pub struct Keep {
    #[arg(allow_negative_numbers = true)]
    text: Option<String>,
    #[arg(long = "from")]
    from: Vec<String>,
    #[arg(long)]
    replaces: Option<String>,
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

#[derive(Args)]
pub struct List {
    from: Vec<String>,
    #[arg(long = "state")]
    states: Vec<String>,
    #[arg(long)]
    after: Option<String>,
    #[arg(long)]
    most: Option<String>,
    #[command(flatten)]
    asked: Asked,
}

#[derive(Args)]
pub struct Check {
    answers: Vec<String>,
    #[command(flatten)]
    asked: Asked,
}

fn gone(message: &str, offered: Vec<Vec<Word>>, view: Option<&String>) -> Stop {
    let refused = json!({ "cause": "not-understood", "message": message });
    Stop::misread(refused, Told::Commands(offered, view.cloned()))
}

fn stale() -> Vec<Word> {
    command(&["datum", "search", "--stale"])
}

/// The group typed alone.
pub fn alone(view: Option<&String>) -> Stop {
    gone(
        "`answer` is gone: `datum search --stale` finds what is stale, and `--derived-from` says what a text \
         was derived from",
        vec![stale()],
        view,
    )
}

impl AnswerDo {
    pub fn told(&self, names: Option<&Names<'_>>) -> Stop {
        match self {
            AnswerDo::Keep(keep) => keep.told(names),
            AnswerDo::List(list) => list.told(names),
            AnswerDo::Check(check) => check.told(names),
        }
    }
}

impl Keep {
    fn told(&self, names: Option<&Names<'_>>) -> Stop {
        let Some(text) = &self.text else {
            let offered = vec![command(&["datum", "add", "--help"])];
            return gone(
                "`answer keep` is now `datum add <text> --derived-from <datum>`",
                offered,
                self.view.as_ref(),
            );
        };
        let with = |mut words: Vec<Word>| {
            for from in &self.from {
                words.extend(command(&["--derived-from", from]));
            }
            match &self.by {
                Some(by) if by != IDENTITY => with_by(words, by),
                _ => {
                    words.extend([Word::from("--by"), IDENTITY.into()]);
                    words
                }
            }
        };
        let mut offered = vec![with([command(&["datum", "add"]), written(&[text])].concat())];
        let mut message = "`answer keep` is now `datum add <text> --derived-from <datum>`".to_owned();
        if let Some(older) = &self.replaces {
            saying_why(names, std::slice::from_ref(older));
            message += ". An older answer that is a fact gets its new text with `fact change <fact> <text>`";
            let words = [command(&["fact", "change"]), written(&[older, &as_value(text)])].concat();
            offered.push(with(words));
        }
        gone(&message, offered, self.view.as_ref())
    }
}

impl List {
    fn told(&self, names: Option<&Names<'_>>) -> Stop {
        let (message, mut offered) = match self.from.is_empty() {
            true => ("`answer list` is now `datum search --stale`", vec![stale()]),
            false => (
                "`answer list` is now `datum search --derived-from <datum>`",
                self.from
                    .iter()
                    .map(|from| command(&["datum", "search", "--derived-from", from]))
                    .collect(),
            ),
        };
        // Each answer is judged for its own time, so `--at` has no place there, and had none.
        let mut kept = settings(&self.asked, names);
        if let Some(at) = kept.iter().position(|word| word == "--at") {
            kept.drain(at..at + 2);
        }
        for words in &mut offered {
            words.extend(kept.iter().cloned());
        }
        gone(message, offered, self.asked.view.as_ref())
    }
}

impl Check {
    fn told(&self, names: Option<&Names<'_>>) -> Stop {
        let message =
            "`answer check` is now `datum show`, which says without being asked when a text is stale, and why";
        saying_why(names, &self.answers);
        let offered = match self.answers.is_empty() {
            true => vec![command(&["datum", "show", "--help"])],
            false => self
                .answers
                .iter()
                .map(|id| {
                    [
                        command(&["datum", "show"]),
                        written(&[id]),
                        settings(&self.asked, names),
                    ]
                    .concat()
                })
                .collect(),
        };
        gone(message, offered, self.asked.view.as_ref())
    }
}
