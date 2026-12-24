//! Who or what a text names: an identity, a word of DNA, a handle, or, for a person, the name of a voice.

use super::run::{Stop, Told};
use crate::service::{has_word, Client};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::HashMap, time::Duration};

/// Looks a text up in the store. It records nothing.
pub struct Names<'a> {
    client: &'a Client,
    /// The instance in use, as the command or the environment named it.
    instance: Option<String>,
    /// How each datum that was looked up was typed, so that the next command says it the same way.
    typed: RefCell<HashMap<String, String>>,
}

/// An identity is a mark, a slash, and the number that a store gave. Anything else is not taken for one.
pub fn is_identity(text: &str) -> bool {
    let number = text.split_once('/').and_then(|(_, number)| number.parse::<u64>().ok());
    number.is_some_and(|number| number > 0 && i64::try_from(number).is_ok())
}

pub fn no_instance() -> Stop {
    Stop::refused(
        "no-instance",
        "no instance is named: give --instance, or set DNA_INSTANCE",
    )
}

/// Texts of a list of identities, on one line.
pub fn listed(ids: &[String]) -> String {
    ids.join(", ")
}

impl<'a> Names<'a> {
    pub fn new(client: &'a Client, instance: Option<&str>) -> Self {
        Names {
            client,
            instance: instance.map(Into::into),
            typed: RefCell::default(),
        }
    }

    pub fn ask(&self, request: &Value) -> Result<Value, Stop> {
        Ok(self.client.ask(request, Duration::ZERO)?)
    }

    pub fn instance(&self) -> Result<&str, Stop> {
        self.instance.as_deref().ok_or_else(no_instance)
    }

    /// The instance in use when one is named. A request that needs one refuses without it.
    pub fn instance_if_any(&self) -> Option<&str> {
        self.instance.as_deref()
    }

    /// The settings of a question about the present, in the instance in use.
    pub fn now(&self) -> Result<Value, Stop> {
        Ok(json!({ "instance": self.instance()? }))
    }

    /// How a datum was named by the command, or its identity.
    pub fn typed(&self, id: &str) -> String {
        self.typed.borrow().get(id).cloned().unwrap_or_else(|| id.into())
    }

    fn keep(&self, id: &str, text: &str) {
        if id != text {
            self.typed.borrow_mut().insert(id.into(), text.into());
        }
    }

    /// The word of the starting vocabulary that a text is, when it is one.
    pub fn word(&self, text: &str) -> Result<Option<String>, Stop> {
        if is_identity(text) {
            return Ok(None);
        }
        match self.client.ask(&json!({ "do": "get", "ids": [text] }), Duration::ZERO) {
            Ok(answer) => Ok(answer["datums"][0]["id"].as_str().map(Into::into)),
            Err(refused) if refused["cause"] == "not-an-identity" => Ok(None),
            Err(refused) => Err(refused.into()),
        }
    }

