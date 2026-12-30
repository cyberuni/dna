//! `dna field`: which fields there are and what each is for, a new one, and another name or description for one
//! (reach#R1334 to R1337).

use super::{
    facts::{self, command, with_by, without_unused, written, Built},
    links::{self, Meant, Reads, MOST_OFFERED},
    names::{can_be_given, is_identity, Names},
    offers::{fits_a_field, saying, takes_no},
    paging::{Limited, Texts},
    run::{Cli, Stop, Told},
    shown::{self, Shown},
    steps::{Word, IDENTITY, NAME, TEXT},
    views::cause,
    word_beside::WordBeside,
};
use crate::service::{caseless, MOST_USED};
use clap::Subcommand;
use serde_json::{json, Value};

const DESCRIPTION: &str = "dna:description";
/// The most fields that one answer has (ask#R1331).
const MOST: usize = 1000;

#[derive(Subcommand)]
pub enum FieldDo {
    /// List the fields of the view, with what each is for and how many facts are in it. DNA's own are apart
    List(Listed),
    /// Show one field: what it is for, who made it, how it is read, and the newest facts in it
    Show(Show),
    /// Make a field, and say what it is for, before anything is said in it
    ///
    /// Look at `dna field list` first. Two fields for the same thing split what is known of it.
    Add(Add),
    /// Give a field another name, or say what it is for. It stays the same field, so no fact is lost
    Change(Change),
}

#[derive(clap::Args)]
pub struct List {
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
    /// Show what is in the whole store, and not only what is in the view. It needs no view
    #[arg(long)]
    all: bool,
}

/// The whole list, which can be cut at another number.
#[derive(clap::Args)]
pub struct Listed {
    #[command(flatten)]
    of: List,
    #[command(flatten)]
    limited: Limited,
}

#[derive(clap::Args)]
pub struct Show {
    /// The field, by name, alias, or identity
    field: String,
    #[command(flatten)]
    of: List,
}

#[derive(clap::Args)]
pub struct Add {
    /// What it is called: letters from A to Z, digits, `_`, and `-`
    name: String,
    /// What it is for, in one sentence
    #[arg(long, value_name = "TEXT")]
    description: Option<String>,
    /// Make a second field of a name that only another view has
    #[arg(long)]
    another: bool,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

#[derive(clap::Args)]
pub struct Change {
    /// The field, by name, alias, or identity
    field: String,
    /// What it is called from now on. The name before still leads to it
    #[arg(long)]
    name: Option<String>,
    /// What it is for, in one sentence
    #[arg(long, value_name = "TEXT")]
    description: Option<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    view: Option<String>,
}

impl FieldDo {
    pub fn understood(&self) -> Result<(), Stop> {
        match self {
            FieldDo::Change(Change {
                name: None,
                description: None,
                ..
            }) => Err(Stop::NotUnderstood(
                "field change takes --name, --description, or both".into(),
            )),
            FieldDo::Add(Add { name, .. })
            | FieldDo::Change(Change { name: Some(name), .. })
            | FieldDo::Show(Show { field: name, .. })
                if name.trim().is_empty() =>
            {
                Err(Stop::refused("not-named", "a field needs a text"))
            }
            _ => Ok(()),
        }
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            FieldDo::List(list) => list.run(cli),
            FieldDo::Show(show) => show.run(cli),
            FieldDo::Add(add) => add.run(cli),
            FieldDo::Change(change) => change.run(cli),
        }
    }
}

/// How a field is named in a command that is offered: by its name when that leads to it, and else by its identity.
fn leading(names: &Names<'_>, field: &Value) -> String {
    let id = field["id"].as_str().unwrap_or_default();
    let name = field["name"].as_str().unwrap_or(id);
    match names.field_if_any(name) {
        Ok(Some(found)) if found == id => name.into(),
        _ => id.into(),
    }
}

/// How many facts are in it, which is null for who recorded something.
fn used(field: &Value) -> Value {
    match (field["counted_all"] == false, field["used"].as_u64()) {
        (true, Some(more)) if more > MOST_USED as u64 => format!("more than {MOST_USED}").into(),
        (true, _) => format!("at least {}", field["used"]).into(),
        _ => field["used"].clone(),
    }
}

