//! Facts: what a thing holds in a field, how that changed, and how to change it.

use super::{
    names::{is_identity, listed, Names},
    run::{content, Cli, Stop, Told, SHOWN},
    shown::{self, Shown},
};
use clap::{Args, Subcommand};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};

#[derive(Subcommand)]
pub enum FactDo {
    /// Say what a thing holds in a field. A field that is new is made
    Add(Add),
    /// Give the fact that holds a new value
    Edit(Edit),
    /// Take back the fact that holds, with nothing in its place
    Withdraw(Withdraw),
    /// List what a field of a thing held, and holds
    History(History),
    /// Drop replaced facts that nothing depends on
    DropReplaced(DropReplaced),
}

#[derive(Args)]
pub struct Add {
    thing: String,
    field: String,
    /// A number, `true`, or `false` is kept as one when written as DNA writes it back.
    /// Anything else, such as `1.10`, is a text. `'"12"'` keeps a number as text
    #[arg(allow_negative_numbers = true)]
    value: String,
    /// Since when: a date, or a point on a timeline
    #[arg(long)]
    starts: Option<String>,
    /// A datum that is why
    #[arg(long, value_name = "DATUM")]
    because: Vec<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
#[command(
    override_usage = "dna fact edit <THING> <FIELD> <VALUE> --by <BY>\n       dna fact edit --fact <FACT> <VALUE> --by <BY>"
)]
pub struct Edit {
    /// The thing, the field, and the value, or with --fact the value alone. A number, `true`, or `false` is kept as one when written as DNA writes it back.
    /// Anything else, such as `1.10`, is a text. `'"12"'` keeps a number as text
    #[arg(required = true, num_args = 1..=3, value_name = "WORD", allow_negative_numbers = true)]
    words: Vec<String>,
    /// The fact to edit
    #[arg(long)]
    fact: Option<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// `happened` or `recorded-wrongly`. Without it, the schema decides
    #[arg(long)]
    meaning: Option<String>,
    /// When it happened: a date, or a point on a timeline
    #[arg(long)]
    starts: Option<String>,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
#[command(
    override_usage = "dna fact withdraw <THING> <FIELD> --by <BY>\n       dna fact withdraw --fact <FACT> --by <BY>"
)]
pub struct Withdraw {
    /// The thing and the field
    #[arg(num_args = 0..=2, value_name = "WORD")]
    words: Vec<String>,
    /// The fact to withdraw
    #[arg(long)]
    fact: Option<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
pub struct History {
    thing: String,
    field: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
pub struct DropReplaced {
    /// Who drops them
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// It has no default, because dropping cannot be undone
    #[arg(long, short)]
    pub view: String,
}

/// The rule by which DNA reads a field now. It is the same for every thing, so it is asked for the field itself, about
/// which little is said, and not for a thing that can have thousands of facts in the field. DNA alone knows which rules of the schema have effect, so it is
/// asked and never worked out here.
fn rule(names: &Names<'_>, field: &str) -> Result<String, Stop> {
    let answer = names.ask(&json!({ "do": "state", "thing": field, "field": field, "asked": names.now()? }))?;
    let rule = answer["state"][0]["rule"].as_str().map(Into::into);
    rule.ok_or_else(|| Stop::refused("trouble", "DNA did not say how it reads the field"))
}

/// What a fact holds: its content, or the datum that it connects as its value.
fn value_of(fact: &Value) -> Value {
    match fact["content"].is_null() {
        true => fact["connects"]["value"][0].clone(),
        false => fact["content"].clone(),
    }
}

/// The facts that hold now, in no scope, for a thing in a field: each with its identity, value, and author.
fn holding(names: &Names<'_>, thing: &str, field: &str) -> Result<Vec<Value>, Stop> {
    let asked = names.now()?;
    let answer = names.ask(&json!({ "do": "state", "thing": thing, "field": field, "asked": asked }))?;
    let state = &answer["state"][0];
    let facts = match state["facts"].as_array() {
        Some(facts) => facts.clone(),
        // A total names none of the facts that make it.
        None => {
            let connects = json!([{ "role": "subject", "to": thing }, { "role": "field", "to": field }]);
            let answer = names.ask(&json!({ "do": "connecting", "connects": connects, "asked": asked }))?;
            answer["answers"][0]["datums"].as_array().cloned().unwrap_or_default()
        }
    };
    Ok(facts
        .iter()
        .map(|fact| json!({ "fact": fact["id"], "value": value_of(fact), "by": fact["recording"]["by"] }))
        .collect())
}

/// The facts that a refusal lists, with a long value cut as everywhere else.
fn listed_facts(cli: &Cli<'_>, mut facts: Vec<Value>) -> Vec<Value> {
    if !cli.out.full && !cli.out.is_json() {
        for fact in &mut facts {
            fact["value"] = shown::cut(fact["value"].clone());
        }
    }
    facts
}

fn shown(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), Into::into)
}

