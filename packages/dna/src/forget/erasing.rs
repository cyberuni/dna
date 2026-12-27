use super::record;
use crate::{
    ask::{person, Made, Network, Refusal, Schema, Toward},
    capture::{runner, Written},
    datum::{vocabulary as v, Datum, Id, Link, Recording},
};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Erasure {
    /// Some file still holds the content.
    Pending,
    Finished,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub datums: Vec<Id>,
    /// Each fact about these datums in one of these fields goes too, in every version.
    pub fields: Vec<Id>,
    pub by: Id,
    pub why: Option<Id>,
    /// The view that allows it, when that is what does.
    pub view: Option<Id>,
    pub what: What,
}

/// How much of the named datums goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum What {
    /// Their content, and the facts in the fields.
    #[default]
    Content,
    /// Only the facts in the fields (R1163).
    OnlyFields,
    /// Everything about them (R1161).
    Whole,
}

/// What a datum says by what it connects in these roles goes with its content (R1160): the value of a fact, and the text of
/// an alias.
pub const TOLD_BY_LINKS: [Id; 2] = [v::VALUE, v::ALIAS];

#[derive(Clone, Debug, PartialEq)]
pub enum EraseRefusal {
    /// This person may not erase this datum, or nobody may.
    NotAllowed(Id),
    NotHeld(Id),
    NoDatum,
    /// The view in use is not erased as a whole (R1166).
    ViewInUse(Id),
    Asking(Refusal),
}

impl From<Refusal> for EraseRefusal {
    fn from(refusal: Refusal) -> Self {
        EraseRefusal::Asking(refusal)
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Erased {
    /// The record of the erasure, when anything was erased.
    pub record: Option<Id>,
    pub erased: Vec<Id>,
    pub already_erased: Vec<Id>,
    pub already_dropped: Vec<Id>,
    /// Whether some file still holds content of a datum the request names.
    pub pending: bool,
    /// What connects a named datum and still holds content, the earliest first, at most `MOST_LEFT`.
    pub left: Vec<Left>,
    /// Whether there may be more than `left` names.
    pub more_left: bool,
    pub parts: Parts,
    /// Those of `already_erased` that still connect a part of what they said.
    linked: Vec<Id>,
}

/// What the datums that are erased were.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Parts {
    pub names: usize,
    pub aliases: usize,
    /// Facts that nothing corrected, changed or removed.
    pub facts: usize,
    pub old_facts: usize,
}

impl Erased {
    /// Everything that a store takes the content and the told links out of.
    pub fn to_empty(&self) -> Vec<Id> {
        [&self.erased[..], &self.linked[..]].concat()
    }

    /// Every datum the request named, also through a field.
    pub fn named(&self) -> impl Iterator<Item = Id> + '_ {
        let all = [&self.erased, &self.already_erased, &self.already_dropped];
        all.into_iter().flatten().copied()
    }
}

/// A datum that stays, connects one that was erased, and still holds content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Left {
    pub id: Id,
    pub role: Id,
    pub field: Option<Id>,
}

const MOST_LEFT: usize = 100;
/// How many attached datums are looked at. A thing can have millions, and the only writer waits meanwhile.
const MOST_LOOKED_AT: usize = 10_000;
const AT_ONCE: usize = 500;