/// Whether the view in use has a field that somebody made, beside some (reach#R1338).
pub fn has_other(names: &Names<'_>, made: &[String]) -> bool {
    let count_to = made.len() + 1;
    let asked = names.now().unwrap_or_default();
    let known = names.ask(&json!({ "do": "fields", "count_to": count_to, "asked": asked }));
    // Those that were made just now are in it.
    known.is_ok_and(|known| known["count"].as_u64() == Some(count_to as u64))
}

impl List {
    fn names<'a>(&self, cli: &Cli<'a>) -> Names<'a> {
        let names = cli.names(self.view.as_deref());
        match self.all {
            true => names.of_all(),
            false => names,
        }
    }

    fn asked(&self, names: &Names<'_>) -> Result<Value, Stop> {
        let mut asked = names.now()?;
        if self.all {
            asked["all"] = true.into();
        }
        Ok(asked)
    }

    /// The words of a command with `--all` when this one has it.
    fn of(&self, words: Vec<Word>) -> Vec<Word> {
        [words, self.all.then(|| "--all".into()).into_iter().collect()].concat()
    }
}

impl Listed {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let of = &self.of;
        let names = of.names(cli);
        // As many as `--limit` says, or as the form shows without it, but never more than DNA gives at once.
        let most = cli.out.rows().min(MOST);
        let mut answer = names.ask(&json!({ "do": "fields", "most": most, "asked": of.asked(&names)? }))?;
        let given = answer["fields"].as_array().map_or(0, Vec::len);
        let count = answer["count"].as_u64().filter(|count| *count > given as u64);
        if cli.out.is_json() {
            if let Some(count) = count {
                answer["fields_count"] = count.into();
                answer["more"] = true.into();
            }
            cli.out.json(&answer);
            return Ok(());
        }
        let row = |field: &Value| {
            json!({
                "name": field["name"],
                "description": cli.out.cut(field["description"].clone()),
                "used": used(field),
                "field": field["id"],
            })
        };
        let rows = |name: &str| -> Vec<Value> { answer[name].as_array().into_iter().flatten().map(row).collect() };
        let view = names.view_if_any();
        let fields = rows("fields");
        let is_none = fields.is_empty();
        let mut shown = Shown::new(cli.out.steps());
        if let Some(count) = count {
            shown.put("fields_count", count);
        }
        shown.list("fields", fields, "0 fields that somebody made");
        if count.is_some() {
            shown.put("more", true);
        }
        shown.put("built_in", rows("built_in"));
        let outside = answer["not_in_view"].as_u64().unwrap_or_default();
        match outside {
            0 => {}
            1 => shown.put("not_in_view", "1 field"),
            many => shown.put("not_in_view", format!("{many} fields")),
        }
        if is_none {
            let words = [command(&["field", "add"]), vec![NAME.into()]].concat();
            let words = [
                words,
                vec!["--description".into(), TEXT.into(), "--by".into(), IDENTITY.into()],
            ];
            shown.steps.command(&words.concat(), view);
        } else {
            let first = leading(&names, &answer["fields"][0]);
            let words = [command(&["field", "show"]), written(&[&first])].concat();
            shown.steps.command(&of.of(words), view);
        }
        // One answer of DNA has no more than `MOST`.
        if count.is_some() && most < MOST {
            shown.steps.again_whole(view);
        }
        if outside > 0 {
            shown.steps.offer(&["field", "list", "--all"], None);
        }
        cli.out.shown(shown);
        Ok(())
    }
}

/// One field, as DNA tells it.
fn one(names: &Names<'_>, id: &str, asked: &Value) -> Result<Value, Stop> {
    let answer = names.ask(&json!({ "do": "fields", "field": id, "asked": asked }))?;
    Ok(answer["field"].clone())
}

