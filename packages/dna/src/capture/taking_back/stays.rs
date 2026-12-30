//! What stays of what one person recorded, because somebody else built on it (R1340), and what the removal names of the rest
//! (R1339).

use super::{as_if::AsIf, person::Entries, Asked};
use crate::{
    ask::{inside::Keys, newest::is_a_part_as, Network, Reader, Refusal, Settings},
    capture::{lasting_among, views},
    datum::{vocabulary as v, Datum, Id},
};
use std::{
    cell::RefCell,
    collections::{BTreeSet, HashMap, HashSet},
    rc::Rc,
};

/// Why something stays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    /// This datum names it in this role: something said by somebody else, a recording of somebody else, or what stays.
    Named { by: Id, role: Id },
    /// The request names it as the view, or it is the view that always stays.
    View,
    /// It recorded something.
    Recorded,
    /// It sends the request, or is given as its reason.
    Request,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stay {
    pub datum: Id,
    pub why: Why,
}

/// How often it is asked what others said, before a reader is taken that remembers nothing.
const REMEMBERS: usize = 20_000;
/// A datum with so many connections is gone through once.
const LARGE: usize = 100;

/// What everybody said, as it is and as it would be. Somebody else keeps something when it counts in one of the two: what is
/// said now, and what the person had taken away and what comes back.
struct Said<'n, N: Network + ?Sized> {
    before: Reader<'n, N>,
    asked: usize,
}

type World<'n, N> = AsIf<'n, N>;

struct Settling<'a, 'n, N: Network + ?Sized> {
    network: &'n N,
    asked: &'a Asked,
    views: &'a BTreeSet<Id>,
    entries: &'a Entries<'n, 'a, N>,
    lasting: Option<Id>,
    /// All that can go, by its identity.
    all: HashMap<Id, Rc<Datum>>,
    /// What still goes.
    names: HashSet<Id>,
    /// All that stays, also what `stays` does not tell.
    kept: HashSet<Id>,
    stays: Vec<Stay>,
    /// One removal can name a hundred thousand, and each of these asks whether it is among them.
    keys_of_large: RefCell<HashMap<Id, HashSet<Id>>>,
}

/// Of what the person recorded, the last first, what the removal names and what stays.
pub(super) fn settle<'n, N: Network + ?Sized>(
    network: &'n N,
    asked: &Asked,
    of_views: &BTreeSet<Id>,
    entries: &Entries<'n, '_, N>,
    found: &[Rc<Datum>],
) -> Result<(HashSet<Id>, Vec<Stay>), Refusal> {
    let mut lasting = None;
    for view in views(network)? {
        if found.iter().any(|one| one.id == view) && lasting_among(network, &[view])?.is_some() {
            lasting = Some(view);
        }
    }
    let mut order: Vec<Id> = found.iter().map(|one| one.id).collect();
    order.sort_unstable_by_key(|id| std::cmp::Reverse(*id));
    let mut settling = Settling {
        network,
        asked,
        views: of_views,
        entries,
        lasting,
        all: found.iter().map(|one| (one.id, one.clone())).collect(),
        names: order.iter().copied().collect(),
        kept: HashSet::new(),
        stays: vec![],
        keys_of_large: RefCell::default(),
    };
    loop {
        while settling.leave_out(&order)? {}
        if !settling.leave_names(&order)? {
            break;
        }
    }
    settling.leave_parts(&order)?;
    let Settling { names, mut stays, .. } = settling;
    stays.sort_unstable_by_key(|stay| std::cmp::Reverse(stay.datum));
    Ok((names, stays))
}

