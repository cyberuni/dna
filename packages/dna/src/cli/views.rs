//! Views and whom they include. Only here, and in `init`, does a name make a new person.

use super::{
    facts::{command, with_by},
    links::MOST_OFFERED,
    names::{is_identity, listed, Names},
    run::{Cli, Stop, Told, WHICH_VIEW},
    shown::{who, Shown},
    steps::{called, written, Word, IDENTITY, NAME},
};
use crate::service::caseless;
use clap::Args;
use serde_json::{json, Value};

#[derive(Args)]
pub struct Add {
    /// What the new view is called
    name: String,
    /// Who makes it. The view that it starts from has to include this one
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// Start with only this one, and not from the view in use: a name, an alias, or an identity. A name that nobody in the store has
    /// makes a new person. Give it again for each one
    #[arg(long, value_name = "PERSON")]
    include: Vec<String>,
    /// The view to start from, by name or identity. The only view of a store needs no name
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

#[derive(Args)]
pub struct Change {
    /// The view to change, by name or identity. DNA_VIEW does not stand in for it
    view: String,
    /// Include what this one records: a name, an alias, or an identity. A name that nobody in the store has makes a new
    /// person. Give it again for each one
    #[arg(long, value_name = "PERSON", required_unless_present = "exclude")]
    include: Vec<String>,
    /// From now on, leave out what this one recorded. It stays in the store. Give it again for each one. Everything that
    /// is given happens, or nothing
    #[arg(long, value_name = "PERSON")]
    exclude: Vec<String>,
    /// Who makes the change, whom the view must include
    #[arg(long, env = "DNA_BY")]
    by: String,
}

#[derive(Args)]
pub struct Remove {
    /// The view to take away, by name or identity. The first view of a store, such as `main`, is a built-in view and cannot be removed
    name: String,
    /// Who takes it away, whom the view must include
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity, which cannot be the one that goes. Without it, another view of the store is used
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

#[derive(Args)]
pub struct Show {
    /// The view, by name or identity
    view: String,
    /// Show also who was excluded, by whom and when
    #[arg(long)]
    history: bool,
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

fn message(stop: &Stop) -> &str {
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

fn strings(all: &Value) -> Vec<String> {
    let all = all.as_array().into_iter().flatten();
    all.filter_map(Value::as_str).map(Into::into).collect()
}

/// The views of the store, the one that was set up first first.
pub fn views_of(names: &Names<'_>) -> Result<Vec<Value>, Stop> {
    let answer = names.ask(&json!({ "do": "views" }))?;
    Ok(answer["views"].as_array().cloned().unwrap_or_default())
}

/// Whether a view includes anybody. One that was made by hand can include nobody, and then nothing is read or said in it.
fn includes_somebody(view: &Value) -> bool {
    !strings(&view["includes"]).is_empty()
}

/// Whether a view, with all that is told of it, never included anybody. Only who recorded such a one can remove it.
fn is_of_nobody(entry: &Value) -> bool {
    let is_empty = |part: &str| entry[part].as_array().is_none_or(Vec::is_empty);
    is_empty("includes") && is_empty("excluded")
}

/// The view in which another one is removed or brought back: of the others that include somebody, the first one that
/// includes who acts, or else the first one. Those that were removed are not among `views`.
fn other_view<'v>(views: &'v [Value], id: &str, by: Option<&str>) -> Option<&'v str> {
    let others = || views.iter().filter(|view| view["id"] != id && includes_somebody(view));
    let knows = |view: &&Value| by.is_some_and(|by| strings(&view["includes"]).iter().any(|one| one == by));
    others().find(knows).or_else(|| others().next()).and_then(called)
}

/// A view that includes who makes it, which is what helps where no other one includes anybody. It names itself as the view in
/// use, because DNA_VIEW can name one in which nothing can be recorded.
fn a_new_view(by: Word) -> Vec<Word> {
    let words = command(&["view", "add"]);
    [
        words,
        vec![NAME.into(), "--by".into(), by, "--view".into(), NAME.into()],
    ]
    .concat()
}

/// Those of whom a view includes that a text stands for there, by a name or an alias: first exactly, and then without
/// regard to letter case (store#R31).
pub fn included_as(names: &Names<'_>, view: &str, included: &[&str], text: &str) -> Result<Vec<String>, Stop> {
    let asked = json!({ "view": view });
    for any_case in [false, true] {
        let named = json!({ "do": "named", "name": text, "any_case": any_case, "among": "included", "asked": asked });
        let aliased = json!({ "do": "alias", "alias": text, "any_case": any_case, "asked": asked });
        let mut found = [
            strings(&names.ask(&named)?["datums"]),
            strings(&names.ask(&aliased)?["datums"]),
        ]
        .concat();
        found.retain(|one| included.contains(&one.as_str()));
        found.sort_unstable();
        found.dedup();
        if !found.is_empty() {
            return Ok(found);
        }
    }
    Ok(vec![])
}

/// The commands that bring a removed view back, one for each removal. They name whoever asks when that view includes them,
/// as they typed it where the other view knows them so, and else a placeholder.
pub fn bring_back(names: &Names<'_>, id: &str, by: Option<&str>) -> Vec<Vec<Word>> {
    let ask = |request: Value| names.ask(&request).unwrap_or_default();
    let mut others = json!({ "do": "views", "most": 1 });
    if let Some(by) = by {
        others["including"] = by.into();
    }
    let others = ask(others);
    let mut first = others["views"][0].clone();
    if !first.is_null() && !includes_somebody(&first) {
        let all = views_of(names).unwrap_or_default();
        first = all.into_iter().find(includes_somebody).unwrap_or_default();
    }
    let Some(other) = called(&first) else {
        return vec![];
    };
    let entry = ask(json!({ "do": "view", "view": id }));
    // What was erased does not come back.
    if names.is_erased(&entry["removed_by"]).unwrap_or(true) {
        return vec![];
    }
    let rows = entry["includes"].as_array().into_iter().flatten();
    let included: Vec<&str> = rows.filter_map(|row| row["datum"].as_str()).collect();
    let its_own = || -> Option<Word> {
        if is_of_nobody(&entry) {
            return entry["recording"]["by"].as_str().map(|author| author.to_owned().into());
        }
        let by = by?;
        if let Some(known) = others["including"].as_str() {
            return included.contains(&known).then(|| by.to_owned().into());
        }
        if included.contains(&by) {
            return Some(by.to_owned().into());
        }
        match included_as(names, id, &included, by).unwrap_or_default().as_slice() {
            [one] => Some(one.clone().into()),
            _ => None,
        }
    };
    let who = its_own().unwrap_or(IDENTITY.into());
    let removals = strings(&entry["removed_by"]);
    let each = removals.iter().take(MOST_OFFERED);
    each.map(|removal| {
        let words = command(&["datum", "remove", removal, "--by"]);
        [words, vec![who.clone()], command(&["--view", other])].concat()
    })
    .collect()
}

/// A text that stands for several, with the same command for each of them.
fn each_named(stop: Stop, typed: impl Fn(&dyn Fn(&String) -> String) -> Vec<Word>, view: Option<&str>) -> Stop {
    let refused = match &stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) if cause(&stop) == "several-named" => refused,
        _ => return stop,
    };
    let is_it = |text: &String| message(&stop).starts_with(&format!("{text:?} "));
    let found = strings(&refused["found"]);
    let commands = found.iter().take(MOST_OFFERED).map(|id| {
        typed(&|text: &String| match is_it(text) {
            true => id.clone(),
            false => text.clone(),
        })
    });
    let commands = commands.collect();
    offering(stop, commands, view)
}

