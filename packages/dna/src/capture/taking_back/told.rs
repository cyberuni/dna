//! What taking back changes, told before it is done and after (R1342). It reads the network as it is and as it would be, so
//! what it tells is what is read afterwards.

use super::{
    as_if::AsIf,
    stays::{is_there, only_a_part},
    TakingBack,
};
use crate::{
    ask::{
        is_view, newest::is_a_part, newest::is_for_itself, Including, Made, Network, Place, Reader, Refusal, Settings,
        Toward,
    },
    capture::is_removed_view,
    datum::{vocabulary as v, Datum, Id},
    derive::{FreshRefusal, Judge, State},
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    hash::Hash,
};

/// The things that are looked for in other views, the last recorded.
pub const LOOKED_FOR: usize = 1000;
/// The things that are counted of those that one inclusion or exclusion moves.
pub const MOST_COUNTED: usize = 100_000;
/// How much is looked at, before readers are taken that remember nothing.
const REMEMBERS: usize = 20_000;

/// What something is that goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum What {
    Thing,
    Fact,
    Place,
    Other,
}

/// What holds again or no longer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Value,
    Alias,
    Place,
    Thing,
    Inclusion,
    Exclusion,
    Merge,
    Rule,
}

/// A part of what is there, before or after.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum There {
    /// What this fact, or this connection of an alias, says.
    Said(Id),
    Datum(Id),
    /// On a list, by this membership.
    On {
        list: Id,
        membership: Id,
    },
    Removed,
    /// It is there as it was recorded.
    Itself,
    /// A rule by which a field is read, or what an edit of it means.
    Reads(Id),
    EditsAs(Id),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub kind: Kind,
    pub about: Id,
    pub field: Option<Id>,
    pub scope: Option<Id>,
    pub now: Vec<There>,
    pub then: Vec<There>,
    /// How many things leave the view, or come back, and whether that is all.
    pub things: Option<(usize, bool)>,
}

/// What a removal changes beside what it names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    /// How many go of each, with what goes along.
    pub counts: BTreeMap<What, usize>,
    /// What the removal names, the last recorded first, but for the texts of aliases and the dates that others name.
    pub goes: Vec<(Id, What)>,
    /// How many of the things that go are in each other view, the most first, and how many are in any.
    pub also_gone_from: Vec<(Id, usize)>,
    pub in_another_view: usize,
    /// The last recorded first.
    pub changes: Vec<Change>,
    /// How many facts and kept answers are in doubt or stale then, because a cause or a source goes.
    pub left_in_doubt: usize,
}

/// The network as it is, and as it would be, read as the view reads its fields. Whoever recorded something, it counts.
struct Both<'n, 'w, N: Network + ?Sized> {
    before: Reader<'n, N>,
    after: Reader<'w, AsIf<'n, N>>,
    asked: usize,
}

impl<N: Network + ?Sized> Both<'_, '_, N> {
    /// So that not all that was looked at is in memory at once.
    fn asks(&mut self) -> Result<(), Refusal> {
        self.asked += 1;
        if self.asked.is_multiple_of(REMEMBERS) {
            self.before = self.before.anew()?;
            self.after = self.after.anew()?;
        }
        Ok(())
    }

    /// Whether it is there before and after, so that what changes at it is told. What goes as a whole is told as that.
    fn has(&self, id: Id) -> Result<bool, Refusal> {
        Ok(!self.after.network().names(id) && !self.before.is_away(id)? && !self.after.is_away(id)?)
    }

    /// The thing at which a field is told: this one, or when it goes, one that is merged with it and does not.
    fn told_at(&self, thing: Id) -> Result<Option<Id>, Refusal> {
        if self.has(thing)? {
            return Ok(Some(thing));
        }
        for one in self.before.all_merged(thing)?.iter() {
            if self.has(*one)? {
                return Ok(Some(*one));
            }
        }
        Ok(None)
    }
}

