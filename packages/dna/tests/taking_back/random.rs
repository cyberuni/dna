//! Random stores, against two plain definitions: which datums go, by the words of R1339 and R1340, and what is read then, in a
//! store in which they were never recorded.
//!
//! `TAKEN_BACK_WORLDS=2000` tries more of them than a test run does.

use crate::world::{Dice, World};
use dna::{
    ask::{inside::Keys, *},
    capture::*,
    datum::{vocabulary as v, *},
};
use std::collections::BTreeSet;

fn worlds() -> u64 {
    std::env::var("TAKEN_BACK_WORLDS").map_or(40, |count| count.parse().unwrap())
}

fn grown(seed: u64, in_file: bool) -> World {
    let mut dice = Dice(seed * 7919 + 1);
    let mut world = World::new(in_file);
    for _ in 0..20 + dice.roll(40) {
        world.grow(&mut dice);
    }
    world
}

/// Whether it is one of these, or says something of one, however far.
fn is_about(world: &World, id: Id, these: &BTreeSet<Id>) -> bool {
    let datum = world.store.find(id).unwrap().unwrap();
    let of = TELLS_OF
        .into_iter()
        .flat_map(|role| datum.all(role).collect::<Vec<_>>());
    these.contains(&id) || of.into_iter().any(|one| is_about(world, one, these))
}

/// All that is read of a store, but of these.
fn read(world: &World, but: &BTreeSet<Id>) -> Vec<String> {
    let mut all = vec![];
    let known: Vec<Id> = [world.ada, world.ben, world.bot, world.job, world.mission, world.general]
        .into_iter()
        .chain(world.things.iter().chain(&world.lists).copied())
        .collect();
    for view in [Some(world.mission), Some(world.general), None] {
        let reader = world.reader(view);
        let everybody = world.reader(None);
        let left = |ids: Vec<Id>| -> Vec<Id> { ids.into_iter().filter(|id| !but.contains(id)).collect() };
        for id in known.iter().filter(|id| !but.contains(id)) {
            // What was removed and what only tells of it is read as nothing.
            if everybody.is_away(*id).unwrap() {
                all.push(format!("{view:?} {id} is away"));
                continue;
            }
            for state in world.reader(view).state(*id).unwrap() {
                let Reading::Facts(facts) = &state.reading else {
                    panic!()
                };
                let mut facts: Vec<Id> = facts.iter().map(|one| one.fact.id).collect();
                facts.sort_unstable();
                if !facts.is_empty() {
                    all.push(format!("{view:?} {id} {} is {facts:?}", state.field));
                }
            }
            let mut merged = everybody.merged(*id).unwrap();
            merged.sort_unstable();
            all.push(format!("{view:?} {id} is one with {merged:?}"));
            all.push(format!("{view:?} {id} is shown: {}", reader.is_shown(*id).unwrap()));
            let aliases = world.reader(view).aliased(None, Some(*id), false).unwrap();
            let aliases: Vec<_> = aliases.iter().map(|one| (&one.alias, one.of)).collect();
            all.push(format!("{view:?} {id} is also {aliases:?}"));
            if world.lists.contains(id) {
                let on = world.reader(view).members(*id).unwrap();
                let on: Vec<Id> = on[0].members.iter().map(|one| one.datum).collect();
                all.push(format!("{view:?} on {id}: {on:?}"));
            }
        }
        for id in &world.sayings {
            if !is_about(world, *id, but) && !everybody.is_gone_along(*id, &[]).unwrap() {
                let holds = everybody.stands(*id).unwrap() && everybody.removals(*id).unwrap().is_empty();
                all.push(format!("{id} holds: {holds}"));
            }
        }
        if let Some(inside) = reader.sees().unwrap() {
            all.push(format!("{view:?} says {:?}", inside.last_words().unwrap()));
            all.push(format!("{view:?} reads {:?}", reader.schema().rules()));
        }
        all.push(format!(
            "{view:?} newest {:?}",
            left(reader.newest(None, 1000).unwrap())
        ));
    }
    all
}

fn is_there(reader: &Reader<'_, dyn dna::store::Store>, id: Id) -> bool {
    reader.stands(id).unwrap() && reader.removals(id).unwrap().is_empty()
}

