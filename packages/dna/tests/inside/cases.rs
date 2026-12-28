//! The definition by hand: each row of the table of kinds, and each case that had to be decided.

use crate::{
    model::{Moment, Next},
    world::{entry, Entry, To, World},
};
use dna::{
    ask::{
        inside::{about, can_take_out, is_in, members_seen, view_of_capture, Keys, Recorded},
        Refusal,
    },
    capture::{Capture, CaptureRefusal, NewDatum, Ref},
    datum::{vocabulary as v, Id},
};
use std::collections::BTreeSet;

/// A store with the view `main`, and one more view.
fn two_views() -> (World, usize, usize) {
    let mut world = World::in_both();
    let main = world.view();
    let mission = world.view();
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
    assert!(
        keys(&world, both[2]).is_empty() && world.model.is_thing(both[2]),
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
    let third = world.view();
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

/// K64: a recording is a thing of the view that it was made in, and what it recorded does not go on through it.
#[test]
fn a_recording_is_in_the_view_that_it_was_made_in() {
    let (mut world, main, mission) = two_views();
    let (tom, job) = (world.thing(Some(main)), world.thing(Some(main)));
    let made = world.capture(Some(mission), &[entry(&[(v::SUBJECT, tom), (v::FIELD, job)])]);
    assert!(world.sees(mission, made[1]) && !world.sees(main, made[1]));
    assert!(world.sees(main, made[0]), "the fact is seen where its recording is not");
    world.say(Some(main), &[(v::WITHDRAWS, made[0])]);
    assert!(!world.sees(mission, tom) && world.sees(mission, made[1]));
}

/// R1192: Ada notes in the mission where an import came from. The rows of the import stay where they were recorded.
#[test]
fn a_fact_about_an_import_brings_in_none_of_its_rows() {
    let (mut world, main, mission) = two_views();
    let source = world.thing(Some(main));
    let rows = [(); 3].map(|()| Entry::default());
    let import = world.capture(Some(main), &rows);
    let fact = world.fact(Some(mission), import[3], source);
    assert!(world.sees(mission, fact) && world.sees(mission, import[3]));
    assert!(import[..3].iter().all(|row| !world.sees(mission, *row)));
    // Neither does including the recording.
    let (other, import) = (world.view(), world.capture(Some(main), &rows));
    world.include(other, import[3]);
    assert!(world.sees(other, import[3]));
    assert!(import[..3].iter().all(|row| !world.sees(other, *row)));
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

/// K64: what stands in the place of an entry says what that one brings in.
#[test]
fn an_entry_that_was_replaced_brings_in_what_the_new_one_is_about() {
    for in_mission in [true, false] {
        let (mut world, main, mission) = two_views();
        let place = Some(if in_mission { mission } else { main });
        let [crew, tom, ben, text] = [(); 4].map(|()| world.thing(Some(main)));
        let on_crew = |who: usize| [(v::SET, crew), (v::MEMBER, who)];
        let wrong = world.say(Some(mission), &on_crew(tom));
        assert!(world.sees(mission, tom) && !world.sees(mission, ben));
        let right = world.say(place, &[&on_crew(ben)[..], &[(v::REPLACES, wrong)]].concat());
        assert!(!world.sees(mission, tom), "nothing that holds is about them");
        assert!(world.sees(mission, ben) && world.sees(mission, right) && !world.sees(mission, wrong));
        for at in [tom, wrong, ben, right] {
            assert!(world.sees_at(history(&world), mission, at));
        }
        // A replacement that names nothing says it of the one before it, and not of the first.
        let again = world.say(place, &[(v::REPLACES, right)]);
        assert!(world.sees(mission, ben) && world.sees(mission, again) && !world.sees(mission, tom));
        world.say(Some(main), &[(v::REMOVES, again)]);
        assert!(!world.sees(mission, ben) && !world.sees(mission, tom));
        // An alias that was given to the wrong one.
        let wrong = world.say(Some(mission), &[(v::ALIAS, text), (v::OF, tom)]);
        assert!(world.sees(mission, tom));
        world.say(place, &[(v::ALIAS, text), (v::OF, ben), (v::REPLACES, wrong)]);
        assert!(!world.sees(mission, tom) && world.sees(mission, ben));
    }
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
fn a_correction_of_several_is_seen_when_one_is() {
    let (mut world, main, mission) = two_views();
    let (inside, outside) = (world.thing(Some(mission)), world.thing(Some(main)));
    for role in [v::REMOVES, v::WITHDRAWS, v::CONFIRMS] {
        let both = world.say(Some(main), &[(role, inside), (role, outside)]);
        assert!(world.sees_at(history(&world), mission, both), "{role:?}");
        let one = world.say(Some(main), &[(role, outside)]);
        assert!(!world.sees_at(history(&world), mission, one), "{role:?}");
    }
}

fn history(world: &World) -> Moment {
    Moment {
        for_history: true,
        ..world.now()
    }
}

/// R1196: a view through a view, always as it is now, one way only.
#[test]
fn a_view_that_is_included_gives_all_that_is_in_it() {
    let (mut world, main, mission) = two_views();
    let crew = world.view();
    let team = world.view();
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
    assert!(!world.sees(mission, mara) && !world.sees(mission, crew));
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
    let other = world.view();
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
    // A list that is only in the view, and not included, brings no member.
    let list = world.thing(Some(mission));
    world.say(Some(main), &[(v::SET, list), (v::MEMBER, mara)]);
    assert!(world.sees(mission, list) && !world.sees(mission, mara));
    world.say(Some(main), &[(v::REMOVES, teams)]);
    assert!(!world.sees(mission, ben) && !world.sees(mission, teams));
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
    let (list, other) = (world.thing(Some(main)), world.view());
    world.say(Some(main), &[(v::SET, list), (v::MEMBER, tom)]);
    world.include(mission, list);
    world.fact(Some(other), tom, job);
    world.include(mission, other);
    world.include(mission, fact);
    assert!(!world.sees(mission, tom), "nor does a list, a view or a saying");
    // Another view includes both: what one takes out can come through the other.
    let both = world.view();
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
    let at_once = [(v::VIEW, mission), (v::INCLUDES, tom), (v::EXCLUDES, tom)];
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
    let before = Moment {
        capture: world.model.all[inclusion].capture - 2,
        ..world.now()
    };
    let refused = can_take_out(&world.told(before), world.ids[mission], world.ids[fact]);
    assert_eq!(refused, Err(Refusal::NotHeld(world.ids[fact])));
}

/// Where the next capture is recorded, as the function and the model both say.
fn recorded_in(world: &World, has_view: bool, next: &Next) -> Result<Option<usize>, ()> {
    let ids = |those: &[usize]| -> Vec<Id> { those.iter().map(|at| world.ids[*at]).collect() };
    let id = |at: Option<usize>| at.map(|at| world.ids[at]);
    let told = view_of_capture(Recorded {
        is_copy: next.is_copy,
        named: id(next.named),
        sets_up: &ids(&next.sets_up),
        changes: id(next.changes),
        erases: next.erases,
        fixed: id(next.fixed),
        has_view,
    });
    let answer = world.model.at(world.now()).view_of_next(next);
    assert_eq!(told.clone().ok(), answer.ok().map(id));
    assert!(told.is_ok() || told == Err(Refusal::NoView));
    answer
}

/// R1200, R1213: a capture that the first six lines all fit. Line by line, what fits is taken from it, and the next line decides.
/// It is so in a store with no view, with one, and with several.
#[test]
fn the_first_line_that_fits_says_where_a_capture_is_recorded() {
    let mut world = World::in_both();
    // Any datum can stand for these views.
    let [named, new, second, changed, fixed] = [(); 5].map(|()| world.thing(None));
    for has_view in [false, true, true] {
        let mut next = Next {
            is_copy: true,
            named: Some(named),
            sets_up: vec![new, second],
            changes: Some(changed),
            erases: true,
            fixed: Some(fixed),
        };
        assert_eq!(recorded_in(&world, has_view, &next), Ok(None), "a copy");
        next.is_copy = false;
        let erasures = world.word(v::ERASURES);
        assert_eq!(recorded_in(&world, has_view, &next), Ok(Some(erasures)), "an erasure");
        next.erases = false;
        assert_eq!(recorded_in(&world, has_view, &next), Ok(Some(named)));
        next.named = None;
        assert_eq!(recorded_in(&world, has_view, &next), Ok(Some(new)));
        next.sets_up.clear();
        assert_eq!(recorded_in(&world, has_view, &next), Ok(Some(changed)));
        next.changes = None;
        assert_eq!(recorded_in(&world, has_view, &next), Ok(Some(fixed)));
        world.view();
    }
}

/// R1200, R1277 (F352, F354): a copy is in no view and an erasure in the view of erasures, and neither is refused when it names
/// no view, however many views are there.
#[test]
fn a_copy_is_in_no_view_and_an_erasure_in_that_of_erasures() {
    let mut world = World::in_both();
    for has_view in [false, true, true] {
        for (is_copy, erases) in [(true, false), (false, true)] {
            let next = Next {
                is_copy,
                erases,
                ..Next::default()
            };
            let view = erases.then(|| world.word(v::ERASURES));
            assert_eq!(recorded_in(&world, has_view, &next), Ok(view));
        }
        world.view();
    }
}

/// R1200, R1214 (G8): the last lines. No view is taken by itself, also not the only one, and DNA records nothing then.
#[test]
fn a_capture_that_names_no_view_is_refused_when_there_is_one() {
    let mut world = World::in_both();
    let plain = Next::default();
    assert_eq!(recorded_in(&world, false, &plain), Ok(None));
    let main = world.view();
    assert_eq!(recorded_in(&world, true, &plain), Err(()));
    let mission = world.view();
    assert_eq!(recorded_in(&world, true, &plain), Err(()));
    // One that is removed is not taken by itself either. When it is named, it is taken.
    world.say(None, &[(v::REMOVES, mission)]);
    assert_eq!(recorded_in(&world, true, &plain), Err(()));
    let named = Next {
        named: Some(mission),
        ..plain
    };
    assert_eq!(recorded_in(&world, true, &named), Ok(Some(mission)));
    let loose = NewDatum::saying("a note");
    let capture = |view: Option<usize>| Capture {
        datums: vec![loose.clone()],
        by: Some(Ref::Held(world.ids[world.ada])),
        view: view.map(|view| world.ids[view]),
        ..Capture::default()
    };
    let refused = world.store.capture(&capture(None), 0);
    assert_eq!(refused, Err(CaptureRefusal::Asking(Refusal::NoView)));
    let made = world.store.capture(&capture(Some(mission)), 0);
    assert_eq!(made.unwrap().recording.view, Some(world.ids[mission]));
}

/// R1200, R1213: a new view that becomes a part of the mission. It is recorded in itself, and the mission says apart from that
/// that it includes the view.
#[test]
fn a_new_view_that_is_a_part_of_another_one_is_empty() {
    let (mut world, main, mission) = two_views();
    let ben = world.thing(Some(mission));
    world.include(mission, ben);
    let made = world.empty_view();
    let scratch = made[0];
    let inclusion = world.include(mission, scratch);

    // Beside the words of DNA, which are in every view, it has itself, its type, and its recording.
    let words = 0..world.ada;
    for at in (0..world.ids.len()).filter(|at| !words.contains(at)) {
        assert_eq!(world.sees(scratch, at), made.contains(&at), "{at}");
    }
    assert!(world.sees(mission, scratch) && world.sees(mission, inclusion));

    let note = world.thing(Some(scratch));
    assert!(world.sees(scratch, note) && world.sees(mission, note));
    let other = world.thing(Some(mission));
    assert!(world.sees(mission, other) && !world.sees(scratch, other));
    world.check(world.now(), &[main, mission, scratch], "a part of another one");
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
    let (over, list, ben) = (world.view(), world.thing(Some(main)), world.thing(Some(main)));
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
    world.say(Some(main), &[(v::REMOVES, merge)]);
    assert!(!world.sees(mission, anna), "a removal does not part them");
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
    let on = |day: i64| Moment {
        date: day * 86_400_000_000,
        ..world.now()
    };
    assert_eq!(
        [50, 100, 150, 200].map(|day| world.sees_at(on(day), mission, tom)),
        [false, true, true, false]
    );
    let before = world.now();
    world.exclude(mission, list);
    let on_then = Moment {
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

/// K61, K65: Tom joins the crew at the third chapter of a story, and the view includes the crew.
#[test]
fn a_list_in_a_story_is_read_on_the_timeline_of_that_story() {
    let (mut world, main, mission) = two_views();
    let [crew, mara, tom, king, place] = [(); 5].map(|()| world.thing(Some(main)));
    let (story, chapters, _) = world.story(Some(main), 4);
    let other = world.thing(Some(main));
    world.include(mission, crew);
    world.include(mission, place);
    world.say(Some(main), &[(v::SET, crew), (v::MEMBER, mara)]);
    let joins = [(v::SET, crew), (v::MEMBER, tom), (v::CLAIMED_IN, story)];
    world.say(Some(main), &[&joins[..], &[(v::STARTS_AT, chapters[2])]].concat());
    world.say(Some(main), &[(v::SET, crew), (v::MEMBER, king), (v::CLAIMED_IN, other)]);
    let now = world.now();
    let sees = |scopes: [Option<usize>; 2], chapter: Option<usize>| {
        let moment = Moment { scopes, chapter, ..now };
        [mara, tom, king, place].map(|at| world.sees_at(moment, mission, at))
    };
    assert_eq!(sees([None, None], None), [true, false, false, true], "no story");
    assert_eq!(sees([Some(story), None], None), [true, true, false, true], "the end");
    assert_eq!(sees([Some(story), None], Some(chapters[1])), [true, false, false, true]);
    assert_eq!(sees([Some(story), None], Some(chapters[2])), [true, true, false, true]);
    assert_eq!(sees([Some(other), None], None), [true, false, true, true]);
    assert_eq!(sees([Some(story), Some(other)], None), [true, true, true, true]);
}

/// K61: what the view itself says is of no scope. A chapter is no date, so dates are read at the present for it. The mission
/// includes the crew. Tom is on it until 2079, Ann is included until then, and Eve from 2093 on. The only fact about Mara is
/// removed until 2079.
#[test]
fn dates_are_read_at_the_present_when_a_chapter_is_asked_about() {
    let (mut world, main, mission) = two_views();
    let [crew, tom, ann, eve, mara, ben] = [(); 6].map(|()| world.thing(Some(main)));
    let (story, chapters, _) = world.story(Some(main), 3);
    let day = |day: i64| Entry {
        date: Some(day * 86_400_000_000),
        links: vec![],
    };
    let dates = world.capture(None, &[day(40_000), day(45_000)]);
    world.include(mission, crew);
    let until = |links: [(Id, usize); 2]| [&links[..], &[(v::ENDS_AT, dates[0])]].concat();
    world.say(None, &until([(v::SET, crew), (v::MEMBER, tom)]));
    world.say(None, &until([(v::VIEW, mission), (v::INCLUDES, ann)]));
    world.say(
        None,
        &[(v::VIEW, mission), (v::INCLUDES, eve), (v::STARTS_AT, dates[1])],
    );
    // What a view says is regarded whatever its scope is.
    world.say(None, &[(v::VIEW, mission), (v::INCLUDES, ben), (v::CLAIMED_IN, story)]);
    let fact = world.fact(Some(mission), mara, crew);
    world.say(None, &[(v::REMOVES, fact), (v::ENDS_AT, dates[0])]);
    for (present, expected) in [
        (20_000, [true, true, false, false, true]),
        (42_000, [false, false, false, true, true]),
        (50_000, [false, false, true, true, true]),
    ] {
        let today = Moment {
            date: present * 86_400_000_000,
            ..world.now()
        };
        let in_story = Moment {
            scopes: [Some(story), None],
            ..today
        };
        let in_chapter = Moment {
            chapter: Some(chapters[1]),
            ..in_story
        };
        for moment in [today, in_story, in_chapter] {
            let seen = [tom, ann, eve, mara, ben].map(|at| world.sees_at(moment, mission, at));
            assert_eq!(seen, expected, "{moment:?}");
        }
    }
}

/// K61 (ask#R223): a word of a view and two removals of the story start or end at a chapter. A chapter is no date, so none of
/// them ever holds, whatever is asked: Tom is not in, and Ann and Ben are.
#[test]
fn what_starts_or_ends_at_a_chapter_does_not_hold_on_dates() {
    let (mut world, main, mission) = two_views();
    let [tom, eve, ann, ben] = [(); 4].map(|()| world.thing(Some(main)));
    let (story, chapters, _) = world.story(Some(main), 3);
    for (who, role) in [(tom, v::STARTS_AT), (eve, v::ENDS_AT)] {
        let word = [(v::VIEW, mission), (v::INCLUDES, who)];
        world.say(
            None,
            &[&word[..], &[(v::CLAIMED_IN, story), (role, chapters[1])]].concat(),
        );
    }
    for (who, role) in [(ann, v::STARTS_AT), (ben, v::ENDS_AT)] {
        world.include(mission, who);
        world.say(None, &[(v::REMOVES, who), (v::CLAIMED_IN, story), (role, chapters[1])]);
    }
    for chapter in [None, Some(chapters[0]), Some(chapters[1]), Some(chapters[2])] {
        for scope in [None, Some(story)] {
            if chapter.is_some() && scope.is_none() {
                continue;
            }
            let moment = Moment {
                scopes: [scope, None],
                chapter,
                ..world.now()
            };
            let seen = [tom, eve, ann, ben].map(|at| world.sees_at(moment, mission, at));
            assert_eq!(seen, [false, false, true, true], "{moment:?}");
        }
    }
}

/// K65: what is said of a view is seen in it, wherever it was recorded.
#[test]
fn a_view_is_in_itself() {
    let (mut world, main, mission) = two_views();
    let current_date = world.thing(Some(mission));
    let fact = world.fact(Some(main), mission, current_date);
    assert!(world.sees(mission, mission) && world.sees(mission, fact));
    // It does not take itself out.
    world.exclude(mission, mission);
    assert!(world.sees(mission, fact));
    let can = |of: usize| can_take_out(&world.told(world.now()), world.ids[of], world.ids[mission]).unwrap();
    assert!(!can(mission) && can(main));
}

/// K66: a membership with two members, of whom one is taken out.
#[test]
fn a_membership_is_seen_with_the_members_that_are() {
    let (mut world, main, mission) = two_views();
    let [crew, mara, ben] = [(); 3].map(|()| world.thing(Some(main)));
    let both = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, mara), (v::MEMBER, ben)]);
    let shown = |world: &World| {
        let told = world.told(world.now());
        members_seen(&told, world.look(mission, world.now()), world.ids[both]).unwrap()
    };
    assert_eq!(shown(&world), [world.ids[mara], world.ids[ben]]);
    world.exclude(mission, ben);
    assert!(world.sees(mission, both) && world.sees(mission, mara) && !world.sees(mission, ben));
    assert_eq!(shown(&world), [world.ids[mara]]);
    world.exclude(mission, mara);
    assert!(!world.sees(mission, both), "no member is left");
    world.include(mission, mara);
    world.exclude(mission, crew);
    assert!(!world.sees(mission, both), "the list is needed");
}

/// K65: two crews have Tom, and the one that is included later took them out.
#[test]
fn what_one_view_takes_out_can_come_through_another() {
    for takes_out in [0, 1] {
        let (mut world, main, mission) = two_views();
        let tom = world.thing(Some(main));
        let crews = [(); 2].map(|()| world.view());
        for crew in crews {
            world.include(crew, tom);
            world.include(mission, crew);
        }
        world.exclude(crews[takes_out], tom);
        assert!(world.sees(mission, tom), "{takes_out}");
    }
}

/// R1199: what a view says holds for each view that it is merged with.
#[test]
fn a_saying_can_be_taken_out_of_a_view_that_is_merged_with_the_one_that_includes_it() {
    let (mut world, main, mission) = two_views();
    let other = world.view();
    let [tom, job] = [(); 2].map(|()| world.thing(Some(main)));
    let fact = world.fact(Some(main), tom, job);
    world.include(other, fact);
    let can =
        |world: &World, at: usize| can_take_out(&world.told(world.now()), world.ids[mission], world.ids[at]).unwrap();
    assert!(!can(&world, fact) && can(&world, other));
    world.say(Some(main), &[(v::DUPLICATE, other), (v::OF, mission)]);
    assert!(can(&world, fact) && !can(&world, other), "the two are one view now");
}

/// K61 (ask#R972): Tom goes from one crew to another, and what a view says is followed by something else.
#[test]
fn what_follows_a_membership_or_an_inclusion_ends_it() {
    let (mut world, main, mission) = two_views();
    let [first, second, third, tom, ben] = [(); 5].map(|()| world.thing(Some(main)));
    world.include(mission, first);
    let was = world.say(Some(main), &[(v::SET, first), (v::MEMBER, tom)]);
    assert!(world.sees(mission, tom));
    let goes = world.say(Some(main), &[(v::SET, second), (v::MEMBER, tom), (v::FOLLOWS, was)]);
    assert!(!world.sees(mission, tom));
    // What was removed by its start never held, so it ended nothing.
    world.say(Some(main), &[(v::REMOVES, goes)]);
    assert!(world.sees(mission, tom));
    let inclusion = world.include(mission, ben);
    assert!(world.sees(mission, ben));
    world.say(
        Some(mission),
        &[(v::VIEW, mission), (v::INCLUDES, second), (v::FOLLOWS, inclusion)],
    );
    assert!(world.sees(mission, second) && !world.sees(mission, ben));
    // Of several that one replaced, the first says what follows it.
    let other = world.say(Some(main), &[(v::SET, first), (v::MEMBER, ben)]);
    world.say(Some(main), &[(v::SET, third), (v::MEMBER, ben), (v::FOLLOWS, other)]);
    assert!(!world.sees(mission, ben));
    let both = [
        (v::SET, first),
        (v::MEMBER, ben),
        (v::REPLACES, was),
        (v::REPLACES, other),
    ];
    let both = world.say(Some(main), &both);
    assert!(world.sees(mission, ben));
    world.say(Some(main), &[(v::WITHDRAWS, both)]);
    let both = [
        (v::SET, first),
        (v::MEMBER, ben),
        (v::REPLACES, other),
        (v::REPLACES, was),
    ];
    world.say(Some(main), &both);
    assert!(!world.sees(mission, ben));
}

/// K61 (ask#R1032): two removals that remove each other, because one replaced what the other removes.
#[test]
fn of_removals_in_a_circle_the_later_one_counts() {
    let (mut world, main, mission) = two_views();
    let [crew, tom] = [(); 2].map(|()| world.thing(Some(main)));
    world.include(mission, crew);
    let membership = world.say(Some(main), &[(v::SET, crew), (v::MEMBER, tom)]);
    let first = world.say(Some(main), &[(v::REMOVES, membership)]);
    let back = world.say(Some(main), &[(v::REMOVES, first)]);
    assert!(world.sees(mission, tom));
    let again = [(v::REPLACES, first), (v::REMOVES, membership), (v::REMOVES, back)];
    world.say(Some(main), &again);
    assert!(!world.sees(mission, tom), "the one said last removes the other");
}

/// K64: an entry goes on bringing in when it ended, when it has not begun, and when it is of a story.
#[test]
fn an_entry_that_ended_still_brings_in() {
    let (mut world, main, mission) = two_views();
    let [crew, other, tom, ben] = [(); 4].map(|()| world.thing(Some(main)));
    let (story, chapters, _) = world.story(Some(main), 2);
    let was = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, tom)]);
    let goes = [(v::SET, other), (v::MEMBER, tom), (v::FOLLOWS, was)];
    world.say(Some(main), &goes);
    let joins = [
        (v::SET, crew),
        (v::MEMBER, ben),
        (v::CLAIMED_IN, story),
        (v::STARTS_AT, chapters[1]),
    ];
    world.say(Some(mission), &joins);
    assert!(world.sees(mission, tom) && world.sees(mission, was) && world.sees(mission, ben));
}

