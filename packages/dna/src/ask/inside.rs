//! What a datum is about, and what an entry can bring into a view, as the new views have it (K62 to K64, D165). Nothing here
//! asks what holds, so none of it ever changes, and a store can keep it. What is in a view at a moment is in `within`.
//!
//! DNA does not use it yet: no answer, request or command changes by it. What a view includes today is in `schema`.

use super::Refusal;
use crate::datum::{vocabulary as v, Datum, Id, Link};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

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
    pub fn is_own(&self) -> bool {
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

/// Some datums, and all that their keys lead to. Remarks on remarks can be a long chain, so nothing here calls itself.
struct Way {
    keys: BTreeMap<Id, Keys>,
}

impl Way {
    /// Remarks on remarks can be a long chain, so nothing here calls itself.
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
/// It gives what `about` gives for each. The entries of one capture can be about each other, in long chains too, so they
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
/// Nothing when it only leads back to itself. Without `also_taken_back`, what something on the way only withdraws or removes is
/// left out.
pub fn about(id: Id, also_taken_back: bool, keys_of: &mut KeysOf<'_>) -> Result<BTreeSet<Id>, Refusal> {
    let way = Way::of(vec![id], keys_of)?;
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

/// Whether a datum rests on things that fit, in the way that a saying is seen where what it is about is (K66).
pub fn rests_on(
    id: Id,
    fits: impl FnMut(Id) -> Result<bool, Refusal>,
    keys_of: &mut KeysOf<'_>,
) -> Result<bool, Refusal> {
    Ok(Way::of(vec![id], keys_of)?.resting(fits)?.contains(&id))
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