fn is_view(view: &Value, text: &str) -> bool {
    view["id"] == text || view["name"] == text
}

/// How a person is named in the next command: as they were typed, where that leads to them in this view.
pub fn as_typed(cli: &Cli<'_>, view: &str, typed: &str, person: &str) -> String {
    match cli.names(Some(view)).person(typed) {
        Ok(found) if found == person => typed.into(),
        _ => person.into(),
    }
}

/// An identity, an alias, or a name stands for who it names in the view in use, also for one that this view does not
/// include. Any other text stays, for DNA to look for in the other views. Who is acting is looked for first among
/// those that the view includes.
pub fn held_or_new(names: &Names<'_>, text: &str, acting: bool) -> Result<String, Stop> {
    let reads = names.view_if_any().is_some() && !is_identity(text) && names.word(text)?.is_none();
    if reads && !text.trim().is_empty() {
        for any_case in [false, true] {
            // A word of DNA is given as it is held, and is then refused as that word.
            if any_case && names.word_in_any_case(text)?.is_some() {
                return Ok(caseless(text).into_owned());
            }
            if let Some(found) = names.one_of(text, text, any_case)? {
                return Ok(found);
            }
            if acting {
                let included = names.included_named(text, any_case)?;
                if let Some(one) = names.only_one(text, included)? {
                    return Ok(one);
                }
            }
            let named = names.having(text, any_case)?;
            if let Some(one) = names.only_one(text, named)? {
                return Ok(one);
            }
        }
    }
    Ok(text.into())
}

