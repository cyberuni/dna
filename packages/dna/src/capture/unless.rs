//! Questions that must find nothing. They are asked in the same step as the capture is written, so nothing comes
//! between looking and writing.

use super::CaptureRefusal;
use crate::{
    ask::{Network, Only, Reader, Reading, Settings, Toward},
    datum::Id,
};

const MOST_FOUND: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub enum Question {
    /// What an alias leads to.
    Alias {
        alias: String,
        /// Letter case is not regarded.
        any_case: bool,
        /// The alias of one datum that does not count.
        but: Option<(String, Id)>,
    },
    /// What connects all of these, each in the role given or in any.
    Connecting(Vec<(Option<Id>, Id)>, Only),
    /// What holds for a thing, in one field or in all.
    State { thing: Id, field: Option<Id> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Unless {
    pub question: Question,
    pub settings: Settings,
}

#[derive(Default)]
struct Found {
    /// A total names no fact, so something can be there with nothing in the list.
    is_there: bool,
    datums: Vec<Id>,
    /// The answer may have left something out.
    unsure: bool,
}

impl Found {
    fn add(&mut self, id: Id) {
        self.is_there = true;
        if self.datums.len() < MOST_FOUND && !self.datums.contains(&id) {
            self.datums.push(id);
        }
    }
}

/// The first question that does not find nothing, and for certain, has the capture refused.
pub(super) fn check<N: Network + ?Sized>(network: &N, unless: &[Unless], now: i64) -> Result<(), CaptureRefusal> {
    for (question, one) in unless.iter().enumerate() {
        // "Not there yet" is about now.
        if one.settings.recorded_by.is_some() {
            return Err(CaptureRefusal::AboutThePast { question });
        }
        let settings = Settings {
            now,
            ..one.settings.clone()
        };
        let mut reader = Reader::new(network, &settings)?;
        if let Question::Connecting(_, only) = &one.question {
            reader = reader.only(only.clone())?;
        }
        let found = one.question.ask(&reader, &settings)?;
        if found.is_there {
            return Err(CaptureRefusal::AlreadyThere {
                question,
                found: found.datums,
            });
        }
        if found.unsure {
            return Err(CaptureRefusal::CannotTell { question });
        }
    }
    Ok(())
}

impl Question {
    fn ask<N: Network + ?Sized>(&self, reader: &Reader<'_, N>, settings: &Settings) -> Result<Found, CaptureRefusal> {
        let mut found = Found::default();
        match self {
            Question::Alias {
                alias,
                any_case,
                but: None,
            } => reader
                .by_alias_as(alias, *any_case)?
                .into_iter()
                .for_each(|id| found.add(id)),
            Question::Alias {
                alias,
                any_case,
                but: Some((text, of)),
            } => {
                let all = reader.aliased(Some(alias), None, *any_case)?.into_iter();
                let others = all.filter(|one| one.alias != *text || one.of != *of);
                others.for_each(|one| found.add(one.of));
            }
            Question::Connecting(named, _) => {
                reader.all_named(named)?;
                for scope in &settings.scopes {
                    let part = reader.connecting_part(named, false, *scope, None, Toward::End, MOST_FOUND)?;
                    found.unsure |= part.history_dropped;
                    part.matches.iter().for_each(|one| found.add(one.datum));
                }
            }
            Question::State { thing, field } => {
                let states = match field {
                    Some(field) => reader.field(*thing, *field)?,
                    None => reader.state(*thing)?,
                };
                for state in states {
                    found.unsure |= state.history_dropped || !state.unplaced.is_empty();
                    match state.reading {
                        Reading::Facts(facts) => facts.iter().for_each(|one| found.add(one.fact.id)),
                        Reading::Total(_) | Reading::NoTotal(_) => found.add(*thing),
                    }
                }
            }
        }
        Ok(found)
    }
}
