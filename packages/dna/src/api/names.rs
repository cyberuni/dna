//! Identities as text: the mark of the store and a number, or the word of a vocabulary datum.

use super::{renamed, Failure};
use crate::{
    ask::{Network, Reader, Reading},
    capture::{is_removed_view, view_replaced_by},
    datum::{vocabulary as v, Content, Id, Kind},
    store::Store,
};
use serde_json::{Map, Value};
use std::{cell::OnceCell, rc::Rc};

/// The most of a text that is shown as the name of a datum.
const LONGEST_NAME: usize = 80;

/// What holds for the name of a datum (D56). When several do, all of them.
fn names_of<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Vec<Content> {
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

/// What everybody recorded, read only when somebody has no name in a view, and once for all of them.
pub struct Everybody<'r, 'n, N: Network + ?Sized> {
    reader: &'r Reader<'n, N>,
    all: OnceCell<Reader<'n, N>>,
}

impl<'r, 'n, N: Network + ?Sized> Everybody<'r, 'n, N> {
    pub fn beside(reader: &'r Reader<'n, N>) -> Self {
        Everybody {
            reader,
            all: OnceCell::new(),
        }
    }

    /// What anybody called this one, whom nobody named that the view counts (reach#R1102).
    fn names_of(&self, id: Id) -> Result<Vec<Content>, Failure> {
        let all = match self.all.get() {
            Some(all) => all,
            None => {
                let all = self.reader.of_everybody()?;
                self.all.get_or_init(|| all)
            }
        };
        Ok(names_of(all, id))
    }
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

/// Words of the vocabulary may be written with hyphens, which is easier in a shell.
pub fn word(text: &str) -> Option<Id> {
    v::named(text).or_else(|| v::named(&text.replace('-', " ")))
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
                format!("{text} belongs to another store"),
            ));
        }
        word(text).ok_or_else(|| {
            let now = renamed::word(text).map_or_else(String::new, |new| format!(": the word is now {new:?}"));
            Failure::new("not-an-identity", format!("{text:?} is not an identity{now}"))
        })
    }

    /// A view by its identity or its name, whose schema is to be read. What replaced a view says nothing of its own before
    /// the new views take effect, so it is refused, and the refusal names the view.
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
        if let Some(id) = self.given(text) {
            if view_replaced_by(self.store, id)?.is_some() {
                return Ok(Some(id));
            }
        }
        let Some(id) = self.store.view_called(text)? else {
            return Err(Failure::new("not-a-view", format!("the store has no view {text:?}")));
        };
        if is_removed_view(self.store, id)? {
            let id = self.text(id);
            let message = format!("the view {text:?} was removed. Its identity is {id}");
            return Err(Failure::found("removed-view", message, vec![id]));
        }
        Ok(Some(id))
    }

    pub fn said(&self, id: Id) -> Result<Option<String>, Failure> {
        let datum = self.store.find(id)?;
        Ok(datum.and_then(|datum| match datum.content() {
            Some(Content::Text(text)) => Some(text.clone()),
            _ => None,
        }))
    }

    /// Every text that is a name of somebody in a view (store#R31).
    pub fn called<N: Network + ?Sized>(
        &self,
        reader: &Reader<'_, N>,
        everybody: &Everybody<'_, '_, N>,
        id: Id,
    ) -> Result<Vec<String>, Failure> {
        let mut names = names_of(reader, id);
        if names.is_empty() {
            names.extend(reader.datum(id)?.and_then(|datum| datum.content().cloned()));
        }
        if names.is_empty() {
            names = everybody.names_of(id)?;
        }
        let text = |name| match name {
            Content::Text(text) => Some(text),
            _ => None,
        };
        Ok(names.into_iter().filter_map(text).collect())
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
        let everybody = reader.map(Everybody::beside);
        for id in mentioned {
            if let Some(reader) = reader {
                let by = reader.thing_removed_by(id)?;
                if !by.is_empty() {
                    removed.insert(self.text(id), self.texts(&by).into());
                }
            }
            let mut name = reader.and_then(|reader| joined(&names_of(reader, id)));
            if name.is_none() {
                let known = match reader {
                    Some(reader) => reader.datum(id)?,
                    None => self.store.find(id)?.map(Rc::new),
                };
                name = known.and_then(|datum| as_text(datum.content()?));
            }
            if let (None, Some(everybody)) = (&name, &everybody) {
                if everybody.reader.schema().includes.contains(&id) {
                    name = joined(&everybody.names_of(id)?);
                }
            }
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
                        "follows" | "replaces" | "added beside" => self.mentioned(one, old, &mut vec![]),
                        _ => self.mentioned(one, found, old),
                    }
                }
            }
            _ => {}
        }
    }
}
