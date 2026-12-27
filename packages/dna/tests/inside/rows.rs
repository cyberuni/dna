//! What a store in a file keeps to find a thing in a view again, against the definition (decisions#D181, D190).

use crate::{random::Maker, world::World};
use dna::{
    ask::{inside::Keys, Holder},
    datum::{vocabulary as v, Id, Kind},
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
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
                Keys::Each { all, members } => (
                    all.iter().all(does) && (members.is_empty() || members.iter().any(does)),
                    all.iter().chain(members).map(|key| (*key, false)).collect(),
                ),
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

/// Compares the four tables with what the datums say. Gives how many rows are for history only, and how many come from a
/// replacement.
fn compare(world: &World, place: &Path, context: &str) -> (usize, usize) {
    let leads = led_to(world);
    let (mut brought, mut others, mut taken) = (BTreeMap::new(), Rows::new(), Rows::new());
    let entries: Vec<Id> = world.ids.iter().copied().filter(|id| !id.is_vocabulary()).collect();
    // What took the place of each, and whether that says itself what it is about.
    let mut replaced_by: BTreeMap<Id, Vec<(Id, bool)>> = BTreeMap::new();
    for by in &entries {
        let datum = world.store.find(*by).unwrap().unwrap();
        for old in datum.all(v::REPLACES) {
            let is_own = matches!(Keys::of(&datum), Keys::Each { .. });
            replaced_by.entry(old).or_default().push((*by, is_own));
        }
    }
    for entry in &entries {
        let recording = world.store.recording(*entry).unwrap().unwrap();
        let Some(view) = recording.view.filter(|_| recording.id != *entry) else {
            continue;
        };
        // From the entry on to each datum that took its place, with the one that says what it is about.
        let (mut open, mut seen) = (vec![(*entry, *entry)], BTreeSet::new());
        while let Some((one, said)) = open.pop() {
            if !seen.insert((one, said)) {
                continue;
            }
            if world.store.recording(one).unwrap().unwrap().view != Some(view) {
                taken.insert(vec![in_file(one), in_file(view)]);
            }
            for (thing, only) in leads.get(&said).into_iter().flatten() {
                if !thing.is_vocabulary() {
                    let row = brought
                        .entry([in_file(view), in_file(*thing), in_file(one)])
                        .or_insert(true);
                    *row &= *only;
                    others.insert(vec![in_file(*thing), in_file(view)]);
                }
            }
            for (by, is_own) in replaced_by.get(&one).into_iter().flatten() {
                open.push((*by, if *is_own { *by } else { said }));
            }
        }
    }
    let brought: Rows = brought
        .into_iter()
        .map(|(row, only)| [&row[..], &[i64::from(only)]].concat())
        .collect();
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
    let mut listed = Rows::new();
    for id in &world.ids {
        let datum = world.store.find(*id).unwrap().unwrap();
        for (list, member) in datum
            .all(v::SET)
            .flat_map(|list| datum.all(v::MEMBER).map(move |one| (list, one)))
        {
            if !member.is_vocabulary() {
                let is_saying = Keys::of(&world.store.find(member).unwrap().unwrap()).is_saying();
                listed.insert(vec![in_file(list), in_file(member), in_file(*id), is_saying.into()]);
            }
        }
    }
    let kept = rows(&file, "select list, member, membership, saying from listed");
    assert_eq!(kept, listed, "{context}");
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

/// Both stores find the same, in the same order, however much is asked for at once.
#[test]
fn both_stores_find_the_same_in_views_and_on_lists() {
    let (mut sources, mut sayings) = (0, 0);
    for seed in 1..=20 {
        let folder = tempfile::tempdir().unwrap();
        let in_file = Sqlite::open(&folder.path().join("a.dna")).unwrap();
        let mut both = [
            Maker::new(seed, Box::new(Memory::default())),
            Maker::new(seed, Box::new(in_file)),
        ];
        both.iter_mut().for_each(|maker| (0..30).for_each(|_| maker.step()));
        let [memory, file] = both.map(|maker| maker.world);
        assert_eq!(memory.ids, file.ids);
        let [memory, file] = [&memory, &file].map(|world| (&*world.store, &world.ids));
        let (memory, ids) = memory;
        let (file, _) = file;
        let ends = [Id::AFTER_ALL, ids[ids.len() / 2]];
        for (nth, id) in ids.iter().enumerate() {
            let on = memory.sayings_on(*id).unwrap();
            assert_eq!(on, file.sayings_on(*id).unwrap(), "seed {seed}");
            sayings += on.len();
            let mut views = [memory, file].map(|store| store.brought_into(*id, usize::MAX).unwrap());
            views.iter_mut().for_each(|views| views.sort_unstable());
            assert_eq!(views[0], views[1], "seed {seed}");
            assert_eq!(file.brought_into(*id, 1).unwrap().len(), views[0].len().min(1));
            for holder in [Holder::View(*id), Holder::List(*id)] {
                for (before, most) in ends.into_iter().flat_map(|end| [(end, 2), (end, usize::MAX)]) {
                    for for_history in [false, true] {
                        let newest =
                            [memory, file].map(|one| one.newest_in(holder, for_history, before, most).unwrap());
                        assert_eq!(newest[0], newest[1], "{holder:?}, seed {seed}");
                    }
                    for datum in ids.iter().skip(nth % 3).step_by(3) {
                        let for_history = nth % 2 == 0;
                        let found = [memory, file].map(|one| {
                            let found = one.sources(holder, *datum, for_history, before, most);
                            found.unwrap()
                        });
                        assert_eq!(found[0], found[1], "{datum} in {holder:?}, seed {seed}");
                        sources += found[0].len();
                    }
                }
            }
        }
    }
    assert!(sources > 1000 && sayings > 10, "{sources} {sayings}");
}

/// A store that an earlier build of this form wrote has no table of the lists. It gets it, with all that was on them.
#[test]
fn a_store_without_the_table_of_the_lists_is_given_it() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let mut maker = Maker::new(3, Box::new(Sqlite::open(&place).unwrap()));
    (0..30).for_each(|_| maker.step());
    drop(maker);
    let file = Connection::open(&place).unwrap();
    let all = "select list, member, membership, saying from listed";
    let before = rows(&file, all);
    assert!(before.len() > 5 && before.iter().any(|row| row[3] == 1));
    file.execute_batch("drop table listed").unwrap();
    drop(file);
    let store = Sqlite::open(&place).unwrap();
    assert_eq!(store.check().unwrap().problems, vec![]);
    drop(store);
    assert_eq!(rows(&Connection::open(&place).unwrap(), all), before);
}
