//! What a command that is offered says about fields. Every refusal passes here, so that no offer makes a field whose name
//! does not fit (reach#R1031), or changes a value where none holds (reach#R890), and a value that was meant for a word of
//! DNA is offered there (reach#R1281).

use super::{
    facts::{also_about, command, fact, holding, pair, show::first, written},
    links::{holds_words, or_open, settled, Reads},
    names::{is_identity, Names},
    run::{Stop, Told},
    steps::{unwritten, Word, FIELD, VIEW},
    word_beside::WordBeside,
};
use crate::service::{is_named_so, why_no_fact, why_no_field_name, Client, A_FIELD_NAME};
use serde_json::{json, Value};

/// The field of the person that is offered in the place of a word of DNA that takes no new fact (store#R1294): the same
/// name without the prefix.
fn own_field(field: &str) -> Option<&str> {
    why_no_fact(field).and(field.strip_prefix("dna:"))
}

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
/// yet needs a name that fits, and some words of DNA take nothing. A field that is there keeps its name, whatever that is.
pub fn misnamed(names: &Names<'_>, pairs: &[String]) -> Result<Option<Value>, Stop> {
    let mut why = vec![];
    let mut closed = vec![];
    for (text, _) in pairs.iter().filter_map(|word| pair(word)) {
        if is_identity(text) {
            continue;
        }
        match names.field_if_any(text)?.as_deref() {
            Some(field) => closed.extend(why_no_fact(field).filter(|said| !closed.contains(said))),
            None => why.extend(why_no_field_name(text).filter(|said| !why.contains(said))),
        }
    }
    let cause = if why.is_empty() { "takes-no-fact" } else { "not-a-name" };
    // Once for all of them.
    why.extend((!why.is_empty()).then(|| A_FIELD_NAME.to_owned()));
    why.extend(closed.into_iter().map(ToOwned::to_owned));
    Ok((!why.is_empty()).then(|| json!({ "cause": cause, "message": why.join(". ") })))
}

