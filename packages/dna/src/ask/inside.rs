//! What is in a view and what is seen in it, as the new views have it (K61 to K66, D165). It is the definition in code,
//! written to be read and not to be fast.
//!
//! DNA does not use it yet: no answer, request or command changes by it. What a view includes today is in `schema`.

use super::Refusal;
use crate::datum::{vocabulary as v, Datum, Id};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// What the definition has to know of a store, for the moment that a question asks about. All of it is so in the whole
/// store: no view and no author changes it. An implementation only finds and tells what holds. It decides nothing about views.
pub trait Whole {
    /// The datum, or `None` when it was not recorded by the moment.
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal>;
    /// Whether it was recorded by the moment, and is then neither corrected (K24) nor removed (K60).
    fn stands(&self, id: Id) -> Result<bool, Refusal>;
    /// What was recorded by the moment and names it in the role `replaces`.
    fn replaced_by(&self, id: Id) -> Result<Vec<Id>, Refusal>;
    /// Each datum that is one with it by a merge that is not corrected, itself included.
    fn merged(&self, id: Id) -> Result<Vec<Id>, Refusal>;
    /// The entries whose recording names this view. The recordings themselves are not among them.
    fn recorded_in(&self, view: Id) -> Result<Vec<Id>, Refusal>;
    /// What this view says that it includes or takes out, as far as that holds, whatever its scope.
    fn changes_of(&self, view: Id) -> Result<Vec<Change>, Refusal>;
    /// What a membership that holds puts on this list, whatever its scope.
    fn members(&self, list: Id) -> Result<Vec<Id>, Refusal>;
    fn is_view(&self, id: Id) -> Result<bool, Refusal>;
}

/// One entry in which a view includes something or takes it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub entry: Id,
    pub what: Id,
    pub includes: bool,
}

/// What a datum names in key roles (K62).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keys {
    /// Nothing. It is a thing.
    None,
    /// It is a saying about all of these.
    Each(Vec<Id>),
    /// It is a correction, a confirmation, a removal or a recording. One of all these is enough for it to be seen.
    Any {
        upheld: Vec<Id>,
        /// What it withdraws or removes. Recording that something no longer holds brings nothing into a view (K64).
        taken_back: Vec<Id>,
    },
}

impl Keys {
    pub fn of(datum: &Datum) -> Keys {
        let leads = datum.one(v::ALIAS).is_some() || datum.one(v::DUPLICATE).is_some();
        let named = |is_key: &dyn Fn(Id) -> bool| -> Vec<Id> {
            let keys: BTreeSet<Id> = datum
                .links
                .iter()
                .filter(|link| is_key(link.role))
                .map(|link| link.to)
                .collect();
            keys.into_iter().collect()
        };
        let own = named(&|role| match role {
            v::SUBJECT | v::FIELD | v::SET | v::MEMBER | v::TYPED | v::VIEW => true,
            // A reading names a thing in the same role, and is about nothing.
            v::OF => leads,
            _ => false,
        });
        if !own.is_empty() {
            return Keys::Each(own);
        }
        let upheld = named(&|role| [v::REPLACES, v::CONFIRMS, v::RECORDED].contains(&role));
        let mut taken_back = named(&|role| [v::WITHDRAWS, v::REMOVES].contains(&role));
        taken_back.retain(|key| !upheld.contains(key));
        match upheld.is_empty() && taken_back.is_empty() {
            true => Keys::None,
            false => Keys::Any { upheld, taken_back },
        }
    }

    pub fn is_saying(&self) -> bool {
        *self != Keys::None
    }

    pub fn all(&self) -> impl Iterator<Item = Id> + '_ {
        let (some, others): (&[Id], &[Id]) = match self {
            Keys::None => (&[], &[]),
            Keys::Each(keys) => (keys, &[]),
            Keys::Any { upheld, taken_back } => (upheld, taken_back),
        };
        some.iter().chain(others).copied()
    }
}

/// A datum, and all that its keys lead to.
struct Way {
    keys: BTreeMap<Id, Keys>,
}

