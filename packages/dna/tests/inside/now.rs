//! What a view includes or takes out is meant as it is now (K69): a list, a view, a thing and a saying that was corrected,
//! removed or withdrawn after the view spoke of it.

use crate::boundary::{is, sees_all, views};
use crate::world::{Entry, To, World};
use dna::{
    ask::inside::can_take_out,
    datum::{vocabulary as v, Id},
};

/// What happens to a list or a view that has Tom.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Then {
    Corrected,
    /// And the correction is corrected once more.
    CorrectedTwice,
    /// And the correction is withdrawn, so that the first one is right again.
    CorrectionWithdrawn,
    /// The first of two corrections is withdrawn. The second one replaced what that one replaced, and still does.
    FirstOfTwoWithdrawn,
    /// A correction stays in force when it is removed (R1032), and nothing is there any more.
    CorrectionRemoved,
    Removed,
    RemovalRemoved,
    Withdrawn,
}
use Then::*;

const ALL: [Then; 8] = [
    FirstOfTwoWithdrawn,
    Corrected,
    CorrectedTwice,
    CorrectionWithdrawn,
    CorrectionRemoved,
    Removed,
    RemovalRemoved,
    Withdrawn,
];

impl Then {
    fn is_still_there(self) -> bool {
        ![CorrectionRemoved, Removed, Withdrawn].contains(&self)
    }

    /// Gives the last correction, or the thing itself.
    fn happens_to(self, world: &mut World, main: usize, what: usize) -> usize {
        let mut say = |role: Id, to: usize| world.say(Some(main), &[(role, to)]);
        match self {
            Corrected => say(v::REPLACES, what),
            CorrectedTwice => {
                let first = say(v::REPLACES, what);
                say(v::REPLACES, first)
            }
            FirstOfTwoWithdrawn => {
                let first = say(v::REPLACES, what);
                let second = say(v::REPLACES, first);
                say(v::WITHDRAWS, first);
                second
            }
            CorrectionWithdrawn | CorrectionRemoved => {
                let first = say(v::REPLACES, what);
                let role = if self == CorrectionWithdrawn {
                    v::WITHDRAWS
                } else {
                    v::REMOVES
                };
                say(role, first);
                what
            }
            Removed => {
                say(v::REMOVES, what);
                what
            }
            RemovalRemoved => {
                let removal = say(v::REMOVES, what);
                say(v::REMOVES, removal);
                what
            }
            Withdrawn => {
                say(v::WITHDRAWS, what);
                what
            }
        }
    }
}

/// A list or a view, with Tom on it or in it.
fn with_tom(world: &mut World, main: usize, is_view: bool) -> (usize, usize) {
    let tom = world.thing(Some(main));
    let what = if is_view {
        world.view()
    } else {
        world.thing(Some(main))
    };
    match is_view {
        true => world.include(what, tom),
        false => world.say(Some(main), &[(v::SET, what), (v::MEMBER, tom)]),
    };
    (what, tom)
}

#[test]
fn an_included_list_or_view_gives_what_it_has_while_it_is_there() {
    for (then, is_view) in ALL.into_iter().flat_map(|then| [(then, false), (then, true)]) {
        let (mut world, main, [mission, other]) = views();
        let (crew, tom) = with_tom(&mut world, main, is_view);
        world.include(mission, crew);
        world.include(other, mission);
        sees_all(&world, other, &[crew, tom], &[]);
        let now = then.happens_to(&mut world, main, crew);
        println!("{then:?}, a view: {is_view}");
        for view in [mission, other] {
            match then.is_still_there() {
                true => sees_all(&world, view, &[crew, now, tom], &[]),
                false => sees_all(&world, view, &[], &[crew, tom]),
            }
        }
    }
}

