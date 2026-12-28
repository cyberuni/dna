//! What is in a view and what is seen in it, as the new views have it (K61 to K73, D165). It is the definition in code,
//! written to be read and not to be fast.
//!
//! The answers use `within`, which finds the same fast. The tests hold the two against each other.

use super::Refusal;
use crate::datum::{vocabulary as v, Datum, Id, Link};
use std::collections::{btree_map::Entry, BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

/// What the definition has to know of a store, for the moment that a question asks about. All of it is so in the whole
/// store: no view and no author changes it. An implementation only finds and tells what holds. It decides nothing about views.
///
/// Two of these read the timeline of dates (K61): `stands` and `holds`. They read it at the date of the question, or at the
/// present when the question names none, as one about a point of a story does. Only `members` regards the scopes of the
/// question.
pub trait Whole {
    /// The datum, or `None` when it was not recorded by the moment.
    fn find(&self, id: Id) -> Result<Option<Datum>, Refusal>;
    /// Whether it was recorded by the moment, and is then neither corrected (K24) nor removed (K60).
    fn stands(&self, id: Id) -> Result<bool, Refusal>;
    /// Whether something recorded by the moment withdraws or replaces it, or what replaced it, and holds (K24).
    fn is_corrected(&self, id: Id) -> Result<bool, Refusal>;
    /// What was recorded by the moment and names it in the role `replaces`.
    fn replaced_by(&self, id: Id) -> Result<Vec<Id>, Refusal>;
    /// Each datum that is one with it by a merge that is not corrected, itself included.
    fn merged(&self, id: Id) -> Result<Vec<Id>, Refusal>;
    /// The entries of this view (K64): the recordings that name it, and what they recorded.
    fn recorded_in(&self, view: Id) -> Result<Vec<Id>, Refusal>;
    /// What was recorded by the moment and names this view in the role `view`.
    fn naming_view(&self, view: Id) -> Result<Vec<Id>, Refusal>;
    /// Whether something that these views, which are one, say holds, whatever its scope. Something of no scope that follows
    /// it ends it, as it ends an alias (R972). What an older DNA recorded can have no effect in one of them (R1273).
    fn holds(&self, id: Id, views: &BTreeSet<Id>) -> Result<bool, Refusal>;
    /// What a membership that holds puts on this list. It is of no scope, and is read by dates, or it is of a scope that the
    /// question asks about, and is read on the timeline of that one. What follows it in the same scope ends it (R972).
    fn members(&self, list: Id) -> Result<Vec<Id>, Refusal>;
    fn is_view(&self, id: Id) -> Result<bool, Refusal>;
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

    /// The same, by the connections alone. The record of an erasure is a thing, also when it removes what was erased, so
    /// that it is seen in the view of erasures (R1278).
    pub fn among(links: &[Link]) -> Keys {
        if links.iter().any(|link| link.role == v::ERASED) {
            return Keys::None;
        }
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
            v::ERASED,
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

/// What a datum says by its connections. What the record of an erasure names is only named (R1278).
fn told_by(links: &[Link]) -> impl Iterator<Item = Link> + '_ {
    let is_erasure = links.iter().any(|link| link.role == v::ERASED);
    let is_told = move |link: &&Link| !is_erasure || ![v::ERASED, v::REMOVES].contains(&link.role);
    links.iter().filter(is_told).copied()
}

/// The entries that an entry replaces. It is in every view that they are in.
pub fn replaced_in(links: &[Link]) -> impl Iterator<Item = Id> + '_ {
    links.iter().filter(|link| link.role == v::REPLACES).map(|link| link.to)
}

/// Under what a store finds an entry again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntriesOf {
    /// The view that its recording names.
    View(Id),
    /// Its author, when an older DNA recorded it. It is in each view that included this one at the moment (R1255).
    Author(Id),
}

/// What an entry says in each view that it is in: the one that it was recorded in, and those of each entry that it replaced,
/// also over others. When Ben takes the place of Tom in a fact of the mission, Ben is in the mission, wherever that was
/// recorded. It follows from the same of what it replaced, so a long chain is followed one step at a time.
#[derive(Clone, Debug)]
pub struct Said {
    whole: Ways,
    in_views: BTreeMap<EntriesOf, Ways>,
}