impl Show {
    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = self.of.names(cli);
        let asked = self.of.asked(&names)?;
        let id = names.field(&self.field)?;
        let answer = names.ask(&json!({ "do": "fields", "field": id, "asked": asked }))?;
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        let field = &answer["field"];
        let view = names.view_if_any();
        let newest: Vec<&Value> = field["newest"].as_array().into_iter().flatten().collect();
        let mut named = vec![&field["recording"]["by"]];
        for fact in &newest {
            named.extend([
                &fact["connects"]["subject"],
                &fact["connects"]["value"],
                &fact["recording"]["by"],
            ]);
        }
        let people = cli.people_of(&names, named.into_iter())?;
        let mut shown = Shown::new(cli.out.steps());
        shown.put("field", field["id"].clone());
        shown.put("name", field["name"].clone());
        if !field["called"].is_null() {
            shown.put("called", field["called"].clone());
        }
        shown.put("description", cli.out.cut(field["description"].clone()));
        let is_built_in = field["built_in"] == true;
        if is_built_in {
            shown.put("built_in", true);
        } else {
            let aliases = field["aliases"].as_array().into_iter().flatten();
            let aliases: Vec<&str> = aliases.filter_map(Value::as_str).collect();
            shown.put("aliases", cli.out.cut(aliases.join(", ").into()));
            shown.put("by", shown::who(&people, &field["recording"]["by"]));
            shown.put("recorded_at", field["recording"]["at"].clone());
        }
        shown.put("reads", field["rule"].clone());
        if field["rule_set"] == true {
            shown.put("rule_set", true);
        }
        if field["rule_unusable"] == true {
            shown.put("rule_unusable", true);
        }
        shown.put("used", used(field));
        let is_outside = field["in_view"] == false;
        if is_outside {
            shown.put("not_in_view", true);
        }
        let rows = newest.iter().map(|fact| {
            let (value, links_to) = links::columns(fact);
            json!({
                "thing": shown::who(&people, &fact["connects"]["subject"]),
                "value": cli.out.cut(value),
                "links_to": shown::who(&people, &links_to),
                "by": shown::who(&people, &fact["recording"]["by"]),
                "fact": fact["id"],
            })
        });
        shown.list("newest", without_unused(rows.collect()), "0 facts");
        if let Some(value) = newest.iter().find_map(|fact| searched(&names, fact)) {
            let pair = format!("{}={value}", self.field);
            let words = [command(&["datum", "search"]), written(&[&pair])].concat();
            shown.steps.command(&self.of.of(words), view);
        }
        if !is_built_in {
            let words = [
                command(&["field", "change"]),
                written(&[&self.field]),
                vec!["--description".into(), TEXT.into(), "--by".into(), IDENTITY.into()],
            ];
            // It records in a view, so without one it has a placeholder.
            shown.steps.command(&words.concat(), view.or(Some(super::steps::VIEW)));
        }
        if is_outside && !self.of.all {
            let words = [
                command(&["field", "show"]),
                written(&[&self.field]),
                command(&["--all"]),
            ];
            shown.steps.command(&words.concat(), None);
        }
        cli.out.shown(shown);
        Ok(())
    }
}

/// What a fact holds as a search takes it, when that is one content or one link.
fn searched(names: &Names<'_>, fact: &Value) -> Option<String> {
    let (value, links_to) = links::columns(fact);
    if let Some(to) = links_to.as_str() {
        return Some(format!("@{}", names.typed(to)));
    }
    (!value.is_null() && links_to.is_null()).then(|| links::typed(&value))
}

/// What a text means as the description or the name of a field, which hold words.
fn words_of(
    names: &Names<'_>,
    field: &str,
    text: &str,
    by: &str,
    again: &dyn Fn(&str) -> Vec<Word>,
) -> Result<Meant, Stop> {
    let all = [text.to_owned()];
    links::all_lead(names, &all, Reads::Value(field), by, &|all| again(&all[0]), &|_| true)?;
    Ok(links::meant(names, Some(field), text)?.unwrap_or(Meant::Holds(text.into())))
}

/// The fact that gives a field its name or its description where nothing holds there yet.
fn said(of: &str, field: &str, meant: &Meant) -> Value {
    let mut fact = json!({ "connects": { "subject": of, "field": field, "added_beside": field } });
    meant.put(&mut fact);
    fact
}

/// The fields that a text leads to, as `fact add` finds them, and whether one of them is in the view in use.
fn led(names: &Names<'_>, text: &str) -> Result<(Vec<String>, bool), Stop> {
    let found = match names.field_if_any(text) {
        Ok(found) => found.into_iter().collect(),
        Err(Stop::Offered(refused, _)) if refused["cause"] == "several-named" => {
            let all = refused["found"].as_array().into_iter().flatten();
            all.filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>()
        }
        Err(stop) => return Err(stop),
    };
    // A word of DNA is in every view.
    let outside = names.not_in_view(&found)?;
    let is_here = found.iter().any(|one| !outside.contains(one));
    Ok((found, is_here))
}

