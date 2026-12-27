//! What is in a view and what is seen in it, as the new views have it (K61 to K66, D165). It is the definition in code,
//! written to be read and not to be fast.
//!
//! DNA does not use it yet: no answer, request or command changes by it. What a view includes today is in `schema`.

use super::Refusal;
use crate::datum::{vocabulary as v, Datum, Id, Link};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

/// What the definition has to know of a store, for the moment that a question asks about. All of it is so in the whole
/// store: no view and no author changes it. An implementation only finds and tells what holds. It decides nothing about views.
///
/// Two of these read the timeline of dates (K61): `stands` and `changes_of`. They read it at the date of the question, or at
/// its end when the question is about a point of a story. Only `members` regards the scopes of the question.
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
    /// What this view says that it includes or takes out, as far as that holds, whatever its scope. Something of no scope
    /// that follows it ends it, as it ends an alias (R972).
    fn changes_of(&self, view: Id) -> Result<Vec<Change>, Refusal>;
    /// The same of one datum, for each view that it names, whether it holds or not.
    fn changes_by(&self, entry: Id) -> Result<Vec<Change>, Refusal>;
    /// What a membership that holds puts on this list. It is of no scope, and is read by dates, or it is of a scope that the
    /// question asks about, and is read on the timeline of that one. What follows it in the same scope ends it (R972).
    fn members(&self, list: Id) -> Result<Vec<Id>, Refusal>;
    fn is_view(&self, id: Id) -> Result<bool, Refusal>;
}

/// One entry in which a view includes something or takes it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub entry: Id,
    pub view: Id,
    pub what: Id,
    pub includes: bool,
}

