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
    /// The entries of this view (K64): the recordings that name it, and what they recorded.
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
    /// It is a correction, a confirmation or a removal. One of all these is enough for it to be seen.
    Any {
        upheld: Vec<Id>,
        /// What it withdraws or removes. Recording that something no longer holds brings nothing into a view (K64).
        taken_back: Vec<Id>,
    },
}

impl Keys {
    pub fn of(datum: &Datum) -> Keys {
        Keys::among(&datum.links)
    }

    /// The same, by the connections alone.
    pub fn among(links: &[Link]) -> Keys {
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
        let upheld = named(&|role| [v::REPLACES, v::CONFIRMS].contains(&role));
        let mut taken_back = named(&|role| [v::WITHDRAWS, v::REMOVES].contains(&role));
        taken_back.retain(|key| !upheld.contains(key));
        match upheld.is_empty() && taken_back.is_empty() {
            true => Keys::None,
            false => Keys::Any { upheld, taken_back },
        }
    }

    /// The keys of a saying that is about these. In place of a longer way to them it leads to the same.
    pub fn to(things: &Bringing) -> Keys {
        let those = |taken: bool| {
            things
                .iter()
                .filter(move |(_, only)| **only == taken)
                .map(|(thing, _)| *thing)
        };
        Keys::Any {
            upheld: those(false).collect(),
            taken_back: those(true).collect(),
        }
    }