/// Whoever names the correction means the same list or view as who names what it corrected.
#[test]
fn the_new_one_and_the_old_one_are_one() {
    for is_view in [false, true] {
        for then in [Corrected, CorrectedTwice] {
            let (mut world, main, [mission, other]) = views();
            let (crew, tom) = with_tom(&mut world, main, is_view);
            let now = then.happens_to(&mut world, main, crew);
            world.include(mission, now);
            sees_all(&world, mission, &[crew, now, tom], &[]);
            // Ben joins under the new one, and those who include the old one have Ben too.
            world.include(other, crew);
            let ben = world.thing(Some(main));
            match is_view {
                true => world.include(now, ben),
                false => world.say(Some(main), &[(v::SET, now), (v::MEMBER, ben)]),
            };
            sees_all(&world, other, &[tom, ben], &[]);
            if is_view {
                sees_all(&world, now, &[crew, tom, ben], &[]);
                sees_all(&world, crew, &[now, tom, ben], &[]);
            }
            // So taking out one of them takes out both.
            let told = world.told(world.now());
            assert!(can_take_out(&told, world.ids[mission], world.ids[now]).unwrap());
            drop(told);
            world.exclude(mission, crew);
            world.exclude(other, now);
            sees_all(&world, mission, &[], &[crew, now, tom, ben]);
            sees_all(&world, other, &[], &[crew, now, tom, ben]);
        }
    }
}

#[test]
fn what_is_taken_out_stays_out_whatever_happens_to_it() {
    for (then, is_view) in ALL.into_iter().flat_map(|then| [(then, false), (then, true)]) {
        let (mut world, main, [mission, inner]) = views();
        let (crew, tom) = with_tom(&mut world, main, is_view);
        world.include(inner, crew);
        world.include(mission, inner);
        world.exclude(mission, crew);
        sees_all(&world, inner, &[crew, tom], &[]);
        sees_all(&world, mission, &[inner], &[crew, tom]);
        let now = then.happens_to(&mut world, main, crew);
        sees_all(&world, mission, &[inner], &[crew, now, tom]);
        // The inner view has it for as long as it is there.
        match then.is_still_there() {
            true => sees_all(&world, inner, &[crew, tom], &[]),
            false => sees_all(&world, inner, &[], &[crew, tom]),
        }
    }
}

/// The mission and the crew include each other, and the crew is a view, or it has the list.
#[test]
fn a_circle_goes_on_while_its_views_are_there() {
    for then in ALL {
        for is_view in [true, false] {
            let (mut world, main, [mission, crew]) = views();
            let [tom, ada] = [mission, crew].map(|view| world.thing(Some(view)));
            world.include(mission, crew);
            world.include(crew, mission);
            let (list, ben) = with_tom(&mut world, main, false);
            world.include(crew, list);
            for view in [mission, crew] {
                sees_all(&world, view, &[tom, ada, ben, list, mission, crew], &[]);
            }
            then.happens_to(&mut world, main, if is_view { crew } else { list });
            // Who asks about the crew itself is told what it has, also when it was removed.
            sees_all(&world, crew, &[tom, ada, mission, crew], &[]);
            match (then.is_still_there(), is_view) {
                (true, _) => sees_all(&world, mission, &[tom, ada, ben, list, crew], &[]),
                (false, true) => sees_all(&world, mission, &[tom], &[ada, ben, list, crew]),
                (false, false) => sees_all(&world, mission, &[tom, ada, crew], &[ben, list]),
            }
        }
    }
}

/// Two lists are put together by one that replaces both. Once that is withdrawn, each is by itself again.
#[test]
fn a_correction_of_two_makes_them_one_until_it_is_withdrawn() {
    for is_view in [false, true] {
        let (mut world, main, [mission]) = views();
        let (crew, tom) = with_tom(&mut world, main, is_view);
        let (team, ben) = with_tom(&mut world, main, is_view);
        world.include(mission, crew);
        let both = world.say(Some(main), &[(v::REPLACES, crew), (v::REPLACES, team)]);
        sees_all(&world, mission, &[tom, ben, crew, team, both], &[]);
        let again = world.say(Some(main), &[(v::REPLACES, both)]);
        world.say(Some(main), &[(v::WITHDRAWS, both)]);
        sees_all(&world, mission, &[tom, ben, crew, team, again], &[]);
        world.say(Some(main), &[(v::WITHDRAWS, again)]);
        sees_all(&world, mission, &[tom, crew], &[ben, team]);
    }
}