/// By the words of R1339 and R1340, looking at every datum of the store each time.
fn plainly(world: &World, person: Id) -> BTreeSet<Id> {
    let store = &*world.store;
    let last = store.last().unwrap().unwrap().id;
    let all: Vec<Datum> = Id::FIRST_MINTED
        .until(last.later(1))
        .map(|id| store.find(id).unwrap().unwrap())
        .collect();
    let recording = |id: Id| store.recording(id).unwrap().unwrap();
    let is_recording = |id: Id| recording(id).id == id;
    let of_person =
        |id: Id| recording(id).by == person && recording(id).view == Some(world.mission) && !is_recording(id);
    let is_thing = |id: Id| !Keys::of(&store.find(id).unwrap().unwrap()).is_saying();
    let is_own_undoing = |datum: &Datum| {
        datum.is_removal()
            && datum.all(v::REMOVES).any(|one| datum.connects(Some(v::WITHDRAWS), one))
            && datum.all(v::REMOVES).all(&of_person)
    };
    let is_of_the_view = |datum: &Datum| datum.id == world.mission || datum.connects(Some(v::TYPED), world.mission);
    let mut goes: BTreeSet<Id> = all
        .iter()
        .filter(|one| of_person(one.id) && !is_own_undoing(one) && !is_of_the_view(one))
        .map(|one| one.id)
        .collect();
    let has_recorded: BTreeSet<Id> = all
        .iter()
        .filter(|one| is_recording(one.id))
        .map(|one| recording(one.id).by)
        .collect();
    let before = world.reader(None);
    let mut kept: BTreeSet<Id> = BTreeSet::new();
    loop {
        let size = goes.len();
        let mut then = world.without(&BTreeSet::new());
        let mut removal = NewDatum::new();
        for one in &goes {
            removal = removal.link(v::REMOVES, *one).link(v::WITHDRAWS, *one);
        }
        let mut own = None;
        if !goes.is_empty() {
            own = Some(then.put(world.ada, removal));
        }
        let after = then.reader(None);
        let ended_by = |id: Id| {
            let mut by: Vec<Id> = after.corrected_by(id).unwrap();
            by.extend(after.removals(id).unwrap());
            by.into_iter().find(|by| Some(*by) != own && !goes.contains(by))
        };
        // What an unnamed one took the place of keeps what it says in a role that this one does not name (store#K64).
        let mut says: Vec<(Datum, bool)> = vec![];
        for one in all.iter().filter(|one| !is_recording(one.id)) {
            let counts = is_there(&before, one.id) || is_there(&after, one.id);
            if kept.contains(&one.id) || recording(one.id).by != person && counts {
                says.push((one.clone(), false));
                says.push((store.find(recording(one.id).id).unwrap().unwrap(), true));
            }
        }
        let ended: Vec<Id> = goes.iter().copied().filter(|id| ended_by(*id).is_some()).collect();
        for id in &ended {
            let by = store.find(ended_by(*id).unwrap()).unwrap().unwrap();
            if recording(by.id).by == person || !by.connects(Some(v::REPLACES), *id) {
                continue;
            }
            let mut rest = store.find(*id).unwrap().unwrap();
            rest.links
                .retain(|link| by.one(link.role).is_none() && link.role != v::REPLACES && is_thing(link.to));
            says.push((rest, false));
        }
        for id in goes.iter().copied().filter(|id| !ended.contains(id)) {
            let names = |(datum, is_recording): &(Datum, bool)| {
                datum.links.iter().any(|link| {
                    let is_in_view = datum.one(v::VIEW).is_some() && [v::INCLUDES, v::EXCLUDES].contains(&link.role);
                    link.to == id
                        && link.role != v::RECORDED
                        && !is_in_view
                        && (is_thing(id) || !is_recording && Keys::of(datum).all().any(|key| key == id))
                })
            };
            if says.iter().any(names) || is_thing(id) && has_recorded.contains(&id) {
                kept.insert(id);
            }
        }
        goes.retain(|id| !kept.contains(id) && !ended.contains(id));
        if goes.len() == size {
            break;
        }
    }
    goes
}

