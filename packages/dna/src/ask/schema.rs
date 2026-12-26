//! What a view says of itself. Each part is a datum attached to the view.

use super::{reader::attached, Network, Refusal};
use crate::datum::{vocabulary as v, Datum, Id};
use std::{
    cell::RefCell,
    collections::{btree_map::Entry, BTreeMap, BinaryHeap, HashMap, HashSet},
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
}

impl Parts {
    pub(super) fn read<N: Network + ?Sized>(network: &N, view: Id) -> Result<Parts, Refusal> {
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
        let place: HashMap<Id, usize> = found.keys().enumerate().map(|(at, id)| (*id, at)).collect();
        let mut captures: BTreeMap<Id, (Id, Vec<usize>)> = BTreeMap::new();
        let mut parts = vec![];
        for (at, (id, datum)) in found.into_iter().enumerate() {
            if let Some(recording) = network.recording(id)? {
                captures
                    .entry(recording.id)
                    .or_insert((recording.by, vec![]))
                    .1
                    .push(at);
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
        let mut effect = Effect::none(self.parts.len());
        for (recording, by, parts) in &self.captures[..until] {
            if *recording == self.set_up || effect.includes.get(by).is_some_and(|count| *count > 0) {
                for at in parts {
                    effect.is_in[*at] = true;
                }
                // The others are settled once, at the end, as they do not say whose later captures have effect.
                effect.settle(
                    &self.parts,
                    parts.iter().copied().filter(|at| self.parts[*at].decides_authors),
                );
            }
        }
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
}

impl Effect {
    fn none(parts: usize) -> Effect {
        Effect {
            is_in: vec![false; parts],
            withdrawn: vec![0; parts],
            replaced: vec![0; parts],
            upheld: vec![false; parts],
            says: vec![false; parts],
            includes: HashMap::new(),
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
