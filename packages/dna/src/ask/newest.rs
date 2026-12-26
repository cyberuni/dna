//! The newest things and notes: what somebody recorded for itself, and not to say something of another datum.

use super::{Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Content, Datum, Id};

/// A datum that connects another in one of these roles says something of it, or puts it in its place. A recording, a fact, a
/// membership, the connection of an alias and a removal are such datums.
pub const SAYS_OF_OTHERS: [Id; 21] = [
    v::RECORDED,
    v::BY,
    v::FROM,
    v::WHY,
    v::FIELD,
    v::MEMBER,
    v::SET,
    v::ALIAS,
    v::OF,
    v::DUPLICATE,
    v::TYPED,
    v::TYPE,
    v::WITHDRAWS,
    v::CONFIRMS,
    v::REMOVES,
    v::TIMELINE,
    v::VIEW,
    v::OBSERVED,
    v::ERASED,
    v::DROPPED,
    v::COPIED,
];

/// What is connected in one of these roles was made for the datum that connects it: the text of an alias, a field, a
/// date and a view.
pub const MADE_FOR_OTHERS: [Id; 6] = [v::ALIAS, v::FIELD, v::STARTS_AT, v::ENDS_AT, v::READS, v::VIEW];

/// Whether a datum by its own words is a thing or a note. A thing connects nothing. A note may connect what it is about,
/// and has a text. A message that answers another has its text in a fact.
pub fn is_for_itself(datum: &Datum) -> bool {
    if datum.links.is_empty() {
        return true;
    }
    datum.links.iter().all(|link| !SAYS_OF_OTHERS.contains(&link.role))
        && (matches!(datum.content(), Some(Content::Text(_))) || datum.one(v::ANSWERS).is_some())
}

/// The things and notes that a store holds, the newest first, whether or not they count or hold.
pub fn newest<N: Network + ?Sized>(network: &N, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
    newest_that(network, before, most, |datum| {
        Ok(network.find(datum)?.is_some_and(|datum| !datum.is_gone()))
    })
}

fn newest_that<N: Network + ?Sized>(
    network: &N,
    before: Option<Id>,
    most: usize,
    fits: impl Fn(Id) -> Result<bool, Refusal>,
) -> Result<Vec<Id>, Refusal> {
    let (mut found, mut before) = (vec![], before);
    while found.len() < most {
        let part = network.newest_for_themselves(before, (most - found.len()).max(16))?;
        let Some(last) = part.last() else { break };
        before = Some(*last);
        for id in part {
            if found.len() < most && !is_reason(network, id)? && fits(id)? {
                found.push(id);
            }
        }
    }
    Ok(found)
}

/// Whether a datum was recorded to say why the others beside it were. An older datum that a later recording names as its
/// reason is still what it was.
fn is_reason<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    Ok(network
        .recording(id)?
        .is_some_and(|recording| recording.why == Some(id)))
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// The things and notes that count and were not corrected, removed, erased or dropped, the newest first. They are given
    /// whatever scope they belong to.
    pub fn newest(&self, before: Option<Id>, most: usize) -> Result<Vec<Id>, Refusal> {
        newest_that(self.network, before, most, |id| {
            Ok(self.counted(id)?
                && !self.held(id)?.is_gone()
                && !self.is_corrected(id)?
                && self.what_removed(id, None)?.is_empty())
        })
    }
}
