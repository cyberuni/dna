//! What a source gives (K41), as seen from one moment.

use super::{is_reading, OtherTotal};
use crate::{
    ask::{Network, Reader, Reading, Refusal},
    datum::{vocabulary as v, Id},
};
use std::collections::{BTreeMap, BTreeSet};

/// Fields that say what people still have to do with a thing, and nothing about the thing (R812).
const ATTENTION: [Id; 3] = [v::AWAITS, v::READ_TO, v::DEALT_WITH];

#[derive(Debug, Default, PartialEq)]
pub struct Given {
    pub facts: BTreeSet<Id>,
    /// Memberships, and what connects a thing in a role.
    pub others: BTreeSet<Id>,
    /// What each field of a thing that is read as a sum gives, by thing, scope and field.
    pub totals: BTreeMap<(Id, Option<Id>, Id), Reading>,
    /// The facts in those totals, which a source does not give (K41).
    pub summed: BTreeSet<Id>,
    pub in_doubt: BTreeSet<Id>,
    pub history_dropped: bool,
}

impl Given {
    pub fn is_empty(&self) -> bool {
        self.facts.is_empty() && self.others.is_empty() && self.totals.is_empty()
    }

    pub fn all(&self) -> BTreeSet<Id> {
        self.facts.union(&self.others).copied().collect()
    }

    /// The totals that are not the same now.
    pub fn other_totals(&self, now: &Self) -> Vec<OtherTotal> {
        let mut keys: Vec<_> = self.totals.keys().chain(now.totals.keys()).collect();
        keys.sort_unstable();
        keys.dedup();
        let total = |reading: Option<&Reading>| match reading {
            Some(Reading::Total(total)) => Some(total.clone()),
            _ => None,
        };
        keys.into_iter()
            .map(|key| (key, self.totals.get(key), now.totals.get(key)))
            // Compared as written, because what is not a number is not equal to itself.
            .filter(|(_, was, now)| format!("{was:?}") != format!("{now:?}"))
            .map(|(&(thing, scope, field), was, now)| OtherTotal {
                thing,
                scope,
                field,
                was: total(was),
                now: total(now),
            })
            .collect()
    }

    /// All that holds for a thing, without what is no news about it.
    pub fn whole<N: Network + ?Sized>(
        &mut self,
        reader: &Reader<'_, N>,
        thing: Id,
        scopes: &[Option<Id>],
    ) -> Result<(), Refusal> {
        let mut fields = BTreeSet::new();
        for one in joined(reader, thing)? {
            for fact in reader.attached(one, v::SUBJECT)? {
                fields.extend(reader.held(fact)?.one(v::FIELD));
            }
        }
        let mut found = Given::default();
        for field in fields.into_iter().filter(|field| !ATTENTION.contains(field)) {
            for scope in scopes {
                let mut one = Given::default();
                one.field(reader, thing, field, &[*scope])?;
                one.leave_out_what_rests_on(reader, thing, (thing, *scope, field))?;
                found.add(one);
            }
        }
        found.connecting(reader, thing, v::SET, scopes)?;
        self.add(found);
        Ok(())
    }

    pub fn add(&mut self, other: Self) {
        self.facts.extend(other.facts);
        self.others.extend(other.others);
        self.totals.extend(other.totals);
        self.summed.extend(other.summed);
        self.in_doubt.extend(other.in_doubt);
        self.history_dropped |= other.history_dropped;
    }

    /// Leaves out the facts of one field that are themselves derived from the thing (R812), also from its total.
    fn leave_out_what_rests_on<N: Network + ?Sized>(
        &mut self,
        reader: &Reader<'_, N>,
        thing: Id,
        total: (Id, Option<Id>, Id),
    ) -> Result<(), Refusal> {
        let mut out = vec![];
        for fact in self.facts.iter().chain(&self.summed) {
            if rests_on(reader, *fact, thing)? {
                out.push(*fact);
            }
        }
        for fact in &out {
            self.facts.remove(fact);
            self.in_doubt.remove(fact);
            self.summed.remove(fact);
        }
        if !out.is_empty() && self.totals.remove(&total).is_some() && !self.summed.is_empty() {
            let left: Vec<Id> = self.summed.iter().copied().collect();
            self.totals.insert(total, reader.total(&left)?);
        }
        Ok(())
    }

    /// One field of a thing, or what connects the thing in one role. A datum can serve as both.
    pub fn part<N: Network + ?Sized>(
        &mut self,
        reader: &Reader<'_, N>,
        thing: Id,
        part: Id,
        scopes: &[Option<Id>],
    ) -> Result<(), Refusal> {
        self.field(reader, thing, part, scopes)?;
        self.connecting(reader, thing, part, scopes)
    }

    fn field<N: Network + ?Sized>(
        &mut self,
        reader: &Reader<'_, N>,
        thing: Id,
        field: Id,
        scopes: &[Option<Id>],
    ) -> Result<(), Refusal> {
        for scope in scopes {
            let state = reader.field_in(thing, field, *scope)?;
            self.history_dropped |= state.history_dropped;
            self.in_doubt.extend(&state.total_in_doubt);
            match &state.reading {
                Reading::Facts(facts) => {
                    self.facts.extend(facts.iter().map(|one| one.fact.id));
                    self.in_doubt
                        .extend(facts.iter().filter(|one| one.in_doubt).map(|one| one.fact.id));
                }
                total => {
                    self.totals.insert((thing, *scope, field), total.clone());
                    self.summed.extend(&state.summed);
                }
            }
        }
        Ok(())
    }

    fn connecting<N: Network + ?Sized>(
        &mut self,
        reader: &Reader<'_, N>,
        thing: Id,
        role: Id,
        scopes: &[Option<Id>],
    ) -> Result<(), Refusal> {
        for scope in scopes {
            let found = reader.connecting_in(&[(Some(role), thing)], false, *scope)?;
            self.others.extend(found.matches.iter().map(|one| one.datum));
            self.history_dropped |= found.history_dropped;
        }
        Ok(())
    }
}

/// Whether a fact was itself derived from a thing, from a reading of it, or from a fact about it.
fn rests_on<N: Network + ?Sized>(reader: &Reader<'_, N>, fact: Id, thing: Id) -> Result<bool, Refusal> {
    for source in super::source::sources(reader, fact)?
        .into_iter()
        .flat_map(|from| from.all)
    {
        let datum = reader.held(source)?;
        if source == thing
            || (is_reading(&datum) && datum.connects(Some(v::OF), thing))
            || (datum.is_fact() && datum.connects(Some(v::SUBJECT), thing))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Every thing that some merge joins with this one, also a merge that does not count.
pub fn joined<N: Network + ?Sized>(reader: &Reader<'_, N>, thing: Id) -> Result<Vec<Id>, Refusal> {
    let mut all = vec![thing];
    let mut next = 0;
    while next < all.len() {
        for (role, other) in [(v::DUPLICATE, v::OF), (v::OF, v::DUPLICATE)] {
            for merge in reader.attached(all[next], role)? {
                let merge = reader.held(merge)?;
                if merge.one(v::DUPLICATE).is_some() {
                    for one in merge.all(other) {
                        if !all.contains(&one) {
                            all.push(one);
                        }
                    }
                }
            }
        }
        next += 1;
    }
    Ok(all)
}