impl Add {
    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        let thing = names.datum(&self.thing)?;
        let because = names.datums(&self.because)?;
        let since = self.starts.as_deref().map(|starts| start(&names, starts)).transpose()?;
        // Another command may make the field between looking and capturing. Then it is used.
        let mut tries = 0;
        loop {
            tries += 1;
            let field = names.field_if_any(&self.field)?;
            if field.is_none() && self.field.trim().is_empty() {
                return Err(Stop::refused("not-named", "a field needs a text"));
            }
            if field.is_none() {
                names.not_an_old_field(&self.field)?;
            }
            let mut datums = vec![];
            let mut unless = vec![];
            match &field {
                None => {
                    let alias = format!("field:{}", self.field);
                    datums.push(json!({ "key": "field", "content": self.field }));
                    datums.push(json!({ "key": "alias", "content": alias }));
                    datums.push(json!({ "connects": { "alias": "#alias", "of": "#field" } }));
                    unless.push(json!({ "do": "alias", "alias": alias, "any_case": true, "asked": names.now()? }));
                }
                Some(field) if rule(&names, field)? == "current" => {
                    unless.push(json!({ "do": "state", "thing": thing, "field": field, "asked": names.now()? }));
                }
                Some(_) => {}
            }
            let mut connects = Map::new();
            connects.insert("subject".into(), thing.clone().into());
            connects.insert("field".into(), field.clone().unwrap_or_else(|| "#field".into()).into());
            if !because.is_empty() {
                connects.insert("because".into(), because.clone().into());
            }
            if let Some((date, point)) = &since {
                if let Some(date) = date {
                    datums.push(json!({ "key": "since", "content": date }));
                }
                connects.insert("starts at".into(), point.clone().into());
            }
            datums.push(json!({ "key": "fact", "content": content(&self.value), "connects": connects }));
            // A text that is an alias of a datum that is no field makes a field all the same.
            let other = match &field {
                None => match names.alias(&self.field)? {
                    exact if exact.is_empty() => names.alias_in_any_case(&self.field)?,
                    exact => exact,
                },
                Some(_) => vec![],
            };
            let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless });
            let mut answer = match names.ask(&capture) {
                Ok(answer) => answer,
                Err(Stop::Refused(refused)) if refused["cause"] == "already-there" => match &field {
                    None if tries < 3 => continue,
                    Some(field) => return Err(self.there_already(cli, &names, &thing, field)?),
                    None => return Err(refused.into()),
                },
                Err(stop) => return Err(stop),
            };
            let mut steps = cli.out.steps();
            steps.offer(&["fact", "history", &names.said(&thing), &self.field], Some(&view));
            let fact = answer["keys"]["fact"].clone();
            let mut lead = vec![("fact", fact)];
            if field.is_none() {
                lead.push(("field", answer["keys"]["field"].clone()));
            }
            // The field that was used, when the text differs from it by case.
            if let Some(used) = field.as_deref().filter(|used| names.was_folded(used)) {
                lead.push(("field", cli.labels(&names, &[used.to_owned()])?.into()));
                answer["field"] = used.into();
            }
            if !other.is_empty() {
                let note = format!(
                    "a new field was made. {:?} is also an alias of {}, which is no field",
                    self.field,
                    cli.labels(&names, &other)?
                );
                lead.push(("note", note.clone().into()));
                answer["note"] = note.into();
            }
            cli.captured(&answer, &lead, steps);
            return Ok(());
        }
    }

    fn there_already(&self, cli: &Cli<'_>, names: &Names<'_>, thing: &str, field: &str) -> Result<Stop, Stop> {
        let facts = listed_facts(cli, holding(names, thing, field)?);
        let values: Vec<_> = facts.iter().map(|fact| shown(&fact["value"])).collect();
        let message = format!(
            "{:?} holds {} in {:?} already. Use `dna fact edit` to change it",
            self.thing,
            values.join(" and "),
            self.field
        );
        let found: Vec<_> = facts.iter().map(|fact| fact["fact"].clone()).collect();
        let refused = json!({ "cause": "already-there", "message": message, "found": found, "facts": facts });
        let typed = [&self.thing, &self.field, &self.value].map(Clone::clone);
        let next = match facts.as_slice() {
            [_] => Told::Edit(typed, self.by.clone(), names.view()?.into()),
            several => Told::EditFact(
                several
                    .iter()
                    .filter_map(|one| one["fact"].as_str().map(Into::into))
                    .collect(),
                self.value.clone(),
                self.by.clone(),
                names.view()?.into(),
            ),
        };
        Ok(Stop::offered(refused, next))
    }
}