    /// Whether `among` regards this role.
    pub fn looks_at(role: Id) -> bool {
        [
            v::SUBJECT,
            v::FIELD,
            v::SET,
            v::MEMBER,
            v::TYPED,
            v::VIEW,
            v::OF,
            v::ALIAS,
            v::DUPLICATE,
            v::REPLACES,
            v::CONFIRMS,
            v::WITHDRAWS,
            v::REMOVES,
        ]
        .contains(&role)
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
            Keys::Each { all, members } => (all, members),
            Keys::Any { upheld, taken_back } => (upheld, taken_back),
        };
        some.iter().chain(others).copied()
    }

    /// Those, or only the ones by which something is brought in (K64).
    fn told(&self, also_taken_back: bool) -> Vec<Id> {
        match self {
            Keys::Any { upheld, .. } if !also_taken_back => upheld.clone(),
            _ => self.all().collect(),
        }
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

/// Things, each with whether it is only withdrawn or removed on the way to it. Such a one is brought in only for a question
/// that asks for history (R1202).
pub type Bringing = BTreeMap<Id, bool>;

/// What each of some entries brings into a view (K64) while it stands. An entry comes with its keys, or with those of what
/// it says in place of what it replaced, once for each way (`Said`). This never changes, because no datum does, so a store
/// keeps it. A word is told too, though it is in every view.
///
/// It gives what `led_to` gives for each. The entries of one capture can be about each other, in long chains too, so they
/// are gone through together.
pub fn brought_by(entries: &[(Id, Vec<Keys>)], keys_of: &mut KeysOf<'_>) -> Result<Vec<Bringing>, Refusal> {
    let mut found = vec![Bringing::new(); entries.len()];
    let (mut on_sayings, mut open) = (vec![], vec![]);
    for (at, (entry, says)) in entries.iter().enumerate() {
        let mut is_on_things = true;
        for key in says.iter().flat_map(Keys::all) {
            is_on_things = is_on_things && keys_of(key)? == Some(Keys::None);
        }
        // Nearly all are things, or are about things.
        if is_on_things {
            for keys in says {
                match keys {
                    Keys::None => drop(found[at].insert(*entry, false)),
                    keys => add(&mut found[at], keys.taking_back()),
                }
            }
        } else {
            on_sayings.push(at);
            open.extend(says.iter().flat_map(Keys::all));
        }
    }
    if on_sayings.is_empty() {
        return Ok(found);
    }
    let way = Way::of(open, keys_of)?;
    let order = way.resting_in_order(|_| Ok(true))?;
    let resting: HashSet<Id> = order.iter().copied().collect();
    let mut said_of: HashMap<Id, Vec<Id>> = HashMap::new();
    for id in &order {
        for key in way.keys[id].all() {
            said_of.entry(key).or_default().push(*id);
        }
    }
    let mut brought: HashMap<Id, Bringing> = HashMap::new();
    let through = |keys: &Keys, brought: &HashMap<Id, Bringing>, all: &mut Bringing| {
        for (key, is_taken_back) in keys.taking_back() {
            let things = brought.get(&key).into_iter().flatten();
            add(all, things.map(|(thing, only)| (*thing, *only || is_taken_back)));
        }
    };
    let mut waits = resting.clone();
    let mut open = VecDeque::from(order);
    while let Some(one) = open.pop_front() {
        waits.remove(&one);
        let mut all = Bringing::new();
        match &way.keys[&one] {
            Keys::None => drop(all.insert(one, false)),
            keys => through(keys, &brought, &mut all),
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
    for at in on_sayings {
        for keys in entries[at].1.iter().filter(|keys| keys.rest_on(&resting)) {
            through(keys, &brought, &mut found[at]);
        }
    }
    Ok(found)
}

/// Of two ways to a thing, one on which nothing is taken back is enough.
fn add(all: &mut Bringing, things: impl IntoIterator<Item = (Id, bool)>) {
    for (thing, only_for_history) in things {
        *all.entry(thing).or_insert(true) &= only_for_history;
    }
}

/// The entries that an entry replaces. It is in every view that they are in.
pub fn replaced_in(links: &[Link]) -> impl Iterator<Item = Id> + '_ {
    links.iter().filter(|link| link.role == v::REPLACES).map(|link| link.to)
}

/// What an entry says on the ways on which it replaced something (K64). Each of these stands for all ways that lead to the
/// same: they name something in the same key roles, and rest alike. So there are no more of them for longer chains.
type Ways = Vec<Vec<Link>>;

/// Tells whether a datum is about something in the end.
pub type Rests<'r> = dyn FnMut(Id) -> Result<bool, Refusal> + 'r;

/// What an entry says in each view that it is in: the one that it was recorded in, and those of each entry that it replaced,
/// also over others. When Ben takes the place of Tom in a fact of the mission, Ben is in the mission, wherever that was
/// recorded. It follows from the same of what it replaced, so a long chain is followed one step at a time.
#[derive(Clone, Debug)]
pub struct Said {
    whole: Ways,
    in_views: BTreeMap<Id, Ways>,
}

impl Said {
    /// `own` is the view in which it was recorded, and `before` is this of each that it replaces.
    pub fn of(
        id: Id,
        links: &[Link],
        own: Option<Id>,
        before: &[&Said],
        rests: &mut Rests<'_>,
    ) -> Result<Said, Refusal> {
        let links: Vec<Link> = links.iter().filter(|link| Keys::looks_at(link.role)).copied().collect();
        if replaced_in(&links).next().is_none() {
            let itself = Link {
                role: v::REPLACES,
                to: id,
            };
            let is_thing = !Keys::among(&links).is_saying();
            let whole = vec![links.into_iter().chain(is_thing.then_some(itself)).collect()];
            let in_views = own.map(|view| (view, Ways::clone(&whole))).into_iter().collect();
            return Ok(Said { whole, in_views });
        }
        let links: Vec<Link> = links.into_iter().filter(|link| link.role != v::REPLACES).collect();
        let whole = says_after(&links, before.iter().flat_map(|one| &one.whole).collect(), rests)?;
        let mut there: BTreeMap<Id, Vec<&Vec<Link>>> = BTreeMap::new();
        for (view, ways) in before.iter().flat_map(|one| &one.in_views) {
            if Some(*view) != own {
                there.entry(*view).or_default().extend(ways);
            }
        }
        let mut in_views: BTreeMap<Id, Ways> = BTreeMap::new();
        for (view, ways) in there {
            in_views.insert(view, says_after(&links, ways, rests)?);
        }
        in_views.extend(own.map(|view| (view, whole.clone())));
        Ok(Said { whole, in_views })
    }

    /// The keys of what it says in each view, for `brought_by`.
    pub fn keys(&self) -> impl Iterator<Item = (Id, Vec<Keys>)> + '_ {
        let keys = |ways: &Ways| ways.iter().map(|links| Keys::among(links)).collect();
        self.in_views.iter().map(move |(view, ways)| (*view, keys(ways)))
    }
}

/// How a way ends: for each role that every datum needs to be seen by, and for `member`, whether it names nothing in it, or
/// whether that rests, and whether it names an alias or a duplicate.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
struct Shape {
    roles: [u8; 7],
    leads: bool,
}

impl Shape {
    const ROLES: [Id; 7] = [v::SUBJECT, v::FIELD, v::SET, v::TYPED, v::VIEW, v::MEMBER, v::OF];
    const RESTS: u8 = 1;
    const RESTS_NOT: u8 = 2;

    fn of<'l>(links: impl Iterator<Item = &'l Link>, rests: &mut Rests<'_>) -> Result<Shape, Refusal> {
        let mut shape = Shape::default();
        for link in links {
            shape.leads |= [v::ALIAS, v::DUPLICATE].contains(&link.role);
            let Some(at) = Shape::ROLES.iter().position(|role| *role == link.role) else {
                continue;
            };
            let now = if rests(link.to)? {
                Shape::RESTS
            } else {
                Shape::RESTS_NOT
            };
            shape.roles[at] = match (shape.roles[at], link.role) {
                (0, _) => now,
                // One member is enough, and of the others each is needed.
                (before, v::MEMBER) => before.min(now),
                (before, _) => before.max(now),
            };
        }
        Ok(shape)
    }

    /// Of two that name nothing in the same role.
    fn and(mut self, other: Shape) -> Shape {
        for (one, other) in self.roles.iter_mut().zip(other.roles) {
            *one = (*one).max(other);
        }
        self.leads |= other.leads;
        self
    }

    /// Whether its keys are of the first kind (K62). A later correction adds roles and takes none away, so it stays so, and
    /// what it names in the roles of the other kind is no key again.
    fn is_each(self) -> bool {
        self.roles[..6].iter().any(|role| *role > 0) || (self.leads && self.roles[6] > 0)
    }
}

