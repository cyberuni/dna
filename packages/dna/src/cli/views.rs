//! Views, what they include, and what they take out. What they include and take out has to exist
//! (reach#R1316). Only `--by` of `view add`, and `init`, make a new datum of a name.

use super::{
    facts::{command, with_by},
    included::put_included_in,
    links::MOST_OFFERED,
    names::{is_identity, search_all, Names},
    paging::Limited,
    run::{Cli, Stop, Told},
    shown::{filled, who, Shown},
    steps::{called, written, Word, DATUM, ERASURES, IDENTITY, NAME},
};
use crate::service::{do_not_exist, has_word};
use clap::Args;
use serde_json::{json, Value};

#[derive(Args)]
pub struct Add {
    /// What the new view is called
    name: String,
    /// Who makes it: a name, an alias, or an identity. A name that nothing in the store has makes a new person
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// Include this datum, such as a person, a list, or another view: a name, an alias, or an identity. It has
    /// to exist. Give it again for each one. Without it, the new view includes nothing
    #[arg(long, value_name = "DATUM")]
    include: Vec<String>,
    /// The view that the new one becomes a part of, by name or identity. That one then includes it
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

#[derive(Args)]
pub struct Change {
    /// The view to change, by name or identity. DNA_VIEW does not stand in for it
    view: String,
    /// Include this datum, such as a person, a list, or another view: a name, an alias, or an identity. What is in it, or on it,
    /// comes along. It has to exist: `datum add` with `--view` makes something new in a view. Give it again for each one
    #[arg(long, value_name = "DATUM", required_unless_present = "exclude")]
    include: Vec<String>,
    /// Take this datum out, with what came only through it. It stays in the store. Give it again for each one. Everything that
    /// is given happens, or nothing
    #[arg(long, value_name = "DATUM")]
    exclude: Vec<String>,
    /// Who makes the change
    #[arg(long, env = "DNA_BY")]
    by: String,
}

#[derive(Args)]
pub struct Remove {
    /// The view to take away, by name or identity. The first view of a store, such as `general`, is a built-in view and cannot be removed
    name: String,
    /// Who takes it away
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view to record this in, by name or identity. Without it, it is recorded in the view that goes. The view that
    /// DNA_VIEW names is not removed without it
    #[arg(long)]
    view: Option<String>,
}

#[derive(Args)]
pub struct Show {
    /// The view, by name or identity
    view: String,
    /// Show also what it included or took out before, by whom and when
    #[arg(long)]
    history: bool,
    #[command(flatten)]
    limited: Limited,
}

/// What `view add` was called before.
#[derive(Args)]
pub struct New {
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    typed: Vec<String>,
}

impl New {
    pub fn told(&self) -> Stop {
        let mut words = command(&["view", "add"]);
        for word in &self.typed {
            // An option and its value are two words of an offered command.
            match word.split_once('=') {
                Some((flag, value)) if flag.starts_with("--") => words.extend(command(&[flag, value])),
                _ => words.push(word.clone().into()),
            }
        }
        if self.typed.is_empty() {
            words.push("--help".into());
        }
        let refused = json!({ "cause": "not-understood", "message": "`view new` is now `view add`" });
        Stop::misread(refused, Told::Commands(vec![words], None))
    }
}

/// The cause of a refusal.
pub fn cause(stop: &Stop) -> &str {
    match stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) | Stop::Misread(refused, _) => {
            refused["cause"].as_str().unwrap_or_default()
        }
        Stop::NotUnderstood(_) => "",
    }
}

pub fn message(stop: &Stop) -> &str {
    match stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) | Stop::Misread(refused, _) => {
            refused["message"].as_str().unwrap_or_default()
        }
        Stop::NotUnderstood(why) => why,
    }
}

/// The same refusal, with other commands to go on with.
fn offering(stop: Stop, commands: Vec<Vec<Word>>, view: Option<&str>) -> Stop {
    match stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) => {
            Stop::offered(refused, Told::Commands(commands, view.map(Into::into)))
        }
        other => other,
    }
}

