//! The definition by hand: each row of the table of kinds, and each case that had to be decided.

use crate::world::{entry, Entry, To, World};
use dna::{
    ask::{
        inside::{about, can_take_out, is_in, view_of_capture, Keys},
        Refusal,
    },
    datum::{vocabulary as v, Id},
    memory::Memory,
};
use std::collections::BTreeSet;

/// A store with the view `main`, and one more view that is recorded there.
fn two_views() -> (World, usize, usize) {
    let mut world = World::new(Box::new(Memory::default()));
    let main = world.view(None);
    let mission = world.view(Some(main));
    (world, main, mission)
}

fn keys(world: &World, at: usize) -> BTreeSet<usize> {
    let datum = world.store.find(world.ids[at]).unwrap().unwrap();
    let of: Vec<Id> = Keys::of(&datum).all().collect();
    (0..world.ids.len()).filter(|at| of.contains(&world.ids[*at])).collect()
}

/// R1192: every row of the table "Kind, Is, About" of the design.
#[test]
fn each_kind_of_datum_is_a_thing_or_a_saying_about_its_keys() {
    let (mut world, main, _) = two_views();
    let here = Some(main);
    let tom = world.thing(here);
    let ann = world.thing(here);
    let field = world.thing(here);
    let rome = world.thing(here);
    let text = world.word(v::TEXT);
    let child = world.thing(here);
    let child = world.ids[child];
    assert!(keys(&world, main).is_empty() && world.model.is_thing(main), "a view");
    let mut is = |what: &str, links: &[(Id, usize)], expected: &[usize]| {
        let at = world.say(here, links);
        assert_eq!(keys(&world, at), expected.iter().copied().collect(), "{what}");
        assert_eq!(world.model.is_thing(at), expected.is_empty(), "{what}, by the model");
        at
    };
    let message = is("a person, a message, a field, a list or a type", &[], &[]);
    is("an answer", &[(v::ANSWERS, message)], &[]);
    let birth = is("a birth", &[(child, tom), (v::BECAUSE, ann), (v::STARTS_AT, rome)], &[]);
    is(
        "a note with sources",
        &[(v::DERIVED_FROM, message), (v::FROM, ann)],
        &[],
    );
    // G4: a reading names its thing in the role that an alias uses.
    is("a reading", &[(v::OF, tom), (v::PART, field)], &[]);

    let about_tom = [(v::SUBJECT, tom), (v::FIELD, field)];
    let fact = is(
        "a fact",
        &[
            &about_tom[..],
            &[(v::VALUE, rome), (v::BECAUSE, ann), (v::CLAIMED_IN, birth)],
        ]
        .concat(),
        &[tom, field],
    );
    is(
        "a plan",
        &[&about_tom[..], &[(v::STARTS_AT, rome)]].concat(),
        &[tom, field],
    );
    is(
        "a wait",
        &[(v::SUBJECT, message), (v::FIELD, text), (v::VALUE, ann)],
        &[message, text],
    );
    is(
        "a derived text",
        &[&about_tom[..], &[(v::DERIVED_FROM, message)]].concat(),
        &[tom, field],
    );
    is("a membership", &[(v::SET, rome), (v::MEMBER, tom)], &[rome, tom]);
    is("an alias", &[(v::ALIAS, text), (v::OF, tom)], &[tom]);
    is("a typing", &[(v::TYPED, tom), (v::TYPE, rome)], &[tom]);
    is("a merge", &[(v::DUPLICATE, tom), (v::OF, ann)], &[ann]);
    is("a part of a view", &[(v::VIEW, main), (v::INCLUDES, tom)], &[main]);
    is("a withdrawal", &[(v::WITHDRAWS, fact)], &[fact]);
    is("a confirmation", &[(v::CONFIRMS, fact)], &[fact]);
    let removal = is("a removal", &[(v::REMOVES, message)], &[message]);
    is(
        "a replacement that names nothing else",
        &[(v::REPLACES, removal)],
        &[removal],
    );
    // G2: what it replaces is a key only where it has no other.
    let replacement = [&about_tom[..], &[(v::REPLACES, fact), (v::WITHDRAWS, removal)]].concat();
    is("a replacement of a fact", &replacement, &[tom, field]);

    let both = world.capture(here, &[Entry::default(), Entry::default()]);
    assert_eq!(
        keys(&world, both[2]),
        both[..2].iter().copied().collect(),
        "a recording"
    );
}

