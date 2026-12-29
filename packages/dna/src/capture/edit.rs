//! An ordinary edit of a fact. Two edits that look alike can differ, so somebody has to say which it is.

use super::{Capture, CaptureRefusal, NewDatum, Ref};
use crate::{
    ask::{moment, Network, Reader, Refusal, Settings, Starts, Taking},
    datum::{vocabulary as v, Content, Id},
    derive::{in_its_place, sources_of, Cause, Gone, Judge, State, Why},
};
use std::{collections::HashSet, hash::Hash};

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
                for named in [&mut link.role, &mut link.to] {
                    if let Ref::New(at) = named {
                        *at += before;
                    }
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

    /// Whether the fact before holds on after this edit, because the new one starts later.
    fn is_planned<N: Network + ?Sized>(&self, reader: &Reader<'_, N>, now: i64) -> Result<bool, Refusal> {
        let starts = match &self.start {
            Some(Start::Date(date)) => moment::parse(date),
            Some(Start::Point(point)) => match reader.named(*point)?.content() {
                Some(Content::Text(date)) => moment::parse(date),
                _ => None,
            },
            None => None,
        };
        Ok(starts.is_some_and(|starts| starts > now))
    }

    /// Whether the new fact, which starts now, ends one that holds, because both are of one line of values (R213).
    fn ends_later<N: Network + ?Sized>(&self, reader: &Reader<'_, N>, holds: Id) -> Result<bool, Refusal> {
        let (named, holding) = (reader.named(self.fact)?, reader.named(holds)?);
        let (Some(thing), Some(field)) = (named.one(v::SUBJECT), named.one(v::FIELD)) else {
            return Ok(false);
        };
        let is_alike = self.start.is_none()
            && reader.schema().rule(field).0 == v::CURRENT
            && holding.one(v::FIELD) == Some(field)
            && reader.scopes_of(self.fact)? == reader.scopes_of(holds)?;
        if !is_alike
            || !reader
                .merged(thing)?
                .iter()
                .any(|one| holding.one(v::SUBJECT) == Some(*one))
        {
            return Ok(false);
        }
        let source = self.from.or(self.by).and_then(Ref::held);
        Ok(source.is_some()
            && source == reader.taken(holds)?.source
            && reader.line_of_values(self.fact)? == reader.line_of_values(holds)?)
    }

    /// The capture that this edit is. The new fact is its first datum.
    pub fn capture<N: Network + ?Sized>(&self, network: &N, settings: &Settings) -> Result<Capture, CaptureRefusal> {
        Ok(Edited::of(network, settings, std::slice::from_ref(self))?.capture)
    }

    /// The capture without what the new fact was worked out from.
    fn without_sources<N: Network + ?Sized>(
        &self,
        network: &N,
        settings: &Settings,
    ) -> Result<Capture, CaptureRefusal> {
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
            view: settings.view,
            fixed_view: None,
            changes: None,
            unless: vec![],
        })
    }
}

/// Several edits as one capture, and what became of the sources that they keep.
#[derive(Clone, Debug)]
pub struct Edited {
    pub capture: Capture,
    /// Where the new fact of each edit is among the datums of the capture.
    pub at: Vec<usize>,
    /// Where the datums begin that are no edits.
    first_beside: usize,
    /// Each source that no longer held, with what the new fact names in its place.
    pub moved: Vec<(Id, Vec<Ref>)>,
    /// Each source in whose place nothing holds.
    pub left_out: Vec<(Id, Gone)>,
}

/// What ends a fact in the same capture.
#[derive(Clone, Copy)]
enum EndedBy {
    /// A new datum, by its place in the capture, which takes the place of the fact.
    Datum(usize),
    /// Nothing takes its place.
    Removal,
}

impl Edited {
    /// The capture that these edits are. There has to be one.
    pub fn of<N: Network + ?Sized>(network: &N, settings: &Settings, edits: &[Edit]) -> Result<Self, CaptureRefusal> {
        Self::with(network, settings, edits, Capture::default())
    }

    /// The same, with further datums that are captured together with the edits. What they end counts too (R1022).
    pub fn with<N: Network + ?Sized>(
        network: &N,
        settings: &Settings,
        edits: &[Edit],
        beside: Capture,
    ) -> Result<Self, CaptureRefusal> {
        let mut all: Option<Capture> = None;
        let mut at = vec![];
        for edit in edits {
            let one = edit.without_sources(network, settings)?;
            match &mut all {
                None => {
                    at.push(0);
                    all = Some(one);
                }
                Some(all) => {
                    at.push(all.datums.len());
                    all.and(one);
                }
            }
        }
        let mut all = all.ok_or(CaptureRefusal::NoDatum)?;
        let first_beside = all.datums.len();
        all.and(beside);
        let mut edited = Edited {
            capture: all,
            at,
            first_beside,
            moved: vec![],
            left_out: vec![],
        };
        let reader = Reader::new(network, settings)?;
        for nth in 0..edits.len() {
            edited.name_sources(&reader, settings, edits, nth)?;
        }
        Ok(edited)
    }

