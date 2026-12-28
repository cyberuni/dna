//! What a view was before DNA had the views of today: a list of authors, which also said who may change the view. A store
//! that an older DNA wrote is read by this once, when it gets the newer form (R1255, R1273). No answer asks it.

use super::{reader::attached, Network, Reader, Refusal};
use crate::datum::{vocabulary as v, Datum, Id, Recording};
use std::{
    collections::{btree_map::Entry, BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet},
    rc::Rc,
};

/// What an older DNA took a view to be.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Before {
    /// Every time that it included somebody, in the order in which each began.
    pub included: Vec<Inclusion>,
    /// What was recorded to change the view, or to remove it or bring it back, and had no effect there because of who
    /// recorded it.
    pub without_effect: BTreeSet<Id>,
}

impl Before {
    /// `last` is the last recording of the older DNA.
    pub fn of<N: Network + ?Sized>(network: &N, view: Id, last: Id) -> Result<Before, Refusal> {
        let set_up = network.recording(view)?.ok_or(Refusal::NotAView(view))?;
        let parts = Parts::read(network, view, last)?;
        let effect = parts.effect(parts.captures.len(), |_, _| {});
        let ineffective = parts.parts.iter().zip(&effect.is_in).filter(|(_, is_in)| !**is_in);
        let mut before = Before {
            included: parts.inclusions(),
            without_effect: ineffective.map(|(part, _)| part.datum.id).collect(),
        };
        let mut times = parts.times();
        if times.of.is_empty() {
            times = Times::of_author(&set_up);
        }
        for id in removing(network, view, last)? {
            if network
                .recording(id)?
                .is_some_and(|recording| !times.counts(&recording))
            {
                before.without_effect.insert(id);
            }
        }
        Ok(before)
    }
}

/// The removals of a view, and of what it replaced, with all that corrects or removes them, however far. What erased the view
/// as a whole took it away for everybody.
fn removing<N: Network + ?Sized>(network: &N, view: Id, last: Id) -> Result<BTreeSet<Id>, Refusal> {
    let (mut found, mut seen) = (BTreeSet::new(), HashSet::from([view]));
    let mut open = vec![(view, true)];
    while let Some((id, is_the_view)) = open.pop() {
        if is_the_view {
            let earlier = network.find(id)?;
            let earlier = earlier.iter().flat_map(|datum| datum.all(v::REPLACES));
            open.extend(earlier.filter(|one| seen.insert(*one)).map(|one| (one, true)));
        }
        let roles: &[Id] = match is_the_view {
            true => &[v::REMOVES],
            false => &[v::REMOVES, v::WITHDRAWS, v::REPLACES],
        };
        for role in roles {
            for by in attached(network, id, *role)? {
                let is_erasure = || Ok::<_, Refusal>(network.find(by)?.is_some_and(|one| one.one(v::ERASED).is_some()));
                if by <= last && !is_erasure()? && seen.insert(by) {
                    found.insert(by);
                    open.push((by, false));
                }
            }
        }
    }
    Ok(found)
}

/// Reads what is said of some views, which are one, without what has no effect there because of who recorded it with an older
/// DNA (R1273). `None` when there is nothing to leave out, as in nearly every store.
pub(super) fn judge_of_views<'n, N: Network + ?Sized>(
    reader: &Reader<'n, N>,
    views: &BTreeSet<Id>,
) -> Result<Option<Reader<'n, N>>, Refusal> {
    let mut left_out = HashSet::new();
    for view in views {
        left_out.extend(reader.network().without_effect(*view)?);
    }
    Ok((!left_out.is_empty()).then(|| reader.leaving_out(Rc::new(left_out))))
}

/// A part of a view, or a correction of one, or a correction of that.
struct Part {
    datum: Datum,
    /// Whether it is attached to this view itself, and not only a correction.
    is_own: bool,
    /// The earlier ones that it withdraws, and those it replaces.
    withdraws: Vec<usize>,
    replaces: Vec<usize>,
    /// Whether it says who the view includes, or corrects one that does, however far.
    decides_authors: bool,
}

