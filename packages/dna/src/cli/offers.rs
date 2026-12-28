//! What a command that is offered says about fields. Every refusal passes here, so that no offer makes a field whose name
//! does not fit (reach#R1031), or changes a value where none holds (reach#R890), and a value that was meant for a word of
//! DNA is offered there (reach#R1281).

use super::{
    facts::{also_about, command, fact, holding, pair, show::first, written},
    links::{settled, Reads},
    names::{is_identity, Names},
    run::{Stop, Told},
    steps::{unwritten, Word},
    word_beside::WordBeside,
};
use crate::service::{is_named_so, why_no_field_name, Client, IN_TYPE};
use serde_json::{json, Value};

/// The word of DNA that takes no new fact (store#R1294).
pub const TYPE: &str = "dna:type";

/// The name that a text has as a new field: the text itself, or with one `_` for each space within it. `None` when that
/// does not fit either.
fn fitted(text: &str) -> Option<String> {
    let fits = |name: &str| why_no_field_name(name).is_none();
    match fits(text) {
        true => Some(text.to_owned()),
        false => Some(text.split_whitespace().collect::<Vec<_>>().join("_")).filter(|name| fits(name)),
    }
}

/// What is wrong with the fields of some `field=value`, or `None` when each can take a value: a field that nobody made
/// yet needs a name that fits, and `dna:type` takes nothing. A field that is there keeps its name, whatever that is.
pub fn misnamed(names: &Names<'_>, pairs: &[String]) -> Result<Option<Value>, Stop> {
    let mut why = vec![];
    let mut in_type = false;
    for (text, _) in pairs.iter().filter_map(|word| pair(word)) {
        if is_identity(text) {
            continue;
        }
        match names.field_if_any(text)?.as_deref() {
            Some(TYPE) => in_type = true,
            Some(_) => {}
            None => why.extend(why_no_field_name(text).filter(|said| !why.contains(said))),
        }
    }
    let cause = if why.is_empty() { "takes-no-fact" } else { "not-a-name" };
    why.extend(in_type.then(|| IN_TYPE.to_owned()));
    Ok((!why.is_empty()).then(|| json!({ "cause": cause, "message": why.join(". ") })))
}

/// Refuses such fields. `typed` gives the command with other words, which is then offered with names that fit.
pub fn all_fit(names: &Names<'_>, pairs: &[String], typed: &dyn Fn(&[String]) -> Vec<Word>) -> Result<(), Stop> {
    let Some(refused) = misnamed(names, pairs)? else {
        return Ok(());
    };
    let offered = typed(&settled(names, pairs, Reads::Pairs)?);
    let view = names.view_if_any().map(Into::into);
    Err(Stop::offered(refused, Told::Commands(vec![offered], view)))
}

/// A `field=value` as it is offered.
struct Meant {
    word: String,
    /// The field, by its identity or word, when it is there.
    field: Option<String>,
    /// It is in the field of a word of DNA that was typed without its prefix.
    is_of_dna: bool,
}

/// The field that a text names, when it is there.
fn field_of(names: Option<&Names<'_>>, text: &str) -> Result<Option<String>, Stop> {
    match names {
        _ if is_identity(text) => Ok(Some(text.to_owned())),
        Some(names) => names.field_if_any(text),
        None => Ok(is_named_so(text).then(|| text.to_owned())),
    }
}