/// K63, K64: Ben records in the mission that Tom, who comes from another view, is a nurse at the hospital.
#[test]
fn a_saying_brings_in_what_it_is_about_and_only_names_the_rest() {
    let (mut world, main, mission) = two_views();
    let (tom, job, hospital) = (
        world.thing(Some(main)),
        world.thing(Some(main)),
        world.thing(Some(main)),
    );
    let is_nurse = [(v::SUBJECT, tom), (v::FIELD, job), (v::VALUE, hospital)];
    let fact = world.say(Some(mission), &is_nurse);
    assert!(world.sees(mission, tom) && world.sees(mission, job) && world.sees(mission, fact));
    assert!(!world.sees(mission, hospital), "a value is only named");
    // Another fact about them is seen too, whichever view it was recorded in, and whoever did.
    let ben = world.thing(Some(main));
    let cook = Entry {
        links: vec![(v::SUBJECT, To::There(tom)), (v::FIELD, To::There(job))],
        date: None,
    };
    let cook = world.try_capture(Some(main), ben, &[cook]).unwrap()[0];
    assert!(world.sees(mission, cook));
    let other = world.thing(Some(main));
    let other = world.fact(Some(main), tom, other);
    assert!(!world.sees(mission, other), "its field is not in the mission");
    // A remark on the fact, made in a third view, brings in what the fact is about.
    let third = world.view(Some(main));
    let remark = world.fact(Some(third), fact, job);
    assert!(world.sees(third, tom) && world.sees(third, fact) && world.sees(third, remark));
    // An answer is a thing of its own.
    let message = world.thing(Some(mission));
    let answer = world.say(Some(main), &[(v::ANSWERS, message)]);
    assert!(!world.sees(mission, answer) && world.sees(main, answer) && !world.sees(main, message));
}

/// K66: a membership needs the list and the member.
#[test]
fn a_membership_is_seen_when_both_are_in() {
    let (mut world, main, mission) = two_views();
    let (thread, answer) = (world.thing(Some(mission)), world.thing(Some(main)));
    let membership = world.say(Some(main), &[(v::SET, thread), (v::MEMBER, answer)]);
    assert!(!world.sees(mission, membership));
    world.include(mission, answer);
    assert!(world.sees(mission, membership));
}

/// K64: what a recording recorded brings something in, and not the recording. Else a withdrawn fact would go on through it.
#[test]
fn a_recording_brings_in_nothing_itself() {
    let (mut world, main, mission) = two_views();
    let (tom, job) = (world.thing(Some(main)), world.thing(Some(main)));
    let made = world.capture(Some(mission), &[entry(&[(v::SUBJECT, tom), (v::FIELD, job)])]);
    assert!(world.sees(mission, made[1]), "its recording is seen with the fact");
    world.say(Some(main), &[(v::WITHDRAWS, made[0])]);
    assert!(!world.sees(mission, tom) && !world.sees(mission, made[1]));
}

/// R1193 (G1): Ada corrects in `main` what Ben recorded in the mission.
#[test]
fn an_entry_that_was_replaced_goes_on_bringing_in() {
    let (mut world, main, mission) = two_views();
    let (tom, job) = (world.thing(Some(main)), world.thing(Some(main)));
    let about = [(v::SUBJECT, tom), (v::FIELD, job)];
    let nurse = world.say(Some(mission), &about);
    let cook = world.say(Some(main), &[&about[..], &[(v::REPLACES, nurse)]].concat());
    assert!(world.sees(mission, tom) && world.sees(mission, cook) && world.sees(mission, nurse));
    let king = world.say(Some(main), &[&about[..], &[(v::REPLACES, cook)]].concat());
    assert!(world.sees(mission, king));
    let withdrawal = world.say(Some(main), &[(v::WITHDRAWS, king)]);
    assert!(world.sees(mission, tom), "the one before it holds again");
    world.say(Some(main), &[(v::WITHDRAWS, withdrawal)]);
    world.say(Some(main), &[(v::REMOVES, king)]);
    assert!(!world.sees(mission, tom), "nothing that took its place holds");
}

