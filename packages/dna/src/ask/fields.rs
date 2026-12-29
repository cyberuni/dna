//! Which datums are fields, how often each is used, and the one field that DNA fills in itself, `dna:by`.

use super::{words::caseless, Made, Network, Reader, Refusal, Standing, Toward};
use crate::datum::{vocabulary as v, Body, Content, Datum, Id, Link};
use std::collections::BTreeSet;

/// What an alias that names a field begins with.
const START: &str = "field:";

/// The most facts of a field that are looked at to tell how often it is used, the newest ones (R1332).
pub const MOST_FACTS: usize = 1000;
/// Once more hold than this, no more are looked at. Whoever chooses a field by it needs no greater number.
pub const MOST_USED: usize = 100;
/// So many facts are found first, and all others together when these are not enough.
const FIRST_FACTS: usize = 128;

/// The name that an alias gives a field: what follows `field:`, in whatever letter case that is.
pub fn field_named_by(alias: &str) -> Option<&str> {
    let (_, name) = alias.split_once(':')?;
    caseless(alias).starts_with(START).then_some(name)
}

/// What a datum makes a field: what it names as one, what it reads by a rule, and what it gives an alias that names a
/// field.
pub fn fields_in(datum: &Datum, find: impl Fn(Id) -> Result<Option<Datum>, Refusal>) -> Result<BTreeSet<Id>, Refusal> {
    let mut all: BTreeSet<Id> = datum.all(v::FIELD).chain(datum.all(v::READS)).collect();
    for alias in datum.all(v::ALIAS) {
        let names_one =
            |text: &Datum| matches!(text.content(), Some(Content::Text(text)) if field_named_by(text).is_some());
        if find(alias)?.as_ref().is_some_and(names_one) {
            all.extend(datum.all(v::OF));
        }
    }
    Ok(all)
}

/// How often a field is used.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Used {
    /// How many of the facts that were looked at hold and are given.
    pub count: usize,
    /// Whether all of them were looked at. If not, at least so many hold.
    pub counted_all: bool,
    /// The newest of those that hold, few of them.
    pub newest: Vec<Id>,
}

/// The fact that says in the field `dna:by` who recorded a datum. It is the recording, by its identity.
pub fn by_recording(thing: Id, recording: Id, by: Id) -> Datum {
    let link = |role, to| Link { role, to };
    Datum {
        id: recording,
        body: Body::Held(None),
        links: vec![link(v::SUBJECT, thing), link(v::FIELD, v::BY), link(v::VALUE, by)],
    }
}

