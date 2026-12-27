use super::record;
use crate::{
    ask::{person, Made, Network, Refusal, Schema, Toward},
    capture::{lasting_among, runner, view_to_record_in, Written},
    datum::{vocabulary as v, Content, Datum, Id, Link, Recording},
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

/// What a fact says can be what it connects, so that goes with its content (R1160).
pub const TOLD_BY_LINK: Id = v::VALUE;

#[derive(Clone, Debug, PartialEq)]
pub enum EraseRefusal {
    /// This person may not erase this datum, or nobody may.
    NotAllowed(Id),
    NotHeld(Id),
    NoDatum,
    /// The view in use is not erased as a whole (R1166).
    ViewInUse(Id),
    /// This view always stays (capture#R1141).
    Stays(Id),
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
    /// The things that the named facts are about (R1177).
    pub about: Vec<Id>,
    /// Those of `already_erased` that an older DNA erased, and that still connect what they said. That goes now.
    pub linked: Vec<Id>,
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub id: Id,
    pub how: How,
    pub role: Id,
    pub field: Option<Id>,
    /// What a fact is about that stays, for which it stays too (R1161).
    pub also_about: Vec<Id>,
}

/// What something that stays is to what was erased.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// A fact about it.
    Fact,
    /// A fact whose value it is.
    Value,
    /// What connects an alias to it.
    Alias,
    /// The text of an alias of it, which something needs.
    AliasText,
    Merged,
    /// Why it was recorded, or what it was said because of.
    Reason,
    /// It connects it in its role.
    Links,
}