impl Add {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let views = views_of(&cli.names(None))?;
        // Somebody can name the new view in DNA_VIEW before it is there.
        let named = self.view.as_deref().filter(|view| *view != self.name);
        let used = match (named, views.as_slice()) {
            (Some(named), _) => Some(named),
            (None, [only]) if includes_somebody(only) => called(only),
            _ => None,
        };
        let names = cli.names(used);
        if used.is_some() {
            names.view_entry()?;
        }
        let from = used.filter(|_| self.include.is_empty());
        let request = match from {
            Some(from) => self.starting(&names, from)?,
            None => self.fresh(&names).map_err(|stop| self.each_named(stop))?,
        };
        let mut answer = names
            .ask(&request)
            .map_err(|stop| self.taken(self.each_named(stop), &names))?;
        name_the_new(cli, &answer)?;
        let id = answer["view"].as_str().unwrap_or_default().to_owned();
        let by = answer["by"].as_str().unwrap_or_default().to_owned();
        let new = cli.names(Some(&id));
        let includes = new.included()?;
        if let Some(from) = from {
            let entry = views.iter().find(|view| is_view(view, from));
            answer["from"] = entry.map(|view| view["id"].clone()).unwrap_or_default();
        }
        answer["includes"] = includes.clone().into();
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        // A name is told as the view in use gives it, where the text was read, and else as the new view does.
        let people = |ids: &Value| -> Result<Vec<Value>, Stop> {
            let ids: Vec<Value> = strings(ids).into_iter().map(Value::from).collect();
            let told = cli.named(&new, &ids)?;
            if used.is_none() {
                return Ok(told);
            }
            let before = cli.named(&names, &ids)?.into_iter().zip(&ids);
            let each = before.zip(told);
            Ok(each
                .map(|((before, id), told)| if before == *id { told } else { before })
                .collect())
        };
        let mut told = Shown::new(cli.out.steps());
        told.put("view", format!("{} ({id})", self.name));
        if let Some(from) = from {
            let entry = json!({ "names": { answer["from"].as_str().unwrap_or_default(): from } });
            told.put("from", who(&entry, &answer["from"]));
        }
        told.put("by", people(&json!([by]))?.pop().unwrap_or_default());
        told.put("includes", people(&answer["includes"])?);
        if !answer["new"].is_null() {
            told.put("new", people(&answer["new"])?);
        }
        told.put("point", answer["point"].clone());
        let view = called(&json!({ "name": self.name, "id": id }))
            .unwrap_or_default()
            .to_owned();
        self.choosing(&mut told, &id, &view, &views);
        told.steps
            .command(&[command(&["view", "show"]), vec![written(&view)]].concat(), None);
        if includes.contains(&by) {
            let who = as_typed(cli, &id, &self.by, &by);
            told.steps.offer(&["datum", "add", NAME, "--by", &who], Some(&view));
        }
        cli.out.shown(told);
        Ok(())
    }

    /// A view that begins as another one is: whom it includes, and the rules by which it reads.
    fn starting(&self, names: &Names<'_>, from: &str) -> Result<Value, Stop> {
        let by = match names.person(&self.by) {
            Err(stop) if ["not-included", "no-such-included"].contains(&cause(&stop)) => None,
            by => Some(by?),
        };
        let start = names.ask(&json!({ "do": "view", "view": from }))?;
        let rows = start["includes"].as_array().into_iter().flatten();
        let include: Vec<&str> = rows.filter_map(|row| row["datum"].as_str()).collect();
        let Some(by) = by.filter(|by| include.contains(&by.as_str())) else {
            return Err(self.not_in(from, !include.is_empty()));
        };
        let mut reads = json!({});
        for (field, rules) in start["reads"].as_object().into_iter().flatten() {
            // Several rules for one field cannot be used, there or here.
            if let [rule] = rules.as_array().map(Vec::as_slice).unwrap_or_default() {
                reads[field] = rule.clone();
            }
        }
        Ok(json!({ "do": "new-view", "name": self.name, "by": by, "include": include, "reads": reads, "view": from }))
    }

    /// Whoever makes a view and is not in the one that it starts from would record what neither includes.
    /// Nobody can include them in a view that includes nobody, so that is offered for no such view.
    fn not_in(&self, from: &str, includes_somebody: bool) -> Stop {
        let message = format!(
            "the new view would start from the view {from}, which does not include {:?}. \
             Start with only those that you name with --include{}",
            self.by,
            match includes_somebody {
                true => format!(", or let somebody include you in {from} first"),
                false => String::new(),
            }
        );
        let refused = json!({ "cause": "not-included", "message": message });
        let alone = [
            vec!["view".into(), "add".into(), written(&self.name)],
            command(&["--include", &self.by]),
        ];
        let join = [
            vec!["view".into(), "change".into(), written(from)],
            command(&["--include", &self.by]),
            vec!["--by".into(), IDENTITY.into()],
        ];
        let mut commands = vec![with_by(alone.concat(), &self.by)];
        if includes_somebody {
            commands.push(join.concat());
        }
        Stop::offered(refused, Told::Commands(commands, None))
    }

    /// A view that includes those who are named, or else who makes it.
    fn fresh(&self, names: &Names<'_>) -> Result<Value, Stop> {
        let include = match self.include.is_empty() {
            true => std::slice::from_ref(&self.by),
            false => &self.include,
        };
        let mut by = held_or_new(names, &self.by, true)?;
        // The same text as `--by` means the same one.
        let taken = by.clone();
        let mut include = include
            .iter()
            .map(|one| match *one == self.by {
                true => Ok(taken.clone()),
                false => held_or_new(names, one, false),
            })
            .collect::<Result<Vec<_>, _>>()?;
        // New persons whose names differ only by case are one, with the name that `--by` gives, else the first of
        // `--include`.
        let mut first: Vec<String> = vec![];
        for who in [&mut by].into_iter().chain(&mut include) {
            if is_identity(who) {
                continue;
            }
            match first.iter().find(|one| caseless(one) == caseless(who)) {
                Some(one) => *who = one.clone(),
                None => first.push(who.clone()),
            }
        }
        Ok(json!({
            "do": "new-view", "name": self.name, "by": by, "include": include, "any_case": true,
            "view": names.view_if_any(),
        }))
    }

    /// How to go on in the new view, and in the one that needed no name until now.
    fn choosing(&self, told: &mut Shown<'_>, id: &str, view: &str, views: &[Value]) {
        let set = std::env::var("DNA_VIEW").ok();
        let old = views
            .first()
            .and_then(called)
            .filter(|_| views.len() == 1 && set.is_none());
        if old.is_some() {
            told.put("note", format!("from now on, {WHICH_VIEW}"));
        }
        // The first view of a store needs no name.
        if !views.is_empty() && set.is_none_or(|set| set != self.name && set != id) {
            told.steps.export("DNA_VIEW", view);
        }
        if let Some(old) = old {
            told.steps.export("DNA_VIEW", old);
        }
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
            let mut words = vec!["view".into(), "add".into(), written(&self.name)];
            for one in &self.include {
                words.extend(command(&["--include", &put(one)]));
            }
            with_by(words, &put(&self.by))
        };
        each_named(stop, typed, self.view.as_deref().filter(|view| *view != self.name))
    }
}

