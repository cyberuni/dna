//! Where a view ends: what is in it, what is only named there, and what goes when a list or a view is taken out (K65, K66).

use crate::world::{entry, World};
use dna::{
    ask::inside::is_seen,
    datum::{vocabulary as v, Id},
    memory::Memory,
};
use std::{sync::mpsc, thread, time::Duration};

/// A store with the view `main`, and more views that are recorded there.
fn views<const COUNT: usize>() -> (World, usize, [usize; COUNT]) {
    let mut world = World::new(Box::new(Memory::default()));
    let main = world.view(None);
    let views = [(); COUNT].map(|()| world.view(Some(main)));
    (world, main, views)
}

fn is(thing: usize, field: usize, value: usize) -> [(Id, usize); 3] {
    [(v::SUBJECT, thing), (v::FIELD, field), (v::VALUE, value)]
}

fn sees_all(world: &World, view: usize, seen: &[usize], not_seen: &[usize]) {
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

/// K65: a list is taken out of the mission, which had it by itself or through the crew. Who came with it goes with it.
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

/// K65: the crew and the guests both have the list through another view, and only the crew took it out.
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

/// K65: one list goes out here and another there, so no way is left for Rex, who is on both.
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

/// K65: the mission has the crew, and the crew has the night shift, which the mission takes out.
#[test]
fn what_another_view_holds_itself_goes_when_that_view_is_taken_out() {
    let (mut world, main, [mission, crew, night, deep]) = views();
    let [rex, bots, bolt, kim] = [(); 4].map(|()| world.thing(Some(main)));
    let note = world.thing(Some(night));
    world.say(Some(main), &[(v::SET, bots), (v::MEMBER, bolt)]);
    world.include(night, rex);
    world.include(night, bots);
    world.include(night, deep);
    world.include(deep, kim);
    world.include(crew, night);
    world.include(mission, crew);
    let of_night = [night, rex, bots, bolt, note];
    sees_all(&world, mission, &of_night, &[]);
    world.exclude(mission, night);
    sees_all(&world, mission, &[], &of_night);
    sees_all(&world, crew, &of_night, &[]);
    // Q54: what the night shift only has through another view stays, until that one is taken out too.
    sees_all(&world, mission, &[deep, kim], &[]);
    world.exclude(mission, deep);
    sees_all(&world, mission, &[], &[deep, kim]);
    // It is so for a view that includes the mission as well.
    let above = world.view(Some(main));
    world.include(above, mission);
    sees_all(&world, above, &[mission, crew], &of_night);
    world.include(mission, night);
    sees_all(&world, mission, &of_night, &[deep, kim]);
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

/// K65: views that include each other in a circle, of one and of many.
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

/// K65: each view of a step includes both of the next step, so there are 16,384 ways, and on each step something is out.
#[test]
fn many_ways_to_the_same_views_are_not_walked_one_by_one() {
    in_time(|| {
        let (mut world, main, [top]) = views();
        let [eve, bots, rex] = [(); 3].map(|()| world.thing(Some(main)));
        world.say(Some(main), &[(v::SET, bots), (v::MEMBER, rex)]);
        let mut before = vec![top];
        for _ in 0..14 {
            let two = [world.view(Some(main)), world.view(Some(main))];
            for from in &before {
                for to in two {
                    world.include(*from, to);
                }
            }
            let list = world.thing(Some(main));
            world.exclude(two[0], list);
            before = two.to_vec();
        }
        world.include(before[0], bots);
        let start = std::time::Instant::now();
        assert!(!has(&world, top, eve));
        println!("ladder, somebody who is in none: {:?}", start.elapsed());
        let start = std::time::Instant::now();
        assert!(has(&world, top, rex));
        println!("ladder, somebody at the end of it: {:?}", start.elapsed());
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

/// K65: a fact about Tom is on a list, and the mission includes both. Taking out the fact undoes only its own inclusion.
#[test]
fn a_saying_that_is_taken_out_can_still_come_through_a_list() {
    let (mut world, main, [mission]) = views();
    let [tom, job, notes] = [(); 3].map(|()| world.thing(Some(main)));
    let fact = world.fact(Some(main), tom, job);
    world.say(Some(main), &[(v::SET, notes), (v::MEMBER, fact)]);
    world.include(mission, notes);
    world.include(mission, fact);
    world.exclude(mission, fact);
    sees_all(&world, mission, &[tom, fact], &[]);
    world.exclude(mission, notes);
    sees_all(&world, mission, &[], &[tom, fact]);
}

/// K65: the mission includes the night shift, and so does the crew. The way that starts at the guests goes on through the crew.
#[test]
fn a_view_that_is_taken_out_can_still_be_on_a_way_through_another() {
    let (mut world, main, [mission, crew, night, guests]) = views();
    let (ann, kim) = (world.thing(Some(main)), world.thing(Some(main)));
    world.include(mission, night);
    world.include(mission, crew);
    world.include(crew, night);
    world.include(night, ann);
    world.include(night, guests);
    world.include(guests, kim);
    world.exclude(mission, night);
    sees_all(&world, mission, &[guests, kim], &[night, ann]);
    world.exclude(crew, night);
    sees_all(&world, mission, &[], &[night, ann, guests, kim]);
}

/// K65: somebody is on a list and is in a view, and the mission takes out both.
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

/// K65: the crew takes a list out, and the mission has it by itself.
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
