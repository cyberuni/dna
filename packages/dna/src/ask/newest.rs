//! The newest things and notes: what somebody recorded for itself, and not to say something of another datum.

use super::{fields::fields_in, inside::Keys, Network, Reader, Refusal, Toward};
use crate::datum::{vocabulary as v, Body, Content, Datum, Id, Link};

/// What a datum that connects others is, told by its own connections.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Made {
    /// It says something of a thing in a field.
    Fact,
    /// It puts a member in a set.
    Membership,
    /// It holds an alias, a merge, a view or a removal, or it is a record of DNA.
    Held,
    /// Anything else, such as a note.
    Other,
}

impl Made {
    /// A word alone does not make a datum a fact or a membership, because a note can connect in any role: both parts of the
    /// pair have to be there.
    pub fn of(links: &[Link], is_empty: bool) -> Made {
        let has = |role: Id| links.iter().any(|link| link.role == role);
        let types = |link: &Link| link.role == v::TYPE && link.to.is_vocabulary();
        if [v::RECORDED, v::ERASED, v::DROPPED, v::COPIED].into_iter().any(has) {
            Made::Held
        } else if has(v::SUBJECT) && has(v::FIELD) {
            Made::Fact
        } else if has(v::MEMBER) && has(v::SET) {
            Made::Membership
        } else if (has(v::ALIAS) || has(v::DUPLICATE)) && has(v::OF)
            || has(v::TYPED) && links.iter().any(types)
            || is_empty && (is_of_a_view(&has) || has(v::WITHDRAWS) || has(v::REMOVES) || has(v::OF))
        {
            Made::Held
        } else {
            Made::Other
        }
    }

    pub fn of_datum(datum: &Datum) -> Made {
        Made::of(&datum.links, matches!(datum.body, Body::Held(None)))
    }
}

/// Which kinds a question takes in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Which {
    Only(Made),
    Not(Made),
}

impl Which {
    pub fn takes(self, made: Made) -> bool {
        match self {
            Which::Only(wanted) => made == wanted,
            Which::Not(unwanted) => made != unwanted,
        }
    }
}

fn is_of_a_view(has: &impl Fn(Id) -> bool) -> bool {
    let parts = [v::INCLUDES, v::EXCLUDES, v::READS, v::FIELD, v::MAY_DROP, v::MAY_ERASE];
    has(v::VIEW) && parts.into_iter().any(has)
}

/// What is connected in one of these roles can have been made only for the datum that connects it: the text of an alias, a
/// field, a date and a view. What an alias that names a field leads to is one too (`fields::fields_in`), and so is a reason.
pub const MADE_FOR_OTHERS: [Id; 6] = [v::ALIAS, v::FIELD, v::STARTS_AT, v::ENDS_AT, v::READS, v::VIEW];

/// The aliases of one capture that are looked at, to tell whether they name a field.
const MOST_ALIASES: usize = 100;

/// Whether a datum by its own words is a thing or a note. A thing connects nothing. A note connects something and has a
/// text. A message that answers another has its text in a fact.
pub fn is_for_itself(datum: &Datum) -> bool {
    datum.links.is_empty()
        || Made::of_datum(datum) == Made::Other
            && (matches!(datum.content(), Some(Content::Text(_))) || datum.one(v::ANSWERS).is_some())
}

/// What a datum makes a list of the newest give though no entry brings it into a view by itself: whatever it merges, because
/// such a one can be in a view by another, and itself, when it is a note that says something of others.
/// One that lost its content is in no such list, and does not tell any more whether it had a text and so was a note.
pub fn listed_apart(datum: &Datum) -> Vec<Id> {
    let mut all = vec![];
    if datum.one(v::DUPLICATE).is_some() {
        all.extend(datum.all(v::DUPLICATE).chain(datum.all(v::OF)));
    }
    if !datum.is_gone() && is_for_itself(datum) && Keys::of(datum).is_saying() {
        all.push(datum.id);
    }
    all.retain(|id| !id.is_vocabulary());
    all
}

/// Whether a datum with these connections could do so, whatever it holds.
pub fn can_list_apart(links: &[Link]) -> bool {
    links.iter().any(|link| link.role == v::DUPLICATE)
        || Made::of(links, false) == Made::Other && Keys::among(links).is_saying()
}

/// Whether a datum was recorded only as a part of what was recorded together with it. What others say of it later changes
/// nothing, so a thing stays a thing.
pub(crate) fn is_a_part<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    Ok(made_for(network, id)?.is_some())
}

/// Whether a text is only an alias (R1005): it was recorded for the alias that connects it. It stays that when the alias is
/// gone, and a text that somebody recorded as something of its own never becomes that.
pub(crate) fn is_only_an_alias<N: Network + ?Sized>(network: &N, datum: &Datum) -> Result<bool, Refusal> {
    Ok(is_for_itself(datum) && made_for(network, datum.id)? == Some(v::ALIAS))
}

/// Whether a datum was recorded as a part in one of these roles. A reason is not, also when it is the text of an alias too.
pub(crate) fn is_a_part_as<N: Network + ?Sized>(network: &N, id: Id, roles: &[Id]) -> Result<bool, Refusal> {
    Ok(made_for(network, id)?.is_some_and(|role| roles.contains(&role)))
}

/// Whether a thing can be named by its own text (store#R31): it is no part, or it is a field.
pub(crate) fn is_named_by_its_text<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    Ok(made_for(network, id)?.is_none_or(|role| [v::FIELD, v::OF].contains(&role)))
}

