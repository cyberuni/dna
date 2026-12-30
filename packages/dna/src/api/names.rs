//! Identities as text: the mark of the store and a number, or the word of a vocabulary datum.

use super::{renamed, Failure};
use crate::{
    ask::{Network, Reader, Reading},
    capture::{is_removed_view, view_replaced_by},
    datum::{vocabulary as v, Content, Id, Kind},
    store::Store,
};
use serde_json::{Map, Value};
use std::{collections::HashSet, rc::Rc};

/// The most of a text that is shown as the name of a datum.
const LONGEST_NAME: usize = 80;

/// What holds for the name of a datum (D56). When several do, all of them.
pub(super) fn names_of<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Vec<Content> {
    // An answer can mention thousands, and most of what it mentions is a fact or a recording, which has no name.
    if !reader.may_be_named(id).unwrap_or(false) {
        return vec![];
    }
    // A name that cannot be read, such as at a point outside a story, leaves the datum to its own content.
    let states = reader.field(id, v::NAME).unwrap_or_default();
    let facts = states.iter().flat_map(|state| match &state.reading {
        Reading::Facts(facts) => facts.as_slice(),
        _ => &[],
    });
    facts.filter_map(|one| one.fact.content().cloned()).collect()
}

fn joined(names: &[Content]) -> Option<String> {
    let mut names: Vec<String> = names.iter().filter_map(as_text).collect();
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

/// Content as a name, where it is no more than a text.
pub(super) fn short(content: Option<&Content>) -> Option<String> {
    as_text(content?)
}

/// Words of the vocabulary may be written with hyphens in place of `_`.
pub fn word(text: &str) -> Option<Id> {
    v::named(text).or_else(|| v::named(&text.replace('-', "_")))
}

/// A word where only words of DNA can stand: a role, a reading rule, or what an edit means.
fn plain_word(text: &str) -> Option<Id> {
    v::plainly(text).or_else(|| v::plainly(&text.replace('-', "_")))
}

/// What an edit means.
pub(super) fn meaning(text: &str) -> Option<Id> {
    plain_word(text)
}

pub struct Names<'s> {
    store: &'s dyn Store,
    /// Never empty, by the first number that each goes with.
    marks: Vec<(Id, String)>,
}

impl<'s> Names<'s> {
    pub fn of(store: &'s dyn Store) -> Result<Self, Failure> {
        let marks = store.marks()?;
        if marks.is_empty() {
            return Err(Failure::new("damaged", "the store has no name"));
        }
        Ok(Names { store, marks })
    }

    /// The name of this store, which goes with what it records from now on.
    pub fn mark(&self) -> &str {
        &self.marks[self.marks.len() - 1].1
    }

    /// The mark that goes with a number.
    fn mark_of(&self, id: Id) -> &str {
        let after = self.marks.partition_point(|(first, _)| *first <= id);
        &self.marks[after.saturating_sub(1)].1
    }

    /// An identity that this store, or one it was copied from, gave. Never a word, whatever the number.
    fn given(&self, text: &str) -> Option<Id> {
        let (mark, number) = text.split_once('/')?;
        let id = number.parse().ok().and_then(Id::minted)?;
        (self.mark_of(id) == mark).then_some(id)
    }

    pub fn text(&self, id: Id) -> String {
        match id.kind() {
            Kind::Word(_) => v::named_as(id).into(),
            Kind::Minted(number) => format!("{}/{number}", self.mark_of(id)),
        }
    }

    /// A role or a reading rule, where a word of DNA has no prefix (K74).
    pub fn role_text(&self, id: Id) -> String {
        match id.kind() {
            Kind::Word(_) => v::plain(id).into(),
            Kind::Minted(_) => self.text(id),
        }
    }

    pub fn role_texts(&self, ids: &[Id]) -> Vec<String> {
        ids.iter().map(|id| self.role_text(*id)).collect()
    }

