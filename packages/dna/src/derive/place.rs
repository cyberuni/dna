//! What holds in the place of a source, so that a text that is said again rests on what holds now (R1086).

use super::{is_reading, judge::gives};
use crate::{
    ask::{Network, Reader, Refusal, TakenOver},
    datum::{Datum, Id},
};
use std::collections::HashSet;

/// Why nothing holds any more where a datum stood.
///
/// Of several, the first of these is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Gone {
    Erased,
    /// It was removed, or withdrawn.
    Removed,
    /// It reached its own end.
    Ended,
    /// Nobody whose datums count recorded it.
    NotCounted,
}

/// What holds in the place of a datum: the datum itself, others, or both when it holds in some of its scopes only.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub now: Vec<Id>,
    /// Why, when nothing does.
    pub gone: Option<Gone>,
    /// The datums at the end that do not hold, and that nothing took the place of. The question may not count them.
    pub(crate) last: Vec<Id>,
    /// All on the ways from the datum to these.
    pub(crate) passed: Vec<Id>,
}

pub fn in_its_place<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<Place, Refusal> {
    let (mut now, mut last) = (vec![], vec![]);
    let mut gone = None;
    let mut taken_over = TakenOver::default();
    // A chain of changes can be long, and facts of one capture can follow each other in a circle.
    let (mut open, mut seen) = (vec![id], HashSet::from([id]));
    while let Some(at) = open.pop() {
        let datum = reader.held(at)?;
        let mut next = vec![];
        let mut is_taken_over = false;
        let mut stands = false;
        for scope in scopes(reader, &datum)? {
            match stands_in(reader, &datum, scope)? {
                true => stands = true,
                false => {
                    let (new, is_any) = reader.taken_over_by(&datum, scope, &mut taken_over)?;
                    next.extend(new);
                    is_taken_over |= is_any;
                }
            }
        }
        if stands {
            now.push(at);
        } else if !is_taken_over {
            last.push(at);
            let why = match why_gone(reader, &datum)? {
                // What nobody who counts said took no place, so what was asked about came to an end by itself.
                Gone::NotCounted if at != id => why_gone(reader, &*reader.held(id)?)?,
                why => why,
            };
            gone = Some(gone.map_or(why, |known: Gone| known.min(why)));
        }
        open.extend(next.into_iter().filter(|one| seen.insert(*one)));
    }
    now.sort_unstable();
    Ok(Place {
        gone: gone.filter(|_| now.is_empty()),
        now,
        last,
        passed: seen.into_iter().collect(),
    })
}

fn scopes<N: Network + ?Sized>(reader: &Reader<'_, N>, datum: &Datum) -> Result<Vec<Option<Id>>, Refusal> {
    let scopes = reader.scopes_of(datum.id)?;
    Ok(match scopes.is_empty() {
        true => vec![None],
        false => scopes.into_iter().map(Some).collect(),
    })
}

/// Whether it holds there now, or is planned and will.
pub(super) fn stands_in<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    datum: &Datum,
    scope: Option<Id>,
) -> Result<bool, Refusal> {
    let id = datum.id;
    if datum.is_erased() {
        return Ok(false);
    }
    // A reading says nothing itself, and a datum that connects nothing makes no claim, whoever captured it.
    if is_reading(datum) {
        return Ok(true);
    }
    if datum.links.is_empty() {
        return Ok(!reader.is_corrected(id)? && reader.what_removed(id, scope)?.is_empty());
    }
    if !reader.stands(id)? {
        return Ok(false);
    }
    let holds = match datum.is_fact() {
        true => gives(reader, datum, scope)?,
        false => reader.holds_in_time(id, scope)?,
    };
    if holds {
        return Ok(true);
    }
    // Where it starts cannot be told, so neither can that it ended.
    let Some(span) = reader.span(id, scope)? else {
        return Ok(true);
    };
    reader.is_still_to_come(datum, scope, span)
}

fn why_gone<N: Network + ?Sized>(reader: &Reader<'_, N>, datum: &Datum) -> Result<Gone, Refusal> {
    if datum.is_erased() {
        return Ok(Gone::Erased);
    }
    if !reader.is_shown_whenever_recorded(datum.id)? {
        return Ok(Gone::NotCounted);
    }
    if reader.is_corrected(datum.id)? {
        return Ok(Gone::Removed);
    }
    for scope in scopes(reader, datum)? {
        if !reader.what_removed(datum.id, scope)?.is_empty() {
            return Ok(Gone::Removed);
        }
        if let Some(span) = reader.span(datum.id, scope)? {
            if reader.is_removed(datum.id, scope, span.starts)? {
                return Ok(Gone::Removed);
            }
        }
    }
    Ok(Gone::Ended)
}