/// A new view makes a new person with the name as its content. A person is found by name by the field `name`, so each new
/// one gets that fact too.
pub fn name_the_new(cli: &Cli<'_>, answer: &Value) -> Result<(), Stop> {
    if answer["new"].is_null() {
        return Ok(());
    }
    let names = cli.names(answer["view"].as_str());
    let included = names.included()?;
    let by = answer["by"].as_str().unwrap_or_default().to_owned();
    let got = names.ask(&json!({ "do": "get", "ids": answer["new"] }))?;
    let made = got["datums"].as_array().into_iter().flatten();
    let facts: Vec<Value> = made
        .map(|one| json!({ "content": one["content"], "connects": { "subject": one["id"], "field": "name" } }))
        .collect();
    // Said by one that the view includes, so that it counts in the view.
    let author = match included.contains(&by) {
        true => by,
        false => included.first().cloned().unwrap_or(by),
    };
    let view = names.view_if_any();
    names.ask(&json!({ "do": "capture", "by": author, "datums": facts, "view": view }))?;
    Ok(())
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
        self.change(cli).map_err(|stop| each_named(stop, typed, None))
    }

    fn change(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(Some(&self.view));
        let entry = names.view_entry()?;
        let included = names.included()?;
        let by = acting(&names, &included, &self.view, &self.by)?;
        // Every one is read before anything is sent, so that all of it happens or nothing.
        let mut include: Vec<String> = vec![];
        let mut new: Vec<&String> = vec![];
        for text in &self.include {
            match to_include(&names, &included, text, &self.view)? {
                Some(found) => include.push(found),
                // A name that is given twice is one new person.
                None if new.iter().any(|one| caseless(one) == caseless(text)) => {}
                None => {
                    new.push(text);
                    include.push(text.clone());
                }
            }
        }
        // Two of one name could not be told apart by it later.
        let held: Vec<String> = include.iter().filter(|one| is_identity(one)).cloned().collect();
        for name in new {
            let same = names.named_among(&held, name, true)?;
            if !same.is_empty() {
                let message = format!("{name:?} is also the name of {}, which is given too", listed(&same));
                let refused = json!({ "cause": "already-there", "message": message });
                return Err(Stop::offered(refused, Told::Views));
            }
        }
        let exclude = self.exclude.iter();
        let exclude = exclude
            .map(|text| to_exclude(&names, &included, text, &self.view))
            .collect::<Result<Vec<_>, _>>()?;
        let request = json!({
            "do": "change-view", "view": entry["id"], "by": by, "include": include, "exclude": exclude, "any_case": true,
        });
        let mut answer = names.ask(&request).map_err(|stop| self.refused(stop, &names))?;
        let made = strings(&answer["new"]);
        // What was in the store already, apart from what this command made.
        let there: Vec<Value> = strings(&answer["included"])
            .into_iter()
            .filter(|one| !made.contains(one))
            .map(Value::from)
            .collect();
        for (part, all) in [("existing", Value::from(there)), ("new", answer["new"].clone())] {
            if let Some(answer) = answer.as_object_mut() {
                answer.shift_remove(part);
                if all.as_array().is_some_and(|all| !all.is_empty()) {
                    answer.insert(part.into(), all);
                }
            }
        }
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        let mut told = Shown::new(cli.out.steps());
        let view = called(&entry).unwrap_or_default();
        told.put("view", who(&answer, &entry["id"]));
        for part in ["included", "existing", "new", "excluded", "includes"] {
            let all = answer[part].as_array().into_iter().flatten();
            let all: Vec<Value> = all.map(|one| who(&answer, one)).collect();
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
                "the view no longer includes what they recorded. It stays in the store",
            );
        }
        told.steps
            .command(&[command(&["view", "show"]), vec![written(view)]].concat(), None);
        if !gone.is_empty() && !gone.contains(&by) {
            told.steps.command(&with_by(self.typed(&gone, &[]), &self.by), None);
        }
        cli.out.shown(told);
        Ok(())
    }

    /// A refusal because nobody would be left, with what can be done instead.
    fn refused(&self, stop: Stop, names: &Names<'_>) -> Stop {
        if cause(&stop) != "nothing-included" {
            return stop;
        }
        let mut words = self.typed(&[], &self.exclude);
        words.extend(["--include".into(), NAME.into()]);
        let mut commands = vec![with_by(words, &self.by)];
        let views = views_of(names).unwrap_or_default();
        // The one that was set up first always stays.
        let first = views.first().filter(|view| !is_view(view, &self.view));
        let first = first.filter(|view| includes_somebody(view)).and_then(called);
        if let Some(other) = first {
            let words = vec!["view".into(), "remove".into(), written(&self.view)];
            commands.push([with_by(words, &self.by), command(&["--view", other])].concat());
        }
        offering(stop, commands, None)
    }
}