impl Left {
    fn new(id: Id, how: How, role: Id, field: Option<Id>) -> Self {
        Left {
            id,
            how,
            role,
            field,
            also_about: vec![],
        }
    }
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
    let named = datums.clone();
    if request.what != What::OnlyFields {
        if let Some(view) = lasting_among(network, &named)? {
            return Err(EraseRefusal::Stays(view));
        }
    }
    if request.what == What::Whole {
        if let Some(view) = request.view.filter(|view| named.contains(view)) {
            return Err(EraseRefusal::ViewInUse(view));
        }
    }
    let mut found = match request.what {
        What::Whole => about(network, &named)?,
        _ => Found::default(),
    };
    for datum in &named {
        for field in &request.fields {
            for id in network.together(&[(Some(v::SUBJECT), *datum), (Some(v::FIELD), *field)])? {
                let Some(fact) = network.find(id)? else { continue };
                let mut is_of_others = false;
                for thing in fact.all(v::SUBJECT) {
                    is_of_others |= !named.contains(&thing) && !was_erased_whole(network, thing)?;
                }
                match is_of_others {
                    true => found.stays.push(fact),
                    false => found.goes.push(fact),
                }
            }
        }
    }
    if request.what == What::OnlyFields {
        datums.clear();
    }
    // What this person may not erase stays, and is named as left. Refusing would let anyone keep a person from erasing
    // their own words (R431).
    for datum in std::mem::take(&mut found.goes) {
        match may_erase(network, request.by, allowed, &datum)? {
            true => datums.push(datum.id),
            false => found.stays.push(datum),
        }
    }
    datums.sort_unstable();
    datums.dedup();
    let (going, mut texts) = (datums.clone(), vec![]);
    for text in texts_of(network, &going)? {
        match may_erase(network, request.by, allowed, &text)? && is_needed_by_none(network, &text, &going)? {
            true => texts.push(text.id),
            false => found.texts.push(text),
        }
    }
    datums.append(&mut texts);
    datums.sort_unstable();
    datums.dedup();
    let mut planned = Erased::default();
    for id in &request.datums {
        let fact = network.find(*id)?.filter(Datum::is_fact);
        planned.about.extend(fact.iter().flat_map(|fact| fact.all(v::SUBJECT)));
    }
    planned.about.sort_unstable();
    planned.about.dedup();
    let is_going: HashSet<Id> = datums.iter().copied().collect();
    for id in datums {
        let datum = network.find(id)?.ok_or(EraseRefusal::NotHeld(id))?;
        if !may_erase(network, request.by, allowed, &datum)? {
            return Err(EraseRefusal::NotAllowed(id));
        }
        if datum.is_erased() {
            if datum.one(TOLD_BY_LINK).is_some() {
                planned.linked.push(id);
            }
            planned.already_erased.push(id);
        } else if datum.is_dropped() {
            planned.already_dropped.push(id);
        } else {
            planned.parts.add(network, &datum)?;
            // The text of an alias is counted with what connects it, or by itself when that stays.
            for (_, alias) in network.attached(id, Some(v::ALIAS))?.iter().take(1) {
                let is_counted =
                    is_going.contains(alias) && !network.find(*alias)?.is_some_and(|alias| alias.is_gone());
                planned.parts.aliases += usize::from(!is_counted);
            }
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
    add_what_stays(network, request, &named, &found, &mut planned)?;
    if planned.erased.is_empty() && gone.is_empty() {
        return Ok((planned, None));
    }
    let at = last.map_or(now, |last| now.max(last.at + 1));
    // Asked before anything is erased, so a view that goes here is still one.
    let view = view_to_record_in(network, request.view)?.view();
    let recording = Recording {
        id: next.later(1),
        at,
        by: request.by,
        from: None,
        why: request.why,
        view,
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

/// What only tells of the datums that are erased as a whole, and what tells of something else too.
#[derive(Default)]
struct Found {
    goes: Vec<Datum>,
    stays: Vec<Datum>,
    /// The texts of aliases that stay.
    texts: Vec<Datum>,
}

/// Everything about some datums: the facts about them, their aliases, and the facts about each of these and about their
/// places in sets, through any number of steps. What tells of anything else too stays for that (R1161).
fn about<N: Network + ?Sized>(network: &N, named: &[Id]) -> Result<Found, Refusal> {
    let mut found = Found::default();
    let mut open = named.to_vec();
    let mut seen: HashSet<Id> = named.iter().copied().collect();
    // What was found to tell only of the named ones, and what was found to tell of others too.
    let (mut goes, mut stays): (HashSet<Id>, HashSet<Id>) = (seen.clone(), HashSet::new());
    while let Some(at) = open.pop() {
        for role in [v::SUBJECT, v::OF, v::MEMBER] {
            for (_, id) in network.attached(at, Some(role))? {
                let Some(datum) = network.find(id)?.filter(|datum| tells_of(datum).is_some()) else {
                    continue;
                };
                if !seen.insert(id) {
                    continue;
                }
                let is_of_these = tells_only_of(network, &datum, &goes, &stays)?;
                match is_of_these {
                    true => goes.insert(id),
                    false => stays.insert(id),
                };
                // What tells of one that stays is looked for too, because it stays with it and is named.
                open.push(id);
                match is_of_these {
                    // A place in a set has no words. One that has is named.
                    _ if datum.one(v::MEMBER).is_some() => {}
                    true => found.goes.push(datum),
                    false => found.stays.push(datum),
                }
            }
        }
    }
    Ok(found)
}

/// What a fact, an alias or a place in a set tells of.
fn tells_of(datum: &Datum) -> Option<Id> {
    match Made::of(&datum.links, false) {
        Made::Fact => Some(v::SUBJECT),
        Made::Membership => Some(v::MEMBER),
        Made::Held if datum.one(v::ALIAS).is_some() => Some(v::OF),
        _ => None,
    }
}

/// Whether all that a datum tells of in the end is among those that go. Remarks can be a long chain, or a circle.
fn tells_only_of<N: Network + ?Sized>(
    network: &N,
    datum: &Datum,
    goes: &HashSet<Id>,
    stays: &HashSet<Id>,
) -> Result<bool, Refusal> {
    let mut seen = HashSet::from([datum.id]);
    let mut open: Vec<Id> = tells_of(datum).map_or_else(Vec::new, |role| datum.all(role).collect());
    while let Some(id) = open.pop() {
        if goes.contains(&id) || !seen.insert(id) {
            continue;
        }
        if stays.contains(&id) {
            return Ok(false);
        }
        let Some(one) = network.find(id)? else { return Ok(false) };
        if was_erased_whole(network, id)? {
            continue;
        }
        match tells_of(&one) {
            Some(role) => open.extend(one.all(role)),
            None => return Ok(false),
        }
    }
    Ok(true)
}

/// Whether a thing or a note was erased as a whole. The record of that erasure removes it.
fn was_erased_whole<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    for (_, removal) in network.attached(id, Some(v::REMOVES))? {
        if network.find(removal)?.is_some_and(|one| one.one(v::ERASED).is_some()) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The texts of the aliases among some datums, which are sorted.
fn texts_of<N: Network + ?Sized>(network: &N, datums: &[Id]) -> Result<Vec<Datum>, Refusal> {
    let mut found = vec![];
    let mut seen = HashSet::new();
    for id in datums {
        let alias = network.find(*id)?.filter(|datum| datum.one(v::OF).is_some());
        for text in alias.iter().flat_map(|alias| alias.all(v::ALIAS)) {
            if datums.binary_search(&text).is_err() && seen.insert(text) {
                found.extend(network.find(text)?.filter(|text| !text.is_gone()));
            }
        }
    }
    Ok(found)
}

/// Whether a text was only said for aliases that are all erased or go now. A correction or a removal does not need it.
fn is_needed_by_none<N: Network + ?Sized>(network: &N, text: &Datum, going: &[Id]) -> Result<bool, Refusal> {
    let needs = |role: &Id| ![v::ALIAS, v::VALUE, v::REPLACES, v::WITHDRAWS, v::REMOVES].contains(role);
    if !text.links.is_empty() || network.roles(text.id)?.iter().any(needs) {
        return Ok(false);
    }
    for (_, alias) in network.attached(text.id, Some(v::ALIAS))? {
        if going.binary_search(&alias).is_err() && !network.find(alias)?.is_some_and(|alias| alias.is_erased()) {
            return Ok(false);
        }
    }
    // A fact that goes loses the link to its value.
    let values = network.attached(text.id, Some(v::VALUE))?;
    Ok(values.iter().all(|(_, fact)| going.binary_search(fact).is_ok()))
}

/// Whether it is a thing or a note that no erasure removed yet.
fn is_for_removal<N: Network + ?Sized>(network: &N, id: Id) -> Result<bool, Refusal> {
    let made = network.find(id)?.map(|datum| Made::of(&datum.links, false));
    Ok(made == Some(Made::Other) && !was_erased_whole(network, id)?)
}

/// Names what else stays: what tells of something else too, the text of an alias that is needed, why something was
/// recorded that goes, each alias that stays, and what a datum is merged with (R1161, R1165).
fn add_what_stays<N: Network + ?Sized>(
    network: &N,
    request: &Request,
    named: &[Id],
    stays: &Found,
    planned: &mut Erased,
) -> Result<(), Refusal> {
    let gone: HashSet<Id> = planned.named().chain(named.iter().copied()).collect();
    let mut found: Vec<Left> = vec![];
    for datum in stays.stays.iter().filter(|datum| readable(datum)) {
        let role = tells_of(datum).unwrap_or(v::SUBJECT);
        found.push(Left::new(datum.id, how(datum, role), role, datum.one(v::FIELD)));
    }
    for text in stays.texts.iter().filter(|text| readable(text)) {
        found.push(Left::new(text.id, How::AliasText, v::ALIAS, None));
    }
    let is_whole = request.what == What::Whole;
    // What a fact was said because of, though the fact is gone.
    for id in planned.erased.iter().chain(&planned.already_erased) {
        let fact = network.find(*id)?.filter(Datum::is_fact);
        for reason in fact.iter().flat_map(|fact| fact.all(v::BECAUSE)) {
            add_reason(network, reason, &mut found)?;
        }
    }
    if is_whole {
        let mut because: Vec<Id> = planned.erased.iter().chain(&planned.already_erased).copied().collect();
        for id in named {
            // What ends it or places it says nothing itself, but there can be words that say why.
            for role in [v::REMOVES, v::WITHDRAWS, v::MEMBER, v::DUPLICATE, v::OF] {
                because.extend(network.attached(*id, Some(role))?.iter().map(|(_, one)| *one));
            }
            for (_, alias) in network.attached(*id, Some(v::OF))? {
                let Some(datum) = network.find(alias)?.filter(|alias| !alias.is_gone()) else {
                    continue;
                };
                // Without its text it says nothing.
                if let Some(text) = datum.one(v::ALIAS) {
                    let stays = network.find(text)?.is_some_and(|text| !text.is_gone());
                    if stays && !planned.erased.contains(&text) {
                        found.push(Left::new(alias, How::Alias, v::OF, None));
                    }
                }
            }
        }
        for id in because {
            if let Some(why) = network.recording(id)?.and_then(|recording| recording.why) {
                add_reason(network, why, &mut found)?;
            }
        }
    }
    if is_whole || !request.fields.is_empty() {
        for (id, role) in merged(network, named)? {
            if is_whole {
                found.push(Left::new(id, How::Merged, role, None));
                continue;
            }
            for field in &request.fields {
                if says_in(network, id, *field)? {
                    found.push(Left::new(id, How::Merged, role, Some(*field)));
                    break;
                }
            }
        }
    }
    let mut known: HashSet<Id> = planned.left.iter().map(|one| one.id).collect();
    for one in found {
        if gone.contains(&one.id) || !known.insert(one.id) {
            continue;
        }
        if planned.left.len() == MOST_LEFT {
            planned.more_left = true;
            break;
        }
        planned.left.push(one);
    }
    planned.left.sort_unstable_by_key(|one| one.id);
    for left in planned.left.iter_mut().filter(|left| left.role == v::SUBJECT) {
        if let Some(fact) = network.find(left.id)? {
            for thing in fact.all(v::SUBJECT).filter(|thing| !gone.contains(thing)) {
                if !was_erased_whole(network, thing)? {
                    left.also_about.push(thing);
                }
            }
        }
    }
    Ok(())
}

/// Names a reason that can still be read.
fn add_reason<N: Network + ?Sized>(network: &N, reason: Id, found: &mut Vec<Left>) -> Result<(), Refusal> {
    if let Some(datum) = network.find(reason)? {
        if readable(&datum) || has_words_in_facts(network, &datum)? {
            found.push(Left::new(reason, How::Reason, v::WHY, datum.one(v::FIELD)));
        }
    }
    Ok(())
}

/// What a datum is to one that it connects in a role.
fn how(datum: &Datum, role: Id) -> How {
    match role {
        v::SUBJECT if datum.is_fact() => How::Fact,
        v::VALUE if datum.is_fact() => How::Value,
        v::OF if datum.one(v::ALIAS).is_some() => How::Alias,
        v::DUPLICATE | v::OF if datum.one(v::DUPLICATE).is_some() => How::Merged,
        _ => How::Links,
    }
}

/// What some datums are merged with, directly or through others, with the role of each in the merge that led to it.
fn merged<N: Network + ?Sized>(network: &N, named: &[Id]) -> Result<Vec<(Id, Id)>, Refusal> {
    let mut found = vec![];
    let (mut open, mut seen) = (named.to_vec(), named.iter().copied().collect::<HashSet<Id>>());
    while let Some(at) = open.pop() {
        for (role, other) in [(v::DUPLICATE, v::OF), (v::OF, v::DUPLICATE)] {
            for (_, merge) in network.attached(at, Some(role))? {
                let merge = network.find(merge)?.filter(|merge| merge.one(v::DUPLICATE).is_some());
                for id in merge.iter().flat_map(|merge| merge.all(other)) {
                    if seen.insert(id) {
                        open.push(id);
                        if !network.find(id)?.is_some_and(|datum| datum.is_gone()) {
                            found.push((id, other));
                        }
                    }
                }
            }
        }
    }
    Ok(found)
}

/// Whether some fact in a field of a thing can be read.
fn says_in<N: Network + ?Sized>(network: &N, thing: Id, field: Id) -> Result<bool, Refusal> {
    for fact in network.together(&[(Some(v::SUBJECT), thing), (Some(v::FIELD), field)])? {
        if network.find(fact)?.is_some_and(|fact| readable(&fact)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a thing or a note without content is told of by some fact, as a message is by its text. The first ones tell.
fn has_words_in_facts<N: Network + ?Sized>(network: &N, datum: &Datum) -> Result<bool, Refusal> {
    if datum.is_gone() || tells_of(datum).is_some() {
        return Ok(false);
    }
    for fact in network.together_part(&[(Some(v::SUBJECT), datum.id)], None, Toward::End, AT_ONCE, None)? {
        if network
            .find(fact)?
            .is_some_and(|fact| fact.is_fact() && readable(&fact))
        {
            return Ok(true);
        }
    }
    Ok(false)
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
    let by_dna = [v::RECORDED, v::RECORDED_IN, v::ERASED, v::DROPPED, v::COPIED];
    'named: for to in &named {
        for role in network.roles(*to)? {
            if by_dna.contains(&role) {
                continue;
            }
            let mut after = None;
            loop {
                let part = network.together_part(&[(Some(role), *to)], after, Toward::End, AT_ONCE, None)?;
                for id in &part {
                    // What goes too is not counted, however much it is.
                    if named.binary_search(id).is_ok() || left.iter().any(|one| one.id == *id) {
                        continue;
                    }
                    if looked_at == MOST_LOOKED_AT || left.len() > MOST_LEFT {
                        planned.more_left = true;
                        break 'named;
                    }
                    looked_at += 1;
                    let Some(datum) = network.find(*id)? else { continue };
                    if by_dna.iter().any(|role| datum.one(*role).is_some()) {
                        continue;
                    }
                    // The content of a place in a set is a number.
                    let is_a_place = datum.one(v::SET).is_some() && !matches!(datum.content(), Some(Content::Text(_)));
                    if is_a_place || !readable(&datum) && !has_words_in_facts(network, &datum)? {
                        continue;
                    }
                    left.push(Left::new(*id, how(&datum, role), role, datum.one(v::FIELD)));
                }
                if part.len() < AT_ONCE {
                    break;
                }
                after = part.last().copied();
            }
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
