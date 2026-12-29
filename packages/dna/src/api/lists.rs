//! Lists: which there are, and the one request that makes one or changes what is on it (lists#R1368, ask#R1360).

use super::{
    names::Names,
    part::{After, Part},
    request::{AskedItem, AskedListChange, AskedPart, AskedPlace},
    shape, Answer, Failure,
};
use crate::{
    ask::{moment, person, Member, Place, Reader, Refusal, Settings, Toward},
    capture::{Capture, NewDatum, Question, Ref, Unless},
    datum::{vocabulary as v, Content, Datum, Id},
    store::Store,
};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};

type Whole<'a> = Reader<'a, dyn Store + 'a>;

/// The most things of a list that are counted.
const COUNT_TO: usize = 1000;
/// The most items that one change gives a number (lists#R1365).
const MOST_NUMBERED: usize = 1000;
/// More than any list has.
const EVERY: usize = 1 << 40;

/// The lists that were merged with this one and have items that are not on it, with how many those are. A list is shown
/// with its own items alone (ask#R1360), so without this nobody would look for the others.
pub fn merged(names: &Names<'_>, reader: &Whole<'_>, list: Id) -> Result<Vec<Value>, Failure> {
    let others = reader.all_merged(list)?;
    if others.len() < 2 {
        return Ok(vec![]);
    }
    let on = |one: Id, most: usize| -> Result<Vec<Id>, Failure> {
        let part = reader.members_part(one, None, None, Toward::End, most)?;
        Ok(part.members.into_iter().map(|(_, member)| member.datum).collect())
    };
    let own: HashSet<Id> = on(list, EVERY)?.into_iter().collect();
    let mut merged = vec![];
    for one in others.iter().filter(|one| **one != list) {
        let more = on(*one, EVERY)?.iter().filter(|item| !own.contains(item)).count();
        if more > 0 {
            merged.push(json!({ "id": names.text(*one), "items": more }));
        }
    }
    Ok(merged)
}

/// The lists that are seen, the one recorded last first, a part at a time.
pub fn all(
    store: &dyn Store,
    names: &Names<'_>,
    reader: &Whole<'_>,
    settings: &Settings,
    asked: Option<&AskedPart>,
) -> Answer {
    let part = Part::of(names, settings, "lists", &asked.cloned().unwrap_or_default())?;
    let mut lists = reader.lists()?;
    if part.toward == Toward::Start {
        lists.reverse();
    }
    if let Some(after) = part.after {
        lists.retain(|one| match part.toward {
            Toward::End => *one < after.datum,
            Toward::Start => *one > after.datum,
        });
    }
    let more = lists.len() > part.most;
    lists.truncate(part.most);
    let mut shown = vec![];
    for list in &lists {
        let members = reader
            .members_part(*list, None, None, Toward::End, COUNT_TO + 1)?
            .members;
        let mut one = json!({
            "id": names.text(*list),
            "items": members.len().min(COUNT_TO),
            "counted_all": members.len() <= COUNT_TO,
            "recording": store.recording(*list)?.map(|by| shape::recording(names, &by)),
        });
        let merged = merged(names, reader, *list)?;
        if !merged.is_empty() {
            one["merged"] = merged.into();
        }
        shown.push(one);
    }
    let next = lists.last().filter(|_| more).map(|last| {
        part.next(&After {
            scope: None,
            place: Place {
                position: None,
                membership: *last,
            },
            datum: *last,
        })
    });
    Ok(json!({ "lists": shown, "more": more, "next": next }))
}

/// What a change is going to capture, and which of its datums answers for what.
#[derive(Default)]
struct Plan {
    capture: Capture,
    /// The list, which is new when there is no identity.
    list: Option<Id>,
    name: Option<String>,
    /// Each item that the list gains: what it is, where it is a datum of the capture, and where the one is that puts it
    /// there.
    added: Vec<(Ref, usize)>,
    /// Each item that got another place, on this list or from another.
    moved: Vec<(Id, usize)>,
    removed: Vec<Id>,
    removal: Option<usize>,
    /// What only another view had, and is listed again beside what changes.
    listed_again: BTreeSet<Id>,
    /// Whether everything that was taken off was taken off by the removal.
    is_all_removed: bool,
    /// Whether others got a number, and what was taken off comes back at another place among them (lists#R1364).
    comes_back_elsewhere: bool,
}

