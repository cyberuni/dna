//! What a store in a file keeps to find a thing in a view again, against the definition (decisions#D181).

use crate::{random::Maker, world::World};
use dna::{
    ask::inside::Keys,
    datum::{Id, Kind},
    sqlite::Sqlite,
};
use rusqlite::Connection;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

fn in_file(id: Id) -> i64 {
    match id.kind() {
        Kind::Word(word) => -i64::from(word.number()),
        Kind::Minted(number) => number.try_into().unwrap(),
    }
}

/// The things that each datum leads to, each with whether that is only for history. It goes over all datums until nothing
/// grows any more, so it says the definition again and shares only `Keys` with the program.
fn led_to(world: &World) -> BTreeMap<Id, BTreeMap<Id, bool>> {
    let keys: BTreeMap<Id, Keys> = world
        .ids
        .iter()
        .map(|id| (*id, Keys::of(&world.store.find(*id).unwrap().unwrap())))
        .collect();
    let mut rests: BTreeSet<Id> = BTreeSet::new();
    let mut leads: BTreeMap<Id, BTreeMap<Id, bool>> = BTreeMap::new();
    loop {
        let before = (rests.len(), leads.clone());
        for (id, of) in &keys {
            let does = |key: &Id| rests.contains(key) || key.is_vocabulary();
            let (rest, named): (bool, Vec<(Id, bool)>) = match of {
                Keys::None => (true, vec![]),
                Keys::Each(all) => (all.iter().all(does), all.iter().map(|key| (*key, false)).collect()),
                Keys::Any { upheld, taken_back } => (
                    upheld.iter().chain(taken_back).any(does),
                    upheld
                        .iter()
                        .map(|key| (*key, false))
                        .chain(taken_back.iter().map(|key| (*key, true)))
                        .collect(),
                ),
            };
            if !rest {
                continue;
            }
            rests.insert(*id);
            let mut all = BTreeMap::new();
            if *of == Keys::None {
                all.insert(*id, false);
            }
            for (key, back) in named {
                let own = BTreeMap::from([(key, false)]);
                let of_key = if key.is_vocabulary() {
                    Some(&own)
                } else {
                    leads.get(&key)
                };
                for (thing, only) in of_key.into_iter().flatten() {
                    let only = *only || back;
                    all.entry(*thing).and_modify(|known| *known &= only).or_insert(only);
                }
            }
            leads.insert(*id, all);
        }
        if before == (rests.len(), leads.clone()) {
            return leads;
        }
    }
}

type Rows = BTreeSet<Vec<i64>>;

fn rows(file: &Connection, sql: &str) -> Rows {
    let mut find = file.prepare(sql).unwrap();
    let count = find.column_count();
    let found = find.query_map([], |row| {
        (0..count).map(|at| row.get(at)).collect::<Result<Vec<i64>, _>>()
    });
    found.unwrap().collect::<Result<_, _>>().unwrap()
}

/// Compares the three tables with what the datums say. Gives how many rows are for history only, and how many come from a
/// replacement.
fn compare(world: &World, place: &Path, context: &str) -> (usize, usize) {
    let leads = led_to(world);
    let (mut brought, mut others, mut taken) = (Rows::new(), Rows::new(), Rows::new());
    let mut views_of: BTreeMap<Id, BTreeSet<Id>> = BTreeMap::new();
    let mut entries: Vec<Id> = world.ids.iter().copied().filter(|id| !id.is_vocabulary()).collect();
    entries.sort_unstable();
    for entry in entries {
        let recording = world.store.recording(entry).unwrap().unwrap();
        if recording.id == entry {
            continue;
        }
        let datum = world.store.find(entry).unwrap().unwrap();
        let mut views: BTreeSet<Id> = recording.view.into_iter().collect();
        for replaced in datum.all(dna::datum::vocabulary::REPLACES) {
            views.extend(views_of.get(&replaced).into_iter().flatten());
        }
        for view in &views {
            if Some(*view) != recording.view {
                taken.insert(vec![in_file(entry), in_file(*view)]);
            }
            for (thing, only) in leads.get(&entry).into_iter().flatten() {
                if !thing.is_vocabulary() {
                    brought.insert(vec![in_file(*view), in_file(*thing), in_file(entry), i64::from(*only)]);
                    others.insert(vec![in_file(*thing), in_file(*view)]);
                }
            }
        }
        views_of.insert(entry, views);
    }
    let file = Connection::open(place).unwrap();
    assert_eq!(
        rows(&file, "select view, datum, source, history from brought"),
        brought,
        "{context}"
    );
    assert_eq!(
        rows(&file, "select datum, view from brought_other"),
        others,
        "{context}"
    );
    assert_eq!(rows(&file, "select datum, view from taken_over"), taken, "{context}");
    assert_eq!(world.store.check().unwrap().problems, vec![], "copy#R725: {context}");
    (brought.iter().filter(|row| row[3] == 1).count(), taken.len())
}

#[test]
fn the_rows_are_what_the_definition_says_on_random_worlds() {
    let most = std::env::var("VIEW_WORLDS").ok().and_then(|most| most.parse().ok());
    let (mut only_history, mut taken) = (0, 0);
    for seed in 1..=most.unwrap_or(60_u64) {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("a.dna");
        let mut maker = Maker::new(seed, Box::new(Sqlite::open(&place).unwrap()));
        for _ in 0..30 {
            maker.step();
        }
        let context = format!("seed {seed}\n{}", maker.said.join("\n"));
        let met = compare(&maker.world, &place, &context);
        only_history += met.0;
        taken += met.1;
    }
    assert!(only_history > 10 && taken > 10, "{only_history} {taken}");
}