/// Where a change can be seen, by what the removal takes back.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Spot {
    Field(Id, Id, Option<Id>),
    On(Id),
    Alias(Id),
    Merge(Id),
    Thing(Id),
    View(Id),
}

/// Each once, in the order in which they were met.
struct Once<T>(HashSet<T>, Vec<T>);

impl<T: Copy + Eq + Hash> Once<T> {
    fn new() -> Self {
        Once(HashSet::new(), vec![])
    }

    fn add(&mut self, one: T) {
        if self.0.insert(one) {
            self.1.push(one);
        }
    }
}

impl TakingBack {
    /// It is asked before the removal is captured.
    pub fn tell<N: Network + ?Sized>(&self, network: &N) -> Result<Told, Refusal> {
        self.look(network, true)
    }

    /// Only what goes, and no more of what comes of it. Whoever records waits for less then.
    pub fn count<N: Network + ?Sized>(&self, network: &N) -> Result<Told, Refusal> {
        self.look(network, false)
    }

    fn look<N: Network + ?Sized>(&self, network: &N, is_whole: bool) -> Result<Told, Refusal> {
        let named: HashSet<Id> = self.names.iter().copied().collect();
        if named.is_empty() {
            return Ok(Told::default());
        }
        let world = AsIf::removed(network, self.asked.by, self.asked.now, named)?;
        let settings = Settings {
            is_whole: true,
            ..Settings::of(self.asked.view, self.asked.now)
        };
        let mut both = Both {
            before: Reader::new(network, &settings)?,
            after: Reader::new(&world, &settings)?,
            asked: 0,
        };
        let mut told = Told::default();
        let mut spots = Once::new();
        let mut lists: HashMap<Id, Once<Id>> = HashMap::new();
        let mut based = Once::new();
        for id in self.names.iter().rev() {
            both.asks()?;
            let datum = both.before.held(*id)?;
            if let Some(what) = what_it_is(network, &datum)? {
                told.goes.push((*id, what));
                *told.counts.entry(what).or_default() += 1;
            }
            goes_along(&both, *id, &mut told.counts)?;
            if !is_whole {
                continue;
            }
            spots_of(&both.before, &datum, &mut spots, &mut lists)?;
            for role in [v::BECAUSE, v::DERIVED_FROM] {
                for by in both.before.attached(*id, role)? {
                    if !world.names(by) {
                        based.add(by);
                    }
                }
            }
        }
        if !is_whole {
            return Ok(told);
        }
        let (mut fields, mut merges) = (HashSet::new(), HashSet::new());
        for spot in &spots.1 {
            both.asks()?;
            // The fields of things that are merged are one, so each is told once.
            let mut spot = *spot;
            if let Spot::Field(thing, field, scope) = spot {
                let Some(thing) = both.told_at(thing)? else { continue };
                let (now, then) = (both.before.all_merged(thing)?, both.after.all_merged(thing)?);
                if !fields.insert((now[0], then[0], field, scope)) {
                    continue;
                }
                spot = Spot::Field(thing, field, scope);
            }
            if let Spot::View(view) = spot {
                told.changes.extend(self.of_view(network, &world, view)?);
                continue;
            }
            // Two that merged the same are one change.
            let change = change_at(&both, spot, &lists)?;
            let apart = |one: &Change| {
                (
                    one.about,
                    one.now.is_empty(),
                    one.now.iter().chain(&one.then).next().copied(),
                )
            };
            told.changes
                .extend(change.filter(|one| one.kind != Kind::Merge || merges.insert(apart(one))));
        }
        let mut judge = Judge::new(&both.after)?;
        for id in based.1 {
            both.asks()?;
            told.left_in_doubt += usize::from(is_in_doubt(&both.after, &mut judge, id)?);
        }
        let things = told.goes.iter().filter(|(_, what)| *what == What::Thing);
        let things: Vec<Id> = things.map(|(id, _)| *id).take(LOOKED_FOR).collect();
        (told.also_gone_from, told.in_another_view) = self.in_other_views(network, &things)?;
        Ok(told)
    }

