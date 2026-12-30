//! Facts: what a thing holds in a field, how that changed, and how to change it.

pub mod show;

use show::{first, Gathered, Show};

use super::{
    encode, fields, gone_options,
    included::add_note,
    links::{self, Kept, Meant, Reads},
    names::{can_be_given, is_identity, listed, Names},
    offers::{self, is_left_out, saying, takes_no},
    old_thread::saying_why,
    run::{Cli, Stop, Told},
    shown::{self, Shown},
    steps::{self, Word, DATUM, FIELD, IDENTITY, VALUE, VIEW},
    word_beside::{self, WordBeside},
};
use crate::service::{caseless, why_no_fact};
use clap::{Args, Subcommand};
use serde_json::{json, Map, Value};
use std::{cell::RefCell, collections::BTreeSet};

#[derive(Subcommand)]
pub enum FactDo {
    /// Say one more value of a field. What the field holds already stays. A field that is new is made
    ///
    /// When the new value takes the place of an old one, use `dna fact change` if the world changed, and
    /// `dna fact correct` if the old one was never true. When the field then has several values, the answer has them all
    /// under `holds`.
    ///
    /// Look at `dna field list` before you make a field, and say what a new one is for with `dna field add`.
    Add(Add),
    /// The world changed: give the one value that holds a new value from now on
    ///
    /// Use it when the old value was true until now, or until `--since`. If it was never true, use `dna fact correct`. If
    /// both are true, use `dna fact add`. If nothing takes its place, use `dna fact remove`.
    ///
    /// When the field has several values, name the one that you mean by its identity, which the refusal lists, and give
    /// the new value without a field. A change that was a mistake is taken back with `dna fact correct` to the earlier
    /// value.
    #[command(
        override_usage = "dna fact change <DATUM> <FIELD=VALUE>... --by <BY>\n       dna fact change <FACT> <VALUE> --by <BY>"
    )]
    Change(Change),
    /// A value was recorded wrongly: put the right one in its place
    ///
    /// Use it when the old value was never true. If it was true and is no more, use `dna fact change`. If it was wrong and
    /// you do not know the right one, use `dna fact remove`.
    ///
    /// When the field has several values, name the one that you mean by its identity, which the refusal lists, and give
    /// the right value without a field.
    #[command(
        override_usage = "dna fact correct <DATUM> <FIELD=VALUE>... --by <BY>\n       dna fact correct <FACT> <VALUE> --by <BY>"
    )]
    Correct(Change),
    /// No longer holds, and nothing takes its place. The old fact stays in the history; `datum erase` deletes for good
    ///
    /// Use it when a value no longer holds and there is no new one. If there is a new one, use `dna fact change`.
    ///
    /// What gave way to it, by `fact change` or `fact correct`, does not come back. To take a mistaken change back,
    /// say the earlier value again: `fact correct` when the change never happened, or `fact change` when the world has
    /// changed back. To cancel a value that is planned for later, name that one fact:
    /// `fact remove <planned fact>`. `fact show` lists it as `not-yet`, with its identity.
    #[command(override_usage = "dna fact remove <DATUM> <FIELD> --by <BY>\n       dna fact remove <FACT> --by <BY>")]
    Remove(Remove),
    /// Show the facts about a thing, those of one field, or one fact. `--history` adds what no longer holds
    ///
    /// `became` says what became of a value: `changed`, `corrected`, which means that it was never true, `removed`,
    /// `ended`, or `never-held`. One that is planned is `not-yet`. `--at` asks what held in the world then, and
    /// `--recorded-by` what had been recorded by then.
    ///
    /// `disagree` stands at a fact when sources differ about the one value of its field. Say so when you tell the value.
    #[command(override_usage = "dna fact show <DATUM> [FIELD] [--history]\n       dna fact show <FACT> [--history]")]
    Show(Show),
}

#[derive(Args)]
pub struct Add {
    /// What the facts are about: an identity, an alias, or a name
    #[arg(value_name = "DATUM")]
    thing: String,
    /// One or more `field=value`. The first `=` parts the two. The name of a new field has letters from A to Z, digits,
    /// `_`, and `-`, and begins with a letter. A value with spaces needs quotes, as in
    /// note='likes green tea', and `=` needs none. A number, `true`, or `false` is kept as one when written as DNA
    /// writes it back. Anything else, such as `1.10`, is a text. `count='"12"'` keeps a number as text
    #[arg(value_name = "FIELD=VALUE", allow_negative_numbers = true)]
    pairs: Vec<String>,
    /// Since when: a date, or a point on a timeline
    #[arg(long, value_name = "DATE", value_parser = encode::moment)]
    since: Option<String>,
    #[arg(long, alias = "start", hide = true, conflicts_with = "since", value_parser = encode::moment)]
    starts: Option<String>,
    /// A datum that is why
    #[arg(long, value_name = "DATUM")]
    because: Vec<String>,
    /// A source: a datum that the text was derived from, which means worked out from. DNA says when the text is stale. Name the one fact that you used:
    /// after a whole thing, each new fact about it makes the text stale
    #[arg(long, value_name = "DATUM")]
    derived_from: Vec<String>,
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
    /// keeps a number as text. A text that starts with a dash goes after `--`, behind all options
    #[arg(value_name = "WORD", allow_negative_numbers = true)]
    words: Vec<String>,
    /// When it happened, or since when the right value holds: a date, or a point on a timeline
    #[arg(long, value_name = "DATE", value_parser = encode::moment)]
    since: Option<String>,
    #[arg(long, alias = "start", hide = true, conflicts_with = "since", value_parser = encode::moment)]
    starts: Option<String>,
    /// A source: a datum that the new text was derived from, best the one fact that you used. Without it, a changed
    /// text is derived from what holds now in the place of its sources
    #[arg(long, value_name = "DATUM")]
    derived_from: Vec<String>,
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
    #[arg(long, alias = "since", value_parser = encode::moment)]
    starts: Option<String>,
    #[arg(long, env = "DNA_BY")]
    by: Option<String>,
    #[arg(long, short = 'i', alias = "instance", env = "DNA_VIEW")]
    pub view: Option<String>,
}

/// A fact as a row that tells what it holds and who said it.
fn row_of(fact: &Value) -> Value {
    let (value, links_to) = links::columns(fact);
    json!({ "fact": fact["id"], "value": value, "links_to": links_to, "by": fact["recording"]["by"] })
}

/// The facts that hold now, in no scope, for a thing in a field: each with its identity, value, and author.
pub(super) fn holding(names: &Names<'_>, thing: &str, field: &str) -> Result<Vec<Value>, Stop> {
    Ok(held_in(names, thing, field, &Value::Null)?.0)
}

/// The same in one scope, or in none for `null`, with whether the field is read as a total there, and the facts that
/// have no place on the timeline of the scope.
pub(super) fn held_in(
    names: &Names<'_>,
    thing: &str,
    field: &str,
    scope: &Value,
) -> Result<(Vec<Value>, bool, Value), Stop> {
    let asked = asked_in(names, scope)?;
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
    let facts = facts.iter().map(row_of).collect();
    Ok((facts, !state["total"].is_null(), state["unplaced"].clone()))
}

/// Facts with who said each, as a table shows them. JSON keeps the identities.
fn said_by(cli: &Cli<'_>, names: &Names<'_>, mut facts: Vec<Value>) -> Result<Vec<Value>, Stop> {
    if !cli.out.is_json() {
        let named = facts.iter().flat_map(|fact| [&fact["by"], &fact["links_to"]]);
        let people = cli.people_of(names, named)?;
        for fact in &mut facts {
            fact["by"] = shown::who(&people, &fact["by"]);
            fact["links_to"] = shown::who(&people, &fact["links_to"]);
            fact["value"] = cli.out.cut(fact["value"].take());
        }
        facts = without_unused(facts);
    }
    Ok(facts)
}

/// Rows without the column that none of them uses.
pub(super) fn without_unused(rows: Vec<Value>) -> Vec<Value> {
    let mut rows: Vec<Map<String, Value>> = rows
        .into_iter()
        .filter_map(|row| match row {
            Value::Object(row) => Some(row),
            _ => None,
        })
        .collect();
    links::parted(&mut rows);
    rows.into_iter().map(Value::Object).collect()
}