impl Plan {
    fn push(&mut self, datum: NewDatum) -> usize {
        self.capture.datums.push(datum);
        self.capture.datums.len() - 1
    }
}

/// What holds in the view of a change.
struct Here<'a> {
    store: &'a dyn Store,
    names: Names<'a>,
    reader: Whole<'a>,
    /// The same question of the whole store. What is on a list is on it whether the view shows that or not (store#R12).
    everybody: Whole<'a>,
    /// The same question as `reader`, which names only the list. What is named counts as seen, and with something removed
    /// among it, so does all that the view had once (ask#R1142). This one tells what the view shows.
    unnamed: Whole<'a>,
}

impl<'a> Here<'a> {
    /// The datum that an identity names, which the store has to hold.
    fn held(&self, text: &str) -> Result<Id, Failure> {
        let id = self.names.id(text)?;
        self.reader.named(id)?;
        Ok(id)
    }

    /// An item beside which something goes. It does not count as named, because what is named is seen, and then it would get
    /// a number that brings it into the view (lists#R1365).
    fn beside(&self, text: &str) -> Result<Id, Failure> {
        let id = self.names.id(text)?;
        self.reader.goes_on_after(id)?;
        Ok(id)
    }

    fn datum(&self, id: Id) -> Result<Datum, Failure> {
        self.store.find(id)?.ok_or_else(|| Failure::not_held(id))
    }

    /// What makes an item a member of a list in no scope, also by the identity of one that it is merged with.
    fn memberships(&self, item: Id, list: Id) -> Result<Vec<Id>, Failure> {
        let mut found = BTreeSet::new();
        for one in self.ones(item)? {
            let named = [(Some(v::MEMBER), one), (Some(v::SET), list)];
            let part = self
                .everybody
                .connecting_part(&named, false, None, None, Toward::End, EVERY)?;
            found.extend(part.matches.iter().map(|one| one.datum));
        }
        Ok(found.into_iter().collect())
    }

    /// What is on a list as the view shows it, in order.
    fn order(&self, list: Id) -> Result<Vec<(Place, Member)>, Failure> {
        let mut shown = vec![];
        // The list itself can be a removed one.
        for (place, member) in self.unnamed.members_part(list, None, None, Toward::End, EVERY)?.members {
            if self.unnamed.is_shown_now(member.membership)? && self.unnamed.is_shown_now(member.datum)? {
                shown.push((place, member));
            }
        }
        Ok(shown)
    }

    /// The places at which a list can get items that the view did not show, when this one takes these off it, or off another
    /// (lists#R904). Something listed again then has each of its own places on the list too.
    fn coming_in(&self, leaving: &BTreeMap<Id, Vec<Id>>, source: Id, list: Id) -> Result<Vec<Option<f64>>, Failure> {
        let mut taken: BTreeMap<Id, BTreeSet<Id>> = BTreeMap::new();
        for (item, memberships) in leaving {
            for membership in memberships {
                taken.entry(*membership).or_default().extend(self.ones(*item)?);
            }
        }
        let mut places = vec![];
        for (membership, items) in &taken {
            for again in self.others(*membership, items, source)? {
                if again
                    .links
                    .iter()
                    .any(|link| link.role == v::SET.into() && link.to == list.into())
                {
                    places.push(Place::of(&self.datum(*membership)?).position);
                }
                for link in again.links.iter().filter(|link| link.role == v::MEMBER.into()) {
                    let Ref::Held(member) = link.to else { continue };
                    for own in self.memberships(member, list)? {
                        places.push(Place::of(&self.datum(own)?).position);
                    }
                }
            }
        }
        Ok(places)
    }

    /// The identities of an item and of all that are merged with it.
    fn ones(&self, item: Id) -> Result<Vec<Id>, Failure> {
        Ok(self.reader.merged(item)?)
    }

    fn not_on(&self, items: &[Id], list: Id) -> Failure {
        let ids = self.names.texts(items);
        let message = format!("{} is not on {}", ids.join(", "), self.names.text(list));
        Failure::found("not-a-member", message, ids)
    }