impl Said {
    /// `own` is the view in which it was recorded, or who recorded it with an older DNA, and `before` is this of each that it replaces.
    pub fn of(
        id: Id,
        links: &[Link],
        own: Option<EntriesOf>,
        before: &[&Said],
        rests: &mut Rests<'_>,
    ) -> Result<Said, Refusal> {
        let links: Vec<Link> = told_by(links).filter(|link| Keys::looks_at(link.role)).collect();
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
        let mut there: BTreeMap<EntriesOf, Vec<&Vec<Link>>> = BTreeMap::new();
        for (view, ways) in before.iter().flat_map(|one| &one.in_views) {
            if Some(*view) != own {
                there.entry(*view).or_default().extend(ways);
            }
        }
        let mut in_views: BTreeMap<EntriesOf, Ways> = BTreeMap::new();
        for (view, ways) in there {
            in_views.insert(view, says_after(&links, ways, rests)?);
        }
        in_views.extend(own.map(|view| (view, whole.clone())));
        Ok(Said { whole, in_views })
    }

    /// The keys of what it says in each view, for `brought_by`.
    pub fn keys(&self) -> impl Iterator<Item = (EntriesOf, Vec<Keys>)> + '_ {
        let keys = |ways: &Ways| ways.iter().map(|links| Keys::among(links)).collect();
        self.in_views.iter().map(move |(view, ways)| (*view, keys(ways)))
    }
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
    let first = as_it_is_now(whole, at.view)?;
    if first.contains(&thing) {
        return Ok(true);
    }
    let mut views: BTreeMap<Id, Linked> = BTreeMap::new();
    let mut inner_first = vec![];
    let mut open = vec![(first.clone(), false)];
    while let Some((view, is_done)) = open.pop() {
        let name = key(&view);
        if is_done {
            inner_first.push(name);
        } else if let Entry::Vacant(place) = views.entry(name) {
            let linked = place.insert(Linked::of(whole, at, &view, &one)?);
            let inner = linked.inner.iter().map(|inner| (inner.clone(), false));
            open.extend([(view, true)].into_iter().chain(inner));
        }
    }
    // Mostly nothing is taken out that could lead to something. Then every link that the walk came by is there.
    let links = || views.values().flat_map(|view| &view.links);
    let is_led_to = links().any(|(_, to)| to.is_none());
    let leads: HashSet<Id> = links().filter_map(|(_, to)| to.map(|to| to.0)).collect();
    let is_cut = |view: &Linked| view.out.iter().any(|out| leads.contains(out));
    if !is_led_to || !views.values().any(is_cut) {
        return Ok(is_led_to);
    }
    // Views can include each other. The links only get more, so this ends.
    let mut all: HashMap<Id, BTreeSet<Hold>> = HashMap::new();
    loop {
        let mut is_new = false;
        for view in &inner_first {
            let links = views[view].joined(*view, &all);
            is_new |= all.get(view).is_none_or(|before| before.len() < links.len());
            all.insert(*view, links);
        }
        if !is_new {
            break;
        }
    }
    Ok(all[&key(&first)].iter().any(|(_, to)| to.is_none()))
}

/// What leads on to other things (K67, K68), by one of those that it is one with.
type Leads = (Id, As);

/// The same datum can lead to something in one of these ways, and not in another.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum As {
    /// The view whose links these are, or what a view includes.
    Itself,
    /// A list or a view that is on a list leads no further.
    OnList,
}

pub(super) fn key(merged: &BTreeSet<Id>) -> Id {
    *merged.first().expect("a datum is one with itself")
}

/// The links of a view of its own, for one thing that is asked about: those between what leads on, and those to that thing.
#[derive(Default)]
struct Linked {
    links: BTreeSet<Hold>,
    out: BTreeSet<Id>,
    inner: Vec<BTreeSet<Id>>,
}

/// From what leads on, to what leads on, or to the thing that is asked about, which is `None`.
type Hold = (Leads, Option<Leads>);

