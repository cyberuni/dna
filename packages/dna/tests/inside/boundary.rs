//! Where a view ends: what is in it, what is only named there, and what goes when a list or a view is taken out (K65, K66, K70).

use crate::world::{entry, World};
use dna::{
    ask::inside::is_seen,
    datum::{vocabulary as v, Id},
    memory::Memory,
};
use std::{sync::mpsc, thread, time::Duration};

/// A store with the view `main`, and more views that are recorded there.
pub fn views<const COUNT: usize>() -> (World, usize, [usize; COUNT]) {
    let mut world = World::new(Box::new(Memory::default()));
    let main = world.view(None);
    let views = [(); COUNT].map(|()| world.view(Some(main)));
    (world, main, views)
}

pub fn is(thing: usize, field: usize, value: usize) -> [(Id, usize); 3] {
    [(v::SUBJECT, thing), (v::FIELD, field), (v::VALUE, value)]
}

pub fn sees_all(world: &World, view: usize, seen: &[usize], not_seen: &[usize]) {
    for at in seen {
        assert!(world.sees(view, *at), "{at} is seen in {view}");
    }
    for at in not_seen {
        assert!(!world.sees(view, *at), "{at} is not seen in {view}");
    }
}

/// K65, K66: Ada is a nurse. The mission has Ada and the field, and only names the value.
#[test]
fn a_value_is_named_and_is_not_in_the_view() {
    let (mut world, main, [mission]) = views();
    let ada = world.ada;
    let [job, nurse, needs, licence, ben] = [(); 5].map(|()| world.thing(Some(main)));
    let of_ada = world.say(Some(main), &is(ada, job, nurse));
    let of_ben = world.say(Some(main), &is(ben, job, nurse));
    let of_nurse = world.say(Some(main), &is(nurse, needs, licence));
    for what in [ada, job, needs] {
        world.include(mission, what);
    }
    sees_all(
        &world,
        mission,
        &[ada, of_ada],
        &[nurse, of_nurse, licence, ben, of_ben],
    );
    // Somebody records something about it there, and withdraws that.
    let here = world.say(Some(mission), &is(nurse, needs, ben));
    sees_all(&world, mission, &[nurse, of_nurse], &[licence, ben, of_ben]);
    world.say(Some(mission), &[(v::WITHDRAWS, here)]);
    sees_all(&world, mission, &[of_ada], &[nurse, of_nurse]);
    world.include(mission, nurse);
    sees_all(&world, mission, &[nurse, of_nurse], &[licence, ben, of_ben]);
    // A task of the mission is given to Ben.
    let (task, assignee) = (world.thing(Some(mission)), world.thing(Some(main)));
    let to_ben = world.say(Some(mission), &is(task, assignee, ben));
    sees_all(&world, mission, &[task, to_ben], &[ben, of_ben]);
}

/// K64, K66: Rex records in the mission that Tom is late, Ada comments on that, and the fact is removed.
#[test]
fn a_comment_keeps_what_it_is_about_only_where_it_was_made() {
    for in_mission in [true, false] {
        let (mut world, main, [mission]) = views();
        let [tom, status, late, note] = [(); 4].map(|()| world.thing(Some(main)));
        let fact = world.say(Some(mission), &is(tom, status, late));
        let comment = world.fact(Some(if in_mission { mission } else { main }), fact, note);
        world.include(mission, note);
        sees_all(&world, mission, &[tom, fact, comment], &[]);
        world.say(Some(mission), &[(v::REMOVES, fact)]);
        let all = [tom, fact, comment];
        match in_mission {
            true => sees_all(&world, mission, &all, &[]),
            false => sees_all(&world, mission, &[], &all),
        }
        world.say(Some(mission), &[(v::WITHDRAWS, comment)]);
        sees_all(&world, mission, &[], &all);
    }
}

