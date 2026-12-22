//! Identities as text: the mark of the store and a number, or the word of a vocabulary datum.

use super::Failure;
use crate::{
    ask::{Network, Reader, Reading},
    capture::instances,
    datum::{vocabulary as v, Content, Id},
    store::Store,
};
use serde_json::{Map, Value};

/// The most of a text that is shown as the name of a datum.
const LONGEST_NAME: usize = 80;

/// What holds for the name of a datum (D56). When several do, all of them.
fn name_of<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Option<String> {
    // A name that cannot be read, such as at a point outside a story, leaves the datum to its own content.
    let states = reader.field(id, v::NAME).ok()?;
    let facts = states.iter().flat_map(|state| match &state.reading {
        Reading::Facts(facts) => facts.as_slice(),
        _ => &[],
    });
    let mut names: Vec<String> = facts.filter_map(|one| as_text(one.fact.content()?)).collect();
    names.dedup();
    (!names.is_empty()).then(|| names.join(" / "))
}

/// Content as a name: whole when it is short.
fn as_text(content: &Content) -> Option<String> {
    let text = match content {
        Content::Text(text) => text.trim().to_owned(),
        Content::Whole(number) => number.to_string(),
        Content::Fraction(number) => number.to_string(),
        Content::Truth(truth) => truth.to_string(),
    };
    let mut short: String = text.chars().take(LONGEST_NAME).collect();
    if short.len() < text.len() {
        short.push('…');
    }
    (!short.is_empty()).then_some(short)
}

pub struct Names<'s> {
    store: &'s dyn Store,
    mark: String,
}

impl<'s> Names<'s> {
    pub fn of(store: &'s dyn Store) -> Result<Self, Failure> {
        Ok(Names {
            store,
            mark: store.mark()?,
        })
    }

    pub fn mark(&self) -> &str {
        &self.mark
    }

    pub fn text(&self, id: Id) -> String {
        match v::ALL.iter().find(|(known, _)| *known == id) {
            Some((_, name)) => (*name).into(),
            None => format!("{}/{}", self.mark, id.0),
        }
    }

    pub fn texts(&self, ids: &[Id]) -> Vec<String> {
        ids.iter().map(|id| self.text(*id)).collect()
    }

    pub fn id(&self, text: &str) -> Result<Id, Failure> {
        if let Some((mark, number)) = text.split_once('/') {
            if let Ok(number) = number.parse() {
                if mark != self.mark {
                    return Err(Failure::new(
                        "another-store",
                        format!("{text} belongs to another store"),
                    ));
                }
                return Ok(Id(number));
            }
        }
        // Words of the vocabulary may be written with hyphens, which is easier in a shell.
        let word = v::named(text).or_else(|| v::named(&text.replace('-', " ")));
        word.ok_or_else(|| Failure::new("not-an-identity", format!("{text:?} is not an identity")))
    }

    /// An instance by its identity or its name.
    pub fn instance(&self, text: Option<&str>) -> Result<Option<Id>, Failure> {
        let Some(text) = text else { return Ok(None) };
        for id in instances(self.store)? {
            if self.said(id)?.as_deref() == Some(text) || self.text(id) == text {
                return Ok(Some(id));
            }
        }
        Err(Failure::new(
            "not-an-instance",
            format!("the store has no instance {text:?}"),
        ))
    }

    pub fn said(&self, id: Id) -> Result<Option<String>, Failure> {
        let datum = self.store.find(id)?;
        Ok(datum.and_then(|datum| match datum.content() {
            Some(Content::Text(text)) => Some(text.clone()),
            _ => None,
        }))
    }

    /// Adds the short texts of the datums an answer mentions, so a reader need not ask for each one.
    pub fn with_names<N: Network + ?Sized>(
        &self,
        mut answer: Value,
        reader: Option<&Reader<'_, N>>,
    ) -> Result<Value, Failure> {
        let mut mentioned = vec![];
        self.mentioned(&answer, &mut mentioned);
        mentioned.sort_unstable();
        mentioned.dedup();
        let mut names = Map::new();
        for id in mentioned {
            let own = || Ok::<_, Failure>(self.store.find(id)?.and_then(|datum| as_text(datum.content()?)));
            let named = reader.and_then(|reader| name_of(reader, id));
            if let Some(name) = named.map_or_else(own, |name| Ok(Some(name)))? {
                names.insert(self.text(id), name.into());
            }
        }
        answer["names"] = names.into();
        Ok(answer)
    }

    fn mentioned(&self, value: &Value, found: &mut Vec<Id>) {
        let mut note = |text: &str| {
            let number = text.strip_prefix(&self.mark).and_then(|rest| rest.strip_prefix('/'));
            found.extend(number.and_then(|number| number.parse().ok()).map(Id));
        };
        match value {
            Value::String(text) => note(text),
            Value::Array(all) => all.iter().for_each(|one| self.mentioned(one, found)),
            Value::Object(all) => {
                all.keys().for_each(|key| note(key));
                // Content is what somebody wrote. It mentions nothing, whatever it looks like.
                all.iter()
                    .filter(|(key, _)| *key != "content")
                    .for_each(|(_, one)| self.mentioned(one, found));
            }
            _ => {}
        }
    }
}