/// What a datum with these connections says after those: what each of them says, but in each role in which it names something
/// itself, that. Ways of one shape are put together role by role. What they are about in the end is the same as apart, also
/// after further corrections, because these change each role as a whole.
fn says_after(own: &[Link], before: Vec<&Vec<Link>>, rests: &mut Rests<'_>) -> Result<Ways, Refusal> {
    let is_kept = |link: &&Link| own.iter().all(|one| one.role != link.role);
    if let [only] = before.as_slice() {
        return Ok(vec![only.iter().filter(is_kept).chain(own).copied().collect()]);
    }
    let roles: BTreeSet<Id> = own.iter().map(|link| link.role).collect();
    let its_shape = Shape::of(own.iter(), rests)?;
    let mut found: HashMap<Shape, BTreeSet<(Id, Id)>> = HashMap::new();
    for way in before {
        let kept = || way.iter().filter(|link| !roles.contains(&link.role));
        let shape = its_shape.and(Shape::of(kept(), rests)?);
        let all = found.entry(shape).or_default();
        let is_key =
            |role: Id| !shape.is_each() || ![v::REPLACES, v::CONFIRMS, v::WITHDRAWS, v::REMOVES].contains(&role);
        all.extend(kept().filter(|link| is_key(link.role)).map(|link| (link.role, link.to)));
    }
    let whole = |all: BTreeSet<(Id, Id)>| {
        let kept = all.into_iter().map(|(role, to)| Link { role, to });
        kept.chain(own.iter().copied()).collect()
    };
    Ok(found.into_values().map(whole).collect())
}

