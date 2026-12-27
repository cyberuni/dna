//! What a store in a file keeps to find a thing in a view again, against the definition (decisions#D181).

use crate::{
    random::Maker,
    world::{Entry, To, World},
};
use dna::{
    ask::inside::{brings_in, Keys, Whole},
    capture::{Capture, NewDatum, NewView, Who, Written},
    datum::{vocabulary as v, Id, Kind, Link},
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

/// K64. What a datum says, for each way back to something that replaced nothing.
fn says(world: &World, id: Id) -> BTreeSet<Vec<(Id, Id)>> {
    let datum = world.store.find(id).unwrap().unwrap();
    let old: Vec<Id> = datum.all(v::REPLACES).collect();
    if old.is_empty() {
        let mut own: Vec<_> = datum.links.iter().map(|link| (link.role, link.to)).collect();
        if Keys::of(&datum) == Keys::None {
            own.push((v::REPLACES, id));
        }
        return BTreeSet::from([own]);
    }
    old.into_iter()
        .flat_map(|one| after(world, id, says(world, one)))
        .collect()
}

/// The same, only for the ways that lead through this entry.
fn says_for(world: &World, id: Id, entry: Id) -> BTreeSet<Vec<(Id, Id)>> {
    if id == entry {
        return says(world, id);
    }
    let old: Vec<Id> = world.store.find(id).unwrap().unwrap().all(v::REPLACES).collect();
    old.into_iter()
        .flat_map(|one| after(world, id, says_for(world, one, entry)))
        .collect()
}

/// What each of these says, but in each role in which the datum names something itself, that.
fn after(world: &World, id: Id, before: BTreeSet<Vec<(Id, Id)>>) -> BTreeSet<Vec<(Id, Id)>> {
    let datum = world.store.find(id).unwrap().unwrap();
    let own = || datum.links.iter().filter(|link| link.role != v::REPLACES);
    let mut all = BTreeSet::new();
    for mut links in before {
        links.retain(|(role, _)| own().all(|link| link.role != *role));
        links.extend(own().map(|link| (link.role, link.to)));
        all.insert(links);
    }
    all
}

/// The things to which something leads that names these, each with whether that is only for history.
fn by_links(leads: &BTreeMap<Id, BTreeMap<Id, bool>>, links: &[(Id, Id)]) -> BTreeMap<Id, bool> {
    let links: Vec<Link> = links.iter().map(|(role, to)| Link { role: *role, to: *to }).collect();
    let of = |key: &Id| match key.is_vocabulary() {
        true => BTreeMap::from([(*key, false)]),
        false => leads.get(key).cloned().unwrap_or_default(),
    };
    let does = |key: &Id| !of(key).is_empty();
    let (rest, named): (bool, Vec<(Id, bool)>) = match Keys::among(&links) {
        Keys::None => (false, vec![]),
        Keys::Each { all, members } => (
            all.iter().all(does) && (members.is_empty() || members.iter().any(does)),
            all.into_iter().chain(members).map(|key| (key, false)).collect(),
        ),
        Keys::Any { upheld, taken_back } => (
            true,
            [(upheld, false), (taken_back, true)]
                .into_iter()
                .flat_map(|(keys, back)| keys.into_iter().map(move |key| (key, back)))
                .collect(),
        ),
    };
    let mut all = BTreeMap::new();
    for (key, back) in named.into_iter().filter(|_| rest) {
        for (thing, only) in of(&key) {
            *all.entry(thing).or_insert(true) &= only || back;
        }
    }
    all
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

/// Compares the rows of each view with what `ask::inside` brings into it now, and for a question for history. The rows leave
/// out words, and that a recording is in its own view.
fn as_the_functions_have_it(world: &World, brought: &Rows, context: &str) {
    let told = world.told(world.now());
    let mut entries: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
    for id in world.ids.iter().filter(|id| !id.is_vocabulary()) {
        if let Some(view) = world.store.recording(*id).unwrap().unwrap().view {
            entries.entry(view).or_default().push(*id);
        }
    }
    let by_number: BTreeMap<i64, Id> = world.ids.iter().map(|id| (in_file(*id), *id)).collect();
    for (view, entries) in entries {
        for for_history in [false, true] {
            let stands = |id: Id| for_history || told.stands(id).unwrap();
            let mut defined = BTreeSet::new();
            let mut kept = BTreeSet::new();
            for entry in &entries {
                let things = brings_in(&told, &BTreeSet::from([*entry]), for_history, false).unwrap();
                defined.extend(things.into_iter().filter(|thing| !thing.is_vocabulary()));
                let is_recording = world.store.recording(*entry).unwrap().unwrap().id == *entry;
                kept.extend((is_recording && stands(*entry)).then_some(*entry));
            }
            for row in brought.iter().filter(|row| row[0] == in_file(view)) {
                if (for_history || row[3] == 0) && stands(by_number[&row[2]]) {
                    kept.insert(by_number[&row[1]]);
                }
            }
            assert_eq!(kept, defined, "K64: view {view}, for history {for_history}\n{context}");
        }
    }
}

/// Compares the two tables with what the datums say. Gives how many rows are for history only, and how many entries are in the
/// view of another one that they replaced.
fn compare(world: &World, place: &Path, context: &str) -> (usize, usize) {
    let leads = led_to(world);
    let (mut brought, mut others, mut taken) = (BTreeMap::new(), Rows::new(), BTreeSet::new());
    let entries: Vec<Id> = world.ids.iter().copied().filter(|id| !id.is_vocabulary()).collect();
    for entry in &entries {
        let recording = world.store.recording(*entry).unwrap().unwrap();
        let Some(view) = recording.view else { continue };
        for id in entries.iter().filter(|id| *id >= entry) {
            // That a recording is in its own view is told by the recording.
            if recording.id == *id {
                continue;
            }
            for links in says_for(world, *id, *entry) {
                if world.store.recording(*id).unwrap().unwrap().view != Some(view) {
                    taken.insert((*id, view));
                }
                for (thing, only) in by_links(&leads, &links) {
                    if !thing.is_vocabulary() {
                        let row = brought
                            .entry([in_file(view), in_file(thing), in_file(*id)])
                            .or_insert(true);
                        *row &= only;
                        others.insert(vec![in_file(thing), in_file(view)]);
                    }
                }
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
    assert_eq!(world.store.check().unwrap().problems, vec![], "copy#R725: {context}");
    as_the_functions_have_it(world, &brought, context);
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

const NOW: i64 = 1_800_000_000_000;

/// A store with one view, that view, and the person who made it.
fn a_store(place: &Path) -> (Sqlite, Id, Id) {
    let mut store = Sqlite::open(place).unwrap();
    let view = NewView {
        name: "main".into(),
        by: Some(Who::Named("Ada".into())),
        include: vec![Who::Named("Ada".into())],
        ..Default::default()
    };
    let made = store.capture(&view.capture(&store).unwrap(), NOW).unwrap();
    let main = made.recording.view.unwrap();
    (store, main, made.recording.by)
}

fn recorded(store: &mut Sqlite, by: Id, view: Id, datums: Vec<NewDatum>) -> Written {
    let capture = Capture {
        datums,
        by: Some(by.into()),
        view: Some(view),
        ..Default::default()
    };
    store.capture(&capture, NOW).unwrap()
}

#[test]
fn a_fact_about_the_recording_of_an_import_has_one_row() {
    // K64: a recording is a thing, and what it recorded is only named.
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let (mut store, main, me) = a_store(&place);
    let rows_of = NewDatum::saying("rows of the import");
    let datums = (0..100)
        .map(|at| NewDatum::saying(format!("{at}").as_str()))
        .chain([rows_of]);
    let made = recorded(&mut store, me, main, datums.collect());
    let (recording, field) = (made.recording.id, made.ids()[100]);
    let fact = NewDatum::saying(100i64)
        .link(v::SUBJECT, recording)
        .link(v::FIELD, field);
    let fact = recorded(&mut store, me, main, vec![fact]).ids()[0];
    let file = Connection::open(&place).unwrap();
    let sql = format!(
        "select datum from brought where source = {} order by datum",
        in_file(fact)
    );
    assert_eq!(
        rows(&file, &sql),
        Rows::from([vec![in_file(recording)], vec![in_file(field)]])
    );
    assert_eq!(store.check().unwrap().problems, vec![]);
}

/// K64: each way on which something was replaced counts. Here datums of every kind replace several others, of which some are
/// only about each other, so there are many ways of many shapes.
#[test]
fn the_rows_are_right_where_many_replace_several() {
    let roles = [
        v::SET,
        v::MEMBER,
        v::MEMBER,
        v::OF,
        v::ALIAS,
        v::DUPLICATE,
        v::TYPED,
        v::CONFIRMS,
        v::WITHDRAWS,
        v::REMOVES,
    ];
    let (mut taken, mut made_in_all) = (0, 0);
    let most = std::env::var("VIEW_WORLDS").ok().and_then(|most| most.parse().ok());
    for seed in 1..=most.unwrap_or(60_u64) {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("a.dna");
        let mut world = World::new(Box::new(Sqlite::open(&place).unwrap()));
        let mut state = seed;
        let mut roll = |most: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 33) as usize % most
        };
        let main = world.view(None);
        let views = [main, world.view(Some(main))];
        let mut said = vec![];
        let mut others: Vec<usize> = (0..4).map(|_| world.thing(Some(views[0]))).collect();
        // Two that are only about each other lead nowhere.
        let circle = [1, 0].map(|other| Entry {
            date: None,
            links: vec![(v::CONFIRMS, To::New(other))],
        });
        others.extend(world.capture(Some(views[0]), &circle));
        for _ in 0..16 {
            let mut links = vec![];
            for _ in 0..roll(4).min(said.len()) {
                links.push((v::REPLACES, To::There(said[said.len() - 1 - roll(said.len().min(5))])));
            }
            for _ in 0..roll(3) + usize::from(links.is_empty()) {
                links.push((roles[roll(roles.len())], To::There(others[roll(others.len())])));
            }
            let entries = [Entry { date: None, links }];
            if let Some(made) = world.try_capture(Some(views[roll(2)]), world.ada, &entries) {
                said.push(made[0]);
                made_in_all += 1;
            }
        }
        taken += compare(&world, &place, &format!("seed {seed}")).1;
    }
    assert!(taken > 100 && made_in_all > 500, "{taken} {made_in_all}");
}

/// F310: ten datums replace the same one, each naming something else, and one replaces those ten, again and again. There are
/// ten times as many ways after each round.
#[test]
fn what_is_kept_of_many_ways_grows_only_with_what_was_replaced() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let (mut store, main, me) = a_store(&place);
    let roles = [
        v::SET,
        v::MEMBER,
        v::OF,
        v::ALIAS,
        v::DUPLICATE,
        v::TYPED,
        v::CONFIRMS,
        v::WITHDRAWS,
        v::REMOVES,
        v::FIELD,
    ];
    let thing = |text: &str| NewDatum::saying(text);
    let things = recorded(&mut store, me, main, (0..10).map(|_| thing("x")).collect()).ids();
    let mut last = things[0];
    let began = std::time::Instant::now();
    for _ in 0..20 {
        let ten: Vec<Id> = roles
            .iter()
            .zip(&things)
            .flat_map(|(role, to)| {
                let one = NewDatum::new().link(v::REPLACES, last).link(*role, *to);
                recorded(&mut store, me, main, vec![one]).ids()
            })
            .collect();
        let one = ten.iter().fold(NewDatum::new(), |one, old| one.link(v::REPLACES, *old));
        last = recorded(&mut store, me, main, vec![one]).ids()[0];
    }
    assert_eq!(store.check().unwrap().problems, vec![]);
    assert!(began.elapsed().as_secs() < 30, "{:?}", began.elapsed());
}
