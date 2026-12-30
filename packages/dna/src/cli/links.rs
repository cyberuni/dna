//! What a value that was typed means: a content, or a datum that the fact links to, which is written with an `@` before
//! its identity, alias, or name (reach#R1041 to R1044).

use super::{
    facts::{as_value, command, with_by, written},
    names::{can_be_given, is_identity, Names},
    old_thread::led,
    run::{content, Cli, Stop, Told},
    shown,
    steps::{self, Steps, Word, DATUM},
};
use serde_json::{json, Map, Value};

/// The longest text that is looked up, to tell that it could link.
const LONGEST_NAME: usize = 200;
/// The most commands that are offered for the datums that one text can mean.
pub const MOST_OFFERED: usize = 5;

/// What a value means.
#[derive(Clone)]
pub enum Meant {
    Holds(Value),
    /// The identity of the datum that it links to.
    Links(String),
}

impl Meant {
    /// Puts it into a fact of a capture.
    pub fn put(&self, fact: &mut Value) {
        match self {
            Meant::Holds(content) => fact["content"] = content.clone(),
            Meant::Links(to) => fact["connects"]["value"] = to.as_str().into(),
        }
    }

    /// Puts it into a request for an edit.
    pub fn put_edit(&self, edit: &mut Value) {
        match self {
            Meant::Holds(content) => edit["content"] = content.clone(),
            Meant::Links(to) => edit["value"] = to.as_str().into(),
        }
    }
}

/// Why a value that begins with `@` cannot link.
pub struct NoLink {
    cause: String,
    why: String,
    /// The datums that the text can mean, when there are several.
    several: Vec<String>,
}

/// Whether a field of DNA holds words, so that nothing in it links (reach#R1042).
pub fn holds_words(field: &str) -> bool {
    matches!(field, "dna:name" | "dna:text" | "dna:description")
}

/// The text after the `@` of a value that is to link.
fn linked(text: &str) -> Option<&str> {
    text.strip_prefix('@').filter(|to| !to.starts_with('@'))
}

/// The value with which a text that begins with `@` is kept as that text.
fn as_text(text: &str) -> String {
    format!("@{text}")
}

/// How a text is typed as a value, so that it is kept letter by letter and as a text.
pub fn typed_as_text(text: &str) -> String {
    match text.starts_with('@') {
        // The shell drops a line break at the end, unless it is written as in JSON.
        _ if text.ends_with(['\n', '\r']) => Value::from(text).to_string(),
        true => as_text(text),
        false if content(text) == *text => text.to_owned(),
        false => Value::from(text).to_string(),
    }
}

/// What a value means for a field. The field is an identity or a word, or none when it is new.
pub fn meant(names: &Names<'_>, field: Option<&str>, text: &str) -> Result<Result<Meant, NoLink>, Stop> {
    let Some(to) = linked(text) else {
        return Ok(Ok(Meant::Holds(match text.strip_prefix("@@") {
            Some(rest) => as_text(rest).into(),
            None => content(text),
        })));
    };
    let no_link = |why: String| {
        Ok(Err(NoLink {
            cause: "no-link".into(),
            why,
            several: vec![],
        }))
    };
    if let Some(field) = field.filter(|field| holds_words(field)) {
        return no_link(format!("the field `{field}` holds words, so it links to nothing"));
    }
    if to.trim().is_empty() {
        return no_link("nothing follows the `@`".into());
    }
    let found = names.datum(to).and_then(|id| {
        // A text in the form of an identity is taken for one without a look at the store.
        names.ask(&json!({ "do": "get", "ids": [id] }))?;
        Ok(id)
    });
    match found {
        Ok(id) => Ok(Ok(Meant::Links(id))),
        Err(Stop::Offered(refused, _) | Stop::Refused(refused)) => {
            let cause = refused["cause"].as_str().unwrap_or_default().to_owned();
            if !matches!(
                cause.as_str(),
                "not-named" | "several-named" | "not-held" | "another-store" | "not-an-identity"
            ) {
                return Err(Stop::Refused(refused));
            }
            let several = refused["found"].as_array().into_iter().flatten();
            let several = several.filter_map(Value::as_str).map(Into::into).collect();
            let why = refused["message"].as_str().unwrap_or_default().to_owned();
            Ok(Err(NoLink { cause, why, several }))
        }
        Err(other) => Err(other),
    }
}