pub fn strings(all: &Value) -> Vec<String> {
    let all = all.as_array().into_iter().flatten();
    all.filter_map(Value::as_str).map(Into::into).collect()
}

/// The commands that bring a removed view back, one for each removal. What was erased does not come back. They name no
/// view, because each is recorded in the view that it brings back.
pub fn bring_back(names: &Names<'_>, id: &str, by: Option<&str>) -> Vec<Vec<Word>> {
    let entry = names.ask(&json!({ "do": "view", "view": id })).unwrap_or_default();
    if names.is_erased(&entry["removed_by"]).unwrap_or(true) {
        return vec![];
    }
    // Somebody who is new is not there yet, so they are not offered as the author.
    let by = by.filter(|by| names.within(id).who(by).is_ok());
    let removals = strings(&entry["removed_by"]);
    let each = removals.iter().take(MOST_OFFERED);
    each.map(|removal| {
        let words = command(&["datum", "remove", removal]);
        match by {
            Some(by) => with_by(words, by),
            None => [words, vec!["--by".into(), IDENTITY.into()]].concat(),
        }
    })
    .collect()
}

/// A text that stands for several, with the same command for each of them for which `can` says that it would be done.
fn each_named(
    stop: Stop,
    typed: impl Fn(&dyn Fn(&String) -> String) -> Vec<Word>,
    can: impl Fn(&dyn Fn(&String) -> bool, &str) -> bool,
    view: Option<&str>,
) -> Stop {
    let refused = match &stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) if cause(&stop) == "several-named" => refused,
        _ => return stop,
    };
    let is_it = |text: &String| message(&stop).starts_with(&format!("{text:?} "));
    let found = strings(&refused["found"]);
    // Where none would be done, a refusal tells why once each was tried (reach#R1318).
    let good: Vec<&String> = found.iter().filter(|id| can(&is_it, id)).collect();
    let all = if good.is_empty() { found.iter().collect() } else { good };
    let commands = all.into_iter().take(MOST_OFFERED).map(|id| {
        typed(&|text: &String| match is_it(text) {
            true => id.clone(),
            false => text.clone(),
        })
    });
    let commands = commands.collect();
    offering(stop, commands, view)
}

fn refused_part<'s>(stop: &'s Stop, part: &str) -> &'s Value {
    match stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) => &refused[part],
        _ => &Value::Null,
    }
}

/// Texts to include or to take out that lead to nothing (reach#R1316). `offers` gives the same command without them, which
/// is offered only when it would be done, and what makes something new.
fn does_not_exist(cli: &Cli<'_>, stop: Stop, offers: impl Fn(&[String]) -> (Vec<Vec<Word>>, Vec<Vec<Word>>)) -> Stop {
    let mut missing = strings(refused_part(&stop, "missing"));
    if missing.is_empty() {
        return stop;
    }
    // The request has what is included first, and the refusal tells them as they were typed.
    let words = cli.out.words();
    let is_it =
        |word: &String, text: &String| word == text || word.split_once('=').is_some_and(|(_, value)| value == text);
    missing.sort_by_key(|text| words.iter().skip(3).position(|word| is_it(word, text)));
    let (mut commands, new) = offers(&missing);
    commands.extend(new);
    let searched = missing.iter().filter(|text| has_word(text)).take(MOST_OFFERED);
    commands.extend(searched.map(|text| search_all(text)));
    let refused = json!({ "cause": "not-named", "message": do_not_exist(&missing) });
    Stop::offered(refused, Told::Commands(commands, None))
}

/// How a person is named in the next command: as they were typed, where that leads to them in this view.
pub fn as_typed(cli: &Cli<'_>, view: Option<&str>, typed: &str, person: &str) -> String {
    let names = match view {
        Some(_) => cli.names(view),
        None => cli.names(None).of_all(),
    };
    match names.person(typed) {
        Ok(found) if found == person => typed.into(),
        _ => person.into(),
    }
}