/// A value of one fact as it is typed: one that holds `=` follows a `=`, so that it is not read as a field.
pub fn as_value(value: &str) -> String {
    match value.contains('=') {
        true => format!("={value}"),
        false => value.to_owned(),
    }
}

/// A word that is a field and its value.
pub fn pair(word: &str) -> Option<(&str, &str)> {
    word.split_once('=').filter(|(field, _)| !field.is_empty())
}

/// What was likely meant by words of which some are no `field=value`, such as when quotes were forgotten: such a word
/// belongs to the value before it, and at the start the first one names the field.
pub fn joined(words: &[String]) -> Vec<String> {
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
                Some(value) => format!("{field}={value}"),
                // One word alone is taken as the value.
                None => format!("{FIELD}={field}"),
            }
        })
        .collect()
}

/// A command as words, to offer it.
pub fn command(words: &[&str]) -> Vec<Word> {
    words.iter().map(|word| word.to_string().into()).collect()
}

/// Words that somebody wrote, to put them into a command that is offered.
pub fn written(words: &[&str]) -> Vec<Word> {
    words.iter().map(|word| steps::written(word)).collect()
}

/// The command that shows the past of a field, in the scope of the fact that it is offered after.
fn history_of(thing: &str, field: &str, scope: &Value) -> Vec<Word> {
    let mut words = command(&["fact", "show"]);
    words.extend(written(&[thing, field]));
    words.extend(command(&["--history"]));
    if let Some(scope) = scope.as_str() {
        words.extend(command(&["--scope", scope]));
    }
    words
}

/// The words with what a text was worked out from.
pub fn with_sources(mut words: Vec<Word>, from: &[String]) -> Vec<Word> {
    for one in from {
        words.extend(command(&["--derived-from", one]));
    }
    words
}

/// The datums that a text is said to be worked out from. One that no longer holds is refused, with the command that names
/// what holds in its place, because DNA could never tell of such a text (R1087). `again` is that command with other
/// sources.
pub fn sources(
    names: &Names<'_>,
    typed: &[String],
    again: &dyn Fn(&[String]) -> Vec<Word>,
) -> Result<Vec<String>, Stop> {
    let ids = names.datums(typed)?;
    if ids.is_empty() {
        return Ok(ids);
    }
    let answer = names.ask(&json!({ "do": "holding", "datums": ids, "asked": { "view": names.view_if_any() } }))?;
    let (mut instead, mut lines) = (vec![], vec![]);
    for ((typed, id), one) in typed
        .iter()
        .zip(&ids)
        .zip(answer["holding"].as_array().into_iter().flatten())
    {
        let now = one["now"].as_array().into_iter().flatten();
        let now: Vec<String> = now.filter_map(Value::as_str).map(str::to_owned).collect();
        if now.contains(id) {
            instead.push(typed.clone());
            continue;
        }
        lines.push(match (now.as_slice(), one["why"].as_str()) {
            ([], Some("erased")) => format!("{typed} was erased, and nothing holds in its place"),
            ([], Some("removed")) => format!("{typed} was removed, and nothing holds in its place"),
            ([], _) => format!("{typed} does not hold any more, and nothing holds in its place"),
            ([one], _) => format!("{typed} does not hold any more. {one} holds in its place"),
            (all, _) => format!(
                "{typed} does not hold any more. {} hold in its place",
                all.join(" and ")
            ),
        });
        instead.extend(now);
    }
    if lines.is_empty() {
        return Ok(ids);
    }
    let refused = json!({ "cause": "source-ended", "message": lines.join(". ") });
    let view = names.view_if_any().map(str::to_owned);
    Err(Stop::offered(refused, Told::Commands(vec![again(&instead)], view)))
}

pub fn with_by(mut words: Vec<Word>, by: &str) -> Vec<Word> {
    words.extend(command(&["--by", by]));
    words
}