/// R1208: the view includes Tom, takes them out, and somebody corrects the older of the two, or the other way round.
#[test]
fn a_correction_of_what_a_view_said_keeps_its_place() {
    for is_out in [true, false] {
        let (mut world, main, mission) = two_views();
        let [tom, ben, date] = [(); 3].map(|()| world.thing(Some(main)));
        let excludes = v::EXCLUDES;
        let (old, new) = if is_out {
            (v::INCLUDES, excludes)
        } else {
            (excludes, v::INCLUDES)
        };
        let first = world.say(Some(mission), &[(v::VIEW, mission), (old, tom)]);
        let second = world.say(Some(mission), &[(v::VIEW, mission), (new, tom)]);
        assert_eq!(world.sees(mission, tom), !is_out);
        let corrects = |one: usize, role: Id, who: usize| {
            [(v::VIEW, mission), (role, who), (v::BECAUSE, date), (v::REPLACES, one)]
        };
        // Also a correction of the correction, and one in another view.
        let again = world.say(Some(mission), &corrects(first, old, tom));
        assert_eq!(world.sees(mission, tom), !is_out);
        let again = world.say(Some(main), &corrects(again, old, tom));
        assert_eq!(world.sees(mission, tom), !is_out);
        // It is so for a thing that is new in the correction as well.
        world.say(Some(mission), &[(v::VIEW, mission), (new, ben)]);
        let both = [&corrects(again, old, tom)[..], &[(old, ben)]].concat();
        let both = world.say(Some(mission), &both);
        assert_eq!([tom, ben].map(|who| world.sees(mission, who)), [!is_out; 2]);
        // Once the newer one is gone, the older one decides, at the place that it always had.
        let gone = world.say(Some(mission), &[(v::REMOVES, second)]);
        assert_eq!(world.sees(mission, tom), is_out);
        world.say(Some(mission), &[(v::REMOVES, gone)]);
        // A correction that is removed says nothing, and what it corrected stays corrected.
        world.say(Some(mission), &[(v::REMOVES, both)]);
        assert_eq!([tom, ben].map(|who| world.sees(mission, who)), [!is_out; 2]);
        // One that corrects both has the place of the later one.
        let later = world.say(Some(mission), &[(v::VIEW, mission), (old, tom)]);
        assert_eq!(world.sees(mission, tom), is_out);
        let of_both = [&corrects(second, new, tom)[..], &[(v::REPLACES, later)]].concat();
        world.say(Some(mission), &of_both);
        assert_eq!(world.sees(mission, tom), !is_out);
    }
}