/// K70: a list is taken out of the mission, which had it by itself or through the crew. Who came with it goes with it.
#[test]
fn what_came_in_through_a_list_goes_with_it() {
    for is_direct in [true, false] {
        let (mut world, main, [mission, crew]) = views();
        let [bots, rex, bolt] = [(); 3].map(|()| world.thing(Some(main)));
        let on = world.say(Some(main), &[(v::SET, bots), (v::MEMBER, rex)]);
        world.say(Some(main), &[(v::SET, bots), (v::MEMBER, bolt)]);
        world.include(if is_direct { mission } else { crew }, bots);
        if !is_direct {
            world.include(mission, crew);
        }
        sees_all(&world, mission, &[bots, rex, bolt, on], &[]);
        world.exclude(mission, bots);
        sees_all(&world, mission, &[], &[bots, rex, bolt, on]);
        if !is_direct {
            sees_all(&world, crew, &[bots, rex, bolt, on], &[]);
        }
        // Who has another reason to be there stays.
        let message = world.try_capture(Some(mission), rex, &[entry(&[])]).unwrap()[0];
        sees_all(&world, mission, &[message], &[rex]);
        world.include(mission, bolt);
        sees_all(&world, mission, &[bolt], &[bots, rex]);
        world.include(mission, bots);
        sees_all(&world, mission, &[bots, rex, bolt, on], &[]);
    }
}

/// K64, K65: a membership that was recorded in the mission is about its member, so that one does not go with the list.
#[test]
fn who_was_put_on_the_list_in_the_view_itself_stays() {
    for there in [0, 1] {
        let (mut world, main, all) = views::<2>();
        let [mission, crew] = all;
        let [bots, rex, bolt] = [(); 3].map(|()| world.thing(Some(main)));
        let on = world.say(Some(all[there]), &[(v::SET, bots), (v::MEMBER, rex)]);
        world.say(Some(main), &[(v::SET, bots), (v::MEMBER, bolt)]);
        world.include(crew, bots);
        world.include(mission, crew);
        world.exclude(mission, bots);
        sees_all(&world, mission, &[rex], &[bots, bolt, on]);
    }
}

/// K70: the crew and the guests both have the list through another view, and only the crew took it out.
#[test]
fn a_list_can_still_come_in_through_another_view() {
    let (mut world, main, [mission, crew, guests, base]) = views();
    let (bots, rex) = (world.thing(Some(main)), world.thing(Some(main)));
    world.say(Some(main), &[(v::SET, bots), (v::MEMBER, rex)]);
    world.include(base, bots);
    for one in [crew, guests] {
        world.include(one, base);
        world.include(mission, one);
    }
    world.exclude(crew, bots);
    sees_all(&world, crew, &[], &[bots, rex]);
    sees_all(&world, mission, &[bots, rex], &[]);
    // Rex is on two lists, and one of them goes.
    let cooks = world.thing(Some(main));
    world.say(Some(main), &[(v::SET, cooks), (v::MEMBER, rex)]);
    world.include(base, cooks);
    sees_all(&world, crew, &[cooks, rex], &[bots]);
}

/// K70: one list goes out here and another there, so no way is left for Rex, who is on both.
#[test]
fn each_way_is_looked_at_for_what_it_came_through() {
    let (mut world, main, [mission, crew, base]) = views();
    let [bots, cooks, rex] = [(); 3].map(|()| world.thing(Some(main)));
    for list in [bots, cooks] {
        world.say(Some(main), &[(v::SET, list), (v::MEMBER, rex)]);
        world.include(base, list);
    }
    world.include(crew, base);
    world.include(mission, crew);
    world.exclude(crew, bots);
    sees_all(&world, mission, &[cooks, rex], &[bots]);
    world.exclude(mission, cooks);
    sees_all(&world, mission, &[], &[bots, cooks, rex]);
    sees_all(&world, crew, &[rex], &[bots]);
}

/// R1210: the mission has the crew, the crew has the night shift, and that has the guests. The mission takes out the night
/// shift.
#[test]
fn what_came_only_through_a_view_goes_when_that_view_is_taken_out() {
    let (mut world, main, [mission, crew, night, guests]) = views();
    let [rex, bots, bolt, kim] = [(); 4].map(|()| world.thing(Some(main)));
    let note = world.thing(Some(night));
    world.say(Some(main), &[(v::SET, bots), (v::MEMBER, bolt)]);
    world.include(night, rex);
    world.include(night, bots);
    world.include(night, guests);
    world.include(guests, kim);
    world.include(crew, night);
    world.include(mission, crew);
    let of_night = [night, rex, bots, bolt, note, guests, kim];
    sees_all(&world, mission, &of_night, &[]);
    world.exclude(mission, night);
    sees_all(&world, mission, &[crew], &of_night);
    sees_all(&world, crew, &of_night, &[]);
    // It is so for a view that includes the mission as well.
    let above = world.view(Some(main));
    world.include(above, mission);
    sees_all(&world, above, &[mission, crew], &of_night);
    // The guests come in another way too.
    world.include(crew, guests);
    sees_all(&world, mission, &[guests, kim], &[night, rex, bots, bolt, note]);
    world.include(mission, night);
    sees_all(&world, mission, &of_night, &[]);
}