impl<N: Network + ?Sized> Reader<'_, N> {
    /// Whether it is a field (store#K85): a word of DNA, what some datum names as a field or reads by a rule, whoever
    /// recorded that and in any scope, or what has an alias that names a field.
    pub fn is_field(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() || self.used_as_field(id)? {
            return Ok(true);
        }
        for connection in self.attached(id, v::OF)? {
            let datum = self.held(connection)?;
            let named = fields_in(&datum, |text| Ok(self.datum(text)?.map(|text| (*text).clone())))?;
            if named.contains(&id) && self.stands(connection)? && self.holds_in_time(connection, None)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The fields that are there and that somebody made, those of a view or all of the store, in recorded order. Of those that
    /// were merged it gives one. Then how many there are that the view does not have (R1331). It stops at `most`.
    pub fn fields(&self, most: usize) -> Result<(Vec<Id>, usize), Refusal> {
        let (mut seen, mut found, mut outside) = (BTreeSet::new(), vec![], 0);
        for id in self.network().fields()? {
            if id.is_vocabulary() || seen.contains(&id) {
                continue;
            }
            let all = self.all_merged(id)?;
            seen.extend(all.iter().copied());
            let last = self.merged_into(id)?;
            let mut there = vec![];
            let mut is_one = false;
            for &one in all.iter() {
                is_one |= self.is_field(one)?;
                if self.is_there_to_use(one)? {
                    there.push(one);
                }
            }
            if !is_one || there.is_empty() {
                continue;
            }
            there.sort_unstable_by_key(|one| (*one != last, *one));
            let mut shown = None;
            for one in there {
                if self.is_shown(one)? {
                    shown = Some(one);
                    break;
                }
            }
            match shown {
                Some(one) => {
                    found.push(one);
                    if found.len() >= most {
                        break;
                    }
                }
                None => outside += 1,
            }
        }
        found.sort_unstable();
        Ok((found, outside))
    }

    fn is_there_to_use(&self, id: Id) -> Result<bool, Refusal> {
        if id.is_vocabulary() {
            return Ok(true);
        }
        Ok(self.is_recorded(id)?
            && !self.held(id)?.is_gone()
            && self.stands(id)?
            && self.thing_removed_by(id)?.is_empty())
    }

    /// How many facts in a field hold now, in whatever scope, and are given, and the newest `most` of them (R1332).
    pub fn used(&self, field: Id, most: usize) -> Result<Used, Refusal> {
        let mut used = Used::default();
        let mut before = self.moment_cut().later(1);
        for at_once in [FIRST_FACTS, MOST_FACTS - FIRST_FACTS] {
            let facts = self.facts_in(field, before, at_once + 1)?;
            for (at, &id) in facts.iter().take(at_once).enumerate() {
                before = id;
                if self.is_fact_in_use(id)? {
                    used.count += 1;
                    if used.newest.len() < most {
                        used.newest.push(id);
                    }
                }
                if used.count > MOST_USED {
                    used.counted_all = at + 1 == facts.len();
                    return Ok(used);
                }
            }
            used.counted_all = facts.len() <= at_once;
            if used.counted_all {
                break;
            }
        }
        Ok(used)
    }

    /// The newest datums before one that name a field, or one that was merged with it.
    fn facts_in(&self, field: Id, before: Id, most: usize) -> Result<Vec<Id>, Refusal> {
        let mut facts = vec![];
        for &one in self.all_merged(field)?.iter() {
            let named = [(Some(v::FIELD), one)];
            facts.extend(
                self.network()
                    .together_part(&named, Some(before), Toward::Start, most, None)?,
            );
        }
        facts.sort_unstable();
        facts.dedup();
        facts.reverse();
        facts.truncate(most);
        Ok(facts)
    }

    /// The names that aliases give a field, each with the datum that connects the alias (store#K85).
    pub fn names_given(&self, field: Id) -> Result<Vec<(String, Id)>, Refusal> {
        let all = self.aliased(None, Some(field), false)?.into_iter();
        Ok(all
            .filter_map(|one| Some((field_named_by(&one.alias)?.to_owned(), one.connection)))
            .collect())
    }

    fn is_fact_in_use(&self, id: Id) -> Result<bool, Refusal> {
        let datum = self.held(id)?;
        if Made::of_datum(&datum) != Made::Fact || datum.is_gone() || !self.is_given(id)? || !self.stands(id)? {
            return Ok(false);
        }
        // What only tells of something that is removed goes with it (R1141).
        if self.is_gone_along(id, &[])? {
            return Ok(false);
        }
        let mut scopes: Vec<Option<Id>> = self.scopes_of(id)?.into_iter().map(Some).collect();
        if scopes.is_empty() {
            scopes.push(None);
        }
        for scope in scopes {
            match self.holds_in_time(id, scope) {
                Ok(true) => return Ok(true),
                // The moment that is asked about can be none of a story.
                Ok(false) | Err(Refusal::NotOnTimeline { .. }) => {}
                Err(other) => return Err(other),
            }
        }
        Ok(false)
    }

    /// The facts that DNA itself gives in the field `dna:by`: who recorded a thing, and each that was merged with it (R1330).
    pub(super) fn recorders(&self, thing: Id) -> Result<Vec<Standing>, Refusal> {
        let mut found = vec![];
        for &one in self.all_merged(thing)?.iter() {
            if one.is_vocabulary() || !self.is_recorded(one)? || !self.is_wanted(one)? {
                continue;
            }
            let Some(recording) = self.recording(one)? else {
                continue;
            };
            found.push(Standing {
                fact: by_recording(one, recording.id, recording.by),
                source: recording.by,
                recording,
                in_doubt: false,
            });
        }
        found.sort_unstable_by_key(|one| (one.recording.id, one.fact.one(v::SUBJECT)));
        Ok(found)
    }

    /// Whether one of these recorded something, for a thing or a note alone.
    pub(super) fn recording_by(&self, thing: Id, by: &[Id]) -> Result<Option<Id>, Refusal> {
        Ok(self
            .recording(thing)?
            .filter(|recording| by.contains(&recording.by))
            .map(|recording| recording.id))
    }
}