/// Whether a datum is about something in the end (K63).
pub fn rests(id: Id, keys_of: &mut KeysOf<'_>) -> Result<bool, Refusal> {
    if keys_of(id)? == Some(Keys::None) {
        return Ok(true);
    }
    let way = Way::of(vec![id], keys_of)?;
    Ok(way.resting_in_order(|_| Ok(true))?.contains(&id))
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
            keys => open.extend(keys.told(also_taken_back)),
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
                if !brings_in(whole, entry, at.for_history, false)?.is_disjoint(&one) {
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
/// what it would bring in as an entry of the view, and also what it withdraws or removes. A clean-up of the view should keep
/// nothing in it, but somebody who includes a removal wants to see it.
fn gives(whole: &impl Whole, id: Id, for_history: bool) -> Result<BTreeSet<Id>, Refusal> {
    match whole.find(id)?.is_some_and(|datum| Keys::of(&datum).is_saying()) {
        true => brings_in(whole, id, for_history, true),
        false => Ok(BTreeSet::from([id])),
    }
}

/// The things that an entry brings into the view that it was recorded in (K64). What replaced it is an entry of that view
/// too, so it tells what each of them says, while that one stands. A question for history leaves out nothing.
fn brings_in(whole: &impl Whole, entry: Id, for_history: bool, also_taken_back: bool) -> Result<BTreeSet<Id>, Refusal> {
    let replaced = |id: Id| -> Result<Vec<Id>, Refusal> {
        Ok(whole
            .find(id)?
            .iter()
            .flat_map(|datum| datum.all(v::REPLACES))
            .collect())
    };
    let mut said: HashMap<Id, HashSet<Vec<Link>>> = HashMap::new();
    // What replaces something is recorded after it, and has the greater identity.
    for id in reached(entry, replaced)? {
        said.insert(id, says(whole, id, &said)?);
    }
    // Only what is said in place of the entry matters from here on.
    said.retain(|id, _| *id == entry);
    let entries = reached(entry, |id| whole.replaced_by(id))?;
    for id in entries.iter().filter(|id| **id != entry) {
        said.insert(*id, says(whole, *id, &said)?);
    }
    let mut things = BTreeSet::new();
    for id in entries {
        if for_history || whole.stands(id)? {
            for links in &said[&id] {
                things.extend(led_to_by(whole, links, for_history || also_taken_back)?);
            }
        }
    }
    Ok(things)
}

/// This one, and all that `next` leads to from it.
fn reached(from: Id, next: impl Fn(Id) -> Result<Vec<Id>, Refusal>) -> Result<BTreeSet<Id>, Refusal> {
    let (mut all, mut open) = (BTreeSet::new(), vec![from]);
    while let Some(one) = open.pop() {
        if all.insert(one) {
            open.extend(next(one)?);
        }
    }
    Ok(all)
}

/// What a datum says, once for each way on which it replaced something (K64): what that one `said`, but in each role in which
/// it names something itself, that. In the role `replaces` it is only the thing that the way began with.
fn says(whole: &impl Whole, id: Id, said: &HashMap<Id, HashSet<Vec<Link>>>) -> Result<HashSet<Vec<Link>>, Refusal> {
    let Some(datum) = whole.find(id)? else {
        return Ok(HashSet::new());
    };
    let own = datum.links.iter().filter(|link| link.role != v::REPLACES).copied();
    let mut own: Vec<Link> = own.collect();
    if datum.one(v::REPLACES).is_none() {
        let role = v::REPLACES;
        own.extend((!Keys::of(&datum).is_saying()).then_some(Link { role, to: id }));
        return Ok(HashSet::from([own]));
    }
    let before = datum.all(v::REPLACES).filter_map(|one| said.get(&one)).flatten();
    let in_place_of = |before: &Vec<Link>| {
        let is_kept = |link: &&Link| own.iter().all(|one| one.role != link.role);
        before.iter().filter(is_kept).chain(&own).copied().collect()
    };
    Ok(before.map(in_place_of).collect())
}

/// What is said by these links is about these things in the end (K63).
fn led_to_by(whole: &impl Whole, links: &[Link], also_taken_back: bool) -> Result<BTreeSet<Id>, Refusal> {
    let keys = Keys::among(links);
    let mut resting = HashSet::new();
    for key in keys.all() {
        if !about(whole, key)?.is_empty() {
            resting.insert(key);
        }
    }
    let mut things = BTreeSet::new();
    if keys.rest_on(&resting) {
        for key in keys.told(also_taken_back) {
            things.extend(led_to(whole, key, also_taken_back)?);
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