/// K72: a correction always keeps its place. The view had Tom, took them out, had Ben in the first place, and Tom again.
#[test]
fn a_thing_that_a_correction_left_out_comes_back_in_its_old_place() {
    let (mut world, main, mission) = two_views();
    let [tom, ben] = [(); 2].map(|()| world.thing(Some(main)));
    let includes = |who: usize, one: usize| [(v::VIEW, mission), (v::INCLUDES, who), (v::REPLACES, one)];
    let first = world.include(mission, tom);
    world.exclude(mission, tom);
    let second = world.say(Some(mission), &includes(ben, first));
    assert!(!world.sees(mission, tom) && world.sees(mission, ben));
    world.say(Some(mission), &includes(tom, second));
    assert!(!world.sees(mission, tom) && !world.sees(mission, ben));
}

/// R1208: Ben is included by mistake, Tom is taken out, and then "Ben" is corrected to "Tom".
#[test]
fn a_correction_to_what_was_taken_out_since_does_not_bring_it_in() {
    let (mut world, main, mission) = two_views();
    let [tom, ben] = [(); 2].map(|()| world.thing(Some(main)));
    let wrong = world.include(mission, ben);
    world.exclude(mission, tom);
    let right = [(v::VIEW, mission), (v::INCLUDES, tom), (v::REPLACES, wrong)];
    world.say(Some(mission), &right);
    assert!(!world.sees(mission, tom) && !world.sees(mission, ben));
    world.include(mission, tom);
    assert!(world.sees(mission, tom));
}

