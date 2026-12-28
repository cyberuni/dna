//! Tells who typed the name of a word of DNA without its prefix, such as `name`, that DNA has a word of its own
//! (reach#R1281). The text means a field of the person, and what is offered here only puts the value where it was meant.

use super::{
    facts::{self, command, pair, written},
    names::Names,
    offers::{self, TYPE},
    run::{Stop, Told},
    steps::Word,
};
use crate::service::{caseless, word_without_prefix};
use serde_json::{json, Value};

/// A text that was typed as a field and is a word of DNA without its prefix, with the value that was typed for it.
pub struct WordBeside {
    text: String,
    word: &'static str,
    value: Option<String>,
    /// It is told only where a fact is in the field of the word. `dna:type` takes no new fact (store#R1294), and what
    /// 0.1.0 called a word by another name, such as `voice`, is most often meant as a field of the person.
    only_held: bool,
}

/// What a value is typed for.
#[derive(Clone, Copy, PartialEq)]
pub enum For {
    /// The command adds or changes a value, by this verb.
    Value(&'static str),
    /// The command takes a value away.
    Removal,
}

impl WordBeside {
    /// None for one that is told only where a fact is in the field of the word.
    pub fn of(text: &str, value: Option<&str>) -> Option<Self> {
        Self::of_any(text, value).filter(|one| !one.only_held)
    }

    /// The same, also for such a one. Whether it is told goes by the thing (see `is_of`).
    pub fn of_any(text: &str, value: Option<&str>) -> Option<Self> {
        let word = word_without_prefix(text)?;
        let is_its_name = caseless(text.trim()).replace(['-', ' '], "_") == word.trim_start_matches("dna:");
        Some(WordBeside {
            word,
            only_held: word == TYPE || !is_its_name,
            text: text.into(),
            value: value.map(Into::into),
        })
    }

    /// The same for a text that is typed for a thing.
    pub fn of_thing(text: &str, names: &Names<'_>, thing: impl FnOnce() -> Option<String>) -> Option<Self> {
        Self::of_any(text, None).filter(|one| !one.only_held || one.is_of(names, thing().as_deref()))
    }

    /// Whether anything is said of it for this thing (reach#R1281).
    pub fn is_of(&self, names: &Names<'_>, thing: Option<&str>) -> bool {
        let has_one = |thing| facts::holding(names, thing, self.word).is_ok_and(|held| !held.is_empty());
        !self.only_held || thing.is_some_and(has_one)
    }

    /// Whether the field of the person holds a value for the thing, apart from those that a command `made`. Then that field
    /// is what was meant (reach#R1281).
    pub fn is_of_person(&self, names: &Names<'_>, thing: &str, made: &[&str]) -> bool {
        let Ok(Some(field)) = names.field_if_any(&self.text) else {
            return false;
        };
        let is_other = |one: &Value| !one["fact"].as_str().is_some_and(|fact| made.contains(&fact));
        facts::holding(names, thing, &field).is_ok_and(|held| held.iter().any(is_other))
    }

    /// Whether it is told only where a fact is in the field of the word.
    pub fn is_only_held(&self) -> bool {
        self.only_held
    }

    /// Those of some `field=value`, each text once.
    pub fn all_of(pairs: &[String]) -> Vec<Self> {
        let mut found: Vec<Self> = vec![];
        for (text, value) in pairs.iter().filter_map(|word| pair(word)) {
            if let Some(one) = WordBeside::of_any(text, Some(value)) {
                if !found.iter().any(|known| known.text == one.text) {
                    found.push(one);
                }
            }
        }
        found
    }

    /// What DNA has for this text. With a thing, also what it is called.
    pub fn note(&self, names: &Names<'_>, thing: Option<&str>) -> Result<String, Stop> {
        let (text, word) = (&self.text, self.word);
        if word == TYPE {
            return Ok(format!(
                "{text:?} is a field of a person. This thing also has a fact in {word:?}, from an older DNA"
            ));
        }
        // Nobody may have made the field.
        let mut note = match names.field_if_any(text) {
            Ok(None) => format!("DNA has a word of its own for {text:?}, {word:?}"),
            _ => format!("{text:?} is a field of a person, and DNA has a word of its own, {word:?}"),
        };
        if let ("dna:name", Some(thing)) = (word, thing) {
            let (held, _, _) = facts::held_in(names, thing, word, &Value::Null)?;
            let called: Vec<String> = held.iter().map(|one| one["value"].to_string()).collect();
            note += &match called.is_empty() {
                true => ". This thing has no name there".to_owned(),
                false => format!(". There this thing is called {}", called.join(" and ")),
            };
        }
        Ok(note)
    }

    pub fn word(&self) -> &'static str {
        self.word
    }

    /// The same, for a command that erases only what is in the field of the person.
    pub fn stays(&self, names: &Names<'_>, thing: Option<&str>) -> Result<String, Stop> {
        Ok(format!(
            "{}. What is in {:?} stays",
            self.note(names, thing)?,
            self.word
        ))
    }