/// How one `field=value` is offered, or `None` when no name can be offered for its field.
fn meant(names: Option<&Names<'_>>, typed: &str) -> Result<Option<Meant>, Stop> {
    let (text, value) = pair(typed).unwrap_or_default();
    let mut field = field_of(names, text)?;
    // Spaces around a field are no part of its name, unless one is there that has them.
    let unspaced = match field.is_none() && text != text.trim() {
        true => format!("{}={}", text.trim(), after_a_space(text, value)),
        false => typed.to_owned(),
    };
    let (text, value) = pair(&unspaced).unwrap_or_default();
    if unspaced != typed {
        field = field_of(names, text)?;
    }
    let as_typed = |field| Meant {
        word: unspaced.clone(),
        field,
        is_of_dna: false,
    };
    // What a thing is goes into the field of the person (store#R1294).
    if field.as_deref() == Some(TYPE) {
        return meant(names, &format!("type={value}"));
    }
    if let Some(beside) = WordBeside::of(text, Some(value)) {
        let word = format!("{}={value}", beside.word());
        return Ok(Some(Meant {
            word: match names {
                Some(names) => settled(names, &[word], Reads::Pairs)?.remove(0),
                None => word,
            },
            field: Some(beside.word().to_owned()),
            is_of_dna: true,
        }));
    }
    if field.is_some() {
        return Ok(Some(as_typed(field)));
    }
    let Some(name) = fitted(text) else { return Ok(None) };
    Ok(Some(Meant {
        field: match names {
            Some(names) => names.field_if_any(&name)?,
            None => None,
        },
        word: format!("{name}={value}"),
        is_of_dna: false,
    }))
}

/// The value without the space before it, when there is one before the `=` too: `job = nurse` is `job=nurse`.
fn after_a_space<'v>(field: &str, value: &'v str) -> &'v str {
    match field.ends_with(char::is_whitespace) {
        true => value.trim_start(),
        false => value,
    }
}

/// What puts a value into a field of a thing: `verb` where one value holds, `add` where none does or where the field is
/// read as "every", and `show` where it cannot be told which one is meant.
pub fn verb_for(
    names: &Names<'_>,
    thing: &str,
    one: (Option<&str>, bool),
    verb: &'static str,
) -> Result<&'static str, Stop> {
    let (field, is_of_dna) = one;
    let Some(field) = field else { return Ok("add") };
    if is_of_dna {
        let asked = json!({ "do": "state", "thing": thing, "field": field, "asked": names.now()? });
        let state = &names.ask(&asked)?["state"][0];
        let verb = if verb == "add" { "change" } else { verb };
        return Ok(match state["facts"].as_array().map_or(0, Vec::len) {
            0 => "add",
            _ if state["rule"] == "every" => "add",
            1 => verb,
            _ => "show",
        });
    }
    if verb == "add" {
        return Ok("add");
    }
    Ok(match holding(names, thing, field)?.as_slice() {
        [] => "add",
        [one] => match also_about(names, one["fact"].as_str().unwrap_or_default(), thing)?.is_empty() {
            true => verb,
            // To change it would change it for others too.
            false => "show",
        },
        _ => "show",
    })
}

/// A command that is offered and holds `field=value`.
struct Offer<'w> {
    /// The words before the pairs. The last is the thing, or the name of a new one.
    head: &'w [Word],
    pairs: Vec<String>,
    rest: &'w [Word],
}

fn offer_of(words: &[Word]) -> Option<Offer<'_>> {
    let start: Vec<&str> = words.iter().take(2).map(Word::as_ref).collect();
    if !matches!(
        start.as_slice(),
        ["fact", "add" | "change" | "correct"] | ["datum", "add"]
    ) || words.len() < 4
    {
        return None;
    }
    let (head, rest) = words.split_at(3);
    let pairs: Vec<String> = rest.iter().map_while(|word| unwritten(word).map(Into::into)).collect();
    let rest = &rest[pairs.len()..];
    let all_pairs = !pairs.is_empty()
        && pairs
            .iter()
            .all(|word| pair(word).is_some_and(|(text, _)| !text.trim().is_empty()));
    all_pairs.then_some(Offer { head, pairs, rest })
}

/// A command that gives one fact in `dna:type` a new value, as one that says it of the thing with `type`.
fn of_type(names: &Names<'_>, words: &[Word]) -> Result<Option<Vec<Word>>, Stop> {
    let start: Vec<&str> = words.iter().take(2).map(Word::as_ref).collect();
    let (["fact", "change" | "correct"], Some(target), Some(value)) = (
        start.as_slice(),
        words.get(2).and_then(|word| unwritten(word)),
        words.get(3).and_then(|word| unwritten(word)),
    ) else {
        return Ok(None);
    };
    if pair(value).is_some() {
        return Ok(None);
    }
    let Some(datum) = fact(names, &names.changed(target)?)? else {
        return Ok(None);
    };
    let (Some(thing), Some(TYPE)) = (first(&datum, "subject"), first(&datum, "field")) else {
        return Ok(None);
    };
    let value = value.strip_prefix('=').unwrap_or(value);
    let said = written(&[thing, &format!("type={value}")]);
    Ok(Some([&words[..2], &said, &words[4..]].concat()))
}