/// Everything that was ever said of a view, from which its schema at any moment follows.
struct Parts {
    set_up: Id,
    /// The oldest first.
    parts: Vec<Part>,
    /// Each capture, with who made it and which parts it holds.
    captures: Vec<(Id, Id, Vec<usize>)>,
}

/// One time without a gap in which a view included a datum.
#[derive(Clone, Debug, PartialEq)]
pub struct Inclusion {
    pub datum: Id,
    /// The recording that included it, and the one that no longer did, when there is one.
    pub since: Id,
    pub until: Option<Id>,
}

/// Whom a view included when. What somebody recorded about the view itself while it included them counts for good, also
/// once it excludes them (R1147).
struct Times {
    set_up: Id,
    of: HashMap<Id, Vec<(Id, Option<Id>)>>,
}

impl Times {
    /// Of a view that never included anybody.
    fn of_author(set_up: &Recording) -> Times {
        Times {
            set_up: set_up.id,
            of: [(set_up.by, vec![(Id::BEFORE_MINTED, None)])].into(),
        }
    }

    /// Whether the view included the author when this was recorded. What set the view up counts whoever made it.
    fn counts(&self, recording: &Recording) -> bool {
        let id = recording.id;
        let was_in = |(since, until): &(Id, Option<Id>)| *since < id && until.is_none_or(|until| id <= until);
        id == self.set_up || self.of.get(&recording.by).is_some_and(|times| times.iter().any(was_in))
    }
}

/// What has effect of the parts of a view, while one capture after the other is added.
struct Effect {
    is_in: Vec<bool>,
    /// How many that count withdraw it, and how many replace it.
    withdrawn: Vec<usize>,
    replaced: Vec<usize>,
    /// Whether it counts as a correction: it, or what stands in its place.
    upheld: Vec<bool>,
    says: Vec<bool>,
    /// By how many parts each author is included.
    includes: HashMap<Id, usize>,
    /// The authors whose count changed, until it is looked at.
    touched: Vec<Id>,
}

impl Parts {
    /// Only what was recorded up to this recording. A later one is no matter of the older DNA.
    fn read<N: Network + ?Sized>(network: &N, view: Id, last: Id) -> Result<Parts, Refusal> {
        let set_up = network.recording(view)?.ok_or(Refusal::NotAView(view))?.id;
        let mut found: BTreeMap<Id, Datum> = BTreeMap::new();
        for (_, id) in network.attached(view, Some(v::VIEW))? {
            found.extend(network.find(id)?.map(|datum| (id, datum)));
        }
        // A correction may itself be corrected, so gather until nothing new is found.
        let mut corrections = vec![];
        let mut open: Vec<Id> = found.keys().copied().collect();
        while let Some(id) = open.pop() {
            for role in [v::WITHDRAWS, v::REPLACES] {
                for by in attached(network, id, role)? {
                    corrections.push((by, role, id));
                    if let Entry::Vacant(place) = found.entry(by) {
                        if let Some(datum) = network.find(by)? {
                            place.insert(datum);
                            open.push(by);
                        }
                    }
                }
            }
        }
        found.retain(|id, _| *id <= last);
        let place: HashMap<Id, usize> = found.keys().enumerate().map(|(at, id)| (*id, at)).collect();
        let mut captures: BTreeMap<Id, (Id, Vec<usize>)> = BTreeMap::new();
        let mut parts = vec![];
        for (at, (id, datum)) in found.into_iter().enumerate() {
            let recorded = network.recording(id)?.map(|recording| (recording.id, recording.by));
            if let Some((recording, by)) = recorded {
                captures.entry(recording).or_insert((by, vec![])).1.push(at);
            }
            let is_own = datum.one(v::VIEW) == Some(view);
            parts.push(Part {
                is_own,
                withdraws: vec![],
                replaces: vec![],
                decides_authors: is_own && datum.one(v::INCLUDES).is_some(),
                datum,
            });
        }
        corrections.sort_unstable();
        corrections.dedup();
        for (by, role, of) in corrections {
            // A correction is newer than what it corrects.
            if let (Some(&by), Some(&of)) = (place.get(&by), place.get(&of)) {
                if by > of {
                    parts[by].decides_authors |= parts[of].decides_authors;
                    match role == v::REPLACES {
                        true => parts[by].replaces.push(of),
                        false => parts[by].withdraws.push(of),
                    }
                }
            }
        }
        let captures = captures.into_iter().map(|(id, (by, parts))| (id, by, parts)).collect();
        Ok(Parts {
            set_up,
            parts,
            captures,
        })
    }