/// Refuses a `field=value` of which a longer part before a later `=` is a field too, because it cannot be told which of
/// the two was meant.
pub fn one_field(names: &Names<'_>, word: &str) -> Result<(), Stop> {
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

/// Refuses words of which one can be read two ways, or names a new field by a text that cannot be its name.
pub fn all_named(names: &Names<'_>, pairs: &[String], typed: &dyn Fn(&[String]) -> Vec<Word>) -> Result<(), Stop> {
    for word in pairs {
        one_field(names, word)?;
    }
    offers::all_fit(names, pairs, typed)
}

/// `--starts` was the name of `--since` in 0.1.0.
const NOW_SINCE: &str = "`--starts` is now `--since`";

impl Add {
    /// The start that was typed, under either name.
    fn since(&self) -> Option<&str> {
        self.since.as_deref().or(self.starts.as_deref())
    }

    fn typed(&self, thing: &str, pairs: &[String]) -> Vec<Word> {
        self.typed_from(thing, pairs, &self.derived_from)
    }

    fn typed_from(&self, thing: &str, pairs: &[String], from: &[String]) -> Vec<Word> {
        let mut words = command(&["fact", "add"]);
        words.push(steps::written(thing));
        words.extend(pairs.iter().map(|word| steps::written(word)));
        self.with_options(words, from)
    }

    fn with_options(&self, mut words: Vec<Word>, from: &[String]) -> Vec<Word> {
        if let Some(since) = self.since() {
            words.extend(command(&["--since", since]));
        }
        // An offered `fact change` takes no cause.
        if words.get(1).is_some_and(|verb| verb == "add") {
            for because in &self.because {
                words.extend(command(&["--because", because]));
            }
        }
        with_by(with_sources(words, from), &self.by)
    }

    /// Refuses a command that names nothing for the facts to be about.
    fn about_nothing(&self, names: &Names<'_>, is_there: bool) -> Result<Stop, Stop> {
        let thing = self.thing.as_str();
        // `datum add` takes no start and no cause: without them, it would keep something else.
        let mut offered = vec![];
        if self.since().is_none() && self.because.is_empty() && !thing.trim().is_empty() {
            let mut alone = command(&["datum", "add"]);
            alone.extend(written(&[thing]));
            offered.push(with_by(with_sources(alone, &self.derived_from), &self.by));
        }
        let message = match pair(thing) {
            Some(_) => {
                let mut words = command(&["fact", "add"]);
                words.push(DATUM.into());
                let pairs = [std::slice::from_ref(&self.thing), &self.pairs[..]].concat();
                let pairs = links::settled(names, &pairs, Reads::Pairs)?;
                words.extend(pairs.iter().map(|word| steps::written(word)));
                offered.push(self.with_options(words, &self.derived_from));
                "fact add takes what the facts are about, and then field=value"
            }
            None => {
                // A step is offered only when it can be done.
                if is_there {
                    let mut words = command(&["fact", "add"]);
                    words.extend(written(&[thing]));
                    words.push(format!("{FIELD}={VALUE}").into());
                    offered.push(self.with_options(words, &self.derived_from));
                }
                "fact add takes what the facts are about, and then field=value. `datum add` keeps a name that stands \
                 alone"
            }
        };
        let mut refused = json!({ "cause": "not-understood", "message": message });
        if self.starts.is_some() {
            refused["message"] = format!("{message}. {NOW_SINCE}").into();
            let why = names.held(thing).err().filter(|_| pair(thing).is_none());
            let why = why.and_then(gone_options::why_none);
            gone_options::besides(&mut refused, why.map(|why| (thing.to_owned(), why)));
        }
        Ok(Stop::misread(refused, Told::Commands(offered, self.view.clone())))
    }

    fn understood(&self) -> Result<(), Stop> {
        if self.pairs.iter().any(|word| !word.contains('=')) {
            let message = "each word after what the facts are about is field=value. A value with spaces needs quotes";
            let refused = json!({ "cause": "not-understood", "message": message });
            let offered = self.typed(&self.thing, &joined(&self.pairs));
            return Err(Stop::misread(refused, Told::Commands(vec![offered], self.view.clone())));
        }
        if self
            .pairs
            .iter()
            .any(|word| pair(word).is_none_or(|(field, _)| field.trim().is_empty()))
        {
            return Err(Stop::refused("not-named", "a field needs a text"));
        }
        if self.starts.is_some() && !self.pairs.is_empty() {
            let refused = json!({ "cause": "not-understood", "message": NOW_SINCE });
            let offered = self.typed(&self.thing, &self.pairs);
            return Err(Stop::misread(refused, Told::Commands(vec![offered], self.view.clone())));
        }
        Ok(())
    }

    fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let beside = WordBeside::all_of(&self.pairs, &names, || names.datum(&self.thing).ok());
        self.add(cli, &names, &beside).map_err(|stop| {
            let thing = names.datum(&self.thing).ok();
            word_beside::refused(&beside, &names, thing.as_deref(), stop)
        })
    }

    fn add(&self, cli: &Cli<'_>, names: &Names<'_>, beside: &[WordBeside]) -> Result<(), Stop> {
        let view = names.view()?.to_owned();
        let by = names.person(&self.by)?;
        if self.pairs.is_empty() {
            return Err(self.about_nothing(names, names.held(&self.thing).is_ok())?);
        }
        let thing = match names.datum(&self.thing) {
            Ok(thing) => thing,
            // A `field=value` in the place of what the facts are about.
            Err(_) if pair(&self.thing).is_some() && names.having(&self.thing, true)?.is_empty() => {
                return Err(self.about_nothing(names, false)?)
            }
            Err(stop) => return Err(stop),
        };
        all_named(names, &self.pairs, &|pairs| self.typed(&self.thing, pairs))?;
        // Each link leads somewhere before anything else is told, so that what is offered then can be done.
        let checked = |pairs: &[String]| -> Result<Facts, Stop> {
            let because = names.datums(&self.because)?;
            let since = self.since().map(|since| start(names, since)).transpose()?;
            let again = |from: &[String]| self.typed_from(&self.thing, &self.pairs, from);
            let from = sources(names, &self.derived_from, &again)?;
            Facts::read(names, &thing, pairs, Reasons { because, from }, since)
        };
        links::all_lead(
            names,
            &self.pairs,
            Reads::Pairs,
            &self.by,
            &|pairs| self.typed(&self.thing, pairs),
            &|pairs| checked(pairs).and_then(|facts| facts.build(names)).is_ok(),
        )?;
        let facts = checked(&self.pairs)?;
        // Another command may make a field between looking and capturing. Then it is used.
        let mut tries = 0;
        loop {
            tries += 1;
            let built = facts.build(names)?;
            let notes = built.notes(cli, names)?;
            let capture = json!({ "do": "capture", "by": by, "datums": built.datums, "unless": built.unless, "view": names.view_if_any() });
            let mut answer = match names.ask(&capture) {
                Ok(answer) => answer,
                Err(Stop::Refused(refused)) if refused["cause"] == "already-there" && tries < 3 => continue,
                Err(stop) => return Err(stop),
            };
            return self.tell(cli, names, &view, &thing, &mut answer, &facts, &built, (notes, beside));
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
        facts: &Facts,
        built: &Built,
        (mut notes, beside): (Vec<String>, &[WordBeside]),
    ) -> Result<(), Stop> {
        let (fields, new) = (&built.fields, &built.new);
        let mut steps = cli.out.steps();
        let mut lead = vec![];
        let kept = built.kept(facts, answer);
        let ids: Vec<Value> = kept.iter().map(|one| one.fact.clone().into()).collect();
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
            steps.command(&history_of(&said, text, &Value::Null), Some(view));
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
            let of: Vec<String> = holds.iter().map(|(text, _)| (*text).clone()).collect();
            let rows = said_by(cli, names, holds.into_iter().map(|(_, one)| one).collect())?;
            let rows: Vec<Value> = rows
                .into_iter()
                .zip(of)
                .map(|(row, field)| {
                    let mut told = json!({ "field": field });
                    for column in ["value", "links_to", "by", "fact"] {
                        if let Some(cell) = row.get(column) {
                            told[column] = cell.clone();
                        }
                    }
                    told
                })
                .collect();
            cut(cli, &mut lead, ["holds", "holds_count"], &rows);
            answer["holds"] = rows.into();
        }
        // The offered commands that take no cause, where one was typed.
        let lost_cause = RefCell::new(BTreeSet::new());
        let ends = |words: Vec<Word>| {
            if let (Some(verb), false) = (words.get(1).filter(|verb| *verb != "add"), self.because.is_empty()) {
                lost_cause.borrow_mut().insert(format!("fact {verb}"));
            }
            self.with_options(words, &self.derived_from)
        };
        links::tell(cli, names, &kept, &ends, &mut lead, answer, &mut steps)?;
        let (said, offered) = word_beside::told(beside, names, thing, &ends)?;
        notes.extend(said);
        for words in offered {
            steps.command(&words, Some(view));
        }
        cli.tell_entered(names, &mut lead, answer);
        if !notes.is_empty() {
            add_note(&mut lead, answer, &notes.join(". "));
        }
        // JSON offers nothing, so it is only beside what is offered.
        let lost: Vec<String> = lost_cause
            .take()
            .iter()
            .map(|command| takes_no(command, "--because"))
            .collect();
        if !lost.is_empty() {
            add_note(&mut lead, &mut answer.clone(), &lost.join(". "));
        }
        cli.tell_taken_out(names, (&[thing], &self.by), &mut lead, answer, &mut steps);
        built.lead_to_others(names, answer, &mut steps);
        cli.told_apart(answer, &lead, steps);
        Ok(())
    }
}

/// Facts about one thing, as they were typed.
pub struct Facts {
    /// The identity of the thing, or `#it` for one that the same capture makes.
    thing: String,
    /// Each field, its value as typed, and what that means.
    pairs: Vec<(String, String, Meant)>,
    reasons: Reasons,
    since: Option<(Option<String>, String)>,
}

/// Why facts are said: the datums that are why, and those that they were worked out from.
#[derive(Default)]
pub struct Reasons {
    pub because: Vec<String>,
    pub from: Vec<String>,
}

/// The datums that say the facts, and the fields that they are in.
#[derive(Default)]
pub struct Built {
    pub datums: Vec<Value>,
    /// What must find nothing, so that two commands at once make no field twice.
    pub unless: Vec<Value>,
    /// The key of each fact.
    keys: Vec<String>,
    /// The field of each fact, as an identity or a key.
    of: Vec<String>,
    /// Each field of the command once: how it was typed, and its identity or the key of the new one.
    fields: Vec<(String, String)>,
    /// The new fields: the text without case, as typed, and the key.
    new: Vec<(String, String, String)>,
}

impl Facts {
    /// Reads words that are all `field=value`, and refuses one that can be read two ways.
    pub fn read(
        names: &Names<'_>,
        thing: &str,
        pairs: &[String],
        reasons: Reasons,
        since: Option<(Option<String>, String)>,
    ) -> Result<Self, Stop> {
        for word in pairs {
            one_field(names, word)?;
        }
        let mut read = vec![];
        for word in pairs {
            let (field, value) = pair(word).unwrap_or_default();
            // A link that leads nowhere was refused before.
            let meant = links::meant(names, None, value)?.unwrap_or(Meant::Holds(value.into()));
            read.push((field.to_owned(), value.to_owned(), meant));
        }
        Ok(Facts {
            thing: thing.into(),
            pairs: read,
            reasons,
            since,
        })
    }

    pub fn build(&self, names: &Names<'_>) -> Result<Built, Stop> {
        let mut built = Built::default();
        if let Some((Some(date), _)) = &self.since {
            built.datums.push(json!({ "key": "since", "content": date }));
        }
        for (at, (text, _, meant)) in self.pairs.iter().enumerate() {
            let field = match names.field_if_any(text)? {
                Some(id) => id,
                None => built.new_field(names, text)?,
            };
            let mut connects = Map::new();
            connects.insert("subject".into(), self.thing.clone().into());
            connects.insert("field".into(), field.clone().into());
            // It is one more value, so it ends none that is there.
            connects.insert("added_beside".into(), field.clone().into());
            for (role, all) in [("because", &self.reasons.because), ("derived_from", &self.reasons.from)] {
                if !all.is_empty() {
                    connects.insert(role.into(), all.clone().into());
                }
            }
            if let Some((date, point)) = &self.since {
                let point = if date.is_some() { "#since" } else { point };
                connects.insert("starts_at".into(), point.into());
            }
            let key = match at {
                0 => "fact".to_owned(),
                at => format!("fact{}", at + 1),
            };
            let mut fact = json!({ "key": key, "connects": connects });
            meant.put(&mut fact);
            if let ("dna:name", Some(name)) = (field.as_str(), fact["content"].as_str()) {
                can_be_given(name)?;
            }
            built.datums.push(fact);
            built.keys.push(key);
            built.of.push(field.clone());
            if !built.fields.iter().any(|(_, known)| *known == field) {
                built.fields.push((text.clone(), field));
            }
        }
        Ok(built)
    }
}

