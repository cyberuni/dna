//! Facts: what a thing holds in a field, how that changed, and how to change it.

mod show;

use show::{first, number, Gathered, Past, Show};

use super::{
    names::{is_identity, listed, Names},
    run::{content, Cli, Stop, Told},
    shown::{self, Shown},
    steps::{Word, DATUM, FIELD, IDENTITY, VALUE},
};
use crate::service::caseless;
use clap::{Args, Subcommand};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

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
    /// Show the facts about a thing, those of one field, or one fact. `--history` adds what no longer holds
    #[command(override_usage = "dna fact show <DATUM> [FIELD] [--history]\n       dna fact show <FACT> [--history]")]
    Show(Show),
    #[command(hide = true)]
    History(Old),
    /// The name that `change` and `correct` had in 0.1.0
    #[command(hide = true)]
    Edit(Old),
    /// The name that `remove` had in 0.1.0
    #[command(hide = true)]
    Withdraw(Old),
    /// A command of 0.1.0 that the command line has no more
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

/// The words with no space around a field that is none yet, when one of them has such a space: `job = nurse` is not to
/// make a field `job `.
fn unspaced(names: &Names<'_>, words: &[String]) -> Result<Option<Vec<String>>, Stop> {
    let mut all = words.to_vec();
    let mut found = false;
    for word in &mut all {
        let Some((field, value)) = pair(word) else {
            continue;
        };
        if field != field.trim() && !field.trim().is_empty() && names.field_if_any(field)?.is_none() {
            // The space before the value belongs to the one before the `=`.
            let value = match field.ends_with(char::is_whitespace) {
                true => value.trim_start(),
                false => value,
            };
            *word = format!("{}={value}", field.trim());
            found = true;
        }
    }
    Ok(found.then_some(all))
}