impl Way {
    /// Remarks on remarks can be a long chain, so nothing here calls itself.
    fn from(whole: &impl Whole, id: Id) -> Result<Way, Refusal> {
        let (mut keys, mut open) = (BTreeMap::new(), vec![id]);
        while let Some(one) = open.pop() {
            if keys.contains_key(&one) {
                continue;
            }
            // What the store did not hold by the moment is about nothing, and is not seen.
            if let Some(datum) = whole.find(one)? {
                let of = Keys::of(&datum);
                open.extend(of.all());
                keys.insert(one, of);
            }
        }
        Ok(Way { keys })
    }

    /// The things of which `fits` is true, and the sayings that rest on them. A saying in a circle rests on nothing.
    fn resting(&self, mut fits: impl FnMut(Id) -> Result<bool, Refusal>) -> Result<HashSet<Id>, Refusal> {
        let (mut resting, mut open) = (HashSet::new(), vec![]);
        let mut said_of: HashMap<Id, Vec<Id>> = HashMap::new();
        let mut lacks: HashMap<Id, usize> = HashMap::new();
        for (id, keys) in &self.keys {
            match keys {
                Keys::None if fits(*id)? => open.push(*id),
                Keys::None => {}
                Keys::Each(of) => drop(lacks.insert(*id, of.len())),
                Keys::Any { .. } => drop(lacks.insert(*id, 1)),
            }
            for key in keys.all() {
                said_of.entry(key).or_default().push(*id);
            }
        }
        while let Some(one) = open.pop() {
            if !resting.insert(one) {
                continue;
            }
            for saying in said_of.get(&one).into_iter().flatten() {
                if let Some(lacks) = lacks.get_mut(saying) {
                    *lacks = lacks.saturating_sub(1);
                    if *lacks == 0 {
                        open.push(*saying);
                    }
                }
            }
        }
        Ok(resting)
    }
}

/// What a datum is about in the end (K63): itself when it is a thing, and else the things to which its keys lead.
/// Nothing when it only leads back to itself.
pub fn about(whole: &impl Whole, id: Id) -> Result<BTreeSet<Id>, Refusal> {
    led_to(whole, id, true)
}

/// The same, or without what something on the way only withdraws or removes.
fn led_to(whole: &impl Whole, id: Id, also_taken_back: bool) -> Result<BTreeSet<Id>, Refusal> {
    let way = Way::from(whole, id)?;
    let resting = way.resting(|_| Ok(true))?;
    let (mut things, mut open, mut seen) = (BTreeSet::new(), vec![id], HashSet::new());
    while let Some(one) = open.pop() {
        if !resting.contains(&one) || !seen.insert(one) {
            continue;
        }
        match &way.keys[&one] {
            Keys::None => drop(things.insert(one)),
            Keys::Any { upheld, .. } if !also_taken_back => open.extend(upheld),
            keys => open.extend(keys.all()),
        }
    }
    Ok(things)
}

/// A view, as a question looks at it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Looked {
    pub view: Id,
    /// The question asks for history, so what was corrected or removed brings in too (R1202).
    pub for_history: bool,
}