    fn on_it(&self, items: &[Id], list: Id) -> Failure {
        let ids = self.names.texts(items);
        let message = format!("{} is on {} already", ids.join(", "), self.names.text(list));
        Failure::already(message, items.to_vec())
    }

    /// What a membership says beside whom it puts where.
    fn also_says(&self, membership: &Datum) -> NewDatum {
        let kept = |role: Id| ![v::REPLACES, v::FOLLOWS, v::MEMBER, v::SET].contains(&role);
        let links = membership.links.iter().filter(|link| kept(link.role));
        let new = links.fold(NewDatum::new(), |new, link| new.link(link.role, link.to));
        match membership.content() {
            Some(content) => new.with(content.clone()),
            None => new,
        }
    }

    /// What else a membership lists, or lists these items in, which is listed there again. It takes the place of the
    /// membership. Nothing when the membership lists only these items, on this list.
    fn others(&self, membership: Id, items: &BTreeSet<Id>, list: Id) -> Result<Vec<NewDatum>, Failure> {
        let held = self.datum(membership)?;
        let members: Vec<Id> = held.all(v::MEMBER).collect();
        let sets: Vec<Id> = held.all(v::SET).collect();
        let other_members = members.iter().filter(|one| !items.contains(one)).copied().collect();
        let other_sets = sets.iter().filter(|one| **one != list).copied().collect();
        let mut kept = vec![];
        for (members, sets) in [(other_members, vec![list]), (members, other_sets)] {
            if members.is_empty() || sets.is_empty() {
                continue;
            }
            let mut new = self.also_says(&held).link(v::REPLACES, membership);
            for one in members {
                new = new.link(v::MEMBER, one);
            }
            for one in sets {
                new = new.link(v::SET, one);
            }
            kept.push(new);
        }
        Ok(kept)
    }
}

fn number(position: f64) -> Content {
    #[allow(clippy::cast_possible_truncation)]
    match position.fract() == 0.0 && position.abs() < 9e15 {
        true => Content::Whole(position as i64),
        false => Content::Fraction(position),
    }
}

/// Where items go on a list.
#[derive(Clone, Copy)]
enum Spot {
    End,
    First,
    Before(Id),
    After(Id),
}

/// How far apart two numbers of this size are put. Beyond 2^53 a step of 1 is lost.
fn step(near: f64) -> f64 {
    (near.abs() * f64::EPSILON * 4.0).max(1.0)
}

/// The numbers that placing `many` items takes: those of the items, and those that others get or get anew, by where they
/// are in the order. `order` has the number of each item that the view shows and that stays where it is.
fn numbers(order: &[Option<f64>], at: usize, up_to: usize, many: usize) -> (Vec<f64>, BTreeMap<usize, f64>) {
    let mut order = order.to_vec();
    let mut others = BTreeMap::new();
    let mut last = None;
    for (index, position) in order.iter_mut().enumerate().take(up_to) {
        if position.is_none() {
            *position = Some(last.map_or(1.0, |last: f64| last + step(last)));
            others.insert(index, position.unwrap_or_default());
        }
        last = *position;
    }
    let low = at.checked_sub(1).and_then(|before| order[before]);
    let high = order.get(at).copied().flatten();
    #[allow(clippy::cast_precision_loss)]
    let count = many as f64;
    #[allow(clippy::cast_precision_loss)]
    let steps = |from: f64, step: f64| (1..=many).map(|one| from + step * one as f64).collect::<Vec<_>>();
    let new = match (low, high) {
        (None, None) => steps(0.0, 1.0),
        (None, Some(high)) => steps(high - step(high) * (count + 1.0), step(high)),
        (Some(low), None) => steps(low, step(low)),
        (Some(low), Some(high)) => {
            let between = steps(low, (high - low) / (count + 1.0));
            let fits = between.windows(2).all(|two| two[0] < two[1])
                && between.first().is_some_and(|first| low < *first)
                && between.last().is_some_and(|last| *last < high);
            match fits {
                true => between,
                // No number is left between the two, so those after get new ones.
                false => {
                    let new = steps(low, step(low));
                    let mut last = new.last().copied().unwrap_or(low);
                    for (index, position) in order.iter().enumerate().skip(at) {
                        match position {
                            Some(position) if *position <= last => {
                                last += step(last);
                                others.insert(index, last);
                            }
                            _ => break,
                        }
                    }
                    new
                }
            }
        }
    };
    (new, others)
}