/// The start of a new fact: the text of a date for which a datum is made, or the identity of a point that is there.
fn start(names: &Names<'_>, starts: &str) -> Result<(Option<String>, String), Stop> {
    // DNA knows what a date and a point are. It refuses the question when this is neither.
    let mut asked = names.now()?;
    asked["at"] = starts.into();
    names.ask(&json!({ "do": "alias", "alias": "", "asked": asked }))?;
    Ok(match is_identity(starts) || names.word(starts)?.is_some() {
        true => (None, starts.into()),
        false => (Some(starts.into()), "#since".into()),
    })
}

impl Edit {
    fn understood(&self) -> Result<(), Stop> {
        let wanted = if self.fact.is_some() { 1 } else { 3 };
        if self.words.len() != wanted {
            let why = "fact edit takes <thing> <field> <value>, or --fact <fact> <value>";
            return Err(Stop::NotUnderstood(why.into()));
        }
        Ok(())
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let by = names.person(&self.by)?;
        // The field that was used, when the text differs from it by case.
        let mut folded = None;
        let (fact, value) = match &self.fact {
            Some(fact) => (names.datum(fact)?, &self.words[0]),
            None => {
                let [thing, field, value] = [&self.words[0], &self.words[1], &self.words[2]];
                let held = names.datum(thing)?;
                let next = Told::Add(
                    [thing.clone(), field.clone(), value.clone()],
                    self.by.clone(),
                    names.view()?.into(),
                );
                let none = |next| {
                    let message = format!("no fact holds now in {field:?} for {thing:?}");
                    Stop::offered(json!({ "cause": "no-fact", "message": message }), next)
                };
                let Some(field_held) = names.field_if_any(field)? else {
                    return Err(none(next));
                };
                folded = names.was_folded(&field_held).then(|| field_held.clone());
                let facts = holding(&names, &held, &field_held)?;
                match facts.as_slice() {
                    [] => return Err(none(next)),
                    [one] => (one["fact"].as_str().unwrap_or_default().to_owned(), value),
                    _ => {
                        let found: Vec<String> = facts
                            .iter()
                            .filter_map(|one| one["fact"].as_str().map(Into::into))
                            .collect();
                        let message = format!(
                            "{} facts hold in {field:?} for {thing:?}. Name one with --fact",
                            facts.len()
                        );
                        let refused =
                            json!({ "cause": "several-facts", "message": message, "facts": listed_facts(cli, facts) });
                        let next = Told::EditFact(found, value.clone(), self.by.clone(), names.view()?.into());
                        return Err(Stop::offered(refused, next));
                    }
                }
            }
        };
        let request = json!({
            "do": "edit", "fact": fact, "content": content(value), "by": by,
            "meaning": self.meaning, "starts": self.starts, "view": names.view_if_any(),
        });
        let mut answer = names.ask(&request)?;
        let mut steps = cli.out.steps();
        if let Some(used) = folded {
            answer["field"] = match cli.out.is_json() {
                true => used.into(),
                false => cli.labels(&names, &[used])?.into(),
            };
        }
        match self.field_edited(&names, &fact)? {
            Some(([thing, field], view)) => steps.offer(&["fact", "history", &thing, &field], Some(&view)),
            None => steps.offer(&["datum", "get", answer["fact"].as_str().unwrap_or_default()], None),
        }
        cli.told(&answer, steps);
        Ok(())
    }