/// A content as it is typed, so that it is read as the same.
pub fn typed(value: &Value) -> String {
    match value.as_str() {
        Some(text) if text.starts_with('@') => as_text(text),
        Some(text) if content(text) != text => value.to_string(),
        Some(text) => text.into(),
        None => value.to_string(),
    }
}

/// A word of a command that holds a value: `field=value`, or the value alone.
#[derive(Clone, Copy)]
pub enum Reads<'t> {
    Pairs,
    /// The same in a search, which keeps nothing.
    Asked,
    /// The value of one fact, in this field.
    Value(&'t str),
}

/// The parts of a word before its value and the value, with the field that it is for.
fn parts<'w>(names: &Names<'_>, word: &'w str, reads: Reads<'_>) -> Result<(&'w str, &'w str, Option<String>), Stop> {
    Ok(match reads {
        Reads::Value(field) => ("", word, Some(field.to_owned())),
        Reads::Pairs | Reads::Asked => {
            let at = word.find('=').map_or(0, |at| at + 1);
            let (before, value) = word.split_at(at);
            let field = match linked(value) {
                Some(_) => names.field_if_any(before.trim_end_matches('=').trim())?,
                None => None,
            };
            (before, value, field)
        }
    })
}

/// Whether a value links to a placeholder. It is no text, and there is nothing to look up.
fn is_open(value: &str) -> bool {
    linked(value).is_some_and(steps::reads_open)
}

/// A `field=value` with a placeholder in the place of a link that leads to no one datum. Why is kept, for the refusal to
/// say.
pub fn or_open(names: &Names<'_>, word: &str) -> String {
    let link = parts(names, word, Reads::Pairs)
        .ok()
        .and_then(|(before, value, field)| {
            let to = linked(value).filter(|_| !field.as_deref().is_some_and(holds_words))?;
            Some((before, to))
        });
    match link {
        Some((before, to)) if !steps::reads_open(to) && led(names, to).is_none() => format!("{before}@{DATUM}"),
        _ => word.to_owned(),
    }
}

/// The words with each link that leads to no one datum written as the text that it is.
pub fn settled(names: &Names<'_>, words: &[String], reads: Reads<'_>) -> Result<Vec<String>, Stop> {
    words
        .iter()
        .map(|word| {
            let (before, value, field) = parts(names, word, reads)?;
            if is_open(value) {
                return Ok(word.clone());
            }
            Ok(match meant(names, field.as_deref(), value)? {
                Ok(_) => word.clone(),
                Err(_) => format!("{before}{}", as_text(value)),
            })
        })
        .collect()
}

/// Refuses a command with a link that leads to no one datum. `typed` gives the command with other words, and `can` tells
/// whether that one would be done, so that no other is offered. `by` is the author, as typed.
pub fn all_lead(
    names: &Names<'_>,
    words: &[String],
    reads: Reads<'_>,
    by: &str,
    typed: &dyn Fn(&[String]) -> Vec<Word>,
    can: &dyn Fn(&[String]) -> bool,
) -> Result<(), Stop> {
    let mut failed: Vec<(usize, String, NoLink)> = vec![];
    for (at, word) in words.iter().enumerate() {
        let (before, value, field) = parts(names, word, reads)?;
        if let Err(no) = meant(names, field.as_deref(), value)? {
            failed.push((at, format!("{before}{}", as_text(value)), no));
        }
    }
    let Some((_, _, first)) = failed.first() else {
        return Ok(());
    };
    let is_asked = matches!(reads, Reads::Asked);
    let why: Vec<String> = failed
        .iter()
        .map(|(at, text, no)| {
            let first = match no.cause.as_str() {
                "not-named" if !is_asked => "To link, add that datum first. ",
                _ => "",
            };
            let does = if is_asked { "find" } else { "keep" };
            format!(
                "`{}` does not link: {}. {first}To {does} it as a text, write `{text}`",
                words[*at], no.why
            )
        })
        .collect();
    let mut refused = json!({ "cause": first.cause, "message": why.join(". ") });
    let mut offered = vec![];
    let mut offer = |with: Vec<String>| {
        if can(&with) {
            offered.push(typed(&with));
        }
    };
    if let [(at, _, no)] = failed.as_slice() {
        if !no.several.is_empty() {
            refused["found"] = no.several.clone().into();
            let (before, ..) = parts(names, &words[*at], reads)?;
            for one in no.several.iter().take(MOST_OFFERED) {
                let mut with = words.to_vec();
                with[*at] = format!("{before}@{one}");
                offer(with);
            }
        }
    }
    let mut as_texts = words.to_vec();
    for (at, text, _) in &failed {
        as_texts[*at].clone_from(text);
    }
    // A datum that is not there can be made first. Then the same command links to it.
    let can_be_text = can(&as_texts);
    offer(as_texts);
    let makes = !is_asked && can_be_text && names.person(by).is_ok();
    let mut added: Vec<&str> = vec![];
    for (at, ..) in failed.iter().filter(|(.., no)| makes && no.cause == "not-named") {
        let (_, value, _) = parts(names, &words[*at], reads)?;
        let name = linked(value).unwrap_or_default();
        // Only DNA has such a name, so nothing can be added with it (store#R1279).
        let is_free = can_be_given(name).is_ok();
        if is_free && !added.contains(&name) && added.len() < MOST_OFFERED {
            let words = [command(&["datum", "add"]), written(&[name])].concat();
            offered.insert(added.len(), with_by(words, by));
            added.push(name);
        }
    }
    let view = names.view_if_any().map(Into::into);
    Err(Stop::offered(refused, Told::Commands(offered, view)))
}

