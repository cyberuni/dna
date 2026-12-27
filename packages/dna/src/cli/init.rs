//! `init`: the first view of a store, and the person who makes it (reach#R1177).

use super::{
    names::Names,
    run::{Cli, Stop, Told},
    shown::Shown,
    steps::{self, called, written, IDENTITY, NAME, YOU},
    views::{cause, name_the_new},
};
use clap::Args;
use serde_json::{json, Value};

/// What the first view is called.
const FIRST: &str = "main";

/// How many views that seem to include a person are asked how they read the name.
const MOST_READ: usize = 20;

#[derive(Args)]
pub struct Init {
    /// Who you are: the name that others will see. It is recorded with everything that you add
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
}

/// The person that a view includes under this text, when it includes one.
fn included(names: &Names<'_>, text: &str) -> Result<Option<String>, Stop> {
    match names.person(text) {
        Ok(id) => Ok(names.included()?.contains(&id).then_some(id)),
        Err(stop) if ["not-included", "no-such-included"].contains(&cause(&stop)) => Ok(None),
        Err(stop) => Err(stop),
    }
}

impl Init {
    /// Who makes the view. DNA does not take a name from the computer.
    pub fn understood(&self) -> Result<&str, Stop> {
        self.by.as_deref().filter(|by| !by.trim().is_empty()).ok_or_else(|| {
            let message = "say who you are with --by, such as `dna init --by Ada`, or set DNA_BY. Any name will do, and others will see it";
            let refused = json!({ "cause": "not-understood", "message": message });
            Stop::misread(refused, Told::Commands(vec![command()], None))
        })
    }

    pub fn run(&self, cli: &Cli<'_>, store: &std::path::Path) -> Result<(), Stop> {
        let by = self.understood()?;
        let names = cli.names(None);
        // Only the views that can include this person are read, however many there are.
        let ask = |request: Value| names.ask(&request);
        let mut views = ask(json!({ "do": "views", "most": MOST_READ, "including": by }))?;
        if views["count"] == 0 {
            let request = json!({
                "do": "new-view", "name": FIRST, "by": by, "include": [by], "any_case": true,
            });
            match names.ask(&request) {
                Ok(answer) => {
                    name_the_new(cli, &answer)?;
                }
                // Somebody else made it at the same time, or it was removed.
                Err(stop) if cause(&stop) == "name-in-use" => {}
                Err(stop) => return Err(stop),
            }
            views = ask(json!({ "do": "views", "most": MOST_READ, "including": by }))?;
        }
        let listed = views["views"].as_array().map(Vec::as_slice).unwrap_or_default();
        let Some(first) = listed.first() else {
            let refused =
                json!({ "cause": "name-in-use", "message": "the view main was removed, and its name stays taken" });
            let words = vec![
                "view".into(),
                "add".into(),
                NAME.into(),
                "--by".into(),
                by.to_owned().into(),
            ];
            return Err(Stop::offered(refused, Told::Commands(vec![words], None)));
        };
        let is_there = views["including"].is_string() || views["several"].is_array();
        for view in listed.iter().filter(|_| is_there) {
            let its_own = cli.names(view["id"].as_str());
            if let Some(person) = included(&its_own, by)? {
                return self.told(cli, store, &its_own, view, &person, views["count"] != 1);
            }
        }
        let view = called(first).unwrap_or_default();
        let message = format!("no view of this store includes {by:?}. Somebody whom it includes can include you");
        let refused = json!({ "cause": "not-included", "message": message });
        let words = vec![
            "view".into(),
            "change".into(),
            written(view),
            "--include".into(),
            by.to_owned().into(),
            "--by".into(),
            IDENTITY.into(),
        ];
        Err(Stop::offered(refused, Told::Commands(vec![words], None)))
    }

    fn told(
        &self,
        cli: &Cli<'_>,
        store: &std::path::Path,
        names: &Names<'_>,
        view: &Value,
        person: &str,
        has_others: bool,
    ) -> Result<(), Stop> {
        let by = self.understood()?;
        let place = store.display().to_string();
        if cli.out.is_json() {
            cli.out
                .json(&json!({ "store": place, "view": view["id"], "name": view["name"], "by": person }));
            return Ok(());
        }
        let name = called(view).unwrap_or_default();
        let home = std::env::var("HOME").unwrap_or_default();
        let short = match place.strip_prefix(&home) {
            Some(rest) if !home.is_empty() && rest.starts_with('/') => format!("~{rest}"),
            _ => place,
        };
        let id = view["id"].as_str().unwrap_or_default();
        let mut told = Shown::new(cli.out.steps());
        told.put("store", short);
        told.put(
            "view",
            if name == id {
                id.into()
            } else {
                format!("{name} ({id})")
            },
        );
        told.put(
            "by",
            cli.named(names, &[person.into()])?
                .into_iter()
                .next()
                .unwrap_or_default(),
        );
        // Another view would be in use for the next command.
        let set = std::env::var("DNA_VIEW").ok();
        let names_it = has_others || set.is_some_and(|set| set != name && set != id);
        let used = names_it.then_some(name);
        told.steps.export("DNA_BY", by);
        told.steps.offer(&["datum", "add", "Buy milk", "--by", by], used);
        let include = vec![
            "view".into(),
            "change".into(),
            written(name),
            "--include".into(),
            NAME.into(),
            "--by".into(),
            by.to_owned().into(),
        ];
        told.steps.command(&include, None);
        cli.out.shown(told);
        Ok(())
    }
}

/// The command that leads out of a store without a view.
pub fn command() -> Vec<steps::Word> {
    vec!["init".into(), "--by".into(), YOU.into()]
}
