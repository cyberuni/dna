//! Worlds with more in them than is read at once, in both stores.

use crate::{
    model::Moment,
    world::{entry, World},
};
use dna::{
    datum::{vocabulary as v, Id},
    memory::Memory,
    sqlite::Sqlite,
    store::Store,
};
use std::collections::BTreeSet;

fn in_both_stores(check: impl Fn(World)) {
    let folder = tempfile::tempdir().unwrap();
    let in_file: Box<dyn Store> = Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap());
    check(World::new(Box::new(Memory::default())));
    check(World::new(in_file));
}

/// A view and a list are read in parts, and every part goes on where the last one ended.
#[test]
fn all_of_a_long_view_and_a_long_list_is_given_once_and_in_order() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let (mission, channel) = (world.view(Some(main)), world.view(Some(main)));
        let list = world.thing(Some(main));
        world.include(mission, channel);
        world.include(mission, list);
        // Some are in two of the three, and some in none.
        let mut things = vec![];
        for nth in 0..400 {
            let thing = world.thing(Some([main, channel][nth % 2]));
            if nth % 3 == 0 {
                world.say(Some(main), &[(v::SET, list), (v::MEMBER, thing)]);
            }
            if nth % 50 == 1 {
                world.exclude(mission, thing);
            }
            things.push((nth, thing));
        }
        let expected = |until: usize| -> Vec<Id> {
            let is_there = |nth: usize| (nth % 2 == 1 || nth % 3 == 0) && nth % 50 != 1;
            let there = things
                .iter()
                .rev()
                .filter(|(nth, thing)| *thing < until && is_there(*nth));
            there.map(|(_, thing)| world.ids[*thing]).collect()
        };
        let ids: BTreeSet<Id> = things.iter().map(|(_, thing)| world.ids[*thing]).collect();
        let of_these = |found: &[Id]| -> Vec<Id> { found.iter().filter(|id| ids.contains(id)).copied().collect() };
        let now = world.now();
        let inside = world.inside(mission, now);
        let all = inside.newest(None, usize::MAX, usize::MAX).unwrap().found;
        assert_eq!(of_these(&all), expected(usize::MAX));
        assert!(expected(usize::MAX).len() > 250);
        for id in &ids {
            assert_eq!(inside.is_in(*id).unwrap(), all.contains(id));
        }
        let (mut parts, mut before): (Vec<Id>, _) = (vec![], None);
        for _ in 0..all.len() / 90 + 1 {
            let part = inside.newest(before, 90, usize::MAX).unwrap().found;
            before = part.last().copied();
            parts.extend(part);
        }
        assert_eq!(parts, all);

        // The same as of an earlier point, by its last capture.
        let half = Moment {
            capture: now.capture / 2,
            ..now
        };
        let until = world
            .model
            .all
            .iter()
            .position(|one| one.capture > half.capture)
            .unwrap();
        let then = world
            .inside(mission, half)
            .newest(None, usize::MAX, usize::MAX)
            .unwrap()
            .found;
        // Somebody can have been put on the list, or taken out, one capture later.
        let (then, expected) = (of_these(&then), expected(until));
        assert_eq!(then[1..], expected[expected.len() + 1 - then.len()..]);
        assert!(then.len() > 100);
    });
}

/// However many of the newest entries about a thing no longer hold, an older one that does is found (K64).
#[test]
fn a_thing_is_in_a_view_by_the_oldest_of_many_entries() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let channel = world.view(Some(main));
        let (tom, field) = (world.thing(Some(main)), world.thing(Some(main)));
        let first = world.fact(Some(channel), tom, field);
        let about = entry(&[(v::SUBJECT, tom), (v::FIELD, field)]);
        let later = world.capture(Some(channel), &vec![about; 100]);
        let later = &later[..100];
        let taken_back: Vec<_> = later[..50].iter().map(|at| (v::WITHDRAWS, *at)).collect();
        world.say(Some(main), &taken_back);
        let removed: Vec<_> = later[50..].iter().map(|at| (v::REMOVES, *at)).collect();
        world.say(Some(main), &removed);
        assert!(world.sees(channel, tom));
        world.check(world.now(), &[channel], "the first holds");
        world.say(Some(main), &[(v::REMOVES, first)]);
        assert!(!world.sees(channel, tom));
        world.check(world.now(), &[channel], "none holds");
    });
}