/// K70: a deep shape in which each way by itself is stopped somewhere, and the links of the views still lead there. It is
/// decided by the links, because to follow each way by itself can take for ever.
#[test]
fn links_are_joined_and_ways_are_not_followed() {
    let (mut world, main, [mission, day, crew, night, guests, last]) = views();
    let tom = world.thing(Some(main));
    for (from, to) in [
        (mission, day),
        (mission, crew),
        (day, guests),
        (crew, night),
        (night, guests),
        (guests, last),
    ] {
        world.include(from, to);
    }
    world.include(last, tom);
    world.exclude(mission, night);
    world.exclude(day, last);
    sees_all(&world, day, &[guests], &[last, tom]);
    // For Tom the day has links, and for what it takes out it has none.
    sees_all(&world, mission, &[guests, tom], &[night, last]);
}

/// Fails when it does not end in time, and does not wait for it any longer.
fn in_time(what: impl FnOnce() + Send + 'static) {
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        what();
        tell.send(()).ok();
    });
    told.recv_timeout(Duration::from_secs(30))
        .expect("it ends, and in time");
}

/// By the functions alone: the model is too slow for many views.
fn has(world: &World, view: usize, at: usize) -> bool {
    is_seen(&world.told(world.now()), world.look(view, world.now()), world.ids[at]).unwrap()
}

/// K71: views that include each other in a circle, of one and of many.
#[test]
fn a_circle_of_views_ends() {
    for count in [1, 2, 3, 200] {
        in_time(move || {
            let (mut world, main, []) = views();
            let views: Vec<usize> = (0..count).map(|_| world.view(Some(main))).collect();
            let [tom, eve, bots, rex] = [(); 4].map(|()| world.thing(Some(main)));
            world.say(Some(main), &[(v::SET, bots), (v::MEMBER, rex)]);
            for (at, view) in views.iter().enumerate() {
                world.include(*view, views[(at + 1) % count]);
            }
            let last = views[count - 1];
            world.include(last, tom);
            world.include(last, bots);
            let some = [views[0], views[count / 2], last];
            assert!(some
                .iter()
                .all(|view| has(&world, *view, tom) && has(&world, *view, rex)));
            assert!(some.iter().all(|view| !has(&world, *view, eve)));
            if count > 1 {
                world.exclude(views[0], bots);
                assert!(!has(&world, views[0], rex) && has(&world, last, rex));
            }
            if count == 3 {
                sees_all(&world, views[1], &[tom, bots, rex], &[eve]);
                sees_all(&world, views[0], &[tom], &[eve, bots, rex]);
            }
        });
    }
}

/// K70: each view of a step includes both of the next step, and one of them takes out a view that is at the end. There are
/// more ways than anybody can count: 2 to the power of the steps.
fn ladder(steps: usize) {
    let (mut world, main, [top, end]) = views();
    let [eve, bots, rex, tom] = [(); 4].map(|()| world.thing(Some(main)));
    world.say(Some(main), &[(v::SET, bots), (v::MEMBER, rex)]);
    let mut before = vec![top];
    let mut last = vec![];
    for _ in 0..steps {
        let two = [world.view(Some(main)), world.view(Some(main))];
        for from in &before {
            for to in two {
                world.include(*from, to);
            }
        }
        last.push(world.view(Some(main)));
        world.exclude(two[0], last[last.len() - 1]);
        before = two.to_vec();
    }
    for from in before {
        world.include(from, end);
    }
    for one in &last {
        world.include(end, *one);
    }
    world.include(last[0], tom);
    world.include(end, bots);
    // The model is too slow for so many views.
    for (what, at, is_there) in [
        ("nowhere", eve, false),
        ("at the end", rex, true),
        ("in what is taken out", tom, true),
    ] {
        let start = std::time::Instant::now();
        assert_eq!(has(&world, top, at), is_there, "{what}");
        println!(
            "ladder of {} views, somebody who is {what}: {:?}",
            2 + 3 * steps,
            start.elapsed()
        );
    }
}