    /// The thing and field that were edited, as they are named to ask their history, and the view to ask it in.
    fn field_edited(&self, names: &Names<'_>, fact: &str) -> Result<Option<([String; 2], String)>, Stop> {
        // DNA edits in a view only, so there is one by now.
        let view = names.view()?;
        let got = names.ask(&json!({ "do": "get", "ids": [fact], "view": view }))?;
        let connects = &got["datums"][0]["connects"];
        // Of several things, the one that the command named.
        let things = connects["subject"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str);
        let thing = things
            .clone()
            .find(|id| self.fact.is_none() && names.typed(id) == self.words[0])
            .or_else(|| things.clone().next());
        // A field is typed by its text, which a change of a name leaves as it is.
        let field = match self.fact {
            None => Some(self.words[1].clone()),
            Some(_) => connects["field"][0].as_str().map(|id| names.typed(id)),
        };
        // The edit can change the name that the thing was typed by.
        Ok(thing
            .map(|thing| names.said(thing))
            .zip(field)
            .map(|(thing, field)| ([thing, field], view.into())))
    }
}

/// The other things and fields that a fact is about, beside this thing and one field.
fn also_about(names: &Names<'_>, fact: &str, thing: &str) -> Result<Vec<String>, Stop> {
    let got = names.ask(&json!({ "do": "get", "ids": [fact] }))?;
    let all_of = |role: &str| {
        let all = got["datums"][0]["connects"][role].as_array().into_iter().flatten();
        all.filter_map(Value::as_str).map(String::from).collect::<Vec<_>>()
    };
    let (mut things, mut fields) = (all_of("subject"), all_of("field"));
    match things.len() {
        1 => things.clear(),
        _ => things.retain(|one| one != thing),
    }
    if fields.len() == 1 {
        fields.clear();
    }
    things.append(&mut fields);
    Ok(things)
}

