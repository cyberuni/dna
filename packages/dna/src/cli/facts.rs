//! Facts: what a thing holds in a field, how that changed, and how to change it.

use super::{
    names::{is_identity, listed, Names},
    run::{content, Cli, Stop, Told, SHOWN},
    shown::{self, Shown},
    steps::{Word, DATUM, FIELD, VALUE},
};
use crate::service::caseless;
use clap::{Args, Subcommand};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashSet};

#[derive(Subcommand)]
pub enum FactDo {
    /// Say one more value of a field. What the field holds already stays. A field that is new is made
    Add(Add),
    /// The world changed: give the one value that holds a new value from now on
    ///
    /// A change that was a mistake is taken back with `fact correct` to the earlier value
    #[command(
        override_usage = "dna fact change <DATUM> <FIELD=VALUE>... --by <BY>\n       dna fact change <FACT> <VALUE> --by <BY>"
    )]
    Change(Change),
    /// A value was recorded wrongly: put the right one in its place
    #[command(
        override_usage = "dna fact correct <DATUM> <FIELD=VALUE>... --by <BY>\n       dna fact correct <FACT> <VALUE> --by <BY>"
    )]
    Correct(Change),
    /// No longer holds, and nothing takes its place. The old fact stays in the history; `datum erase` deletes for good
    ///
    /// What gave way to it, by `fact change` or `fact correct`, does not come back. To take a mistaken change back,
    /// say the earlier value again: `fact correct` when the change never happened, or `fact change` when the world has
    /// changed back
    #[command(override_usage = "dna fact remove <DATUM> <FIELD> --by <BY>\n       dna fact remove <FACT> --by <BY>")]
    Remove(Remove),
    /// List what a field of a thing held, and holds
    History(History),
    /// The name that `change` and `correct` had in 0.1.0
    #[command(hide = true)]
    Edit(Old),
    /// The name that `remove` had in 0.1.0
    #[command(hide = true)]
    Withdraw(Old),
    /// Now a command of `store`
    #[command(hide = true)]
    DropReplaced(Old),
}

#[derive(Args)]
pub struct Add {
    /// What the facts are about: an identity, an alias, or a name
    #[arg(value_name = "DATUM")]
    thing: String,
    /// One or more `field=value`. The first `=` parts the two. A value with spaces needs quotes, as in
    /// note='likes green tea', and `=` needs none. A number, `true`, or `false` is kept as one when written as DNA
    /// writes it back. Anything else, such as `1.10`, is a text. `count='"12"'` keeps a number as text
    #[arg(value_name = "FIELD=VALUE", allow_negative_numbers = true)]
    pairs: Vec<String>,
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
pub struct Change {
    /// What the facts are about, followed by `field=value`; or one fact, by its identity or alias, followed by its new
    /// value. A value with spaces needs quotes, as in note='likes green tea'. A value of one fact that holds `=` is
    /// written '=a=b'. A number, `true`, or `false` is kept as one when written as DNA writes it back, and `'"12"'`
    /// keeps a number as text
    #[arg(value_name = "WORD", allow_negative_numbers = true)]
    words: Vec<String>,
    /// When it happened, or since when the right value holds: a date, or a point on a timeline
    #[arg(long)]
    starts: Option<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
    #[arg(long, hide = true)]
    fact: Option<String>,
    #[arg(long, hide = true)]
    meaning: Option<String>,
}

#[derive(Args)]
pub struct Remove {
    /// The thing and the field, or one fact by its identity or alias
    #[arg(value_name = "WORD")]
    words: Vec<String>,
    /// Who says it
    #[arg(long, env = "DNA_BY")]
    by: String,
    /// The view in use, by name or identity
    #[arg(long, env = "DNA_VIEW")]
    pub view: Option<String>,
    #[arg(long, hide = true)]
    fact: Option<String>,
}

/// All that a command of 0.1.0 could be given, so that the command of today is told with it.
#[derive(Args)]
pub struct Old {
    #[arg(allow_negative_numbers = true)]
    words: Vec<String>,
    #[arg(long)]
    fact: Option<String>,
    #[arg(long)]
    meaning: Option<String>,
    #[arg(long)]
    starts: Option<String>,
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long, short = 'i', alias = "instance", env = "DNA_VIEW")]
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
    Ok(held_in(names, thing, field, &Value::Null)?.0)
}

/// The same in one scope, or in none for `null`, with whether the field is read as a total there, and the facts that
/// have no place on the timeline of the scope.
fn held_in(names: &Names<'_>, thing: &str, field: &str, scope: &Value) -> Result<(Vec<Value>, bool, Value), Stop> {
    let mut asked = names.now()?;
    if !scope.is_null() {
        asked["scopes"] = json!([scope]);
    }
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
    let facts = facts
        .iter()
        .map(|fact| json!({ "fact": fact["id"], "value": value_of(fact), "by": fact["recording"]["by"] }))
        .collect();
    Ok((facts, !state["total"].is_null(), state["unplaced"].clone()))
}

/// Facts with who said each, as a table shows them. JSON keeps the identities.
fn said_by(cli: &Cli<'_>, names: &Names<'_>, mut facts: Vec<Value>) -> Result<Vec<Value>, Stop> {
    if !cli.out.is_json() {
        let people = cli.people_of(names, facts.iter().map(|fact| &fact["by"]))?;
        for fact in &mut facts {
            fact["by"] = shown::who(&people, &fact["by"]);
            if !cli.out.full {
                fact["value"] = shown::cut(fact["value"].clone());
            }
        }
    }
    Ok(facts)
}

fn shown(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), Into::into)
}

/// A value of one fact as it is typed: one that holds `=` follows a `=`, so that it is not read as a field.
fn as_value(value: &str) -> String {
    match value.contains('=') {
        true => format!("={value}"),
        false => value.to_owned(),
    }
}

