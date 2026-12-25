//! An ordinary edit of a fact. Two edits that look alike can differ, so somebody has to say which it is.

use super::{Capture, CaptureRefusal, NewDatum, Ref};
use crate::{
    ask::{moment, Network, Reader, Refusal, Settings},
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
        edited = match meaning {
            Meaning::Happened => self.following(
                &reader,
                edited.link(v::FOLLOWS, self.fact),
                (thing, field),
                scopes.first().copied(),
            )?,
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

    /// Has a new fact, which follows the one that the edit names, take the place of the value that
    /// this one is of, and of no other (R1021).
    fn following<N: Network + ?Sized>(
        &self,
        reader: &Reader<'_, N>,
        mut new: NewDatum,
        (thing, field): (Id, Id),
        scope: Option<Id>,
    ) -> Result<NewDatum, CaptureRefusal> {
        let starts = match &self.start {
            Some(Start::Point(point)) => reader.place(*point, scope)?,
            Some(Start::Date(date)) => moment::parse(date),
            // Its recording comes after all that is there.
            None => Some(reader.at(scope)? + 1),
        };
        // The latest start of a fact and of what stands in its place, since a program can name one that was corrected.
        let start_of = |id| -> Result<Option<i64>, Refusal> {
            let mut starts = reader.span(id, scope)?.map(|span| span.starts);
            for one in reader.corrected_by(id)? {
                if reader.held(one)?.is_fact() {
                    starts = starts.max(reader.span(one, scope)?.map(|span| span.starts));
                }
            }
            Ok(starts)
        };
        let has_company = match self.from.or(self.by) {
            Some(Ref::Held(source)) => reader.has_company(self.fact, thing, field, source)?,
            _ => false,
        };
        // It is said beside the others where a line of plain facts would do more than take that place: where its source
        // has another value in the line, which nobody named, or where the plain fact starts no earlier than this one, and
        // so would end it.
        let is_plain = reader.line_of_values(self.fact)?.is_none();
        let is_first = is_plain && starts.is_some() && start_of(self.fact)? >= starts;
        if has_company || is_first {
            new = new.link(v::ADDED_BESIDE, field);
        }
        let mut also = vec![];
        // Where it starts before the fact that it follows, it takes the place of what that one followed as well: those
        // would hold beside it, or end it.
        let mut later = self.fact;
        while starts.is_some() && start_of(later)? > starts {
            let Some(before) = reader.taken(later)?.follows.first().copied() else {
                break;
            };
            if before == self.fact || also.contains(&before) || reader.held(before)?.one(v::FIELD) != Some(field) {
                break;
            }
            also.push(before);
            later = before;
        }
        Ok(also.into_iter().fold(new, |new, one| new.link(v::FOLLOWS, one)))
    }
}