/// A value that was recorded.
pub struct Kept<'t> {
    /// The field, as it was typed or as it is shown.
    pub field: &'t str,
    /// Its identity or word, or none when it was made for this value.
    pub field_id: Option<&'t str>,
    pub typed: &'t str,
    pub meant: &'t Meant,
    pub fact: String,
}

/// Whether a value was typed as a plain word, which can also be the name of a datum.
fn is_plain(kept: &Kept<'_>) -> bool {
    let text = kept.typed;
    let is_text = matches!(kept.meant, Meant::Holds(held) if held == text);
    is_text
        && !kept.field_id.is_some_and(holds_words)
        && !text.starts_with('@')
        && !text.trim().is_empty()
        && !text.chars().any(char::is_control)
        && text.chars().count() <= LONGEST_NAME
}

impl Kept<'_> {
    /// The value as a row of a table, as JSON has it.
    pub fn row(&self) -> Value {
        let (value, links_to) = match self.meant {
            Meant::Holds(value) => (value.clone(), Value::Null),
            Meant::Links(to) => (Value::Null, to.as_str().into()),
        };
        json!({ "field": self.field, "value": value, "links_to": links_to, "fact": self.fact })
    }
}

/// Rows of values as TOON and text show them.
pub fn shown(cli: &Cli<'_>, names: &Names<'_>, rows: &[Value]) -> Result<Vec<Value>, Stop> {
    let known = cli.people_of(names, rows.iter().map(|row| &row["links_to"]))?;
    let mut rows: Vec<Map<String, Value>> = rows.iter().filter_map(|row| row.as_object().cloned()).collect();
    for row in &mut rows {
        row["links_to"] = shown::who(&known, &row["links_to"]);
        row["value"] = cli.out.cut(row["value"].take());
    }
    parted(&mut rows);
    Ok(rows.into_iter().map(Value::Object).collect())
}