/// A command as it is offered: itself, or in several where its fields need different ones.
fn mended(names: Option<&Names<'_>>, words: &[Word]) -> Result<Vec<Vec<Word>>, Stop> {
    let of_type = names.map(|names| of_type(names, words)).transpose()?.flatten();
    let words = of_type.as_deref().unwrap_or(words);
    let Some(Offer { head, pairs, rest }) = offer_of(words) else {
        return Ok(vec![words.to_vec()]);
    };
    let mut all = vec![];
    for word in &pairs {
        all.extend(meant(names, word)?);
    }
    if all.is_empty() {
        return Ok(vec![]);
    }
    let target = unwritten(&head[2]);
    let thing = match (names, target, head[0].as_ref()) {
        (Some(names), Some(target), "fact") => names.changed(target).ok(),
        _ => None,
    };
    let (Some(names), Some(thing)) = (names, thing) else {
        let pairs = all.iter().flat_map(|one| written(&[&one.word]));
        return Ok(vec![head
            .iter()
            .cloned()
            .chain(pairs)
            .chain(rest.iter().cloned())
            .collect()]);
    };
    let verb = match head[1].as_ref() {
        "change" => "change",
        "correct" => "correct",
        _ => "add",
    };
    let mut groups: Vec<(&str, Vec<Meant>)> = vec![];
    let mut shows = vec![];
    for one in all {
        let does = verb_for(names, &thing, (one.field.as_deref(), one.is_of_dna), verb)?;
        if does == "show" {
            let (field, _) = pair(&one.word).unwrap_or_default();
            shows.push([command(&["fact", "show"]), written(&[&thing, field])].concat());
            continue;
        }
        // One command changes a field once.
        let takes = |group: &&mut (&str, Vec<Meant>)| {
            group.0 == does && (does == "add" || group.1.iter().all(|known| known.field != one.field))
        };
        match groups.iter_mut().find(takes) {
            Some((_, group)) => group.push(one),
            None => groups.push((does, vec![one])),
        }
    }
    let commands = groups.into_iter().map(|(verb, group)| {
        let mut words = command(&["fact", verb]);
        // What was typed is kept, but for a word of DNA, where the identity shows which thing is meant.
        match group.iter().any(|one| one.is_of_dna) {
            true => words.extend(written(&[&thing])),
            false => words.push(head[2].clone()),
        }
        words.extend(group.iter().flat_map(|one| written(&[&one.word])));
        let mut rest = rest.iter();
        while let Some(word) = rest.next() {
            // Only `fact add` takes a cause.
            match word == "--because" && verb != "add" {
                true => drop(rest.next()),
                false => words.push(word.clone()),
            }
        }
        words
    });
    Ok(commands.chain(shows).collect())
}

/// A refusal with each command that it offers as it is to be typed in this store. Without a client nothing can be asked,
/// and only the names are looked at. `named` is the view of the command, for an offer that names none.
pub fn settled_in(client: Option<&Client>, named: Option<&str>, stop: Stop) -> Stop {
    let mend = |next: Box<Told>| match *next {
        Told::Commands(commands, view) => {
            let names = client.map(|client| Names::new(client, view.as_deref().or(named)));
            let mut all: Vec<Vec<Word>> = vec![];
            for words in commands {
                let mended = mended(names.as_ref(), &words).or_else(|_| mended(None, &words));
                for one in mended.unwrap_or_default() {
                    if !all.contains(&one) {
                        all.push(one);
                    }
                }
            }
            Box::new(Told::Commands(all, view))
        }
        other => Box::new(other),
    };
    match stop {
        Stop::Offered(refused, next) => Stop::Offered(refused, mend(next)),
        Stop::Misread(refused, next) => Stop::Misread(refused, mend(next)),
        other => other,
    }
}