/// What a text leads to, and else the text itself: DNA makes a new author of it, and refuses to include it.
fn held_or_text(text: &str, found: Result<String, Stop>) -> Result<String, Stop> {
    match found {
        Err(stop) if cause(&stop) == "not-named" => Ok(text.into()),
        found => found,
    }
}

impl Add {
    pub fn is_called(&self, name: &str) -> bool {
        self.name == name
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        // Somebody can name the new view in DNA_VIEW before it is there.
        let within = self.view.as_deref().filter(|view| *view != self.name);
        let names = match within {
            Some(_) => cli.names(within),
            None => cli.names(None).of_all(),
        };
        let within = within.map(|_| names.view_entry()).transpose()?;
        let request = self
            .request(&names, within.as_ref())
            .map_err(|stop| self.each_named(stop))?;
        let mut answer = names
            .ask(&request)
            .map_err(|stop| self.taken(self.each_named(stop), &names))
            .map_err(|stop| self.missing(cli, stop))?;
        let id = answer["view"].as_str().unwrap_or_default().to_owned();
        let new = cli.names(Some(&id));
        let entry = new.ask(&json!({ "do": "view", "view": id }))?;
        let includes: Vec<Value> = entry["includes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|row| row["datum"].clone())
            .collect();
        answer["includes"] = includes.clone().into();
        if let Some(within) = &within {
            answer["included_in"] = json!([within["id"]]);
        }
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        let by = answer["by"].as_str().unwrap_or_default();
        let labels = |ids: &[Value]| cli.named(&new, ids);
        let mut told = Shown::new(cli.out.steps());
        told.put("view", format!("{} ({id})", self.name));
        told.put("by", labels(&[by.into()])?.pop().unwrap_or_default());
        told.list(
            "includes",
            labels(&includes)?,
            "it includes nothing yet, and has what is recorded in it",
        );
        if let Some(new) = answer["new"].as_array() {
            told.put("new", labels(new)?);
        }
        let view = called(&json!({ "name": self.name, "id": id }))
            .unwrap_or_default()
            .to_owned();
        told.steps.export("DNA_VIEW", &view);
        if let Some(within) = &within {
            told.put(
                "included_in",
                who(
                    &json!({ "names": { within["id"].as_str().unwrap_or_default(): within["name"] } }),
                    &within["id"],
                ),
            );
            let other = called(within).unwrap_or_default();
            let words = vec![
                "view".into(),
                "change".into(),
                written(other),
                "--exclude".into(),
                id.clone().into(),
            ];
            told.steps
                .command(&with_by(words, &as_typed(cli, Some(other), &self.by, by)), None);
        }
        told.put("point", answer["point"].clone());
        told.steps
            .command(&[command(&["view", "show"]), vec![written(&view)]].concat(), None);
        told.steps.offer(
            &["datum", "add", NAME, "--by", &as_typed(cli, Some(&id), &self.by, by)],
            Some(&view),
        );
        cli.out.shown(told);
        Ok(())
    }

    /// The new view. Each text is looked for in the view in use first, and then in the whole store.
    fn request(&self, names: &Names<'_>, within: Option<&Value>) -> Result<Value, Stop> {
        let is_text = |text: &str| !text.trim().is_empty();
        let mut by = self.by.clone();
        if is_text(&by) {
            by = held_or_text(&by, names.person(&self.by))?;
        }
        // The same text as `--by` means the same one.
        let taken = by.clone();
        let include = self.include.iter().map(|one| match one {
            one if *one == self.by => Ok(taken.clone()),
            one if !is_text(one) => Ok(one.clone()),
            one if names.word(one)?.is_some() => Ok(one.clone()),
            // DNA refuses all that leads to nothing at once, an identity too (reach#R1316).
            one => match names.datum(one) {
                Err(stop) if cause(&stop) == "not-held" => Ok(one.clone()),
                found => held_or_text(one, found),
            },
        });
        let include = include.collect::<Result<Vec<_>, Stop>>()?;
        Ok(json!({
            "do": "new-view", "name": self.name, "by": by, "include": include, "any_case": true, "name_new": true,
            "part_of": within.map(|within| &within["id"]),
        }))
    }

    fn typed(&self, include: &[String], by: &str) -> Vec<Word> {
        let mut words = vec!["view".into(), "add".into(), written(&self.name)];
        for one in include {
            words.extend(command(&["--include", one]));
        }
        with_by(words, by)
    }

    /// The view that the new one becomes a part of.
    fn whole(&self) -> Option<&str> {
        self.view.as_deref().filter(|view| *view != self.name)
    }

    /// What does not exist, with this command without it.
    fn missing(&self, cli: &Cli<'_>, stop: Stop) -> Stop {
        does_not_exist(cli, stop, |missing| {
            let include: Vec<String> = self
                .include
                .iter()
                .filter(|one| !missing.contains(one))
                .cloned()
                .collect();
            let words = self.typed(&include, &self.by);
            let whole = self.whole().map(|view| command(&["--view", view]));
            (vec![[words, whole.unwrap_or_default()].concat()], vec![])
        })
    }

    /// A name that a removed view keeps, with the command that brings that view back.
    fn taken(&self, stop: Stop, names: &Names<'_>) -> Stop {
        let removed = match &stop {
            Stop::Refused(refused) if cause(&stop) == "name-in-use" => refused["found"][0].as_str(),
            _ => None,
        };
        let Some(id) = removed else { return stop };
        let commands = bring_back(names, id, Some(&self.by));
        let message = format!(
            "the view {:?} was removed, and its name stays taken. Bring that view back, or take another name",
            self.name
        );
        let refused = json!({ "cause": "name-in-use", "message": message, "found": [id] });
        Stop::offered(refused, Told::Commands(commands, None))
    }

    /// A text that stands for several, with this command for each of them.
    fn each_named(&self, stop: Stop) -> Stop {
        let typed = |put: &dyn Fn(&String) -> String| {
            let include: Vec<String> = self.include.iter().map(put).collect();
            self.typed(&include, &put(&self.by))
        };
        each_named(stop, typed, |_, _| true, self.whole())
    }
}

impl Change {
    fn typed(&self, include: &[String], exclude: &[String]) -> Vec<Word> {
        let mut words = vec!["view".into(), "change".into(), written(&self.view)];
        for (flag, all) in [("--include", include), ("--exclude", exclude)] {
            for one in all {
                words.extend(command(&[flag, one]));
            }
        }
        words
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let typed = |put: &dyn Fn(&String) -> String| {
            let each = |all: &[String]| all.iter().map(put).collect::<Vec<_>>();
            with_by(self.typed(&each(&self.include), &each(&self.exclude)), &put(&self.by))
        };
        self.change(cli).map_err(|stop| {
            let names = cli.names(Some(&self.view));
            // What the view includes is included once, and what it does not have is not taken out.
            let shown = names
                .ask(&json!({ "do": "view", "view": self.view }))
                .unwrap_or_default();
            let includes = |id: &str| {
                shown["includes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|one| one["datum"] == id)
            };
            let is_outside = |id: &str| names.not_in_view(&[id.to_owned()]).is_ok_and(|all| !all.is_empty());
            let can = |is_it: &dyn Fn(&String) -> bool, id: &str| {
                let is_included = includes(id);
                !(self.include.iter().any(is_it) && (is_included || shown["view"] == id)
                    || self.exclude.iter().any(is_it) && !is_included && is_outside(id))
            };
            each_named(stop, typed, can, None)
        })
    }

    /// What does not exist, with this command without it, and with what makes each new one in the view.
    fn missing(&self, cli: &Cli<'_>, stop: Stop) -> Stop {
        does_not_exist(cli, stop, |missing| {
            let left = |all: &[String]| {
                all.iter()
                    .filter(|one| !missing.contains(one))
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let rest = with_by(self.typed(&left(&self.include), &left(&self.exclude)), &self.by);
            let new = missing.iter().filter(|one| self.include.contains(one));
            let new = new.filter(|one| !is_identity(one) && super::names::can_be_given(one).is_ok());
            let add = |one: &String| {
                let words = [command(&["datum", "add"]), vec![written(one)]].concat();
                [with_by(words, &self.by), command(&["--view", &self.view])].concat()
            };
            // A change of nothing is none.
            let is_left = self
                .include
                .iter()
                .chain(&self.exclude)
                .any(|one| !missing.contains(one));
            let rest = is_left.then_some(rest).into_iter().collect();
            (rest, new.take(MOST_OFFERED).map(add).collect())
        })
    }

    fn change(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(Some(&self.view));
        let entry = names.view_entry()?;
        // DNA reads every text before it records anything, so that all of it happens or nothing.
        let request = json!({
            "do": "change-view", "view": entry["id"], "by": self.by, "include": self.include, "exclude": self.exclude,
            "any_case": true,
        });
        let answer = names.ask(&request).map_err(|stop| match cause(&stop) {
            "not-found" if refused_part(&stop, "missing").is_array() => self.missing(cli, stop),
            "not-found" => {
                let view = called(&entry).unwrap_or_default().to_owned();
                stop.map_refused(|refused| match has_word(&self.by) {
                    true => Stop::offered(refused, Told::Search(self.by.clone(), view, false)),
                    false => refused.into(),
                })
            }
            _ => stop,
        })?;
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        let mut told = Shown::new(cli.out.steps());
        let view = called(&entry).unwrap_or_default();
        told.put("view", who(&answer, &entry["id"]));
        for part in ["included", "excluded", "includes"] {
            let all = answer[part].as_array().into_iter().flatten();
            let row = |one: &Value| json!({ "datum": who(&answer, one), "kind": answer["kinds"][one.as_str().unwrap_or_default()] });
            let all: Vec<Value> = all.map(row).collect();
            if !all.is_empty() {
                told.put(part, all);
            }
        }
        told.put("point", answer["point"].clone());
        told.put("recorded_at", answer["at"].clone());
        let gone = strings(&answer["excluded"]);
        if !gone.is_empty() {
            told.put(
                "note",
                "what is excluded is no longer in the view, with what came only through it. It stays in the store",
            );
        }
        cli.out.is_about(view);
        told.steps
            .command(&[command(&["view", "show"]), vec![written(view)]].concat(), None);
        if !gone.is_empty() {
            let removed = answer["removed"].as_object();
            let is_gone =
                |id: &String| answer["kinds"][id] == "view" && removed.is_some_and(|removed| removed.contains_key(id));
            let back: Vec<String> = gone.into_iter().filter(|id| !is_gone(id)).collect();
            if !back.is_empty() {
                told.steps.command(&with_by(self.typed(&back, &[]), &self.by), None);
            }
        }
        cli.out.shown_beside(told, Some("includes"));
        Ok(())
    }
}

/// Leaves so many rows in each table of a view, and gives how many there were in each that is cut.
fn cut_tables(answer: &mut Value, most: usize) -> Vec<(&'static str, usize)> {
    let mut cut = vec![];
    for part in ["includes", "excludes", "before", "reads", "edits", "may_drop"] {
        let count = match &mut answer[part] {
            Value::Array(all) => {
                let count = all.len();
                all.truncate(most);
                count
            }
            Value::Object(all) => {
                let count = all.len();
                *all = std::mem::take(all).into_iter().take(most).collect();
                count
            }
            _ => 0,
        };
        if count > most {
            cut.push((part, count));
        }
    }
    cut
}

impl Show {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(None).of_all();
        let ask = |view: &str| names.ask(&json!({ "do": "view", "view": view }));
        // The name of a removed view stays taken, so it still tells which one is meant.
        let mut answer = match ask(&self.view) {
            Err(Stop::Refused(refused)) if refused["cause"] == "removed-view" => match refused["found"][0].as_str() {
                Some(id) if id != self.view => ask(id)?,
                _ => return Err(refused.into()),
            },
            told => told?,
        };
        // Each table is cut before anything is shown, and says how many it has.
        let counts = cut_tables(&mut answer, cli.out.rows());
        if cli.out.is_json() {
            for (part, count) in &counts {
                answer[format!("{part}_count")] = (*count).into();
            }
            if !counts.is_empty() {
                answer["more"] = true.into();
            }
            cli.out.json(&answer);
            return Ok(());
        }
        let count_of = |part: &str| counts.iter().find(|(name, _)| *name == part).map(|(_, count)| *count);
        let removals = strings(&answer["removed_by"]);
        let its_own = called(&answer).filter(|_| removals.is_empty());
        cli.out
            .is_about(its_own.or(answer["view"].as_str()).unwrap_or(&self.view));
        let mut told = Shown::new(cli.out.steps());
        // What became of it is told below.
        let mut plain = answer.clone();
        if let Some(plain) = plain.as_object_mut() {
            plain.shift_remove("removed");
        }
        told.put("view", who(&plain, &answer["view"]));
        let is_of_erasures = answer["view"] == ERASURES;
        if is_of_erasures {
            told.put(
                "note",
                "it is a built-in view, which has the records of the erasures. Nothing changes it",
            );
        } else {
            if answer["built_in"] == true {
                told.put("note", "it is a built-in view and cannot be removed");
            }
            told.put("by", who(&answer, &answer["recording"]["by"]));
            told.put("recorded_at", answer["recording"]["at"].clone());
        }
        put_included_in(&mut told, &answer, &answer["included_in"]);
        let mut is_erased = false;
        if let Some(first) = removals.first() {
            let removal = names.ask(&json!({ "do": "get", "ids": [first], "view": answer["view"] }))?;
            let recording = &removal["datums"][0]["recording"];
            told.put("became", "removed");
            told.put("removed_by", who(&removal, &recording["by"]));
            told.put("removed_at", recording["at"].clone());
            told.put("removal", first.as_str());
            is_erased = names.is_erased(&answer["removed_by"])?;
        }
        if is_erased {
            told.put("marks", "erased");
            told.put("note", "it was erased for good, so it cannot be brought back");
        }
        let rows = |part: &str| -> Vec<Value> {
            let all = answer[part].as_array().into_iter().flatten();
            let all = all.map(|row| {
                let columns: &[&str] = match part {
                    "before" => &["datum", "kind", "was", "since", "by", "until", "ended_by"],
                    _ => &["datum", "kind", "since", "by", "until"],
                };
                let cell = |column: &&str| match (*column, &row[*column]) {
                    ("datum" | "by" | "ended_by", id) if !id.is_null() => who(&answer, id),
                    (_, Value::Null) => "".into(),
                    (_, value) => value.clone(),
                };
                columns
                    .iter()
                    .map(|column| ((*column).to_owned(), cell(column)))
                    .collect()
            });
            filled(all.collect(), &["by", "until", "ended_by"])
        };
        for part in ["includes", "excludes"] {
            let all = rows(part);
            if let Some(count) = count_of(part) {
                told.put(&format!("{part}_count"), count);
            }
            if !all.is_empty() {
                told.put(part, all);
            }
        }
        let before = rows("before");
        let has_history = !before.is_empty();
        if self.history {
            if let Some(count) = count_of("before") {
                told.put("before_count", count);
            }
            told.list("before", before, "it never included or took out anything else");
        }
        for (part, says) in [("reads", "rule"), ("edits", "means")] {
            let all = answer[part].as_object().into_iter().flatten();
            let row = |(field, said): (&String, &Value)| json!({ "field": who(&answer, &field.as_str().into()), says: strings(said).join(" / ") });
            let all: Vec<Value> = all.map(row).collect();
            if let Some(count) = count_of(part) {
                told.put(&format!("{part}_count"), count);
            }
            if !all.is_empty() {
                told.put(part, all);
            }
        }
        let may_drop = strings(&answer["may_drop"]);
        if let Some(count) = count_of("may_drop") {
            told.put("may_drop_count", count);
        }
        if !may_drop.is_empty() {
            let all = may_drop.into_iter().map(|one| who(&answer, &one.into()));
            told.put("may_drop", all.collect::<Vec<Value>>());
        }
        // What only `--history` shows is not missing.
        if counts.iter().any(|(part, _)| self.history || *part != "before") {
            told.put("more", true);
            told.steps.again_whole(None);
        }
        if has_history && !self.history {
            let shown = [command(&["view", "show"]), vec![written(&self.view)]].concat();
            told.steps.command(&[shown, command(&["--history"])].concat(), None);
        }
        let view = called(&answer).filter(|_| answer["name"].is_string() || is_of_erasures);
        let id = answer["view"].as_str().unwrap_or_default();
        if is_of_erasures {
            told.steps.offer(&["datum"], view.or(Some(id)));
        } else if removals.is_empty() {
            told.steps.offer(&["datum"], view.or(Some(id)));
            let change = [
                vec!["view".into(), "change".into(), written(&self.view)],
                vec!["--include".into(), DATUM.into(), "--by".into(), IDENTITY.into()],
            ];
            told.steps.command(&change.concat(), None);
        } else {
            let back = bring_back(&names, id, None);
            for words in &back {
                told.steps.command(words, None);
            }
            if back.is_empty() {
                told.steps.offer(&["view", "list"], None);
            }
        }
        cli.out.shown(told);
        Ok(())
    }
}

/// Refuses to take away the view that DNA_VIEW names, unless the command names the view to record it in
/// (capture#R1137).
pub fn not_in_use(names: &Names<'_>, id: &str, again: Vec<Word>) -> Result<(), Stop> {
    let Ok(used) = std::env::var("DNA_VIEW") else {
        return Ok(());
    };
    match names.ask(&json!({ "do": "view", "view": used })) {
        Ok(view) if view["view"] == id && view["removed_by"][0].is_null() => {}
        // One that is not there, or was removed, is ignored.
        _ => return Ok(()),
    }
    if let Some(stop) = names.stays(id) {
        return Err(stop);
    }
    let message = format!(
        "{used:?} is the view that DNA_VIEW names, so it is in use. Name the view to record this in with --view"
    );
    let refused = json!({ "cause": "view-in-use", "message": message });
    Err(Stop::offered(refused, Told::Commands(vec![again], Some(used))))
}

impl Remove {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let entry = cli.names(None).ask(&json!({ "do": "view", "view": self.name }))?;
        let id = entry["view"].as_str().unwrap_or_default().to_owned();
        let its_own = cli.names(Some(&id));
        // One that was removed already is refused as such.
        its_own.view_entry()?;
        if self.view.is_none() {
            let words = vec!["view".into(), "remove".into(), written(&self.name)];
            not_in_use(&its_own, &id, with_by(words, &self.by))?;
        }
        if let Some(view) = &self.view {
            cli.names(Some(view)).view_entry()?;
        }
        let by = its_own.person(&self.by)?;
        let answer = its_own.ask(&json!({ "do": "remove", "datum": id, "by": by, "view": self.view }))?;
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        let mut told = Shown::new(cli.out.steps());
        told.put(
            "removed",
            who(&json!({ "names": { &id: entry["name"] } }), &id.as_str().into()),
        );
        for part in ["removal", "point"] {
            told.put(part, answer[part].clone());
        }
        told.put("recorded_at", answer["at"].clone());
        told.put("note", "what was recorded stays, and no other view can take the name");
        let removal = answer["removal"].as_str().unwrap_or_default();
        told.steps.command(
            &with_by(
                command(&["datum", "remove", removal]),
                &as_typed(cli, None, &self.by, &by),
            ),
            None,
        );
        told.steps.offer(&["view", "list"], None);
        cli.out.shown(told);
        Ok(())
    }
}