/// Refuses a name that does not fit a new field. `typed` gives the command with another name, which is offered when one
/// is near (reach#R1336).
pub fn fits_a_field(name: &str, view: &str, typed: &dyn Fn(&str) -> Vec<Word>) -> Result<(), Stop> {
    let Some(why) = why_no_field_name(name) else {
        return Ok(());
    };
    let refused = json!({ "cause": "not-a-name", "message": format!("{why}. {A_FIELD_NAME}") });
    let offered: Vec<_> = fitted(name).iter().map(|name| typed(name)).collect();
    Err(Stop::offered(refused, Told::Commands(offered, Some(view.into()))))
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

/// How one `field=value` for a thing is offered, or `None` when no name can be offered for its field. With `is_open`, a link
/// that leads to nothing is a placeholder.
fn meant(names: Option<&Names<'_>>, thing: Option<&str>, typed: &str, is_open: bool) -> Result<Option<Meant>, Stop> {
    let one = in_its_field(names, thing, typed, is_open)?;
    Ok(one.map(|one| Meant {
        word: match names.filter(|_| is_open) {
            Some(names) => or_open(names, &one.word),
            None => one.word,
        },
        ..one
    }))
}

fn in_its_field(
    names: Option<&Names<'_>>,
    thing: Option<&str>,
    typed: &str,
    is_open: bool,
) -> Result<Option<Meant>, Stop> {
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
    // What a thing is, or who made it, goes into the field of the person (store#R1294).
    if let Some(own) = field.as_deref().and_then(own_field) {
        let own = format!("{own}={value}");
        // Whether DNA has a word for it too is known already.
        let field = field_of(names, pair(&own).unwrap_or_default().0)?;
        return Ok(Some(Meant {
            word: own,
            field,
            is_of_dna: false,
        }));
    }
    let beside = match names {
        Some(names) => WordBeside::of_thing(text, names, || thing.map(Into::into)),
        None => WordBeside::of(text, None),
    };
    if let Some(beside) = beside.filter(|one| why_no_fact(one.word()).is_none()) {
        let word = format!("{}={value}", beside.word());
        return Ok(Some(Meant {
            word: match names {
                // What holds words never links, so there it is the text that it is.
                Some(names) if !is_open || holds_words(beside.word()) => {
                    settled(names, &[word], Reads::Pairs)?.remove(0)
                }
                _ => word,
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
pub fn after_a_space<'v>(field: &str, value: &'v str) -> &'v str {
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

/// A command that gives one fact in a field that takes none a new value, as one that says it of the thing in the field of
/// the person.
fn of_closed(names: &Names<'_>, words: &[Word]) -> Result<Option<Vec<Word>>, Stop> {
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
    let (Some(thing), Some(own)) = (first(&datum, "subject"), first(&datum, "field").and_then(own_field)) else {
        return Ok(None);
    };
    let value = value.strip_prefix('=').unwrap_or(value);
    let said = written(&[thing, &format!("{own}={value}")]);
    Ok(Some([&words[..2], &said, &words[4..]].concat()))
}

/// Commands as they are offered, and what of the first one is in none of them.
#[derive(Default)]
struct Mended {
    commands: Vec<Vec<Word>>,
    left_out: Vec<String>,
    /// A command among them takes no cause, and one was typed.
    lost_cause: bool,
}

/// A command as it is offered: itself, or in several where its fields need different ones.
fn mended(names: Option<&Names<'_>>, words: &[Word], is_open: bool) -> Result<Mended, Stop> {
    let of_closed = names.map(|names| of_closed(names, words)).transpose()?.flatten();
    let words = of_closed.as_deref().unwrap_or(words);
    let Some(Offer { head, pairs, rest }) = offer_of(words) else {
        return Ok(Mended {
            commands: vec![words.to_vec()],
            ..Mended::default()
        });
    };
    let target = unwritten(&head[2]);
    let thing = match (names, target, head[0].as_ref()) {
        (Some(names), Some(target), "fact") => names.changed(target).ok(),
        _ => None,
    };
    let (mut all, mut left_out) = (vec![], vec![]);
    for word in &pairs {
        match meant(names, thing.as_deref(), word, is_open)? {
            Some(one) => all.push((one, word)),
            None => left_out.push(word.clone()),
        }
    }
    if all.is_empty() {
        return Ok(Mended {
            left_out,
            ..Mended::default()
        });
    }
    let (Some(names), Some(thing)) = (names, thing) else {
        let pairs = all.iter().flat_map(|(one, _)| written(&[&one.word]));
        let command = head.iter().cloned().chain(pairs).chain(rest.iter().cloned());
        return Ok(Mended {
            commands: vec![command.collect()],
            left_out,
            lost_cause: false,
        });
    };
    let verb = match head[1].as_ref() {
        "change" => "change",
        "correct" => "correct",
        _ => "add",
    };
    let mut groups: Vec<(&str, Vec<Meant>)> = vec![];
    let mut shows = vec![];
    for (one, typed) in all {
        let does = verb_for(names, &thing, (one.field.as_deref(), one.is_of_dna), verb)?;
        if does == "show" {
            let (field, _) = pair(&one.word).unwrap_or_default();
            shows.push([command(&["fact", "show"]), written(&[&thing, field])].concat());
            left_out.push(typed.clone());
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
    let mut commands = vec![];
    let mut lost_cause = false;
    for (verb, group) in groups {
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
                true => lost_cause |= rest.next().is_some(),
                false => words.push(word.clone()),
            }
        }
        commands.push(words);
    }
    commands.extend(shows);
    Ok(Mended {
        commands,
        left_out,
        lost_cause,
    })
}

/// The most letters of a value that is told.
const MOST_TOLD: usize = 60;

/// A `field=value` as it was typed, for one that an offer would have written in another way: a link that leads nowhere as a
/// text, and a value that was typed alone with a placeholder for its field.
fn as_typed(word: &str, typed: &[String]) -> String {
    if typed.iter().any(|one| one == word) {
        return word.into();
    }
    let (text, value) = pair(word).unwrap_or_default();
    let link = value.strip_prefix('@').filter(|link| link.starts_with('@'));
    let link = link.map(|link| format!("{text}={link}"));
    let is_typed = |one: &String| typed.contains(one);
    let alone = (text == FIELD).then(|| value.to_owned());
    link.filter(is_typed)
        .or(alone.filter(is_typed))
        .unwrap_or_else(|| word.into())
}

/// Why nothing is offered for these `field=value`, unless it is said already: their fields cannot be made.
fn not_made(left_out: &[String], said: &str) -> Option<String> {
    let mut why: Vec<String> = vec![];
    for (text, _) in left_out
        .iter()
        .filter_map(|word| pair(word))
        .filter(|(text, _)| *text != FIELD)
    {
        why.extend(why_no_field_name(text).filter(|one| !said.contains(one) && !why.contains(one)));
    }
    why.extend((!why.is_empty()).then(|| A_FIELD_NAME.to_owned()));
    (!why.is_empty()).then(|| why.join(". "))
}

/// Says that these words are in no command that is offered.
pub fn is_left_out(words: &[String]) -> Option<String> {
    let told: Vec<String> = words
        .iter()
        .map(|one| match one.char_indices().nth(MOST_TOLD) {
            Some((end, _)) => format!("{:?}…", &one[..end]),
            None => format!("{one:?}"),
        })
        .collect();
    let are = if told.len() == 1 { "is" } else { "are" };
    (!told.is_empty()).then(|| format!("{} {are} left out of what is offered", told.join(" and ")))
}

/// Says that the offered command, which is another one than was typed, does not have this option.
pub fn takes_no(command: &str, option: &str) -> String {
    format!("`{command}` takes no `{option}`, so the offered one leaves it out")
}

/// What the offers do not have of what was typed: values that are left out, and links that are offered as texts.
fn not_offered(commands: &[Vec<Word>], left_out: &[String], typed: &[String], said: &str) -> Vec<String> {
    let left_out: Vec<String> = left_out.iter().map(|word| as_typed(word, typed)).collect();
    let mut notes: Vec<String> = is_left_out(&left_out)
        .filter(|_| !commands.is_empty())
        .into_iter()
        .collect();
    let mut links: Vec<&str> = vec![];
    for word in commands.iter().flatten().filter_map(|word| unwritten(word)) {
        let text = pair(word).map_or(word, |(_, value)| value);
        let Some(link) = text.strip_prefix('@').filter(|link| link.starts_with('@')) else {
            continue;
        };
        // As a value or a word of its own: the same text inside another value says nothing of the link.
        let is_typed = |text: &str| {
            let mut values = typed
                .iter()
                .flat_map(|word| [Some(word.as_str()), pair(word).map(|(_, value)| value)]);
            values.any(|value| value.is_some_and(|value| value.trim() == text))
        };
        let was_link = is_typed(link) && !is_typed(text);
        if was_link && !said.contains(text) && !links.contains(&link) {
            links.push(link);
            notes.push(format!("{link:?} does not link, so it is offered as a text, {text:?}"));
        }
    }
    notes
}

/// Where a refusal keeps what it says of its offers, until it is known whether they stay (reach#R1031).
const OF_OFFERS: &str = "of_offers";

/// The refusal that says this too, when some of its offers are left.
pub fn saying(stop: Stop, note: Option<String>) -> Stop {
    let Some(note) = note else { return stop };
    let say = |mut refused: Value| {
        let mut notes = super::views::strings(&refused[OF_OFFERS]);
        notes.push(note);
        refused[OF_OFFERS] = notes.into();
        refused
    };
    match stop {
        Stop::Offered(refused, next) => Stop::Offered(say(refused), next),
        Stop::Misread(refused, next) => Stop::Misread(say(refused), next),
        other => other,
    }
}

/// The refusal, which also says each of these reasons once, but for that of an empty text, which nobody typed as a name.
pub fn besides(refused: &mut Value, whys: impl IntoIterator<Item = (String, String)>) {
    let mut said = refused["message"].as_str().unwrap_or_default().to_owned();
    for (_, why) in whys.into_iter().filter(|(text, _)| !text.is_empty()) {
        if !said.contains(&why) {
            said += &format!(". Besides, {why}");
        }
    }
    refused["message"] = said.into();
}

/// Takes out of a refusal what it says of its offers, and says it when some are left.
pub fn say_of_offers(refused: &mut Value, any_left: bool) {
    let notes = refused.as_object_mut().and_then(|all| all.shift_remove(OF_OFFERS));
    let notes = notes.filter(|_| any_left);
    let mut message = refused["message"].as_str().unwrap_or_default().to_owned();
    for note in notes.iter().flat_map(|all| all.as_array().into_iter().flatten()) {
        message += &format!(". {}", note.as_str().unwrap_or_default());
    }
    refused["message"] = message.into();
}

/// A refusal with each command that it offers as it is to be typed in this store. Without a client nothing can be asked,
/// and only the names are looked at. `named` is the view of the command, for an offer that names none. What an offer
/// does not have of the words that were `typed` is said.
pub fn settled_in(client: Option<&Client>, named: Option<&str>, typed: &[String], stop: Stop) -> Stop {
    // What was not understood is not refused for its links yet, so why one of them leads to nothing is said here.
    let is_open = matches!(stop, Stop::Misread(..));
    let mend = |refused: &mut Value, next: Box<Told>| match *next {
        Told::Commands(commands, view) => {
            // A command that names a view of its own is done there.
            let names_for = |words: &[Word]| {
                let at = words.iter().position(|word| word == "--view");
                let own = at.and_then(|at| words.get(at + 1));
                client.map(|client| match own {
                    Some(own) if *own == VIEW => Names::new(client, None).of_all(),
                    Some(own) => Names::new(client, Some(unwritten(own).unwrap_or(own))),
                    None => Names::new(client, view.as_deref().or(named)),
                })
            };
            let mut all: Vec<Vec<Word>> = vec![];
            let mut left_out: Vec<String> = vec![];
            let mut lost_cause = false;
            for words in commands {
                let names = names_for(&words);
                let mended = mended(names.as_ref(), &words, is_open).or_else(|_| mended(None, &words, is_open));
                besides(refused, names.iter().flat_map(|names| names.led_nowhere.take()));
                let mended = mended.unwrap_or_default();
                lost_cause |= mended.lost_cause;
                for one in mended.commands {
                    if !all.contains(&one) {
                        all.push(one);
                    }
                }
                for one in mended.left_out {
                    if !left_out.contains(&one) {
                        left_out.push(one);
                    }
                }
            }
            let mut message = refused["message"].as_str().unwrap_or_default().to_owned();
            let why = not_made(&left_out, &message).filter(|_| all.is_empty());
            message += &why.map_or_else(String::new, |why| format!(". {why}"));
            let mut notes = super::views::strings(&refused[OF_OFFERS]);
            notes.extend(not_offered(&all, &left_out, typed, &message));
            if lost_cause {
                notes.push(takes_no("fact change", "--because"));
            }
            refused["message"] = message.into();
            if !notes.is_empty() {
                refused[OF_OFFERS] = notes.into();
            }
            Box::new(Told::Commands(all, view))
        }
        other => Box::new(other),
    };
    match stop {
        Stop::Offered(mut refused, next) => {
            let next = mend(&mut refused, next);
            Stop::Offered(refused, next)
        }
        Stop::Misread(mut refused, next) => {
            let next = mend(&mut refused, next);
            Stop::Misread(refused, next)
        }
        other => other,
    }
}
