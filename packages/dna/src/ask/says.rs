//! What a view said that it includes and takes out, from when to when, and by whom (store#R33).

use super::{
    inside::{as_it_is_now, changes_by, reached_from, Whole},
    within::AsOf,
    Network, Reader, RecordedBy, Refusal, Settings,
};
use crate::datum::{vocabulary as v, Id};
use std::collections::{BTreeSet, HashMap};

/// One time without a gap in which the last word of a view on something was the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub datum: Id,
    /// Whether it included it, or took it out.
    pub includes: bool,
    /// The recording that began it, and the one that ended it, when there is one.
    pub since: Id,
    pub until: Option<Id>,
}

fn as_of<N: Network + ?Sized>(network: &N, cut: Option<Id>, now: i64) -> Result<AsOf<'_, N>, Refusal> {
    let settings = Settings {
        recorded_by: cut.map(RecordedBy::Datum),
        ..Settings::of_all(now)
    };
    Ok(AsOf::new(Reader::new(network, &settings)?, vec![]))
}

/// The entries that say something of some datums that are one, and which of these each names.
#[derive(Default)]
struct About {
    parts: BTreeSet<Id>,
    entries: BTreeSet<Id>,
}

/// Every such time, in the order in which each began.
pub fn said_by_view<N: Network + ?Sized>(network: &N, view: Id, now: i64) -> Result<Vec<Said>, Refusal> {
    let whole = as_of(network, None, now)?;
    let views = as_it_is_now(&whole, view)?;
    let mut naming = BTreeSet::new();
    for one in &views {
        naming.extend(whole.naming_view(*one)?);
    }
    let (mut place_of, mut all): (HashMap<Id, usize>, Vec<About>) = (HashMap::new(), vec![]);
    for entry in reached_from(&naming, |id| whole.replaced_by(id))? {
        for (_, what, _) in changes_by(&whole, entry, &views)? {
            let at = match place_of.get(&what) {
                Some(at) => *at,
                None => {
                    let parts = as_it_is_now(&whole, what)?;
                    place_of.extend(parts.iter().map(|part| (*part, all.len())));
                    all.push(About {
                        parts,
                        entries: BTreeSet::new(),
                    });
                    all.len() - 1
                }
            };
            all[at].entries.insert(entry);
        }
    }
    let recorded_by = |id: Id| Ok::<_, Refusal>(network.recording(id)?.map(|recording| recording.id));
    let mut found = vec![];
    for About { parts, entries } in &all {
        // To take out the view itself or a word says nothing.
        let stays = !parts.is_disjoint(&views) || parts.iter().any(|part| part.is_vocabulary());
        let bearing = reached_from(entries, |id| {
            let mut on = vec![];
            for role in [v::WITHDRAWS, v::REPLACES, v::REMOVES] {
                on.extend(network.attached(id, Some(role))?.into_iter().map(|(_, id)| id));
            }
            Ok(on)
        })?;
        let mut moments = BTreeSet::new();
        for id in bearing {
            moments.extend(recorded_by(id)?);
        }
        let is_said_once = moments.len() == 1;
        let mut open: Option<Said> = None;
        for moment in moments {
            // Nearly all that a view includes was said once, and nothing was recorded about that.
            let then = (!is_said_once).then(|| as_of(network, Some(moment), now)).transpose()?;
            let whole = then.as_ref().unwrap_or(&whole);
            let mut last = None;
            for entry in entries.iter().filter(|entry| **entry <= moment) {
                if !whole.holds(*entry, &views)? {
                    continue;
                }
                for (place, what, includes) in changes_by(whole, *entry, &views)? {
                    if parts.contains(&what) && (includes || !stays) {
                        last = last.max(Some((place, *entry, !includes, what)));
                    }
                }
            }
            let word = last.map(|(_, _, is_out, what)| (what, !is_out));
            if let (Some(known), Some((_, includes))) = (&open, word) {
                if known.includes == includes {
                    continue;
                }
            }
            if let Some(ended) = open.take() {
                found.push(Said {
                    until: Some(moment),
                    ..ended
                });
            }
            open = word.map(|(datum, includes)| Said {
                datum,
                includes,
                since: moment,
                until: None,
            });
        }
        found.extend(open);
    }
    found.sort_by_key(|one| (one.since, one.datum));
    Ok(found)
}