/// K72: a saying that the view includes is taken out, and then the inclusion is corrected.
#[test]
fn a_correction_keeps_its_place_for_a_saying_too() {
    let (mut world, main, mission) = two_views();
    let [crew, tom] = [(); 2].map(|()| world.thing(Some(main)));
    let membership = world.say(Some(main), &[(v::SET, crew), (v::MEMBER, tom)]);
    let first = world.include(mission, membership);
    world.exclude(mission, membership);
    assert!(!world.sees(mission, tom));
    let again = [(v::VIEW, mission), (v::INCLUDES, membership), (v::REPLACES, first)];
    world.say(Some(mission), &again);
    assert!(!world.sees(mission, tom));
}

/// R1208: an inclusion of Tom is moved from one view to the other. It is a new word there, said when it was moved.
#[test]
fn an_inclusion_that_is_moved_to_another_view_is_new_there() {
    for is_moved_first in [true, false] {
        let (mut world, main, mission) = two_views();
        let tom = world.thing(None);
        let moved = |to: usize, one: usize| [(v::VIEW, to), (v::REPLACES, one)];
        let first = world.include(main, tom);
        if !is_moved_first {
            world.exclude(mission, tom);
        }
        let there = world.say(None, &moved(mission, first));
        assert!(world.sees(mission, tom));
        if is_moved_first {
            world.exclude(mission, tom);
        }
        assert_eq!(world.sees(mission, tom), !is_moved_first);
        // A correction in the same view keeps the place from then on.
        let again = world.say(None, &[(v::REPLACES, there)]);
        assert_eq!(world.sees(mission, tom), !is_moved_first);
        world.exclude(mission, tom);
        let again = world.say(None, &[(v::REPLACES, again)]);
        assert!(!world.sees(mission, tom));
        // Moved away and back, it is new once more.
        let away = world.say(None, &moved(main, again));
        assert!(!world.sees(mission, tom));
        world.say(None, &moved(mission, away));
        assert!(world.sees(mission, tom));
    }
}

