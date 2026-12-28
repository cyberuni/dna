//! `init`: the first view of a store, and the person who makes it (reach#R1177).

use super::{
    facts,
    links::MOST_OFFERED,
    names::Names,
    run::{Cli, SomeViews, Stop, Told},
    shown::Shown,
    steps::{self, called, written, IDENTITY, NAME, VIEW, YOU},
    views::{as_typed, cause},
};
use clap::Args;
use serde_json::{json, Value};

/// What the first view is called.
const FIRST: &str = "general";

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
        let mut some = SomeViews::of(&names)?;
        if some.count == 0 {
            // The person is in the view because the view recorded who they are.
            let request = json!({ "do": "new-view", "name": FIRST, "by": by, "any_case": true, "name_new": true });
            match names.ask(&request) {
                // Somebody else made it at the same time, or it was removed.
                Err(stop) if cause(&stop) == "name-in-use" => {}
                Err(stop) => return Err(each_person(cli, &names.of_all(), by, stop)),
                Ok(_) => {}
            }
            some = SomeViews::of(&cli.names(None))?;
        }
        if some.count == 0 {
            let refused = json!({ "cause": "name-in-use", "message": format!("the view {FIRST} was removed, and its name stays taken") });
            let words = command_as("view", by, vec!["add".into(), NAME.into()]);
            return Err(Stop::offered(refused, Told::Commands(vec![words], None)));
        }
        let view = match used(&names)? {
            Some(view) => Some(view),
            None => some.only.clone(),
        };
        let its_own = match &view {
            Some(view) => cli.names(view["id"].as_str()),
            None => cli.names(None).of_all(),
        };
        let person = match its_own.person(by) {
            Err(stop) if cause(&stop) == "not-named" => return Err(nobody(by, view.as_ref())),
            person => person.map_err(|stop| each_person(cli, &its_own, by, stop))?,
        };
        self.told(cli, store, &its_own, (view.as_ref(), &some), &person)
    }

    fn told(
        &self,
        cli: &Cli<'_>,
        store: &std::path::Path,
        names: &Names<'_>,
        (view, some): (Option<&Value>, &SomeViews),
        person: &str,
    ) -> Result<(), Stop> {
        let by = self.understood()?;
        let place = store.display().to_string();
        if cli.out.is_json() {
            let mut told = json!({ "store": place, "by": person });
            match view {
                Some(view) => {
                    told["view"] = view["id"].clone();
                    told["name"] = view["name"].clone();
                }
                None => some.put(&mut told),
            }
            cli.out.json(&told);
            return Ok(());
        }
        let home = std::env::var("HOME").unwrap_or_default();
        let short = match place.strip_prefix(&home) {
            Some(rest) if !home.is_empty() && rest.starts_with('/') => format!("~{rest}"),
            _ => place,
        };
        let mut told = Shown::new(cli.out.steps());
        told.put("store", short);
        let name = view.and_then(called);
        let id = view.and_then(|view| view["id"].as_str());
        match (name, id) {
            (Some(name), Some(id)) if name != id => told.put("view", format!("{name} ({id})")),
            (_, Some(id)) => told.put("view", id),
            _ => {
                let mut named = json!({});
                some.put(&mut named);
                for (part, all) in named.as_object().into_iter().flatten() {
                    told.put(part, all.clone());
                }
            }
        }
        told.put(
            "by",
            cli.named(names, &[person.into()])?
                .into_iter()
                .next()
                .unwrap_or_default(),
        );
        let set = std::env::var("DNA_VIEW").ok();
        let is_set = set.is_some_and(|set| Some(set.as_str()) == name || Some(set.as_str()) == id);
        let by = &as_typed(cli, id, by, person);
        told.steps.export("DNA_VIEW", name.unwrap_or(VIEW));
        told.steps.export("DNA_BY", by);
        let used = (!is_set).then_some(name.unwrap_or(VIEW));
        told.steps.offer(&["datum", "add", "Buy milk", "--by", by], used);
        cli.out.shown(told);
        Ok(())
    }
}

/// The view that DNA_VIEW names, when the store holds it and it is not removed.
pub fn used(names: &Names<'_>) -> Result<Option<Value>, Stop> {
    let Ok(named) = std::env::var("DNA_VIEW") else {
        return Ok(None);
    };
    match names.within(&named).view_entry() {
        Ok(view) => Ok(Some(view)),
        Err(stop) if ["not-a-view", "removed-view"].contains(&cause(&stop)) => Ok(None),
        Err(stop) => Err(stop),
    }
}

/// A command of a group, as said by somebody.
fn command_as(group: &'static str, by: &str, words: Vec<steps::Word>) -> Vec<steps::Word> {
    facts::with_by([vec![group.into()], words].concat(), by)
}

/// The store holds nobody whom the text names. Somebody whom it holds can add them.
fn nobody(by: &str, view: Option<&Value>) -> Stop {
    let message = format!("nothing in this store has the name {by:?}. Somebody whom it holds can add you");
    let refused = json!({ "cause": "not-named", "message": message });
    let words = vec![
        "datum".into(),
        "add".into(),
        written(by),
        "--by".into(),
        IDENTITY.into(),
        "--view".into(),
        view.and_then(called).map_or(VIEW.into(), |view| view.to_owned().into()),
    ];
    Stop::offered(refused, Told::Commands(vec![words], None))
}

/// The command that leads out of a store without a view.
pub fn command() -> Vec<steps::Word> {
    vec!["init".into(), "--by".into(), YOU.into()]
}