#[test]
fn many_ways_to_the_same_views_are_not_walked_one_by_one() {
    in_time(|| ladder(14));
    in_time(|| ladder(200));
}

/// K64: each entry replaces the two before it, so the ways back double with each step.
#[test]
fn many_ways_back_from_a_correction_are_not_kept_one_by_one() {
    in_time(|| {
        for steps in [8, 230] {
            let (mut world, main, [mission]) = views();
            let [crew, tom, ben, ann] = [(); 4].map(|()| world.thing(Some(main)));
            let first = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, tom)]);
            let second = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, ben)]);
            let mut two = [first, second];
            for _ in 0..steps {
                let next = world.say(Some(main), &[(v::REPLACES, two[0]), (v::REPLACES, two[1])]);
                two = [two[1], next];
            }
            for (at, is_there) in [(tom, true), (ben, true), (ann, false)] {
                assert_eq!(has(&world, mission, at), is_there);
                if steps == 8 {
                    assert_eq!(world.sees(mission, at), is_there);
                }
            }
            let last = world.say(
                Some(main),
                &[(v::MEMBER, ann), (v::REPLACES, two[0]), (v::REPLACES, two[1])],
            );
            assert!(has(&world, mission, ann) && has(&world, mission, last) && !has(&world, mission, tom));
        }
    });
}

/// K69: a list and a view are themselves replaced again and again, and each new one replaces the two before it.
#[test]
fn a_list_and_a_view_that_were_corrected_often_are_found_in_time() {
    in_time(|| {
        for is_view in [false, true] {
            let (mut world, main, [mission, crew]) = views();
            let (tom, list) = (world.thing(Some(main)), world.thing(Some(main)));
            let first = if is_view { crew } else { list };
            world.include(mission, first);
            let mut two = [first, world.say(Some(main), &[(v::REPLACES, first)])];
            for _ in 0..230 {
                let next = world.say(Some(main), &[(v::REPLACES, two[0]), (v::REPLACES, two[1])]);
                two = [two[1], next];
            }
            match is_view {
                true => world.include(two[1], tom),
                false => world.say(Some(main), &[(v::SET, two[1]), (v::MEMBER, tom)]),
            };
            let start = std::time::Instant::now();
            assert!(has(&world, mission, tom) && has(&world, mission, first));
            println!("corrected 231 times, a view: {is_view}: {:?}", start.elapsed());
        }
    });
}

/// R1210: the mission includes the night shift itself. Once it is taken out, no way leads on to what that one includes.
#[test]
fn a_view_that_was_included_itself_leads_nowhere_when_it_is_taken_out() {
    let (mut world, main, [mission, night, deep]) = views();
    let (rex, kim) = (world.thing(Some(main)), world.thing(Some(main)));
    world.include(night, rex);
    world.include(night, deep);
    world.include(deep, kim);
    world.include(mission, night);
    sees_all(&world, mission, &[night, rex, deep, kim], &[]);
    world.exclude(mission, night);
    sees_all(&world, mission, &[], &[night, rex, deep, kim]);
}

/// K70: a fact about Tom is on a list, and the mission includes both. What came only through the fact goes with it.
#[test]
fn a_saying_that_is_taken_out_does_not_come_through_a_list() {
    let (mut world, main, [mission]) = views();
    let [tom, job, notes] = [(); 3].map(|()| world.thing(Some(main)));
    let fact = world.fact(Some(main), tom, job);
    world.say(Some(main), &[(v::SET, notes), (v::MEMBER, fact)]);
    world.include(mission, notes);
    world.include(mission, fact);
    sees_all(&world, mission, &[tom, fact], &[]);
    world.exclude(mission, fact);
    sees_all(&world, mission, &[notes], &[tom, fact]);
    world.include(mission, tom);
    sees_all(&world, mission, &[notes, tom], &[]);
}