/// R1194 (G2): a membership is moved from one list to another.
#[test]
fn what_a_replacement_replaces_need_not_be_in() {
    let (mut world, main, mission) = two_views();
    let (old, new, task) = (
        world.thing(Some(main)),
        world.thing(Some(mission)),
        world.thing(Some(mission)),
    );
    let membership = world.say(Some(main), &[(v::SET, old), (v::MEMBER, task)]);
    let moved = [(v::SET, new), (v::MEMBER, task), (v::REPLACES, membership)];
    let moved = world.say(Some(main), &moved);
    assert!(world.sees(mission, moved));
    assert!(!world.sees(mission, old) && !world.sees(mission, membership));
}

/// R1195 (G3): a removal names two things, and one is outside.
#[test]
fn a_correction_or_a_recording_of_several_is_seen_when_one_is() {
    let (mut world, main, mission) = two_views();
    let (inside, outside) = (world.thing(Some(mission)), world.thing(Some(main)));
    for role in [v::REMOVES, v::WITHDRAWS, v::CONFIRMS] {
        let both = world.say(Some(main), &[(role, inside), (role, outside)]);
        assert!(world.sees_at(history(&world), mission, both), "{role:?}");
        let one = world.say(Some(main), &[(role, outside)]);
        assert!(!world.sees_at(history(&world), mission, one), "{role:?}");
    }
    let other = world.thing(Some(main));
    let made = world.capture(
        Some(main),
        &[entry(&[(v::SUBJECT, other), (v::FIELD, other)]), Entry::default()],
    );
    world.include(mission, made[1]);
    assert!(world.sees(mission, made[2]) && !world.sees(mission, made[0]));
}

fn history(world: &World) -> crate::model::Moment {
    crate::model::Moment {
        for_history: true,
        ..world.now()
    }
}

/// R1196: a view through a view, always as it is now, one way only.
#[test]
fn a_view_that_is_included_gives_all_that_is_in_it() {
    let (mut world, main, mission) = two_views();
    let crew = world.view(Some(main));
    let team = world.view(Some(main));
    let mara = world.thing(Some(team));
    world.include(crew, team);
    let inclusion = world.include(mission, crew);
    assert!(world.sees(mission, mara) && world.sees(mission, crew));
    let later = world.thing(Some(team));
    assert!(world.sees(mission, later), "also what comes later");
    let own = world.thing(Some(mission));
    assert!(!world.sees(crew, own), "one way only");
    // Two that include each other hold the same.
    world.include(team, mission);
    assert!(world.sees(team, own) && world.sees(crew, own));
    // But for what one of them took out itself.
    let ben = world.thing(Some(team));
    world.exclude(mission, ben);
    assert!(world.sees(team, ben) && !world.sees(mission, ben));
    // A view that is removed gives nothing, and one that is no longer included neither.
    let removal = world.say(Some(main), &[(v::REMOVES, crew)]);
    assert!(!world.sees(mission, mara) && world.sees(mission, crew));
    world.say(Some(main), &[(v::REMOVES, removal)]);
    assert!(world.sees(mission, mara));
    world.say(Some(main), &[(v::WITHDRAWS, inclusion)]);
    assert!(!world.sees(mission, mara));
}