    /// What a handle leads to now, in the instance in use.
    pub fn handle(&self, handle: &str) -> Result<Vec<String>, Stop> {
        let answer = self.ask(&json!({ "do": "handle", "handle": handle, "asked": self.now()? }))?;
        let found = answer["datums"].as_array().into_iter().flatten();
        Ok(found.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// The one datum that a handle leads to, when it leads to any.
    fn one_of(&self, text: &str, handle: &str) -> Result<Option<String>, Stop> {
        let mut found = self.handle(handle)?;
        if found.len() > 1 {
            return Err(self.several(text, &found));
        }
        Ok(found.pop())
    }

    fn several(&self, text: &str, found: &[String]) -> Stop {
        let message = format!("{text:?} leads to {} datums: {}", found.len(), listed(found));
        let refused = json!({ "cause": "several-named", "message": message, "found": found });
        Stop::offered(refused, Told::Get(found.to_vec()))
    }

    /// A text that is a handle of no datum. What it says can still be searched for.
    fn none(&self, text: &str) -> Stop {
        let message = format!("{text:?} is no identity, no word of DNA, and no handle of a datum");
        let next = match &self.instance {
            Some(instance) if has_word(text) => Told::Search(text.into(), instance.clone()),
            _ => Told::Recent,
        };
        Stop::offered(json!({ "cause": "not-named", "message": message }), next)
    }

    /// The datum that a text stands for, when it stands for one.
    fn found(&self, text: &str) -> Result<Option<String>, Stop> {
        if is_identity(text) {
            return Ok(Some(text.into()));
        }
        let found = match self.word(text)? {
            Some(word) => Some(word),
            None => self.one_of(text, text)?,
        };
        if let Some(id) = &found {
            self.keep(id, text);
        }
        Ok(found)
    }

    pub fn datum(&self, text: &str) -> Result<String, Stop> {
        self.found(text)?.ok_or_else(|| self.none(text))
    }

    pub fn datums(&self, texts: &[String]) -> Result<Vec<String>, Stop> {
        texts.iter().map(|text| self.datum(text)).collect()
    }

    pub fn optional(&self, text: Option<&String>) -> Result<Option<String>, Stop> {
        text.map(|text| self.datum(text)).transpose()
    }

    /// The field that a text stands for, or `None` when there is none yet.
    pub fn field_if_any(&self, text: &str) -> Result<Option<String>, Stop> {
        if let Some(id) = self.found(text)? {
            return Ok(Some(id));
        }
        let found = self.one_of(text, &format!("field:{text}"))?;
        if let Some(id) = &found {
            self.keep(id, text);
        }
        Ok(found)
    }

    pub fn field(&self, text: &str) -> Result<String, Stop> {
        self.field_if_any(text)?.ok_or_else(|| self.none(text))
    }

    pub fn fields(&self, texts: &[String]) -> Result<Vec<String>, Stop> {
        texts.iter().map(|text| self.field(text)).collect()
    }

    /// The instance in use, as the list of instances shows it.
    pub fn instance_entry(&self) -> Result<Value, Stop> {
        let named = self.instance()?;
        let answer = self.ask(&json!({ "do": "instances" }))?;
        let mut all = answer["instances"].as_array().into_iter().flatten();
        all.find(|one| one["id"] == named || one["name"] == named)
            .cloned()
            .ok_or_else(|| Stop::refused("not-an-instance", format!("the store has no instance {named:?}")))
    }

    pub fn voices(&self) -> Result<Vec<String>, Stop> {
        let entry = self.instance_entry()?;
        let voices = entry["voices"].as_array().into_iter().flatten();
        Ok(voices.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// The voices of the instance in use that have this name: what the field `name` holds, or, for a voice with no
    /// such fact, its content.
    pub fn voices_named(&self, name: &str) -> Result<Vec<String>, Stop> {
        let mut named = vec![];
        for voice in self.voices()? {
            let question = json!({ "do": "state", "thing": voice, "field": "name", "asked": self.now()? });
            let answer = self.ask(&question)?;
            let states = answer["state"].as_array().into_iter().flatten();
            let mut facts = states.flat_map(|state| state["facts"].as_array().into_iter().flatten());
            let is_named = match facts.next() {
                Some(first) => first["content"] == name || facts.any(|fact| fact["content"] == name),
                None => self.ask(&json!({ "do": "get", "ids": [voice] }))?["datums"][0]["content"] == name,
            };
            if is_named {
                named.push(voice);
            }
        }
        Ok(named)
    }

    pub fn not_a_person(word: &str) -> Stop {
        let message =
            format!("{word} is a word of DNA itself, and no person. Use another name, or the identity of the person");
        Stop::refused("not-a-person", message)
    }

    /// The person that a text stands for. No person is made.
    pub fn person(&self, text: &str) -> Result<String, Stop> {
        if is_identity(text) {
            return Ok(text.into());
        }
        if self.word(text)?.is_some() {
            return Err(Self::not_a_person(text));
        }
        let found = match self.one_of(text, text)? {
            Some(id) => id,
            None => {
                let mut named = self.voices_named(text)?;
                match named.len() {
                    1 => named.remove(0),
                    0 => {
                        let message = format!("no voice of the instance {} has the name {text:?}", self.instance()?);
                        let refused = json!({ "cause": "no-such-voice", "message": message });
                        return Err(Stop::offered(refused, Told::Instances));
                    }
                    _ => return Err(self.several(text, &named)),
                }
            }
        };
        self.keep(&found, text);
        Ok(found)
    }

    pub fn people(&self, texts: &[String]) -> Result<Vec<String>, Stop> {
        texts.iter().map(|text| self.person(text)).collect()
    }
}