/// Who acts on a view, whom it has to include.
fn acting(names: &Names<'_>, included: &[String], view: &str, text: &str) -> Result<String, Stop> {
    let by = names.person(text)?;
    match included.contains(&by) {
        true => Ok(by),
        false => {
            let message = format!("the view {view} does not include {text:?}, so {text:?} cannot change it");
            let refused = json!({ "cause": "not-included", "message": message, "found": [by] });
            if included.is_empty() {
                // Nobody can include anybody there.
                return Err(Stop::offered(refused, Told::Views));
            }
            Err(Stop::offered(refused, Told::Include(vec![by], view.into())))
        }
    }
}

/// The one of a view that a text names, to exclude it.
fn to_exclude(names: &Names<'_>, included: &[String], text: &str, view: &str) -> Result<String, Stop> {
    let nobody = |found: Value| {
        let message = format!("the view {view} does not include {text:?}, so there is nobody to exclude");
        let mut refused = json!({ "cause": "not-included", "message": message });
        if !found.is_null() {
            refused["found"] = found;
        }
        let shows = vec!["view".into(), "show".into(), written(view)];
        Stop::offered(refused, Told::Commands(vec![shows], None))
    };
    match names.person(text) {
        Ok(found) if included.contains(&found) => Ok(found),
        Ok(found) => Err(nobody(json!([found]))),
        Err(Stop::Offered(refused, _)) if refused["cause"] != "several-named" => Err(nobody(refused["found"].clone())),
        Err(other) => Err(other),
    }
}