/// A word that is a field and its value.
fn pair(word: &str) -> Option<(&str, &str)> {
    word.split_once('=').filter(|(field, _)| !field.is_empty())
}

/// What was likely meant by words of which some are no `field=value`, such as when quotes were forgotten: such a word
/// belongs to the value before it, and at the start the first one names the field.
fn meant(words: &[String]) -> Vec<Word> {
    let mut all: Vec<(Option<&str>, Option<String>)> = vec![];
    for word in words {
        if let Some((field, value)) = pair(word) {
            all.push((Some(field), Some(value.to_owned())));
            continue;
        }
        match all.last_mut() {
            Some((_, value @ None)) => *value = Some(word.strip_prefix('=').unwrap_or(word).to_owned()),
            Some((_, Some(value))) if value.is_empty() => *value = word.clone(),
            Some((_, Some(value))) => {
                value.push(' ');
                value.push_str(word);
            }
            None => all.push((Some(word), None)),
        }
    }
    all.into_iter()
        .map(|(field, value)| {
            let field = field.unwrap_or_default();
            match value {
                Some(value) => format!("{field}={value}").into(),
                // One word alone is taken as the value.
                None => format!("{}={field}", FIELD).into(),
            }
        })
        .collect()
}

/// A command as words, to offer it.
fn command(words: &[&str]) -> Vec<Word> {
    words.iter().map(|word| word.to_string().into()).collect()
}

fn with_by(mut words: Vec<Word>, by: &str) -> Vec<Word> {
    words.extend(command(&["--by", by]));
    words
}

/// Refuses a `field=value` of which a longer part before a later `=` is a field too, because it cannot be told which of
/// the two was meant.
fn one_field(names: &Names<'_>, word: &str) -> Result<(), Stop> {
    for (at, _) in word.match_indices('=').skip(1) {
        let longer = &word[..at];
        if let Some(id) = names.field_if_any(longer)? {
            let message = format!(
                "{longer:?} is a field, so {word:?} can be read two ways. Name the field by its identity, {id}, \
                 or by an alias without `=`"
            );
            return Err(Stop::refused("two-fields", message));
        }
    }
    Ok(())
}

impl Add {
    fn typed(&self, thing: &str, pairs: Vec<Word>) -> Vec<Word> {
        let mut words = command(&["fact", "add", thing]);
        words.extend(pairs);
        if let Some(starts) = &self.starts {
            words.extend(command(&["--starts", starts]));
        }
        for because in &self.because {
            words.extend(command(&["--because", because]));
        }
        with_by(words, &self.by)
    }

    /// Refuses a command that names nothing for the facts to be about.
    fn about_nothing(&self, is_there: bool) -> Stop {
        let thing = self.thing.as_str();
        let mut alone = command(&["datum", "add", thing]);
        alone = with_by(alone, &self.by);
        let mut offered = vec![alone];
        let message = match pair(thing) {
            Some(_) => {
                let mut pairs = command(&[thing]);
                pairs.extend(command(&self.pairs.iter().map(String::as_str).collect::<Vec<_>>()));
                let mut words = command(&["fact", "add"]);
                words.push(DATUM.into());
                words.extend(pairs);
                offered.push(with_by(words, &self.by));
                "fact add takes what the facts are about, and then field=value"
            }
            None => {
                // A step is offered only when it can be done.
                if is_there {
                    offered.push(self.typed(thing, vec![format!("{FIELD}={VALUE}").into()]));
                }
                "fact add takes what the facts are about, and then field=value. `datum add` keeps a text that stands \
                 alone"
            }
        };
        let refused = json!({ "cause": "not-understood", "message": message });
        Stop::misread(refused, Told::Commands(offered, self.view.clone()))
    }

