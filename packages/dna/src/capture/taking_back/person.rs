//! What one person recorded in a view.

use super::takes_back;
use crate::{
    ask::{Network, Reader, Refusal},
    datum::{vocabulary as v, Datum, Id, Recording},
};
use std::{
    collections::{BTreeSet, HashSet},
    rc::Rc,
};

/// How many recordings are read at once.
const AT_ONCE: usize = 1000;

/// The person, and all that are merged with them. A merge that goes with what is taken back makes nobody one with them, or a
/// merge of Bot and Ada by Bot would take what Ada recorded.
pub(super) fn merged<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    person: Id,
    views: &BTreeSet<Id>,
) -> Result<Vec<Id>, Refusal> {
    let mut left_out: HashSet<Id> = HashSet::new();
    loop {
        let (all, merges) = reached(reader, person, &left_out, None)?;
        let before = left_out.len();
        for merge in merges {
            if reader
                .recording(merge)?
                .is_some_and(|recording| is_theirs(&recording, &all, views))
            {
                left_out.insert(merge);
            }
        }
        if left_out.len() == before {
            return Ok(all);
        }
    }
}

/// The view, and those of `views` that are one with it without what this person said. So what they recorded in another view
/// stays, also when they merged the two.
pub(super) fn views_without<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    view: Id,
    views: &BTreeSet<Id>,
    person: &[Id],
) -> Result<BTreeSet<Id>, Refusal> {
    let mut left_out = HashSet::new();
    for one in views {
        for merge in reader.merges_of(*one)? {
            if reader
                .recording(merge)?
                .is_some_and(|recording| is_theirs(&recording, person, views))
            {
                left_out.insert(merge);
            }
        }
    }
    let (all, _) = reached(reader, view, &left_out, Some(views))?;
    Ok(all.into_iter().filter(|one| views.contains(one)).collect())
}

fn is_theirs(recording: &Recording, person: &[Id], views: &BTreeSet<Id>) -> bool {
    person.contains(&recording.by) && recording.view.is_none_or(|view| views.contains(&view))
}

/// All that one is merged with, but by these merges, and by which. With `among`, also what replaced it of these, and what it
/// replaced.
fn reached<N: Network + ?Sized>(
    reader: &Reader<'_, N>,
    from: Id,
    left_out: &HashSet<Id>,
    among: Option<&BTreeSet<Id>>,
) -> Result<(Vec<Id>, Vec<Id>), Refusal> {
    let (mut all, mut seen, mut merges) = (vec![from], HashSet::from([from]), vec![]);
    let mut next = 0;
    while let Some(&one) = all.get(next) {
        next += 1;
        for merge in reader.merges_of(one)? {
            if left_out.contains(&merge) {
                continue;
            }
            merges.push(merge);
            let datum = reader.held(merge)?;
            let both = datum.all(v::DUPLICATE).chain(datum.all(v::OF));
            all.extend(both.filter(|other| seen.insert(*other)));
        }
        if let Some(among) = among {
            let mut beside = reader.attached(one, v::REPLACES)?;
            beside.extend(reader.held(one)?.all(v::REPLACES));
            all.extend(
                beside
                    .into_iter()
                    .filter(|other| among.contains(other) && seen.insert(*other)),
            );
        }
    }
    Ok((all, merges))
}

/// The datums of the recordings that count as theirs, the newest first.
pub(super) struct Entries<'n, 'v, N: Network + ?Sized> {
    network: &'n N,
    person: Vec<Id>,
    views: &'v BTreeSet<Id>,
    /// Whose recordings of an older DNA, which name no view, are entries of the view (store#R1255).
    before: BTreeSet<Id>,
    from: Option<Id>,
    is_over: bool,
}

impl<'n, 'v, N: Network + ?Sized> Entries<'n, 'v, N> {
    pub fn new(network: &'n N, person: Vec<Id>, views: &'v BTreeSet<Id>) -> Result<Self, Refusal> {
        let mut before = BTreeSet::new();
        if let (Some(_), Some(now)) = (network.last_before_views()?, network.last()?) {
            for view in views {
                before.extend(network.included_before(*view, now.id)?);
            }
        }
        Ok(Entries {
            network,
            person,
            views,
            before,
            from: None,
            is_over: false,
        })
    }

    pub fn is_by_person(&self, recording: &Recording) -> bool {
        self.person.contains(&recording.by)
    }

    pub fn is_theirs(&self, recording: &Recording) -> bool {
        self.is_by_person(recording)
            && match recording.view {
                Some(view) => self.views.contains(&view),
                None => self.before.contains(&recording.by),
            }
    }

    /// Adds so many more that can be taken back, or all that are left, with the rest of the recording at which it ends. Tells
    /// whether there can be more.
    pub fn gather(&mut self, found: &mut Vec<Rc<Datum>>, most: usize) -> Result<bool, Refusal> {
        let enough = found.len() + most;
        while !self.is_over {
            let part = self.network.recordings_by(&self.person, self.from, AT_ONCE)?;
            self.is_over = part.len() < AT_ONCE;
            for (recording, first) in part {
                self.from = Some(recording.id);
                if !self.is_theirs(&recording) {
                    continue;
                }
                let run: Vec<Id> = first.until(recording.id).collect();
                for id in run.into_iter().rev() {
                    let Some(datum) = self.network.find(id)? else { continue };
                    if self.can_ever_go(&datum)? {
                        found.push(Rc::new(datum));
                    }
                }
                if found.len() >= enough {
                    self.is_over = false;
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether nothing that is there for good keeps it from being named.
    fn can_ever_go(&self, datum: &Datum) -> Result<bool, Refusal> {
        let has = |role: Id| datum.one(role).is_some();
        if datum.is_gone() || [v::RECORDED, v::ERASED, v::DROPPED, v::COPIED].into_iter().any(has) {
            return Ok(false);
        }
        if datum.is_removal() && takes_back(datum) && self.names_only_theirs(datum)? {
            return Ok(false);
        }
        Ok(!self.is_ended_for_good(datum.id)?)
    }

    /// Whoever takes back what they recorded themselves would else have it all named again with the removal, each time.
    fn names_only_theirs(&self, removal: &Datum) -> Result<bool, Refusal> {
        for one in removal.all(v::REMOVES) {
            if !self
                .network
                .recording(one)?
                .is_some_and(|recording| self.is_theirs(&recording))
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether something withdrew it that cannot be named, and of which nobody said anything since. A second request finds all
    /// that the first one named to be so.
    fn is_ended_for_good(&self, id: Id) -> Result<bool, Refusal> {
        let ends = [v::WITHDRAWS, v::REPLACES, v::REMOVES];
        if !self.network.roles(id)?.contains(&v::WITHDRAWS) {
            return Ok(false);
        }
        for (_, by) in self.network.attached(id, Some(v::WITHDRAWS))? {
            let recording = self.network.recording(by)?;
            if !recording.is_some_and(|recording| self.is_theirs(&recording))
                && !self.network.roles(by)?.iter().any(|role| ends.contains(role))
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