impl Withdraw {
    fn understood(&self) -> Result<(), Stop> {
        let wanted = if self.fact.is_some() { 0 } else { 2 };
        if self.words.len() != wanted {
            let why = "fact withdraw takes <thing> <field>, or --fact <fact>";
            return Err(Stop::NotUnderstood(why.into()));
        }
        Ok(())
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let by = names.person(&self.by)?;
        let mut steps = cli.out.steps();
        // The thing and the field whose history is offered, and the view to ask it in.
        let mut history = None;
        let mut folded = None;
        let fact = match &self.fact {
            Some(fact) => {
                let fact = names.datum(fact)?;
                let got = names.ask(&json!({ "do": "get", "ids": [fact] }))?;
                let connects = &got["datums"][0]["connects"];
                if connects["subject"].is_null() || connects["field"].is_null() {
                    return Err(Stop::refused("not-a-fact", format!("{fact} is not a fact")));
                }
                fact
            }
            None => {
                let [thing, field] = [&self.words[0], &self.words[1]];
                let view = names.view()?.to_owned();
                let held = names.datum(thing)?;
                let field_held = names.field(field)?;
                folded = names.was_folded(&field_held).then(|| field_held.clone());
                let facts = holding(&names, &held, &field_held)?;
                match facts.as_slice() {
                    [] => {
                        let message = format!("no fact holds now in {field:?} for {thing:?}");
                        let refused = json!({ "cause": "no-fact", "message": message });
                        let next = Told::History([thing.clone(), field.clone()], view);
                        return Err(Stop::offered(refused, next));
                    }
                    [one] => {
                        let fact = one["fact"].as_str().unwrap_or_default().to_owned();
                        // Withdrawing it would take it from them too, which the command did not name.
                        let others = also_about(&names, &fact, &held)?;
                        if !others.is_empty() {
                            let message = format!(
                                "the fact in {field:?} about {thing:?} is about {} too, and would be withdrawn for all. \
                                 To do that, name it with --fact",
                                listed(&others)
                            );
                            let refused = json!({ "cause": "shared-fact", "message": message });
                            let next = Told::WithdrawFact(vec![fact], self.by.clone(), view);
                            return Err(Stop::offered(refused, next));
                        }
                        history = Some((held.clone(), field.clone(), view));
                        fact
                    }
                    _ => {
                        let found = facts
                            .iter()
                            .filter_map(|one| one["fact"].as_str().map(Into::into))
                            .collect();
                        let message = format!(
                            "{} facts hold in {field:?} for {thing:?}. Name one with --fact",
                            facts.len()
                        );
                        let refused =
                            json!({ "cause": "several-facts", "message": message, "facts": listed_facts(cli, facts) });
                        let next = Told::WithdrawFact(found, self.by.clone(), view);
                        return Err(Stop::offered(refused, next));
                    }
                }
            }
        };
        let capture = json!({
            "do": "capture", "by": by, "datums": [{ "connects": { "withdraws": fact } }],
        });
        let mut answer = names.ask(&capture)?;
        if let Some((thing, field, view)) = history {
            // The fact that was withdrawn can be the name that the thing was typed by.
            steps.offer(&["fact", "history", &names.said(&thing), &field], Some(&view));
        }
        if self.fact.is_some() {
            let id = answer["ids"][0].as_str().unwrap_or_default();
            steps.offer(&["datum", "get", id], None);
        }
        let mut lead = vec![("withdrawn", json!([fact]))];
        if let Some(used) = folded {
            lead.push(("field", cli.labels(&names, std::slice::from_ref(&used))?.into()));
            answer["field"] = used.into();
        }
        cli.captured(&answer, &lead, steps);
        Ok(())
    }
}

impl DropReplaced {
    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(Some(&self.view));
        let by = names.person(&self.by)?;
        cli.answer(json!({ "do": "drop", "by": by, "view": self.view }), &names, false)
    }
}

impl FactDo {
    pub fn understood(&self) -> Result<(), Stop> {
        match self {
            FactDo::Edit(edit) => edit.understood(),
            FactDo::Withdraw(withdraw) => withdraw.understood(),
            _ => Ok(()),
        }
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            FactDo::Add(add) => add.run(cli),
            FactDo::Edit(edit) => edit.run(cli),
            FactDo::Withdraw(withdraw) => withdraw.run(cli),
            FactDo::History(history) => history.run(cli),
            FactDo::DropReplaced(drop) => drop.run(cli),
        }
    }
}

/// A fact as the history of its field has it.
#[derive(Default)]
struct Past {
    fact: Value,
    by: Value,
    corrected_by: Vec<String>,
    in_doubt: bool,
    /// It no longer holds, though nothing corrected it.
    ended: bool,
}

fn first<'v>(fact: &'v Value, role: &str) -> Option<&'v str> {
    fact["connects"][role][0].as_str()
}