    fn understood(&self) -> Result<(), Stop> {
        if self.pairs.iter().any(|word| !word.contains('=')) {
            let message = "each word after what the facts are about is field=value. A value with spaces needs quotes";
            let refused = json!({ "cause": "not-understood", "message": message });
            let offered = self.typed(&self.thing, meant(&self.pairs));
            return Err(Stop::misread(refused, Told::Commands(vec![offered], self.view.clone())));
        }
        if self
            .pairs
            .iter()
            .any(|word| pair(word).is_none_or(|(field, _)| field.trim().is_empty()))
        {
            return Err(Stop::refused("not-named", "a field needs a text"));
        }
        Ok(())
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        if self.pairs.is_empty() {
            return Err(self.about_nothing(names.datum(&self.thing).is_ok()));
        }
        let thing = match names.datum(&self.thing) {
            Ok(thing) => thing,
            // A `field=value` in the place of what the facts are about.
            Err(_) if pair(&self.thing).is_some() && names.having(&self.thing, true)?.is_empty() => {
                return Err(self.about_nothing(false))
            }
            Err(stop) => return Err(stop),
        };
        let because = names.datums(&self.because)?;
        let since = self.starts.as_deref().map(|starts| start(&names, starts)).transpose()?;
        for word in &self.pairs {
            one_field(&names, word)?;
        }
        // Another command may make a field between looking and capturing. Then it is used.
        let mut tries = 0;
        loop {
            tries += 1;
            let mut datums = vec![];
            let mut unless = vec![];
            if let Some((Some(date), _)) = &since {
                datums.push(json!({ "key": "since", "content": date }));
            }
            // Each field of the command: how it was typed, and the identity or the key of the new one.
            let mut fields: Vec<(&str, String)> = vec![];
            let mut new: Vec<(String, &str, String)> = vec![];
            let mut facts = vec![];
            for (at, word) in self.pairs.iter().enumerate() {
                let (text, value) = pair(word).unwrap_or_default();
                let held = names.field_if_any(text)?;
                let field = match held {
                    Some(id) => id,
                    None => match new.iter().find(|(folded, ..)| *folded == caseless(text)) {
                        Some((_, _, key)) => format!("#{key}"),
                        None => {
                            names.not_an_old_field(text)?;
                            let key = match new.len() {
                                0 => "field".to_owned(),
                                many => format!("field{}", many + 1),
                            };
                            let alias = format!("field:{text}");
                            datums.push(json!({ "key": key, "content": text }));
                            datums.push(json!({ "key": format!("alias of {key}"), "content": alias }));
                            let connects = json!({ "alias": format!("#alias of {key}"), "of": format!("#{key}") });
                            datums.push(json!({ "connects": connects }));
                            unless.push(
                                json!({ "do": "alias", "alias": alias, "any_case": true, "asked": names.now()? }),
                            );
                            new.push((caseless(text).into_owned(), text, key.clone()));
                            format!("#{key}")
                        }
                    },
                };
                let mut connects = Map::new();
                connects.insert("subject".into(), thing.clone().into());
                connects.insert("field".into(), field.clone().into());
                // It is one more value, so it ends none that is there.
                connects.insert("added beside".into(), field.clone().into());
                if !because.is_empty() {
                    connects.insert("because".into(), because.clone().into());
                }
                if let Some((date, point)) = &since {
                    let point = if date.is_some() { "#since" } else { point };
                    connects.insert("starts at".into(), point.into());
                }
                let key = match at {
                    0 => "fact".to_owned(),
                    at => format!("fact{}", at + 1),
                };
                datums.push(json!({ "key": key, "content": content(value), "connects": connects }));
                facts.push(key);
                if !fields.iter().any(|(_, known)| *known == field) {
                    fields.push((text, field));
                }
            }
            // A text that is an alias of a datum that is no field makes a field all the same.
            let mut notes = vec![];
            for (_, text, _) in &new {
                let other = match names.alias(text)? {
                    exact if exact.is_empty() => names.alias_in_any_case(text)?,
                    exact => exact,
                };
                if !other.is_empty() {
                    notes.push(format!(
                        "a new field was made. {text:?} is also an alias of {}, which is no field",
                        cli.labels(&names, &other)?
                    ));
                }
            }
            let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless });
            let mut answer = match names.ask(&capture) {
                Ok(answer) => answer,
                Err(Stop::Refused(refused)) if refused["cause"] == "already-there" && tries < 3 => continue,
                Err(stop) => return Err(stop),
            };
            return self.tell(cli, &names, &view, &thing, &mut answer, &facts, &fields, &new, notes);
        }
    }

    /// Tells what was added, and what a field holds when that is more than one value.
    #[allow(clippy::too_many_arguments)]
    fn tell(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        view: &str,
        thing: &str,
        answer: &mut Value,
        facts: &[String],
        fields: &[(&str, String)],
        new: &[(String, &str, String)],
        notes: Vec<String>,
    ) -> Result<(), Stop> {
        let mut steps = cli.out.steps();
        let mut lead = vec![];
        let ids: Vec<Value> = facts.iter().map(|key| answer["keys"][key].clone()).collect();
        match ids.as_slice() {
            [one] => lead.push(("fact", one.clone())),
            all => lead.push(("facts", all.to_vec().into())),
        }
        let made: Vec<Value> = new.iter().map(|(.., key)| answer["keys"][key].clone()).collect();
        match made.as_slice() {
            [] => {}
            [one] => lead.push(("field", one.clone())),
            all => lead.push(("fields", all.to_vec().into())),
        }
        let mut holds = vec![];
        let mut folded = vec![];
        for (text, field) in fields {
            let said = names.said(thing);
            steps.offer(&["fact", "history", &said, text], Some(view));
            let Some(key) = field.strip_prefix('#') else {
                // The field that was used, when the text differs from it by case.
                if names.was_folded(field) {
                    folded.push(field.clone());
                }
                let (held, is_total, _) = held_in(names, thing, field, &Value::Null)?;
                if held.len() > 1 && !is_total {
                    holds.extend(held.into_iter().map(|one| (text, one)));
                }
                continue;
            };
            let id = answer["keys"][key].as_str().unwrap_or_default().to_owned();
            let held = holding(names, thing, &id)?;
            if held.len() > 1 {
                holds.extend(held.into_iter().map(|one| (text, one)));
            }
        }
        if let [used] = folded.as_slice() {
            if made.is_empty() {
                lead.push(("field", cli.labels(names, std::slice::from_ref(used))?.into()));
                answer["field"] = used.as_str().into();
            }
        }
        if !holds.is_empty() {
            let of: Vec<String> = holds.iter().map(|(text, _)| (**text).to_owned()).collect();
            let rows = said_by(cli, names, holds.into_iter().map(|(_, one)| one).collect())?;
            let rows: Vec<Value> = rows
                .into_iter()
                .zip(of)
                .map(|(row, field)| {
                    json!({ "field": field, "value": row["value"], "by": row["by"], "fact": row["fact"] })
                })
                .collect();
            lead.push(("holds", rows.clone().into()));
            answer["holds"] = rows.into();
        }
        if !notes.is_empty() {
            let note = notes.join(". ");
            lead.push(("note", note.clone().into()));
            answer["note"] = note.into();
        }
        cli.captured(answer, &lead, steps);
        Ok(())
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

/// A datum as it was captured, when it is a fact.
fn fact(names: &Names<'_>, id: &str) -> Result<Option<Value>, Stop> {
    let got = names.ask(&json!({ "do": "get", "ids": [id] }))?;
    let datum = got["datums"][0].clone();
    let is_fact = !datum["connects"]["subject"].is_null() && !datum["connects"]["field"].is_null();
    Ok(is_fact.then_some(datum))
}

/// Refuses one fact that was named and does not hold, and shows what holds in its place. `typed` makes the command for
/// one of those.
fn still_holds(
    cli: &Cli<'_>,
    names: &Names<'_>,
    id: &str,
    datum: &Value,
    typed: &dyn Fn(&str) -> Vec<Word>,
) -> Result<(), Stop> {
    let thing = first(datum, "subject").unwrap_or_default();
    let field = first(datum, "field").unwrap_or_default();
    // A replacement says only what differs from the fact that it replaced.
    let mut gathered = Gathered {
        names,
        facts: BTreeMap::new(),
        dates: BTreeMap::new(),
    };
    let mut at = datum.clone();
    loop {
        let one = at["id"].as_str().unwrap_or_default().to_owned();
        let replaced = first(&at, "replaces").map(str::to_owned);
        let past = Past {
            fact: at,
            ..Past::default()
        };
        gathered.facts.insert(number(&one), (one, past));
        let Some(replaced) = replaced else {
            break;
        };
        let got = names.ask(&json!({ "do": "get", "ids": [replaced] }))?;
        at = got["datums"][0].clone();
    }
    let scope = gathered.taken(id, "claimed in").map_or(Value::Null, Value::from);
    let (held, _, unplaced) = held_in(names, thing, field, &scope)?;
    if held.iter().any(|one| one["fact"] == id) {
        return Ok(());
    }
    let by = datum["recording"]["by"].as_str().unwrap_or_default();
    let counted = names.included()?.iter().any(|one| one == by);
    // One that starts later, or has no place on a timeline, was not replaced.
    if counted && (unplaced.as_array().is_some_and(|all| all.iter().any(|one| one == id)) || !gathered.started(id)?) {
        return Ok(());
    }
    let message = match counted {
        true => format!("{id} holds no longer: it was changed, corrected, or removed, or it ended"),
        false => format!(
            "the view {} does not count who said {id}, so it holds nothing here",
            names.view()?
        ),
    };
    let lines = held
        .iter()
        .filter_map(|one| one["fact"].as_str())
        .map(typed)
        .collect::<Vec<_>>();
    let lines = match lines.is_empty() {
        true => vec![command(&["fact", "history", thing, field])],
        false => lines,
    };
    let facts = said_by(cli, names, held)?;
    let refused = json!({ "cause": "not-holding", "message": message, "facts": facts });
    Err(Stop::offered(
        refused,
        Told::Commands(lines, Some(names.view()?.into())),
    ))
}

/// Refuses a word in the place of one fact, which is none.
fn no_fact_named(id: &str, offered: Vec<Word>, view: &str) -> Stop {
    let message = format!("{id:?} is no fact. To name what it holds, give the field too");
    let refused = json!({ "cause": "not-a-fact", "message": message });
    Stop::offered(refused, Told::Commands(vec![offered], Some(view.into())))
}

/// Refuses one value of several that hold, listing each.
fn several(
    cli: &Cli<'_>,
    names: &Names<'_>,
    of: (&str, &str),
    facts: Vec<Value>,
    typed: &dyn Fn(&str) -> Vec<Word>,
) -> Result<Stop, Stop> {
    let (thing, field) = of;
    let lines = facts.iter().filter_map(|one| one["fact"].as_str()).map(typed).collect();
    let message = format!(
        "{} facts hold in {field:?} for {thing:?}. Name one by its identity",
        facts.len()
    );
    let facts = said_by(cli, names, facts)?;
    let refused = json!({ "cause": "several-facts", "message": message, "facts": facts });
    Ok(Stop::offered(
        refused,
        Told::Commands(lines, Some(names.view()?.into())),
    ))
}

/// Refuses the one fact of a field that is about more than the command named, so that nothing else is changed with it.
fn only_named(names: &Names<'_>, of: (&str, &str), id: &str, held: &str, offered: Vec<Word>) -> Result<(), Stop> {
    let others = also_about(names, id, held)?;
    if others.is_empty() {
        return Ok(());
    }
    let (thing, field) = of;
    let message = format!(
        "the fact in {field:?} about {thing:?} is about {} too, and that would change for all. To do that, name the \
         fact",
        listed(&others)
    );
    let refused = json!({ "cause": "shared-fact", "message": message });
    Err(Stop::offered(
        refused,
        Told::Commands(vec![offered], Some(names.view()?.into())),
    ))
}

/// What the new command of one of 0.1.0 is, made from what was typed where it can be.
fn renamed(old: &str, verbs: &[&str], typed: &Typed<'_>) -> Stop {
    let new: Vec<String> = verbs
        .iter()
        .map(|verb| match *verb {
            "drop-replaced" => "`store drop-replaced`".to_owned(),
            verb => format!("`fact {verb}`"),
        })
        .collect();
    let mut lines = vec![];
    for verb in verbs {
        let mut words = match *verb {
            "drop-replaced" => command(&["store", "drop-replaced"]),
            verb => command(&["fact", verb]),
        };
        let pairs = matches!(*verb, "change" | "correct");
        match (typed.fact, typed.words) {
            _ if *verb == "drop-replaced" => {}
            (Some(fact), [value]) if pairs => words.extend(command(&[fact, &as_value(value)])),
            (Some(fact), []) if *verb == "remove" => words.extend(command(&[fact])),
            (None, [thing, field, value]) if pairs && !field.contains('=') => {
                words.extend(command(&[thing, &format!("{field}={value}")]));
            }
            (None, [thing, field]) if *verb == "remove" => words.extend(command(&[thing, field])),
            _ => continue,
        }
        if let Some(starts) = typed.starts {
            words.extend(command(&["--starts", starts]));
        }
        if let Some(by) = typed.by {
            words = with_by(words, by);
        }
        lines.push(words);
    }
    let mut message = format!("`{old}` is now {}", new.join(" or "));
    if verbs.len() > 1 {
        message += ": `change` when the world changed, and `correct` when it was recorded wrongly";
    }
    let refused = json!({ "cause": "not-understood", "message": message });
    // With nothing to make it from, the help of the command of today is what helps.
    if lines.is_empty() {
        lines = verbs
            .iter()
            .map(|verb| match *verb {
                "drop-replaced" => command(&["store", "drop-replaced", "--help"]),
                verb => command(&["fact", verb, "--help"]),
            })
            .collect();
    }
    Stop::misread(refused, Told::Commands(lines, typed.view.map(Into::into)))
}

/// What was typed to a command of 0.1.0.
struct Typed<'a> {
    words: &'a [String],
    fact: Option<&'a str>,
    starts: Option<&'a str>,
    by: Option<&'a str>,
    view: Option<&'a str>,
}