    /// The same as a request gives it.
    pub fn role(&self, text: &str) -> Result<Id, Failure> {
        if let Some(id) = plain_word(text) {
            return Ok(id);
        }
        if let Some(new) = renamed::role(text) {
            let message = format!("{text:?} is not an identity: the word is now {new:?}");
            return Err(Failure::new("not-an-identity", message));
        }
        match self.id(text)? {
            id if id.is_vocabulary() => {
                let plain = v::plain(id);
                let message = format!("{text:?} is a datum, and here its word is given without the prefix: {plain:?}");
                Err(Failure::new("not-an-identity", message))
            }
            id => Ok(id),
        }
    }

    pub fn texts(&self, ids: &[Id]) -> Vec<String> {
        ids.iter().map(|id| self.text(*id)).collect()
    }

    pub fn id(&self, text: &str) -> Result<Id, Failure> {
        if let Some(id) = self.given(text) {
            return Ok(id);
        }
        if text
            .split_once('/')
            .is_some_and(|(_, number)| number.parse().ok().and_then(Id::minted).is_some())
        {
            return Err(Failure::new(
                "another-store",
                format!("{text:?} does not exist. It belongs to another store"),
            ));
        }
        word(text).ok_or_else(|| {
            let now = renamed::word(text).map_or_else(String::new, |new| format!(": the word is now {new:?}"));
            Failure::new("not-an-identity", format!("{text:?} is not an identity{now}"))
        })
    }

    /// A view by its identity or its name, whose schema is to be read. What replaced a view says nothing of its own, so it is
    /// refused, and the refusal names the view.
    pub fn view(&self, text: Option<&str>) -> Result<Option<Id>, Failure> {
        let found = self.view_to_record_in(text)?;
        if let (Some(id), Some(text)) = (found, text) {
            if let Some(view) = view_replaced_by(self.store, id)?.filter(|view| *view != id) {
                let view = self.text(view);
                let message = format!("{text} replaced the view {view}, and only takes what is captured. Name {view}");
                return Err(Failure::found("not-a-view", message, vec![view]));
            }
        }
        Ok(found)
    }

    /// The view in which a request only records something, by its identity or its name (capture#R1252).
    pub fn view_to_record_in(&self, text: Option<&str>) -> Result<Option<Id>, Failure> {
        let Some(text) = text else { return Ok(None) };
        // As every word it is read before a view of the same name.
        if text == v::named_as(v::ERASURES) {
            return Ok(Some(v::ERASURES));
        }
        if let Some(id) = self.given(text) {
            if view_replaced_by(self.store, id)?.is_some() {
                return Ok(Some(id));
            }
        }
        let Some(id) = self.store.view_called(text)? else {
            let message = match super::people::is_something_else(self.store, text)? {
                true => format!("{text:?} is no view"),
                false => format!("{text:?} does not exist"),
            };
            return Err(Failure::new("not-a-view", message));
        };
        if is_removed_view(self.store, id)? {
            return Err(self.removed_view(id, Some(text)));
        }
        Ok(Some(id))
    }

    /// The refusal for a view that was removed, by the name that it was named by.
    pub fn removed_view(&self, id: Id, named: Option<&str>) -> Failure {
        let said = named.map(Into::into).or_else(|| self.said(id).ok().flatten());
        let id = self.text(id);
        let message = match said {
            Some(name) => format!("the view {name:?} was removed. Its identity is {id}"),
            None => format!("the view {id} was removed"),
        };
        Failure::found("removed-view", message, vec![id])
    }

    pub fn said(&self, id: Id) -> Result<Option<String>, Failure> {
        let datum = self.store.find(id)?;
        Ok(datum.and_then(|datum| match datum.content() {
            Some(Content::Text(text)) => Some(text.clone()),
            _ => None,
        }))
    }

    /// What an answer calls a datum: its name, or else what it holds. The reader is one of everybody.
    pub(super) fn called<N: Network + ?Sized>(
        &self,
        reader: &Reader<'_, N>,
        id: Id,
    ) -> Result<Option<String>, Failure> {
        if let Some(name) = joined(&names_of(reader, id)) {
            return Ok(Some(name));
        }
        Ok(reader.datum(id)?.and_then(|datum| as_text(datum.content()?)))
    }