/// R1197 (G6): a list gives its members, and a list or a view on it gives nothing of its own.
#[test]
fn a_list_gives_its_members_and_not_theirs() {
    let (mut world, main, mission) = two_views();
    let (teams, crew, mara) = (
        world.thing(Some(main)),
        world.thing(Some(main)),
        world.thing(Some(main)),
    );
    let other = world.view(Some(main));
    let kept = world.thing(Some(other));
    world.include(mission, teams);
    world.say(Some(main), &[(v::SET, crew), (v::MEMBER, mara)]);
    world.say(Some(main), &[(v::SET, teams), (v::MEMBER, other)]);
    let membership = world.say(Some(main), &[(v::SET, teams), (v::MEMBER, crew)]);
    assert!(world.sees(mission, crew) && world.sees(mission, other));
    assert!(!world.sees(mission, mara) && !world.sees(mission, kept));
    // A new member is in at once, and somebody who left is not.
    let ben = world.thing(Some(main));
    let joined = world.say(Some(main), &[(v::SET, teams), (v::MEMBER, ben)]);
    assert!(world.sees(mission, ben) && world.sees(mission, joined));
    world.say(Some(main), &[(v::REMOVES, membership)]);
    assert!(!world.sees(mission, crew));
    // Somebody who is on it only in a story is in as well: scope does not matter here.
    let (story, king) = (world.thing(Some(main)), world.thing(Some(main)));
    let on_list = [(v::SET, teams), (v::MEMBER, king), (v::CLAIMED_IN, story)];
    world.say(Some(main), &on_list);
    assert!(world.sees(mission, king));
    // A list that is only in the view, and not included, brings no member.
    let list = world.thing(Some(mission));
    world.say(Some(main), &[(v::SET, list), (v::MEMBER, mara)]);
    assert!(world.sees(mission, list) && !world.sees(mission, mara));
    world.say(Some(main), &[(v::REMOVES, teams)]);
    assert!(!world.sees(mission, ben) && world.sees(mission, teams));
}

/// R1198: taken out wins, until the thing itself is included again.
#[test]
fn what_a_view_takes_out_stays_out_until_it_is_included_again() {
    let (mut world, main, mission) = two_views();
    let (tom, job) = (world.thing(Some(mission)), world.thing(Some(mission)));
    let fact = world.fact(Some(mission), tom, job);
    let out = world.exclude(mission, tom);
    assert!(!world.sees(mission, tom) && !world.sees(mission, fact) && world.sees(mission, job));
    let note = world.fact(Some(mission), tom, job);
    assert!(!world.sees(mission, note), "a new note does not bring it back");
    let (list, other) = (world.thing(Some(main)), world.view(Some(main)));
    world.say(Some(main), &[(v::SET, list), (v::MEMBER, tom)]);
    world.include(mission, list);
    world.fact(Some(other), tom, job);
    world.include(mission, other);
    world.include(mission, fact);
    assert!(!world.sees(mission, tom), "nor does a list, a view or a saying");
    // Another view includes both: what one takes out can come through the other.
    let both = world.view(Some(main));
    world.include(both, mission);
    assert!(!world.sees(both, tom));
    world.include(both, other);
    assert!(world.sees(both, tom));
    // It is back when it is included again, or when what took it out is withdrawn.
    let back = world.include(mission, tom);
    assert!(world.sees(mission, tom));
    world.say(Some(mission), &[(v::WITHDRAWS, back)]);
    assert!(!world.sees(mission, tom));
    world.say(Some(mission), &[(v::WITHDRAWS, out)]);
    assert!(world.sees(mission, tom));
    let at_once = [(v::VIEW, mission), (v::INCLUDES, tom), (world.excludes, tom)];
    world.say(Some(mission), &at_once);
    assert!(!world.sees(mission, tom), "one entry that says both takes it out");
}

/// K65: a word of DNA is in every view.
#[test]
fn a_word_of_dna_is_in_every_view() {
    let (mut world, main, mission) = two_views();
    let tom = world.thing(Some(mission));
    let name = world.word(v::NAME);
    let called = world.fact(Some(main), tom, name);
    assert!(world.sees(mission, called), "a name comes along from any view");
    world.exclude(mission, name);
    assert!(world.sees(mission, called), "and nobody can take the word out");
    // A field that turns out to be the same as a word is one with it.
    let title = world.thing(Some(main));
    let titled = world.fact(Some(main), tom, title);
    assert!(!world.sees(mission, titled));
    world.say(Some(main), &[(v::DUPLICATE, title), (v::OF, name)]);
    world.exclude(mission, title);
    assert!(world.sees(mission, titled));
    assert!(!can_take_out(&world.told(world.now()), world.ids[mission], world.ids[title]).unwrap());
}