/// The commands of today for a meaning of 0.1.0.
fn verbs_of(meaning: Option<&str>) -> &'static [&'static str] {
    match meaning {
        Some("happened") => &["change"],
        Some("recorded-wrongly" | "recorded wrongly") => &["correct"],
        _ => &["change", "correct"],
    }
}

impl Old {
    fn told(&self, old: &str, verbs: &[&str]) -> Stop {
        let typed = Typed {
            words: &self.words,
            fact: self.fact.as_deref(),
            starts: self.starts.as_deref(),
            by: self.by.as_deref(),
            view: self.view.as_deref(),
        };
        renamed(old, verbs, &typed)
    }
}

impl Change {
    fn understood(&self, verb: &str) -> Result<(), Stop> {
        // `--fact` and `--meaning` are of 0.1.0.
        if let Some(meaning) = &self.meaning {
            let verb = match verbs_of(Some(meaning)) {
                [one] => one,
                _ => verb,
            };
            let message = format!("`--meaning` is gone: the command says it now, here `fact {verb}`");
            return Err(self.anew(verb, message));
        }
        if self.fact.is_some() {
            return Err(self.anew(
                verb,
                format!("`--fact` is gone: the fact comes first, as in `fact {verb} <fact> <value>`"),
            ));
        }
        if self.words.len() < 2 {
            let why = format!("fact {verb} takes <datum> <field=value>..., or <fact> <value>");
            return Err(Stop::NotUnderstood(why));
        }
        Ok(())
    }

