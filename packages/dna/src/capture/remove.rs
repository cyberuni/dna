//! Taking away what was recorded, and bringing it back (R1130 to R1139). Nothing is deleted.

use super::{
    is_removed_view, lasting_among, taking_back::takes_back, views, would_be_removed, Capture, CaptureRefusal,
    NewDatum, Ref,
};
use crate::{
    ask::{Made, Network, Reader, Refusal, Settings, Toward},
    datum::{vocabulary as v, Datum, Id},
};

/// Why a datum is not removed. Nothing was captured.
#[derive(Clone, Debug, PartialEq)]
pub enum RemoveRefusal {
    /// A word, or something that DNA wrote.
    OfDna(Id),
    /// A merge, a withdrawal or a part of a view, which a removal says nothing of.
    NothingToEnd(Id),
    FieldInUse(Id),
    /// It is removed already, by these.
    Already(Id, Vec<Id>),
    /// It was corrected, and these took its place.
    Corrected(Id, Vec<Id>),
    /// It was erased as a whole, and cannot come back.
    Erased(Id),
    ViewInUse(Id),
    /// Its scope counts no time in dates, so it cannot end now.
    NoEnd(Id),
    Capturing(CaptureRefusal),
}

impl From<Refusal> for RemoveRefusal {
    fn from(refusal: Refusal) -> Self {
        RemoveRefusal::Capturing(refusal.into())
    }
}

impl From<CaptureRefusal> for RemoveRefusal {
    fn from(refusal: CaptureRefusal) -> Self {
        RemoveRefusal::Capturing(refusal)
    }
}

/// What a removal is going to do.
#[derive(Clone, Debug, PartialEq)]
pub struct Removing {
    pub capture: Capture,
    /// What is taken away or brought back in the end. Of a removal, it is what that one removed.
    pub about: Vec<Id>,
    /// Whether it removes a removal.
    pub is_undo: bool,
}

impl Removing {
    /// `fixed` is the view that is only fixed for the way into DNA, which gives way to the one that the settings name.
    pub fn of<N: Network + ?Sized>(
        network: &N,
        settings: &Settings,
        fixed: Option<Id>,
        id: Id,
        by: Id,
        why: Option<Id>,
    ) -> Result<Self, RemoveRefusal> {
        if id.is_vocabulary() {
            return Err(RemoveRefusal::OfDna(id));
        }
        // What is said of a view says itself where it belongs, so it needs no view in use (store#R1200).
        let named = settings.view;
        let settings = &Settings {
            view: named.or(fixed),
            is_whole: settings.is_whole || named.or(fixed).is_none(),
            ..settings.clone()
        };
        let reader = Reader::new(network, settings)?;
        let datum = reader.named(id)?;
        let about = match datum.is_removal() {
            true => reader.removes_in_the_end(id)?,
            false => vec![id],
        };
        let all = views(network)?;
        let of_views: Vec<Id> = about.into_iter().filter(|one| all.contains(one)).collect();
        let reader = match of_views.first() {
            Some(view) => Reader::of_view_itself(network, *view, settings.now)?,
            None if settings.view.is_none() => return Err(Refusal::NoView.into()),
            None => reader,
        };
        let removes = match datum.is_removal() {
            true => vec![id],
            false => what_goes(&reader, &datum)?,
        };
        can_go(&reader, &datum)?;
        can_views_change(
            network,
            (settings.now, fixed.filter(|_| named.is_none())),
            (&of_views, &removes),
        )?;
        let about = match datum.is_removal() {
            true => reader.removes_in_the_end(id)?,
            false => removes.clone(),
        };
        let mut removal = NewDatum::new();
        // What was taken back as if it had never been said comes back in the same way (R1339).
        let is_whole = datum.is_removal() && takes_back(&datum);
        for one in removes {
            removal = removal.link(v::REMOVES, one);
            if is_whole {
                removal = removal.link(v::WITHDRAWS, one);
            }
        }
        let capture = Capture {
            datums: vec![removal.link(v::STARTS_AT, Ref::Recording)],
            by: Some(by.into()),
            why: why.map(Ref::Held),
            view: named,
            fixed_view: fixed,
            changes: of_views.iter().min().copied(),
            ..Capture::default()
        };
        Ok(Removing {
            capture,
            about,
            is_undo: datum.is_removal(),
        })
    }
}