/// The new datums that put items where they are asked to be, each with what they are to replace.
struct Placing {
    /// The number of each of the items, when one is recorded.
    items: Vec<Option<f64>>,
    /// Others that get a number, each with it.
    others: Vec<(Member, f64)>,
}

/// Where `many` items go. Those that are `leaving` their place are not counted there.
/// `coming_in` are the places at which the same change brings others into the view.
fn placing(
    here: &Here<'_>,
    list: Id,
    spot: Spot,
    many: usize,
    leaving: &[Id],
    coming_in: &[Option<f64>],
) -> Result<Placing, Failure> {
    let unnumbered = Placing {
        items: vec![None; many],
        others: vec![],
    };
    if matches!(spot, Spot::End) {
        return Ok(unnumbered);
    }
    let mut gone = HashSet::new();
    for one in leaving {
        gone.extend(here.ones(*one)?);
    }
    let order: Vec<(Place, Member)> = here
        .order(list)?
        .into_iter()
        .filter(|(_, member)| !gone.contains(&member.datum))
        .collect();
    let index = |anchor: Id| -> Result<usize, Failure> {
        let ones = here.ones(anchor)?;
        let found = order.iter().position(|(_, member)| ones.contains(&member.datum));
        found.ok_or_else(|| here.not_on(&[anchor], list))
    };
    let (at, up_to) = match spot {
        Spot::First | Spot::End => (0, 0),
        Spot::Before(anchor) => {
            let at = index(anchor)?;
            (at, at + 1)
        }
        Spot::After(anchor) => {
            let at = index(anchor)? + 1;
            (at, at)
        }
    };
    let mut positions: Vec<Option<f64>> = order.iter().map(|(place, _)| place.position).collect();
    if matches!(spot, Spot::First) {
        // Those get no number, and only the lowest one says before which the items go.
        positions.extend(coming_in);
        let numbered = positions.iter().flatten().copied();
        let lowest = numbered.min_by(f64::total_cmp);
        positions = positions.first().map(|_| lowest).into_iter().collect();
    }
    // With nothing there, the items come in the order in which they are recorded.
    if positions.is_empty() {
        return Ok(unnumbered);
    }
    let (new, others) = numbers(&positions, at, up_to, many);
    let is_number = new.iter().chain(others.values()).all(|one| one.is_finite());
    if !is_number || new.len() + others.len() > MOST_NUMBERED {
        let message = format!(
            "this would give more than {MOST_NUMBERED} items of {} a number. Place them first or last",
            here.names.text(list)
        );
        return Err(Failure::new("too-many-to-number", message));
    }
    Ok(Placing {
        items: new.into_iter().map(Some).collect(),
        others: others.into_iter().map(|(at, number)| (order[at].1, number)).collect(),
    })
}

/// A new thing with a name, as `datum add` makes one.
fn thing(plan: &mut Plan, name: &str) -> usize {
    let at = plan.push(NewDatum::new());
    plan.push(NewDatum {
        content: Some(Content::Text(name.into())),
        ..NewDatum::fact(Ref::New(at), v::NAME)
    });
    at
}

fn can_be_called(name: &str) -> Result<(), Failure> {
    if name.trim().is_empty() {
        return Err(Failure::new(
            "not-named",
            "a thing needs a name, and an empty text is none",
        ));
    }
    Failure::unless_free(name)
}

/// The lists that a name leads to in the view, exactly before without regard to letter case.
fn lists_called(here: &Here<'_>, name: &str) -> Result<Vec<Id>, Failure> {
    for any_case in [false, true] {
        let mut found = here.reader.by_name_as(name, any_case)?;
        found.extend(here.reader.by_alias_as(name, any_case)?);
        found.sort_unstable();
        found.dedup();
        let leads = !found.is_empty();
        let mut lists = vec![];
        for one in found {
            if here.reader.is_list(one)? {
                lists.push(one);
            }
        }
        if leads {
            return Ok(lists);
        }
    }
    Ok(vec![])
}

fn not_understood(why: &str) -> Failure {
    Failure::new("not-understood", why)
}