/// R1210: the mission includes the night shift, and so does the crew. It makes no difference for taking it out.
#[test]
fn a_view_is_out_however_often_it_was_included() {
    let (mut world, main, [mission, crew, night, guests]) = views();
    let (ann, kim) = (world.thing(Some(main)), world.thing(Some(main)));
    world.include(mission, night);
    world.include(mission, crew);
    world.include(crew, night);
    world.include(night, ann);
    world.include(night, guests);
    world.include(guests, kim);
    world.exclude(mission, night);
    sees_all(&world, mission, &[crew], &[night, ann, guests, kim]);
    sees_all(&world, crew, &[night, ann, guests, kim], &[]);
}

/// K70: somebody is on a list and is in a view, and the mission takes out both.
#[test]
fn who_came_on_two_ways_goes_when_both_are_closed() {
    let (mut world, main, [mission, crew, night]) = views();
    let (ann, bots) = (world.thing(Some(main)), world.thing(Some(main)));
    world.say(Some(main), &[(v::SET, bots), (v::MEMBER, ann)]);
    world.include(night, ann);
    world.include(crew, night);
    world.include(mission, crew);
    world.include(mission, bots);
    world.exclude(mission, bots);
    sees_all(&world, mission, &[ann], &[bots]);
    world.exclude(mission, night);
    sees_all(&world, mission, &[], &[ann, bots, night]);
}

/// R1203: merged views are one, in what they have and in what they take out.
#[test]
fn merged_views_have_and_take_out_the_same() {
    let (mut world, main, [mission, trip, above]) = views();
    let tom = world.thing(Some(trip));
    world.include(above, trip);
    sees_all(&world, mission, &[], &[tom]);
    world.say(Some(main), &[(v::DUPLICATE, trip), (v::OF, mission)]);
    sees_all(&world, mission, &[tom, trip], &[]);
    world.exclude(mission, tom);
    for view in [mission, trip, above] {
        sees_all(&world, view, &[], &[tom]);
    }
    world.include(trip, tom);
    for view in [mission, trip, above] {
        sees_all(&world, view, &[tom], &[]);
    }
}

/// K70: the crew takes a list out, and the mission has it by itself.
#[test]
fn what_an_included_view_takes_out_is_out_only_on_the_ways_through_it() {
    let (mut world, main, [mission, crew]) = views();
    let (rex, bots) = (world.thing(Some(main)), world.thing(Some(main)));
    world.say(Some(main), &[(v::SET, bots), (v::MEMBER, rex)]);
    world.include(crew, bots);
    world.include(mission, crew);
    world.exclude(crew, bots);
    sees_all(&world, mission, &[], &[bots, rex]);
    world.include(mission, bots);
    sees_all(&world, mission, &[bots, rex], &[]);
    sees_all(&world, crew, &[], &[bots, rex]);
}

/// K66, R1199: a fact about Tom is taken out, and Tom is there by themselves. The fact is seen, as every fact about Tom is.
#[test]
fn a_saying_that_is_taken_out_is_seen_while_what_it_is_about_is_there() {
    let (mut world, main, [mission]) = views();
    let [tom, age, crew] = [(); 3].map(|()| world.thing(Some(main)));
    let fact = world.fact(Some(main), tom, age);
    world.include(mission, fact);
    world.include(mission, tom);
    world.exclude(mission, fact);
    sees_all(&world, mission, &[tom], &[age, fact]);
    world.include(mission, age);
    sees_all(&world, mission, &[tom, age, fact], &[crew]);
}