/// Tells to whom each new value links, and which plain word could link (reach#R1043). `by` is the author as typed.
pub fn tell(
    cli: &Cli<'_>,
    names: &Names<'_>,
    all: &[Kept<'_>],
    by: &str,
    lead: &mut Vec<(&str, Value)>,
    answer: &mut Value,
    steps: &mut Steps<'_>,
) -> Result<(), Stop> {
    let mut rows: Vec<Value> = vec![];
    for kept in all {
        if let Meant::Links(to) = kept.meant {
            rows.push(json!({ "field": kept.field, "links_to": to, "fact": kept.fact }));
        }
    }
    put(cli, names, "links", "links_to", rows, lead, answer)?;
    tell_could(cli, names, all, by, lead, answer, steps)
}

/// Tells which values were typed as a word that could link, and how to make them links.
pub fn tell_could(
    cli: &Cli<'_>,
    names: &Names<'_>,
    all: &[Kept<'_>],
    by: &str,
    lead: &mut Vec<(&str, Value)>,
    answer: &mut Value,
    steps: &mut Steps<'_>,
) -> Result<(), Stop> {
    let mut rows: Vec<Value> = vec![];
    for kept in all.iter().filter(|kept| is_plain(kept)) {
        // Only a hint, after the fact was recorded: what cannot be asked is left out (reach#R1246).
        let found = names.could_be(kept.typed).unwrap_or_default();
        for (at, one) in found.iter().enumerate() {
            rows.push(json!({ "field": kept.field, "value": kept.typed, "datum": one, "fact": kept.fact }));
            if at >= MOST_OFFERED {
                continue;
            }
            // The word itself where it leads to one, and the identity of each where it leads to several.
            let to = if found.len() == 1 { kept.typed } else { one };
            let mut words = command(&["fact", "correct", &kept.fact]);
            words.extend(written(&[&as_value(&format!("@{to}"))]));
            steps.command(&with_by(words, by), names.view_if_any());
        }
    }
    // Only a hint, so a table that cannot be told is left out (reach#R1246).
    let _ = put(cli, names, "could_link", "datum", rows, lead, answer);
    Ok(())
}

/// Tells a table that names a datum in one column, when it has a row.
fn put<'a>(
    cli: &Cli<'_>,
    names: &Names<'_>,
    name: &'a str,
    column: &str,
    rows: Vec<Value>,
    lead: &mut Vec<(&'a str, Value)>,
    answer: &mut Value,
) -> Result<(), Stop> {
    if rows.is_empty() {
        return Ok(());
    }
    let mut told = rows.clone();
    if !cli.out.is_json() {
        let ids: Vec<Value> = rows.iter().map(|row| row[column].clone()).collect();
        for (row, label) in told.iter_mut().zip(cli.named(names, &ids)?) {
            row[column] = label;
        }
    }
    lead.push((name, told.into()));
    answer[name] = rows.into();
    Ok(())
}

/// What a fact holds, as its two columns: the value, and the datum that it links to. The commands make a fact with one of
/// them. A program can make one with both, or with several links, which are a list then.
pub fn columns(fact: &Value) -> (Value, Value) {
    let linked = &fact["connects"]["value"];
    let links_to = match linked.as_array().map(Vec::as_slice) {
        Some([one]) => one.clone(),
        Some([_, ..]) => linked.clone(),
        _ => Value::Null,
    };
    (fact["content"].clone(), links_to)
}

/// Leaves out the column of the links when no row has one, and that of the values when every row has a link. What is
/// left empty is an empty cell.
pub fn parted(rows: &mut [Map<String, Value>]) {
    let links = |row: &Map<String, Value>| row.get("links_to").is_some_and(|to| !to.is_null());
    let only_links = |row: &Map<String, Value>| links(row) && row.get("value").is_none_or(Value::is_null);
    let unused = if !rows.iter().any(links) {
        "links_to"
    } else if rows.iter().all(only_links) {
        "value"
    } else {
        return;
    };
    for row in rows {
        row.shift_remove(unused);
    }
}

impl Names<'_> {
    /// What a word would link to with an `@` before it: nothing for most words, for a word of DNA, and for an identity that
    /// the store does not hold.
    pub fn could_be(&self, text: &str) -> Result<Vec<String>, Stop> {
        if is_identity(text) {
            let held = self.ask(&json!({ "do": "get", "ids": [text] })).is_ok();
            return Ok(if held { vec![text.into()] } else { vec![] });
        }
        if self.word(text)?.is_some() {
            return Ok(vec![]);
        }
        // Both take in the exact text, so most words are done after these.
        if self.alias_in_any_case(text)?.is_empty() && self.having_with_views(text, true)?.is_empty() {
            return Ok(vec![]);
        }
        match self.datum(text) {
            Ok(id) => Ok(if is_identity(&id) { vec![id] } else { vec![] }),
            Err(Stop::Offered(refused, _)) => {
                let found = refused["found"].as_array().into_iter().flatten();
                Ok(found.filter_map(Value::as_str).map(Into::into).collect())
            }
            Err(other) => Err(other),
        }
    }
}