    fn of_view<N: Network + ?Sized>(&self, network: &N, world: &AsIf<'_, N>, view: Id) -> Result<Vec<Change>, Refusal> {
        let settings = Settings::of(view, self.asked.now);
        let (before, after) = (Reader::new(network, &settings)?, Reader::new(world, &settings)?);
        let (Some(now), Some(then)) = (before.sees()?, after.sees()?) else {
            return Ok(vec![]);
        };
        let mut found = vec![];
        for (is_now, words) in [(true, now.last_words()?), (false, then.last_words()?)] {
            for (what, includes) in words {
                let other = if is_now {
                    then.last_word(what)?
                } else {
                    now.last_word(what)?
                };
                if other == Some(includes) {
                    continue;
                }
                let (mut things, mut is_all) = (0, true);
                for thing in given_by(&before, what, self.asked.now)? {
                    if things == MOST_COUNTED {
                        is_all = false;
                        break;
                    }
                    let moves = !world.names(thing) && now.is_in(thing)? != then.is_in(thing)?;
                    things += usize::from(moves);
                }
                let one = vec![There::Datum(what)];
                let (now, then) = if is_now { (one, vec![]) } else { (vec![], one) };
                found.push(Change {
                    kind: if includes { Kind::Inclusion } else { Kind::Exclusion },
                    about: view,
                    field: None,
                    scope: None,
                    now,
                    then,
                    things: Some((things, is_all)),
                });
            }
        }
        let (reads, edits) = (
            [before.schema().rules(), after.schema().rules()],
            [before.schema().edits(), after.schema().edits()],
        );
        for ([now, then], there) in [(reads, There::Reads as fn(Id) -> There), (edits, There::EditsAs)] {
            let fields: BTreeSet<Id> = now.iter().chain(&then).map(|(field, _)| *field).collect();
            for field in fields {
                let of = |all: &[(Id, Vec<Id>)]| -> Vec<There> {
                    let given = all.iter().filter(|(one, _)| *one == field).flat_map(|(_, given)| given);
                    given.map(|one| there(*one)).collect()
                };
                let (now, then) = (of(&now), of(&then));
                if now != then {
                    found.push(Change {
                        kind: Kind::Rule,
                        about: view,
                        field: Some(field),
                        scope: None,
                        now,
                        then,
                        things: None,
                    });
                }
            }
        }
        Ok(found)
    }

    /// How many of these are in each view beside the one that is named, and how many in any.
    fn in_other_views<N: Network + ?Sized>(
        &self,
        network: &N,
        things: &[Id],
    ) -> Result<(Vec<(Id, usize)>, usize), Refusal> {
        let whole = Reader::new(network, &Settings::of_all(self.asked.now))?;
        let mut including = Including::new(network, self.asked.now)?;
        // What leads to a thing is itself, a list that it is on, a view in which something was recorded about it, and what
        // includes one of these. Whether the view has it is then asked of the view.
        let mut leading = Once::new();
        self.views.iter().for_each(|view| leading.add(*view));
        for thing in things {
            for one in whole.all_merged(*thing)?.iter() {
                leading.add(*one);
                for of in network.brought_into(*one, usize::MAX)? {
                    match of {
                        crate::ask::inside::EntriesOf::View(id) | crate::ask::inside::EntriesOf::Author(id) => {
                            leading.add(id);
                        }
                    }
                }
            }
        }
        let (mut views, mut next) = (BTreeSet::new(), 0);
        while let Some(&one) = leading.1.get(next) {
            next += 1;
            if is_view(network, one, Id::AFTER_ALL)? {
                views.insert(one);
            }
            including
                .views_with(one)?
                .into_iter()
                .for_each(|view| leading.add(view));
            for membership in whole.attached(one, v::MEMBER)? {
                whole.held(membership)?.all(v::SET).for_each(|set| leading.add(set));
            }
        }
        let (mut found, mut in_any) = (vec![], HashSet::new());
        for view in views {
            if self.views.contains(&view) || view.is_vocabulary() || is_removed_view(network, view)? {
                continue;
            }
            let reader = Reader::new(network, &Settings::of(view, self.asked.now))?;
            let Some(inside) = reader.sees()? else { continue };
            let mut count = 0;
            for thing in things {
                if inside.is_in(*thing)? {
                    count += 1;
                    in_any.insert(*thing);
                }
            }
            if count > 0 {
                found.push((view, count));
            }
        }
        found.sort_by_key(|(view, count)| (std::cmp::Reverse(*count), *view));
        Ok((found, in_any.len()))
    }
}