/// The datum that a text names, to include it in the view, or `None` when nobody here has the name.
fn to_include(names: &Names<'_>, included: &[String], text: &str, view: &str) -> Result<Option<String>, Stop> {
    let found = if is_identity(text) {
        names.ask(&json!({ "do": "get", "ids": [text] }))?;
        Some(text.to_owned())
    } else if names.word(text)?.is_some() {
        return Err(Names::not_a_person(text));
    } else if text.trim().is_empty() {
        return Err(Stop::refused("not-a-name", "an empty text is no name"));
    } else {
        let mut found = None;
        for any_case in [false, true] {
            if any_case && names.word_in_any_case(text)?.is_some() {
                return Err(Names::not_a_person(text));
            }
            found = match names.one_of(text, text, any_case)? {
                Some(one) => Some(one),
                None => names.only_one(text, names.having(text, any_case)?)?,
            };
            if found.is_some() {
                break;
            }
        }
        found
    };
    if found.as_ref().is_some_and(|found| included.contains(found)) {
        let message = format!("the view {view} includes {text:?} already");
        let refused = json!({ "cause": "already-there", "message": message });
        let shows = vec!["view".into(), "show".into(), written(view)];
        return Err(Stop::offered(refused, Told::Commands(vec![shows], None)));
    }
    Ok(found)
}

