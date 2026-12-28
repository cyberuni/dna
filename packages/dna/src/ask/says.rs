//! What a view said that it includes and takes out, from when to when, and by whom (store#R33).

use super::{
    inside::{as_it_is_now, changes_by, reached_from, Whole},
    within::AsOf,
    Network, Reader, RecordedBy, Refusal, Settings, WorldTime,
};
use crate::datum::{vocabulary as v, Id};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// What began or ended such a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub at: i64,
    /// The recording that says so. `None` when it ran out by its own end, which nobody ended (K61).
    pub by: Option<Id>,
}

/// One time without a gap in which the last word of a view on something was the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub datum: Id,
    /// Whether it included it, or took it out.
    pub includes: bool,
    pub since: Turn,
    /// What ended it, when it is over.
    pub until: Option<Turn>,
    /// When it ends by itself, for one that is not over (K61).
    pub ends: Option<i64>,
}

/// One moment at which the last word can change: what was recorded by then, and the date.
#[derive(Clone, Copy)]
struct Moment {
    cut: Id,
    /// `None` is the present.
    date: Option<i64>,
    is_recording: bool,
}

fn as_of<N: Network + ?Sized>(
    network: &N,
    cut: Option<Id>,
    date: Option<i64>,
    now: i64,
) -> Result<AsOf<'_, N>, Refusal> {
    let settings = Settings {
        recorded_by: cut.map(RecordedBy::Datum),
        world_time: date.map(WorldTime::Time),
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
    let whole = as_of(network, None, None, now)?;
    let present = network.last()?.map_or(now, |last| last.at.max(now));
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
    let mut found = vec![];
    for About { parts, entries } in &all {
        // To take out the view itself or a word says nothing.
        let stays = !parts.is_disjoint(&views) || parts.iter().any(|part| part.is_vocabulary());
        let bearing = reached_from(entries, |id| {
            let mut on = vec![];
            for role in [v::WITHDRAWS, v::REPLACES, v::REMOVES, v::FOLLOWS] {
                on.extend(network.attached(id, Some(role))?.into_iter().map(|(_, id)| id));
            }
            Ok(on)
        })?;
        let (mut recordings, mut dates) = (BTreeMap::new(), BTreeSet::new());
        for id in bearing {
            recordings.extend(network.recording(id)?.map(|recording| (recording.id, recording.at)));
            let (starts, ends) = whole.dates_of(id)?;
            dates.extend([starts, ends].into_iter().flatten());
        }
        let is_said_once = recordings.len() == 1 && dates.is_empty();
        let mut open: Option<Said> = None;
        for moment in moments(&recordings, &dates, present) {
            // Nearly all that a view includes was said once, and nothing was recorded about that.
            let then = (!is_said_once).then(|| as_of(network, Some(moment.cut), moment.date, now));
            let then = then.transpose()?;
            let whole = then.as_ref().unwrap_or(&whole);
            let mut last = None;
            for entry in entries.iter().filter(|entry| **entry <= moment.cut) {
                if !whole.holds(*entry, &views)? {
                    continue;
                }
                for (place, what, includes) in changes_by(whole, *entry, &views)? {
                    if parts.contains(&what) && (includes || !stays) {
                        last = last.max(Some((place, *entry, !includes, what)));
                    }
                }
            }
            let word = last.map(|(_, entry, is_out, what)| (what, !is_out, entry));
            if let (Some(known), Some((_, includes, entry))) = (&mut open, word) {
                if known.includes == includes {
                    known.ends = whole.dates_of(entry)?.1;
                    continue;
                }
            }
            let says = |entry: Id| Ok::<_, Refusal>(network.recording(entry)?.map(|recording| recording.id));
            if let Some(ended) = open.take() {
                let by = match (word, moment.is_recording) {
                    (_, true) => Some(moment.cut),
                    // At a date something else began, or this one ran out.
                    (Some((_, _, entry)), false) if whole.dates_of(entry)?.0 == moment.date => says(entry)?,
                    _ => None,
                };
                found.push(Said {
                    until: Some(Turn {
                        at: at_of(&recordings, moment),
                        by,
                    }),
                    ..ended
                });
            }
            if let Some((datum, includes, entry)) = word {
                open = Some(Said {
                    datum,
                    includes,
                    since: Turn {
                        at: at_of(&recordings, moment),
                        by: if moment.is_recording {
                            Some(moment.cut)
                        } else {
                            says(entry)?
                        },
                    },
                    until: None,
                    ends: whole.dates_of(entry)?.1,
                });
            }
        }
        found.extend(open);
    }
    found.sort_by_key(|one| (one.since.at, one.since.by, one.datum));
    Ok(found)
}

fn at_of(recordings: &BTreeMap<Id, i64>, moment: Moment) -> i64 {
    match moment.is_recording {
        true => recordings.get(&moment.cut).copied().unwrap_or_default(),
        false => moment.date.unwrap_or_default(),
    }
}

/// Each recording, as it was at its own time, and each date that has come, with what was recorded by then. Without a date
/// the time says nothing, so all is read at the present.
fn moments(recordings: &BTreeMap<Id, i64>, dates: &BTreeSet<i64>, present: i64) -> Vec<Moment> {
    let mut all: Vec<Moment> = recordings
        .iter()
        .map(|(cut, at)| Moment {
            cut: *cut,
            date: (!dates.is_empty()).then_some(*at),
            is_recording: true,
        })
        .collect();
    for date in dates.iter().filter(|date| **date <= present) {
        if let Some((cut, _)) = recordings.iter().rev().find(|(_, at)| *at < date) {
            all.push(Moment {
                cut: *cut,
                date: Some(*date),
                is_recording: false,
            });
        }
    }
    all.sort_by_key(|moment| (moment.cut, !moment.is_recording, moment.date));
    all
}