/// `None` for the text of an alias and for a date, which are told with what names them.
fn what_it_is<N: Network + ?Sized>(network: &N, datum: &Datum) -> Result<Option<What>, Refusal> {
    Ok(Some(match Made::of_datum(datum) {
        Made::Fact => What::Fact,
        Made::Membership => What::Place,
        _ if datum.links.is_empty() && only_a_part(network, datum.id)? => return Ok(None),
        Made::Other if is_for_itself(datum) && !is_a_part(network, datum.id)? => What::Thing,
        _ => What::Other,
    }))
}

/// Counts what only tells of something that goes, and is there no more by that. The removal does not name it.
fn goes_along<N: Network + ?Sized>(
    both: &Both<'_, '_, N>,
    id: Id,
    counts: &mut BTreeMap<What, usize>,
) -> Result<(), Refusal> {
    let (mut open, mut seen) = (vec![id], HashSet::from([id]));
    while let Some(one) = open.pop() {
        for role in crate::ask::TELLS_OF.into_iter().chain([v::SET]) {
            for by in both.before.attached(one, role)? {
                if both.after.network().names(by) || !seen.insert(by) {
                    continue;
                }
                let goes = is_there(&both.before, by)?
                    && !both.before.is_gone_along(by, &[])?
                    && both.after.is_gone_along(by, &[])?;
                let datum = both.before.held(by)?;
                // It names several of those that go, and is counted with the last recorded.
                let is_first = || {
                    let told_of = datum.links.iter().filter(|link| both.after.network().names(link.to));
                    told_of.map(|link| link.to).max().is_none_or(|last| last == one)
                };
                if goes && is_first() {
                    if let Some(what) = what_it_is(both.before.network(), &datum)? {
                        *counts.entry(what).or_default() += 1;
                    }
                    open.push(by);
                }
            }
        }
    }
    Ok(())
}

/// Where to look for what a datum changes when it is taken back: where it says something itself, and where what it corrects or
/// removes does. What that one corrects or removes is ended again, and so on.
fn spots_of<N: Network + ?Sized>(
    before: &Reader<'_, N>,
    first: &Datum,
    spots: &mut Once<Spot>,
    lists: &mut HashMap<Id, Once<Id>>,
) -> Result<(), Refusal> {
    let (mut open, mut seen) = (vec![first.id], HashSet::from([first.id]));
    while let Some(id) = open.pop() {
        let datum = before.held(id)?;
        let has = |role: Id| datum.one(role).is_some();
        let scopes: Vec<Option<Id>> = match before.scopes_of(id)?.as_slice() {
            [] => vec![None],
            scopes => scopes.iter().copied().map(Some).collect(),
        };
        match Made::of_datum(&datum) {
            Made::Fact => {
                for thing in datum.all(v::SUBJECT) {
                    for field in datum.all(v::FIELD) {
                        scopes
                            .iter()
                            .for_each(|scope| spots.add(Spot::Field(thing, field, *scope)));
                    }
                }
            }
            Made::Membership => {
                for member in datum.all(v::MEMBER) {
                    spots.add(Spot::On(member));
                    let on = lists.entry(member).or_insert_with(Once::new);
                    datum.all(v::SET).for_each(|set| on.add(set));
                }
            }
            Made::Held if has(v::ALIAS) => datum.all(v::OF).for_each(|of| spots.add(Spot::Alias(of))),
            Made::Held if has(v::DUPLICATE) => spots.add(Spot::Merge(id)),
            Made::Held => datum.all(v::VIEW).for_each(|view| spots.add(Spot::View(view))),
            Made::Other => {
                if id != first.id {
                    spots.add(Spot::Thing(id));
                }
                // What was removed itself can be there only as one with this.
                let merged = before.all_merged(id)?;
                merged
                    .iter()
                    .filter(|one| **one != id)
                    .for_each(|one| spots.add(Spot::Thing(*one)));
            }
        }
        for role in [v::REPLACES, v::WITHDRAWS, v::REMOVES] {
            open.extend(datum.all(role).filter(|one| seen.insert(*one)));
        }
    }
    Ok(())
}