/// What goes by the plain definition, without what goes along or is kept with a thing that stays.
fn is_name_or_part(world: &World, id: Id) -> bool {
    let datum = world.store.find(id).unwrap().unwrap();
    let roles = world.store.roles(id).unwrap();
    datum.connects(Some(v::FIELD), v::NAME)
        || datum.one(v::ALIAS).is_some()
        || roles
            .iter()
            .any(|role| [v::ALIAS, v::STARTS_AT, v::ENDS_AT].contains(role))
}

/// Shows one of these stores, to see why it failed: `TAKEN_BACK_SHOW=3`.
#[test]
fn show() {
    let Ok(seed) = std::env::var("TAKEN_BACK_SHOW") else {
        return;
    };
    let world = grown(seed.parse().unwrap(), false);
    let last = world.store.last().unwrap().unwrap().id;
    let mut told = format!("ada {} ben {} bot {}\n", world.ada, world.ben, world.bot);
    for id in Id::FIRST_MINTED.until(last) {
        let datum = world.store.find(id).unwrap().unwrap();
        let recording = world.store.recording(id).unwrap().unwrap();
        if recording.id == id {
            continue;
        }
        let links: Vec<String> = datum
            .links
            .iter()
            .map(|link| format!("{} {}", link.role, link.to))
            .collect();
        let view = if recording.view == Some(world.mission) {
            ""
        } else {
            " elsewhere"
        };
        told += &format!(
            "{id} by {}{view}: {:?} {}\n",
            recording.by,
            datum.content(),
            links.join(", ")
        );
    }
    let person = [world.bot, world.ada][usize::from(std::env::var("TAKEN_BACK_ADA").is_ok())];
    panic!("{told}{:?}", world.taking_back(person));
}

#[test]
fn what_goes_is_what_the_words_say() {
    let mut named = 0;
    for seed in 0..worlds() {
        let world = grown(seed, false);
        for person in [world.bot, world.ada] {
            let taking = world.taking_back(person);
            let of =
                |ids: BTreeSet<Id>| -> Vec<Id> { ids.into_iter().filter(|id| !is_name_or_part(&world, *id)).collect() };
            let found = of(taking.names.iter().copied().collect());
            named += found.len();
            // Nobody is merged with a person in these stores but by chance, which has tests of its own.
            assert_eq!(
                found,
                of(plainly(&world, person)),
                "R1339, R1340: world {seed}, {person}"
            );
        }
    }
    assert!(named > worlds() as usize, "{named}");
}

#[test]
fn it_is_as_if_they_had_never_been_recorded_and_the_undo_brings_all_back() {
    let mut taken = 0;
    for seed in 0..worlds() {
        for in_file in [false, true] {
            let mut world = grown(seed, in_file && seed % 4 == 0);
            let taking = world.taking_back(world.bot);
            for id in &taking.names {
                let recording = world.store.recording(*id).unwrap().unwrap();
                assert_eq!(
                    (recording.by, recording.view),
                    (world.bot, Some(world.mission)),
                    "world {seed}: of nobody else"
                );
            }
            let names: BTreeSet<Id> = taking.names.iter().copied().collect();
            let before = read(&world, &BTreeSet::new());
            let Some(removal) = world.take_back(world.bot) else {
                continue;
            };
            taken += 1;
            let after = read(&world, &names);
            let never = world.without(&names);
            let plain = read(&never, &names);
            same(&after, &plain, &format!("R1341: world {seed}, without {names:?}"));
            // Something can stay by what counts now and is removed again then, so a second request can find that.
            let again = world.taking_back(world.bot).names;
            assert!(
                !again.iter().any(|id| names.contains(id)),
                "world {seed}: {again:?} again"
            );
            world.remove(world.ben, removal);
            same(
                &read(&world, &BTreeSet::new()),
                &before,
                &format!("R1132: world {seed}, undone"),
            );
        }
    }
    assert!(taken > worlds() as usize / 2, "{taken}");
}

fn same(found: &[String], expected: &[String], what: &str) {
    let missing: Vec<&String> = expected.iter().filter(|one| !found.contains(one)).collect();
    let extra: Vec<&String> = found.iter().filter(|one| !expected.contains(one)).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "{what}\n  expected {missing:#?}\n  found {extra:#?}"
    );
}