/// Refuses a name that leads to a field already. `again` is the command that makes another one on purpose.
fn already_there(
    names: &Names<'_>,
    text: &str,
    found: &[String],
    description: Option<&str>,
    by: &str,
    again: Option<Vec<Word>>,
) -> Result<Stop, Stop> {
    let view = names.view()?.to_owned();
    let here = names.view_entry()?;
    let here = super::steps::called(&here).unwrap_or(&view).to_owned();
    let asked = names.now()?;
    let outside = names.not_in_view(found)?;
    let (mut each, mut offered) = (vec![], vec![]);
    for id in found.iter().take(MOST_OFFERED) {
        let field = one(names, id, &asked)?;
        let called = field["name"].as_str().unwrap_or(id);
        let mut told = match is_identity(id) {
            true => format!("{called} ({id})"),
            false => called.to_owned(),
        };
        let within = match outside.contains(id) {
            _ if !is_identity(id) => None,
            true => names.views_having(id)?.into_iter().next(),
            false => Some(here.clone()),
        };
        if let Some(within) = within {
            told += &format!(" in {within}");
        }
        if let Some(what) = field["description"].as_str() {
            told += &format!(", {}", Texts::default().cut(what.into()).as_str().unwrap_or_default());
        }
        each.push(told);
        let named = if found.len() == 1 { text } else { id };
        offered.push([command(&["field", "show"]), written(&[named])].concat());
        if let (Some(what), true) = (description, is_identity(id)) {
            let words = [
                command(&["field", "change"]),
                written(&[named]),
                command(&["--description"]),
                written(&[what]),
            ];
            offered.push(with_by(words.concat(), by));
        }
    }
    if found.len() > each.len() {
        each.push(format!("{} more", found.len() - each.len()));
    }
    offered.extend(again);
    let message = match found.len() {
        1 => format!("{text:?} is a field already: {}", each.join("; ")),
        many => format!("{text:?} leads to {many} fields already: {}", each.join("; ")),
    };
    let refused = json!({ "cause": "already-there", "message": message });
    Ok(Stop::offered(refused, Told::Commands(offered, Some(view))))
}

/// How often a command looks again, after another command made the same field while it ran.
const TRIES: usize = 3;

/// Others were faster each time that a command looked. `again` is that command.
fn outrun(again: Vec<Word>, view: &str) -> Stop {
    let message = "others recorded something about this field at the same moment, and were faster. \
                   Nothing was recorded. Send the command again";
    let refused = json!({ "cause": "already-there", "message": message });
    Stop::offered(refused, Told::Commands(vec![again], Some(view.into())))
}

fn is_taken(stop: &Stop) -> bool {
    cause(stop) == "already-there"
}

impl Add {
    fn typed(&self, description: Option<&str>, another: bool) -> Vec<Word> {
        self.named(&self.name, description, another)
    }

    fn named(&self, name: &str, description: Option<&str>, another: bool) -> Vec<Word> {
        let mut words = [command(&["field", "add"]), written(&[name])].concat();
        if let Some(description) = description {
            words.extend(command(&["--description"]));
            words.extend(written(&[description]));
        }
        words.extend(another.then(|| "--another".into()));
        with_by(words, &self.by)
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        can_be_given(&self.name)?;
        if is_identity(&self.name) {
            let message = format!(
                "{:?} has the form of an identity, and is read as one. Use another name",
                self.name
            );
            return Err(Stop::refused("not-a-name", message));
        }
        let mut tries = 0;
        let (built, mut answer) = loop {
            tries += 1;
            let (found, is_here) = led(&names, &self.name)?;
            if !found.is_empty() && (is_here || !self.another) {
                let again = (!is_here).then(|| self.typed(self.description.as_deref(), true));
                let description = self.description.as_deref();
                return Err(already_there(&names, &self.name, &found, description, &self.by, again)?);
            }
            if found.is_empty() {
                fits_a_field(&self.name, &view, &|name| {
                    self.named(name, self.description.as_deref(), self.another)
                })?;
            }
            let mut built = Built::default();
            let field = built.new_field(&names, &self.name)?;
            if !self.another {
                // Another view can get one while this runs.
                let mut anywhere = built.unless[0].clone();
                anywhere["asked"] = names.of_whole_store().now()?;
                built.unless.push(anywhere);
            }
            if let Some(description) = &self.description {
                let again = |text: &str| self.typed(Some(text), self.another);
                let meant = words_of(&names, DESCRIPTION, description, &self.by, &again)?;
                built.datums.push(said(&field, DESCRIPTION, &meant));
            }
            let capture =
                json!({ "do": "capture", "by": by, "datums": built.datums, "unless": built.unless, "view": view });
            match names.ask(&capture) {
                Ok(answer) => break (built, answer),
                Err(stop) if is_taken(&stop) && tries < TRIES => {}
                Err(stop) if is_taken(&stop) => {
                    return Err(outrun(self.typed(self.description.as_deref(), self.another), &view));
                }
                Err(stop) => return Err(stop),
            }
        };
        let id = answer["keys"]["field"].as_str().unwrap_or_default().to_owned();
        let mut notes = built.notes(cli, &names)?;
        if let Some(beside) = WordBeside::of(&self.name, None) {
            notes.push(beside.note(&names, None)?);
        }
        let of = json!({ "id": id, "name": self.name });
        let named = leading(&names.within(&view), &of);
        let mut steps = cli.out.steps();
        steps.command(&[command(&["field", "show"]), written(&[&named])].concat(), Some(&view));
        tell(cli, &names, &id, self.description.as_deref(), notes, &mut answer, steps)
    }
}