impl Show {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(None);
        let answer = names.ask(&json!({ "do": "view", "view": self.view }))?;
        let is_of_nobody = is_of_nobody(&answer);
        let removals = strings(&answer["removed_by"]);
        let removal = match removals.first() {
            Some(removal) if is_of_nobody => names.ask(&json!({ "do": "get", "ids": [removal], "only": "every" }))?,
            Some(removal) => names.ask(&json!({ "do": "get", "ids": [removal], "view": answer["view"] }))?,
            None => Value::Null,
        };
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        let mut told = Shown::new(cli.out.steps());
        // What became of it is told below.
        let mut plain = answer.clone();
        if let Some(plain) = plain.as_object_mut() {
            plain.shift_remove("removed");
        }
        told.put("view", who(&plain, &answer["view"]));
        told.put("by", who(&answer, &answer["recording"]["by"]));
        told.put("recorded_at", answer["recording"]["at"].clone());
        if let Some(first) = removals.first() {
            let recording = &removal["datums"][0]["recording"];
            told.put("became", "removed");
            told.put("removed_by", who(&removal, &recording["by"]));
            told.put("removed_at", recording["at"].clone());
            told.put("removal", first.as_str());
        }
        let is_erased = !removals.is_empty() && names.is_erased(&answer["removed_by"])?;
        if is_erased {
            told.put("marks", "erased");
            told.put("note", "it was erased for good, so it cannot be brought back");
        }
        let rows = |part: &str| -> Vec<Value> {
            let all = answer[part].as_array().into_iter().flatten();
            all.map(|row| {
                let mut row = row.clone();
                for person in ["datum", "by", "excluded_by"] {
                    if !row[person].is_null() {
                        row[person] = who(&answer, &row[person]);
                    }
                }
                row
            })
            .collect()
        };
        told.put("includes", rows("includes"));
        let excluded = rows("excluded");
        let was_excluded = !excluded.is_empty();
        if self.history {
            told.list("excluded", excluded, "nobody was excluded");
        }
        for (part, says) in [("reads", "rule"), ("edits", "means")] {
            let all = answer[part].as_object().into_iter().flatten();
            let row = |(field, said): (&String, &Value)| json!({ "field": who(&answer, &field.as_str().into()), says: strings(said).join(" / ") });
            let all: Vec<Value> = all.map(row).collect();
            if !all.is_empty() {
                told.put(part, all);
            }
        }
        for part in ["may_drop", "may_erase"] {
            let all = strings(&answer[part]);
            if !all.is_empty() {
                let all = all.into_iter().map(|one| who(&answer, &one.into()));
                told.put(part, all.collect::<Vec<Value>>());
            }
        }
        let shown = [command(&["view", "show"]), vec![written(&self.view)]].concat();
        if was_excluded && !self.history {
            told.steps.command(&[shown, command(&["--history"])].concat(), None);
        }
        self.offers(cli, &answer, &mut told)?;
        cli.out.shown(told);
        Ok(())
    }

    /// Only commands that would succeed, each with the view that it runs in (reach#R1180).
    fn offers(&self, cli: &Cli<'_>, answer: &Value, told: &mut Shown<'_>) -> Result<(), Stop> {
        let id = answer["view"].as_str().unwrap_or_default();
        let included = answer["includes"][0]["datum"].as_str();
        let removals = strings(&answer["removed_by"]);
        if let (Some(_), true) = (included, removals.is_empty()) {
            let view = called(answer).filter(|_| answer["name"].is_string());
            told.steps.offer(&["datum"], view.or(Some(id)));
            let change = [
                vec!["view".into(), "change".into(), written(&self.view)],
                vec!["--include".into(), NAME.into(), "--by".into(), IDENTITY.into()],
            ];
            told.steps.command(&change.concat(), None);
            return Ok(());
        }
        let views = views_of(&cli.names(None))?;
        // Whom the view includes decides on it, or who recorded it, when it never included anybody.
        let author = answer["recording"]["by"].as_str().filter(|_| is_of_nobody(answer));
        let Some(other) = other_view(&views, id, author) else {
            told.steps.command(&a_new_view(IDENTITY.into()), None);
            return Ok(());
        };
        let (words, datum): (Vec<Word>, &str) = match removals.first() {
            Some(removal) => (command(&["datum", "remove", removal, "--by"]), removal),
            None => {
                let words = vec!["view".into(), "remove".into(), written(&self.view), "--by".into()];
                (words, id)
            }
        };
        let can = |by: &str| {
            let request = json!({ "do": "remove", "datum": datum, "by": by, "view": other, "only_tell": true });
            match cli.names(None).ask(&request) {
                Err(stop) if cause(&stop) == "trouble" => Err(stop),
                told => Ok(told.is_ok()),
            }
        };
        let by = match included.or(author) {
            Some(by) if can(by)? => Some(by),
            _ => None,
        };
        match by {
            Some(by) => {
                let by = author.map_or(IDENTITY.into(), |_| by.to_owned().into());
                told.steps.command(&[words, vec![by]].concat(), Some(other));
            }
            None => told.steps.offer(&["view", "list"], None),
        }
        Ok(())
    }
}