fn understood(asked: &AskedListChange) -> Result<(), Failure> {
    let changes = !asked.add.is_empty() || !asked.remove.is_empty() || !asked.moved.is_empty();
    if asked.list.is_some() == asked.name.is_some() {
        return Err(not_understood("name the list in `list`, or a new one in `name`"));
    }
    if asked.name.is_some() && (changes || asked.from.is_some() || asked.place.is_some()) {
        return Err(not_understood("a new list is made with nothing on it"));
    }
    if asked.name.is_none() && !asked.aliases.is_empty() {
        return Err(not_understood("`aliases` go with the `name` of a new list"));
    }
    if asked.name.is_none() && !changes {
        return Err(not_understood("`add`, `remove`, or `move` says what changes"));
    }
    if !asked.moved.is_empty() && (asked.place.is_none() || !asked.add.is_empty() || !asked.remove.is_empty()) {
        return Err(not_understood("`move` takes a `place`, and neither `add` nor `remove`"));
    }
    if asked.from.is_some() && (asked.add.is_empty() || !asked.remove.is_empty()) {
        return Err(not_understood("`from` takes `add`, and no `remove`"));
    }
    if asked.place.is_some() && asked.add.is_empty() && asked.moved.is_empty() {
        return Err(not_understood("`place` says where what `add` or `move` names goes"));
    }
    Ok(())
}

/// What a request captures, or why it is refused. The store has to be in one state meanwhile.
fn plan(store: &dyn Store, asked: &AskedListChange, now: i64) -> Result<(Plan, Settings), Failure> {
    understood(asked)?;
    let names = Names::of(store)?;
    let view = names.view(asked.view.as_deref())?.ok_or(Refusal::NoView)?;
    let settings = Settings::of(view, now);
    let reader = Reader::new(store, &settings)?;
    let here = Here {
        store,
        names,
        everybody: reader.of_everybody()?,
        unnamed: Reader::new(store, &settings)?,
        reader,
    };
    let by = asked.by.as_deref().ok_or_else(Failure::no_author)?;
    let by = person(here.names.id(by)?)?;
    let mut plan = Plan {
        capture: Capture {
            by: Some(by.into()),
            view: here.names.view_to_record_in(asked.view.as_deref())?,
            ..Capture::default()
        },
        ..Plan::default()
    };
    match &asked.name {
        Some(name) => new_list(&here, &mut plan, asked, name, &settings)?,
        None => changed(&here, &mut plan, asked)?,
    }
    Ok((plan, settings))
}

fn new_list(
    here: &Here<'_>,
    plan: &mut Plan,
    asked: &AskedListChange,
    name: &str,
    settings: &Settings,
) -> Result<(), Failure> {
    can_be_called(name)?;
    let called = lists_called(here, name)?;
    if !called.is_empty() {
        let message = format!("{name} is a list already: {}", here.names.texts(&called).join(", "));
        return Err(Failure::already(message, called));
    }
    let list = thing(plan, name);
    for alias in &asked.aliases {
        let text = plan.push(NewDatum::saying(alias.as_str()));
        plan.push(
            NewDatum::new()
                .link(v::ALIAS, Ref::New(text))
                .link(v::OF, Ref::New(list)),
        );
        plan.capture.unless.push(Unless {
            question: Question::Alias {
                alias: alias.clone(),
                any_case: true,
                but: None,
            },
            settings: settings.clone(),
        });
    }
    plan.push(NewDatum::new().link(v::TYPED, Ref::New(list)).link(v::TYPE, v::SET));
    plan.name = Some(name.into());
    Ok(())
}

/// What the list is to gain: a datum that is there, or a name for a new one.
enum Item<'t> {
    Held(Id),
    New(&'t str),
}

/// These identities, each thing once, whichever of those it is merged with is named. They stay in the order in which they
/// came.
fn once(here: &Here<'_>, texts: &[String]) -> Result<Vec<Id>, Failure> {
    let (mut seen, mut all) = (HashSet::new(), vec![]);
    for text in texts {
        let id = here.held(text)?;
        if seen.insert(here.reader.merged_into(id)?) {
            all.push(id);
        }
    }
    Ok(all)
}