/// R1199 (G7): one saying cannot be taken out by itself.
#[test]
fn a_saying_goes_with_what_it_is_about() {
    let (mut world, main, mission) = two_views();
    let (tom, job) = (world.thing(Some(main)), world.thing(Some(main)));
    let fact = world.fact(Some(main), tom, job);
    let can =
        |world: &World, at: usize| can_take_out(&world.told(world.now()), world.ids[mission], world.ids[at]).unwrap();
    assert!(can(&world, tom) && !can(&world, fact) && !can(&world, world.word(v::NAME)));
    // A saying that is included brings in what it is about, and that can be undone.
    let inclusion = world.include(mission, fact);
    assert!(world.sees(mission, fact) && world.sees(mission, tom) && can(&world, fact));
    world.exclude(mission, fact);
    assert!(!world.sees(mission, fact) && !world.sees(mission, tom) && !can(&world, fact));
    // Where the things are in some other way, taking out the saying hides nothing.
    world.include(mission, tom);
    world.include(mission, job);
    assert!(world.sees(mission, fact));
    // What is not recorded by the moment is refused.
    let before = crate::model::Moment {
        capture: world.model.all[inclusion].capture - 2,
        ..world.now()
    };
    let refused = can_take_out(&world.told(before), world.ids[mission], world.ids[fact]);
    assert_eq!(refused, Err(Refusal::NotHeld(world.ids[fact])));
}

/// R1200 (G8): the view of a capture that names none.
#[test]
fn a_capture_that_names_no_view_goes_to_the_only_one() {
    let (mut world, main, mission) = two_views();
    let (main, mission) = (world.ids[main], world.ids[mission]);
    assert_eq!(view_of_capture(None, &[]), Ok(None));
    assert_eq!(view_of_capture(None, &[main]), Ok(Some(main)));
    assert_eq!(view_of_capture(None, &[main, mission]), Err(Refusal::NoView));
    assert_eq!(view_of_capture(Some(mission), &[main, mission]), Ok(Some(mission)));
    // What was recorded in no view is in none, until somebody includes it or says something of it there.
    let loose = world.thing(None);
    for view in 0..world.ids.len() {
        assert!(!world.sees(view, loose));
    }
}

/// R1201 (G9): two sayings of one capture that are about each other.
#[test]
fn sayings_in_a_circle_are_not_seen_and_bring_nothing_in() {
    let (mut world, main, mission) = two_views();
    let job = world.thing(Some(main));
    let of = |nth: usize| Entry {
        date: None,
        links: vec![(v::SUBJECT, To::New(nth)), (v::FIELD, To::There(job))],
    };
    // The third is about the circle, and the last about itself.
    let made = world.capture(Some(mission), &[of(1), of(0), of(0), of(3)]);
    for (nth, at) in made[..4].iter().enumerate() {
        assert!(!world.sees(mission, *at), "{nth}");
        assert_eq!(
            about(&world.told(world.now()), world.ids[*at]),
            Ok(BTreeSet::new()),
            "{nth}"
        );
    }
    assert!(!world.sees(mission, job));
    world.include(mission, job);
    assert!(!world.sees(mission, made[0]));
    // Of what several corrections name, one way out is enough.
    let confirms = |to: &[To]| Entry {
        date: None,
        links: to.iter().map(|to| (v::CONFIRMS, *to)).collect(),
    };
    let circle = [confirms(&[To::New(1)]), confirms(&[To::New(0), To::There(job)])];
    let made = world.capture(Some(mission), &circle);
    assert!(world.sees(mission, made[0]) && world.sees(mission, made[1]));
}

/// K64: Ada cleans up in the mission itself. If a removal brought in what it is about, that would do nothing.
#[test]
fn a_withdrawal_or_a_removal_brings_nothing_in() {
    let (mut world, main, mission) = two_views();
    let (tom, job, why) = (
        world.thing(Some(main)),
        world.thing(Some(main)),
        world.thing(Some(main)),
    );
    for role in [v::REMOVES, v::WITHDRAWS] {
        let fact = world.fact(Some(mission), tom, job);
        assert!(world.sees(mission, tom));
        let gone = world.say(Some(mission), &[(role, fact)]);
        assert!(!world.sees(mission, tom) && !world.sees(mission, gone), "{role:?}");
        // Neither does a remark on it, a correction of it, or a confirmation.
        world.fact(Some(mission), gone, why);
        assert!(world.sees(mission, why) && !world.sees(mission, tom), "{role:?}");
        world.say(Some(mission), &[(v::CONFIRMS, gone)]);
        world.say(Some(mission), &[(v::REPLACES, gone), (role, fact)]);
        assert!(!world.sees(mission, tom), "{role:?}");
    }
    // Somebody who rewrites a note of another view finds it where they did so.
    let note = world.thing(Some(main));
    let rewritten = world.say(Some(mission), &[(v::REPLACES, note)]);
    assert!(world.sees(mission, note) && world.sees(mission, rewritten));
}

