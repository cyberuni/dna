//! What a view says of itself. Each part is a datum attached to the view.

use super::{reader::attached, Network, Refusal};
use crate::datum::{vocabulary as v, Datum, Id, Recording};
use std::{
    cell::RefCell,
    collections::{btree_map::Entry, BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet},
    rc::Rc,
};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Schema {
    pub includes: HashSet<Id>,
    rules: HashMap<Id, HashSet<Id>>,
    edits: HashMap<Id, HashSet<Id>>,
    pub may_drop: HashSet<Id>,
    pub may_erase: HashSet<Id>,
}

/// The rule of a field for which the schema names none that can be used (R216). A message mentions several people,
/// and waits for them, each by a fact of its own. So none of these ends another or disagrees with it (D119, D120).
fn default_rule(field: Id) -> Id {
    match field {
        v::MENTIONS | v::AWAITS => v::EVERY,
        _ => v::CURRENT,
    }
}

impl Schema {
    /// The schema as recorded up to `cut`. A change has effect only when the view included its author when it was
    /// recorded, so nobody can admit themselves (R18).
    pub fn read<N: Network + ?Sized>(network: &N, view: Id, cut: Id) -> Result<Schema, Refusal> {
        Ok((*Parts::read(network, view)?.at(cut)?).clone())
    }

    /// The rule a field is read by, and whether the schema gave one that could not be used (R220).
    pub fn rule(&self, field: Id) -> (Id, bool) {
        match self
            .rules
            .get(&field)
            .map(|rules| rules.iter().copied().collect::<Vec<_>>())
            .as_deref()
        {
            None | Some([]) => (default_rule(field), false),
            Some([rule @ (v::CURRENT | v::EVERY | v::SUM)]) => (*rule, false),
            Some(_) => (default_rule(field), true),
        }
    }

    /// The fields with a rule of their own, each with all that are given for it. More than one cannot be used (R220).
    pub fn rules(&self) -> Vec<(Id, Vec<Id>)> {
        in_order(&self.rules)
    }

    /// What an edit of a field means, for each field of which the view says it.
    pub fn edits(&self) -> Vec<(Id, Vec<Id>)> {
        in_order(&self.edits)
    }

    /// Whether the view sets a rule for a field, also one that cannot be used.
    pub fn sets_rule(&self, field: Id) -> bool {
        self.rules.get(&field).is_some_and(|rules| !rules.is_empty())
    }

    /// What an ordinary edit of a field means, when the schema says one thing.
    pub fn edit_means(&self, field: Id) -> Option<Id> {
        let meanings = self.edits.get(&field)?;
        meanings.iter().copied().next().filter(|_| meanings.len() == 1)
    }
}