    /// Refuses an option of 0.1.0, and offers the command without it.
    fn anew(&self, verb: &str, message: String) -> Stop {
        let words: Vec<String> = match (&self.fact, self.words.as_slice()) {
            (Some(fact), [value]) => vec![fact.clone(), as_value(value)],
            (Some(_), _) => vec![],
            (None, words) => words.to_vec(),
        };
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        if words.len() < 2 {
            return Stop::NotUnderstood(message);
        }
        let refused = json!({ "cause": "not-understood", "message": message });
        Stop::misread(
            refused,
            Told::Commands(vec![self.typed(verb, &words)], self.view.clone()),
        )
    }

    fn typed(&self, verb: &str, words: &[&str]) -> Vec<Word> {
        let mut all = command(&["fact", verb]);
        all.extend(command(words));
        if let Some(starts) = &self.starts {
            all.extend(command(&["--starts", starts]));
        }
        with_by(all, &self.by)
    }

    fn run(&self, cli: &Cli<'_>, verb: &str) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let by = names.person(&self.by)?;
        let (target, rest) = (self.words[0].as_str(), &self.words[1..]);
        match rest {
            [value] if !value.contains('=') || value.starts_with('=') => {
                let value = value.strip_prefix('=').unwrap_or(value);
                self.one(cli, verb, &names, &by, target, value)
            }
            all if all.iter().all(|word| pair(word).is_some()) => self.fields(cli, verb, &names, &by, target, all),
            all => {
                let id = names.datum(target)?;
                let offered = match fact(&names, &id)? {
                    Some(_) => self.typed(verb, &[target, &as_value(&all.join(" "))]),
                    None => {
                        let mut offered = command(&["fact", verb, target]);
                        offered.extend(meant(all));
                        with_by(offered, &self.by)
                    }
                };
                let message = "a new value is field=value, or, of one fact, one word. A value with spaces needs quotes";
                let refused = json!({ "cause": "not-understood", "message": message });
                Err(Stop::misread(refused, Told::Commands(vec![offered], self.view.clone())))
            }
        }
    }

    /// The new value of one fact that was named.
    fn one(
        &self,
        cli: &Cli<'_>,
        verb: &str,
        names: &Names<'_>,
        by: &str,
        target: &str,
        value: &str,
    ) -> Result<(), Stop> {
        let view = names.view()?.to_owned();
        let id = names.datum(target)?;
        let Some(datum) = fact(names, &id)? else {
            let offered = self.typed(verb, &[target, &format!("{FIELD}={value}")]);
            return Err(no_fact_named(target, offered, &view));
        };
        still_holds(cli, names, &id, &datum, &|other| {
            self.typed(verb, &[other, &as_value(value)])
        })?;
        let thing = first(&datum, "subject").unwrap_or_default().to_owned();
        let field = first(&datum, "field").unwrap_or_default().to_owned();
        let edits = [(id, value.to_owned(), field.clone())];
        let was = json!({ "fact": datum["id"], "value": value_of(&datum), "by": datum["recording"]["by"] });
        let about = [
            ("about", cli.labels(names, std::slice::from_ref(&thing))?.into()),
            ("field", cli.labels(names, std::slice::from_ref(&field))?.into()),
        ];
        let history = vec![(thing, names.typed(&field))];
        self.edit(cli, verb, names, by, &edits, vec![was], &about, history, None)
    }