/// K67, K68: an included view or note is there, also when a correction says something else in its place. What that says is
/// there with the note, and not with the view, which gives only itself and its links.
#[test]
fn what_became_a_membership_is_still_there() {
    let (mut world, main, [mission, crew]) = views();
    let [tom, list, ben] = [(); 3].map(|()| world.thing(Some(main)));
    world.include(crew, tom);
    world.include(mission, crew);
    world.say(Some(main), &[(v::REPLACES, crew), (v::SET, list), (v::MEMBER, ben)]);
    // The crew is recorded in itself, so what replaces it is an entry of the crew, and so is what that says.
    sees_all(&world, mission, &[crew, tom, list, ben], &[]);
    let (guests, team, eve) = (world.view(), world.thing(Some(main)), world.thing(Some(main)));
    world.say(Some(main), &[(v::SET, team), (v::MEMBER, guests)]);
    world.include(mission, team);
    world.say(Some(main), &[(v::REPLACES, guests), (v::SET, list), (v::MEMBER, eve)]);
    sees_all(&world, mission, &[guests, team], &[eve]);
    // So is a note on an included list.
    let [note, notes, ann] = [(); 3].map(|()| world.thing(Some(main)));
    world.say(Some(main), &[(v::SET, notes), (v::MEMBER, note)]);
    world.include(mission, notes);
    world.say(Some(main), &[(v::REPLACES, note), (v::SET, list), (v::MEMBER, ann)]);
    sees_all(&world, mission, &[note, notes, list, ann], &[eve]);
}

/// A note, a person, or whatever has nothing in it is meant as it is now too, and so it is on an included list.
#[test]
fn a_thing_is_there_while_it_is_not_removed() {
    for (then, on_a_list) in ALL.into_iter().flat_map(|then| [(then, false), (then, true)]) {
        let (mut world, main, [mission]) = views();
        let note = world.thing(Some(main));
        if on_a_list {
            let list = world.thing(Some(main));
            world.say(Some(main), &[(v::SET, list), (v::MEMBER, note)]);
            world.include(mission, list);
        } else {
            world.include(mission, note);
        }
        let now = then.happens_to(&mut world, main, note);
        match then.is_still_there() {
            true => sees_all(&world, mission, &[note, now], &[]),
            false => sees_all(&world, mission, &[], &[note]),
        }
    }
}

/// J9: an included removal, or a withdrawal, of a fact about Tom. It is replaced by one of a fact about Ben, or taken back.
#[test]
fn an_included_removal_gives_what_it_says_now() {
    for role in [v::REMOVES, v::WITHDRAWS] {
        for (then, on_a_list) in ALL.into_iter().flat_map(|then| [(then, false), (then, true)]) {
            let (mut world, main, [mission]) = views();
            let [tom, ben, job] = [(); 3].map(|()| world.thing(Some(main)));
            let [of_tom, of_ben] = [tom, ben].map(|who| world.say(Some(main), &is(who, job, job)));
            let gone = world.say(Some(main), &[(role, of_tom)]);
            if on_a_list {
                let list = world.thing(Some(main));
                world.say(Some(main), &[(v::SET, list), (v::MEMBER, gone)]);
                world.include(mission, list);
            } else {
                world.include(mission, gone);
            }
            sees_all(&world, mission, &[tom, of_tom, gone], &[ben]);
            if then == Corrected {
                let now = world.say(Some(main), &[(v::REPLACES, gone), (role, of_ben)]);
                sees_all(&world, mission, &[ben, of_ben, now], &[tom, of_tom, gone]);
                continue;
            }
            then.happens_to(&mut world, main, gone);
            match then.is_still_there() {
                true => sees_all(&world, mission, &[tom, of_tom, gone], &[ben]),
                false => sees_all(&world, mission, &[], &[tom, of_tom, gone, ben]),
            }
        }
    }
}

/// R1205, J7: the alias of Ben follows that of Tom, and each brings in its own where it was recorded.
#[test]
fn an_alias_that_goes_on_is_an_entry_only_where_it_was_recorded() {
    for in_mission in [true, false] {
        let (mut world, main, [mission, other]) = views();
        let [text, tom, ben] = [(); 3].map(|()| world.thing(Some(main)));
        let first = world.say(Some(mission), &[(v::ALIAS, text), (v::OF, tom)]);
        let place = if in_mission { mission } else { other };
        let next = world.say(Some(place), &[(v::ALIAS, text), (v::OF, ben), (v::FOLLOWS, first)]);
        sees_all(&world, mission, &[tom, first], &[]);
        sees_all(&world, place, &[ben, next], &[]);
        assert_eq!(world.sees(mission, ben), in_mission);
    }
}