impl Built {
    /// Makes a field that is not there, once for each text without case, and gives its key.
    pub(super) fn new_field(&mut self, names: &Names<'_>, text: &str) -> Result<String, Stop> {
        can_be_given(text)?;
        if let Some((_, _, key)) = self.new.iter().find(|(folded, ..)| *folded == caseless(text)) {
            return Ok(format!("#{key}"));
        }
        let key = match self.new.len() {
            0 => "field".to_owned(),
            many => format!("field{}", many + 1),
        };
        let alias = format!("field:{text}");
        self.datums.push(json!({ "key": key, "content": text }));
        self.datums
            .push(json!({ "key": format!("alias of {key}"), "content": alias }));
        let connects = json!({ "alias": format!("#alias of {key}"), "of": format!("#{key}") });
        self.datums.push(json!({ "connects": connects }));
        self.unless
            .push(json!({ "do": "alias", "alias": alias, "any_case": true, "asked": names.now()? }));
        self.new
            .push((caseless(text).into_owned(), text.to_owned(), key.clone()));
        Ok(format!("#{key}"))
    }

    /// Says of each new field that its text is also an alias of a datum that is no field.
    pub fn notes(&self, cli: &Cli<'_>, names: &Names<'_>) -> Result<Vec<String>, Stop> {
        let mut notes = vec![];
        for (_, text, _) in &self.new {
            let other = match names.alias(text)? {
                exact if exact.is_empty() => names.alias_in_any_case(text)?,
                exact => exact,
            };
            if !other.is_empty() {
                notes.push(format!(
                    "a new field was made. {text:?} is also an alias of {}, which is no field",
                    cli.labels(names, &other)?
                ));
            }
        }
        Ok(notes)
    }

    /// Where a field was made and the view has another, offers the list of them (reach#R1338).
    pub fn lead_to_others(&self, names: &Names<'_>, answer: &Value, steps: &mut steps::Steps<'_>) {
        let made = self.new.iter().filter_map(|(.., key)| answer["keys"][key].as_str());
        let made: Vec<String> = made.map(Into::into).collect();
        if !made.is_empty() && fields::has_other(names, &made) {
            steps.offer(&["field", "list"], names.view_if_any());
        }
    }

    /// The facts as they were captured.
    pub fn kept<'t>(&'t self, facts: &'t Facts, answer: &Value) -> Vec<Kept<'t>> {
        let each = facts.pairs.iter().zip(&self.keys).zip(&self.of);
        each.map(|(((field, typed, meant), key), of)| Kept {
            field,
            field_id: (!of.starts_with('#')).then_some(of.as_str()),
            typed,
            meant,
            fact: answer["keys"][key].as_str().unwrap_or_default().to_owned(),
        })
        .collect()
    }
}

/// How many of the rows are shown.
fn shown(cli: &Cli<'_>, count: usize) -> usize {
    count.min(cli.out.rows())
}

/// Tells the first rows, and how many there are when there are more.
fn cut<'a>(cli: &Cli<'_>, lead: &mut Vec<(&'a str, Value)>, [name, of]: [&'a str; 2], rows: &[Value]) {
    let most = shown(cli, rows.len());
    if most < rows.len() {
        lead.push((of, rows.len().into()));
    }
    lead.push((name, rows[..most].to_vec().into()));
}

/// Says what a start can be, when what was typed is none.
fn no_start(stop: Stop, since: &str) -> Stop {
    stop.map_refused(|refused| match refused["cause"] == "not-an-identity" {
        true => Stop::refused(
            "not-a-date",
            format!(
                "{since:?} is not a date or a point on a timeline. Write a date as 2025-03-01, or name a point by its \
                 identity"
            ),
        ),
        false => Stop::Refused(refused),
    })
}

/// The start of a new fact: the text of a date for which a datum is made, or the identity of a point that is there.
fn start(names: &Names<'_>, starts: &str) -> Result<(Option<String>, String), Stop> {
    // DNA knows what a date and a point are. It refuses the question when this is neither.
    let mut asked = names.now()?;
    asked["at"] = starts.into();
    names
        .ask(&json!({ "do": "alias", "alias": "", "asked": asked }))
        .map_err(|stop| no_start(stop, starts))?;
    Ok(match is_identity(starts) || names.word(starts)?.is_some() {
        true => (None, starts.into()),
        false => (Some(starts.into()), "#since".into()),
    })
}

/// A datum as it was captured, when it is a fact.
pub fn fact(names: &Names<'_>, id: &str) -> Result<Option<Value>, Stop> {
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
    let scope = scope_of(&replaced_by(names, datum)?);
    let state = state_of(names, thing, field, &scope, &[id])?;
    let (mut held, ..) = held_in(names, thing, field, &scope)?;
    if held.iter().any(|one| one["fact"] == id) {
        return Ok(());
    }
    let mut at = state["others"][0].clone();
    if !at.is_null() {
        let is_none = |name: &str| at[name].as_array().is_none_or(Vec::is_empty);
        let is_unplaced = state["unplaced"]
            .as_array()
            .is_some_and(|all| all.iter().any(|one| one == id));
        // One that starts later, or has no place on a timeline, holds nothing now and still stands.
        if ["corrected_by", "removed_by", "ended_by"].into_iter().all(is_none)
            && (is_unplaced || at["starts_later"] == true)
        {
            return Ok(());
        }
    }
    // What was said in its place, which can start later too.
    while let Some(next) = at["corrected_by"][0].as_str() {
        at = state_of(names, thing, field, &scope, &[next])?["others"][0].clone();
    }
    if !at.is_null() && at["id"] != id && at["removed_by"][0].is_null() {
        held.push(row_of(&at));
    }
    let message = format!("{id} holds no longer: it was changed, corrected, or removed, or it ended");
    let lines = held
        .iter()
        .filter_map(|one| one["fact"].as_str())
        .map(typed)
        .collect::<Vec<_>>();
    let lines = match lines.is_empty() {
        true => vec![history_of(thing, field, &scope)],
        false => lines,
    };
    let facts = said_by(cli, names, held)?;
    let refused = json!({ "cause": "not-holding", "message": message, "facts": facts });
    Err(Stop::offered(
        refused,
        Told::Commands(lines, names.view_if_any().map(Into::into)),
    ))
}

/// Refuses a word in the place of one fact, which is none.
fn no_fact_named(id: &str, offered: Vec<Word>, view: &str) -> Stop {
    let message = format!("{id:?} is no fact. To name what it holds, give the field too");
    let refused = json!({ "cause": "not-a-fact", "message": message });
    Stop::offered(refused, Told::Commands(vec![offered], Some(view.into())))
}

