//! What a datum replaced, and what stands where it stood. A fact can be corrected any number of times, so nothing here
//! goes through all of that for each datum of it.

use super::{Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Id};
use std::{
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, HashMap, HashSet},
    rc::Rc,
};

/// What a datum says of its own place, with what it takes over from the datum it replaced.
#[derive(Debug)]
pub(crate) struct Taken {
    pub scopes: Rc<Vec<Id>>,
    pub starts: Option<Id>,
    pub ends: Option<Id>,
    pub because: Rc<Vec<Id>>,
    pub follows: Rc<Vec<Id>>,
    pub source: Option<Id>,
    /// What it replaced. This datum, that one, what that one replaced, and so on are its chain.
    pub before: Option<Id>,
    /// The first of its chain, and how many lie between.
    pub first: Id,
    depth: usize,
    /// One far back in the chain, chosen so that any one of it is found in few steps.
    far: Id,
    /// The nearest of its chain that began a line of values (R1019).
    pub begins: Option<Id>,
    /// The nearest of its chain that was added beside something, that something removes, and that something follows. What follows
    /// one that replaced it can follow it too (R1344).
    pub beside: Option<Id>,
    pub removed: Option<Id>,
    pub followed: Option<Id>,
    /// The nearest of its chain that follows something itself.
    pub following: Option<Id>,
    /// The nearest of its chain that replaced several, where something removes what is in the chain of one of the others.
    pub forked: Option<Id>,
    /// The last recorded of all it replaced, or itself, that says what it removes (D154).
    pub removes: Option<Id>,
    /// The nearest of its chain that was derived from something.
    pub derived: Option<Id>,
}

/// The roles that `takes_over` tells of.
pub const TAKEN_OVER: [Id; 5] = [v::STARTS_AT, v::ENDS_AT, v::CLAIMED_IN, v::DERIVED_FROM, v::FOLLOWS];

/// What a datum takes over in each role.
pub type TakenOver = Vec<(Id, Vec<Id>)>;

/// One datum on the ways from some datums to what stands in their place.
struct Step {
    datum: Id,
    /// The step before, and which of its replacements this one is or leads from.
    from: Option<usize>,
    nth: usize,
    /// How many steps lie before it on this way.
    steps: usize,
}