fn in_order(all: &HashMap<Id, HashSet<Id>>) -> Vec<(Id, Vec<Id>)> {
    let sorted = |all: &HashSet<Id>| {
        let mut all: Vec<Id> = all.iter().copied().collect();
        all.sort_unstable();
        all
    };
    let mut all: Vec<_> = all.iter().map(|(field, said)| (*field, sorted(said))).collect();
    all.sort_unstable();
    all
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
pub(super) struct Parts {
    view: Id,
    set_up: Id,
    /// The oldest first.
    parts: Vec<Part>,
    /// Each capture, with who made it and which parts it holds.
    captures: Vec<(Id, Id, Vec<usize>)>,
    /// The schemas that were asked for, by how many of the captures count.
    known: RefCell<HashMap<usize, Rc<Schema>>>,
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
pub(super) struct Times {
    set_up: Id,
    of: HashMap<Id, Vec<(Id, Option<Id>)>>,
    /// Whether the view never included anybody, so that its author stands for those.
    is_of_author: bool,
}

impl Times {
    /// Of a view that never included anybody.
    pub fn of_author(set_up: &Recording) -> Times {
        Times {
            set_up: set_up.id,
            of: [(set_up.by, vec![(Id::BEFORE_MINTED, None)])].into(),
            is_of_author: true,
        }
    }

    pub fn is_of_author(&self) -> bool {
        self.is_of_author
    }

    /// Whether what somebody records now counts.
    pub fn count_now(&self, by: Id) -> bool {
        self.of
            .get(&by)
            .is_some_and(|times| times.iter().any(|(_, until)| until.is_none()))
    }

    pub fn is_nobody(&self) -> bool {
        self.of.is_empty()
    }

    /// Whether the view included the author when this was recorded. What set the view up counts whoever made it.
    pub fn counts(&self, recording: &Recording) -> bool {
        let id = recording.id;
        let was_in = |(since, until): &(Id, Option<Id>)| *since < id && until.is_none_or(|until| id <= until);
        id == self.set_up || self.of.get(&recording.by).is_some_and(|times| times.iter().any(was_in))
    }
}

/// Every time that a view included somebody, in the order in which each began.
pub fn inclusions<N: Network + ?Sized>(network: &N, view: Id) -> Result<Vec<Inclusion>, Refusal> {
    Ok(Parts::read(network, view)?.inclusions())
}

/// What a datum has to withdraw so that the view no longer includes `who`, and whom those parts include beside it.
pub fn to_exclude<N: Network + ?Sized>(network: &N, view: Id, who: Id) -> Result<(Vec<Id>, Vec<Id>), Refusal> {
    Ok(Parts::read(network, view)?.to_exclude(who))
}

/// A view that includes somebody, and would include nobody after a capture: who makes it, its recording, and its datums.
pub fn left_empty<N: Network + ?Sized>(
    network: &N,
    (by, recording, datums): (Id, Id, &[Datum]),
) -> Result<Option<Id>, Refusal> {
    for view in views_corrected(network, datums)? {
        let is_empty = |parts: Parts| {
            let effect = parts.effect(parts.captures.len(), |_, _| {});
            !effect.includes.values().any(|count| *count > 0)
        };
        if is_empty(Parts::read_with(network, view, Some((by, recording, datums)))?)
            && !is_empty(Parts::read(network, view)?)
        {
            return Ok(Some(view));
        }
    }
    Ok(None)
}

/// The views of which some datums correct a part, or a correction of one, however far. A fact can correct a part too, so
/// the versions of a fact are followed like anything else.
fn views_corrected<N: Network + ?Sized>(network: &N, datums: &[Datum]) -> Result<BTreeSet<Id>, Refusal> {
    let corrected = |datum: &Datum| -> Vec<Id> { datum.all(v::WITHDRAWS).chain(datum.all(v::REPLACES)).collect() };
    let mut open: Vec<Id> = datums.iter().flat_map(corrected).collect();
    let (mut found, mut seen) = (BTreeSet::new(), HashSet::new());
    while let Some(id) = open.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(datum) = network.find(id)? {
            found.extend(datum.all(v::VIEW));
            open.extend(corrected(&datum));
        }
    }
    Ok(found)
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
    pub(super) fn read<N: Network + ?Sized>(network: &N, view: Id) -> Result<Parts, Refusal> {
        Parts::read_with(network, view, None)
    }

    /// The same, as it would be after one more capture: who makes it, its recording, and its datums.
    fn read_with<N: Network + ?Sized>(
        network: &N,
        view: Id,
        more: Option<(Id, Id, &[Datum])>,
    ) -> Result<Parts, Refusal> {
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
        for datum in more.iter().flat_map(|(.., datums)| *datums) {
            // It corrects nothing of its own capture, so it is enough to look at each once.
            let is_own = datum.all(v::VIEW).any(|one| one == view);
            let before = corrections.len();
            for role in [v::WITHDRAWS, v::REPLACES] {
                let of_these = datum.all(role).filter(|of| found.contains_key(of));
                corrections.extend(of_these.map(|of| (datum.id, role, of)));
            }
            if is_own || corrections.len() > before {
                found.insert(datum.id, datum.clone());
            }
        }
        let place: HashMap<Id, usize> = found.keys().enumerate().map(|(at, id)| (*id, at)).collect();
        let mut captures: BTreeMap<Id, (Id, Vec<usize>)> = BTreeMap::new();
        let mut parts = vec![];
        for (at, (id, datum)) in found.into_iter().enumerate() {
            let recorded = match more {
                Some((by, recording, datums)) if datums.iter().any(|one| one.id == id) => Some((recording, by)),
                _ => network.recording(id)?.map(|recording| (recording.id, recording.by)),
            };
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
            view,
            set_up,
            parts,
            captures,
            known: RefCell::default(),
        })
    }

    pub(super) fn at(&self, cut: Id) -> Result<Rc<Schema>, Refusal> {
        if self.set_up > cut {
            let refusal = match self.at(Id::AFTER_ALL).is_ok() {
                true => Refusal::NotYetAView,
                false => Refusal::NotAView,
            };
            return Err(refusal(self.view));
        }
        let until = self.captures.partition_point(|(id, ..)| *id <= cut);
        if let Some(known) = self.known.borrow().get(&until) {
            return Ok(known.clone());
        }
        let mut effect = self.effect(until, |_, _| {});
        if !effect.is_in.contains(&true) {
            return Err(Refusal::NotAView(self.view));
        }
        effect.settle(&self.parts, 0..self.parts.len());
        let mut schema = Schema::default();
        for (part, _) in self
            .parts
            .iter()
            .zip(&effect.says)
            .filter(|(part, says)| part.is_own && **says)
        {
            let part = &part.datum;
            schema.includes.extend(part.all(v::INCLUDES));
            schema.may_drop.extend(part.all(v::MAY_DROP));
            schema.may_erase.extend(part.all(v::MAY_ERASE));
            for field in part.all(v::READS) {
                schema.rules.entry(field).or_default().extend(part.all(v::BY_RULE));
            }
            for field in part.all(v::FIELD) {
                schema.edits.entry(field).or_default().extend(part.all(v::EDITS_AS));
            }
        }
        let schema = Rc::new(schema);
        self.known.borrow_mut().insert(until, schema.clone());
        Ok(schema)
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

    pub(super) fn times(&self) -> Times {
        let mut of: HashMap<Id, Vec<(Id, Option<Id>)>> = HashMap::new();
        for one in self.inclusions() {
            of.entry(one.datum).or_default().push((one.since, one.until));
        }
        Times {
            set_up: self.set_up,
            of,
            is_of_author: false,
        }
    }

    fn to_exclude(&self, who: Id) -> (Vec<Id>, Vec<Id>) {
        let effect = self.effect(self.captures.len(), |_, _| {});
        let (mut goes, mut stays) = (BTreeSet::new(), BTreeSet::new());
        let mut open = vec![];
        for (at, part) in self.parts.iter().enumerate() {
            if effect.says[at] && part.is_own && part.datum.all(v::INCLUDES).any(|one| one == who) {
                stays.extend(part.datum.all(v::INCLUDES).filter(|one| *one != who));
                goes.insert(at);
                open.push(at);
            }
        }
        // What such a part replaced or withdrew would have effect again without it.
        while let Some(at) = open.pop() {
            let part = &self.parts[at];
            goes.extend(&part.withdraws);
            open.extend(part.replaces.iter().filter(|of| goes.insert(**of)));
        }
        let goes = goes.into_iter().map(|at| self.parts[at].datum.id).collect();
        (goes, stays.into_iter().collect())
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