/// K72, K64: a correction of what a view said says the same in each role in which it names nothing.
#[test]
fn a_correction_of_what_a_view_said_says_the_rest_as_before() {
    for is_out in [false, true] {
        let (mut world, main, [mission, crew]) = views();
        let [tom, ben, reason] = [(); 3].map(|()| world.thing(Some(main)));
        let role = if is_out { v::EXCLUDES } else { v::INCLUDES };
        if is_out {
            // Else there is nobody to take out.
            for view in [mission, crew] {
                world.fact(Some(view), tom, ben);
            }
        }
        let says_only = |world: &World, said: (usize, usize)| {
            for view in [mission, crew] {
                for who in [tom, ben] {
                    assert_eq!(
                        world.sees(view, who),
                        (said == (view, who)) != is_out,
                        "{who} in {view}"
                    );
                }
            }
        };
        let first = world.say(Some(main), &[(v::VIEW, mission), (role, tom)]);
        says_only(&world, (mission, tom));
        // Only the reason is new, then only the view, and then only whom it is about.
        let second = world.say(Some(main), &[(v::REPLACES, first), (v::BECAUSE, reason)]);
        says_only(&world, (mission, tom));
        let third = world.say(Some(main), &[(v::REPLACES, second), (v::VIEW, crew)]);
        says_only(&world, (crew, tom));
        let last = world.say(Some(main), &[(v::REPLACES, third), (role, ben)]);
        says_only(&world, (crew, ben));
        world.say(Some(main), &[(v::WITHDRAWS, last)]);
        says_only(&world, (crew, tom));
    }
}

/// K72: somebody said that Tom is out and meant in, or the other way round.
#[test]
fn a_correction_can_turn_what_a_view_said() {
    let (mut world, main, [mission]) = views();
    let (tom, out) = (world.thing(Some(main)), v::EXCLUDES);
    let said = world.exclude(mission, tom);
    let turned = world.say(Some(main), &[(v::REPLACES, said), (v::INCLUDES, tom)]);
    sees_all(&world, mission, &[tom], &[]);
    let again = world.say(Some(main), &[(v::REPLACES, turned), (v::VIEW, mission), (out, tom)]);
    sees_all(&world, mission, &[], &[tom]);
    world.say(Some(main), &[(v::WITHDRAWS, again)]);
    sees_all(&world, mission, &[tom], &[]);
}

/// K68, K69: the mission includes the membership of Tom, and one correction replaces that and the one of Ben.
#[test]
fn what_was_put_together_gives_all_that_it_says() {
    let (mut world, main, [mission]) = views();
    let [crew, tom, ben, reason] = [(); 4].map(|()| world.thing(Some(main)));
    let [of_tom, of_ben] = [tom, ben].map(|who| world.say(Some(main), &[(v::SET, crew), (v::MEMBER, who)]));
    world.include(mission, of_tom);
    sees_all(&world, mission, &[crew, tom], &[ben]);
    let both = [(v::REPLACES, of_tom), (v::REPLACES, of_ben), (v::BECAUSE, reason)];
    world.say(Some(main), &both);
    sees_all(&world, mission, &[crew, tom, ben], &[]);
}

/// K64: a correction names only the new member. It says the list as well, so it brings that in where it was recorded.
#[test]
fn a_correction_brings_in_what_it_says_and_a_fact_about_it_what_it_names() {
    let (mut world, main, [mission, other]) = views();
    let [crew, tom, ben, job] = [(); 4].map(|()| world.thing(Some(main)));
    let old = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, tom)]);
    let new = world.say(Some(main), &[(v::REPLACES, old), (v::MEMBER, ben)]);
    sees_all(&world, mission, &[crew, ben, new], &[tom, old]);
    // A fact about the correction leads on by its keys, and these are what the correction names.
    let fact = world.fact(Some(other), new, job);
    sees_all(&world, other, &[ben, new, job, fact], &[crew, tom]);
}

/// K68, K69, Q74: a membership puts on a list, and a merge makes one, only what it names, as DNA has it today.
#[test]
fn a_correction_puts_on_a_list_and_merges_only_what_it_names() {
    let (mut world, main, [mission]) = views();
    let [crew, tom, ben, ann, reason] = [(); 5].map(|()| world.thing(Some(main)));
    let member = world.say(Some(main), &[(v::SET, crew), (v::MEMBER, tom)]);
    let merge = world.say(Some(main), &[(v::DUPLICATE, ann), (v::OF, ben)]);
    world.include(mission, crew);
    world.include(mission, ben);
    sees_all(&world, mission, &[crew, tom, ben, ann], &[]);
    for old in [member, merge] {
        world.say(Some(main), &[(v::REPLACES, old), (v::BECAUSE, reason)]);
    }
    sees_all(&world, mission, &[crew, ben], &[tom, ann]);
}