/// R1202 (G5): the only fact about Tom in the mission is removed.
#[test]
fn a_question_for_history_finds_what_was_removed() {
    let (mut world, main, mission) = two_views();
    let (tom, job) = (world.thing(Some(main)), world.thing(Some(main)));
    for role in [v::REMOVES, v::WITHDRAWS] {
        let fact = world.fact(Some(mission), tom, job);
        let gone = world.say(Some(mission), &[(role, fact)]);
        for at in [tom, fact, gone] {
            assert!(!world.sees(mission, at), "{role:?}");
            assert!(world.sees_at(history(&world), mission, at), "{role:?}");
        }
    }
    // Through a view that includes the mission too, but who left a list is not on it.
    let (over, list, ben) = (world.view(Some(main)), world.thing(Some(main)), world.thing(Some(main)));
    world.include(over, mission);
    world.include(over, list);
    let membership = world.say(Some(main), &[(v::SET, list), (v::MEMBER, ben)]);
    assert!(world.sees(over, ben));
    world.say(Some(main), &[(v::REMOVES, membership)]);
    assert!(world.sees_at(history(&world), over, tom) && !world.sees(over, tom));
    assert!(!world.sees_at(history(&world), over, ben));
    world.exclude(mission, tom);
    assert!(
        !world.sees_at(history(&world), mission, tom),
        "what was taken out stays out"
    );
}

/// R1203 (G10): only a merge makes two datums one, and it does so in each view, whoever recorded it.
#[test]
fn a_suggestion_merges_nothing_and_a_merge_does_everywhere() {
    let (mut world, main, mission) = two_views();
    let program = world.thing(Some(main));
    let (ann, anna, same) = (
        world.thing(Some(main)),
        world.thing(Some(mission)),
        world.thing(Some(main)),
    );
    let by_program =
        |world: &mut World, links: &[(Id, usize)]| world.try_capture(Some(main), program, &[entry(links)]).unwrap()[0];
    by_program(&mut world, &[(v::SUBJECT, ann), (v::FIELD, same), (v::VALUE, anna)]);
    assert!(!world.sees(mission, ann));
    let merge = by_program(&mut world, &[(v::DUPLICATE, ann), (v::OF, anna)]);
    assert!(world.sees(mission, ann) && world.sees(mission, merge));
    world.exclude(mission, ann);
    assert!(!world.sees(mission, anna), "both are taken out as one");
    world.say(Some(main), &[(v::WITHDRAWS, merge)]);
    assert!(world.sees(mission, anna) && !world.sees(mission, ann));
}

/// K64, K65: a question about the past is told what was in the view then.
#[test]
fn a_question_about_the_past_is_told_what_was_in_the_view_then() {
    let (mut world, main, mission) = two_views();
    let (list, tom) = (world.thing(Some(main)), world.thing(Some(main)));
    world.include(mission, list);
    let dates = [100, 200].map(|date| Entry {
        date: Some(date * 86_400_000_000),
        links: vec![],
    });
    let dates = world.capture(None, &dates);
    let from_to = [(v::STARTS_AT, dates[0]), (v::ENDS_AT, dates[1])];
    world.say(
        Some(main),
        &[&[(v::SET, list), (v::MEMBER, tom)][..], &from_to].concat(),
    );
    let on = |day: i64| crate::model::Moment {
        date: day * 86_400_000_000,
        ..world.now()
    };
    assert_eq!(
        [50, 100, 150, 200].map(|day| world.sees_at(on(day), mission, tom)),
        [false, true, true, false]
    );
    let before = world.now();
    world.exclude(mission, list);
    let on_then = crate::model::Moment {
        date: before.date / 2,
        ..before
    };
    assert!(world.sees_at(on_then, mission, list) && !world.sees(mission, list));
    let told = world.told(world.now());
    assert_eq!(
        is_in(&told, world.look(mission, world.now()), world.ids[list]),
        Ok(false)
    );
}