    /// The command that puts the value where it was meant, or shows what is there. `ends` adds the options that were typed.
    pub fn instead(
        &self,
        names: &Names<'_>,
        thing: &str,
        what: For,
        ends: &dyn Fn(Vec<Word>) -> Vec<Word>,
    ) -> Result<Vec<Word>, Stop> {
        let shows = || [command(&["fact", "show"]), written(&[thing, self.word])].concat();
        let (For::Value(verb), Some(value), true) = (what, &self.value, self.word != TYPE) else {
            return Ok(shows());
        };
        let verb = match offers::verb_for(names, thing, (Some(self.word), true), verb)? {
            "show" => return Ok(shows()),
            verb => verb,
        };
        let word = format!("{}={value}", self.word);
        Ok(ends([command(&["fact", verb]), written(&[thing, &word])].concat()))
    }
}

/// What is said of all of them, and what is offered, but for those of which `is_of_person` says that the field of the person
/// was meant.
pub fn told(
    all: &[WordBeside],
    names: &Names<'_>,
    thing: &str,
    what: For,
    ends: &dyn Fn(Vec<Word>) -> Vec<Word>,
    is_of_person: &dyn Fn(&WordBeside) -> bool,
) -> Result<(Vec<String>, Vec<Vec<Word>>), Stop> {
    let all: Vec<&WordBeside> = all.iter().filter(|one| one.is_of(names, Some(thing))).collect();
    let notes = all
        .iter()
        .map(|one| one.note(names, Some(thing)))
        .collect::<Result<_, _>>()?;
    let offered = all
        .iter()
        .filter(|one| !is_of_person(one))
        .map(|one| one.instead(names, thing, what, ends))
        .collect::<Result<_, _>>()?;
    Ok((notes, offered))
}

/// A refusal that says it too, unless it does already.
pub fn refused(all: &[WordBeside], names: &Names<'_>, thing: Option<&str>, stop: Stop) -> Stop {
    let say = |mut refused: Value| {
        let mut message = refused["message"].as_str().unwrap_or_default().to_owned();
        let is_said = |one: &&WordBeside, message: &str| !message.contains(one.word) && one.is_of(names, thing);
        for one in all.iter().filter(|one| is_said(one, &message)).collect::<Vec<_>>() {
            // What the thing is called is only a help. The refusal stands without it.
            let note = one.note(names, thing).or_else(|_| one.note(names, None));
            message += &note.map_or_else(|_| String::new(), |note| format!(". {note}"));
        }
        refused["message"] = message.into();
        refused
    };
    match stop {
        Stop::Refused(refused) => Stop::Refused(say(refused)),
        Stop::Offered(refused, next) => Stop::Offered(say(refused), next),
        Stop::Misread(refused, next) => Stop::Misread(say(refused), next),
        other => other,
    }
}

/// The words of a command with each such field by the name of its word.
pub fn with_words(words: &[String]) -> Option<Vec<String>> {
    let mut is_other = false;
    let all = words.iter().map(|typed| {
        let (text, rest) = pair(typed).map_or((typed.as_str(), None), |(text, value)| (text, Some(value)));
        match (WordBeside::of(text, None).map(|one| one.word), rest) {
            (Some(word), Some(value)) => {
                is_other = true;
                format!("{word}={value}")
            }
            (Some(word), None) => {
                is_other = true;
                word.to_owned()
            }
            (None, _) => typed.clone(),
        }
    });
    let all = all.collect();
    is_other.then_some(all)
}

/// The refusal of a field that holds nothing, with what is offered in its place.
pub fn nothing_held(message: String, offered: Vec<Vec<Word>>, view: String) -> Stop {
    let refused = json!({ "cause": "no-fact", "message": message });
    Stop::offered(refused, Told::Commands(offered, Some(view)))
}

/// A question that names no field that is there, with itself offered by the names of the words of DNA. `options` are those
/// that take a field.
pub fn again(stop: Stop, typed: &[String], options: &[&str], names: &Names<'_>) -> Stop {
    let is_option = |word: &str| options.contains(&word);
    let mut words = vec![];
    let mut is_other = false;
    for (at, word) in typed.iter().enumerate() {
        let (before, text) = match word.split_once('=') {
            Some((option, text)) if is_option(option) => (format!("{option}="), text),
            _ if at > 0 && is_option(&typed[at - 1]) => (String::new(), word.as_str()),
            _ => {
                words.push(word.clone());
                continue;
            }
        };
        let with = WordBeside::of(text, None).map(|one| one.word);
        is_other |= with.is_some();
        words.push(format!("{before}{}", with.unwrap_or(text)));
    }
    match stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) if is_other => {
            Stop::offered(refused, Told::Again(words, names.view_if_any().map(Into::into)))
        }
        other => other,
    }
}