/// R1211: what was recorded in a replacement of the crew goes when that is withdrawn, unless it was itself replaced.
#[test]
fn what_was_recorded_in_a_replacement_stays_while_another_stands_in_its_place() {
    for is_replaced in [true, false] {
        let (mut world, main, [mission]) = views();
        let (crew, tom) = with_tom(&mut world, main, true);
        world.include(mission, crew);
        let second = world.say(Some(main), &[(v::REPLACES, crew)]);
        let ben = world.thing(Some(main));
        world.say(Some(second), &[(v::SUBJECT, ben)]);
        if is_replaced {
            world.say(Some(main), &[(v::REPLACES, second)]);
        }
        sees_all(&world, mission, &[crew, tom, ben], &[]);
        world.say(Some(main), &[(v::WITHDRAWS, second)]);
        sees_all(&world, mission, &[crew, tom], &[]);
        assert_eq!(world.sees(mission, ben), is_replaced);
    }
}

/// K69: two people each correct the same list, or the same view. All three are one, until one of the corrections is withdrawn.
#[test]
fn two_corrections_of_the_same_are_one() {
    for is_view in [false, true] {
        let (mut world, main, [mission, other]) = views();
        let (first, tom) = with_tom(&mut world, main, is_view);
        let [one, two] = [(); 2].map(|()| world.say(Some(main), &[(v::REPLACES, first)]));
        let ben = world.thing(Some(main));
        match is_view {
            true => world.include(two, ben),
            false => world.say(Some(main), &[(v::SET, two), (v::MEMBER, ben)]),
        };
        for view in [mission, other] {
            world.include(view, one);
        }
        world.exclude(other, two);
        sees_all(&world, mission, &[first, one, two, tom, ben], &[]);
        sees_all(&world, other, &[], &[first, one, two, tom, ben]);
        world.say(Some(main), &[(v::WITHDRAWS, two)]);
        sees_all(&world, mission, &[first, one, tom], &[ben]);
        sees_all(&world, other, &[first, one, tom], &[ben]);
    }
}

/// K60, K69: one datum replaces two lists. A removal of one removes what replaced it, and nothing is left of the other.
/// Merged lists are removed each by itself.
#[test]
fn a_removal_of_one_of_two_that_were_replaced_removes_both() {
    for is_merged in [false, true] {
        let (mut world, main, [mission]) = views();
        let [(crew, tom), (team, ben)] = [(); 2].map(|()| with_tom(&mut world, main, false));
        world.include(mission, team);
        let both = match is_merged {
            false => world.say(Some(main), &[(v::REPLACES, crew), (v::REPLACES, team)]),
            true => world.say(Some(main), &[(v::DUPLICATE, crew), (v::OF, team)]),
        };
        sees_all(&world, mission, &[crew, team, both, tom, ben], &[]);
        world.say(Some(main), &[(v::REMOVES, crew)]);
        match is_merged {
            false => sees_all(&world, mission, &[], &[crew, team, both, tom, ben]),
            true => sees_all(&world, mission, &[team, tom, ben], &[]),
        }
    }
}

/// K63, K64: one datum replaces two memberships. One of them has a member that is about nothing beside Tom, and so it brings
/// in its list. The other has only that member, and brings in nothing.
#[test]
fn one_member_that_leads_somewhere_is_enough_for_each_apart() {
    let (mut world, main, [mission]) = views();
    let [crew, team, tom, job, reason] = [(); 5].map(|()| world.thing(Some(main)));
    let about = |other: usize| Entry {
        date: None,
        links: vec![(v::SUBJECT, To::New(other)), (v::FIELD, To::There(job))],
    };
    let nothing = world.capture(Some(main), &[about(1), about(0)])[0];
    let one = [(v::SET, crew), (v::MEMBER, tom), (v::MEMBER, nothing)];
    let one = world.say(Some(main), &one);
    let other = world.say(Some(main), &[(v::SET, team), (v::MEMBER, nothing)]);
    world.include(mission, one);
    let both = [(v::REPLACES, one), (v::REPLACES, other), (v::BECAUSE, reason)];
    world.say(Some(main), &both);
    sees_all(&world, mission, &[crew, tom], &[team]);
}

