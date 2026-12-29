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
        shown.push(json!({
            "id": names.text(*list),
            "items": members.len().min(COUNT_TO),
            "counted_all": members.len() <= COUNT_TO,
            "recording": store.recording(*list)?.map(|by| shape::recording(names, &by)),
        }));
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
    /// Whether everything that was taken off was taken off by the removal.
    is_all_removed: bool,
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
}

impl<'a> Here<'a> {
    /// The datum that an identity names, which the store has to hold.
    fn held(&self, text: &str) -> Result<Id, Failure> {
        let id = self.names.id(text)?;
        self.reader.named(id)?;
        Ok(id)
    }

    fn datum(&self, id: Id) -> Result<Datum, Failure> {
        self.store.find(id)?.ok_or_else(|| Failure::not_held(id))
    }

    /// What makes an item a member of a list in no scope.
    fn memberships(&self, item: Id, list: Id) -> Result<Vec<Id>, Failure> {
        let named = [(Some(v::MEMBER), item), (Some(v::SET), list)];
        let part = self
            .reader
            .connecting_part(&named, false, None, None, Toward::End, EVERY)?;
        Ok(part.matches.iter().map(|one| one.datum).collect())
    }

    /// What is on a list as the view shows it, in order.
    fn order(&self, list: Id) -> Result<Vec<(Place, Member)>, Failure> {
        Ok(self.reader.members_part(list, None, None, Toward::End, EVERY)?.members)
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
        let lists = self.ones(list)?;
        // One member, or one set, is the one that is taken, whatever identity it is named by.
        let others = |all: &[Id], gone: &dyn Fn(&Id) -> bool| -> Vec<Id> {
            match all.len() {
                1 => vec![],
                _ => all.iter().filter(|one| !gone(one)).copied().collect(),
            }
        };
        let other_members = others(&members, &|one| items.contains(one));
        let other_sets = others(&sets, &|one| lists.contains(one));
        let this_list: Vec<Id> = sets.iter().filter(|one| !other_sets.contains(one)).copied().collect();
        let mut kept = vec![];
        for (members, sets) in [(other_members, this_list), (members, other_sets)] {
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

/// The numbers that placing `many` items takes: those of the items, and those that others get or get anew, by where they
/// are in the order. `order` has the number of each item that the view shows and that stays where it is.
fn numbers(order: &[Option<f64>], at: usize, up_to: usize, many: usize) -> (Vec<f64>, BTreeMap<usize, f64>) {
    let mut order = order.to_vec();
    let mut others = BTreeMap::new();
    let mut last = None;
    for (index, position) in order.iter_mut().enumerate().take(up_to) {
        if position.is_none() {
            *position = Some(last.map_or(1.0, |last: f64| last + 1.0));
            others.insert(index, position.unwrap_or_default());
        }
        last = *position;
    }
    let low = at.checked_sub(1).and_then(|before| order[before]);
    let high = order.get(at).copied().flatten();
    #[allow(clippy::cast_precision_loss)]
    let steps = |from: f64, step: f64| (1..=many).map(|one| from + step * one as f64).collect::<Vec<_>>();
    #[allow(clippy::cast_precision_loss)]
    let new = match (low, high) {
        (None, None) => steps(0.0, 1.0),
        (None, Some(high)) => steps(high - many as f64 - 1.0, 1.0),
        (Some(low), None) => steps(low, 1.0),
        (Some(low), Some(high)) => {
            let between = steps(low, (high - low) / (many as f64 + 1.0));
            let fits = between.windows(2).all(|two| two[0] < two[1])
                && between.first().is_some_and(|first| low < *first)
                && between.last().is_some_and(|last| *last < high);
            match fits {
                true => between,
                // No number is left between the two, so those after get new ones.
                false => {
                    let new = steps(low, 1.0);
                    let mut last = new.last().copied().unwrap_or(low);
                    for (index, position) in order.iter().enumerate().skip(at) {
                        match position {
                            Some(position) if *position <= last => {
                                last += 1.0;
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

/// `moving` are not counted where they are now.
fn placing(here: &Here<'_>, list: Option<Id>, spot: Spot, moving: &[Id]) -> Result<Placing, Failure> {
    let unnumbered = Placing {
        items: vec![None; moving.len()],
        others: vec![],
    };
    let (Some(list), false) = (list, matches!(spot, Spot::End)) else {
        return Ok(unnumbered);
    };
    let mut gone = HashSet::new();
    for one in moving {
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
    // With nothing there, the items come in the order in which they are recorded.
    if order.is_empty() {
        return Ok(unnumbered);
    }
    let positions: Vec<Option<f64>> = order.iter().map(|(place, _)| place.position).collect();
    let (new, others) = numbers(&positions, at, up_to, moving.len());
    if new.len() + others.len() > MOST_NUMBERED {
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
        let mut lists = vec![];
        for one in found {
            if here.reader.is_list(one)? {
                lists.push(one);
            }
        }
        if !lists.is_empty() {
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
    let here = Here {
        store,
        reader: Reader::new(store, &settings)?,
        names,
    };
    let by = asked.by.as_deref().ok_or_else(Failure::no_author)?;
    let by = person(here.names.id(by)?)?;
    let mut plan = Plan {
        capture: Capture {
            by: Some(by.into()),
            view: here.names.view_to_record_in(asked.view.as_deref())?,
            ..Capture::default()
        },
        is_all_removed: true,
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

/// Each item once, in the order in which they came.
fn items<'t>(here: &Here<'_>, asked: &'t [AskedItem]) -> Result<Vec<Item<'t>>, Failure> {
    let (mut ids, mut new, mut items) = (HashSet::new(), HashSet::new(), vec![]);
    for one in asked {
        match one {
            AskedItem::Held(text) => {
                let id = here.held(text)?;
                if ids.insert(id) {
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

fn changed(here: &Here<'_>, plan: &mut Plan, asked: &AskedListChange) -> Result<(), Failure> {
    let list = here.held(asked.list.as_deref().unwrap_or_default())?;
    plan.list = Some(list);
    let ids = |texts: &[String]| -> Result<Vec<Id>, Failure> {
        let mut all = vec![];
        for text in texts {
            let id = here.held(text)?;
            if !all.contains(&id) {
                all.push(id);
            }
        }
        Ok(all)
    };
    let from = asked.from.as_deref().map(|from| here.held(from)).transpose()?;
    let removed = ids(&asked.remove)?;
    let moved = ids(&asked.moved)?;
    let added = items(here, &asked.add)?;
    let held: Vec<Id> = added
        .iter()
        .filter_map(|one| match one {
            Item::Held(id) => Some(*id),
            Item::New(_) => None,
        })
        .collect();
    if removed.iter().any(|one| held.contains(one)) {
        return Err(not_understood("one item is named both to be added and to be removed"));
    }
    // What has to be on the list that it leaves, or on this one.
    let source = from.unwrap_or(list);
    let leaving: Vec<Id> = match from {
        Some(_) => held.clone(),
        None => removed.iter().chain(&moved).copied().collect(),
    };
    if from.is_some() && held.len() != added.len() {
        return Err(not_understood("what leaves a list is named by identity"));
    }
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
    let on_it: Vec<Id> = here.order(list)?.into_iter().map(|(_, member)| member.datum).collect();
    for one in &added {
        if let Item::New(name) = one {
            let called = here.reader.by_name_as(name, true)?;
            there.extend(called.into_iter().filter(|one| on_it.contains(one)));
        }
    }
    if !there.is_empty() {
        return Err(here.on_it(&there, list));
    }
    let spot = match &asked.place {
        None | Some(AskedPlace::Last) => Spot::End,
        Some(AskedPlace::First) => Spot::First,
        Some(AskedPlace::Before(anchor)) => Spot::Before(here.held(anchor)?),
        Some(AskedPlace::After(anchor)) => Spot::After(here.held(anchor)?),
    };
    if let Spot::Before(anchor) | Spot::After(anchor) = spot {
        if held.contains(&anchor) || moved.contains(&anchor) {
            return Err(not_understood("nothing is placed beside itself"));
        }
    }
    // What gets a place, when it is one that is there.
    let placed: Vec<Id> = match moved.is_empty() {
        true => added
            .iter()
            .map(|one| match one {
                Item::Held(id) => *id,
                // A word of DNA stands for one that is on no list yet.
                Item::New(_) => v::SET,
            })
            .collect(),
        false => moved.clone(),
    };
    let placing = placing(here, Some(list), spot, &placed)?;
    let renumbered: Vec<Id> = placing.others.iter().map(|(member, _)| member.datum).collect();
    for item in &renumbered {
        let found = here.memberships(*item, list)?;
        memberships.insert(*item, found);
    }

    // What each membership that ends or is replaced lists of these items on their list.
    let mut taken: BTreeMap<(Id, Id), BTreeSet<Id>> = BTreeMap::new();
    let mut of: Vec<(Id, Id)> = leaving.iter().map(|item| (*item, source)).collect();
    of.extend(renumbered.iter().map(|item| (*item, list)));
    for (item, on) in of {
        let ones = here.ones(item)?;
        for membership in &memberships[&item] {
            taken.entry((*membership, on)).or_default().extend(ones.iter().copied());
        }
    }
    let mut gone = vec![];
    for ((membership, on), items) in &taken {
        let others = here.others(*membership, items, *on)?;
        let is_removal = others.is_empty() && removed.iter().any(|item| memberships[item].contains(membership));
        if is_removal {
            gone.push(*membership);
        }
        if !removed.is_empty() && !others.is_empty() {
            plan.is_all_removed = false;
        }
        for datum in others {
            plan.push(datum);
        }
    }
    if !gone.is_empty() {
        let removal = gone.iter().fold(NewDatum::new(), |new, one| new.link(v::REMOVES, *one));
        plan.removal = Some(plan.push(removal.link(v::STARTS_AT, Ref::Recording)));
    }
    plan.removed = removed;

    // Those that get a number keep what else their place says.
    for (member, position) in &placing.others {
        let old = &memberships[&member.datum];
        let mut new = here
            .also_says(&here.datum(member.membership)?)
            .with(number(*position))
            .link(v::MEMBER, member.datum)
            .link(v::SET, list);
        for one in old {
            new = new.link(v::REPLACES, *one);
        }
        plan.push(new);
    }

    let put = |member: Ref, position: Option<f64>| {
        let new = NewDatum::new().link(v::MEMBER, member).link(v::SET, list);
        match position {
            Some(position) => new.with(number(position)),
            None => new,
        }
    };
    for (at, item) in moved.iter().enumerate() {
        let old = &memberships[item];
        // What the place says beside the number stays.
        let first = here.order(list)?.into_iter().find(|(_, member)| member.datum == *item);
        let first = first
            .map(|(_, member)| member.membership)
            .or_else(|| old.first().copied());
        let mut new = match first {
            Some(first) => here.also_says(&here.datum(first)?),
            None => NewDatum::new(),
        };
        new.content = placing.items[at].map(number);
        new = new.link(v::MEMBER, *item).link(v::SET, list);
        for one in old {
            new = new.link(v::REPLACES, *one);
        }
        let made = plan.push(new);
        plan.moved.push((*item, made));
    }
    for (at, item) in added.iter().enumerate() {
        let position = placing.items.get(at).copied().flatten();
        match item {
            Item::Held(id) => {
                let mut new = put((*id).into(), position);
                if from.is_some() {
                    for one in &memberships[id] {
                        new = new.link(v::REPLACES, *one);
                    }
                }
                let made = plan.push(new);
                match from {
                    Some(_) => plan.moved.push((*id, made)),
                    None => plan.added.push(((*id).into(), made)),
                }
            }
            Item::New(name) => {
                let new = Ref::New(thing(plan, name));
                let made = plan.push(put(new, position));
                plan.added.push((new, made));
            }
        }
    }
    // What is a list stays one, also with nothing left on it.
    let mut is_said = false;
    for one in here.ones(list)? {
        is_said |= here.reader.of_everybody()?.is_said_to_be_a_list(one)?;
    }
    if !is_said {
        plan.push(NewDatum::new().link(v::TYPED, list).link(v::TYPE, v::SET));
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
    }
    told["ids"] = names.texts(&ids).into();
    told["point"] = names.text(written.recording.id).into();
    told["at"] = moment::format(written.recording.at).into();
    let reader = Reader::new(store, &settings)?;
    names.with_names(told, Some(&reader), false)
}
