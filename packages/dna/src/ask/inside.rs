//! What is in a view and what is seen in it, as the new views have it (K61 to K66, D165). It is the definition in code,
//! written to be read and not to be fast.
//!
//! DNA does not use it yet: no answer, request or command changes by it. What a view includes today is in `schema`.

use super::Refusal;
use crate::datum::{vocabulary as v, Datum, Id, Link};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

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
        Keys::of_links(&datum.links)
    }

    /// The same, by the connections alone.
    pub fn of_links(links: &[Link]) -> Keys {
        let leads = links.iter().any(|link| [v::ALIAS, v::DUPLICATE].contains(&link.role));
        let named = |is_key: &dyn Fn(Id) -> bool| -> Vec<Id> {
            let keys: BTreeSet<Id> = links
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

    /// Each key, with whether the datum only takes it back.
    fn taking_back(&self) -> impl Iterator<Item = (Id, bool)> + '_ {
        let taken_back: &[Id] = match self {
            Keys::Any { taken_back, .. } => taken_back,
            _ => &[],
        };
        self.all().map(|key| (key, taken_back.contains(&key)))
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

/// Some datums, and all that their keys lead to.
struct Way {
    keys: BTreeMap<Id, Keys>,
}

impl Way {
    /// Remarks on remarks can be a long chain, so nothing here calls itself.
    fn from(whole: &impl Whole, id: Id) -> Result<Way, Refusal> {
        Way::of(vec![id], &mut |id| Ok(whole.find(id)?.map(|datum| Keys::of(&datum))))
    }

    fn of(mut open: Vec<Id>, keys_of: &mut KeysOf<'_>) -> Result<Way, Refusal> {
        let mut keys = BTreeMap::new();
        while let Some(one) = open.pop() {
            if keys.contains_key(&one) {
                continue;
            }
            // What the store did not hold by the moment is about nothing, and is not seen.
            if let Some(of) = keys_of(one)? {
                open.extend(of.all());
                keys.insert(one, of);
            }
        }
        Ok(Way { keys })
    }

    /// The things of which `fits` is true, and the sayings that rest on them. A saying in a circle rests on nothing.
    fn resting(&self, fits: impl FnMut(Id) -> Result<bool, Refusal>) -> Result<HashSet<Id>, Refusal> {
        Ok(self.resting_in_order(fits)?.into_iter().collect())
    }

    /// The same, each after something that it rests on, and after all of it when it has to rest on all.
    fn resting_in_order(&self, mut fits: impl FnMut(Id) -> Result<bool, Refusal>) -> Result<Vec<Id>, Refusal> {
        let mut order = vec![];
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
            order.push(one);
            for saying in said_of.get(&one).into_iter().flatten() {
                if let Some(lacks) = lacks.get_mut(saying) {
                    *lacks = lacks.saturating_sub(1);
                    if *lacks == 0 {
                        open.push(*saying);
                    }
                }
            }
        }
        Ok(order)
    }
}

/// Finds what a datum names in key roles. `None` for a datum that is not there.
pub type KeysOf<'k> = dyn FnMut(Id) -> Result<Option<Keys>, Refusal> + 'k;

/// A thing that an entry can bring into a view, as long as the entry stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Brings {
    pub thing: Id,
    /// The entry only withdraws or removes on the way to it, so it brings the thing in only for a question that asks for
    /// history (R1202).
    pub only_for_history: bool,
}

/// Things, each with whether it is there only for history.
type Bringing = BTreeMap<Id, bool>;

/// What each of some entries can bring into the views that it is in (K64), whatever holds now. It never changes, because
/// no datum does, so a store keeps it. A word is in every view, so it is not among them.
///
/// It gives what `led_to` gives for each. The entries of one capture can be about each other, in long chains too, so they
/// are gone through together.
pub fn brought_by(entries: &[Id], keys_of: &mut KeysOf<'_>) -> Result<Vec<(Id, Vec<Brings>)>, Refusal> {
    let mut found = Vec::with_capacity(entries.len());
    let mut on_sayings = vec![];
    'entries: for entry in entries {
        let Some(keys) = keys_of(*entry)? else { continue };
        for key in keys.all() {
            if keys_of(key)? != Some(Keys::None) {
                on_sayings.push(*entry);
                continue 'entries;
            }
        }
        // Nearly all are things, or are about things.
        found.push((
            *entry,
            match keys {
                Keys::None => in_views([(*entry, false)]),
                keys => in_views(keys.taking_back()),
            },
        ));
    }
    if on_sayings.is_empty() {
        return Ok(found);
    }
    let way = Way::of(on_sayings.clone(), keys_of)?;
    let order = way.resting_in_order(|_| Ok(true))?;
    let mut said_of: HashMap<Id, Vec<Id>> = HashMap::new();
    for id in &order {
        for key in way.keys[id].all() {
            said_of.entry(key).or_default().push(*id);
        }
    }
    let mut brought: HashMap<Id, Bringing> = HashMap::new();
    let mut waits: HashSet<Id> = order.iter().copied().collect();
    let mut open = VecDeque::from(order);
    while let Some(one) = open.pop_front() {
        waits.remove(&one);
        let mut all = Bringing::new();
        match &way.keys[&one] {
            Keys::None => drop(all.insert(one, false)),
            keys => {
                for (key, is_taken_back) in keys.taking_back() {
                    for (thing, only) in brought.get(&key).into_iter().flatten() {
                        *all.entry(*thing).or_insert(true) &= *only || is_taken_back;
                    }
                }
            }
        }
        // Two confirmations can name each other, so one is looked at again when what it is about grew.
        if brought.get(&one) != Some(&all) {
            brought.insert(one, all);
            for saying in said_of.get(&one).into_iter().flatten() {
                if waits.insert(*saying) {
                    open.push_back(*saying);
                }
            }
        }
    }
    for entry in on_sayings {
        let all = brought.get(&entry).into_iter().flatten();
        found.push((entry, in_views(all.map(|(thing, only)| (*thing, *only)))));
    }
    Ok(found)
}

/// The entries whose place an entry takes. It is in every view that they are in.
pub fn taking_the_place_of(links: &[Link]) -> impl Iterator<Item = Id> + '_ {
    links.iter().filter(|link| link.role == v::REPLACES).map(|link| link.to)
}

/// The views that an entry can bring something into: the one in which it was recorded, and those of each entry whose place
/// it takes. When Ben takes the place of Tom in a fact of the mission, Ben is in the mission, wherever that was recorded. This never
/// changes either, so a long chain of replacements is followed one step at a time.
pub fn views_of(
    own: Option<Id>,
    replaced: &[Id],
    mut views_of_it: impl FnMut(Id) -> Result<Vec<Id>, Refusal>,
) -> Result<Vec<Id>, Refusal> {
    let mut views: Vec<Id> = own.into_iter().collect();
    for one in replaced {
        for view in views_of_it(*one)? {
            if !views.contains(&view) {
                views.push(view);
            }
        }
    }
    Ok(views)
}

fn in_views(things: impl IntoIterator<Item = (Id, bool)>) -> Vec<Brings> {
    let minted = things.into_iter().filter(|(thing, _)| !thing.is_vocabulary());
    let brings = minted.map(|(thing, only_for_history)| Brings {
        thing,
        only_for_history,
    });
    brings.collect()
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