/// K62, K66: a correction names only the new member. It is seen where that one is, also without the list.
#[test]
fn what_a_correction_leaves_out_is_not_needed_to_see_it() {
    let (mut world, main, [mission]) = views();
    let [crew, tom, ben] = [(); 3].map(|()| world.thing(Some(main)));
    let old = world.say(Some(main), &[(v::SET, crew), (v::MEMBER, tom)]);
    let new = world.say(Some(main), &[(v::REPLACES, old), (v::MEMBER, ben)]);
    world.include(mission, ben);
    sees_all(&world, mission, &[ben, new], &[crew, old, tom]);
}

/// One correction of two says what each of them said, and mixes nothing.
#[test]
fn a_correction_of_two_inclusions_says_each_apart() {
    let (mut world, main, [mission, crew]) = views();
    let [tom, ben] = [(); 2].map(|()| world.thing(Some(main)));
    let one = world.say(Some(main), &[(v::VIEW, mission), (v::INCLUDES, tom)]);
    let other = world.say(Some(main), &[(v::VIEW, crew), (v::INCLUDES, ben)]);
    world.say(Some(main), &[(v::REPLACES, one), (v::REPLACES, other)]);
    sees_all(&world, mission, &[tom], &[ben]);
    sees_all(&world, crew, &[ben], &[tom]);
}

/// What a reader worked out from the statements alone.
#[test]
fn what_a_reader_worked_out() {
    // A merge brings in what it merges into, and the other one as merged with it, until it is withdrawn.
    let (mut world, main, [mission]) = views();
    let [tom, thomas] = [(); 2].map(|()| world.thing(Some(main)));
    let merge = world.say(Some(mission), &[(v::DUPLICATE, tom), (v::OF, thomas)]);
    sees_all(&world, mission, &[tom, thomas], &[]);
    world.say(Some(main), &[(v::WITHDRAWS, merge)]);
    sees_all(&world, mission, &[], &[tom]);

    // A fact about a fact goes on bringing in what the first one was about, when that is removed.
    let (mut world, main, [mission, other]) = views();
    let tom = world.thing(Some(main));
    let fact = world.say(Some(mission), &[(v::SUBJECT, tom)]);
    world.say(Some(other), &[(v::SUBJECT, fact)]);
    world.say(Some(main), &[(v::REMOVES, fact)]);
    sees_all(&world, other, &[tom], &[]);
    sees_all(&world, mission, &[], &[tom]);

    // Two corrections of one inclusion. The one that names nothing to include still says the first.
    let (mut world, main, [mission]) = views();
    let [tom, ben] = [(); 2].map(|()| world.thing(Some(main)));
    let first = world.include(mission, tom);
    world.say(Some(main), &[(v::REPLACES, first), (v::INCLUDES, ben)]);
    world.say(Some(main), &[(v::REPLACES, first)]);
    sees_all(&world, mission, &[tom, ben], &[]);

    // Two corrections of one membership. The one that names nobody puts nobody on the list.
    let (mut world, main, [mission]) = views();
    let [list, tom, ben] = [(); 3].map(|()| world.thing(Some(main)));
    let first = world.say(Some(main), &[(v::SET, list), (v::MEMBER, tom)]);
    world.say(Some(main), &[(v::REPLACES, first), (v::SET, list), (v::MEMBER, ben)]);
    world.say(Some(main), &[(v::REPLACES, first)]);
    world.include(mission, list);
    sees_all(&world, mission, &[list, ben], &[tom]);

    // A view takes out Tom, and the view in its place includes them later.
    let (mut world, main, [mission]) = views();
    let tom = world.thing(Some(main));
    world.exclude(mission, tom);
    let next = world.say(Some(main), &[(v::REPLACES, mission)]);
    world.include(next, tom);
    sees_all(&world, mission, &[tom], &[]);
    sees_all(&world, next, &[tom], &[]);

    // Of two in the place of one list, one is removed.
    let (mut world, main, [mission]) = views();
    let (list, tom) = with_tom(&mut world, main, false);
    let [one, _two] = [(); 2].map(|()| world.say(Some(main), &[(v::REPLACES, list)]));
    world.include(mission, list);
    world.say(Some(main), &[(v::REMOVES, one)]);
    sees_all(&world, mission, &[tom], &[]);
}