fn change_at<N: Network + ?Sized>(
    both: &Both<'_, '_, N>,
    spot: Spot,
    lists: &HashMap<Id, Once<Id>>,
) -> Result<Option<Change>, Refusal> {
    let is_named = |id: Id| both.after.network().names(id);
    let change = |kind, about, now, then| Change {
        kind,
        about,
        field: None,
        scope: None,
        now,
        then,
        things: None,
    };
    // Whether something is there that was not, or something that the removal does not name is there no more.
    let differs = |now: &[Id], then: &[Id]| {
        then.iter().any(|one| !now.contains(one)) || now.iter().any(|one| !then.contains(one) && !is_named(*one))
    };
    let said = |all: Vec<Id>| all.into_iter().map(There::Said).collect();
    Ok(match spot {
        Spot::Field(thing, field, scope) => {
            let now = both.before.facts_that_hold(thing, field, scope)?;
            let then = both.after.facts_that_hold(thing, field, scope)?;
            differs(&now, &then).then(|| Change {
                field: Some(field),
                scope,
                ..change(Kind::Value, thing, said(now), said(then))
            })
        }
        Spot::Alias(of) => {
            if !both.has(of)? {
                return Ok(None);
            }
            let now = connections(&both.before, of)?;
            let then = connections(&both.after, of)?;
            differs(&now, &then).then(|| change(Kind::Alias, of, said(now), said(then)))
        }
        Spot::On(member) => {
            if !both.has(member)? {
                return Ok(None);
            }
            let (mut now, mut then) = (vec![], vec![]);
            for list in lists.get(&member).iter().flat_map(|lists| &lists.1) {
                if !both.has(*list)? {
                    continue;
                }
                let on = |membership| There::On {
                    list: *list,
                    membership,
                };
                now.extend(
                    shown_on(&both.before, member, *list)?
                        .into_iter()
                        .map(|id| (id, on(id))),
                );
                then.extend(shown_on(&both.after, member, *list)?.into_iter().map(|id| (id, on(id))));
            }
            let ids = |all: &[(Id, There)]| -> Vec<Id> { all.iter().map(|(id, _)| *id).collect() };
            let on = |all: Vec<(Id, There)>| all.into_iter().map(|(_, on)| on).collect();
            differs(&ids(&now), &ids(&then)).then(|| change(Kind::Place, member, on(now), on(then)))
        }
        Spot::Merge(merge) => {
            let datum = both.before.held(merge)?;
            let (Some(one), Some(into)) = (datum.one(v::DUPLICATE), datum.one(v::OF)) else {
                return Ok(None);
            };
            if is_named(one) || is_named(into) {
                return Ok(None);
            }
            let now = both.before.all_merged(into)?.contains(&one);
            let then = both.after.all_merged(into)?.contains(&one);
            let of = |is_so: bool| if is_so { vec![There::Datum(one)] } else { vec![] };
            (now != then).then(|| change(Kind::Merge, into, of(now), of(then)))
        }
        Spot::Thing(thing) => {
            let (now, then) = (as_a_whole(&both.before, thing)?, as_a_whole(&both.after, thing)?);
            (!is_named(thing) && now != then).then(|| change(Kind::Thing, thing, now, then))
        }
        Spot::View(_) => None,
    })
}