/// Decides what a request erases, and writes its record. Refused whole when one datum may not go (R411).
pub fn plan_erasure<N: Network + ?Sized>(
    network: &N,
    next: Id,
    now: i64,
    request: &Request,
) -> Result<(Erased, Option<Written>), EraseRefusal> {
    let mut datums = request.datums.clone();
    datums.sort_unstable();
    datums.dedup();
    if datums.is_empty() {
        return Err(EraseRefusal::NoDatum);
    }
    person(request.by)?;
    for named in [Some(request.by), request.why]
        .into_iter()
        .flatten()
        .chain(request.fields.iter().copied())
    {
        if network.find(named)?.is_none_or(|datum| datum.is_dropped()) {
            return Err(EraseRefusal::NotHeld(named));
        }
    }
    let last = network.last()?;
    let allowed = match (request.view, &last) {
        (Some(view), Some(last)) => Schema::read(network, view, last.id)?.may_erase.contains(&request.by),
        (Some(view), None) => return Err(Refusal::NotAView(view).into()),
        (None, _) => false,
    };
    let allowed = allowed || runner(network)? == Some(request.by);
    // A fact that this person may not erase stays, and is named as left. Refusing would let anyone keep a person from
    // erasing their own words (R431).
    let mut facts = vec![];
    for datum in &datums {
        for field in &request.fields {
            for id in network.together(&[(Some(v::SUBJECT), *datum), (Some(v::FIELD), *field)])? {
                if let Some(fact) = network.find(id)? {
                    if may_erase(network, request.by, allowed, &fact)? {
                        facts.push(id);
                    }
                }
            }
        }
    }
    let named = datums.clone();
    match request.what {
        What::Content => {}
        What::OnlyFields => datums.clear(),
        What::Whole => {
            for id in &named {
                if request.view == Some(*id) {
                    return Err(EraseRefusal::ViewInUse(*id));
                }
                let about = about(network, *id)?;
                for datum in about {
                    if may_erase(network, request.by, allowed, &datum)? {
                        facts.push(datum.id);
                    }
                }
            }
        }
    }
    datums.extend(facts);
    datums.sort_unstable();
    datums.dedup();
    let mut planned = Erased::default();
    for id in datums {
        let datum = network.find(id)?.ok_or(EraseRefusal::NotHeld(id))?;
        if !may_erase(network, request.by, allowed, &datum)? {
            return Err(EraseRefusal::NotAllowed(id));
        }
        if datum.is_erased() {
            if datum.links.iter().any(|link| TOLD_BY_LINKS.contains(&link.role)) {
                planned.linked.push(id);
            }
            planned.already_erased.push(id);
        } else if datum.is_dropped() {
            planned.already_dropped.push(id);
        } else {
            planned.parts.add(network, &datum)?;
            planned.erased.push(id);
        }
    }
    // A thing or a note that is erased as a whole turns up nowhere any more (R1162).
    let mut gone = vec![];
    if request.what == What::Whole {
        for id in &named {
            if is_for_removal(network, *id)? {
                gone.push(*id);
            }
        }
    }
    find_left(network, &mut planned)?;
    if request.what == What::Whole {
        add_reasons_and_merged(network, &named, &mut planned)?;
    }
    if planned.erased.is_empty() && gone.is_empty() {
        return Ok((planned, None));
    }
    let at = last.map_or(now, |last| now.max(last.at + 1));
    let recording = Recording {
        id: next.later(1),
        at,
        by: request.by,
        from: None,
        why: request.why,
    };
    // One that was erased before and has nothing else is named again, so that the record says what it is.
    let named = match planned.erased.is_empty() {
        true => &gone,
        false => &planned.erased,
    };
    let (mut datums, recording) = record(next, v::ERASED, named, recording);
    datums[0].links.extend(gone.iter().map(|to| Link {
        role: v::REMOVES,
        to: *to,
    }));
    planned.record = Some(next);
    Ok((planned, Some(Written { datums, recording })))
}

impl Parts {
    fn add<N: Network + ?Sized>(&mut self, network: &N, datum: &Datum) -> Result<(), Refusal> {
        if datum.is_fact() {
            let roles = network.roles(datum.id)?;
            let ends = [v::WITHDRAWS, v::REPLACES, v::REMOVES, v::FOLLOWS];
            if ends.iter().any(|role| roles.contains(role)) {
                self.old_facts += 1;
            } else if datum.all(v::FIELD).any(|field| field == v::NAME) {
                self.names += 1;
            } else {
                self.facts += 1;
            }
        } else if datum.one(v::ALIAS).is_some() && datum.one(v::OF).is_some() {
            self.aliases += 1;
        }
        Ok(())
    }
}

/// Everything about a datum that goes with it: the facts about it, those about these, and its aliases with their texts.
fn about<N: Network + ?Sized>(network: &N, id: Id) -> Result<Vec<Datum>, Refusal> {
    let mut found = vec![];
    let (mut open, mut seen) = (vec![id], HashSet::from([id]));
    while let Some(at) = open.pop() {
        for (_, fact) in network.attached(at, Some(v::SUBJECT))? {
            if let Some(datum) = network.find(fact)?.filter(Datum::is_fact) {
                if seen.insert(fact) {
                    open.push(fact);
                    found.push(datum);
                }
            }
        }
    }
    let mut texts = vec![];
    for (_, connection) in network.attached(id, Some(v::OF))? {
        let Some(datum) = network.find(connection)?.filter(|datum| datum.one(v::ALIAS).is_some()) else {
            continue;
        };
        // One that leads to another datum too is still needed for that one.
        if datum.all(v::OF).all(|of| of == id) && seen.insert(connection) {
            texts.extend(datum.all(v::ALIAS));
            found.push(datum);
        }
    }
    for text in texts {
        let mut is_only_here = network.roles(text)?.iter().all(|role| *role == v::ALIAS);
        for (_, connection) in network.attached(text, Some(v::ALIAS))? {
            is_only_here &= seen.contains(&connection);
        }
        if is_only_here && seen.insert(text) {
            found.extend(network.find(text)?.filter(|text| text.links.is_empty()));
        }
    }
    Ok(found)
}