/// K72: a correction of a correction names one thing in place of two that were said at different places. The last one decides.
#[test]
fn one_thing_in_place_of_two_has_the_last_place_of_them() {
    let (mut world, _, mission) = two_views();
    let [tom, ben, ann, reason] = [(); 4].map(|()| world.thing(None));
    let first = world.include(mission, ben);
    world.exclude(mission, ann);
    let second = world.include(mission, tom);
    let both = [(v::REPLACES, first), (v::REPLACES, second), (v::BECAUSE, reason)];
    let both = world.say(None, &both);
    let last = world.say(None, &[(v::REPLACES, both), (v::INCLUDES, ann)]);
    assert_eq!(
        [tom, ben, ann].map(|who| world.sees(mission, who)),
        [false, false, true]
    );
    world.exclude(mission, ann);
    world.say(None, &[(v::REPLACES, last)]);
    assert!(!world.sees(mission, ann));
}

/// K69, K72, Q75 (F344): an inclusion is moved to a view that had taken Tom out, and then one datum replaces both views. They
/// are one from then on, so the inclusion was always of this view, and has its first place.
#[test]
fn a_moved_inclusion_has_its_first_place_once_the_views_are_one() {
    let (mut world, _, mission) = two_views();
    let (crew, tom) = (world.view(), world.thing(None));
    let first = world.include(crew, tom);
    world.exclude(mission, tom);
    world.say(None, &[(v::REPLACES, first), (v::VIEW, mission)]);
    assert!(world.sees(mission, tom) && !world.sees(crew, tom));
    let both = world.say(None, &[(v::REPLACES, crew), (v::REPLACES, mission)]);
    assert!([mission, crew, both].iter().all(|view| !world.sees(*view, tom)));
}

