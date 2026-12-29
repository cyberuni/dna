//! Tells who typed the name of a word of DNA without its prefix, such as `name`, that DNA has a word of its own
//! (reach#R1281). The text means a field of the person, and what is offered here only puts the value where it was meant.

use super::{
    facts::{self, command, pair, written},
    names::Names,
    offers,
    run::{Stop, Told},
    steps::Word,
};
use crate::service::{caseless, why_no_fact, word_without_prefix};
use serde_json::{json, Value};

/// The word for what a thing is. A text `type` is most often meant as a field of the person.
const TYPE: &str = "dna:type";
/// The word for who recorded a thing, which DNA fills in.
const BY: &str = "dna:by";

/// A text that was typed as a field and is a word of DNA without its prefix, with the value that was typed for it.
pub struct WordBeside {
    text: String,
    word: &'static str,
    value: Option<String>,
    /// It is told only where a fact is in the field of the word. `dna:type` takes no new fact (store#R1294), and what
    /// 0.1.0 called a word by another name, such as `voice`, is most often meant as a field of the person.
    only_held: bool,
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

    /// The same for a text that names a field of a person in any way: by its alias, with `field:` before it or not, or by
    /// its identity. The field itself is asked for the alias that DNA would read as its word.
    pub fn of_field(text: &str, field: &str, names: &Names<'_>) -> Result<Option<Self>, Stop> {
        if word_without_prefix(text).is_some() {
            return Ok(Self::of_any(text, None));
        }
        let all = names.ask(&json!({ "do": "aliases", "of": field, "asked": { "all": true } }))?;
        let all = all["aliases"].as_array().into_iter().flatten();
        let mut all = all.filter_map(|one| one["alias"].as_str()?.strip_prefix("field:"));
        Ok(all.find_map(|alias| Self::of_any(alias, None)))
    }

    /// The same for a text that is typed for a thing.
    pub fn of_thing(text: &str, names: &Names<'_>, thing: impl FnOnce() -> Option<String>) -> Option<Self> {
        Self::of_any(text, None).filter(|one| one.is_of(names, thing().as_deref()))
    }

    /// Whether anything is said and offered of it for this thing, by what the thing holds now (reach#R1281). A command asks
    /// before it records. A field of the person that holds a value is one like any other.
    pub fn is_of(&self, names: &Names<'_>, thing: Option<&str>) -> bool {
        let holds = |field: &str| {
            let held = thing.map(|thing| facts::holding(names, thing, field));
            held.is_some_and(|held| held.is_ok_and(|held| !held.is_empty()))
        };
        let of_person = names.field_if_any(&self.text).ok().flatten();
        !of_person.is_some_and(|field| holds(&field)) && (!self.only_held || holds(self.word))
    }

    /// Whether it is told only where a fact is in the field of the word.
    pub fn is_only_held(&self) -> bool {
        self.only_held
    }

    /// Those of some `field=value` for a thing, each text once.
    pub fn all_of(pairs: &[String], names: &Names<'_>, thing: impl Fn() -> Option<String>) -> Vec<Self> {
        let mut found: Vec<Self> = vec![];
        for (text, value) in pairs.iter().filter_map(|word| pair(word)) {
            if let Some(one) = WordBeside::of_any(text, Some(value)) {
                if !found.iter().any(|known| known.text == one.text) && one.is_of(names, thing().as_deref()) {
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
        if let (BY, Some(thing)) = (word, thing) {
            let known = names.ask(&json!({ "do": "get", "ids": [thing], "view": names.view_if_any() }))?;
            let by = known["datums"][0]["recording"]["by"].as_str().unwrap_or_default();
            let who = known["names"][by].as_str().unwrap_or(by);
            note += &format!(". {who} recorded this thing");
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

    /// The command that shows what is in the field of the word.
    pub fn shows(&self, thing: &str) -> Vec<Word> {
        [command(&["fact", "show"]), written(&[thing, self.word])].concat()
    }

    /// The command that puts a value that was added where it was meant, or shows what is there. `ends` adds the options that
    /// were typed.
    fn instead(
        &self,
        names: &Names<'_>,
        thing: &str,
        ends: &dyn Fn(Vec<Word>) -> Vec<Word>,
    ) -> Result<Vec<Word>, Stop> {
        let (Some(value), true) = (&self.value, why_no_fact(self.word).is_none()) else {
            return Ok(self.shows(thing));
        };
        let verb = match offers::verb_for(names, thing, (Some(self.word), true), "change")? {
            "show" => return Ok(self.shows(thing)),
            verb => verb,
        };
        let word = format!("{}={value}", self.word);
        Ok(ends([command(&["fact", verb]), written(&[thing, &word])].concat()))
    }
}

/// What is said of all of them once their values were added, and what is offered.
pub fn told(
    all: &[WordBeside],
    names: &Names<'_>,
    thing: &str,
    ends: &dyn Fn(Vec<Word>) -> Vec<Word>,
) -> Result<(Vec<String>, Vec<Vec<Word>>), Stop> {
    let notes = all.iter().map(|one| one.note(names, Some(thing)));
    let offered = all.iter().map(|one| one.instead(names, thing, ends));
    Ok((notes.collect::<Result<_, _>>()?, offered.collect::<Result<_, _>>()?))
}

/// A refusal that says it too, unless it does already.
pub fn refused(all: &[WordBeside], names: &Names<'_>, thing: Option<&str>, stop: Stop) -> Stop {
    let say = |mut refused: Value| {
        let mut message = refused["message"].as_str().unwrap_or_default().to_owned();
        let is_said = |one: &&WordBeside, message: &str| !message.contains(one.word);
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

/// The words of a question with each such field by the name of its word. Who recorded something is a link, so a value
/// that leads to nobody stays as it was typed.
pub fn with_words(names: &Names<'_>, words: &[String]) -> Option<Vec<String>> {
    let mut is_other = false;
    let all = words.iter().map(|typed| {
        let (text, rest) = pair(typed).map_or((typed.as_str(), None), |(text, value)| (text, Some(value)));
        match (WordBeside::of(text, None).map(|one| one.word), rest) {
            (Some(BY), Some(value)) => {
                let to = value.strip_prefix('@').unwrap_or(value);
                let leads = names.datum(to).is_ok();
                is_other |= leads;
                if leads {
                    format!("{BY}=@{to}")
                } else {
                    typed.clone()
                }
            }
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
        let (field, value) = pair(text).map_or((text, None), |(field, value)| (field, Some(value)));
        let with = WordBeside::of(field, None).map(|one| one.word);
        is_other |= with.is_some();
        words.push(match (with, value) {
            (Some(word), Some(value)) => format!("{before}{word}={value}"),
            (Some(word), None) => format!("{before}{word}"),
            (None, _) => word.clone(),
        });
    }
    match stop {
        Stop::Refused(refused) | Stop::Offered(refused, _) if is_other => {
            Stop::offered(refused, Told::Again(words, names.view_if_any().map(Into::into)))
        }
        other => other,
    }
}