/// Whether a thing is in a view (K65). A saying is never in one. It is seen there or not.
pub fn is_in(whole: &impl Whole, at: Looked, thing: Id) -> Result<bool, Refusal> {
    if thing.is_vocabulary() {
        return Ok(true);
    }
    if whole.find(thing)?.is_none_or(|datum| Keys::of(&datum).is_saying()) {
        return Ok(false);
    }
    let one: BTreeSet<Id> = whole.merged(thing)?.into_iter().collect();
    if one.iter().any(|one| one.is_vocabulary()) {
        return Ok(true);
    }
    let is_about = |id: Id| -> Result<bool, Refusal> { Ok(!about(whole, id)?.is_disjoint(&one)) };
    let (mut open, mut seen) = (vec![at.view], HashSet::new());
    while let Some(view) = open.pop() {
        if !seen.insert(view) {
            continue;
        }
        // Views that were merged are one, so each says something for all of them.
        let views = whole.merged(view)?;
        seen.extend(&views);
        let mut changes = vec![];
        for view in &views {
            changes.extend(whole.changes_of(*view)?);
        }
        match newest(&changes, &one) {
            // Here it ends. Another way may still lead to it.
            Some(false) => continue,
            Some(true) => return Ok(true),
            None => {}
        }
        for view in &views {
            for entry in whole.recorded_in(*view)? {
                if !brings_in(whole, entry, at.for_history)?.is_disjoint(&one) {
                    return Ok(true);
                }
            }
        }
        let named: BTreeSet<Id> = changes.iter().map(|change| change.what).collect();
        for what in named {
            let merged: BTreeSet<Id> = whole.merged(what)?.into_iter().collect();
            if newest(&changes, &merged) != Some(true) {
                continue;
            }
            let mut is_there = false;
            for part in &merged {
                if is_about(*part)? {
                    return Ok(true);
                }
                is_there |= whole.stands(*part)?;
            }
            // A list or a view that is gone has nothing to give.
            for part in merged.iter().filter(|_| is_there) {
                for member in whole.members(*part)? {
                    if is_about(member)? {
                        return Ok(true);
                    }
                }
                if whole.is_view(*part)? {
                    open.push(*part);
                }
            }
        }
    }
    Ok(false)
}

/// Whether somebody who looks at the view is shown this datum (K66). Whether it still holds is another question.
pub fn is_seen(whole: &impl Whole, at: Looked, id: Id) -> Result<bool, Refusal> {
    let seen = Way::from(whole, id)?.resting(|thing| is_in(whole, at, thing))?;
    Ok(seen.contains(&id))
}

/// The things that an entry brings into the view that it was recorded in (K64): those that it is about, while it stands or
/// something that took its place does. A question for history leaves out nothing.
fn brings_in(whole: &impl Whole, entry: Id, for_history: bool) -> Result<BTreeSet<Id>, Refusal> {
    let (mut open, mut seen) = (vec![entry], HashSet::from([entry]));
    let mut stands = for_history;
    while let Some(one) = open.pop().filter(|_| !stands) {
        stands = whole.stands(one)?;
        open.extend(whole.replaced_by(one)?.into_iter().filter(|by| seen.insert(*by)));
    }
    match stands {
        true => led_to(whole, entry, for_history),
        false => Ok(BTreeSet::new()),
    }
}

/// What a view said last of a thing or of one that is merged with it: that it includes it, or that it takes it out. One
/// entry that says both takes it out.
fn newest(changes: &[Change], one: &BTreeSet<Id>) -> Option<bool> {
    let of_it = changes.iter().filter(|change| one.contains(&change.what));
    of_it
        .max_by_key(|change| (change.entry, !change.includes))
        .map(|change| change.includes)
}

/// Whether a view can take this out (R1199). A word stays, and so does what is merged with one. A single saying can only be taken out where the view includes that saying
/// itself. Else it goes with what it is about, or it is removed.
pub fn can_take_out(whole: &impl Whole, view: Id, id: Id) -> Result<bool, Refusal> {
    let Some(datum) = whole.find(id)? else {
        return Err(Refusal::NotHeld(id));
    };
    let one: BTreeSet<Id> = whole.merged(id)?.into_iter().collect();
    if one.iter().any(|one| one.is_vocabulary()) {
        return Ok(false);
    }
    if !Keys::of(&datum).is_saying() {
        return Ok(true);
    }
    let mut changes = vec![];
    for view in whole.merged(view)? {
        changes.extend(whole.changes_of(view)?);
    }
    Ok(newest(&changes, &one) == Some(true))
}

/// The view that a capture is recorded in (R1200): the one that it names, or else the only one that is there. `None` in a
/// store that has none.
pub fn view_of_capture(named: Option<Id>, there: &[Id]) -> Result<Option<Id>, Refusal> {
    match (named, there) {
        (Some(_), _) => Ok(named),
        (None, []) => Ok(None),
        (None, [only]) => Ok(Some(*only)),
        (None, _) => Err(Refusal::NoView),
    }
}