    /// What the first captures do, as far as it says whom the view includes. `each` sees it after each one.
    fn effect(&self, until: usize, mut each: impl FnMut(Id, &mut Effect)) -> Effect {
        let mut effect = Effect::none(self.parts.len());
        for (recording, by, parts) in &self.captures[..until] {
            if *recording == self.set_up || effect.counts(*by) {
                for at in parts {
                    effect.is_in[*at] = true;
                }
                // The others are settled once, at the end, as they do not say whose later captures have effect.
                effect.settle(
                    &self.parts,
                    parts.iter().copied().filter(|at| self.parts[*at].decides_authors),
                );
                each(*recording, &mut effect);
            }
        }
        effect
    }

    fn inclusions(&self) -> Vec<Inclusion> {
        let mut found: Vec<Inclusion> = vec![];
        let mut open: HashMap<Id, usize> = HashMap::new();
        self.effect(self.captures.len(), |recording, effect| {
            let mut touched = std::mem::take(&mut effect.touched);
            touched.sort_unstable();
            touched.dedup();
            for datum in touched {
                match (effect.counts(datum), open.get(&datum)) {
                    (true, None) => {
                        open.insert(datum, found.len());
                        found.push(Inclusion {
                            datum,
                            since: recording,
                            until: None,
                        });
                    }
                    (false, Some(at)) => {
                        found[*at].until = Some(recording);
                        open.remove(&datum);
                    }
                    _ => {}
                }
            }
        });
        found
    }

    fn times(&self) -> Times {
        let mut of: HashMap<Id, Vec<(Id, Option<Id>)>> = HashMap::new();
        for one in self.inclusions() {
            of.entry(one.datum).or_default().push((one.since, one.until));
        }
        Times {
            set_up: self.set_up,
            of,
        }
    }
}

impl Effect {
    fn counts(&self, author: Id) -> bool {
        self.includes.get(&author).is_some_and(|count| *count > 0)
    }

    fn none(parts: usize) -> Effect {
        Effect {
            is_in: vec![false; parts],
            withdrawn: vec![0; parts],
            replaced: vec![0; parts],
            upheld: vec![false; parts],
            says: vec![false; parts],
            includes: HashMap::new(),
            touched: vec![],
        }
    }

    /// Works out again what these parts do, and what that changes for those they correct. The newest first settles each
    /// one once.
    fn settle(&mut self, parts: &[Part], changed: impl Iterator<Item = usize>) {
        let mut open: BinaryHeap<usize> = changed.collect();
        while let Some(at) = open.pop() {
            let part = &parts[at];
            let says = self.is_in[at] && self.withdrawn[at] == 0 && self.replaced[at] == 0;
            if says != self.says[at] {
                self.says[at] = says;
                for author in part.datum.all(v::INCLUDES).filter(|_| part.is_own) {
                    let count = self.includes.entry(author).or_default();
                    *count = if says { *count + 1 } else { *count - 1 };
                    self.touched.push(author);
                }
            }
            let upheld = says || self.replaced[at] > 0;
            if upheld != self.upheld[at] {
                self.upheld[at] = upheld;
                for (of, counts) in [
                    (&part.withdraws, &mut self.withdrawn),
                    (&part.replaces, &mut self.replaced),
                ] {
                    for of in of {
                        counts[*of] = if upheld { counts[*of] + 1 } else { counts[*of] - 1 };
                    }
                }
                open.extend(part.withdraws.iter().chain(&part.replaces));
            }
        }
    }
}