impl Linked {
    fn of(whole: &impl Whole, at: Looked, views: &BTreeSet<Id>, thing: &BTreeSet<Id>) -> Result<Linked, Refusal> {
        let (mut linked, me) = (Linked::default(), (key(views), As::Itself));
        let said = said_by(whole, views)?;
        for (parts, _) in said.iter().filter(|(_, includes)| !includes) {
            linked.out.extend(parts);
        }
        // A view that takes the thing out has no links for it.
        if !linked.out.is_disjoint(thing) {
            return Ok(Linked::default());
        }
        for view in views {
            for entry in whole.recorded_in(*view)? {
                if !brings_in(whole, &BTreeSet::from([entry]), at.for_history, false)?.is_disjoint(thing) {
                    linked.links.insert((me, None));
                }
            }
        }
        // What is still there is in the view itself, and so is what it brings in. What is gone gives nothing, but to a
        // question for history. A view gives nothing beside itself and its links.
        let gives = |parts: &BTreeSet<Id>| -> Result<bool, Refusal> {
            if any(parts, |part| whole.is_view(part))? {
                let is_there = at.for_history || any(parts, |part| whole.stands(part))?;
                return Ok(is_there && !parts.is_disjoint(thing));
            }
            Ok(!parts.is_disjoint(thing) && any(parts, |part| whole.stands(part))?
                || !brings_in(whole, parts, at.for_history, true)?.is_disjoint(thing))
        };
        let on_it = |from: Leads, list: &BTreeSet<Id>| -> Result<Vec<Hold>, Refusal> {
            let mut links = vec![];
            for part in list {
                for member in whole.members(*part)? {
                    let member = as_it_is_now(whole, member)?;
                    if gives(&member)? {
                        let member = (key(&member), As::OnList);
                        links.extend([(from, Some(member)), (member, None)]);
                    }
                }
            }
            Ok(links)
        };
        // Also when the view is removed, as what was recorded in it.
        linked.links.extend(on_it(me, views)?);
        for (parts, _) in said.into_iter().filter(|(_, includes)| *includes) {
            let there = (key(&parts), As::Itself);
            linked.links.insert((me, Some(there)));
            if gives(&parts)? {
                linked.links.insert((there, None));
            }
            // A list or a view that is gone leads nowhere.
            if !any(&parts, |part| whole.stands(part))? {
                continue;
            }
            // What is on a view as a list is among its own links.
            if any(&parts, |part| whole.is_view(part))? {
                linked.inner.push(parts);
            } else {
                linked.links.extend(on_it(there, &parts)?);
            }
        }
        Ok(linked)
    }

    /// Its own links and those of the views that it includes, without those from or to what it takes out, and of these the
    /// ones that still hang on it.
    fn joined(&self, me: Id, all: &HashMap<Id, BTreeSet<Hold>>) -> BTreeSet<Hold> {
        let inner = self.inner.iter().filter_map(|view| all.get(&key(view))).flatten();
        let mut links: BTreeSet<Hold> = self.links.iter().chain(inner).copied().collect();
        let is_out = |leads: &Leads| self.out.contains(&leads.0);
        links.retain(|(from, to)| !is_out(from) && !to.as_ref().is_some_and(is_out));
        let mut leads_to: HashMap<Leads, Vec<Option<Leads>>> = HashMap::new();
        for (from, to) in links {
            leads_to.entry(from).or_default().push(to);
        }
        let (mut open, mut hanging) = (vec![(me, As::Itself)], BTreeSet::new());
        while let Some(from) = open.pop() {
            for to in leads_to.remove(&from).into_iter().flatten() {
                hanging.insert((from, to));
                open.extend(to);
            }
        }
        hanging
    }
}

