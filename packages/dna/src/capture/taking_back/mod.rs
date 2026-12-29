//! Taking back what one person recorded in one view, and nothing that somebody else recorded or built on (R1339 to R1341).

mod as_if;
mod person;
mod stays;
mod told;

pub use stays::{Stay, Why};
pub use told::{Change, Kind, There, Told, What, LOOKED_FOR};

use super::{lasting_among, Capture, NewDatum, Ref, RemoveRefusal};
use crate::{
    ask::{Network, Reader, Refusal, Settings},
    datum::{vocabulary as v, Datum, Id},
};
use std::{
    collections::{BTreeSet, HashSet},
    rc::Rc,
};

/// The most datums that one removal names. A store cannot be held up for as long as somebody wants.
pub const MOST_NAMED: usize = 100_000;

/// What a request asks to take back.
#[derive(Clone, Copy, Debug)]
pub struct Asked {
    pub person: Id,
    pub view: Id,
    /// Who sends the request.
    pub by: Id,
    pub why: Option<Id>,
    pub now: i64,
}

/// What one person recorded in a view, as far as it goes.
#[derive(Clone, Debug)]
pub struct TakingBack {
    pub asked: Asked,
    /// The view, and all that it is one with (store#K69).
    pub views: BTreeSet<Id>,
    /// What the removal names, in recorded order.
    pub names: Vec<Id>,
    /// The person recorded more that can go, and one removal does not name that.
    pub is_more: bool,
    /// What stays, the last recorded first. The names and the aliases of what stays are not among them.
    pub stays: Vec<Stay>,
}

impl TakingBack {
    pub fn of<N: Network + ?Sized>(network: &N, asked: Asked) -> Result<Self, Refusal> {
        TakingBack::at_most(network, asked, MOST_NAMED)
    }

    /// The same, with another limit, so that a test can reach it.
    pub fn at_most<N: Network + ?Sized>(network: &N, asked: Asked, most: usize) -> Result<Self, Refusal> {
        let everybody = Reader::new(network, &Settings::of_all(asked.now))?;
        let views = everybody.one_with(asked.view)?;
        let person = person::merged(&everybody, asked.person, &views)?;
        let views = person::views_without(&everybody, asked.view, &views, &person)?;
        let mut entries = person::Entries::new(network, person, &views)?;
        let mut found: Vec<Rc<Datum>> = vec![];
        loop {
            let is_all = !entries.gather(&mut found, most + 1)?;
            let (names, stays) = stays::settle(network, &asked, &views, &entries, &found)?;
            if names.len() <= most && !is_all {
                continue;
            }
            let mut names: Vec<Id> = names.into_iter().collect();
            names.sort_unstable();
            let is_more = names.len() > most;
            names.drain(..names.len().saturating_sub(most));
            return Ok(TakingBack {
                asked,
                views,
                names,
                is_more,
                stays,
            });
        }
    }

    /// The one removal. `None` when nothing can go.
    pub fn capture<N: Network + ?Sized>(&self, network: &N) -> Result<Option<Capture>, RemoveRefusal> {
        if self.names.is_empty() {
            return Ok(None);
        }
        // It stays by itself, so this only guards what is refused for one datum too.
        if let Some(view) = lasting_among(network, &self.names)? {
            return Err(super::CaptureRefusal::Stays(view).into());
        }
        let both = |all: NewDatum, one: &Id| all.link(v::REMOVES, *one).link(v::WITHDRAWS, *one);
        let removal = self.names.iter().fold(NewDatum::new(), both);
        Ok(Some(Capture {
            datums: vec![removal.link(v::STARTS_AT, Ref::Recording)],
            by: Some(self.asked.by.into()),
            why: self.asked.why.map(Ref::Held),
            view: Some(self.asked.view),
            ..Capture::default()
        }))
    }
}

/// Whether a removal takes something back as if it had never been said, so that what takes it back has to do the same.
pub(super) fn takes_back(datum: &Datum) -> bool {
    let removes: HashSet<Id> = datum.all(v::REMOVES).collect();
    let mut withdraws = datum.all(v::WITHDRAWS);
    withdraws.any(|one| removes.contains(&one))
}