impl<'n, N: Network + ?Sized> Settling<'_, 'n, N> {
    fn world(&self) -> Result<World<'n, N>, Refusal> {
        AsIf::removed(self.network, self.asked.by, self.asked.now, self.names.clone())
    }

    /// Leaves out what cannot go when all the others do. Tells whether there was any.
    fn leave_out(&mut self, order: &[Id]) -> Result<bool, Refusal> {
        let world = self.world()?;
        let settings = Settings::of_all(self.asked.now);
        let mut after = Reader::new(&world, &settings)?;
        let mut said = Said {
            before: Reader::new(self.network, &settings)?,
            asked: 0,
        };
        let mut kept: Vec<Stay> = vec![];
        let mut is_changed = false;
        for (at, id) in order.iter().enumerate() {
            if at % REMEMBERS == REMEMBERS - 1 {
                after = after.anew()?;
            }
            if !self.names.contains(id) {
                continue;
            }
            if let Some(by) = self.is_ended(&after, *id)? {
                self.names.remove(id);
                is_changed = true;
                // What takes its place says also what this one said and that one does not (store#K64).
                let is_other = by.map(|by| self.is_by_person(by)).transpose()? == Some(false);
                if let Some(by) = by.filter(|_| is_other) {
                    let says: HashSet<Id> = after.held(by)?.links.iter().map(|link| link.role).collect();
                    let datum = &self.all[id];
                    let taken_over = datum.links.iter().filter(|link| !says.contains(&link.role));
                    let taken_over = taken_over.filter(|link| {
                        ![v::REPLACES, v::WITHDRAWS, v::REMOVES].contains(&link.role) && self.is_thing(link.to)
                    });
                    kept.extend(taken_over.map(|link| Stay {
                        datum: link.to,
                        why: Why::Named { by, role: link.role },
                    }));
                }
                continue;
            }
            if let Some(why) = self.kept_by_others(&mut said, &after, *id)? {
                kept.push(Stay { datum: *id, why });
            }
        }
        while let Some(stay) = kept.pop() {
            if !self.names.remove(&stay.datum) {
                continue;
            }
            is_changed = true;
            self.kept.insert(stay.datum);
            kept.extend(self.kept_by(stay.datum)?);
            if !self.is_typing_of_view(stay.datum) && !self.is_only_a_part(&stay)? {
                self.stays.push(stay);
            }
        }
        Ok(is_changed)
    }

    fn is_by_person(&self, id: Id) -> Result<bool, Refusal> {
        let recording = self.network.recording(id)?;
        Ok(recording.is_some_and(|recording| self.entries.is_by_person(&recording)))
    }

    fn is_thing(&self, id: Id) -> bool {
        self.all.get(&id).is_some_and(|datum| !Keys::of(datum).is_saying())
    }

    /// Whether something that the removal does not name corrects or removes it once the others are gone. Gives what took its
    /// place, when something did.
    fn is_ended(&self, after: &Reader<'_, World<'_, N>>, id: Id) -> Result<Option<Option<Id>>, Refusal> {
        let is_other = |by: &Id| *by != after.network().removal() && !self.names.contains(by);
        for role in [v::REPLACES, v::WITHDRAWS] {
            let by: Vec<Id> = after.attached(id, role)?.into_iter().filter(is_other).collect();
            if !by.is_empty() {
                if let Some(stands) = after.standing_for(by, None)?.first() {
                    return Ok(Some((role == v::REPLACES).then_some(*stands)));
                }
            }
        }
        // What replaced something that was removed is removed with it.
        let is_removed = after.removals(id)?.iter().any(is_other);
        Ok(is_removed.then_some(None))
    }

    fn is_typing_of_view(&self, id: Id) -> bool {
        self.all.get(&id).is_some_and(|datum| {
            datum.connects(Some(v::TYPE), v::VIEW) && datum.all(v::TYPED).any(|typed| self.is_view_that_stays(typed))
        })
    }

    fn is_view_that_stays(&self, id: Id) -> bool {
        self.views.contains(&id) || self.lasting == Some(id)
    }

    fn kept_by_others(
        &self,
        said: &mut Said<'_, N>,
        after: &Reader<'_, World<'_, N>>,
        id: Id,
    ) -> Result<Option<Why>, Refusal> {
        // A view is one only by what types it.
        if self.is_view_that_stays(id) || self.is_typing_of_view(id) {
            return Ok(Some(Why::View));
        }
        let is_thing = self.is_thing(id);
        if is_thing {
            if id == self.asked.by || self.asked.why == Some(id) {
                return Ok(Some(Why::Request));
            }
            if !self.network.recordings_by(&[id], None, 1)?.is_empty() {
                return Ok(Some(Why::Recorded));
            }
        }
        for (role, by) in self.network.attached(id, None)? {
            if self.kept.contains(&by) && self.names_as_kept(&self.all[&by], role, id, is_thing) {
                return Ok(Some(Why::Named { by, role }));
            }
            if [v::RECORDED, v::BY].contains(&role) || self.all.contains_key(&by) {
                continue;
            }
            said.asks()?;
            if self.is_by_person(by)? {
                continue;
            }
            let keeps = match role {
                // A recording counts for as long as something that it recorded does.
                v::FROM | v::WHY | v::RECORDED_IN => is_thing && said.of_recording(after, by)?,
                _ => self.names_as_kept(&*said.before.held(by)?, role, id, is_thing) && said.counts(after, by)?,
            };
            if keeps {
                return Ok(Some(Why::Named { by, role }));
            }
        }
        Ok(None)
    }

    /// Whether what this datum says keeps something that it names in this role, as long as it counts.
    fn names_as_kept(&self, datum: &Datum, role: Id, id: Id, is_thing: bool) -> bool {
        match is_thing {
            true => !([v::INCLUDES, v::EXCLUDES].contains(&role) && datum.one(v::VIEW).is_some()),
            false if datum.links.len() < LARGE => Keys::of(datum).all().any(|key| key == id),
            false => {
                let mut known = self.keys_of_large.borrow_mut();
                known
                    .entry(datum.id)
                    .or_insert_with(|| Keys::of(datum).all().collect())
                    .contains(&id)
            }
        }
    }

    /// What something that stays keeps, and its recording with it.
    fn kept_by(&self, id: Id) -> Result<Vec<Stay>, Refusal> {
        let datum = &self.all[&id];
        let mut kept = vec![];
        for link in &datum.links {
            // Whether it ends that one, so that it does not stay, is looked at when all is read again.
            if [v::REPLACES, v::WITHDRAWS, v::REMOVES].contains(&link.role) {
                continue;
            }
            if self.names.contains(&link.to) && self.names_as_kept(datum, link.role, link.to, self.is_thing(link.to)) {
                kept.push(Stay {
                    datum: link.to,
                    why: Why::Named {
                        by: id,
                        role: link.role,
                    },
                });
            }
        }
        if let Some(recording) = self.network.recording(id)? {
            for (role, to) in [(v::FROM, recording.from), (v::WHY, recording.why)] {
                if let Some(to) = to.filter(|to| self.names.contains(to) && self.is_thing(*to)) {
                    kept.push(Stay {
                        datum: to,
                        why: Why::Named { by: id, role },
                    });
                }
            }
        }
        Ok(kept)
    }

    /// Leaves out the name and the aliases of a thing that goes, because they go with it, and those of one that stays, as far
    /// as it keeps them. Tells whether what stays by that changes anything for the others.
    fn leave_names(&mut self, order: &[Id]) -> Result<bool, Refusal> {
        let world = self.world()?;
        let settings = Settings::of_all(self.asked.now);
        let after = Reader::new(&world, &settings)?;
        let before = Reader::new(self.network, &settings)?;
        let mut with_other_name: HashMap<Id, bool> = HashMap::new();
        let (mut kept, mut is_changed) = (vec![], false);
        for id in order.iter().filter(|id| self.names.contains(id)) {
            let datum = &self.all[id];
            let Some(of) = named_by(datum) else { continue };
            let mut is_theirs = !of.is_empty();
            for one in &of {
                is_theirs = is_theirs && (self.all.contains_key(one) || self.is_gone_before(&before, *one)?);
            }
            // What they gave to a thing of somebody else goes.
            if !is_theirs {
                continue;
            }
            let mut goes = true;
            for one in &of {
                goes = goes && after.is_away(*one)?;
            }
            if goes {
                kept.push((*id, false));
                continue;
            }
            // It goes, and what it is merged with does not. So its name would be left there.
            if of.iter().any(|one| self.names.contains(one)) {
                continue;
            }
            let is_name = datum.is_fact();
            if is_name {
                let other = match with_other_name.get(&of[0]) {
                    Some(known) => *known,
                    None => {
                        let comes_back = self.has_other_name(&before, &after, of[0])?;
                        with_other_name.insert(of[0], comes_back);
                        comes_back
                    }
                };
                if other {
                    continue;
                }
            } else if self.ends_what_others_said(datum)? {
                continue;
            }
            kept.push((*id, true));
        }
        for (id, stays) in kept {
            if !self.names.remove(&id) || !stays {
                continue;
            }
            // Beside the thing itself, it keeps what it says, such as the text of the alias.
            is_changed = true;
            self.kept.insert(id);
            let mut open = self.kept_by(id)?;
            while let Some(stay) = open.pop() {
                if self.names.remove(&stay.datum) {
                    self.kept.insert(stay.datum);
                    open.extend(self.kept_by(stay.datum)?);
                    if !self.is_only_a_part(&stay)? {
                        self.stays.push(stay);
                    }
                }
            }
        }
        Ok(is_changed)
    }

    /// Whether it is a thing of this person that is removed already, so that its names went with it.
    fn is_gone_before(&self, before: &Reader<'_, N>, id: Id) -> Result<bool, Refusal> {
        let theirs = self
            .network
            .recording(id)?
            .is_some_and(|recording| self.entries.is_theirs(&recording));
        Ok(theirs && before.is_away(id)?)
    }

    /// Whether a name by somebody else holds for it afterwards that does not hold now.
    fn has_other_name(
        &self,
        before: &Reader<'_, N>,
        after: &Reader<'_, World<'_, N>>,
        thing: Id,
    ) -> Result<bool, Refusal> {
        let now = before.facts_that_hold(thing, v::NAME, None)?;
        let then = after.facts_that_hold(thing, v::NAME, None)?;
        for one in then.iter().filter(|one| !now.contains(one)) {
            if !self.is_by_person(*one)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether it corrects or follows something that somebody else said, which is to be there again (R1341).
    fn ends_what_others_said(&self, datum: &Datum) -> Result<bool, Refusal> {
        for role in [v::REPLACES, v::WITHDRAWS, v::FOLLOWS] {
            for one in datum.all(role) {
                if !self.is_by_person(one)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether it stays only as the text of an alias or as a date, and was recorded for that.
    fn is_only_a_part(&self, stay: &Stay) -> Result<bool, Refusal> {
        let is_part = matches!(stay.why, Why::Named { role, .. } if PARTS.contains(&role));
        Ok(is_part && is_a_part_as(self.network, stay.datum, &PARTS)?)
    }

    /// The text of an alias and a date are there only for what names them, so they go when some of that does.
    fn leave_parts(&mut self, order: &[Id]) -> Result<(), Refusal> {
        for id in order {
            if !self.names.contains(id) || !self.is_thing(*id) || !only_a_part(self.network, *id)? {
                continue;
            }
            let naming = self.network.attached(*id, None)?;
            if !naming.iter().any(|(_, by)| self.names.contains(by)) {
                self.names.remove(id);
            }
        }
        Ok(())
    }
}

/// Whether a thing was recorded as a part of something, and is named only as the text of an alias or as a date.
pub(super) fn only_a_part<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    let roles = network.roles(id)?;
    Ok(!roles.is_empty() && roles.iter().all(|role| PARTS.contains(role)) && is_a_part_as(network, id, &PARTS)?)
}

/// In these roles a datum is only the text or the date that another one is about.
const PARTS: [Id; 3] = [v::ALIAS, v::STARTS_AT, v::ENDS_AT];

/// Of what this is a name or an alias. `None` when it is neither.
fn named_by(datum: &Datum) -> Option<Vec<Id>> {
    if datum.is_fact() && datum.connects(Some(v::FIELD), v::NAME) {
        return Some(datum.all(v::SUBJECT).collect());
    }
    (datum.one(v::ALIAS).is_some() && datum.one(v::OF).is_some()).then(|| datum.all(v::OF).collect())
}

impl<N: Network + ?Sized> Said<'_, N> {
    fn asks(&mut self) -> Result<(), Refusal> {
        self.asked += 1;
        if self.asked.is_multiple_of(REMEMBERS) {
            self.before = self.before.anew()?;
        }
        Ok(())
    }

    /// Whether it counts and is neither corrected nor removed, now or then.
    fn counts<M: Network + ?Sized>(&self, after: &Reader<'_, M>, id: Id) -> Result<bool, Refusal> {
        Ok(is_there(&self.before, id)? || is_there(after, id)?)
    }

    fn of_recording<M: Network + ?Sized>(&self, after: &Reader<'_, M>, recording: Id) -> Result<bool, Refusal> {
        let datum = self.before.held(recording)?;
        for one in datum.all(v::RECORDED) {
            if self.counts(after, one)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

pub(super) fn is_there<M: Network + ?Sized>(reader: &Reader<'_, M>, id: Id) -> Result<bool, Refusal> {
    Ok(reader.stands(id)? && reader.removals(id)?.is_empty())
}
