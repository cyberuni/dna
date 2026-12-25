//! Who or what a text names: an identity, a word of DNA, a handle, or, for a person, the name of one that the view includes.

use super::run::{Stop, Told};
use crate::service::{has_word, renamed, Client};
use serde_json::{json, Value};
use std::{cell::RefCell, collections::HashMap, time::Duration};

/// Looks a text up in the store. It records nothing.
pub struct Names<'a> {
    client: &'a Client,
    /// The view in use, as the command or the environment named it.
    view: Option<String>,
    /// How each datum that was looked up was typed, so that the next command says it the same way.
    typed: RefCell<HashMap<String, String>>,
}

/// An identity is a mark, a slash, and the number that a store gave. Anything else is not taken for one.
pub fn is_identity(text: &str) -> bool {
    let number = text.split_once('/').and_then(|(_, number)| number.parse::<u64>().ok());
    number.is_some_and(|number| number > 0 && i64::try_from(number).is_ok())
}

pub fn no_view() -> Stop {
    Stop::refused("no-view", "no view is named: give --view, or set DNA_VIEW")
}

/// Texts of a list of identities, on one line.
pub fn listed(ids: &[String]) -> String {
    ids.join(", ")
}

impl<'a> Names<'a> {
    pub fn new(client: &'a Client, view: Option<&str>) -> Self {
        Names {
            client,
            view: view.map(Into::into),
            typed: RefCell::default(),
        }
    }

    pub fn ask(&self, request: &Value) -> Result<Value, Stop> {
        Ok(self.client.ask(request, Duration::ZERO)?)
    }

    pub fn view(&self) -> Result<&str, Stop> {
        self.view.as_deref().ok_or_else(no_view)
    }

    /// The view in use when one is named. A request that needs one refuses without it.
    pub fn view_if_any(&self) -> Option<&str> {
        self.view.as_deref()
    }

    /// The settings of a question about the present, in the view in use.
    pub fn now(&self) -> Result<Value, Stop> {
        Ok(json!({ "view": self.view()? }))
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

    /// What a handle leads to now, in the view in use.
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
        let mut message = format!("{text:?} is no identity, no word of DNA, and no handle of a datum");
        if let Some(new) = renamed::word(text) {
            message += &format!(". The word {text:?} is now {new:?}");
        }
        let next = match &self.view {
            Some(view) if has_word(text) => Told::Search(text.into(), view.clone()),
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
            Some(word) => {
                self.only_the_word(text, &word, text)?;
                Some(word)
            }
            None => self.one_of(text, text)?,
        };
        if let Some(id) = &found {
            self.keep(id, text);
        }
        Ok(found)
    }

    /// Refuses a text that became a word of DNA in a rename, when a person had given it as this handle before. Taking the
    /// word would read or change something else than it did (D144).
    fn only_the_word(&self, text: &str, word: &str, handle: &str) -> Result<(), Stop> {
        if !renamed::is_new_word(text) || self.view.is_none() {
            return Ok(());
        }
        let mut found = self.handle(handle)?;
        found.retain(|one| one != word);
        if found.is_empty() {
            return Ok(());
        }
        found.insert(0, word.into());
        Err(self.several(text, &found))
    }

    /// Refuses the old name of a word for a new field, when facts of this store are in the field of that word. They are
    /// shown under its new name, so a field with the old one would part them from what is said next (D144).
    pub fn not_an_old_field(&self, text: &str) -> Result<(), Stop> {
        let Some(new) = renamed::word(text) else {
            return Ok(());
        };
        let Some(word) = self.word(new)? else {
            return Ok(());
        };
        let mut asked = self.now()?;
        asked["only"] = "every".into();
        let connects = json!([{ "role": "field", "to": word }]);
        let answer = self.ask(&json!({
            "do": "connecting", "connects": connects, "corrected_too": true, "asked": asked, "part": { "most": 1 },
        }))?;
        match answer["answers"][0]["datums"]
            .as_array()
            .is_some_and(|all| !all.is_empty())
        {
            true => Err(self.none(text)),
            false => Ok(()),
        }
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
        let handle = format!("field:{text}");
        if let Some(id) = self.found(text)? {
            self.only_the_word(text, &id, &handle)?;
            return Ok(Some(id));
        }
        let found = self.one_of(text, &handle)?;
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

    /// The view in use, as the list of views shows it.
    pub fn view_entry(&self) -> Result<Value, Stop> {
        let named = self.view()?;
        let answer = self.ask(&json!({ "do": "views" }))?;
        let mut all = answer["views"].as_array().into_iter().flatten();
        all.find(|one| one["id"] == named || one["name"] == named)
            .cloned()
            .ok_or_else(|| Stop::refused("not-a-view", format!("the store has no view {named:?}")))
    }

    pub fn included(&self) -> Result<Vec<String>, Stop> {
        let entry = self.view_entry()?;
        let includes = entry["includes"].as_array().into_iter().flatten();
        Ok(includes.filter_map(Value::as_str).map(Into::into).collect())
    }

    /// Those that the view in use includes and that have this name: what the field `name` holds, or, for one with no
    /// such fact, its content.
    pub fn included_named(&self, name: &str) -> Result<Vec<String>, Stop> {
        self.named_among(&self.included()?, name)
    }

    /// Those of these datums that have this name.
    pub fn named_among(&self, all: &[String], name: &str) -> Result<Vec<String>, Stop> {
        let mut named = vec![];
        for one in all {
            let question = json!({ "do": "state", "thing": one, "field": "name", "asked": self.now()? });
            let answer = self.ask(&question)?;
            let states = answer["state"].as_array().into_iter().flatten();
            let mut facts = states.flat_map(|state| state["facts"].as_array().into_iter().flatten());
            let is_named = match facts.next() {
                Some(first) => first["content"] == name || facts.any(|fact| fact["content"] == name),
                None => self.ask(&json!({ "do": "get", "ids": [one] }))?["datums"][0]["content"] == name,
            };
            if is_named {
                named.push(one.clone());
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
                let mut named = self.included_named(text)?;
                match named.len() {
                    1 => named.remove(0),
                    0 => {
                        let message = format!("the view {} includes nobody with the name {text:?}", self.view()?);
                        let refused = json!({ "cause": "no-such-included", "message": message });
                        return Err(Stop::offered(refused, Told::Views));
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