/// The aliases that lead to this one itself.
fn connections<N: Network + ?Sized>(reader: &Reader<'_, N>, of: Id) -> Result<Vec<Id>, Refusal> {
    let all = reader.aliased(None, Some(of), false)?;
    Ok(all
        .into_iter()
        .filter(|one| one.of == of)
        .map(|one| one.connection)
        .collect())
}

/// The memberships by which a list shows this member: in each scope the first by its place, whatever others hold.
fn shown_on<N: Network + ?Sized>(reader: &Reader<'_, N>, member: Id, list: Id) -> Result<Vec<Id>, Refusal> {
    let mut first: Vec<(Vec<Id>, Place)> = vec![];
    for id in reader
        .network()
        .together(&[(Some(v::MEMBER), member), (Some(v::SET), list)])?
    {
        if !holds(reader, id)? {
            continue;
        }
        let (scopes, place) = (reader.scopes_of(id)?.to_vec(), Place::of(&*reader.held(id)?));
        match first.iter_mut().find(|(others, _)| *others == scopes) {
            Some((_, other)) if place.order(other).is_lt() => *other = place,
            Some(_) => {}
            None => first.push((scopes, place)),
        }
    }
    Ok(first.into_iter().map(|(_, place)| place.membership).collect())
}

/// Whether it holds now, in one of its scopes.
fn holds<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<bool, Refusal> {
    let scopes: Vec<Option<Id>> = match reader.scopes_of(id)?.as_slice() {
        [] => vec![None],
        scopes => scopes.iter().copied().map(Some).collect(),
    };
    for scope in scopes {
        if reader.holds(id, scope)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a thing or a note is there, was removed, or what stands in its place.
fn as_a_whole<N: Network + ?Sized>(reader: &Reader<'_, N>, id: Id) -> Result<Vec<There>, Refusal> {
    if reader.is_away(id)? {
        return Ok(vec![There::Removed]);
    }
    if reader.stands(id)? {
        return Ok(vec![There::Itself]);
    }
    let by = reader.attached(id, v::REPLACES)?;
    Ok(reader.standing_for(by, None)?.into_iter().map(There::Datum).collect())
}

fn is_in_doubt<N: Network + ?Sized>(after: &Reader<'_, N>, judge: &mut Judge<'_, N>, id: Id) -> Result<bool, Refusal> {
    if !is_there(after, id)? || after.is_gone_along(id, &[])? || !holds(after, id)? {
        return Ok(false);
    }
    if let Some(recording) = after.recording(id)? {
        if after.in_doubt(id, &recording)? {
            return Ok(true);
        }
    }
    match judge.report(id) {
        Ok(report) => Ok(report.state != State::Fresh),
        Err(FreshRefusal::NotDerived(_)) => Ok(false),
        Err(FreshRefusal::Asking(refusal)) => Err(refusal),
    }
}

/// The things that a view can have by including this, or lack by taking it out.
fn given_by<N: Network + ?Sized>(reader: &Reader<'_, N>, what: Id, now: i64) -> Result<BTreeSet<Id>, Refusal> {
    let network = reader.network();
    let (mut found, mut open) = (BTreeSet::new(), vec![what]);
    let whole = Reader::new(network, &Settings::of_all(now))?;
    while let Some(id) = open.pop() {
        if !found.insert(id) {
            continue;
        }
        for one in whole.one_with(id)? {
            found.insert(one);
            if is_view(network, one, Id::AFTER_ALL)? && one != v::ERASURES {
                let inner = Reader::new(network, &Settings::of(one, now))?;
                found.extend(inner.newest(None, Toward::Start, MOST_COUNTED)?);
                continue;
            }
            let on = network.ever_on(one)?;
            open.extend(
                on.into_iter()
                    .map(|(member, _)| member)
                    .filter(|one| !found.contains(one)),
            );
        }
    }
    Ok(found)
}