/// R1208 (F342): one correction replaces two things that were said, of one view or of two. Each keeps its own place.
#[test]
fn each_thing_that_a_correction_says_keeps_its_own_place() {
    for (is_turned, is_one_view) in [(true, true), (true, false), (false, true), (false, false)] {
        let (mut world, _, mission) = two_views();
        let crew = if is_one_view { mission } else { world.view() };
        let [tom, ben, reason] = [(); 3].map(|()| world.thing(None));
        let first = world.include(mission, tom);
        world.exclude(mission, tom);
        let second = world.include(crew, ben);
        let (one, other) = if is_turned { (second, first) } else { (first, second) };
        let both = [(v::REPLACES, one), (v::REPLACES, other), (v::BECAUSE, reason)];
        let both = world.say(None, &both);
        assert!(!world.sees(mission, tom) && world.sees(crew, ben));
        world.exclude(crew, ben);
        // And one more correction of that one.
        world.say(None, &[(v::REPLACES, both)]);
        assert!(!world.sees(mission, tom) && !world.sees(crew, ben));
    }
}

/// R1208 (J5): one correction puts what the mission and the crew said into the mission. Only what the crew said is new there.
#[test]
fn of_what_a_correction_brings_together_only_what_was_moved_is_new() {
    let (mut world, _, mission) = two_views();
    let crew = world.view();
    let [tom, ann] = [(); 2].map(|()| world.thing(None));
    let of_crew = world.include(crew, tom);
    let of_mission = world.include(mission, ann);
    world.exclude(mission, tom);
    world.exclude(mission, ann);
    let both = [(v::REPLACES, of_mission), (v::REPLACES, of_crew), (v::VIEW, mission)];
    world.say(None, &both);
    assert!(world.sees(mission, tom) && !world.sees(mission, ann) && !world.sees(crew, tom));
}

/// R1208: one correction of three. When it says one thing in place of all of them, that has the last place of them.
#[test]
fn a_correction_of_three_says_each_at_its_place() {
    for is_same in [true, false] {
        let (mut world, _, mission) = two_views();
        let [tom, ben, ann, eve] = [(); 4].map(|()| world.thing(None));
        let first = world.include(mission, tom);
        let second = world.include(mission, ben);
        for who in [tom, ben, ann, eve] {
            world.exclude(mission, who);
        }
        let third = world.include(mission, ann);
        let mut all = vec![(v::REPLACES, third), (v::REPLACES, first), (v::REPLACES, second)];
        all.extend(is_same.then_some((v::INCLUDES, eve)));
        world.say(None, &all);
        let seen = [tom, ben, ann, eve].map(|who| world.sees(mission, who));
        assert_eq!(seen, [false, false, !is_same, is_same]);
    }
}

/// R1209: an included saying brings in what it would bring in as an entry of the view.
#[test]
fn an_included_saying_goes_with_its_correction() {
    let (mut world, main, mission) = two_views();
    let [crew, tom, ben, ann, list] = [(); 5].map(|()| world.thing(Some(main)));
    let on_crew = |who: usize| [(v::SET, crew), (v::MEMBER, who)];
    let wrong = world.say(Some(main), &on_crew(tom));
    // The same for a saying that is on an included list.
    let listed = world.say(Some(main), &on_crew(ann));
    world.include(mission, wrong);
    world.include(mission, list);
    world.say(Some(main), &[(v::SET, list), (v::MEMBER, listed)]);
    assert!(world.sees(mission, tom) && world.sees(mission, wrong) && world.sees(mission, ann));
    let right = world.say(Some(main), &[&on_crew(ben)[..], &[(v::REPLACES, wrong)]].concat());
    assert!(!world.sees(mission, tom) && world.sees(mission, ben) && world.sees(mission, right));
    for gone in [right, listed] {
        world.say(Some(main), &[(v::REMOVES, gone)]);
    }
    assert!([tom, ben, ann, crew].iter().all(|at| !world.sees(mission, *at)));
    assert!([tom, ben, ann, crew]
        .iter()
        .all(|at| world.sees_at(history(&world), mission, *at)));
}