/// Tells what a field is called and is for now.
fn tell(
    cli: &Cli<'_>,
    names: &Names<'_>,
    id: &str,
    description: Option<&str>,
    notes: Vec<String>,
    answer: &mut Value,
    steps: super::steps::Steps<'_>,
) -> Result<(), Stop> {
    let mut lead = vec![("field", cli.labels(names, &[id.to_owned()])?.into())];
    answer["field"] = id.into();
    if let Some(description) = description {
        lead.push(("description", cli.out.cut(description.into())));
        answer["description"] = description.into();
    }
    cli.tell_entered(names, &mut lead, answer);
    if !notes.is_empty() {
        super::included::add_note(&mut lead, answer, &notes.join(". "));
    }
    cli.told_apart(answer, &lead, steps);
    Ok(())
}

/// What a change records: the edits of facts that hold, and the datums that are new.
#[derive(Default)]
struct Changed {
    edits: Vec<Value>,
    datums: Vec<Value>,
    unless: Vec<Value>,
}

impl Change {
    fn typed(&self, name: Option<&str>, description: Option<&str>) -> Vec<Word> {
        let mut words = [command(&["field", "change"]), written(&[&self.field])].concat();
        for (flag, value) in [("--name", name), ("--description", description)] {
            if let Some(value) = value {
                words.extend(command(&[flag]));
                words.extend(written(&[value]));
            }
        }
        with_by(words, &self.by)
    }

    /// Gives a value where one fact holds, or where none does.
    fn give(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        id: &str,
        (field, text): (&str, &str),
        changed: &mut Changed,
    ) -> Result<(), Stop> {
        let again = |text: &str| match field == DESCRIPTION {
            true => self.typed(self.name.as_deref(), Some(text)),
            false => self.typed(Some(text), self.description.as_deref()),
        };
        let meant = words_of(names, field, text, &self.by, &again)?;
        let held = facts::holding(names, id, field)?;
        match held.as_slice() {
            [] => {
                let asked = names.now()?;
                changed
                    .unless
                    .push(json!({ "do": "state", "thing": id, "field": field, "asked": asked }));
                changed.datums.push(said(id, field, &meant));
            }
            [one] => {
                let mut edit = json!({ "fact": one["fact"] });
                meant.put_edit(&mut edit);
                // Another command can have changed the same fact since it was looked at.
                for role in ["follows", "replaces", "removes"] {
                    let connects = json!([{ "role": role, "to": one["fact"] }]);
                    let asked = names.now()?;
                    changed
                        .unless
                        .push(json!({ "do": "connecting", "connects": connects, "asked": asked }));
                }
                changed.edits.push(edit);
            }
            _ => {
                let typed = |fact: &str| {
                    let words = [command(&["fact", "change", fact]), written(&[&facts::as_value(text)])];
                    with_by(words.concat(), &self.by)
                };
                // A fact takes the one new value, so the other option is not in what is offered.
                let other = match field == DESCRIPTION {
                    true => self.name.as_ref().map(|_| "--name"),
                    false => self.description.as_ref().map(|_| "--description"),
                };
                let stop = facts::several(cli, names, (&self.field, field), held, &typed)?;
                return Err(saying(stop, other.map(|other| takes_no("fact change", other))));
            }
        }
        Ok(())
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        let id = names.field(&self.field)?;
        if !is_identity(&id) {
            let message = format!("{id:?} is a word of DNA, which names and describes it");
            let shows = [command(&["field", "show"]), written(&[&id])].concat();
            let refused = json!({ "cause": "of-dna", "message": message });
            return Err(Stop::offered(refused, Told::Commands(vec![shows], Some(view))));
        }
        let before = one(&names, &id, &names.now()?)?;
        let mut tries = 0;
        let mut answer = loop {
            tries += 1;
            match self.record(cli, &names, &id, &by, &view) {
                Ok(answer) => break answer,
                Err(stop) if is_taken(&stop) && cause_is_of_capture(&stop) => {
                    if tries == TRIES {
                        return Err(outrun(
                            self.typed(self.name.as_deref(), self.description.as_deref()),
                            &view,
                        ));
                    }
                }
                Err(stop) => return Err(stop),
            }
        };
        let mut steps = cli.out.steps();
        let now = names.within(&view);
        let called = self.name.as_deref().unwrap_or(&self.field);
        let named = leading(&now, &json!({ "id": id, "name": called }));
        steps.command(&[command(&["field", "show"]), written(&[&named])].concat(), Some(&view));
        let mut notes = vec![];
        if let Some(name) = &self.name {
            answer["name"] = name.as_str().into();
            let old = before["name"].as_str().unwrap_or_default();
            // A name in another letter case leads to it as this one does.
            if caseless(old) != caseless(name) && now.field_if_any(old).ok().flatten().as_ref() == Some(&id) {
                notes.push(format!("{old:?} still leads to it"));
                if let Some((alias, within)) = lending(&now, old, &id, &view)? {
                    let words = [command(&["alias", "remove"]), written(&[&alias])];
                    steps.command(&with_by(words.concat(), &self.by), Some(&within));
                }
            }
            if let Some(beside) = WordBeside::of(name, None) {
                notes.push(beside.note(&names, None)?);
            }
        }
        tell(cli, &names, &id, self.description.as_deref(), notes, &mut answer, steps)
    }

