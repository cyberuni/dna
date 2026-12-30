//! The commands of the group `datum` that 0.1.0 had. Each one is refused, and tells the command of today (reach#R1050).

use super::{
    facts::{command, written},
    names::{is_identity, Names},
    old_thread::{saying_why, settings, Part},
    run::{Stop, Told},
    steps::{Word, REST},
    Asked,
};
use crate::service::is_a_word;
use clap::Args;
use serde_json::{json, Value};

#[derive(Args)]
pub struct Get {
    ids: Vec<String>,
    #[arg(long, short = 'i', alias = "instance", env = "DNA_VIEW")]
    pub view: Option<String>,
}

#[derive(Args)]
pub struct Find {
    #[arg(allow_negative_numbers = true)]
    words: Vec<String>,
    #[command(flatten)]
    asked: Asked,
}

/// What was left out, by a role or by a condition as JSON.
#[derive(Args)]
struct Only {
    #[arg(long)]
    without: Vec<String>,
    #[arg(long)]
    after: Option<String>,
}

#[derive(Args)]
pub struct Connections {
    to: Option<String>,
    #[arg(long)]
    role: Option<String>,
    #[arg(long)]
    corrected_too: bool,
    #[command(flatten)]
    only: Only,
    #[command(flatten)]
    part: Part,
    #[command(flatten)]
    asked: Asked,
}

#[derive(Args)]
pub struct Capture {
    json: Option<String>,
}

/// Whether a request takes this text for a role as it stands.
fn is_known(text: &str) -> bool {
    is_identity(text) || is_a_word(text)
}

fn gone(message: &str, offered: Vec<Vec<Word>>, view: Option<&String>) -> Stop {
    let refused = json!({ "cause": "not-understood", "message": message });
    Stop::misread(refused, Told::Commands(offered, view.cloned()))
}

fn shows(id: &str) -> Vec<Word> {
    [command(&["datum", "show"]), written(&[id])].concat()
}

impl Get {
    pub fn told(&self, names: Option<&Names<'_>>) -> Stop {
        let offered = match self.ids.is_empty() {
            true => vec![command(&["datum", "show", "--help"])],
            false => {
                saying_why(names, &self.ids);
                self.ids.iter().map(|id| shows(id)).collect()
            }
        };
        gone(
            "`datum get` is now `datum show`, which takes one datum and shows all about it",
            offered,
            self.view.as_ref(),
        )
    }
}

impl Find {
    pub fn told(&self, names: Option<&Names<'_>>) -> Stop {
        let message =
            "`datum find` is gone: use `datum search <text>` to find by words, or `datum show <alias>` for what \
                       an alias leads to";
        let text: Vec<&str> = self.words.iter().map(String::as_str).collect();
        if text.is_empty() {
            return gone(message, vec![command(&["datum", "search", "--help"])], None);
        }
        let mut search = command(&["datum", "search"]);
        let settings = settings(&self.asked, names);
        // What was one text is searched for as words, also when it has a `=`, a `<` or a `>`.
        if text
            .iter()
            .any(|word| word.starts_with('-') || word.contains(['=', '<', '>']))
        {
            search.extend(settings);
            search.push(REST.into());
            search.extend(written(&text));
        } else {
            search.extend(written(&text));
            search.extend(settings);
        }
        gone(message, vec![search], self.asked.view.as_ref())
    }
}

impl Connections {
    pub fn told(&self, names: Option<&Names<'_>>) -> Stop {
        let Some(to) = &self.to else {
            let offered = vec![command(&["datum", "show", "--help"])];
            return gone("`datum connections` is now `datum show`", offered, None);
        };
        let mut offered = vec![[shows(to), settings(&self.asked, names)].concat()];
        let mut message = "`datum connections` is now `datum show`, which shows what links to a datum".to_owned();
        if let Some(request) = self.request(to) {
            message += ". One role or a condition is asked for with the request `connecting`";
            // The view is in the request, and `request` takes none.
            let mut words = command(&["request"]);
            words.extend(written(&[&request.to_string()]));
            if self.asked.view.is_none() {
                offered.push(words);
            } else {
                offered[0].extend(command(&["--view", self.asked.view.as_deref().unwrap_or_default()]));
                offered.push(words);
                return gone(&message, offered, None);
            }
        }
        gone(&message, offered, self.asked.view.as_ref())
    }

    /// The request that asks what was typed, when that is more than `datum show` tells. A request names each datum by its
    /// identity or as a word, so an alias or a name gives none.
    fn request(&self, to: &str) -> Option<Value> {
        let asks_more = self.role.is_some()
            || self.corrected_too
            || !self.only.without.is_empty()
            || self.only.after.is_some()
            || !self.part.json().is_null();
        let is_plain = is_identity(to)
            && self.role.as_deref().is_none_or(is_known)
            && self
                .only
                .without
                .iter()
                .all(|text| text.starts_with('{') || is_known(text))
            && self.only.after.as_ref().is_none_or(|after| is_identity(after))
            && self.asked.only.iter().all(|one| is_identity(one))
            && self.asked.scopes.iter().all(|one| one == "none" || is_identity(one));
        if !asks_more || !is_plain || self.asked.view.is_none() {
            return None;
        }
        let mut without = vec![];
        for text in &self.only.without {
            without.push(match text.starts_with('{') {
                true => serde_json::from_str(text).ok()?,
                false => json!({ "role": text }),
            });
        }
        let mut asked = self.asked.json();
        if let Some(asked) = asked.as_object_mut() {
            asked.retain(|_, value| !value.is_null());
        }
        let mut request = json!({ "do": "connecting", "connects": [{ "to": to }], "asked": asked });
        if let Some(role) = &self.role {
            request["connects"][0]["role"] = role.as_str().into();
        }
        if self.corrected_too {
            request["corrected_too"] = true.into();
        }
        if !without.is_empty() {
            request["without"] = without.into();
        }
        if let Some(after) = &self.only.after {
            request["after"] = after.as_str().into();
        }
        if !self.part.json().is_null() {
            request["part"] = self.part.json();
        }
        Some(request)
    }
}

impl Capture {
    pub fn told(&self) -> Stop {
        let written_as = self
            .json
            .as_deref()
            .and_then(|text| serde_json::from_str::<Value>(text).ok());
        let offered = match written_as {
            Some(Value::Object(capture)) => {
                let mut request = json!({ "do": "capture" });
                for (name, value) in capture {
                    request[&name] = value;
                }
                request["do"] = "capture".into();
                [command(&["request"]), written(&[&request.to_string()])].concat()
            }
            _ => command(&["request", "--help"]),
        };
        gone(
            "`datum capture` is now `request` with \"do\": \"capture\" in the request",
            vec![offered],
            None,
        )
    }
}
