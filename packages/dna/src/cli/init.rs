//! `init`: the first view of a store, and the person who makes it (reach#R1177).

use super::{
    links::MOST_OFFERED,
    names::Names,
    run::{Cli, Stop, Told},
    shown::Shown,
    steps::{self, called, written, IDENTITY, NAME, YOU},
    views::{as_typed, cause, held_or_new, included_as, name_the_new},
};
use clap::Args;
use serde_json::{json, Value};

/// What the first view is called.
const FIRST: &str = "main";

#[derive(Args)]
pub struct Init {
    /// Who you are: the name that others will see. It is recorded with everything that you add
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
}

/// Several persons whom a text can mean, with the same command for each of them.
fn each_person(cli: &Cli<'_>, names: &Names<'_>, by: &str, stop: Stop) -> Stop {
    let mut refused = match &stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) if cause(&stop) == "several-named" => refused.clone(),
        _ => return stop,
    };
    let found = refused["found"].as_array().cloned().unwrap_or_default();
    let shown = found.len().min(MOST_OFFERED);
    if let Ok(all) = cli.named(names, &found[..shown]) {
        let mut all: Vec<&str> = all.iter().filter_map(Value::as_str).collect();
        if shown < found.len() {
            all.push("others");
        }
        let (count, all) = (found.len(), all.join(" and "));
        let message = format!("{by:?} can mean {count} persons: {all}. Say which one you are by the identity");
        refused["message"] = message.into();
    }
    let commands = found.iter().take(MOST_OFFERED).filter_map(Value::as_str).map(|id| {
        let words = ["init", "--by", id];
        words.into_iter().map(|word| word.to_owned().into()).collect()
    });
    let commands = commands.collect();
    Stop::offered(refused, Told::Commands(commands, None))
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
        if names.word(by)?.is_some() {
            return Err(Names::not_a_person(by));
        }
        // Only the views that can include this person are read, however many there are.
        let ask = |request: Value| names.ask(&request);
        let mut views = ask(json!({ "do": "views", "most": 1, "including": by }))?;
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
                Err(stop) => return Err(each_person(cli, &names, by, stop)),
            }
            views = ask(json!({ "do": "views", "most": 1, "including": by }))?;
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
        // The service says whom the text names, and gives the views that include them, the one set up first at the front.
        let its_own = cli.names(first["id"].as_str());
        let person = match views["several"].is_array() {
            false => views["including"].as_str().map(Into::into),
            true => {
                let includes = first["includes"].as_array().into_iter().flatten();
                let includes: Vec<&str> = includes.filter_map(Value::as_str).collect();
                let found = included_as(&names, first["id"].as_str().unwrap_or_default(), &includes, by)?;
                its_own
                    .only_one(by, found)
                    .map_err(|stop| each_person(cli, &its_own, by, stop))?
            }
        };
        if let Some(person) = person {
            return self.told(cli, store, &its_own, first, &person, views["count"] != 1);
        }
        if names.word_in_any_case(by)?.is_some() {
            return Err(Names::not_a_person(by));
        }
        let view = called(first).unwrap_or_default();
        let mut message = format!("no view of this store includes {by:?}. Somebody whom it includes can include you");
        // The text can stand for something there already, which may not be this person.
        let held: Vec<Value> = match held_or_new(&its_own, by, false) {
            Ok(text) if text == by => vec![],
            Ok(id) => vec![id.into()],
            Err(Stop::Refused(refused) | Stop::Offered(refused, _)) if refused["cause"] == "several-named" => {
                refused["found"].as_array().cloned().unwrap_or_default()
            }
            Err(stop) => return Err(stop),
        };
        let shown = &held[..held.len().min(MOST_OFFERED)];
        if !shown.is_empty() {
            let all = cli.named(&its_own, shown)?;
            let mut all: Vec<&str> = all.iter().filter_map(Value::as_str).collect();
            if shown.len() < held.len() {
                all.push("others");
            }
            let all = all.join(" and ");
            message += &format!(". In the view {view}, {by:?} stands for {all}. If that is not you, use another name");
        }
        let mut refused = json!({ "cause": "not-included", "message": message });
        if !held.is_empty() {
            refused["found"] = held.clone().into();
        }
        let include = |who: &str| -> Vec<steps::Word> {
            vec![
                "view".into(),
                "change".into(),
                written(view),
                "--include".into(),
                who.to_owned().into(),
                "--by".into(),
                IDENTITY.into(),
            ]
        };
        let commands = match shown.is_empty() {
            true => vec![include(by)],
            false => shown.iter().filter_map(Value::as_str).map(include).collect(),
        };
        Err(Stop::offered(refused, Told::Commands(commands, None)))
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
        // The other commands read an alias first, so the text can mean another one there.
        let by = &as_typed(cli, id, by, person);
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
