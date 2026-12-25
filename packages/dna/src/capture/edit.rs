//! An ordinary edit of a fact. Two edits that look alike can differ, so somebody has to say which it is.

use super::{Capture, CaptureRefusal, NewDatum, Ref};
use crate::{
    ask::{Network, Reader, Refusal, Settings},
    datum::{vocabulary as v, Content, Id},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meaning {
    Happened,
    RecordedWrongly,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Start {
    Point(Id),
    /// A date on the real timeline, which gets a datum of its own.
    Date(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    /// The fact the actor saw.
    pub fact: Id,
    /// The new value: content, or another datum.
    pub content: Option<Content>,
    pub value: Option<Id>,
    pub meaning: Option<Meaning>,
    pub start: Option<Start>,
    pub by: Option<Ref>,
    pub from: Option<Ref>,
    pub why: Option<Ref>,
}

impl Capture {
    /// Puts the datums of another capture of the same author after these, so that both are kept or neither.
    pub fn and(&mut self, other: Capture) {
        let before = self.datums.len();
        self.datums.extend(other.datums.into_iter().map(|mut datum| {
            for link in &mut datum.links {
                if let Ref::New(at) = &mut link.to {
                    *at += before;
                }
            }
            datum
        }));
    }
}

impl Edit {
    pub fn of(fact: Id, by: Id) -> Self {
        Edit {
            fact,
            content: None,
            value: None,
            meaning: None,
            start: None,
            by: Some(by.into()),
            from: None,
            why: None,
        }
    }

    pub fn to(mut self, content: impl Into<Content>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn meaning(mut self, meaning: Meaning) -> Self {
        self.meaning = Some(meaning);
        self
    }

    pub fn starting(mut self, start: Start) -> Self {
        self.start = Some(start);
        self
    }

    /// The capture that this edit is. The new fact is its first datum.
    pub fn capture<N: Network + ?Sized>(&self, network: &N, settings: &Settings) -> Result<Capture, CaptureRefusal> {
        let by = self.by.ok_or(CaptureRefusal::NoAuthor)?;
        let reader = Reader::new(network, settings)?;
        let fact = match reader.named(self.fact) {
            Ok(fact) => fact,
            Err(Refusal::NotHeld(id) | Refusal::Dropped(id)) => return Err(CaptureRefusal::NotAFact(id)),
            Err(refusal) => return Err(refusal.into()),
        };
        // The first field says how an edit of the fact is read. The new fact gets every thing and field (R125).
        let (Some(_), Some(field)) = (fact.one(v::SUBJECT), fact.one(v::FIELD)) else {
            return Err(CaptureRefusal::NotAFact(self.fact));
        };
        let meaning = self.meaning.or(match reader.schema().edit_means(field) {
            Some(v::HAPPENED) => Some(Meaning::Happened),
            Some(v::RECORDED_WRONGLY) => Some(Meaning::RecordedWrongly),
            _ => None,
        });
        let meaning = meaning.ok_or(CaptureRefusal::WhichMeaning)?;
        let mut edited = NewDatum::new();
        for role in [v::SUBJECT, v::FIELD] {
            for to in fact.all(role) {
                edited = edited.link(role, to);
            }
        }
        edited.content = self.content.clone();
        if let Some(value) = self.value {
            edited = edited.link(v::VALUE, value);
        }
        let scopes = reader.scopes_of(self.fact)?;
        for scope in &scopes {
            edited = edited.link(v::CLAIMED_IN, *scope);
        }
        let mut datums = vec![];
        let start = match &self.start {
            Some(Start::Point(point)) => Some(Ref::Held(*point)),
            Some(Start::Date(date)) => {
                datums.push(NewDatum::saying(date.as_str()));
                Some(Ref::New(1))
            }
            None if meaning == Meaning::Happened => {
                for scope in &scopes {
                    if reader.has_own_timeline(*scope)? {
                        return Err(CaptureRefusal::When);
                    }
                }
                Some(Ref::Recording)
            }
            None => None,
        };
        if let Some(start) = start {
            edited = edited.link(v::STARTS_AT, start);
        }
        edited = match meaning {
            // It takes the place of the fact that it follows, and of no other value of the field.
            Meaning::Happened => edited.link(v::FOLLOWS, self.fact).link(v::ADDED_BESIDE, field),
            Meaning::RecordedWrongly => edited.link(v::REPLACES, self.fact),
        };
        datums.insert(0, edited);
        Ok(Capture {
            datums,
            by: Some(by),
            from: self.from,
            why: self.why,
            unless: vec![],
        })
    }
}