/// K64: an entry is replaced on two ways that lead to one datum, and each way says something else.
#[test]
fn each_way_from_an_entry_to_what_stands_in_its_place_counts() {
    for is_first in [true, false] {
        let (mut world, main, mission) = two_views();
        let [crew, tom, ben] = [(); 3].map(|()| world.thing(Some(main)));
        let first = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, tom)]);
        let second = world.say(Some(main), &[(v::SET, crew), (v::MEMBER, ben), (v::REPLACES, first)]);
        assert!(!world.sees(mission, tom) && world.sees(mission, ben));
        let mut both = [(v::REPLACES, first), (v::REPLACES, second)];
        if is_first {
            both.reverse();
        }
        world.say(Some(main), &both);
        assert!(world.sees(mission, tom) && world.sees(mission, ben));
    }
}

/// K68: a view includes the record that removed a message, and it is there for that.
#[test]
fn an_included_removal_brings_in_what_it_removed() {
    for role in [v::REMOVES, v::WITHDRAWS] {
        let (mut world, main, mission) = two_views();
        let [message, list, other] = [(); 3].map(|()| world.thing(Some(main)));
        let gone = world.say(Some(main), &[(role, message)]);
        world.include(mission, gone);
        assert!(world.sees(mission, gone) && world.sees(mission, message));
        // The same for one that is on an included list.
        let listed = world.say(Some(main), &[(role, other)]);
        world.include(mission, list);
        world.say(Some(main), &[(v::SET, list), (v::MEMBER, listed)]);
        assert!(world.sees(mission, listed) && world.sees(mission, other));
        // Once it is withdrawn itself, it brings in nothing.
        world.say(Some(main), &[(v::WITHDRAWS, gone)]);
        assert!(!world.sees(mission, gone) && !world.sees(mission, message));
    }
}

/// K64: what was recorded to clean up a view keeps nothing there, nor in a view that includes that one.
#[test]
fn a_clean_up_keeps_nothing_in_a_view_that_includes_the_cleaned_one() {
    for role in [v::REMOVES, v::WITHDRAWS] {
        let (mut world, main, mission) = two_views();
        let over = world.view();
        world.include(over, mission);
        let [tom, job] = [(); 2].map(|()| world.thing(Some(main)));
        let fact = world.fact(Some(mission), tom, job);
        assert!(world.sees(mission, tom) && world.sees(over, tom));
        let gone = world.say(Some(mission), &[(role, fact)]);
        for view in [mission, over] {
            assert!(!world.sees(view, tom) && !world.sees(view, gone));
        }
        // Only the view that includes the record itself has it.
        world.include(over, gone);
        assert!(world.sees(over, tom) && world.sees(over, gone) && !world.sees(mission, tom));
    }
}

/// R1208: a view is one with those that it is merged with, so a correction can name any of them.
#[test]
fn a_correction_under_the_name_of_a_merged_view_keeps_its_place() {
    let (mut world, main, mission) = two_views();
    let (other, tom) = (world.view(), world.thing(Some(main)));
    world.say(Some(main), &[(v::DUPLICATE, other), (v::OF, mission)]);
    let inclusion = world.include(mission, tom);
    world.exclude(mission, tom);
    let again = [(v::VIEW, other), (v::INCLUDES, tom), (v::REPLACES, inclusion)];
    world.say(Some(main), &again);
    assert!(!world.sees(mission, tom) && !world.sees(other, tom));
}

/// R1208: merged things are one, also for what a correction corrects.
#[test]
fn a_correction_that_names_a_merged_thing_keeps_its_place() {
    let (mut world, main, mission) = two_views();
    let [tom, thomas] = [(); 2].map(|()| world.thing(Some(main)));
    let inclusion = world.include(mission, tom);
    world.exclude(mission, thomas);
    let again = [(v::VIEW, mission), (v::INCLUDES, thomas), (v::REPLACES, inclusion)];
    world.say(Some(mission), &again);
    assert!(!world.sees(mission, thomas), "it was taken out later");
    world.say(Some(main), &[(v::DUPLICATE, thomas), (v::OF, tom)]);
    assert!(!world.sees(mission, tom) && !world.sees(mission, thomas));
}

/// R1208: a correction of several has the last place of them, in whichever order it names them.
#[test]
fn a_correction_of_several_has_the_last_place_of_them() {
    for is_turned in [true, false] {
        let (mut world, main, mission) = two_views();
        let ben = world.thing(Some(main));
        let first = world.include(mission, ben);
        world.exclude(mission, ben);
        let second = world.include(mission, ben);
        let (one, other) = if is_turned { (second, first) } else { (first, second) };
        let both = [
            (v::VIEW, mission),
            (v::INCLUDES, ben),
            (v::REPLACES, one),
            (v::REPLACES, other),
        ];
        world.say(Some(mission), &both);
        assert!(world.sees(mission, ben), "{is_turned}");
    }
}