/// K68, K70: the crew was replaced by a datum that also withdraws, confirms or removes Tom. So whoever includes the crew has
/// Tom, by a link from the crew. The crew has that link only through the others, and there the shift drops it.
#[test]
fn what_a_view_gives_when_it_is_included_is_no_link_of_its_own() {
    for role in [v::WITHDRAWS, v::CONFIRMS, v::REMOVES] {
        let (mut world, main, [crew, shift, night]) = views();
        let tom = world.thing(Some(main));
        world.say(Some(main), &[(v::REPLACES, crew), (role, tom)]);
        world.include(crew, shift);
        world.include(shift, night);
        sees_all(&world, crew, &[], &[tom]);
        world.include(night, crew);
        for view in [crew, shift, night] {
            sees_all(&world, view, &[tom], &[]);
        }
        let out = world.exclude(shift, crew);
        sees_all(&world, crew, &[night], &[tom]);
        sees_all(&world, shift, &[night], &[tom]);
        sees_all(&world, night, &[tom], &[]);
        // What was recorded in the crew itself is a link of its own.
        world.say(Some(crew), &[(v::SUBJECT, tom)]);
        sees_all(&world, crew, &[tom], &[]);
        sees_all(&world, shift, &[], &[tom]);
        world.say(Some(main), &[(v::REMOVES, out)]);
        sees_all(&world, shift, &[tom], &[]);
    }
}

/// K70 (F345): what a view gives only when it is included. The mission is a list with Tom on it, or it was replaced by a datum
/// that also withdraws, confirms or removes Tom. So whoever includes the mission has Tom, and the mission has Tom only while
/// something that it includes leads back to it.
#[test]
fn a_view_has_what_it_gives_only_while_something_leads_back_to_it() {
    for role in [None, Some(v::WITHDRAWS), Some(v::CONFIRMS), Some(v::REMOVES)] {
        let start = || {
            let (mut world, main, all) = views::<3>();
            let tom = world.thing(None);
            match role {
                None => world.say(Some(main), &[(v::SET, all[0]), (v::MEMBER, tom)]),
                Some(role) => world.say(Some(main), &[(v::REPLACES, all[0]), (role, tom)]),
            };
            (world, all, tom)
        };
        // The two include each other, so they have the same (R1196).
        let (mut world, [mission, crew, _], tom) = start();
        sees_all(&world, mission, &[], &[tom]);
        world.include(crew, mission);
        sees_all(&world, crew, &[tom], &[]);
        sees_all(&world, mission, &[], &[tom]);
        world.include(mission, crew);
        for view in [mission, crew] {
            sees_all(&world, view, &[mission, crew, tom], &[]);
        }
        // The mission takes out the crew, and nothing leads back to the mission any more.
        world.exclude(mission, crew);
        sees_all(&world, mission, &[], &[tom, crew]);
        sees_all(&world, crew, &[tom], &[]);

        // The crew includes the night, the night the mission, and the mission takes out the night.
        let (mut world, [mission, crew, night], tom) = start();
        world.include(mission, crew);
        world.include(crew, night);
        world.include(night, mission);
        for view in [mission, crew, night] {
            sees_all(&world, view, &[tom], &[]);
        }
        let out = world.exclude(mission, night);
        sees_all(&world, mission, &[crew], &[tom, night]);
        sees_all(&world, crew, &[tom, night], &[]);
        sees_all(&world, night, &[tom], &[]);
        // Whoever includes the mission has Tom still, by the mission itself.
        let over = world.view(None);
        world.include(over, mission);
        sees_all(&world, over, &[tom, crew], &[night]);
        world.say(None, &[(v::REMOVES, out)]);
        sees_all(&world, mission, &[tom, night], &[]);

        // It includes itself.
        let (mut world, [mission, ..], tom) = start();
        let itself = world.include(mission, mission);
        sees_all(&world, mission, &[tom], &[]);
        world.say(None, &[(v::REMOVES, itself)]);
        sees_all(&world, mission, &[], &[tom]);
    }
}

/// K68, K70, R1198: the crew is a list with Ben on it, and as a view it takes Ben out. That is only for the crew itself, so
/// whoever includes the crew has Ben by the list.
#[test]
fn a_view_that_takes_out_who_is_on_it_still_gives_them_as_a_list() {
    let (mut world, main, [mission, crew]) = views();
    let ben = world.thing(None);
    world.say(Some(main), &[(v::SET, crew), (v::MEMBER, ben)]);
    world.exclude(crew, ben);
    world.include(mission, crew);
    sees_all(&world, mission, &[crew, ben], &[]);
    sees_all(&world, crew, &[], &[ben]);
    world.include(crew, mission);
    sees_all(&world, mission, &[ben], &[]);
    sees_all(&world, crew, &[mission], &[ben]);
}
