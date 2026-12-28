//! Worlds with more in them than is read at once, and shapes that random worlds seldom have, in both stores.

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
            let is_there = |nth: usize| (nth % 2 == 1 || nth.is_multiple_of(3)) && nth % 50 != 1;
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

/// Two views include each other, and one of them is a list too, with Tom on it. He is in it by that, and the other view has
/// him from it (K73). When the other one takes him out, the crew still has him by its own word.
#[test]
fn who_is_on_a_view_is_in_it_and_in_what_includes_it() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let (crew, shift) = (world.view(Some(main)), world.view(Some(main)));
        let tom = world.thing(Some(main));
        world.say(Some(main), &[(v::SET, crew), (v::MEMBER, tom)]);
        world.check(world.now(), &[crew, shift], "the crew includes nothing");
        assert!(world.sees(crew, tom) && !world.sees(shift, tom));
        world.include(crew, shift);
        world.include(shift, crew);
        world.check(world.now(), &[crew, shift], "they include each other");
        assert!(world.sees(crew, tom) && world.sees(shift, tom));
        let out = world.exclude(shift, tom);
        world.check(world.now(), &[crew, shift], "the shift takes Tom out");
        assert!(world.sees(crew, tom) && !world.sees(shift, tom));
        world.say(Some(main), &[(v::REMOVES, out)]);
        world.exclude(crew, tom);
        world.check(world.now(), &[crew, shift], "the crew takes Tom out");
        assert!(!world.sees(crew, tom) && !world.sees(shift, tom));
    });
}

/// The same for a fact on the view, which brings in who it is about. The view takes out the fact, and has nobody by it.
#[test]
fn a_view_takes_out_what_is_on_it_for_those_that_include_it() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let (crew, mission) = (world.view(Some(main)), world.view(Some(main)));
        let [tom, job] = [0; 2].map(|_| world.thing(Some(main)));
        let fact = world.fact(Some(main), tom, job);
        world.say(Some(main), &[(v::SET, crew), (v::MEMBER, fact)]);
        world.include(mission, crew);
        world.check(world.now(), &[crew, mission], "a fact on the crew");
        assert!(world.sees(crew, tom) && world.sees(mission, tom));
        world.exclude(crew, fact);
        world.check(world.now(), &[crew, mission], "the crew takes the fact out");
        assert!(!world.sees(crew, tom) && !world.sees(mission, tom));
    });
}

/// A view gives others only itself and what is in it (K68), and so not what the datum that replaced it withdraws.
#[test]
fn what_replaced_a_view_gives_others_nothing_that_it_withdraws() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let views = [0; 3].map(|_| world.view(Some(main)));
        let [crew, shift, night] = views;
        let tom = world.thing(Some(main));
        world.say(Some(main), &[(v::REPLACES, crew), (v::WITHDRAWS, tom)]);
        world.include(crew, shift);
        world.include(shift, night);
        world.include(night, crew);
        world.check(world.now(), &views, "in a circle");
        world.exclude(shift, crew);
        world.check(world.now(), &views, "the shift takes the crew out");
        assert!(!world.inside(crew, world.now()).is_in(world.ids[tom]).unwrap());
    });
}

/// A view includes a list, and nothing else leads to the fact that is on it. The fact brings in who it is about (K68).
#[test]
fn a_fact_on_an_included_list_brings_in_who_it_is_about() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let mission = world.view(Some(main));
        let [tom, job, notes] = [0; 3].map(|_| world.thing(Some(main)));
        let fact = world.fact(Some(main), tom, job);
        world.say(Some(main), &[(v::SET, notes), (v::MEMBER, fact)]);
        world.include(mission, notes);
        world.check(world.now(), &[main, mission], "a fact on a list");
        assert!(world.sees(mission, tom) && world.sees(mission, fact));
        world.exclude(mission, fact);
        world.check(world.now(), &[main, mission], "the fact is taken out");
        assert!(!world.sees(mission, tom) && !world.sees(mission, fact));
    });
}