/// Whether it is a thing or a note that no erasure removed yet.
fn is_for_removal<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    let Some(datum) = network
        .find(id)?
        .filter(|datum| Made::of(&datum.links, false) == Made::Other)
    else {
        return Ok(false);
    };
    for (_, removal) in network.attached(datum.id, Some(v::REMOVES))? {
        if network.find(removal)?.is_some_and(|one| one.one(v::ERASED).is_some()) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Why something was recorded, and what a datum is merged with, are not erased with it, so they are named (R1165).
fn add_reasons_and_merged<N: Network + ?Sized>(network: &N, named: &[Id], planned: &mut Erased) -> Result<(), Refusal> {
    let mut found: Vec<Left> = vec![];
    for id in planned.erased.iter().chain(&planned.already_erased) {
        let why = network.recording(*id)?.and_then(|recording| recording.why);
        if let Some(datum) = why.map(|why| network.find(why)).transpose()?.flatten().filter(readable) {
            found.push(Left {
                id: datum.id,
                role: v::WHY,
                field: datum.one(v::FIELD),
            });
        }
    }
    for id in named {
        for (_, alias) in network.attached(*id, Some(v::OF))? {
            if network.find(alias)?.is_some_and(|alias| alias.one(v::ALIAS).is_some()) {
                found.push(Left {
                    id: alias,
                    role: v::OF,
                    field: None,
                });
            }
        }
        for (role, other) in [(v::DUPLICATE, v::OF), (v::OF, v::DUPLICATE)] {
            for (_, merge) in network.attached(*id, Some(role))? {
                let merge = network.find(merge)?.filter(|merge| merge.one(v::DUPLICATE).is_some());
                found.extend(merge.iter().flat_map(|merge| merge.all(other)).map(|id| Left {
                    id,
                    role: other,
                    field: None,
                }));
            }
        }
    }
    let named: HashSet<Id> = planned.named().collect();
    for one in found {
        if named.contains(&one.id) || planned.left.iter().any(|left| left.id == one.id) {
            continue;
        }
        if planned.left.len() == MOST_LEFT {
            planned.more_left = true;
            break;
        }
        planned.left.push(one);
    }
    planned.left.sort_unstable_by_key(|one| one.id);
    Ok(())
}

fn may_erase<N: Network + ?Sized>(network: &N, by: Id, allowed: bool, datum: &Datum) -> Result<bool, Refusal> {
    let Some(recording) = network.recording(datum.id)? else {
        return Ok(false);
    };
    let by_dna = [v::ERASED, v::DROPPED, v::COPIED];
    let written_by_dna = recording.id == datum.id || by_dna.iter().any(|role| datum.one(*role).is_some());
    Ok(!written_by_dna && (allowed || recording.by == by))
}

/// A fact with a value tells something without content of its own.
fn readable(datum: &Datum) -> bool {
    datum.content().is_some() || (datum.one(v::VALUE).is_some() && !datum.is_erased() && !datum.is_dropped())
}

/// Finds what stays readable beside what is erased, so that nobody takes the whole for gone (R432).
fn find_left<N: Network + ?Sized>(network: &N, planned: &mut Erased) -> Result<(), Refusal> {
    let mut named: Vec<Id> = planned.named().collect();
    named.sort_unstable();
    let mut left: Vec<Left> = vec![];
    let mut looked_at = 0;
    'named: for to in &named {
        let mut after = None;
        loop {
            let part = network.together_part(&[(None, *to)], after, Toward::End, AT_ONCE, None)?;
            for id in &part {
                if looked_at == MOST_LOOKED_AT || left.len() > MOST_LEFT {
                    planned.more_left = true;
                    break 'named;
                }
                looked_at += 1;
                if named.binary_search(id).is_ok() || left.iter().any(|one| one.id == *id) {
                    continue;
                }
                let Some(datum) = network.find(*id)?.filter(readable) else {
                    continue;
                };
                let by_dna = [v::RECORDED, v::ERASED, v::DROPPED, v::COPIED, v::SET];
                if by_dna.iter().any(|role| datum.one(*role).is_some()) {
                    continue;
                }
                let role = datum.links.iter().find(|link| link.to == *to).map(|link| link.role);
                left.extend(role.map(|role| Left {
                    id: *id,
                    role,
                    field: datum.one(v::FIELD),
                }));
            }
            if part.len() < AT_ONCE {
                break;
            }
            after = part.last().copied();
        }
    }
    left.sort_unstable_by_key(|one| one.id);
    if left.len() > MOST_LEFT {
        left.truncate(MOST_LEFT);
        planned.more_left = true;
    }
    planned.left = left;
    Ok(())
}