/// The datum, with those that it was merged with and that are still there (R1131).
fn what_goes<N: Network + ?Sized>(reader: &Reader<'_, N>, datum: &Datum) -> Result<Vec<Id>, Refusal> {
    let mut all = vec![datum.id];
    if Made::of_datum(datum) == Made::Other {
        for one in reader.merged(datum.id)? {
            if one != datum.id && !one.is_vocabulary() && reader.thing_removed_by(one)?.is_empty() {
                all.push(one);
            }
        }
    }
    Ok(all)
}

fn can_go<N: Network + ?Sized>(reader: &Reader<'_, N>, datum: &Datum) -> Result<(), RemoveRefusal> {
    let id = datum.id;
    let has = |role: Id| datum.one(role).is_some();
    if has(v::ERASED) && has(v::REMOVES) {
        let erased = datum.one(v::REMOVES).unwrap_or(id);
        return Err(RemoveRefusal::Erased(erased));
    }
    if [v::RECORDED, v::ERASED, v::DROPPED, v::COPIED].into_iter().any(has) {
        return Err(RemoveRefusal::OfDna(id));
    }
    let made = Made::of_datum(datum);
    // A removal and an alias can end. The rest of what DNA holds says nothing of a time (R1032).
    if made == Made::Held && !datum.is_removal() && !(has(v::ALIAS) && has(v::OF)) && !has(v::TYPED) {
        return Err(RemoveRefusal::NothingToEnd(id));
    }
    let mut by = reader.removals(id)?;
    if made == Made::Other {
        // Of several that were merged, the others go with it, also when this one is removed already.
        if reader.is_away(id)? {
            for one in reader.merged(id)? {
                by.extend(reader.thing_removed_by(one)?);
            }
        } else {
            by.clear();
        }
    }
    by.sort_unstable();
    by.dedup();
    for one in &by {
        if reader.held(*one)?.one(v::ERASED).is_some() {
            return Err(RemoveRefusal::Erased(id));
        }
    }
    if !by.is_empty() {
        return Err(RemoveRefusal::Already(id, by));
    }
    if reader.is_corrected(id)? {
        return Err(RemoveRefusal::Corrected(id, reader.corrected_by(id)?));
    }
    for scope in reader.scopes_of(id)? {
        if reader.has_own_timeline(scope)? {
            return Err(RemoveRefusal::NoEnd(id));
        }
    }
    if is_field_in_use(reader, id)? {
        return Err(RemoveRefusal::FieldInUse(id));
    }
    Ok(())
}

/// Whether some view reads a datum by a rule, or some fact in it is still there, whoever recorded that (R1135).
fn is_field_in_use<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<bool, Refusal> {
    let network = reader.network();
    let of_all = reader.of_everybody()?;
    let mut after = None;
    for role in [v::READS, v::FIELD] {
        loop {
            let part = network.together_part(&[(Some(role), id)], after, Toward::Start, 256, None)?;
            let Some(last) = part.last() else { break };
            after = Some(*last);
            for one in part {
                if !of_all.is_corrected(one)?
                    && of_all.what_ended(one)?.0.is_empty()
                    && !of_all.is_gone_along(one, &[])?
                {
                    return Ok(true);
                }
            }
        }
        after = None;
    }
    Ok(false)
}

/// Whether some views can be removed, or a removal of them. The one that always stays does not go then, and neither does the
/// one that is fixed for the way into DNA, when the request names no other (R1137). `removes` is what the removal names, with the views that were merged.
fn can_views_change<N: Network + ?Sized>(
    network: &N,
    (now, fixed): (i64, Option<Id>),
    (views, removes): (&[Id], &[Id]),
) -> Result<(), RemoveRefusal> {
    if views.is_empty() {
        return Ok(());
    }
    if let Some(view) = lasting_among(network, removes)? {
        return Err(CaptureRefusal::Stays(view).into());
    }
    for view in views {
        if fixed == Some(*view) && removes.contains(view) {
            return Err(RemoveRefusal::ViewInUse(*view));
        }
        let its_own = Reader::of_view_itself(network, *view, now)?;
        if removes.contains(view) && is_removed_view(network, *view)? {
            return Err(RemoveRefusal::Already(*view, its_own.thing_removed_by(*view)?));
        }
    }
    match fixed.filter(|used| views.contains(used)) {
        Some(used) if would_be_removed(network, used, removes)? => Err(RemoveRefusal::ViewInUse(used)),
        _ => Ok(()),
    }
}
