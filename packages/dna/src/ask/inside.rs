//! What is in a view and what is seen in it, as the new views have it (K61 to K66, D165). It is the definition in code,
//! written to be read and not to be fast.
//!
//! DNA does not use it yet: no answer, request or command changes by it. What a view includes today is in `schema`.

use super::Refusal;
use crate::datum::{vocabulary as v, Datum, Id, Link};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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

    fn among(links: &[Link]) -> Keys {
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

    pub fn is_saying(&self) -> bool {
        *self != Keys::None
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
            for saying in said_of.get(&one).into_iter().flatten() {
                if !resting.contains(saying) && self.keys[saying].rest_on(&resting) {
                    open.push(*saying);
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
    let inner = Inner::from(whole, at.view)?;
    for (nth, there) in inner.0.iter().enumerate() {
        // It is in itself, and cannot take itself out.
        let mut is_there = there.views.contains(&thing);
        if !is_there && there.says(whole, &one)? != Some(false) {
            for view in &there.views {
                for entry in whole.recorded_in(*view)? {
                    is_there = is_there || !brings_in(whole, entry, at.for_history, false)?.is_disjoint(&one);
                }
            }
            for part in there.includes.iter().flat_map(|what| &what.parts) {
                is_there = is_there || gives(*part)?;
            }
            // Each list is a way of its own, because a view on the way may take it out.
            for what in there.includes.iter().filter(|what| what.stands) {
                for part in &what.parts {
                    for member in whole.members(*part)? {
                        if gives(member)? && inner.leads_to(whole, nth, &[&one, &what.parts])? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        if is_there && inner.leads_to(whole, nth, &[&one])? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// A view that a question looks into, together with those that it is merged with. They are one, so each says something for
/// all of them.
struct There {
    views: BTreeSet<Id>,
    changes: Vec<Change>,
    includes: Vec<Included>,
    /// The places of the views that it includes.
    next: Vec<usize>,
}

/// What a view includes, with all that is merged with it.
struct Included {
    parts: BTreeSet<Id>,
    /// A list or a view that is gone has nothing to give.
    stands: bool,
}

impl There {
    fn from(whole: &impl Whole, views: BTreeSet<Id>) -> Result<There, Refusal> {
        let (mut changes, mut includes) = (vec![], vec![]);
        for view in &views {
            changes.extend(whole.changes_of(*view)?);
        }
        let mut met: BTreeSet<Id> = BTreeSet::new();
        for change in &changes {
            if met.contains(&change.what) {
                continue;
            }
            let parts: BTreeSet<Id> = whole.merged(change.what)?.into_iter().collect();
            met.extend(&parts);
            if newest(whole, &changes, &parts)? == Some(true) {
                let mut stands = false;
                for part in &parts {
                    stands = stands || whole.stands(*part)?;
                }
                includes.push(Included { parts, stands });
            }
        }
        let next = vec![];
        Ok(There {
            views,
            changes,
            includes,
            next,
        })
    }

    fn says(&self, whole: &impl Whole, one: &BTreeSet<Id>) -> Result<Option<bool>, Refusal> {
        newest(whole, &self.changes, one)
    }
}

/// A view, which is the first, and each one that it includes, directly or through others. Each is there once, so a circle
/// ends.
struct Inner(Vec<There>);

impl Inner {
    fn from(whole: &impl Whole, view: Id) -> Result<Inner, Refusal> {
        let first = There::from(whole, whole.merged(view)?.into_iter().collect())?;
        let mut places: HashMap<Id, usize> = first.views.iter().map(|view| (*view, 0)).collect();
        let (mut all, mut nth) = (vec![first], 0);
        while nth < all.len() {
            let parts = all[nth]
                .includes
                .iter()
                .filter(|what| what.stands)
                .flat_map(|what| &what.parts);
            for part in parts.copied().collect::<Vec<_>>() {
                if !whole.is_view(part)? {
                    continue;
                }
                if !places.contains_key(&part) {
                    let there = There::from(whole, whole.merged(part)?.into_iter().collect())?;
                    places.extend(there.views.iter().map(|view| (*view, all.len())));
                    all.push(there);
                }
                let next = places[&part];
                all[nth].next.push(next);
            }
            nth += 1;
        }
        Ok(Inner(all))
    }

    /// Whether a way leads from the first view to this one on which no view takes out this one, or one of these (K65). It is
    /// one walk: a view that takes one of them out leads no further.
    fn leads_to(&self, whole: &impl Whole, to: usize, through: &[&BTreeSet<Id>]) -> Result<bool, Refusal> {
        let (mut open, mut seen) = (vec![0], HashSet::new());
        while let Some(nth) = open.pop() {
            if nth == to {
                return Ok(true);
            }
            if !seen.insert(nth) {
                continue;
            }
            let there = &self.0[nth];
            let mut is_out = there.says(whole, &self.0[to].views)? == Some(false);
            for one in through {
                is_out = is_out || there.says(whole, one)? == Some(false);
            }
            if !is_out {
                open.extend(&there.next);
            }
        }
        Ok(false)
    }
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