/// Identities of one store are in the order they were recorded in.
fn number(id: &str) -> u64 {
    id.rsplit('/')
        .next()
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

struct Gathered<'n, 'a> {
    names: &'n Names<'a>,
    facts: BTreeMap<u64, (String, Past)>,
    dates: BTreeMap<String, Option<String>>,
}

impl Gathered<'_, '_> {
    /// What a fact says in a role, or what the one that it replaced says (K18).
    fn taken(&self, id: &str, role: &str) -> Option<String> {
        let mut at = id.to_owned();
        while let Some((_, past)) = self.facts.get(&number(&at)) {
            if let Some(to) = first(&past.fact, role) {
                return Some(to.into());
            }
            at = first(&past.fact, "replaces")?.into();
        }
        None
    }

    fn date(&mut self, point: &str) -> Result<Option<String>, Stop> {
        if let Some(date) = self.dates.get(point) {
            return Ok(date.clone());
        }
        let got = self.names.ask(&json!({ "do": "get", "ids": [point] }))?;
        let date = got["datums"][0]["content"].as_str().map(str::to_owned);
        self.dates.insert(point.into(), date.clone());
        Ok(date)
    }

    fn since(&mut self, id: &str) -> Result<Option<String>, Stop> {
        match self.taken(id, "starts at") {
            Some(point) => self.date(&point),
            None => Ok(None),
        }
    }

    /// Whether it has started. A fact that starts later, or not on the timeline of dates, never held yet.
    fn started(&mut self, id: &str) -> Result<bool, Stop> {
        let Some(point) = self.taken(id, "starts at") else {
            return Ok(true);
        };
        let Some(date) = self.date(&point)? else {
            return Ok(false);
        };
        // DNA refuses to say what was recorded by a time that has not come.
        let question =
            json!({ "do": "alias", "alias": "", "asked": { "view": self.names.view()?, "recorded_by": date } });
        match self.names.ask(&question) {
            Ok(_) => Ok(true),
            Err(Stop::Refused(refused)) if refused["cause"] == "later-than-now" => Ok(false),
            Err(Stop::Refused(refused)) if refused["cause"] == "not-an-identity" => Ok(false),
            // A time before the view was set up has passed all the same.
            Err(Stop::Refused(refused)) if refused["cause"] == "not-a-view-yet" => Ok(true),
            Err(stop) => Err(stop),
        }
    }
}

/// The datums merged with a thing, itself included.
fn merged(names: &Names<'_>, thing: &str) -> Result<Vec<String>, Stop> {
    let mut all = vec![thing.to_owned()];
    let mut at = 0;
    while at < all.len() {
        for (role, other) in [("duplicate", "of"), ("of", "duplicate")] {
            let question = json!({
                "do": "connecting", "connects": [{ "role": role, "to": all[at] }], "asked": names.now()?,
            });
            let answer = names.ask(&question)?;
            for merge in answer["answers"][0]["datums"].as_array().into_iter().flatten() {
                if merge["connects"]["duplicate"].is_null() {
                    continue;
                }
                let joined = merge["connects"][other].as_array().into_iter().flatten();
                for one in joined.filter_map(Value::as_str) {
                    if !all.iter().any(|known| known == one) {
                        all.push(one.into());
                    }
                }
            }
        }
        at += 1;
    }
    Ok(all)
}

/// The point from which every change is at or after the capture of the oldest of these datums: a fact about one of
/// them cannot be older.
fn point_before(names: &Names<'_>, things: &[String]) -> Result<Value, Stop> {
    let beginning = Value::from("beginning");
    let Some(oldest) = things.iter().min_by_key(|thing| number(thing)) else {
        return Ok(beginning);
    };
    if !things.iter().all(|thing| is_identity(thing)) {
        return Ok(beginning);
    }
    let got = names.ask(&json!({ "do": "get", "ids": [oldest] }))?;
    let recording = &got["datums"][0]["recording"]["id"];
    let before = names.ask(&json!({ "do": "recent", "before": recording, "most": 1, "within": 0 }))?;
    let point = &before["changes"][0]["point"];
    Ok(match point.is_null() {
        true => beginning,
        false => point.clone(),
    })
}

impl History {
    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let thing = names.datum(&self.thing)?;
        let field = names.field(&self.field)?;
        let included: HashSet<String> = names.included()?.into_iter().collect();
        let things = merged(&names, &thing)?;
        let mut gathered = Gathered {
            names: &names,
            facts: BTreeMap::new(),
            dates: BTreeMap::new(),
        };
        let mut dropped = false;
        // What holds, and what was corrected, as DNA judges it.
        for thing in &things {
            let connects = json!([{ "role": "subject", "to": thing }, { "role": "field", "to": field }]);
            let answer = names.ask(&json!({
                "do": "connecting", "connects": connects, "corrected_too": true, "asked": names.now()?,
            }))?;
            let found = &answer["answers"][0];
            dropped |= found["history_dropped"] == true;
            for one in found["datums"].as_array().into_iter().flatten() {
                let id = one["id"].as_str().unwrap_or_default().to_owned();
                let past = Past {
                    fact: one.clone(),
                    by: one["recording"]["by"].clone(),
                    corrected_by: one["corrected_by"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|by| by.as_str().map(Into::into))
                        .collect(),
                    in_doubt: false,
                    ended: false,
                };
                gathered.facts.insert(number(&id), (id, past));
            }
            let state = names.ask(&json!({ "do": "state", "thing": thing, "field": field, "asked": names.now()? }))?;
            let state = &state["state"][0];
            dropped |= state["history_dropped"] == true;
            for fact in state["facts"].as_array().into_iter().flatten() {
                if fact["in_doubt"] == true {
                    if let Some((_, past)) = gathered.facts.get_mut(&number(fact["id"].as_str().unwrap_or_default())) {
                        past.in_doubt = true;
                    }
                }
            }
        }
        // What ended without being corrected is named by no question, so what changed since the thing is read through.
        let mut after = point_before(&names, &things)?;
        loop {
            let answer = names.ask(&json!({ "do": "changes", "after": after }))?;
            let changes = answer["changes"].as_array().cloned().unwrap_or_default();
            if changes.is_empty() {
                break;
            }
            for change in changes.iter().filter(|change| change["kind"] == "captured") {
                let by = &change["recording"]["by"];
                if !by.as_str().is_some_and(|by| included.contains(by)) {
                    continue;
                }
                for datum in change["datums"].as_array().into_iter().flatten() {
                    let is_of = |role: &str, to: &str| {
                        datum["connects"][role]
                            .as_array()
                            .is_some_and(|all| all.iter().any(|one| one == to))
                    };
                    if !is_of("field", &field) || !things.iter().any(|thing| is_of("subject", thing)) {
                        continue;
                    }
                    let id = datum["id"].as_str().unwrap_or_default().to_owned();
                    let mut fact = datum.clone();
                    fact["recording"] = change["recording"].clone();
                    gathered.facts.entry(number(&id)).or_insert((
                        id,
                        Past {
                            fact,
                            by: by.clone(),
                            ended: true,
                            ..Past::default()
                        },
                    ));
                }
            }
            after = answer["point"].clone();
        }
        let ids: Vec<String> = gathered.facts.values().map(|(id, _)| id.clone()).collect();
        let mut listed = vec![];
        for id in ids {
            // A fact in a scope is not of this history.
            if gathered.taken(&id, "claimed in").is_none() && gathered.started(&id)? {
                listed.push(id);
            }
        }
        let ordered = order(&mut gathered, &listed, rule(&names, &field)? == "current")?;
        let mut rows = vec![];
        for id in ordered {
            let since = gathered.since(&id)?;
            let (_, past) = &gathered.facts[&number(&id)];
            let how = if first(&past.fact, "replaces").is_some() {
                "a mistake"
            } else if first(&past.fact, "follows").is_some() {
                "the world changed"
            } else {
                ""
            };
            let mut withdrawn_by = Value::Null;
            if !past.corrected_by.is_empty() {
                let got = names.ask(&json!({ "do": "get", "ids": past.corrected_by }))?;
                let all = got["datums"].as_array().into_iter().flatten();
                withdrawn_by = all
                    .filter(|one| !one["connects"]["withdraws"].is_null())
                    .map(|one| one["recording"]["by"].clone())
                    .next_back()
                    .unwrap_or_default();
            }
            let mut marks = shown::marks(&past.fact);
            marks.retain(|mark| mark != "corrected");
            if past.in_doubt {
                marks.push("in-doubt".into());
            }
            rows.push(json!({
                "fact": id, "value": value_of(&past.fact), "since": since, "by": past.by, "how": how,
                "withdrawn": !withdrawn_by.is_null(), "withdrawn_by": withdrawn_by, "marks": marks,
            }));
        }
        let people = cli.people_of(&names, rows.iter().flat_map(|row| [&row["by"], &row["withdrawn_by"]]))?;
        if cli.out.is_json() {
            cli.out
                .json(&json!({ "facts": rows, "history_dropped": dropped, "names": people["names"] }));
            return Ok(());
        }
        let shown = if cli.out.full {
            rows.len()
        } else {
            rows.len().min(SHOWN)
        };
        let items: Vec<Map<String, Value>> = rows[..shown]
            .iter()
            .map(|row| {
                let mut item = row.as_object().cloned().unwrap_or_default();
                if cli.out.full {
                    return item;
                }
                item = Map::new();
                item.insert("value".into(), shown::cut(row["value"].clone()));
                item.insert("since".into(), row["since"].clone());
                item.insert("by".into(), shown::who(&people, &row["by"]));
                item.insert("how".into(), row["how"].clone());
                let withdrawn = match row["withdrawn_by"].is_null() {
                    true => Value::Null,
                    false => shown::who(&people, &row["withdrawn_by"]),
                };
                item.insert("withdrawn_by".into(), withdrawn);
                item.insert("fact".into(), row["fact"].clone());
                let marks = row["marks"].as_array().into_iter().flatten().map(shown_text);
                item.insert("marks".into(), marks.collect::<Vec<_>>().join("; ").into());
                item
            })
            .collect();
        let mut listing = Shown::new(cli.out.steps());
        listing.list(
            "facts",
            shown::filled(items, &["since", "how", "withdrawn_by", "marks"]),
            &format!("0 facts of {:?} about {:?}", self.field, self.thing),
        );
        if dropped {
            listing.put("history_dropped", true);
        }
        if rows.len() > shown {
            listing.put("more", true);
            listing.steps.again_full();
        }
        listing
            .steps
            .offer(&["datum", "show", &self.thing, "--field", &self.field], Some(&view));
        cli.out.shown(listing);
        Ok(())
    }
}