    fn record(&self, cli: &Cli<'_>, names: &Names<'_>, id: &str, by: &str, view: &str) -> Result<Value, Stop> {
        let mut changed = Changed::default();
        if let Some(name) = &self.name {
            can_be_given(name)?;
            let (found, _) = led(names, name)?;
            match found.as_slice() {
                [] => {
                    fits_a_field(name, view, &|name| self.typed(Some(name), self.description.as_deref()))?;
                    let alias = format!("field:{name}");
                    changed.unless.push(
                        json!({ "do": "alias", "alias": alias, "any_case": true, "asked": names.of_whole_store().now()? }),
                    );
                    changed.datums.push(json!({ "key": "alias", "content": alias }));
                    changed
                        .datums
                        .push(json!({ "connects": { "alias": "#alias", "of": id } }));
                }
                [one] if one == id => {}
                _ => {
                    let description = self.description.as_deref();
                    return Err(already_there(names, name, &found, description, &self.by, None)?);
                }
            }
            self.give(cli, names, id, ("dna:name", name), &mut changed)?;
        }
        if let Some(description) = &self.description {
            self.give(cli, names, id, (DESCRIPTION, description), &mut changed)?;
        }
        let Changed {
            mut edits,
            datums,
            unless,
        } = changed;
        if edits.is_empty() {
            let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless, "view": view });
            return names.ask(&capture);
        }
        let mut edit = edits.remove(0);
        edit["do"] = "edit".into();
        edit["by"] = by.into();
        edit["meaning"] = "happened".into();
        edit["view"] = view.into();
        edit["also"] = edits.into();
        edit["datums"] = datums.into();
        edit["unless"] = unless.into();
        names.ask(&edit)
    }
}

/// Whether what stood in the way was found by the capture itself, so that looking again tells what it is.
fn cause_is_of_capture(stop: &Stop) -> bool {
    matches!(stop, Stop::Refused(_))
}

/// The alias by which a name leads to a field, in the letter case that it has, and a view where a command can remove it: the
/// view in use when it leads there.
fn lending(names: &Names<'_>, name: &str, id: &str, view: &str) -> Result<Option<(String, String)>, Stop> {
    let alias = format!("field:{name}");
    let within = |names: &Names<'_>| -> Result<Option<String>, Stop> {
        let mut all = names.aliases_like(&alias)?.into_iter();
        Ok(all.find(|(_, of)| of == id).map(|(alias, _)| alias))
    };
    if let Some(found) = within(names)? {
        return Ok(Some((found, view.into())));
    }
    for other in names.views_having(id)? {
        if let Some(found) = within(&names.within(&other))? {
            return Ok(Some((found, other)));
        }
    }
    Ok(None)
}