/// The role in which a datum was recorded as a part of what was recorded together with it. A field that only an alias names
/// has the role `of`. `None` when it is no part.
fn made_for<N: Network + ?Sized>(network: &N, id: Id) -> Result<Option<Id>, Refusal> {
    let Some(recording) = network.recording(id)? else {
        return Ok(None);
    };
    // An older datum that a later recording names as its reason is still what it was.
    if recording.why == Some(id) {
        return Ok(Some(v::WHY));
    }
    let roles = network.roles(id)?;
    let beside = |role: Id| -> Result<bool, Refusal> {
        if !roles.contains(&role) {
            return Ok(false);
        }
        let first = network.together_part(&[(Some(role), id)], None, Toward::End, 1, None)?;
        Ok(first.first().is_some_and(|first| *first <= recording.id))
    };
    // A field that is made before any fact is in it has only the alias that names it so.
    let is_named_as_field = || -> Result<bool, Refusal> {
        if !roles.contains(&v::OF) {
            return Ok(false);
        }
        let first = network.together_part(&[(Some(v::OF), id)], None, Toward::End, MOST_ALIASES, None)?;
        for connection in first.into_iter().take_while(|one| *one <= recording.id) {
            if let Some(datum) = network.find(connection)? {
                if fields_in(&datum, |text| network.find(text))?.contains(&id) {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    };
    for role in MADE_FOR_OTHERS.map(Some).into_iter().chain([None]) {
        let is_made_for_others = match role {
            Some(role) => beside(role)?,
            None => is_named_as_field()?,
        };
        if is_made_for_others {
            // A chapter that has a name or a place in a list is a thing, also when a fact beside it starts there.
            let names = network.together(&[(Some(v::SUBJECT), id), (Some(v::FIELD), v::NAME)])?;
            let is_kept = names.iter().any(|name| *name <= recording.id) || beside(v::MEMBER)?;
            return Ok((!is_kept).then_some(role.unwrap_or(v::OF)));
        }
    }
    Ok(None)
}

/// The things and notes that a store holds, whether or not they count or hold: the newest first, or toward the end, beginning
/// after one. Only what was recorded by `until` is given.
pub fn newest<N: Network + ?Sized>(
    network: &N,
    from: Option<Id>,
    way: Toward,
    most: usize,
    until: Id,
) -> Result<Vec<Id>, Refusal> {
    // Toward the start it begins at that point, and toward the end it stops there.
    let from = match (from, way) {
        (from, Toward::End) => from,
        (Some(from), Toward::Start) if from <= until => Some(from),
        _ if until == Id::AFTER_ALL => from,
        _ => Some(until),
    };
    let mut found = newest_that(network, from, way, most, |datum| {
        // Later ones fill the part, so that the search ends there.
        Ok(datum > until || network.find(datum)?.is_some_and(|datum| !datum.is_gone()))
    })?;
    found.retain(|datum| *datum <= until);
    Ok(found)
}

fn newest_that<N: Network + ?Sized>(
    network: &N,
    mut from: Option<Id>,
    way: Toward,
    most: usize,
    fits: impl Fn(Id) -> Result<bool, Refusal>,
) -> Result<Vec<Id>, Refusal> {
    let mut found = vec![];
    while found.len() < most {
        let part = network.newest_for_themselves(from, way, (most - found.len()).max(16))?;
        let Some(last) = part.last() else { break };
        from = Some(*last);
        for id in part {
            if found.len() < most && fits(id)? && !is_a_part(network, id)? {
                found.push(id);
            }
        }
    }
    Ok(found)
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// The things and notes that count and were not corrected, removed, erased or dropped, the newest first, or toward the
    /// end, beginning after one. They are given whatever scope they belong to. Those that were merged are one. A view with the erasures gives their records too.
    pub fn newest(&self, from: Option<Id>, way: Toward, most: usize) -> Result<Vec<Id>, Refusal> {
        if let Some(inside) = self.sees()? {
            return inside.newest_that(from, way, most, |id| {
                let datum = self.held(id)?;
                Ok(self.is_wanted(id)?
                    && (datum.one(v::ERASED).is_some() || is_for_itself(&datum) && !is_a_part(self.network, id)?)
                    && self.is_there(id)?
                    && self.stands_for_all(id)?)
            });
        }
        newest_that(self.network, from, way, most, |id| {
            Ok(self.is_wanted(id)? && self.is_there(id)? && self.stands_for_all(id)?)
        })
    }

    fn is_there(&self, id: Id) -> Result<bool, Refusal> {
        Ok(
            self.is_shown(id)?
                && !self.held(id)?.is_gone()
                && self.stands(id)?
                && self.thing_removed_by(id)?.is_empty(),
        )
    }

    /// Whether it is the one that is listed of those that it was merged with: the first that was merged into no other, or,
    /// when none of these is there, the first of the others that are.
    fn stands_for_all(&self, id: Id) -> Result<bool, Refusal> {
        let merged = self.all_merged(id)?;
        if merged.len() == 1 {
            return Ok(true);
        }
        if let Some(listed) = self.listed.borrow().get(&merged[0]) {
            return Ok(*listed == Some(id));
        }
        // One can be merged into several that were never merged into each other. Each of them all has to find the same one,
        // so all that were merged into no other come first, in the order they were recorded.
        let mut all = merged.to_vec();
        all.sort_unstable();
        let (mut ends, mut others) = (vec![], vec![]);
        for one in all {
            match self.merged_into(one)? == one {
                true => ends.push(one),
                false => others.push(one),
            }
        }
        let mut listed = None;
        for one in ends.into_iter().chain(others) {
            if !one.is_vocabulary()
                && self.is_there(one)?
                && is_for_itself(&*self.held(one)?)
                && !is_a_part(self.network, one)?
            {
                listed = Some(one);
                break;
            }
        }
        self.listed.borrow_mut().insert(merged[0], listed);
        Ok(listed == Some(id))
    }
}
