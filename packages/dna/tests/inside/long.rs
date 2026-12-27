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
        for nth in 0..400 {
            let thing = world.thing(Some([main, channel][nth % 2]));
            if nth % 3 == 0 {
                world.say(Some(main), &[(v::SET, list), (v::MEMBER, thing)]);
            }
            if nth % 50 == 1 {
                world.exclude(mission, thing);
            }
        }
        let now = world.now();
        world.check(now, &[mission, channel, main], "a long view");
        let half = Moment {
            capture: now.capture / 2,
            ..now
        };
        world.check(half, &[mission, channel, main], "half of a long view");

        let inside = world.inside(mission, now);
        let all = inside.newest(None, usize::MAX, usize::MAX).unwrap().found;
        assert!(all.len() > 250);
        let (mut parts, mut before): (Vec<Id>, _) = (vec![], None);
        while let Some(last) = {
            let part = inside.newest(before, 90, usize::MAX).unwrap().found;
            before = part.last().copied();
            parts.extend(part);
            before
        } {
            assert!(all.contains(&last));
        }
        assert_eq!(parts, all);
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