impl Remove {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let its_own = cli.names(Some(&self.name));
        let entry = its_own.ask(&json!({ "do": "view", "view": self.name }))?;
        let id = entry["view"].as_str().unwrap_or_default().to_owned();
        let include = entry["includes"].as_array().into_iter().flatten();
        let included: Vec<String> = include
            .filter_map(|row| row["datum"].as_str())
            .map(Into::into)
            .collect();
        let views = views_of(&its_own)?;
        let first = other_view(&views, &id, None);
        if first.is_none() && entry["removed_by"][0].is_null() {
            return Err(its_own.stays(&id).unwrap_or_else(|| self.nowhere()));
        }
        let by = match is_of_nobody(&entry) {
            // Nobody has a name there, so who acts is read in another view. DNA says whether they recorded it.
            true => cli.names(first).person(&self.by),
            false => acting(&cli.names(Some(&id)), &included, &self.name, &self.by),
        };
        let by = by.map_err(|stop| its_own.stays(&id).unwrap_or(stop))?;
        // A view that includes who does this can also bring the other one back by the same name.
        let other = other_view(&views, &id, Some(&by));
        let used = self.view.as_deref().or(other).unwrap_or(&id);
        if self.view.is_some() {
            // Nothing is done in a view that was removed.
            cli.names(Some(used)).view_entry()?;
        }
        let request = json!({ "do": "remove", "datum": id, "by": by, "view": used });
        let answer = its_own
            .ask(&request)
            .map_err(|stop| self.refused(&its_own, stop, (request["datum"].as_str(), &by, other)))?;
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
        let who = as_typed(cli, used, &self.by, &by);
        told.steps
            .command(&with_by(command(&["datum", "remove", removal]), &who), Some(used));
        told.steps.offer(&["view", "list"], None);
        cli.out.shown(told);
        Ok(())
    }

    /// There is no view in which this could be done.
    fn nowhere(&self) -> Stop {
        let message = format!(
            "a view is removed from another one, and no other view includes anybody. To remove {:?}, set up a view that \
             includes somebody first",
            self.name
        );
        let refused = json!({ "cause": "no-view", "message": message });
        // By a name, a new person would be made, who did not record anything.
        let by = match is_identity(&self.by) {
            true => written(&self.by),
            false => IDENTITY.into(),
        };
        Stop::offered(refused, Told::Commands(vec![a_new_view(by)], None))
    }

    /// The view in use is not removed, so another one is named, when it can be done from there. The one that always stays has
    /// no such command.
    fn refused(&self, names: &Names<'_>, stop: Stop, (id, by, other): (Option<&str>, &str, Option<&str>)) -> Stop {
        let name = &self.name;
        let Some(other) = other.filter(|_| cause(&stop) == "view-in-use") else {
            return stop;
        };
        let from_there = json!({ "do": "remove", "datum": id, "by": by, "view": other, "only_tell": true });
        if let Err(why) = names.ask(&from_there) {
            return why;
        }
        let message = format!("{name:?} is the view in use. Name another one with --view");
        let words = [
            vec!["view".into(), "remove".into(), written(name)],
            command(&["--by", &self.by, "--view", other]),
        ];
        let refused = json!({ "cause": "view-in-use", "message": message });
        Stop::offered(refused, Told::Commands(vec![words.concat()], None))
    }
}