/// The refusal of such a field, with the command without the space.
fn spaced(offered: Vec<Word>, view: &str) -> Stop {
    let message = "a field does not start or end with a space. Write field=value with none around the field";
    let refused = json!({ "cause": "not-named", "message": message });
    Stop::offered(refused, Told::Commands(vec![offered], Some(view.into())))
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
        // `datum add` takes what is why as a connection, and has no `--starts`: with one, it would keep something else.
        let mut offered = vec![];
        if self.starts.is_none() {
            let mut alone = command(&["datum", "add", thing]);
            for because in &self.because {
                alone.extend(command(&["--connect", &format!("because={because}")]));
            }
            offered.push(with_by(alone, &self.by));
        }
        let message = match pair(thing) {
            Some(_) => {
                let mut pairs = command(&[thing]);
                pairs.extend(command(&self.pairs.iter().map(String::as_str).collect::<Vec<_>>()));
                let mut words = self.typed("", pairs);
                words[2] = DATUM.into();
                offered.push(words);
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
        if let Some(meant) = unspaced(&names, &self.pairs)? {
            let pairs = command(&meant.iter().map(String::as_str).collect::<Vec<_>>());
            return Err(spaced(self.typed(&self.thing, pairs), &view));
        }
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
            steps.offer(&["fact", "show", &said, text, "--history"], Some(view));
            let Some(key) = field.strip_prefix('#') else {
                // The field that was used, when the text differs from it by case.
                if names.was_folded(field) && !folded.contains(field) {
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
        match folded.as_slice() {
            [] => {}
            // `field` and `fields` name what was made, so beside one of those the used ones are named apart.
            [used] if made.is_empty() => {
                lead.push(("field", cli.labels(names, std::slice::from_ref(used))?.into()));
                answer["field"] = used.as_str().into();
            }
            all => {
                lead.push(("used_fields", cli.labels(names, all)?.into()));
                answer["used_fields"] = all.to_vec().into();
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
    // What was said in its place since, and whether anything was: also a fact that starts later can be gone.
    let (gone, latest) = said_since(names, thing, field, id)?;
    // One that starts later, or has no place on a timeline, holds nothing now and still stands.
    let is_unplaced = unplaced.as_array().is_some_and(|all| all.iter().any(|one| one == id));
    if counted && !gone && (is_unplaced || !gathered.started(id)?) {
        return Ok(());
    }
    let mut held = held;
    if let Some(latest) = latest {
        if !held.iter().any(|one| one["fact"] == latest["id"]) {
            held.push(json!({ "fact": latest["id"], "value": value_of(&latest), "by": latest["recording"]["by"] }));
        }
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
        true => vec![command(&["fact", "show", thing, field, "--history"])],
        false => lines,
    };
    let facts = said_by(cli, names, held)?;
    let refused = json!({ "cause": "not-holding", "message": message, "facts": facts });
    Err(Stop::offered(
        refused,
        Told::Commands(lines, Some(names.view()?.into())),
    ))
}

/// Whether a fact was corrected, replaced or withdrawn, and the fact that says in its place now, if one does.
fn said_since(names: &Names<'_>, thing: &str, field: &str, id: &str) -> Result<(bool, Option<Value>), Stop> {
    let connects = json!([{ "role": "subject", "to": thing }, { "role": "field", "to": field }]);
    let answer = names.ask(&json!({
        "do": "connecting", "connects": connects, "corrected_too": true, "asked": names.now()?,
    }))?;
    let all = answer["answers"][0]["datums"].as_array().cloned().unwrap_or_default();
    let (mut at, mut gone, mut latest) = (id.to_owned(), false, None);
    while let Some(one) = all.iter().find(|one| one["id"] == at.as_str()) {
        let Some(next) = one["corrected_by"][0].as_str() else {
            break;
        };
        gone = true;
        let got = names.ask(&json!({ "do": "get", "ids": [next] }))?;
        let after = got["datums"][0].clone();
        // A withdrawal or a removal says nothing in its place.
        if !after["connects"]["withdraws"].is_null() || is_removal(&after) {
            return Ok((true, None));
        }
        at = next.to_owned();
        latest = Some(after);
    }
    Ok((gone, latest))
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
            "show" => "`fact show ... --history`".to_owned(),
            verb => format!("`fact {verb}`"),
        })
        .collect();
    let mut lines = vec![];
    for verb in verbs {
        let mut words = command(&["fact", verb]);
        let pairs = matches!(*verb, "change" | "correct");
        match (typed.fact, typed.words) {
            (Some(fact), [value]) if pairs => words.extend(command(&[fact, &as_value(value)])),
            (Some(fact), []) if *verb == "remove" => words.extend(command(&[fact])),
            (None, [thing, field, value]) if pairs && !field.contains('=') => {
                words.extend(command(&[thing, &format!("{field}={value}")]));
            }
            (None, [thing, field]) if *verb == "remove" => words.extend(command(&[thing, field])),
            (None, [thing, field]) if *verb == "show" => words.extend(command(&[thing, field, "--history"])),
            _ => continue,
        }
        // Only `change` and `correct` take a start.
        if let Some(starts) = typed.starts.filter(|_| pairs) {
            words.extend(command(&["--starts", starts]));
        }
        // What only asks says nothing as anybody. What records needs somebody, also when none was typed.
        match typed.by {
            _ if *verb == "show" => {}
            Some(by) => words = with_by(words, by),
            None => words.extend([Word::from("--by"), IDENTITY.into()]),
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
                "show" => command(&["fact", "show", "--help"]),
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
    /// `drop-replaced` of 0.1.0: no command can set the schema that it needs, so only a program asks for it.
    fn dropped(&self) -> Stop {
        let request = json!({
            "do": "drop",
            "view": self.view.as_deref().unwrap_or("<view>"),
            "by": self.by.as_deref().unwrap_or(IDENTITY),
        });
        let message = "`fact drop-replaced` is gone: no command can set the schema that allows a drop. A program asks \
                       for it with the request `drop`";
        let refused = json!({ "cause": "not-understood", "message": message });
        let offered = command(&["do", &request.to_string()]);
        Stop::misread(refused, Told::Commands(vec![offered], None))
    }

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
                        if let Some(starts) = &self.starts {
                            offered.extend(command(&["--starts", starts]));
                        }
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
        self.edit(cli, verb, names, by, &edits, vec![was], &about, history, vec![])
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
        if let Some(meant) = unspaced(names, pairs)? {
            let mut words = vec![target];
            words.extend(meant.iter().map(String::as_str));
            return Err(spaced(self.typed(verb, &words), &view));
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
            if names.was_folded(&field) && !folded.contains(&field) {
                folded.push(field.clone());
            }
            edits.push((id, value.to_owned(), field));
            was.push(one.clone());
            history.push((held.clone(), text.to_owned()));
        }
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
        folded: Vec<String>,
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
            steps.offer(&["fact", "show", &names.said(&thing), &field, "--history"], Some(&view));
        }
        match folded.as_slice() {
            [] => {}
            [used] => answer["field"] = used.as_str().into(),
            all => answer["used_fields"] = all.to_vec().into(),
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
        match folded.as_slice() {
            [] => {}
            [_] => told.put("field", cli.labels(names, &folded)?),
            _ => told.put("used_fields", cli.labels(names, &folded)?),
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
            &["fact", "show", &names.said(&thing), &names.typed(&field), "--history"],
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

impl FactDo {
    pub fn understood(&self) -> Result<(), Stop> {
        match self {
            FactDo::Add(add) => add.understood(),
            FactDo::Change(change) => change.understood("change"),
            FactDo::Correct(change) => change.understood("correct"),
            FactDo::Remove(remove) => remove.understood(),
            FactDo::Edit(old) => Err(old.told("fact edit", verbs_of(old.meaning.as_deref()))),
            FactDo::Withdraw(old) => Err(old.told("fact withdraw", &["remove"])),
            FactDo::DropReplaced(old) => Err(old.dropped()),
            FactDo::History(old) => Err(old.told("fact history", &["show"])),
            FactDo::Show(show) => show.understood(),
        }
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        match self {
            FactDo::Add(add) => add.run(cli),
            FactDo::Change(change) => change.run(cli, "change"),
            FactDo::Correct(change) => change.run(cli, "correct"),
            FactDo::Remove(remove) => remove.run(cli),
            FactDo::Show(show) => show.run(cli),
            // Refused before anything is asked.
            FactDo::Edit(_) | FactDo::Withdraw(_) | FactDo::History(_) | FactDo::DropReplaced(_) => self.understood(),
        }
    }
}