    /// The new values of fields of a thing, all or none.
    fn fields(
        &self,
        cli: &Cli<'_>,
        verb: &str,
        names: &Names<'_>,
        by: &str,
        target: &str,
        pairs: &[String],
    ) -> Result<(), Stop> {
        let view = names.view()?.to_owned();
        let held = names.datum(target)?;
        // Facts can be said about a fact. A word with `=` after one fact can also be its new value.
        if let [word] = pairs {
            if fact(names, &held)?.is_some() {
                let (field, value) = pair(word).unwrap_or_default();
                let mut lines = vec![self.typed(verb, &[target, &as_value(word)])];
                if let Some(field) = names.field_if_any(field)? {
                    if let [one] = holding(names, &held, &field)?.as_slice() {
                        let id = one["fact"].as_str().unwrap_or_default();
                        lines.push(self.typed(verb, &[id, &as_value(value)]));
                    }
                }
                let message = format!(
                    "{target:?} is a fact, so {word:?} can be its new value or a field of it. Write the value as \
                     '={word}', or name the fact of the field"
                );
                let refused = json!({ "cause": "two-readings", "message": message });
                return Err(Stop::offered(refused, Told::Commands(lines, Some(view))));
            }
        }
        for word in pairs {
            one_field(names, word)?;
        }
        let mut found = vec![];
        let mut missing = vec![];
        for word in pairs {
            let (text, value) = pair(word).unwrap_or_default();
            let field = names.field_if_any(text)?;
            let facts = match &field {
                Some(field) => holding(names, &held, field)?,
                None => vec![],
            };
            match facts.is_empty() {
                true => missing.push((word, text)),
                false => found.push((text, value, field.unwrap_or_default(), facts)),
            }
        }
        if let Some((_, text)) = missing.first() {
            let message = format!("no fact holds now in {text:?} for {target:?}");
            let mut offered = command(&["fact", "add", target]);
            offered.extend(missing.iter().map(|(word, _)| (*word).clone().into()));
            if let Some(starts) = &self.starts {
                offered.extend(command(&["--starts", starts]));
            }
            let offered = with_by(offered, &self.by);
            let refused = json!({ "cause": "no-fact", "message": message });
            return Err(Stop::offered(refused, Told::Commands(vec![offered], Some(view))));
        }
        let mut edits: Vec<(String, String, String)> = vec![];
        let (mut was, mut history) = (vec![], vec![]);
        let mut folded = vec![];
        for (text, value, field, facts) in found {
            let typed = |id: &str| self.typed(verb, &[id, &as_value(value)]);
            let [one] = facts.as_slice() else {
                return Err(several(cli, names, (target, text), facts, &typed)?);
            };
            let id = one["fact"].as_str().unwrap_or_default().to_owned();
            only_named(names, (target, text), &id, &held, typed(&id))?;
            if edits.iter().any(|(known, ..)| *known == id) {
                let message = format!("{text:?} names a fact that this command changes already. Give each field once");
                return Err(Stop::refused("twice", message));
            }
            if names.was_folded(&field) {
                folded.push(field.clone());
            }
            edits.push((id, value.to_owned(), field));
            was.push(one.clone());
            history.push((held.clone(), text.to_owned()));
        }
        let folded = folded.into_iter().next();
        self.edit(cli, verb, names, by, &edits, was, &[], history, folded)
    }