pub(super) fn any(parts: &BTreeSet<Id>, is_so: impl Fn(Id) -> Result<bool, Refusal>) -> Result<bool, Refusal> {
    for part in parts {
        if is_so(*part)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// All that is one with a datum that a view speaks of (K69): what it is merged with, what replaced it and what it replaced,
/// and so on. A replacement that was withdrawn makes nothing one.
pub(super) fn as_it_is_now(whole: &impl Whole, id: Id) -> Result<BTreeSet<Id>, Refusal> {
    let is_in_force = |by: Id| {
        any(&reached(by, |id| whole.replaced_by(id))?, |id| {
            Ok(!whole.is_corrected(id)?)
        })
    };
    reached(id, |id| {
        let mut one = whole.merged(id)?;
        for by in whole.replaced_by(id)? {
            one.extend(is_in_force(by)?.then_some(by));
        }
        let before = replaced(whole, id)?;
        if !before.is_empty() && is_in_force(id)? {
            one.extend(before);
        }
        Ok(one)
    })
}

/// Each datum of which these views, which are one, say something, with all that it is one with, and whether they include it
/// or take it out (K72). To take out a view itself or a word says nothing (K70).
fn said_by(whole: &impl Whole, views: &BTreeSet<Id>) -> Result<Vec<(BTreeSet<Id>, bool)>, Refusal> {
    let mut naming = BTreeSet::new();
    for view in views {
        naming.extend(whole.naming_view(*view)?);
    }
    let mut changes = vec![];
    // A correction can leave out the view that it is about.
    for entry in reached_from(&naming, |id| whole.replaced_by(id))? {
        if whole.holds(entry, views)? {
            for (place, what, includes) in changes_by(whole, entry, views)? {
                changes.push(((place, entry, !includes), Change { what, includes }));
            }
        }
    }
    let (mut said, mut met) = (vec![], HashSet::<Id>::new());
    for (_, change) in &changes {
        if met.contains(&change.what) {
            continue;
        }
        let parts = as_it_is_now(whole, change.what)?;
        met.extend(&parts);
        let stays = !parts.is_disjoint(views) || parts.iter().any(|part| part.is_vocabulary());
        let of_it = changes
            .iter()
            .filter(|(_, one)| parts.contains(&one.what) && (one.includes || !stays));
        if let Some((_, last)) = of_it.max_by_key(|(place, _)| *place) {
            said.push((parts, last.includes));
        }
    }
    Ok(said)
}

/// Something that a view includes or takes out.
struct Change {
    what: Id,
    includes: bool,
}

/// What is said on one way back: its place, and what it names as the view, to include, and to take out.
type Word = (Id, [Vec<Id>; 3]);

/// What an entry says that these views, which are one, include or take out, each with its place (K72). As in K64, a
/// correction says what each that it replaced said, but where it names something itself, that. What it says for one that says
/// these views too has the place that this has there. All else has the place where it was recorded. To include and to take
/// out are two answers to one question, so one replaces the other.
pub(super) fn changes_by(
    whole: &impl Whole,
    entry: Id,
    views: &BTreeSet<Id>,
) -> Result<BTreeSet<(Id, Id, bool)>, Refusal> {
    let is_here = |(_, [of, ..]): &Word| of.iter().any(|view| views.contains(view));
    let roles = [v::VIEW, v::INCLUDES, v::EXCLUDES];
    let mut said: HashMap<Id, BTreeSet<Word>> = HashMap::new();
    // What replaces something is recorded after it, and has the greater identity.
    for id in reached(entry, |id| replaced(whole, id))? {
        let Some(datum) = whole.find(id)? else { continue };
        let own = roles.map(|role| datum.all(role).collect::<Vec<_>>());
        let before: Vec<_> = datum
            .all(v::REPLACES)
            .filter_map(|one| said.get(&one))
            .flatten()
            .collect();
        let all = match before.is_empty() {
            true => BTreeSet::from([(id, own)]),
            false => {
                let [of, includes, out] = &own;
                let (names_view, answers) = (!of.is_empty(), !includes.is_empty() || !out.is_empty());
                let new = |way: &Word| {
                    let (place, before) = (if is_here(way) { way.0 } else { id }, &way.1);
                    let from = |is_own: bool| if is_own { &own } else { before };
                    (
                        place,
                        [
                            from(names_view)[0].clone(),
                            from(answers)[1].clone(),
                            from(answers)[2].clone(),
                        ],
                    )
                };
                before.into_iter().map(new).collect()
            }
        };
        said.insert(id, all);
    }
    let mut changes = BTreeSet::new();
    for (place, [_, includes, out]) in said.remove(&entry).into_iter().flatten().filter(is_here) {
        changes.extend(includes.into_iter().map(|what| (place, what, true)));
        changes.extend(out.into_iter().map(|what| (place, what, false)));
    }
    Ok(changes)
}

fn replaced(whole: &impl Whole, id: Id) -> Result<Vec<Id>, Refusal> {
    let datum = whole.find(id)?;
    Ok(datum.iter().flat_map(|datum| datum.all(v::REPLACES)).collect())
}

/// Whether somebody who looks at the view is shown this datum (K66). Whether it still holds is another question.
pub fn is_seen(whole: &impl Whole, at: Looked, id: Id) -> Result<bool, Refusal> {
    is_seen_by(whole, id, |thing| is_in(whole, at, thing))
}

/// The same, for a view that has the things of which `is_in` is true.
pub(super) fn is_seen_by(
    whole: &impl Whole,
    id: Id,
    is_in: impl FnMut(Id) -> Result<bool, Refusal>,
) -> Result<bool, Refusal> {
    Ok(Way::from(whole, id)?.resting(is_in)?.contains(&id))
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

/// The things that an entry brings into the view that it was recorded in (K64), or all those that are one with something that
/// a view includes (K68). What replaced an entry is an entry of that view too, so it tells what each of them says, while that
/// one stands. A question for history leaves out nothing.
pub fn brings_in(
    whole: &impl Whole,
    these: &BTreeSet<Id>,
    for_history: bool,
    also_taken_back: bool,
) -> Result<BTreeSet<Id>, Refusal> {
    let mut said: HashMap<Id, Ways> = HashMap::new();
    // What replaces something is recorded after it, and has the greater identity.
    for id in reached_from(these, |id| replaced(whole, id))? {
        said.insert(id, says(whole, id, &said)?);
    }
    // Only what is said in place of these matters from here on.
    said.retain(|id, _| these.contains(id));
    let entries = reached_from(these, |id| whole.replaced_by(id))?;
    for id in entries.difference(these) {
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

fn reached(from: Id, next: impl Fn(Id) -> Result<Vec<Id>, Refusal>) -> Result<BTreeSet<Id>, Refusal> {
    reached_from(&BTreeSet::from([from]), next)
}

/// These, and all that `next` leads to from them.
pub(super) fn reached_from(
    from: &BTreeSet<Id>,
    next: impl Fn(Id) -> Result<Vec<Id>, Refusal>,
) -> Result<BTreeSet<Id>, Refusal> {
    let (mut all, mut open) = (BTreeSet::new(), Vec::from_iter(from.iter().copied()));
    while let Some(one) = open.pop() {
        if all.insert(one) {
            open.extend(next(one)?);
        }
    }
    Ok(all)
}

/// What an entry says on the ways on which it replaced something (K64). Each of these stands for all ways that lead to the
/// same: they name something in the same key roles, and rest alike. So there are no more of them for longer chains.
type Ways = Vec<Vec<Link>>;

/// Tells whether a datum is about something in the end.
pub type Rests<'r> = dyn FnMut(Id) -> Result<bool, Refusal> + 'r;

/// What a datum says, once for each way on which it replaced something (K64): what that one `said`, but in each role in which
/// it names something itself, that. In the role `replaces` it is only the thing that the way began with.
fn says(whole: &impl Whole, id: Id, said: &HashMap<Id, Ways>) -> Result<Ways, Refusal> {
    let Some(datum) = whole.find(id)? else {
        return Ok(vec![]);
    };
    let mut own: Vec<Link> = told_by(&datum.links).filter(|link| link.role != v::REPLACES).collect();
    if datum.one(v::REPLACES).is_none() {
        let role = v::REPLACES;
        own.extend((!Keys::of(&datum).is_saying()).then_some(Link { role, to: id }));
        return Ok(vec![own]);
    }
    let before = datum.all(v::REPLACES).filter_map(|one| said.get(&one)).flatten();
    says_after(&own, before.collect(), &mut |id| Ok(!about(whole, id)?.is_empty()))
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

/// Whether a view can take this out (R1199). A word stays, and so does the view itself, and what is one with one of them. A
/// single saying can only be taken out where the view includes that saying itself. Else it goes with what it is about, or it
/// is removed. What replaced a thing stands for that thing.
pub fn can_take_out(whole: &impl Whole, view: Id, id: Id) -> Result<bool, Refusal> {
    if whole.find(id)?.is_none() {
        return Err(Refusal::NotHeld(id));
    }
    let one = as_it_is_now(whole, id)?;
    if one.contains(&view) || one.iter().any(|one| one.is_vocabulary()) {
        return Ok(false);
    }
    let is_thing = |id: Id| Ok(whole.find(id)?.is_some_and(|datum| !Keys::of(&datum).is_saying()));
    if any(&one, is_thing)? {
        return Ok(true);
    }
    let said = said_by(whole, &as_it_is_now(whole, view)?)?;
    Ok(said.iter().any(|(parts, includes)| *includes && parts.contains(&id)))
}

/// What decides in which view a capture is recorded.
#[derive(Clone, Copy, Debug, Default)]
pub struct Recorded<'c> {
    /// It is the record of a copy.
    pub is_copy: bool,
    /// The view that the request itself names, also a removed one. Not the one that a new view becomes a part of.
    pub named: Option<Id>,
    /// The views that it sets up, in their order.
    pub sets_up: &'c [Id],
    /// The view that a request to change a view is about.
    pub changes: Option<Id>,
    /// It is the record of an erasure.
    pub erases: bool,
    /// The view that is fixed for the way into DNA.
    pub fixed: Option<Id>,
    /// The store has a view that is not removed.
    pub has_view: bool,
}

/// The view that a capture is recorded in, or `None` when it is recorded in none (R1200, R1213, R1214). The first line that fits
/// decides. The withdrawal of the record of a copy goes where that record is, so whoever makes it does not ask here.
pub fn view_of_capture(capture: Recorded) -> Result<Option<Id>, Refusal> {
    if capture.is_copy {
        return Ok(None);
    }
    if capture.erases {
        return Ok(Some(v::ERASURES));
    }
    let first = capture.sets_up.first().copied();
    if let Some(view) = capture.named.or(first).or(capture.changes) {
        return Ok(Some(view));
    }
    match capture.fixed {
        None if capture.has_view => Err(Refusal::NoView),
        fixed => Ok(fixed),
    }
}