impl<N: Network + ?Sized> Reader<'_, N> {
    pub(crate) fn taken(&self, id: Id) -> Result<Rc<Taken>, Refusal> {
        if let Some(taken) = self.taken.borrow().get(&id) {
            return Ok(taken.clone());
        }
        // Walk to all that it replaced and that is not known, then take over forward, so a long chain needs no deep
        // recursion.
        let mut open = vec![id];
        while let Some(&at) = open.last() {
            let datum = self.held(at)?;
            let far = open.len();
            open.extend(
                datum
                    .all(v::REPLACES)
                    .filter(|one| !self.taken.borrow().contains_key(one)),
            );
            if open.len() > far {
                continue;
            }
            open.pop();
            if !self.taken.borrow().contains_key(&at) {
                let before = datum.one(v::REPLACES).map(|before| self.taken(before)).transpose()?;
                let taken = Rc::new(self.taking_over(at, before.as_deref())?);
                self.taken.borrow_mut().insert(at, taken);
            }
        }
        self.taken(id)
    }

    /// All of what a datum replaced, and itself, that something removes, also what is not in its chain because that goes on
    /// from the first one only where a datum replaced several.
    pub(super) fn removed_with(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        let mut found = self.chain_where(id, |taken| taken.removed)?;
        let mut seen: HashSet<Id> = found.iter().copied().collect();
        let chain = found.len();
        let (mut open, mut forks) = (vec![id], HashSet::new());
        while let Some(at) = open.pop() {
            let mut next = self.taken(at)?.forked;
            // The rest of a chain that was met before was gone through then.
            while let Some(fork) = next.filter(|fork| forks.insert(*fork)) {
                for other in self.held(fork)?.all(v::REPLACES).skip(1) {
                    let mut removed = self.taken(other)?.removed;
                    while let Some(one) = removed.filter(|one| seen.insert(*one)) {
                        found.push(one);
                        removed = self.before(one)?.and_then(|before| before.removed);
                    }
                    open.push(other);
                }
                next = self.before(fork)?.and_then(|before| before.forked);
            }
        }
        found[chain..].sort_unstable_by_key(|one| Reverse(*one));
        Ok(found)
    }

    /// What the one before it in its chain takes over.
    fn before(&self, id: Id) -> Result<Option<Rc<Taken>>, Refusal> {
        self.taken(id)?.before.map(|before| self.taken(before)).transpose()
    }

    fn taking_over(&self, id: Id, old: Option<&Taken>) -> Result<Taken, Refusal> {
        let datum = self.held(id)?;
        let or = |role: Id, old: Option<&Rc<Vec<Id>>>| {
            let own: Vec<Id> = datum.all(role).collect();
            match old {
                Some(old) if own.is_empty() => old.clone(),
                _ => Rc::new(own),
            }
        };
        // A replacement keeps the source of what it replaced, unless its own recording says one (K19).
        let recording = self.recording(id)?;
        let source = recording
            .as_ref()
            .and_then(|recording| recording.from)
            .or(old.and_then(|old| old.source))
            .or(recording.map(|recording| recording.by));
        let begins = datum
            .one(v::FIELD)
            .is_some_and(|field| datum.connects(Some(v::ADDED_BESIDE), field));
        let nearest = |is_one: bool, old: Option<Id>| if is_one { Some(id) } else { old };
        let mut far = id;
        if let Some(old) = old {
            // Twice as far when the one before could go so far twice.
            let (one, two) = (self.taken(old.far)?, self.taken(self.taken(old.far)?.far)?);
            far = match old.depth - one.depth == one.depth - two.depth {
                true => one.far,
                false => datum.one(v::REPLACES).unwrap_or(id),
            };
        }
        let mut removes = datum.one(v::REMOVES).map(|_| id);
        if removes.is_none() {
            for replaced in datum.all(v::REPLACES) {
                removes = removes.max(self.taken(replaced)?.removes);
            }
        }
        let mut is_fork = false;
        for other in datum.all(v::REPLACES).skip(1) {
            let other = self.taken(other)?;
            is_fork |= other.removed.is_some() || other.forked.is_some();
        }
        Ok(Taken {
            scopes: or(v::CLAIMED_IN, old.map(|old| &old.scopes)),
            starts: datum.one(v::STARTS_AT).or(old.and_then(|old| old.starts)),
            ends: datum.one(v::ENDS_AT).or(old.and_then(|old| old.ends)),
            because: or(v::BECAUSE, old.map(|old| &old.because)),
            follows: or(v::FOLLOWS, old.map(|old| &old.follows)),
            source,
            before: datum.one(v::REPLACES),
            first: old.map_or(id, |old| old.first),
            depth: old.map_or(0, |old| old.depth + 1),
            far,
            begins: nearest(begins, old.and_then(|old| old.begins)),
            beside: nearest(datum.one(v::ADDED_BESIDE).is_some(), old.and_then(|old| old.beside)),
            removed: nearest(self.has_role(id, v::REMOVES)?, old.and_then(|old| old.removed)),
            followed: nearest(
                self.has_role(id, v::FOLLOWS)? || self.may_be_followed_over(id)?,
                old.and_then(|old| old.followed),
            ),
            following: nearest(datum.one(v::FOLLOWS).is_some(), old.and_then(|old| old.following)),
            forked: nearest(is_fork, old.and_then(|old| old.forked)),
            removes,
            derived: nearest(datum.one(v::DERIVED_FROM).is_some(), old.and_then(|old| old.derived)),
        })
    }

    /// What a datum has from those before it in its chain, in some of the roles that a replacement need not say again
    /// (`TAKEN_OVER`). It is `None` when it replaced nothing.
    pub fn takes_over(&self, id: Id, roles: &[Id]) -> Result<Option<TakenOver>, Refusal> {
        let Some(before) = self.taken(id)?.before else {
            return Ok(None);
        };
        let taken = self.taken(before)?;
        let mut all = vec![];
        for role in roles {
            let to = match *role {
                v::STARTS_AT => taken.starts.into_iter().collect(),
                v::ENDS_AT => taken.ends.into_iter().collect(),
                v::CLAIMED_IN => taken.scopes.to_vec(),
                v::FOLLOWS => taken.follows.to_vec(),
                v::DERIVED_FROM => match taken.derived {
                    Some(derived) => self.held(derived)?.all(v::DERIVED_FROM).collect(),
                    None => vec![],
                },
                _ => vec![],
            };
            all.push((*role, to));
        }
        all.retain(|(_, to)| !to.is_empty());
        Ok(Some(all))
    }

    /// The datums of its chain that `nearest` tells of, from the datum itself back.
    pub(super) fn chain_where(&self, id: Id, nearest: impl Fn(&Taken) -> Option<Id>) -> Result<Vec<Id>, Refusal> {
        let mut found = vec![];
        let mut next = nearest(&*self.taken(id)?);
        while let Some(one) = next {
            found.push(one);
            next = match self.taken(one)?.before {
                Some(before) => nearest(&*self.taken(before)?),
                None => None,
            };
        }
        Ok(found)
    }

    /// The whole of its chain.
    pub(super) fn chain(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        let mut chain = vec![id];
        while let Some(before) = self.taken(chain[chain.len() - 1])?.before {
            chain.push(before);
        }
        Ok(chain)
    }

    /// Whether the other one is in the chain of this one.
    pub(crate) fn has_replaced(&self, id: Id, other: Id) -> Result<bool, Refusal> {
        let (mut at, looked_for) = (self.taken(id)?, self.taken(other)?);
        let mut found = id;
        if at.first != looked_for.first {
            return Ok(false);
        }
        while at.depth > looked_for.depth {
            let far = self.taken(at.far)?;
            match at.before {
                Some(before) if far.depth < looked_for.depth => {
                    found = before;
                    at = self.taken(before)?;
                }
                _ => {
                    found = at.far;
                    at = far;
                }
            }
        }
        Ok(found == other)
    }

    /// The corrections that make a datum corrected.
    pub fn corrected_by(&self, id: Id) -> Result<Vec<Id>, Refusal> {
        let start = [self.attached(id, v::WITHDRAWS)?, self.attached(id, v::REPLACES)?].concat();
        self.standing_for(start, None)
    }

    /// The last recording of a correction that makes a datum corrected.
    pub(super) fn last_corrected(&self, id: Id) -> Result<Option<Id>, Refusal> {
        if let Some(last) = self.last_corrected.borrow().get(&id) {
            return Ok(*last);
        }
        let mut last = None;
        for by in self.corrected_by(id)? {
            last = last.max(self.recording(by)?.map(|recording| recording.id));
        }
        self.last_corrected.borrow_mut().insert(id, last);
        Ok(last)
    }

    /// Of these datums, of what replaced them, of what replaced that, and so on, those that stand. First these, then those
    /// one step away, and so on. When these are removals of a datum, only what still removes that one is followed.
    pub(crate) fn standing_for(&self, start: Vec<Id>, removed: Option<Id>) -> Result<Vec<Id>, Refusal> {
        let mut standing = vec![];
        // Some of these can lie on the way that begins at another one.
        let mut nearest: HashMap<Id, usize> = HashMap::new();
        if start.len() > 1 {
            for one in &start {
                let (end, steps) = self.passes(*one, removed.is_some())?;
                let known = nearest.entry(end).or_insert(steps);
                *known = steps.min(*known);
            }
        }
        let mut steps: Vec<Step> = vec![];
        let mut open: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (nth, datum) in start.into_iter().enumerate() {
            open.entry(0).or_default().push(steps.len());
            steps.push(Step {
                datum,
                from: None,
                nth,
                steps: 0,
            });
        }
        let mut seen = HashSet::new();
        while let Some((far, mut here)) = open.pop_first() {
            here.sort_by(|one, other| in_order(&steps, *one, *other));
            for at in here {
                let datum = steps[at].datum;
                let is_new = seen.insert(datum);
                if (is_new || far == 0) && self.stands(datum)? {
                    standing.push(datum);
                }
                if !is_new {
                    continue;
                }
                for (nth, by) in self.replaced_by(datum, removed)?.into_iter().enumerate() {
                    let (end, passed) = self.passes(by, removed.is_some())?;
                    if nearest.get(&end).is_some_and(|nearest| *nearest <= passed) {
                        continue;
                    }
                    open.entry(far + 1 + passed).or_default().push(steps.len());
                    steps.push(Step {
                        datum: end,
                        from: Some(at),
                        nth,
                        steps: steps[at].steps + 1,
                    });
                }
            }
        }
        Ok(standing)
    }

    fn replaced_by(&self, id: Id, removed: Option<Id>) -> Result<Vec<Id>, Refusal> {
        let mut by = self.attached(id, v::REPLACES)?;
        if let Some(removed) = removed {
            // It stands in the place of the removal, unless it says itself what it removes.
            let mut kept = vec![];
            for one in by {
                let datum = self.held(one)?;
                if datum.one(v::REMOVES).is_none() || datum.connects(Some(v::REMOVES), removed) {
                    kept.push(one);
                }
            }
            by = kept;
        }
        Ok(by)
    }

    /// Goes on while a datum does not stand and only one other replaced it. Tells where that ends, and after how many
    /// steps. Two ways that meet end in the same datum, and the shorter one gets there first. For `removals` it also ends before one that says itself what it removes.
    fn passes(&self, id: Id, removals: bool) -> Result<(Id, usize), Refusal> {
        let mut way = vec![];
        let mut at = id;
        let (end, mut steps) = loop {
            if let Some(known) = self.passes.borrow().get(&(at, removals)) {
                break *known;
            }
            way.push(at);
            if !self.stands(at)? {
                if let [by] = self.attached(at, v::REPLACES)?[..] {
                    let datum = self.held(by)?;
                    if !(removals && datum.one(v::REMOVES).is_some()) {
                        at = by;
                        continue;
                    }
                }
            }
            way.pop();
            self.passes.borrow_mut().insert((at, removals), (at, 0));
            break (at, 0);
        };
        for one in way.into_iter().rev() {
            steps += 1;
            self.passes.borrow_mut().insert((one, removals), (end, steps));
        }
        Ok((end, steps))
    }
}

/// Which of two that are equally far comes first: the one whose way leaves the way of the other for an earlier replacement.
fn in_order(steps: &[Step], one: usize, other: usize) -> Ordering {
    let (mut one, mut other) = (&steps[one], &steps[other]);
    loop {
        match (one.from, other.from) {
            (from, of_other) if from == of_other => return one.nth.cmp(&other.nth),
            (Some(from), _) if one.steps > other.steps => one = &steps[from],
            (_, Some(from)) if other.steps > one.steps => other = &steps[from],
            (Some(from), Some(of_other)) => (one, other) = (&steps[from], &steps[of_other]),
            _ => return one.nth.cmp(&other.nth),
        }
    }
}
