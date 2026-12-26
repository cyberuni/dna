//! An ordinary edit of a fact. Two edits that look alike can differ, so somebody has to say which it is.

use super::{Capture, CaptureRefusal, NewDatum, Ref};
use crate::{
    ask::{moment, Network, Reader, Refusal, Settings, Starts, Taking},
    datum::{vocabulary as v, Content, Datum, Id},
    derive::sources_of,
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
    /// What the new fact was worked out from, in place of what the fact before was.
    pub derived_from: Option<Vec<Id>>,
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
            derived_from: None,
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

    /// The sources of the fact before that are still there, and those that were erased.
    fn sources<N: Network + ?Sized>(&self, reader: &Reader<'_, N>) -> Result<(Vec<Id>, Vec<Id>), Refusal> {
        let (mut left, mut erased) = (vec![], vec![]);
        for source in sources_of(reader, self.fact)? {
            match reader.held(source)?.is_erased() {
                true => erased.push(source),
                false => left.push(source),
            }
        }
        Ok((left, erased))
    }

    /// The sources of the fact before that the new one does not have, because they were erased.
    pub fn sources_left_out<N: Network + ?Sized>(
        &self,
        network: &N,
        settings: &Settings,
        made: &Datum,
    ) -> Result<Vec<Id>, Refusal> {
        if self.derived_from.is_some() || made.one(v::REPLACES).is_some() {
            return Ok(vec![]);
        }
        Ok(self.sources(&Reader::new(network, settings)?)?.1)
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
        let (Some(thing), Some(field)) = (fact.one(v::SUBJECT), fact.one(v::FIELD)) else {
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
        // A correction that names no sources keeps those of what it replaces, as they were read then (K38).
        let derived_from = match &self.derived_from {
            Some(named) => named.clone(),
            // An erased source would keep it stale for ever, so it is left out (R1074).
            None if meaning == Meaning::Happened => self.sources(&reader)?.0,
            None => vec![],
        };
        for source in derived_from {
            edited = edited.link(v::DERIVED_FROM, source);
        }
        let scopes = reader.scopes_of(self.fact)?;
        for scope in &scopes {
            edited = edited.link(v::CLAIMED_IN, *scope);
        }
        // Who removed it and who edits it did not see each other.
        let in_scopes = match scopes.is_empty() {
            true => vec![None],
            false => scopes.iter().copied().map(Some).collect(),
        };
        for scope in in_scopes {
            if !reader.what_removed(self.fact, scope)?.is_empty() {
                return Err(CaptureRefusal::Removed(self.fact));
            }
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
        let replaces = meaning == Meaning::RecordedWrongly;
        edited = match replaces {
            true => edited.link(v::REPLACES, self.fact),
            false => edited.link(v::FOLLOWS, self.fact),
        };
        let stated = reader.taking_the_place(&Taking {
            named: self.fact,
            thing,
            field,
            source: match self.from {
                Some(Ref::Held(from)) => Some(from),
                Some(_) => None,
                // A replacement keeps the source of what it replaces (K19).
                None if replaces => reader.taken(self.fact)?.source,
                None => match by {
                    Ref::Held(by) => Some(by),
                    _ => None,
                },
            },
            replaces,
            starts: match &self.start {
                Some(Start::Point(point)) => Starts::At(*point),
                Some(Start::Date(date)) => moment::parse(date).map_or(Starts::Now, Starts::On),
                None if replaces => Starts::AsBefore,
                None => Starts::Now,
            },
        })?;
        for (role, all) in [(v::FOLLOWS, stated.follows), (v::ADDED_BESIDE, stated.beside)] {
            edited = all.into_iter().fold(edited, |edited, one| edited.link(role, one));
        }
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