/// Each item once, in the order in which they came.
fn items<'t>(here: &Here<'_>, asked: &'t [AskedItem]) -> Result<Vec<Item<'t>>, Failure> {
    let (mut held, mut new, mut items) = (HashSet::new(), HashSet::new(), vec![]);
    for one in asked {
        match one {
            AskedItem::Held(text) => {
                let id = here.held(text)?;
                if held.insert(here.reader.merged_into(id)?) {
                    items.push(Item::Held(id));
                }
            }
            AskedItem::New(one) => {
                can_be_called(&one.new)?;
                if new.insert(crate::ask::words::caseless(&one.new)) {
                    items.push(Item::New(&one.new));
                }
            }
        }
    }
    Ok(items)
}

/// Whether one of these is, or is merged with, one of those.
fn meet(here: &Here<'_>, these: &[Id], those: &[Id]) -> Result<bool, Failure> {
    for one in these {
        let ones = here.ones(*one)?;
        if those.iter().any(|other| ones.contains(other)) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn changed(here: &Here<'_>, plan: &mut Plan, asked: &AskedListChange) -> Result<(), Failure> {
    let list = here.held(asked.list.as_deref().unwrap_or_default())?;
    let from = asked.from.as_deref().map(|from| here.held(from)).transpose()?;
    if [Some(list), from].into_iter().flatten().any(Id::is_vocabulary) {
        return Err(Failure::new("not-a-list", "a word of DNA is no list"));
    }
    plan.list = Some(list);
    let removed = once(here, &asked.remove)?;
    let moved = once(here, &asked.moved)?;
    let added = items(here, &asked.add)?;
    let held: Vec<Id> = added
        .iter()
        .filter_map(|one| match one {
            Item::Held(id) => Some(*id),
            Item::New(_) => None,
        })
        .collect();
    if meet(here, &removed, &held)? {
        return Err(not_understood("one item is named both to be added and to be removed"));
    }
    if from.is_some() && held.len() != added.len() {
        return Err(not_understood("what leaves a list is named by identity"));
    }
    let spot = match &asked.place {
        None | Some(AskedPlace::Last) => Spot::End,
        Some(AskedPlace::First) => Spot::First,
        Some(AskedPlace::Before(anchor)) => Spot::Before(here.beside(anchor)?),
        Some(AskedPlace::After(anchor)) => Spot::After(here.beside(anchor)?),
    };
    if let Spot::Before(anchor) | Spot::After(anchor) = spot {
        if meet(here, &[anchor], &[&held[..], &moved].concat())? {
            return Err(not_understood("nothing is placed beside itself"));
        }
        if meet(here, &[anchor], &removed)? {
            return Err(not_understood(
                "nothing is placed beside what the same request takes off",
            ));
        }
    }

    // What has to be on the list that it leaves, or on this one.
    let (source, leaving) = match from {
        Some(from) => (from, held.clone()),
        None => (list, [&removed[..], &moved].concat()),
    };
    let mut memberships: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    let mut absent = vec![];
    for item in &leaving {
        let found = here.memberships(*item, source)?;
        if found.is_empty() {
            absent.push(*item);
        }
        memberships.insert(*item, found);
    }
    if !absent.is_empty() {
        return Err(here.not_on(&absent, source));
    }
    let mut there = vec![];
    for item in &held {
        if !here.memberships(*item, list)?.is_empty() {
            there.push(*item);
        }
    }
    // Who makes a thing with a name that another command just put there is told of that one.
    let order = here.order(list)?;
    for one in &added {
        if let Item::New(name) = one {
            let called = here.reader.by_name_as(name, true)?;
            let is_on = |one: &Id| order.iter().any(|(_, member)| member.datum == *one);
            there.extend(called.into_iter().filter(is_on));
        }
    }
    if !there.is_empty() {
        return Err(here.on_it(&there, list));
    }

    let many = added.len().max(moved.len());
    // Only what goes first has to be before those.
    let coming_in = match spot {
        Spot::First => here.coming_in(&memberships, source, list)?,
        _ => vec![],
    };
    let placing = placing(here, list, spot, many, &[&removed[..], &moved].concat(), &coming_in)?;
    let renumbered: Vec<Id> = placing.others.iter().map(|(member, _)| member.datum).collect();
    for item in &renumbered {
        memberships.insert(*item, here.memberships(*item, list)?);
    }

    // Each membership that ends, with those of its members that this takes away from the list that it lists them on.
    let mut taken: BTreeMap<(Id, Id), BTreeSet<Id>> = BTreeMap::new();
    let from_source = leaving.iter().map(|item| (item, source));
    for (item, on) in from_source.chain(renumbered.iter().map(|item| (item, list))) {
        let ones = here.ones(*item)?;
        for membership in &memberships[item] {
            taken.entry((*membership, on)).or_default().extend(&ones);
        }
    }
    // One that a new membership takes the place of is replaced, and only one that nothing does is removed.
    let replaced: HashSet<Id> = memberships
        .iter()
        .filter(|(item, _)| !removed.contains(item))
        .flat_map(|(_, all)| all.iter().copied())
        .collect();
    let named: HashSet<Id> = [&removed[..], &moved, &held, &[list], from.as_slice()]
        .concat()
        .into_iter()
        .collect();
    let comes_in = |id: Id| -> Result<bool, Failure> { Ok(!named.contains(&id) && !here.unnamed.is_shown_now(id)?) };
    let mut gone = vec![];
    for ((membership, on), items) in &taken {
        let others = here.others(*membership, items, *on)?;
        if others.is_empty() && !replaced.contains(membership) {
            gone.push(*membership);
        }
        for datum in others {
            for link in &datum.links {
                let is_listed = [v::MEMBER, v::SET].map(Ref::Held).contains(&link.role);
                match link.to {
                    Ref::Held(id) if is_listed && comes_in(id)? => drop(plan.listed_again.insert(id)),
                    _ => {}
                }
            }
            plan.push(datum);
        }
    }
    let mut ended = removed.iter().flat_map(|item| &memberships[item]);
    plan.is_all_removed = ended.all(|one| gone.contains(one));
    for membership in &gone {
        let back = Place::of(&here.datum(*membership)?);
        for (member, position) in &placing.others {
            let was = Place::of(&here.datum(member.membership)?);
            // The new membership of the other one is recorded last.
            let is_after = back.position.is_none_or(|back| back > *position);
            plan.comes_back_elsewhere |= is_after != was.order(&back).is_lt();
        }
    }
    if !gone.is_empty() {
        let removal = gone.iter().fold(NewDatum::new(), |new, one| new.link(v::REMOVES, *one));
        plan.removal = Some(plan.push(removal.link(v::STARTS_AT, Ref::Recording)));
    }
    plan.removed = removed;

    let replacing = |new: NewDatum, item: &Id| {
        let old = memberships[item].iter();
        old.fold(new, |new, one| new.link(v::REPLACES, *one))
    };
    // Those that get a number keep what else their place says.
    for (member, position) in &placing.others {
        let new = here
            .also_says(&here.datum(member.membership)?)
            .with(number(*position))
            .link(v::MEMBER, member.datum)
            .link(v::SET, list);
        plan.push(replacing(new, &member.datum));
    }
    for (at, item) in moved.iter().enumerate() {
        // What the place says beside the number stays.
        let ones = here.ones(*item)?;
        let shown = order.iter().find(|(_, member)| ones.contains(&member.datum));
        let old = match shown {
            Some((_, member)) => member.membership,
            // The view does not show it, so the first of its places counts.
            None => {
                let mut places = vec![];
                for one in &memberships[item] {
                    places.push(Place::of(&here.datum(*one)?));
                }
                places.sort_by(Place::order);
                places[0].membership
            }
        };
        let mut new = here.also_says(&here.datum(old)?);
        new.content = placing.items[at].map(number);
        let new = new.link(v::MEMBER, *item).link(v::SET, list);
        let made = plan.push(replacing(new, item));
        plan.moved.push((*item, made));
    }
    let put = |member: Ref, position: Option<f64>| {
        let new = NewDatum::new().link(v::MEMBER, member).link(v::SET, list);
        match position {
            Some(position) => new.with(number(position)),
            None => new,
        }
    };
    for (item, position) in added.iter().zip(&placing.items) {
        match item {
            Item::Held(id) if from.is_some() => {
                let made = plan.push(replacing(put((*id).into(), *position), id));
                plan.moved.push((*id, made));
            }
            Item::Held(id) => {
                let made = plan.push(put((*id).into(), *position));
                plan.added.push(((*id).into(), made));
            }
            Item::New(name) => {
                let new = Ref::New(thing(plan, name));
                let made = plan.push(put(new, *position));
                plan.added.push((new, made));
            }
        }
    }
    // What is a list stays one, also with nothing left on it.
    for one in from.into_iter().chain([list]) {
        let mut is_said = false;
        for one in here.ones(one)? {
            is_said |= here.everybody.is_said_to_be_a_list(one)?;
        }
        if !is_said {
            plan.push(NewDatum::new().link(v::TYPED, one).link(v::TYPE, v::SET));
        }
    }
    Ok(())
}

/// What a change is going to do, and nothing is recorded.
pub fn only_told(store: &dyn Store, names: &Names<'_>, asked: &AskedListChange, now: i64) -> Answer {
    let (plan, _) = plan(store, asked, now)?;
    let mut told = Map::new();
    told.insert("only_told".into(), true.into());
    let id = |one: &Ref| match one {
        Ref::Held(id) => Some(names.text(*id)),
        _ => None,
    };
    if let Some(list) = plan.list {
        told.insert("list".into(), names.text(list).into());
    }
    if let Some(name) = plan.name {
        told.insert("name".into(), name.into());
    }
    let added: Vec<Value> = plan
        .added
        .iter()
        .map(|(one, _)| json!({ "item": id(one), "new": id(one).is_none() }))
        .collect();
    let moved: Vec<String> = plan.moved.iter().map(|(one, _)| names.text(*one)).collect();
    told.insert("added".into(), added.into());
    told.insert("removed".into(), names.texts(&plan.removed).into());
    told.insert("moved".into(), moved.into());
    Ok(told.into())
}

/// Makes a list or changes what is on it, all or nothing.
pub fn change(store: &mut dyn Store, asked: &AskedListChange, now: i64) -> Answer {
    let mut planned = None;
    store.at_one_state(&mut || planned = Some(plan(&*store, asked, now)))?;
    let planned = planned.ok_or_else(|| Refusal::Trouble("the list was not looked at".into()))?;
    let (plan, settings) = planned?;
    let written = store.capture(&plan.capture, now)?;
    let store = &*store;
    let names = Names::of(store)?;
    let ids = written.ids();
    let id = |one: &Ref| match one {
        Ref::New(at) => names.text(ids[*at]),
        Ref::Held(id) => names.text(*id),
        Ref::Recording => names.text(written.recording.id),
    };
    let list = plan.list.map_or_else(|| names.text(ids[0]), |list| names.text(list));
    let mut told = json!({ "list": list });
    if let Some(name) = plan.name {
        told["name"] = name.into();
    }
    if let Some(from) = asked.from.as_deref() {
        told["from"] = from.into();
    }
    if !plan.added.is_empty() {
        let row = |(one, made): &(Ref, usize)| json!({ "item": id(one), "new": matches!(one, Ref::New(_)), "membership": names.text(ids[*made]) });
        told["added"] = plan.added.iter().map(row).collect();
    }
    if !plan.moved.is_empty() {
        let row = |(one, made): &(Id, usize)| json!({ "item": names.text(*one), "membership": names.text(ids[*made]) });
        told["moved"] = plan.moved.iter().map(row).collect();
    }
    if !plan.removed.is_empty() {
        let row = |one: &Id| json!({ "item": names.text(*one) });
        told["removed"] = plan.removed.iter().map(row).collect();
    }
    if let (Some(at), true) = (plan.removal, plan.is_all_removed) {
        told["removal"] = names.text(ids[at]).into();
        if plan.comes_back_elsewhere {
            told["comes_back_elsewhere"] = true.into();
        }
    }
    told["ids"] = names.texts(&ids).into();
    told["point"] = names.text(written.recording.id).into();
    told["at"] = moment::format(written.recording.at).into();
    let reader = Reader::new(store, &settings)?;
    let mut entered = vec![];
    for id in plan.listed_again {
        if reader.is_shown(id)? {
            entered.push(id);
        }
    }
    if !entered.is_empty() {
        told["now_in_view"] = names.texts(&entered).into();
    }
    names.with_names(told, Some(&reader), false)
}