/// Two ways lead to the night shift. The short one takes Kim out, and the long one does not. What the long one leads to is
/// known only after the night shift was worked out, which was met first.
#[test]
fn a_long_way_still_leads_to_what_a_short_one_takes_out() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let views = [0; 5].map(|_| world.view(Some(main)));
        let [mission, crew, guests, late, night] = views;
        let kim = world.thing(None);
        let team = world.thing(None);
        world.say(None, &[(v::SET, team), (v::MEMBER, kim)]);
        world.include(mission, crew);
        world.include(mission, guests);
        world.include(crew, night);
        world.include(guests, late);
        world.include(late, night);
        world.include(night, team);
        world.exclude(crew, kim);
        world.exclude(crew, team);
        world.check(world.now(), &views, "two ways to the night shift");
        assert!(world.sees(mission, kim) && !world.sees(crew, kim));
    });
}

/// R1272: a capture adds no row of its own to a list of what is in the view. A recording that somebody included is told.
/// Each view here includes Ada too.
#[test]
fn a_recording_is_listed_only_when_something_else_leads_to_it() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let (mission, crew) = (world.view(Some(main)), world.view(Some(main)));
        let source = world.thing(Some(main));
        let made = world.capture(Some(mission), &[entry(&[]), entry(&[(v::DERIVED_FROM, source)])]);
        let [thing, note, recording] = made[..] else {
            panic!("{made:?}")
        };
        let list = |world: &World, view| world.inside(view, world.now()).newest(None, 30, 30).unwrap().found;
        let ids = |world: &World, all: &[usize]| -> Vec<Id> { all.iter().map(|at| world.ids[*at]).collect() };
        let is_in = |world: &World, view| world.inside(view, world.now()).is_in(world.ids[recording]).unwrap();
        assert_eq!(list(&world, mission), ids(&world, &[note, thing, mission, world.ada]));
        assert!(is_in(&world, mission) && world.sees(mission, recording) && !is_in(&world, crew));
        let fleet = world.view(Some(main));
        world.include(fleet, mission);
        assert_eq!(
            list(&world, fleet),
            ids(&world, &[fleet, note, thing, mission, world.ada])
        );
        assert!(is_in(&world, fleet));
        world.include(crew, recording);
        assert_eq!(list(&world, crew), ids(&world, &[recording, crew, world.ada]));
        assert!(is_in(&world, crew));
        world.include(mission, recording);
        assert_eq!(
            list(&world, mission),
            ids(&world, &[recording, note, thing, mission, world.ada])
        );
        world.check(world.now(), &[mission, crew], "an included recording");
    });
}

/// A note on an included list was replaced by a fact about Tom, and the fact was withdrawn. Only the story knows Tom.
#[test]
fn a_replacement_that_was_withdrawn_is_history_for_who_is_on_a_list() {
    in_both_stores(|mut world| {
        let main = world.view(None);
        let mission = world.view(Some(main));
        let [tom, job, notes, note] = [0; 4].map(|_| world.thing(Some(main)));
        world.say(Some(main), &[(v::SET, notes), (v::MEMBER, note)]);
        world.include(mission, notes);
        let fact = world.say(Some(main), &[(v::REPLACES, note), (v::SUBJECT, tom), (v::FIELD, job)]);
        world.say(Some(main), &[(v::WITHDRAWS, fact)]);
        let history = Moment {
            for_history: true,
            ..world.now()
        };
        world.check(world.now(), &[mission], "now");
        world.check(history, &[mission], "for history");
        assert!(!world.sees(mission, tom) && world.sees_at(history, mission, tom));
    });
}

/// Tom, or a fact about Tom, is merged with a note that is on an included list, in either direction. They are one, so the list
/// brings in all that each of them does (K68, K69).
#[test]
fn what_was_merged_with_a_member_comes_with_it() {
    for is_fact in [false, true] {
        for is_into in [false, true] {
            in_both_stores(|mut world| {
                let main = world.view(None);
                let mission = world.view(Some(main));
                let [tom, job, notes, note] = [0; 4].map(|_| world.thing(Some(main)));
                let other = if is_fact { world.fact(Some(main), tom, job) } else { tom };
                world.say(Some(main), &[(v::SET, notes), (v::MEMBER, note)]);
                world.include(mission, notes);
                assert!(!world.sees(mission, tom));
                let (gone, stays) = if is_into { (other, note) } else { (note, other) };
                world.say(Some(main), &[(v::DUPLICATE, gone), (v::OF, stays)]);
                world.check(world.now(), &[mission], "merged");
                assert!(world.sees(mission, tom) && world.sees(mission, other));
            });
        }
    }
}