    fn is_correction(&self, at: usize) -> bool {
        let links = &self.capture.datums[at].links;
        links.iter().any(|link| link.role == Ref::Held(v::REPLACES))
    }

    /// Whether a new datum follows a fact, or one that this one replaced, since what follows a fact also ends what
    /// replaced it.
    fn follows<N: Network + ?Sized>(&self, at: usize, reader: &Reader<'_, N>, fact: Id) -> Result<bool, Refusal> {
        for link in &self.capture.datums[at].links {
            if let (Ref::Held(v::FOLLOWS), Ref::Held(followed)) = (link.role, link.to) {
                if reader.has_replaced(fact, followed)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The last of the edits, or of the datums beside them, that ends a fact, which then holds no more when this capture is
    /// read.
    fn ended_by<N: Network + ?Sized>(
        &self,
        reader: &Reader<'_, N>,
        settings: &Settings,
        edits: &[Edit],
        fact: Id,
    ) -> Result<Option<EndedBy>, CaptureRefusal> {
        let mut by = None;
        for (nth, edit) in edits.iter().enumerate() {
            let at = self.at[nth];
            let is_correction = self.is_correction(at);
            let ends = edit.fact == fact
                || (!is_correction && (self.follows(at, reader, fact)? || edit.ends_later(reader, fact)?));
            if ends && (is_correction || !edit.is_planned(reader, settings.now)?) {
                by = Some(EndedBy::Datum(at));
            }
        }
        for at in self.first_beside..self.capture.datums.len() {
            by = self.ends_beside(reader, settings, at, fact)?.or(by);
        }
        Ok(by)
    }

    /// Whether a datum beside the edits ends a fact, by what it says itself.
    fn ends_beside<N: Network + ?Sized>(
        &self,
        reader: &Reader<'_, N>,
        settings: &Settings,
        at: usize,
        fact: Id,
    ) -> Result<Option<EndedBy>, CaptureRefusal> {
        let datum = &self.capture.datums[at];
        let named = |role: Id| {
            let links = datum.links.iter().filter(move |link| link.role == Ref::Held(role));
            links.filter_map(|link| link.to.held())
        };
        if named(v::REPLACES).any(|one| one == fact) {
            return Ok(Some(EndedBy::Datum(at)));
        }
        if named(v::WITHDRAWS).any(|one| one == fact) {
            return Ok(Some(EndedBy::Removal));
        }
        let starts = self.starts(reader, settings.now, datum)?;
        if starts.is_some_and(|starts| starts > settings.now) {
            return Ok(None);
        }
        for removed in named(v::REMOVES) {
            if reader.has_replaced(fact, removed)? {
                return Ok(Some(EndedBy::Removal));
            }
        }
        // What follows a fact, or comes later in its line, ends it only where it holds itself.
        let of: HashSet<Id> = reader.scopes_of(fact)?.into_iter().collect();
        let scopes: HashSet<Id> = named(v::CLAIMED_IN).collect();
        let ends = of.is_empty() == scopes.is_empty()
            && of.is_subset(&scopes)
            && (self.follows(at, reader, fact)? || self.is_later_in_line(reader, at, starts, fact)?);
        Ok(ends.then_some(EndedBy::Datum(at)))
    }

    /// Where a new datum starts, or `None` when that is no date. Without a start it is there from the beginning.
    fn starts<N: Network + ?Sized>(
        &self,
        reader: &Reader<'_, N>,
        now: i64,
        datum: &NewDatum,
    ) -> Result<Option<i64>, Refusal> {
        let start = datum.links.iter().find(|link| link.role == Ref::Held(v::STARTS_AT));
        let date = |content: Option<&Content>| match content {
            Some(Content::Text(date)) => moment::parse(date),
            _ => None,
        };
        Ok(match start.map(|link| link.to) {
            None => Some(i64::MIN),
            Some(Ref::Recording) => Some(now),
            Some(Ref::New(at)) => self.capture.datums.get(at).and_then(|one| date(one.content.as_ref())),
            Some(Ref::Held(point)) => date(reader.named(point)?.content()),
        })
    }

    /// Whether a new plain fact ends one of the same line of values, because it starts no earlier (R213).
    fn is_later_in_line<N: Network + ?Sized>(
        &self,
        reader: &Reader<'_, N>,
        at: usize,
        starts: Option<i64>,
        fact: Id,
    ) -> Result<bool, Refusal> {
        let links = &self.capture.datums[at].links;
        let one = |role: Id| {
            links
                .iter()
                .find(|link| link.role == Ref::Held(role))
                .map(|link| link.to)
        };
        let held = reader.named(fact)?;
        let (Some(Ref::Held(field)), Some(starts)) = (one(v::FIELD), starts) else {
            return Ok(false);
        };
        let is_plain = [v::ADDED_BESIDE, v::REPLACES, v::FOLLOWS]
            .iter()
            .all(|role| one(*role).is_none());
        if !is_plain
            || held.one(v::FIELD) != Some(field)
            || reader.schema().rule(field).0 != v::CURRENT
            || reader.line_of_values(fact)?.is_some()
        {
            return Ok(false);
        }
        let mut is_same_thing = false;
        for link in links.iter().filter(|link| link.role == Ref::Held(v::SUBJECT)) {
            if let Some(thing) = link.to.held() {
                let all = reader.merged(thing)?;
                is_same_thing |= held.all(v::SUBJECT).any(|one| all.contains(&one));
            }
        }
        let source = self.capture.from.or(self.capture.by).and_then(Ref::held);
        if !is_same_thing || source.is_none() || source != reader.taken(fact)?.source {
            return Ok(false);
        }
        let scope = reader.scopes_of(fact)?.first().copied();
        Ok(reader.span(fact, scope)?.is_some_and(|span| starts >= span.starts))
    }

    fn name_sources<N: Network + ?Sized>(
        &mut self,
        reader: &Reader<'_, N>,
        settings: &Settings,
        edits: &[Edit],
        nth: usize,
    ) -> Result<(), CaptureRefusal> {
        let edit = &edits[nth];
        let is_correction = self.is_correction(self.at[nth]);
        let sources = match &edit.derived_from {
            Some(named) => named.clone(),
            // A correction that names none keeps those of what it replaces, as they were read then (K38).
            None if is_correction && !cannot_be_told(reader, edit.fact)? => return Ok(()),
            None => sources_of(reader, edit.fact)?,
        };
        let (mut named, mut moved, mut left_out) = (vec![], vec![], vec![]);
        for source in sources {
            let place = in_its_place(reader, source)?;
            let (mut now, mut gone) = (vec![], place.gone);
            for one in place.now {
                match self.ended_by(reader, settings, edits, one)? {
                    None => now.push(Ref::Held(one)),
                    Some(EndedBy::Removal) => gone = Some(Gone::Removed),
                    Some(EndedBy::Datum(at)) if at != self.at[nth] => now.push(Ref::New(at)),
                    Some(EndedBy::Datum(_)) => {}
                }
            }
            if edit.derived_from.is_some() {
                let holds = now.contains(&Ref::Held(source)) || now.iter().any(|one| matches!(one, Ref::New(_)));
                if !holds {
                    return Err(CaptureRefusal::SourceEnded {
                        source,
                        now: now.into_iter().filter_map(Ref::held).collect(),
                    });
                }
            } else if now.is_empty() {
                left_out.push((source, gone.unwrap_or(Gone::Ended)));
            } else if now != [Ref::Held(source)] {
                moved.push((source, now.clone()));
            }
            named.extend(now);
        }
        // A correction that names none has those of what it replaces, so none can be left out of it.
        if is_correction && named.is_empty() {
            return Ok(());
        }
        let links = &mut self.capture.datums[self.at[nth]].links;
        let link = |source| NewDatum::new().link(v::DERIVED_FROM, source).links.remove(0);
        add_new(links, named.into_iter().map(link));
        add_new(&mut self.moved, moved);
        add_new(&mut self.left_out, left_out);
        Ok(())
    }
}

/// Adds those that are not there yet.
fn add_new<T: Clone + Eq + Hash>(all: &mut Vec<T>, more: impl IntoIterator<Item = T>) {
    let mut known: HashSet<T> = all.iter().cloned().collect();
    all.extend(more.into_iter().filter(|one| known.insert(one.clone())));
}

/// Whether DNA cannot tell of a text because a source of it had ended before it was said. That stays so for good, so a
/// correction of it is worked out anew.
fn cannot_be_told<N: Network + ?Sized>(reader: &Reader<'_, N>, fact: Id) -> Result<bool, Refusal> {
    if sources_of(reader, fact)?.is_empty() {
        return Ok(false);
    }
    let report = match Judge::new(reader)?.report(fact) {
        Ok(report) => report,
        Err(crate::derive::FreshRefusal::Asking(refusal)) => return Err(refusal),
        Err(crate::derive::FreshRefusal::NotDerived(_)) => return Ok(false),
    };
    let had_ended = |cause| cause == Cause::CannotTell(Why::EndedBefore);
    Ok(report.state == State::Unknown && report.because.iter().any(|one| had_ended(one.cause)))
}