    /// Adds the short texts of the datums an answer mentions, so a reader need not ask for each one. In an answer that
    /// tells what holds, `holds_only`, a fact that is mentioned only as one that another took the place of, or stands
    /// beside, has none, since nothing beside the text would say that it may not hold.
    pub fn with_names<N: Network + ?Sized>(
        &self,
        mut answer: Value,
        reader: Option<&Reader<'_, N>>,
        holds_only: bool,
    ) -> Result<Value, Failure> {
        let (mut mentioned, mut old) = (vec![], vec![]);
        self.mentioned(&answer, &mut mentioned, &mut old);
        for id in old {
            if !holds_only || !self.store.find(id)?.is_some_and(|datum| datum.is_fact()) {
                mentioned.push(id);
            }
        }
        mentioned.sort_unstable();
        mentioned.dedup();
        let (mut names, mut removed) = (Map::new(), Map::new());
        // A text that is told only as an alias is called by nothing else, unless it is told as itself too.
        let (mut aliases, mut whole) = (vec![], HashSet::new());
        self.told_as_alias(&answer, &mut aliases, &mut whole);
        aliases.retain(|id| !whole.contains(id));
        for id in &aliases {
            if let Some(name) = self.store.find(*id)?.and_then(|text| as_text(text.content()?)) {
                names.insert(self.text(*id), name.into());
            }
        }
        mentioned.retain(|id| !aliases.contains(id));
        // What something is called is told whoever said it, and wherever (reach#R1102).
        let whole = reader.map(Reader::of_everybody).transpose()?;
        let reader = whole.as_ref();
        for id in mentioned {
            // A text that somebody wrote, such as an alias, can look like an identity that this store does not hold.
            let known = match reader {
                Some(reader) => reader.datum(id)?,
                None => self.store.find(id)?.map(Rc::new),
            };
            let Some(known) = known else { continue };
            if let Some(reader) = reader {
                let by = reader.thing_removed_by(id)?;
                if !by.is_empty() {
                    removed.insert(self.text(id), self.texts(&by).into());
                }
            }
            let name = match reader {
                Some(reader) => self.called(reader, id)?,
                None => known.content().and_then(as_text),
            };
            if let Some(name) = name {
                names.insert(self.text(id), name.into());
            }
        }
        answer["names"] = names.into();
        if !removed.is_empty() {
            answer["removed"] = removed.into();
        }
        Ok(answer)
    }

    /// The texts that `shape::only_as_alias` gave, and the datums that are given as themselves.
    fn told_as_alias(&self, value: &Value, found: &mut Vec<Id>, whole: &mut HashSet<Id>) {
        match value {
            Value::Array(all) => all.iter().for_each(|one| self.told_as_alias(one, found, whole)),
            Value::Object(all) => {
                if let Some(id) = all.get("id").and_then(Value::as_str).and_then(|id| self.given(id)) {
                    if all.get("only_as_alias") == Some(&Value::Bool(true)) {
                        found.push(id);
                    } else if all.contains_key("connects") {
                        whole.insert(id);
                    }
                }
                all.values().for_each(|one| self.told_as_alias(one, found, whole));
            }
            _ => {}
        }
    }

    /// What an answer mentions, and apart from that, what it mentions as the datum that another follows,
    /// replaces, or was added beside.
    fn mentioned(&self, value: &Value, found: &mut Vec<Id>, old: &mut Vec<Id>) {
        match value {
            Value::String(text) => found.extend(self.given(text)),
            Value::Array(all) => all.iter().for_each(|one| self.mentioned(one, found, old)),
            Value::Object(all) => {
                for (key, one) in all {
                    found.extend(self.given(key));
                    match key.as_str() {
                        // Content is what somebody wrote. It mentions nothing, whatever it looks like.
                        "content" => {}
                        "follows" | "replaces" | "added_beside" => self.mentioned(one, old, &mut vec![]),
                        _ => self.mentioned(one, found, old),
                    }
                }
            }
            _ => {}
        }
    }
}