/// What a datum names in key roles (K62).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Keys {
    /// Nothing. It is a thing.
    None,
    /// It is a saying about these.
    Each {
        /// Each of these is needed for it to be seen.
        all: Vec<Id>,
        /// The members that it puts on a list. One of them is enough.
        members: Vec<Id>,
    },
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
        let all = named(&|role| match role {
            v::SUBJECT | v::FIELD | v::SET | v::TYPED | v::VIEW => true,
            // A reading names a thing in the same role, and is about nothing.
            v::OF => leads,
            _ => false,
        });
        let members = named(&|role| role == v::MEMBER);
        if !all.is_empty() || !members.is_empty() {
            return Keys::Each { all, members };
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

    /// Whether a replacement says itself what it is about. Any other one says it of what was said before.
    fn is_own(&self) -> bool {
        matches!(self, Keys::Each { .. })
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
            Keys::Each { all, members } => (all, members),
            Keys::Any { upheld, taken_back } => (upheld, taken_back),
        };
        some.iter().chain(others).copied()
    }

    /// Whether a saying rests on enough of its keys.
    fn rest_on(&self, resting: &HashSet<Id>) -> bool {
        let rests = |key: &Id| resting.contains(key);
        match self {
            Keys::None => false,
            Keys::Each { all, members } => all.iter().all(rests) && (members.is_empty() || members.iter().any(rests)),
            Keys::Any { upheld, taken_back } => upheld.iter().chain(taken_back).any(rests),
        }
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
        for (id, keys) in &self.keys {
            if *keys == Keys::None && fits(*id)? {
                open.push(*id);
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
                if !resting.contains(saying) && self.keys[saying].rest_on(&resting) {
                    open.push(*saying);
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

/// What a replacement brings into a view in which it is only by what it took the place of (K64). `brings` is what it is about.
/// When it does not say that itself, it brings in what was brought there before, and not what else it names. `before` tells
/// that of a thing: whether a replaced entry brings it into this view, and whether it does so only for history.
pub fn brought_over(
    keys: &Keys,
    brings: &[Brings],
    mut before: impl FnMut(Id) -> Result<Option<bool>, Refusal>,
) -> Result<Vec<Brings>, Refusal> {
    if keys.is_own() {
        return Ok(brings.to_vec());
    }
    let mut over = vec![];
    for one in brings {
        if let Some(only_for_history) = before(one.thing)? {
            over.push(Brings {
                only_for_history,
                ..*one
            });
        }
    }
    Ok(over)
}

fn in_views(things: impl IntoIterator<Item = (Id, bool)>) -> Vec<Brings> {
    // An entry can name one thing as a list and as a member of it.
    let mut all = Bringing::new();
    for (thing, only_for_history) in things.into_iter().filter(|(thing, _)| !thing.is_vocabulary()) {
        *all.entry(thing).or_insert(true) &= only_for_history;
    }
    let brings = all.into_iter().map(|(thing, only_for_history)| Brings {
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
    let gives = |id: Id| -> Result<bool, Refusal> { Ok(!gives(whole, id, at.for_history)?.is_disjoint(&one)) };
    let (mut open, mut seen) = (vec![at.view], HashSet::new());
    while let Some(view) = open.pop() {
        if !seen.insert(view) {
            continue;
        }
        // Views that were merged are one, so each says something for all of them.
        let views = whole.merged(view)?;
        seen.extend(&views);
        // It is in itself, and cannot take itself out.
        if views.contains(&thing) {
            return Ok(true);
        }
        let mut changes = vec![];
        for view in &views {
            changes.extend(whole.changes_of(*view)?);
        }
        match newest(whole, &changes, &one)? {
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
            if newest(whole, &changes, &merged)? != Some(true) {
                continue;
            }
            let mut is_there = false;
            for part in &merged {
                if gives(*part)? {
                    return Ok(true);
                }
                is_there |= whole.stands(*part)?;
            }
            // A list or a view that is gone has nothing to give.
            for part in merged.iter().filter(|_| is_there) {
                for member in whole.members(*part)? {
                    if gives(member)? {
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

/// The members of a membership that somebody who looks at the view is shown (K66). The others are not told.
pub fn members_seen(whole: &impl Whole, at: Looked, membership: Id) -> Result<Vec<Id>, Refusal> {
    let mut seen = vec![];
    for member in whole.find(membership)?.iter().flat_map(|datum| datum.all(v::MEMBER)) {
        if is_seen(whole, at, member)? {
            seen.push(member);
        }
    }
    Ok(seen)
}

/// What a view has from something that it includes, or that is on a list that it includes (K65): that itself, or for a saying
/// what it would bring in as an entry of the view.
fn gives(whole: &impl Whole, id: Id, for_history: bool) -> Result<BTreeSet<Id>, Refusal> {
    match whole.find(id)?.is_some_and(|datum| Keys::of(&datum).is_saying()) {
        true => brings_in(whole, id, for_history),
        false => Ok(BTreeSet::from([id])),
    }
}

/// The things that an entry brings into the view that it was recorded in (K64): those that it is about while it stands, or
/// those that a datum which took its place is about while that one does. A question for history leaves out nothing.
fn brings_in(whole: &impl Whole, entry: Id, for_history: bool) -> Result<BTreeSet<Id>, Refusal> {
    // A replacement with keys of the first kind says itself what it is about. Any other one says it of what was said before.
    let mut open = vec![(entry, entry)];
    let (mut seen, mut things) = (HashSet::from([(entry, entry)]), BTreeSet::new());
    while let Some((one, said)) = open.pop() {
        if for_history || whole.stands(one)? {
            things.extend(led_to(whole, said, for_history)?);
        }
        for by in whole.replaced_by(one)? {
            let is_own = whole.find(by)?.is_some_and(|datum| Keys::of(&datum).is_own());
            let next = (by, if is_own { by } else { said });
            if seen.insert(next) {
                open.push(next);
            }
        }
    }
    Ok(things)
}

/// What a view said last of a thing or of one that is merged with it: that it includes it, or that it takes it out. Of two
/// with one place the one recorded last counts, and one entry that says both takes it out.
fn newest(whole: &impl Whole, changes: &[Change], one: &BTreeSet<Id>) -> Result<Option<bool>, Refusal> {
    let mut last = None;
    for change in changes.iter().filter(|change| one.contains(&change.what)) {
        let place = (place(whole, change, one)?, change.entry, !change.includes);
        last = last.max(Some((place, change.includes)));
    }
    Ok(last.map(|(_, includes)| includes))
}

/// Where something that a view said of a thing has its place (K65): where it was recorded, or, for a correction of what the
/// view said of that thing before, the place of that. Of several that it corrects, the last place counts.
fn place(whole: &impl Whole, change: &Change, one: &BTreeSet<Id>) -> Result<Id, Refusal> {
    let views = whole.merged(change.view)?;
    let (mut open, mut seen, mut last) = (vec![change.entry], HashSet::new(), None);
    while let Some(entry) = open.pop() {
        if !seen.insert(entry) {
            continue;
        }
        let mut is_first = true;
        for before in whole.find(entry)?.iter().flat_map(|datum| datum.all(v::REPLACES)) {
            let said = whole.changes_by(before)?;
            if said
                .iter()
                .any(|said| views.contains(&said.view) && one.contains(&said.what))
            {
                is_first = false;
                open.push(before);
            }
        }
        if is_first {
            last = last.max(Some(entry));
        }
    }
    Ok(last.unwrap_or(change.entry))
}

/// Whether a view can take this out (R1199). A word stays, and so does the view itself, and what is merged with one of
/// them. A single saying can only be taken out where the view includes that saying itself. Else it goes with what it is
/// about, or it is removed.
pub fn can_take_out(whole: &impl Whole, view: Id, id: Id) -> Result<bool, Refusal> {
    let Some(datum) = whole.find(id)? else {
        return Err(Refusal::NotHeld(id));
    };
    let one: BTreeSet<Id> = whole.merged(id)?.into_iter().collect();
    if one.contains(&view) || one.iter().any(|one| one.is_vocabulary()) {
        return Ok(false);
    }
    if !Keys::of(&datum).is_saying() {
        return Ok(true);
    }
    let mut changes = vec![];
    for view in whole.merged(view)? {
        changes.extend(whole.changes_of(view)?);
    }
    Ok(newest(whole, &changes, &one)? == Some(true))
}

/// The view that a capture is recorded in (R1200): the one that it names, also a removed one, or else the only one that is
/// there. `None` in a store that has none. `there` has the views that are not removed.
pub fn view_of_capture(named: Option<Id>, there: &[Id]) -> Result<Option<Id>, Refusal> {
    match (named, there) {
        (Some(_), _) => Ok(named),
        (None, []) => Ok(None),
        (None, [only]) => Ok(Some(*only)),
        (None, _) => Err(Refusal::NoView),
    }
}