    /// Asks for the edits, and tells what was changed.
    #[allow(clippy::too_many_arguments)]
    fn edit(
        &self,
        cli: &Cli<'_>,
        verb: &str,
        names: &Names<'_>,
        by: &str,
        edits: &[(String, String, String)],
        was: Vec<Value>,
        about: &[(&str, Value)],
        history: Vec<(String, String)>,
        folded: Option<String>,
    ) -> Result<(), Stop> {
        let view = names.view()?.to_owned();
        let meaning = match verb {
            "correct" => "recorded wrongly",
            _ => "happened",
        };
        let mut request = json!({
            "do": "edit", "fact": edits[0].0, "content": content(&edits[0].1), "by": by,
            "meaning": meaning, "starts": self.starts, "view": view,
        });
        if edits.len() > 1 {
            let also = edits[1..]
                .iter()
                .map(|(fact, value, _)| json!({ "fact": fact, "content": content(value) }));
            request["also"] = also.collect::<Vec<_>>().into();
        }
        let mut answer = names.ask(&request)?;
        let mut steps = cli.out.steps();
        for (thing, field) in history {
            // The edit can change the name that the thing was typed by.
            steps.offer(&["fact", "history", &names.said(&thing), &field], Some(&view));
        }
        if let Some(used) = &folded {
            answer["field"] = used.as_str().into();
        }
        if cli.out.is_json() {
            cli.out.json(&answer);
            return Ok(());
        }
        let mut told = Shown::new(steps);
        match answer["also"].as_array() {
            Some(also) => {
                let mut all = vec![answer["fact"].clone()];
                all.extend(also.clone());
                told.put("facts", all);
            }
            None => told.put("fact", answer["fact"].clone()),
        }
        for (name, value) in about {
            told.put(name, value.clone());
        }
        if let Some(used) = folded {
            told.put("field", cli.labels(names, &[used])?);
        }
        told.put("was", said_by(cli, names, was)?);
        told.put("point", answer["point"].clone());
        cli.out.shown(told);
        Ok(())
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

impl Remove {
    fn understood(&self) -> Result<(), Stop> {
        if let Some(fact) = &self.fact {
            let message = "`--fact` is gone: the fact comes first, as in `fact remove <fact>`";
            let refused = json!({ "cause": "not-understood", "message": message });
            let offered = Told::Commands(vec![self.typed(&[fact])], self.view.clone());
            return Err(Stop::misread(refused, offered));
        }
        if !(1..=2).contains(&self.words.len()) {
            return Err(Stop::NotUnderstood(
                "fact remove takes <datum> <field>, or <fact>".into(),
            ));
        }
        Ok(())
    }

    fn typed(&self, words: &[&str]) -> Vec<Word> {
        let mut all = command(&["fact", "remove"]);
        all.extend(command(words));
        with_by(all, &self.by)
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let by = names.person(&self.by)?;
        let view = names.view()?.to_owned();
        let mut folded = None;
        let target = self.words[0].as_str();
        // The fact, what it is about, and how the next command names those.
        let (id, datum, thing, field) = match self.words.get(1) {
            None => {
                let id = names.datum(target)?;
                let Some(datum) = fact(&names, &id)? else {
                    let offered = self.typed(&[target, FIELD]);
                    return Err(no_fact_named(target, offered, &view));
                };
                still_holds(cli, &names, &id, &datum, &|other| self.typed(&[other]))?;
                let thing = first(&datum, "subject").unwrap_or_default().to_owned();
                let field = first(&datum, "field").unwrap_or_default().to_owned();
                (id, datum, thing, field)
            }
            Some(text) => {
                let held = names.datum(target)?;
                // A value is not named: what holds is removed.
                if let Some((before, _)) = pair(text) {
                    if names.field_if_any(text)?.is_none() {
                        let message = format!("fact remove takes a field and no value, so not {text:?}");
                        let refused = json!({ "cause": "not-named", "message": message });
                        let offered = self.typed(&[target, before]);
                        return Err(Stop::offered(refused, Told::Commands(vec![offered], Some(view))));
                    }
                }
                let field = names.field(text)?;
                folded = names.was_folded(&field).then(|| field.clone());
                let facts = holding(&names, &held, &field)?;
                let one = match facts.as_slice() {
                    [] => {
                        let message = format!("no fact holds now in {text:?} for {target:?}");
                        let refused = json!({ "cause": "no-fact", "message": message });
                        let next = Told::History([target.to_owned(), text.clone()], view);
                        return Err(Stop::offered(refused, next));
                    }
                    [one] => one.clone(),
                    _ => return Err(several(cli, &names, (target, text), facts, &|id| self.typed(&[id]))?),
                };
                let id = one["fact"].as_str().unwrap_or_default().to_owned();
                only_named(&names, (target, text), &id, &held, self.typed(&[&id]))?;
                let datum = fact(&names, &id)?.unwrap_or_default();
                (id, datum, held, text.clone())
            }
        };
        let field_id = first(&datum, "field").unwrap_or_default().to_owned();
        let thing_id = first(&datum, "subject").unwrap_or_default().to_owned();
        let chain = replaced_by(&names, &datum)?;
        let scope = scope_of(&chain);
        can_end(&names, &id, &thing_id, &field_id, &chain, &scope)?;
        // A removal ends the fact. A field read as every keeps what has ended, so there the fact is withdrawn, with
        // what it corrected, which would hold again otherwise.
        let every = rule(&names, &field_id)? == "every";
        let datums: Vec<Value> = match every {
            true => chain
                .iter()
                .map(|one| json!({ "connects": { "withdraws": one["id"] } }))
                .collect(),
            false => vec![ended(&datum)],
        };
        // Nobody else has changed it meanwhile.
        let replaced = json!([{ "role": "replaces", "to": id }]);
        let unless = json!([{ "do": "connecting", "connects": replaced, "asked": names.now()? }]);
        let capture = json!({ "do": "capture", "by": by, "datums": datums, "unless": unless });
        let was = json!({ "fact": id, "value": value_of(&datum), "by": datum["recording"]["by"] });
        let mut answer = match names.ask(&capture) {
            Err(Stop::Refused(refused)) if refused["cause"] == "already-there" => {
                let message = format!("{id} was changed while this command ran. Nothing was removed");
                return Err(Stop::refused("not-holding", message));
            }
            answer => answer?,
        };
        let mut steps = cli.out.steps();
        // The fact that was removed can be the name that the thing was typed by.
        steps.offer(
            &["fact", "history", &names.said(&thing), &names.typed(&field)],
            Some(&view),
        );
        let mut lead = vec![("removed", said_by(cli, &names, vec![was])?.into())];
        if self.words.len() == 1 {
            lead.push(("about", cli.labels(&names, std::slice::from_ref(&thing))?.into()));
            lead.push(("field", cli.labels(&names, std::slice::from_ref(&field))?.into()));
        }
        if let Some(used) = folded {
            lead.push(("field", cli.labels(&names, std::slice::from_ref(&used))?.into()));
            answer["field"] = used.into();
        }
        // What stands beside the removed one stays.
        let (left, is_total, _) = held_in(&names, &thing_id, &field_id, &scope)?;
        if !left.is_empty() && !is_total {
            let still = left.iter().any(|one| one["fact"] == id);
            let note = match still {
                true => "the view does not count who removed it, so it still holds here",
                false => "the field still holds what else was said",
            };
            let left = said_by(cli, &names, left)?;
            lead.push(("holds", left.clone().into()));
            lead.push(("note", note.into()));
            answer["holds"] = left.into();
            answer["note"] = note.into();
        }
        cli.captured(&answer, &lead, steps);
        Ok(())
    }
}

/// A fact, what it replaced, what that replaced, and so on.
fn replaced_by(names: &Names<'_>, datum: &Value) -> Result<Vec<Value>, Stop> {
    let mut chain = vec![datum.clone()];
    while let Some(replaced) = first(&chain[chain.len() - 1], "replaces") {
        let got = names.ask(&json!({ "do": "get", "ids": [replaced] }))?;
        chain.push(got["datums"][0].clone());
    }
    Ok(chain)
}

/// The scope of a fact, which it can have from what it replaced.
fn scope_of(chain: &[Value]) -> Value {
    let claimed = chain.iter().map(|one| &one["connects"]["claimed in"][0]);
    claimed
        .into_iter()
        .find(|scope| !scope.is_null())
        .cloned()
        .unwrap_or_default()
}

/// Refuses to end a fact when "now" says nothing about it: it has not started, or its time is not counted in dates.
fn can_end(names: &Names<'_>, id: &str, thing: &str, field: &str, chain: &[Value], scope: &Value) -> Result<(), Stop> {
    let own_timeline = match scope.is_null() {
        true => false,
        false => {
            let asked = names.ask(&json!({ "do": "timeline", "scope": scope, "asked": names.now()? }))?;
            !asked["points"].is_null()
        }
    };
    let (held, _, unplaced) = held_in(names, thing, field, scope)?;
    let is_unplaced = unplaced.as_array().is_some_and(|all| all.iter().any(|one| one == id));
    let message = if own_timeline || is_unplaced {
        format!("{id} is not on a timeline of dates, so DNA cannot say that it ends now")
    } else if !held.iter().any(|one| one["fact"] == id)
        && chain.iter().any(|one| !one["connects"]["starts at"].is_null())
    {
        format!("{id} has not started, so there is nothing to end yet")
    } else {
        return Ok(());
    };
    let refused = json!({ "cause": "no-end", "message": message });
    let offered = command(&["datum", "get", id]);
    Err(Stop::offered(
        refused,
        Told::Commands(vec![offered], Some(names.view()?.into())),
    ))
}

/// The same fact with its end at the time of the capture that holds it. It replaces the fact, so what gave way to the
/// fact stays as it was.
fn ended(datum: &Value) -> Value {
    let mut connects = Map::new();
    for role in ["subject", "field", "value"] {
        if !datum["connects"][role].is_null() {
            connects.insert(role.into(), datum["connects"][role].clone());
        }
    }
    connects.insert("replaces".into(), datum["id"].clone());
    connects.insert("ends at".into(), "#recording".into());
    json!({ "content": datum["content"], "connects": connects })
}

/// Whether this is a fact as `fact remove` records its end: it ends at the time of its own recording.
fn is_removal(fact: &Value) -> bool {
    first(fact, "replaces").is_some() && first(fact, "ends at") == fact["recording"]["id"].as_str()
}

/// The fact of a field of a thing that holds now, among facts that were recorded.
pub fn holds(names: &Names<'_>, datum: &Value) -> Result<bool, Stop> {
    let thing = first(datum, "subject").unwrap_or_default();
    let field = first(datum, "field").unwrap_or_default();
    Ok(holding(names, thing, field)?
        .iter()
        .any(|one| one["fact"] == datum["id"]))
}

impl DropReplaced {
    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(Some(&self.view));
        let by = names.person(&self.by)?;
        cli.answer(json!({ "do": "drop", "by": by, "view": self.view }), &names, false)
    }
}

impl FactDo {
    pub fn understood(&self) -> Result<(), Stop> {
        match self {
            FactDo::Add(add) => add.understood(),
            FactDo::Change(change) => change.understood("change"),
            FactDo::Correct(change) => change.understood("correct"),
            FactDo::Remove(remove) => remove.understood(),
            FactDo::Edit(old) => Err(old.told("fact edit", verbs_of(old.meaning.as_deref()))),
            FactDo::Withdraw(old) => Err(old.told("fact withdraw", &["remove"])),
            FactDo::DropReplaced(old) => Err(old.told("fact drop-replaced", &["drop-replaced"])),
            FactDo::History(_) => Ok(()),
        }
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            FactDo::Add(add) => add.run(cli),
            FactDo::Change(change) => change.run(cli, "change"),
            FactDo::Correct(change) => change.run(cli, "correct"),
            FactDo::Remove(remove) => remove.run(cli),
            FactDo::History(history) => history.run(cli),
            // Refused before anything is asked.
            FactDo::Edit(_) | FactDo::Withdraw(_) | FactDo::DropReplaced(_) => self.understood(),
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
        let removed = removals(&mut gathered, &mut listed)?;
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
            if let Some(by) = removed.get(&id) {
                withdrawn_by = by.clone();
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
                item.insert("removed_by".into(), withdrawn);
                item.insert("fact".into(), row["fact"].clone());
                let marks = row["marks"].as_array().into_iter().flatten().map(shown_text);
                item.insert("marks".into(), marks.collect::<Vec<_>>().join("; ").into());
                item
            })
            .collect();
        let mut listing = Shown::new(cli.out.steps());
        listing.list(
            "facts",
            shown::filled(items, &["since", "how", "removed_by", "marks"]),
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

/// Takes the removals out of what is listed, and gives who removed each fact that they ended. A removal of a fact that
/// was dropped stays, as the only trace of it.
fn removals(gathered: &mut Gathered<'_, '_>, listed: &mut Vec<String>) -> Result<BTreeMap<String, Value>, Stop> {
    let mut removed = BTreeMap::new();
    for id in listed.clone() {
        let (_, past) = &gathered.facts[&number(&id)];
        if !is_removal(&past.fact) {
            continue;
        }
        let (by, ended) = (
            past.by.clone(),
            first(&past.fact, "replaces").unwrap_or_default().to_owned(),
        );
        // A removal that was withdrawn ended nothing.
        let taken_back = !past.corrected_by.is_empty();
        let shows_it = listed.contains(&ended);
        if shows_it || taken_back {
            listed.retain(|one| *one != id);
        }
        if !taken_back {
            removed.insert(if shows_it { ended } else { id }, by);
        }
    }
    Ok(removed)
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