fn shown_text(value: &Value) -> String {
    shown(value)
}

/// The next one listed is the one recorded last among those that no fact still to be listed followed, replaced, or
/// ended. When there is none such, it is the one recorded last.
fn order(gathered: &mut Gathered<'_, '_>, listed: &[String], is_current: bool) -> Result<Vec<String>, Stop> {
    let mut starts = BTreeMap::new();
    let mut sources = BTreeMap::new();
    for id in listed {
        starts.insert(id.clone(), gathered.since(id)?);
        let (_, past) = &gathered.facts[&number(id)];
        let from = past.fact["recording"]["from"].as_str().map(str::to_owned);
        sources.insert(id.clone(), from.map_or_else(|| past.by.clone(), Value::from));
    }
    // Whether the first one followed, replaced, or ended the second.
    let is_over = |later: &str, earlier: &str| {
        let (_, one) = &gathered.facts[&number(later)];
        let names = |role: &str| first(&one.fact, role) == Some(earlier);
        let (_, other) = &gathered.facts[&number(earlier)];
        names("follows")
            || names("replaces")
            || (is_current && other.ended && sources[later] == sources[earlier] && starts[later] > starts[earlier])
    };
    let mut left: Vec<String> = listed.to_vec();
    let mut ordered = vec![];
    while !left.is_empty() {
        let free = |id: &&String| !left.iter().any(|other| other != *id && is_over(other, id));
        let next = left
            .iter()
            .filter(free)
            .max_by_key(|id| number(id))
            .or_else(|| left.iter().max_by_key(|id| number(id)))
            .cloned()
            .unwrap_or_default();
        left.retain(|id| *id != next);
        ordered.push(next);
    }
    Ok(ordered)
}