/// Refuses one value of several that hold, listing each.
pub(super) fn several(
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
        Told::Commands(lines, names.view_if_any().map(Into::into)),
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
        Told::Commands(vec![offered], names.view_if_any().map(Into::into)),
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
            (Some(fact), [value]) if pairs => words.extend(written(&[fact, &as_value(value)])),
            (Some(fact), []) if *verb == "remove" => words.extend(written(&[fact])),
            (None, [thing, field, value]) if pairs && !field.contains('=') => {
                words.extend(written(&[thing, &format!("{field}={value}")]));
            }
            (None, [thing, field]) if *verb == "remove" => words.extend(written(&[thing, field])),
            (None, [thing, field]) if *verb == "show" => {
                words.extend(written(&[thing, field]));
                words.extend(command(&["--history"]));
            }
            _ => continue,
        }
        // Only `change` and `correct` take a start.
        if let Some(starts) = typed.starts.filter(|_| pairs) {
            words.extend(command(&["--since", starts]));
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
    /// `drop-replaced` of 0.1.0: no command can set the schema that it needs, so only a program asks for it, and there is no
    /// command to offer.
    pub fn dropped() -> Stop {
        Stop::NotUnderstood(
            "`fact drop-replaced` is gone: no command can set the schema that allows a drop. A program asks for it with \
             the request `drop`"
                .into(),
        )
    }

    /// `old` is the command of 0.1.0, by its name.
    pub fn told(&self, old: &str, names: Option<&Names<'_>>) -> Stop {
        // One word alone can be the new value.
        let thing = self.words.first().filter(|_| self.fact.is_none());
        let thing = thing.filter(|_| old != "fact edit" || self.words.len() > 1);
        saying_why(names, thing.map_or(&[], std::slice::from_ref));
        let verbs = match old {
            "fact edit" => verbs_of(self.meaning.as_deref()),
            "fact withdraw" => &["remove"],
            _ => &["show"],
        };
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
    /// The start that was typed, under either name.
    fn since(&self) -> Option<&str> {
        self.since.as_deref().or(self.starts.as_deref())
    }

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
        // Words that cannot be read are told first, with the option of today.
        let rest = &self.words[1..];
        if self.starts.is_some() && (rest.len() == 1 || rest.iter().all(|word| pair(word).is_some())) {
            return Err(self.anew(verb, NOW_SINCE.into()));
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
        self.typed_from(verb, words, &self.derived_from)
    }

    fn typed_from(&self, verb: &str, words: &[&str], from: &[String]) -> Vec<Word> {
        let mut all = command(&["fact", verb]);
        all.extend(written(words));
        self.with_options(all, from)
    }

    fn with_options(&self, mut words: Vec<Word>, from: &[String]) -> Vec<Word> {
        if let Some(since) = self.since() {
            words.extend(command(&["--since", since]));
        }
        with_by(with_sources(words, from), &self.by)
    }

    fn run(&self, cli: &Cli<'_>, verb: &'static str) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let beside = WordBeside::all_of(&self.words[1..], &names, || names.changed(&self.words[0]).ok());
        self.change(cli, verb, &names).map_err(|stop| {
            let stop = elsewhere(&names, stop, None, &|target| {
                let words = std::iter::once(target).chain(self.words[1..].iter().map(String::as_str));
                self.typed(verb, &words.collect::<Vec<_>>())
            });
            let thing = names.changed(&self.words[0]).ok();
            word_beside::refused(&beside, &names, thing.as_deref(), stop)
        })
    }

    fn change(&self, cli: &Cli<'_>, verb: &'static str, names: &Names<'_>) -> Result<(), Stop> {
        let by = names.person(&self.by)?;
        // Only the service would say it else, so an offer could not be known to be refused.
        if let Some(since) = self.since() {
            start(names, since)?;
        }
        let (target, rest) = (self.words[0].as_str(), &self.words[1..]);
        match rest {
            [value] if !value.contains('=') || value.starts_with('=') => {
                let value = value.strip_prefix('=').unwrap_or(value);
                self.one(cli, verb, names, &by, target, value)
            }
            all if all.iter().all(|word| pair(word).is_some()) => self.fields(cli, verb, names, &by, target, all),
            all => {
                let id = names.changed(target)?;
                let offered = match fact(names, &id)? {
                    Some(_) => self.typed(verb, &[target, &as_value(&all.join(" "))]),
                    None => {
                        let mut offered = command(&["fact", verb]);
                        offered.push(steps::written(target));
                        offered.extend(joined(all).iter().map(|word| steps::written(word)));
                        self.ended(offered)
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
        verb: &'static str,
        names: &Names<'_>,
        by: &str,
        target: &str,
        value: &str,
    ) -> Result<(), Stop> {
        let view = names.view()?.to_owned();
        let id = names.changed(target)?;
        let Some(datum) = fact(names, &id)? else {
            let value = &links::settled(names, &[value.to_owned()], Reads::Value(""))?[0];
            let offered = self.typed(verb, &[target, &format!("{FIELD}={value}")]);
            return Err(no_fact_named(target, offered, &view));
        };
        let thing = first(&datum, "subject").unwrap_or_default().to_owned();
        let field = first(&datum, "field").unwrap_or_default().to_owned();
        if let Some(why) = why_no_fact(&field) {
            let value = &links::settled(names, &[value.to_owned()], Reads::Value(&field))?[0];
            let refused = json!({ "cause": "takes-no-fact", "message": why });
            // It is offered as a fact in the field of the person, as every such command is.
            let offered = self.typed(verb, &[target, &as_value(value)]);
            return Err(Stop::offered(refused, Told::Commands(vec![offered], Some(view))));
        }
        let stands = |value: &str| {
            still_holds(cli, names, &id, &datum, &|other| {
                self.typed(verb, &[other, &as_value(value)])
            })
        };
        links::all_lead(
            names,
            &[value.to_owned()],
            Reads::Value(&field),
            &self.by,
            &|values| self.typed(verb, &[target, &as_value(&values[0])]),
            &|values| stands(&values[0]).is_ok() && self.can_start(names),
        )?;
        stands(value)?;
        let edits = [Edit::read(names, &id, value, &field, None)?];
        let was = row_of(&datum);
        let scope = scope_of(&replaced_by(names, &datum)?);
        // One that is planned can end what holds now, when it is moved up.
        let held = held_in(names, &thing, &field, &scope)?.0;
        let beside = match held.iter().any(|one| one["fact"] == was["fact"]) {
            true => None,
            false => Some(Beside {
                thing: thing.clone(),
                field: field.clone(),
                scope: scope.clone(),
                held,
            }),
        };
        let about = [
            ("about", cli.labels(names, std::slice::from_ref(&thing))?.into()),
            ("field", cli.labels(names, std::slice::from_ref(&field))?.into()),
        ];
        let history = vec![(thing, names.typed(&field), scope)];
        self.edit(
            cli,
            verb,
            names,
            by,
            &edits,
            (vec![was], beside),
            &about,
            history,
            vec![],
        )
    }

    /// A command with the start, the sources, and the author that were typed.
    fn ended(&self, mut words: Vec<Word>) -> Vec<Word> {
        if let Some(since) = self.since() {
            words.extend(command(&["--since", since]));
        }
        with_by(with_sources(words, &self.derived_from), &self.by)
    }

    /// Whether the start that was typed is one.
    fn can_start(&self, names: &Names<'_>) -> bool {
        self.since().is_none_or(|since| start(names, since).is_ok())
    }

    /// The new values of fields of a thing, all or none.
    fn fields(
        &self,
        cli: &Cli<'_>,
        verb: &'static str,
        names: &Names<'_>,
        by: &str,
        target: &str,
        pairs: &[String],
    ) -> Result<(), Stop> {
        let held = names.changed(target)?;
        // Facts can be said about a fact. A word with `=` after one fact can also be its new value.
        if let [word] = pairs {
            if let Some(datum) = fact(names, &held)? {
                return Err(self.two_readings(cli, names, verb, target, word, &held, &datum)?);
            }
        }
        let typed = |pairs: &[String]| {
            let words: Vec<&str> = std::iter::once(target)
                .chain(pairs.iter().map(String::as_str))
                .collect();
            self.typed(verb, &words)
        };
        all_named(names, pairs, &typed)?;
        links::all_lead(names, pairs, Reads::Pairs, &self.by, &typed, &|pairs| {
            self.chosen(cli, verb, names, target, &held, pairs).is_ok() && self.can_start(names)
        })?;
        let chosen = self.chosen(cli, verb, names, target, &held, pairs)?;
        let history = pairs.iter().map(|word| {
            let (text, _) = pair(word).unwrap_or_default();
            (held.clone(), text.to_owned(), Value::Null)
        });
        let history = history.collect();
        self.edit(
            cli,
            verb,
            names,
            by,
            &chosen.edits,
            (chosen.was, None),
            &[],
            history,
            chosen.folded,
        )
    }

    /// Refuses a word with `=` after one fact, and offers each reading of it that can be done.
    #[allow(clippy::too_many_arguments)]
    fn two_readings(
        &self,
        cli: &Cli<'_>,
        names: &Names<'_>,
        verb: &'static str,
        target: &str,
        word: &str,
        held: &str,
        datum: &Value,
    ) -> Result<Stop, Stop> {
        let view = names.view()?.to_owned();
        let (field, _) = pair(word).unwrap_or_default();
        let of = first(datum, "field").unwrap_or_default();
        let mut lines = vec![];
        // The fact itself may have been changed or removed since.
        if still_holds(cli, names, held, datum, &|_| vec![]).is_ok() {
            let value = &links::settled(names, &[word.to_owned()], Reads::Value(of))?[0];
            lines.push(self.typed(verb, &[target, &as_value(value)]));
        }
        if let Some(field) = names.field_if_any(field)? {
            if let [one] = holding(names, held, &field)?.as_slice() {
                let id = one["fact"].as_str().unwrap_or_default();
                let word = &links::settled(names, &[word.to_owned()], Reads::Pairs)?[0];
                let (_, value) = pair(word).unwrap_or_default();
                lines.push(self.typed(verb, &[id, &as_value(value)]));
            }
        }
        let message = format!(
            "{target:?} is a fact, so {word:?} can be its new value or a field of it. Write the value as '={word}', or \
             name the fact of the field"
        );
        let refused = json!({ "cause": "two-readings", "message": message });
        Ok(Stop::offered(refused, Told::Commands(lines, Some(view))))
    }

    /// The one fact of each field that a command names, with its new value. It refuses what cannot be edited so.
    fn chosen(
        &self,
        cli: &Cli<'_>,
        verb: &'static str,
        names: &Names<'_>,
        target: &str,
        held: &str,
        pairs: &[String],
    ) -> Result<Chosen, Stop> {
        let view = names.view()?.to_owned();
        for word in pairs {
            one_field(names, word)?;
        }
        let mut found = vec![];
        let mut missing = vec![];
        for word in pairs {
            let (text, value) = pair(word).unwrap_or_default();
            let field = names.field_if_any(text)?;
            let facts = match &field {
                Some(field) => holding(names, held, field)?,
                None => vec![],
            };
            match facts.is_empty() {
                true => missing.push(text),
                false => found.push((text, value, field.unwrap_or_default(), facts)),
            }
        }
        if let Some(text) = missing.first() {
            let message = format!("no fact holds now in {text:?} for {target:?}");
            // Each `field=value` is offered by what its field holds.
            let mut words = vec![target];
            words.extend(pairs.iter().map(String::as_str));
            let lines = vec![self.typed(verb, &words)];
            return Err(word_beside::nothing_held(message, lines, view));
        }
        let mut chosen = Chosen {
            edits: vec![],
            was: vec![],
            folded: vec![],
        };
        for (text, value, field, facts) in found {
            let typed = |id: &str| self.typed(verb, &[id, &as_value(value)]);
            // One fact takes one value, so what is offered has none of the others.
            let others = || {
                let others = pairs.iter().filter(|word| pair(word) != Some((text, value)));
                is_left_out(&others.cloned().collect::<Vec<_>>())
            };
            let [one] = facts.as_slice() else {
                return Err(saying(several(cli, names, (target, text), facts, &typed)?, others()));
            };
            let id = one["fact"].as_str().unwrap_or_default().to_owned();
            only_named(names, (target, text), &id, held, typed(&id)).map_err(|stop| saying(stop, others()))?;
            if chosen.edits.iter().any(|known| known.fact == id) {
                let message = format!("{text:?} names a fact that this command changes already. Give each field once");
                return Err(Stop::refused("twice", message));
            }
            if names.was_folded(&field) && !chosen.folded.contains(&field) {
                chosen.folded.push(field.clone());
            }
            chosen.edits.push(Edit::read(names, &id, value, &field, Some(text))?);
            chosen.was.push(one.clone());
        }
        Ok(chosen)
    }

    /// Asks for the edits, and tells what was changed.
    #[allow(clippy::too_many_arguments)]
    fn edit(
        &self,
        cli: &Cli<'_>,
        verb: &'static str,
        names: &Names<'_>,
        by: &str,
        edits: &[Edit],
        (mut was, beside): (Vec<Value>, Option<Beside>),
        about: &[(&str, Value)],
        history: Vec<(String, String, Value)>,
        folded: Vec<String>,
    ) -> Result<(), Stop> {
        let view = names.view()?.to_owned();
        let words: Vec<&str> = self.words.iter().map(String::as_str).collect();
        let from = sources(names, &self.derived_from, &|from| self.typed_from(verb, &words, from))?;
        let meaning = match verb {
            "correct" => "recorded_wrongly",
            _ => "happened",
        };
        let mut request = json!({
            "do": "edit", "fact": edits[0].fact, "by": by, "meaning": meaning, "starts": self.since(), "view": view,
        });
        edits[0].meant.put_edit(&mut request);
        if !from.is_empty() {
            request["derived_from"] = from.into();
        }
        if edits.len() > 1 {
            let also = edits[1..].iter().map(|edit| {
                let mut one = json!({ "fact": edit.fact });
                edit.meant.put_edit(&mut one);
                one
            });
            request["also"] = also.collect::<Vec<_>>().into();
        }
        let mut answer = names.ask(&request).map_err(|stop| {
            let stop = match self.since() {
                Some(since) => no_start(stop, since),
                None => stop,
            };
            stop.map_refused(|refused| match refused["cause"].as_str() {
                Some("removed") => Stop::refused(
                    "not-holding",
                    "the fact was removed while this command ran. Nothing was recorded",
                ),
                // Those that had ended were refused before, so this one is the fact that is changed.
                Some("source-ended") => {
                    let message = "a text is not derived from the fact that it takes the place of";
                    let refused = json!({ "cause": "source-ended", "message": message });
                    let offered = self.typed_from(verb, &words, &[]);
                    Stop::offered(refused, Told::Commands(vec![offered], Some(view.clone())))
                }
                _ => refused.into(),
            })
        })?;
        let mut steps = cli.out.steps();
        let thing = history.first().map(|(thing, ..)| thing.clone());
        for (thing, field, scope) in history {
            // The edit can change the name that the thing was typed by.
            steps.command(&history_of(&names.said(&thing), &field, &scope), Some(&view));
        }
        match folded.as_slice() {
            [] => {}
            [used] => answer["field"] = used.as_str().into(),
            all => answer["used_fields"] = all.to_vec().into(),
        }
        // The new facts, in the order of the edits.
        let made =
            std::iter::once(answer["fact"].clone()).chain(answer["also"].as_array().cloned().unwrap_or_default());
        let kept: Vec<Kept<'_>> = edits
            .iter()
            .zip(made)
            .map(|(edit, made)| Kept {
                field: &edit.field,
                field_id: Some(&edit.field_id),
                typed: &edit.typed,
                meant: &edit.meant,
                fact: made.as_str().unwrap_or_default().to_owned(),
            })
            .collect();
        let mut linked = vec![];
        let ends = |words| self.with_options(words, &self.derived_from);
        links::tell(cli, names, &kept, &ends, &mut linked, &mut answer, &mut steps)?;
        cli.tell_entered(names, &mut linked, &mut answer);
        let things: Vec<&str> = thing.as_deref().into_iter().collect();
        cli.tell_taken_out(names, (&things, &self.by), &mut linked, &mut answer, &mut steps);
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
        if let Some(beside) = beside {
            was.extend(beside.ended_by(names, &answer["fact"])?);
        }
        told.put("was", said_by(cli, names, was)?);
        if let Some(moved) = answer["sources_moved"].as_array() {
            let rows = moved.iter().flat_map(|one| {
                let now = one["now"].as_array().into_iter().flatten();
                now.map(|now| json!({ "datum": one["datum"], "now": now }))
            });
            told.put("sources_moved", rows.collect::<Vec<_>>());
        }
        if let Some(gone) = answer.get("sources_left_out") {
            told.put("sources_left_out", gone.clone());
        }
        for (name, rows) in linked {
            told.put(name, rows);
        }
        told.put("point", answer["point"].clone());
        cli.out.shown(told);
        Ok(())
    }
}

/// What held in a field beside a planned fact, before that one was given a new value.
struct Beside {
    thing: String,
    field: String,
    scope: Value,
    held: Vec<Value>,
}

impl Beside {
    /// Those of them that a new fact ended.
    fn ended_by(self, names: &Names<'_>, fact: &Value) -> Result<Vec<Value>, Stop> {
        if self.held.is_empty() {
            return Ok(vec![]);
        }
        let held: Vec<&str> = self.held.iter().filter_map(|one| one["fact"].as_str()).collect();
        let state = state_of(names, &self.thing, &self.field, &self.scope, &held)?;
        let is_by = |one: &&Value| one["ended_by"].as_array().is_some_and(|by| by.contains(fact));
        let others = state["others"].as_array().into_iter().flatten().filter(is_by);
        let ended: Vec<&Value> = others.map(|one| &one["id"]).collect();
        let mut held = self.held;
        held.retain(|one| ended.contains(&&one["fact"]));
        Ok(held)
    }
}

/// A new value for one fact.
struct Edit {
    fact: String,
    typed: String,
    meant: Meant,
    /// How the field is shown, and its identity.
    field: String,
    field_id: String,
}

impl Edit {
    fn read(names: &Names<'_>, fact: &str, value: &str, field_id: &str, field: Option<&str>) -> Result<Self, Stop> {
        Ok(Edit {
            fact: fact.into(),
            typed: value.into(),
            // A link that leads nowhere was refused before.
            meant: links::meant(names, None, value)?.unwrap_or(Meant::Holds(value.into())),
            field: match field {
                Some(field) => field.into(),
                None => names.called_field(field_id)?,
            },
            field_id: field_id.into(),
        })
    }
}

/// The facts that a command with fields edits, what they were, and the fields that were found by case.
struct Chosen {
    edits: Vec<Edit>,
    was: Vec<Value>,
    folded: Vec<String>,
}

/// The other things and fields that a fact is about, beside this thing and one field.
pub(super) fn also_about(names: &Names<'_>, fact: &str, thing: &str) -> Result<Vec<String>, Stop> {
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

/// A thing that is not in the view in use, with what can be done with it in each view that has it. `typed` makes the
/// command for the thing named so. Where it takes a `field` that holds nothing there, the thing is shown.
fn elsewhere(names: &Names<'_>, stop: Stop, field: Option<&str>, typed: &dyn Fn(&str) -> Vec<Word>) -> Stop {
    let (refused, text, each) = match stop {
        Stop::Offered(refused, next) => match *next {
            Told::Elsewhere(text, each) => (refused, text, each),
            other => return Stop::offered(refused, other),
        },
        other => return other,
    };
    let field = field.map(|field| names.field_if_any(field).ok().flatten().unwrap_or_default());
    let commands = each.into_iter().map(|(id, views)| {
        let view = match views.as_slice() {
            [] => names.view_if_any(),
            [one] => Some(one.as_str()),
            _ => None,
        };
        let there = view.map_or_else(|| names.of_whole_store(), |view| names.within(view));
        // Its identity is taken in every view.
        let target = if views.is_empty() { &id } else { &text };
        let holds = |field: &String| holding(&there, &id, field).is_ok_and(|held| !held.is_empty());
        let words = match field.as_ref().is_none_or(holds) {
            true => typed(target),
            false => [command(&["datum", "show"]), written(&[target])].concat(),
        };
        let view = view.map_or(VIEW.into(), steps::written);
        [words, vec!["--view".into(), view]].concat()
    });
    Stop::offered(refused, Told::Commands(commands.collect(), None))
}

impl Remove {
    /// The removal of one fact, as `datum remove` asks for it.
    pub fn one(fact: &str, by: &str, view: Option<String>) -> Self {
        Remove {
            words: vec![fact.into()],
            by: by.into(),
            view,
            fact: None,
        }
    }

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
        all.extend(written(words));
        with_by(all, &self.by)
    }

    pub fn run(&self, cli: &Cli<'_>) -> Result<(), Stop> {
        let names = cli.names(self.view.as_deref());
        let thing = || names.changed(&self.words[0]).ok();
        let beside = self
            .words
            .get(1)
            .and_then(|text| WordBeside::of_thing(text, &names, thing));
        let beside: Vec<WordBeside> = beside.into_iter().collect();
        self.remove(cli, &names, &beside).map_err(|stop| {
            let stop = elsewhere(&names, stop, self.words.get(1).map(String::as_str), &|target| {
                let words = std::iter::once(target).chain(self.words[1..].iter().map(String::as_str));
                self.typed(&words.collect::<Vec<_>>())
            });
            let thing = names.changed(&self.words[0]).ok();
            word_beside::refused(&beside, &names, thing.as_deref(), stop)
        })
    }

    fn remove(&self, cli: &Cli<'_>, names: &Names<'_>, beside: &[WordBeside]) -> Result<(), Stop> {
        let by = names.person(&self.by)?;
        let view = names.view()?.to_owned();
        let mut folded = None;
        let target = self.words[0].as_str();
        // The fact, what it is about, and how the next command names those.
        let (id, datum, thing, field) = match self.words.get(1) {
            None => {
                let id = names.changed(target)?;
                let Some(datum) = fact(names, &id)? else {
                    let mut offered = command(&["fact", "remove"]);
                    offered.push(steps::written(target));
                    offered.push(FIELD.into());
                    let offered = with_by(offered, &self.by);
                    return Err(no_fact_named(target, offered, &view));
                };
                still_holds(cli, names, &id, &datum, &|other| self.typed(&[other]))?;
                let thing = first(&datum, "subject").unwrap_or_default().to_owned();
                let field = first(&datum, "field").unwrap_or_default().to_owned();
                (id, datum, thing, field)
            }
            Some(text) => {
                let held = names.changed(target)?;
                // A value is not named: what holds is removed.
                if let Some((before, _)) = pair(text) {
                    if names.field_if_any(text)?.is_none() {
                        let message = format!("fact remove takes a field and no value, so not {text:?}");
                        let refused = json!({ "cause": "not-named", "message": message });
                        let offered = self.typed(&[target, before]);
                        return Err(Stop::offered(refused, Told::Commands(vec![offered], Some(view))));
                    }
                }
                // What the word of DNA holds is only shown, and never offered to be taken away.
                let shows = |mut lines: Vec<Vec<Word>>| {
                    lines.extend(beside.iter().map(|one| one.shows(&held)));
                    Told::Commands(lines, Some(view.clone()))
                };
                let field = match names.field_if_any(text)? {
                    None if !beside.is_empty() => {
                        let message = format!("there is no field {text:?}");
                        let refused = json!({ "cause": "not-named", "message": message });
                        return Err(Stop::offered(refused, shows(vec![])));
                    }
                    Some(field) => field,
                    None => names.field(text)?,
                };
                folded = names.was_folded(&field).then(|| field.clone());
                let mut facts = holding(names, &held, &field)?;
                if field == "dna:by" {
                    // Who recorded it is told by the recording, which nothing takes away (ask#R1330).
                    let mut said = vec![];
                    for one in facts {
                        let id = one["fact"].as_str().unwrap_or_default();
                        if fact(names, id)?.is_some() {
                            said.push(one);
                        }
                    }
                    facts = said;
                }
                let one = match facts.as_slice() {
                    [] if field == "dna:by" => {
                        let message = format!("DNA fills in {field:?} from the recording, which nothing takes away");
                        let refused = json!({ "cause": "no-fact", "message": message });
                        return Err(Stop::offered(
                            refused,
                            shows(vec![history_of(target, text, &Value::Null)]),
                        ));
                    }
                    [] => {
                        let message = format!("no fact holds now in {text:?} for {target:?}");
                        let refused = json!({ "cause": "no-fact", "message": message });
                        let history = history_of(target, text, &Value::Null);
                        return Err(Stop::offered(refused, shows(vec![history])));
                    }
                    [one] => one.clone(),
                    _ => return Err(several(cli, names, (target, text), facts, &|id| self.typed(&[id]))?),
                };
                let id = one["fact"].as_str().unwrap_or_default().to_owned();
                only_named(names, (target, text), &id, &held, self.typed(&[&id]))?;
                let datum = fact(names, &id)?.unwrap_or_default();
                (id, datum, held, text.clone())
            }
        };
        let field_id = first(&datum, "field").unwrap_or_default().to_owned();
        let thing_id = first(&datum, "subject").unwrap_or_default().to_owned();
        let chain = replaced_by(names, &datum)?;
        let scope = scope_of(&chain);
        can_end(names, &id, &thing_id, &field_id, &scope)?;
        let removal = json!([{ "connects": { "removes": id, "starts_at": "#recording" } }]);
        // Nobody else has corrected or removed it meanwhile, or changed it where a change ends it: a field read as
        // "current" is the only one that a fact leaves when another one follows it (ask#R217, ask#R218).
        let before = state(names, &thing_id, &field_id, &scope, "")?;
        let roles = match before["rule"] == "current" {
            true => &["replaces", "removes", "follows"][..],
            false => &["replaces", "removes"],
        };
        let asked = asked_in(names, &scope)?;
        let unless: Vec<Value> = roles
            .iter()
            .map(|role| json!({ "do": "connecting", "connects": [{ "role": role, "to": id }], "asked": asked }))
            .collect();
        let capture =
            json!({ "do": "capture", "by": by, "datums": removal, "unless": unless, "view": names.view_if_any() });
        let was = row_of(&datum);
        let mut answer = match names.ask(&capture) {
            Err(Stop::Refused(refused)) if refused["cause"] == "already-there" => {
                let message =
                    format!("{id} was changed, corrected, or removed while this command ran. Nothing was recorded");
                return Err(Stop::refused("not-holding", message));
            }
            answer => answer?,
        };
        let mut steps = cli.out.steps();
        let undo = answer["ids"][0].clone();
        if let Some(undo) = undo.as_str() {
            steps.command(&with_by(command(&["datum", "remove", undo]), &self.by), Some(&view));
        }
        answer["removal"] = undo.clone();
        // The fact that was removed can be the name that the thing was typed by.
        steps.command(
            &history_of(&names.said(&thing), &names.typed(&field), &scope),
            Some(&view),
        );
        let mut notes: Vec<String> = vec![];
        let mut lead = vec![("removed", said_by(cli, names, vec![was])?.into())];
        if self.words.len() == 1 {
            lead.push(("about", cli.labels(names, std::slice::from_ref(&thing))?.into()));
            lead.push(("field", cli.labels(names, std::slice::from_ref(&field))?.into()));
        }
        if let Some(used) = folded {
            lead.push(("field", cli.labels(names, std::slice::from_ref(&used))?.into()));
            answer["field"] = used.into();
        }
        lead.push(("removal", undo));
        // What stands beside the removed one stays.
        let (left, is_total, _) = held_in(names, &thing_id, &field_id, &scope)?;
        if !left.is_empty() && !is_total {
            notes.insert(0, "the field still holds what else was said".into());
            let left = said_by(cli, names, left)?;
            cut(cli, &mut lead, ["holds", "holds_count"], &left);
            answer["holds"] = left.into();
        }
        if !notes.is_empty() {
            add_note(&mut lead, &mut answer, &notes.join(". "));
        }
        // What is planned stands on its own, so it starts all the same.
        let planned = planned(names, &state(names, &thing_id, &field_id, &scope, "planned_too")?)?;
        if !planned.is_empty() {
            for one in &planned[..shown(cli, planned.len())] {
                let id = one["fact"].as_str().unwrap_or_default();
                steps.command(&self.typed(&[id]), Some(&view));
            }
            let planned = said_by(cli, names, planned)?;
            cut(cli, &mut lead, ["planned", "planned_count"], &planned);
            answer["planned"] = planned.into();
        }
        cli.tell_taken_out(names, (&[&thing_id], &self.by), &mut lead, &mut answer, &mut steps);
        cli.captured(&answer, &lead, steps);
        Ok(())
    }
}

/// The moment and the view of a question, in one scope, or in none for `null`.
fn asked_in(names: &Names<'_>, scope: &Value) -> Result<Value, Stop> {
    let mut asked = names.now()?;
    if !scope.is_null() {
        asked["scopes"] = json!([scope]);
    }
    Ok(asked)
}

/// What is said of some facts in the state of their field.
fn state_of(names: &Names<'_>, thing: &str, field: &str, scope: &Value, facts: &[&str]) -> Result<Value, Stop> {
    let answer = names.ask(&json!({
        "do": "state", "thing": thing, "field": field, "others_too": true, "only": facts,
        "asked": asked_in(names, scope)?,
    }))?;
    Ok(answer["state"][0].clone())
}

/// The state of one field of a thing, for `planned_too` with the facts that are planned.
fn state(names: &Names<'_>, thing: &str, field: &str, scope: &Value, with: &str) -> Result<Value, Stop> {
    let mut request = json!({ "do": "state", "thing": thing, "field": field, "asked": asked_in(names, scope)? });
    if !with.is_empty() {
        request[with] = true.into();
        request["takes_over"] = json!(["starts_at"]);
    }
    let answer = names.ask(&request)?;
    Ok(answer["state"][0].clone())
}

/// The facts of a state that start later and still stand: each with its identity, value, start, and author.
fn planned(names: &Names<'_>, state: &Value) -> Result<Vec<Value>, Stop> {
    let others: Vec<&Value> = state["others"].as_array().into_iter().flatten().collect();
    let mut gathered = Gathered::of(names);
    gathered.ahead(others.iter().copied())?;
    let mut planned = vec![];
    for one in others {
        let chain = replaced_by(names, one)?;
        let since = match chain.iter().find_map(|one| first(one, "starts_at")) {
            Some(point) => gathered.date(point)?,
            None => None,
        };
        let (value, links_to) = links::columns(one);
        planned.push(json!({
            "fact": one["id"], "value": value, "links_to": links_to, "since": since, "by": one["recording"]["by"],
        }));
    }
    Ok(planned)
}

/// A fact, and what it has from all that it replaced, as if that were one datum. The service tells it, because a fact can
/// have been corrected any number of times. Where the question for the fact named the roles, only those are there.
pub(super) fn replaced_by(names: &Names<'_>, datum: &Value) -> Result<Vec<Value>, Stop> {
    let mut chain = vec![datum.clone()];
    if first(datum, "replaces").is_some() {
        let taken = match &datum["takes_over"] {
            // It was not asked for.
            Value::Null => {
                let roles = ["starts_at", "ends_at", "claimed_in", "derived_from", "follows"];
                let request =
                    json!({ "do": "get", "ids": [datum["id"]], "view": names.view_if_any(), "takes_over": roles });
                names.ask(&request)?["datums"][0]["takes_over"].clone()
            }
            taken => taken.clone(),
        };
        chain.push(json!({ "connects": taken }));
    }
    Ok(chain)
}

/// The scope of a fact, which it can have from what it replaced.
fn scope_of(chain: &[Value]) -> Value {
    let claimed = chain.iter().map(|one| &one["connects"]["claimed_in"][0]);
    claimed
        .into_iter()
        .find(|scope| !scope.is_null())
        .cloned()
        .unwrap_or_default()
}

/// Refuses to remove a fact from now on when "now" is no place on its timeline.
fn can_end(names: &Names<'_>, id: &str, thing: &str, field: &str, scope: &Value) -> Result<(), Stop> {
    let own_timeline = match scope.is_null() {
        true => false,
        false => {
            let asked = names.ask(&json!({ "do": "timeline", "scope": scope, "asked": names.now()? }))?;
            !asked["points"].is_null()
        }
    };
    let (.., unplaced) = held_in(names, thing, field, scope)?;
    if !own_timeline && !unplaced.as_array().is_some_and(|all| all.iter().any(|one| one == id)) {
        return Ok(());
    }
    let message = format!("{id} is not on a timeline of dates, so DNA cannot say that it ends now");
    let refused = json!({ "cause": "no-end", "message": message });
    let offered = command(&["datum", "show", id]);
    Err(Stop::offered(
        refused,
        Told::Commands(vec![offered], names.view_if_any().map(Into::into)),
    ))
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
        }
    }
}