/// K64: a removal is corrected, because it named the wrong thing. The same for a confirmation that was recorded in the view.
#[test]
fn a_correction_of_a_removal_says_itself_what_it_is_about() {
    let (mut world, main, mission) = two_views();
    let [tom, ben, ann, eve] = [(); 4].map(|()| world.thing(Some(main)));
    for role in [v::REMOVES, v::WITHDRAWS] {
        let wrong = world.say(Some(main), &[(role, tom)]);
        world.include(mission, wrong);
        assert!(world.sees(mission, tom));
        let right = world.say(Some(main), &[(role, ben), (v::REPLACES, wrong)]);
        assert!(!world.sees(mission, tom) && world.sees(mission, ben) && world.sees(mission, right));
        // One that names nothing says the same as before.
        let again = world.say(Some(main), &[(v::REPLACES, right)]);
        assert!(!world.sees(mission, tom) && world.sees(mission, ben));
        world.say(
            Some(main),
            &[(v::WITHDRAWS, again), (v::WITHDRAWS, right), (v::WITHDRAWS, wrong)],
        );
        assert!(!world.sees(mission, tom) && !world.sees(mission, ben));
    }
    let wrong = world.say(Some(mission), &[(v::CONFIRMS, ann)]);
    world.say(Some(main), &[(v::CONFIRMS, eve), (v::REPLACES, wrong)]);
    assert!(!world.sees(mission, ann) && world.sees(mission, eve));
    // Where a note or a fact is replaced, what is withdrawn with it changes nothing.
    let note = world.thing(Some(mission));
    world.say(Some(main), &[(v::REPLACES, note), (v::WITHDRAWS, wrong)]);
    assert!(world.sees(mission, note));
}

/// K68: an included removal is there for what it removed, also when it is an entry of the view. Taking out a saying ends
/// what its correction gives.
#[test]
fn a_saying_is_included_and_taken_out_with_its_correction() {
    let (mut world, main, mission) = two_views();
    let [crew, tom, ben, note] = [(); 4].map(|()| world.thing(Some(main)));
    let gone = world.say(Some(mission), &[(v::REMOVES, note)]);
    assert!(!world.sees(mission, note));
    world.include(mission, gone);
    assert!(world.sees(mission, note));
    let wrong = world.say(Some(main), &[(v::SET, crew), (v::MEMBER, tom)]);
    world.include(mission, wrong);
    world.say(Some(main), &[(v::SET, crew), (v::MEMBER, ben), (v::REPLACES, wrong)]);
    assert!(world.sees(mission, ben));
    world.exclude(mission, wrong);
    assert!(!world.sees(mission, ben) && !world.sees(mission, tom));
}

/// K64: Ada rewrites a note of `main` in the mission. Where it is rewritten again, something else is withdrawn or confirmed
/// along with it, once and once more. The note stays, with its newest text.
#[test]
fn a_rewritten_note_stays_when_something_else_is_taken_back_with_it() {
    for (role, is_with_the_first) in [
        (v::WITHDRAWS, false),
        (v::CONFIRMS, false),
        (v::REMOVES, false),
        (v::WITHDRAWS, true),
        (v::CONFIRMS, true),
    ] {
        let (mut world, main, mission) = two_views();
        let [note, one, other, third] = [(); 4].map(|()| world.thing(Some(main)));
        let mut links = vec![(v::REPLACES, note)];
        links.extend(is_with_the_first.then_some((role, third)));
        let mut newest = world.say(Some(mission), &links);
        assert!(world.sees(mission, note));
        for along in [one, other] {
            newest = world.say(Some(main), &[(v::REPLACES, newest), (role, along)]);
            assert!(world.sees(mission, note) && world.sees(mission, newest));
            // What is confirmed along with it comes in, and in the next one another takes its place.
            assert_eq!(world.sees(mission, along), role == v::CONFIRMS);
            assert!(!world.sees(mission, third));
        }
        assert!(!world.sees(mission, one));
    }
}

/// K64: a removal is corrected twice, the first time by one that names nothing else, and a view includes that one.
#[test]
fn what_a_replaced_removal_removed_goes_when_the_next_one_removes_something_else() {
    let (mut world, main, mission) = two_views();
    let [tom, ben] = [(); 2].map(|()| world.thing(Some(main)));
    let wrong = world.say(Some(main), &[(v::REMOVES, tom)]);
    let same = world.say(Some(main), &[(v::REPLACES, wrong)]);
    world.include(mission, same);
    assert!(world.sees(mission, tom));
    world.say(Some(main), &[(v::REPLACES, same), (v::REMOVES, ben)]);
    assert!(!world.sees(mission, tom) && world.sees(mission, ben));
}

/// K64: a correction says what the one before it said, role by role. So one of another kind, which only a raw capture can
/// record, says both.
#[test]
fn a_correction_of_another_kind_says_what_was_said_before_too() {
    let (mut world, main, mission) = two_views();
    let [crew, tom, job, ben, ann, eve] = [(); 6].map(|()| world.thing(Some(main)));
    let joins = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, tom)]);
    world.say(
        Some(main),
        &[
            (v::SUBJECT, ben),
            (v::FIELD, job),
            (v::VALUE, eve),
            (v::REPLACES, joins),
        ],
    );
    assert!(world.sees(mission, ben) && world.sees(mission, tom) && !world.sees(mission, eve));
    // It is so for what was said before the entry as well.
    let confirms = world.say(Some(main), &[(v::CONFIRMS, ann)]);
    world.say(Some(mission), &[(v::REPLACES, confirms), (v::CONFIRMS, eve)]);
    assert!(!world.sees(mission, ann) && world.sees(mission, eve));
    // A confirmation goes on where the correction only withdraws something.
    let confirms = world.say(Some(mission), &[(v::CONFIRMS, ann)]);
    world.say(Some(main), &[(v::REPLACES, confirms), (v::WITHDRAWS, eve)]);
    assert!(world.sees(mission, ann));
}

/// K64: a membership is replaced in the mission, and then both are replaced by one that names nothing. In the mission it
/// says only what the second one said, because the first was recorded elsewhere.
#[test]
fn what_replaces_an_entry_and_what_that_one_replaced_says_the_entry() {
    let (mut world, main, mission) = two_views();
    let [crew, tom, ann] = [(); 3].map(|()| world.thing(Some(main)));
    let first = world.say(Some(main), &[(v::SET, crew), (v::MEMBER, tom)]);
    let second = world.say(Some(mission), &[(v::SET, crew), (v::MEMBER, ann), (v::REPLACES, first)]);
    assert!(world.sees(mission, ann) && !world.sees(mission, tom));
    world.say(Some(main), &[(v::REPLACES, first), (v::REPLACES, second)]);
    assert!(world.sees(mission, ann) && !world.sees(mission, tom));
}
