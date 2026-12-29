//! What goes and what stays when what one person recorded in a view is taken back (capture#R1339 to R1341).

#[path = "../both/mod.rs"]
mod both;
mod preview;
mod random;
mod world;

use dna::{
    capture::{
        taking_back::{Kind, Stay, TakingBack, There, Why},
        *,
    },
    datum::{vocabulary as v, *},
};
use world::World;
use Meaning::{Happened, RecordedWrongly};

fn alias(of: Id, text: &str) -> Vec<NewDatum> {
    vec![
        NewDatum::saying(text),
        NewDatum::new().link(v::ALIAS, Ref::New(0)).link(v::OF, of),
    ]
}

fn on(member: Id, list: Id) -> NewDatum {
    NewDatum::new().link(v::MEMBER, member).link(v::SET, list)
}

fn merge(one: Id, into: Id) -> NewDatum {
    NewDatum::new().link(v::DUPLICATE, one).link(v::OF, into)
}

fn stays(taking: &TakingBack) -> Vec<Id> {
    taking.stays.iter().map(|stay| stay.datum).collect()
}

fn both(test: impl Fn(World)) {
    test(World::new(false));
    test(World::new(true));
}

#[test]
fn it_is_one_removal_that_also_withdraws_each() {
    both(|mut w| {
        let milk = w.thing(w.bot, "Milk");
        let fact = w.fact(w.bot, milk, w.job, "drink");
        let elsewhere = w.by_in(w.bot, w.general, vec![NewDatum::saying("Bread")])[0];
        let removal = w.take_back(w.bot).unwrap();
        let datum = w.store.find(removal).unwrap().unwrap();
        for role in [v::REMOVES, v::WITHDRAWS] {
            assert_eq!(datum.all(role).collect::<Vec<_>>(), [milk, fact], "R1339");
        }
        let recording = w.store.recording(removal).unwrap().unwrap();
        assert_eq!(
            (recording.view, recording.by),
            (Some(w.mission), w.ada),
            "R1339: whoever sends it"
        );
        assert!(!w.reader(None).is_away(elsewhere).unwrap(), "R1339: only of this view");
        assert_eq!(w.take_back(w.bot), None, "all that could go went");
        assert_eq!(w.take_back(w.ben), None, "Ben recorded nothing");
    });
}

#[test]
fn what_it_changed_is_as_before() {
    for bots in [Happened, RecordedWrongly] {
        for twice in [false, true] {
            for bens in [None, Some(Happened), Some(RecordedWrongly)] {
                both(|mut w| {
                    let eve = w.things[0];
                    let pilot = w.fact(w.ada, eve, w.job, "pilot");
                    let mut last = w.edit(w.bot, pilot, "cook", bots);
                    let of_bot = w.now;
                    if twice {
                        last = w.edit(w.bot, last, "queen", bots);
                    }
                    if let Some(meaning) = bens {
                        last = w.edit(w.ben, last, "captain", meaning);
                    }
                    let recorded = w.now;
                    let before = (last, w.says(eve, w.job), w.says_at(eve, w.job, Some(of_bot), None));
                    let removal = w.take_back(w.bot);
                    let case = format!("{bots:?}, twice: {twice}, Ben: {bens:?}");
                    let now = if bens.is_some() { "captain" } else { "pilot" };
                    assert_eq!(w.says(eve, w.job), [now], "R1341: {case}");
                    // Whoever corrected the last value of Bot said that it was so from the start that this one had.
                    let then = match (bens, bots, twice) {
                        (Some(RecordedWrongly), Happened, false) => Some("captain"),
                        (Some(RecordedWrongly), Happened, true) => Some("pilot"),
                        (Some(RecordedWrongly), RecordedWrongly, _) => Some("captain"),
                        _ => Some("pilot"),
                    };
                    let at = w.says_at(eve, w.job, Some(of_bot), None);
                    assert_eq!(at.first().map(String::as_str), then, "R1341, ask#R1344: {case}");
                    assert_eq!(at.len(), 1, "never both: {case}");
                    let as_recorded = w.says_at(eve, w.job, None, Some(last));
                    assert_eq!(as_recorded, before.1, "D281: as recorded by then, {case}");
                    let Some(removal) = removal else {
                        assert!(
                            bens == Some(RecordedWrongly) && (!twice || bots == RecordedWrongly),
                            "R1339: {case}"
                        );
                        return;
                    };
                    w.remove(w.ben, removal);
                    let after = (last, w.says(eve, w.job), w.says_at(eve, w.job, Some(of_bot), None));
                    assert_eq!(after, before, "R1339: undone, {case}");
                    assert!(w.now > recorded);
                });
            }
        }
    }
}

#[test]
fn what_it_took_away_is_back() {
    both(|mut w| {
        let eve = w.things[0];
        let smith = w.fact(w.ada, eve, w.job, "smith");
        let list = w.thing(w.ada, "todo");
        let bread = w.thing(w.ada, "Bread");
        let other = w.thing(w.ada, "Rye");
        w.put(w.ada, on(bread, list));
        let note = w.put(w.ada, NewDatum::saying("a note").link(w.job, bread));
        w.remove(w.bot, smith);
        w.remove(w.bot, bread);
        w.put(w.bot, merge(other, eve));
        w.put(w.bot, NewDatum::saying("another note").link(v::REPLACES, note));
        assert_eq!((w.says(eve, w.job).len(), w.on(list)), (0, vec![]));
        let removal = w.take_back(w.bot).unwrap();
        assert_eq!(
            (w.says(eve, w.job), w.on(list)),
            (vec!["smith".into()], vec![bread]),
            "R1341"
        );
        assert_eq!(w.reader(None).merged(eve).unwrap(), [eve], "R1341: a merge");
        assert!(w.reader(None).stands(note).unwrap());
        w.remove(w.ada, removal);
        assert_eq!((w.says(eve, w.job).len(), w.on(list)), (0, vec![]), "R1132");
        assert_eq!(w.reader(None).merged(eve).unwrap(), [eve, other]);
    });
}

#[test]
fn a_name_goes_with_its_thing_and_that_of_somebody_elses_thing_is_as_before() {
    both(|mut w| {
        let todo = w.named(w.ada, "todo");
        let first = todo.later(1);
        let tasks = w.edit(w.bot, first, "tasks", Happened);
        let milk = w.named(w.bot, "Milk");
        let text = w.by(w.bot, alias(milk, "m"));
        let of_todo = w.by(w.bot, alias(todo, "t"));
        let taking = w.taking_back(w.bot);
        assert_eq!(
            taking.names,
            [&[tasks, milk][..], &of_todo[..]].concat(),
            "R1339: not the name of Milk and its alias"
        );
        assert!(!taking.names.contains(&text[1]));
        w.take_back(w.bot).unwrap();
        assert_eq!(w.says(todo, v::NAME), ["todo"], "R1341");
        assert!(w.reader(None).by_alias("t").unwrap().is_empty(), "R1340");
        assert!(w
            .reader(None)
            .by_alias("m")
            .unwrap()
            .iter()
            .all(|_| w.reader(None).is_away(milk).unwrap()));
    });
}

/// D301: a sentence is a thing of its own, also after its own author quoted it.
#[test]
fn a_sentence_that_its_author_made_an_alias_later_is_taken_back_as_itself() {
    both(|mut w| {
        let sentence = w.put(w.bot, NewDatum::saying("s"));
        let milk = w.named(w.bot, "Milk");
        w.put(w.bot, NewDatum::new().link(v::ALIAS, sentence).link(v::OF, milk));
        assert_eq!(w.taking_back(w.bot).names, [sentence, milk], "R1339");
        w.take_back(w.bot).unwrap();
        assert!(w.reader(None).is_away(sentence).unwrap(), "R1339");
    });
}

/// The example of datums#R1343.
#[test]
fn what_somebody_else_built_on_stays() {
    both(|mut w| {
        let later = w.named(w.bot, "later");
        let milk = w.named(w.bot, "Milk");
        let ben = w.named(w.bot, "Benny");
        let eggs = [w.named(w.bot, "Eggs"), w.named(w.bot, "Eggs")];
        let called = w.by(w.bot, alias(later, "l"));
        let on_later = w.put(w.bot, on(milk, later));
        let bread = w.thing(w.ada, "Bread");
        w.put(w.ada, on(bread, later));
        let owner = w.thing(w.ada, "owner");
        w.put(w.ada, NewDatum::fact(bread, owner).link(v::VALUE, ben));
        let merged = w.put(w.ada, merge(eggs[0], eggs[1]));
        let taking = w.taking_back(w.bot);
        assert_eq!(
            taking.names,
            [milk, on_later],
            "R1340: names and aliases of what stays are kept"
        );
        assert_eq!(stays(&taking), [eggs[1], eggs[0], ben, later]);
        let why = |by, role| Why::Named { by, role };
        assert_eq!(taking.stays[0].why, why(merged, v::OF));
        assert_eq!(taking.stays[1].why, why(merged, v::DUPLICATE));
        w.take_back(w.bot).unwrap();
        assert_eq!(w.on(later), [bread]);
        assert_eq!(w.says(later, v::NAME), ["later"], "R1340");
        assert_eq!(w.reader(None).by_alias("l").unwrap(), [later], "R1340");
        assert!(!w.reader(None).is_away(called[0]).unwrap());
    });
}

#[test]
fn what_is_only_a_cause_or_a_source_goes() {
    both(|mut w| {
        let eve = w.things[0];
        let wrong = w.fact(w.bot, eve, w.job, "queen");
        let reason = w.thing(w.bot, "the war");
        let said = w.put(
            w.ada,
            NewDatum::fact(eve, v::TEXT)
                .with("a summary")
                .link(v::DERIVED_FROM, wrong),
        );
        let caused = w.put(
            w.ada,
            NewDatum::fact(w.ada, v::TEXT).with("fled").link(v::BECAUSE, wrong),
        );
        let by_thing = w.put(
            w.ada,
            NewDatum::fact(w.ben, v::TEXT).with("fled").link(v::BECAUSE, reason),
        );
        let taking = w.taking_back(w.bot);
        assert_eq!(
            taking.names,
            [wrong],
            "R1340: a saying is no key of what is based on it"
        );
        assert_eq!(stays(&taking), [reason], "R1340: a thing stays in any role");
        w.take_back(w.bot).unwrap();
        for id in [said, caused, by_thing] {
            assert!(w.reader(None).stands(id).unwrap());
        }
    });
}

#[test]
fn a_saying_stays_only_when_somebody_said_something_about_it() {
    both(|mut w| {
        let eve = w.things[0];
        let milk = w.thing(w.bot, "Milk");
        let queen = w.put(w.bot, NewDatum::fact(eve, w.job).link(v::VALUE, milk));
        w.fact(w.ada, queen, v::TEXT, "surely not");
        // Two facts of Bot that are about each other keep nothing.
        let two = vec![
            NewDatum::new()
                .link(v::SUBJECT, Ref::New(1))
                .link(v::FIELD, v::TEXT)
                .with("one"),
            NewDatum::new()
                .link(v::SUBJECT, Ref::New(0))
                .link(v::FIELD, v::TEXT)
                .with("other"),
        ];
        let two = w.by(w.bot, two);
        let taking = w.taking_back(w.bot);
        assert_eq!(taking.names, two, "R1340");
        assert_eq!(stays(&taking), [queen, milk], "R1340: what stays keeps others");
    });
}

#[test]
fn what_is_ended_already_keeps_nothing() {
    both(|mut w| {
        let eve = w.things[0];
        let milk = w.thing(w.bot, "Milk");
        let queen = w.put(w.bot, NewDatum::fact(eve, w.job).link(v::VALUE, milk));
        let removal = w.remove(w.bot, queen);
        w.fact(w.ada, removal, v::TEXT, "rightly so");
        let taking = w.taking_back(w.bot);
        assert_eq!(
            (&taking.names[..], stays(&taking)),
            (&[milk][..], vec![removal]),
            "R1339, R1340"
        );
    });
}

#[test]
fn a_view_that_includes_a_thing_does_not_keep_it() {
    both(|mut w| {
        let (milk, eggs) = (w.thing(w.bot, "Milk"), w.thing(w.bot, "Eggs"));
        w.by_in(
            w.ada,
            w.general,
            vec![NewDatum::new().link(v::VIEW, w.general).link(v::INCLUDES, milk)],
        );
        w.by_in(
            w.ada,
            w.general,
            vec![NewDatum::new().link(v::VIEW, w.general).link(v::EXCLUDES, eggs)],
        );
        assert_eq!(w.taking_back(w.bot).names, [milk, eggs], "R1340");
    });
}

#[test]
fn whoever_recorded_something_stays_and_so_does_who_asks() {
    both(|mut w| {
        let carl = w.thing(w.bot, "Carl");
        let dan = w.thing(w.bot, "Dan");
        let why = w.thing(w.bot, "tidy up");
        w.thing(carl, "a thing of Carl");
        let mut asked = w.asked(w.bot);
        (asked.by, asked.why) = (dan, Some(why));
        let taking = TakingBack::of(&*w.store, asked).unwrap();
        assert!(taking.names.is_empty(), "{taking:?}");
        let reasons: Vec<Why> = taking.stays.iter().map(|stay| stay.why).collect();
        assert_eq!(reasons, [Why::Request, Why::Request, Why::Recorded], "R1340");
    });
}

/// R1342: a reason is no part of an alias, also when it is the text of one from the start.
#[test]
fn a_reason_that_is_an_alias_too_is_told_among_what_stays() {
    both(|mut w| {
        let (eve, milk) = (w.things[0], w.named(w.bot, "Milk"));
        let text = w.send(Capture {
            datums: alias(milk, "sigma"),
            by: Some(w.bot.into()),
            why: Some(Ref::New(0)),
            view: Some(w.mission),
            ..Capture::default()
        })[0];
        w.put(w.ada, NewDatum::new().link(v::ALIAS, text).link(v::OF, eve));
        assert_eq!(stays(&w.taking_back(w.bot)), [text], "R1342");
    });
}

#[test]
fn the_reason_and_the_source_of_a_recording_stay() {
    both(|mut w| {
        let (why, from, unused) = (w.thing(w.bot, "why"), w.thing(w.bot, "from"), w.thing(w.bot, "unused"));
        let made = w.send(Capture {
            datums: vec![NewDatum::saying("a thing")],
            by: Some(w.ada.into()),
            why: Some(why.into()),
            from: Some(from.into()),
            view: Some(w.mission),
            ..Capture::default()
        });
        let taking = w.taking_back(w.bot);
        assert_eq!(taking.names, [unused], "R1340: at its recording");
        assert_eq!(stays(&taking), [from, why]);
        w.remove(w.ada, made[0]);
        assert_eq!(
            w.taking_back(w.bot).names,
            [why, from, unused],
            "R1340: neither corrected nor removed"
        );
    });
}

/// R1340 is about what counts, and R1341 brings back what Bot had taken away.
#[test]
fn what_comes_back_keeps_what_it_names() {
    both(|mut w| {
        let list = w.thing(w.bot, "later");
        let bread = w.thing(w.ada, "Bread");
        let placed = w.put(w.ada, on(bread, list));
        w.remove(w.bot, placed);
        let taking = w.taking_back(w.bot);
        assert_eq!(stays(&taking), [list]);
        w.take_back(w.bot).unwrap();
        assert_eq!(w.on(list), [bread], "R1341");
    });
}

#[test]
fn what_an_other_one_corrected_or_removed_is_not_named() {
    both(|mut w| {
        let eve = w.things[0];
        let smith = w.fact(w.ada, eve, w.job, "smith");
        let king = w.edit(w.bot, smith, "king", RecordedWrongly);
        let queen = w.edit(w.bot, king, "queen", RecordedWrongly);
        let milk = w.thing(w.bot, "Milk");
        assert_eq!(
            w.taking_back(w.bot).names,
            [king, queen, milk],
            "R1339: king does not come back"
        );
        let captain = w.edit(w.ben, queen, "captain", RecordedWrongly);
        w.remove(w.ben, milk);
        assert_eq!(w.taking_back(w.bot).names, [], "R1339");
        assert_eq!(w.says(eve, w.job), ["captain"]);
        w.remove(w.bot, captain);
        assert_eq!(w.taking_back(w.bot).names.len(), 1, "only the removal by Bot");
    });
}

#[test]
fn a_merge_by_the_person_makes_nobody_one_with_them() {
    both(|mut w| {
        let bread = w.thing(w.ada, "Bread");
        let milk = w.thing(w.bot, "Milk");
        let merged = w.put(w.bot, merge(w.ada, w.bot));
        let taking = w.taking_back(w.bot);
        assert_eq!(taking.names, [milk, merged], "nothing of somebody else's: not {bread}");
        // A merge by somebody else is as R1339 says.
        w.put(w.ada, NewDatum::new().link(v::WITHDRAWS, merged));
        let bot_too = w.thing(w.ada, "Bot, too");
        let eggs = w.thing(bot_too, "Eggs");
        w.put(w.ada, merge(bot_too, w.bot));
        assert_eq!(w.taking_back(w.bot).names, [milk, eggs], "R1339: one merged with them");
        assert_eq!(w.taking_back(bot_too).names, [milk, eggs]);
    });
}

#[test]
fn a_merge_of_views_by_the_person_takes_nothing_from_the_other_view() {
    both(|mut w| {
        let other = NewView {
            name: "other".into(),
            by: Some(Who::Held(w.ada)),
            ..NewView::default()
        };
        let other = w.send(other.capture(&*w.store).unwrap())[0];
        let milk = w.thing(w.bot, "Milk");
        let bread = w.by_in(w.bot, other, vec![NewDatum::saying("Bread")])[0];
        let merged = w.put(w.bot, merge(other, w.mission));
        assert_eq!(w.taking_back(w.bot).names, [milk, merged], "D286: not {bread}");
        w.take_back(w.bot).unwrap();
        assert!(!w.reader(None).is_away(bread).unwrap(), "D286");
        // A merge by somebody else makes them one view (store#K69).
        w.put(w.ada, merge(other, w.mission));
        assert_eq!(w.taking_back(w.bot).names, [bread], "R1339");
    });
}

/// The job of a thing that stays is told, also when one that goes was merged with it in another view (R1342).
#[test]
fn what_comes_back_is_told_of_the_one_that_stays() {
    // The merge comes first where only the job of Eva is said afterwards, so nothing that Bot said names Eve.
    for is_merged_first in [false, true] {
        both(|mut w| {
            let eve = w.things[0];
            let pilot = w.fact(w.ada, eve, w.job, "pilot");
            let eva = w.thing(w.bot, "Eva");
            let cook = if is_merged_first {
                w.by_in(w.bot, w.general, vec![merge(eva, eve)]);
                let line = NewDatum::fact(eva, w.job).with("cook").link(v::FOLLOWS, pilot);
                w.put(w.bot, line.link(v::STARTS_AT, Ref::Recording))
            } else {
                let cook = w.edit(w.bot, pilot, "cook", RecordedWrongly);
                w.fact(w.bot, eva, w.job, "cook");
                w.by_in(w.bot, w.general, vec![merge(eva, eve)]);
                cook
            };
            assert!(!w.says(eve, w.job).contains(&"pilot".into()));
            let told = w.taking_back(w.bot).tell(&*w.store).unwrap();
            let [change] = &told.changes[..] else {
                panic!("{:?}", told.changes)
            };
            assert_eq!(
                (change.kind, change.about, change.field),
                (Kind::Value, eve, Some(w.job))
            );
            assert!(change.now.contains(&There::Said(cook)), "{change:?}");
            assert_eq!(change.then, [There::Said(pilot)]);
            w.take_back(w.bot).unwrap();
            assert_eq!(w.says(eve, w.job), ["pilot"], "what was told is so");
        });
    }
}

#[test]
fn what_somebody_took_back_of_their_own_is_not_named_again() {
    both(|mut w| {
        w.thing(w.bot, "Milk");
        let mut asked = w.asked(w.bot);
        asked.by = w.bot;
        let capture = TakingBack::of(&*w.store, asked).unwrap().capture(&*w.store).unwrap();
        let first = w.send(capture.unwrap())[0];
        assert_eq!(w.taking_back(w.bot).names, []);
        w.remove(w.bot, first);
        assert_eq!(w.taking_back(w.bot).names.len(), 1, "it is there again");
    });
}

#[test]
fn the_view_that_is_named_stays_and_what_is_said_of_it_goes() {
    both(|mut w| {
        let own = NewView {
            name: "own".into(),
            by: Some(Who::Held(w.bot)),
            include: vec![Who::Held(w.ben)],
            ..NewView::default()
        };
        let made = w.send(own.capture(&*w.store).unwrap());
        w.mission = made[0];
        let taking = w.taking_back(w.bot);
        assert_eq!(taking.names, [made[2]], "R1340: only the inclusion");
        assert_eq!(
            taking.stays,
            [Stay {
                datum: made[0],
                why: Why::View
            }]
        );
        w.take_back(w.bot).unwrap();
        assert_eq!(w.store.view_called("own").unwrap(), Some(w.mission));
    });
}

#[test]
fn it_names_so_many_at_most_the_last_recorded() {
    both(|mut w| {
        let made: Vec<Id> = (0..7).map(|at| w.thing(w.bot, &format!("thing {at}"))).collect();
        let first = TakingBack::at_most(&*w.store, w.asked(w.bot), 5).unwrap();
        assert_eq!((&first.names[..], first.is_more), (&made[2..], true), "R1339");
        w.send(first.capture(&*w.store).unwrap().unwrap());
        let second = TakingBack::at_most(&*w.store, w.asked(w.bot), 5).unwrap();
        assert_eq!((&second.names[..], second.is_more), (&made[..2], false), "R1339");
        let exact = TakingBack::at_most(&*w.store, w.asked(w.bot), 2).unwrap();
        assert_eq!((exact.names.len(), exact.is_more), (2, false));
    });
}

#[test]
fn what_was_erased_does_not_come_back() {
    both(|mut w| {
        let eve = w.things[0];
        let smith = w.fact(w.ada, eve, w.job, "smith");
        w.edit(w.bot, smith, "king", Happened);
        let request = dna::forget::Request {
            datums: vec![smith],
            fields: vec![],
            by: w.ada,
            why: None,
            view: Some(w.mission),
            what: dna::forget::What::Content,
        };
        w.now += 1;
        w.store.erase(&request, w.now).unwrap();
        w.take_back(w.bot).unwrap();
        assert!(!w.says(eve, w.job).contains(&"smith".to_owned()), "R1341");
    });
}

/// A DNA from before form 9 would still give what was taken back a place in the past (ask#R1344), so it may not open the store.
#[test]
fn an_older_dna_does_not_open_a_store_that_has_it() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.dna");
    drop(dna::sqlite::Sqlite::open(&path).unwrap());
    let form = dna::sqlite::form_of(&path).unwrap().unwrap();
    assert!(form >= 9, "{form}");
}

/// Who only removes what was said of a thing does not build on it. Who corrects it says something of the thing.
#[test]
fn a_removal_by_somebody_else_keeps_nothing_and_a_correction_what_it_names() {
    both(|mut w| {
        let milk = w.thing(w.bot, "Milk");
        let red = w.fact(w.bot, milk, v::TEXT, "red");
        w.remove(w.ben, red);
        assert_eq!(
            (&w.taking_back(w.bot).names[..], stays(&w.taking_back(w.bot))),
            (&[milk][..], vec![]),
            "R1340"
        );
    });
    both(|mut w| {
        let milk = w.thing(w.bot, "Milk");
        let red = w.fact(w.bot, milk, v::TEXT, "red");
        w.edit(w.ben, red, "white", RecordedWrongly);
        let taking = w.taking_back(w.bot);
        assert_eq!((&taking.names[..], stays(&taking)), (&[][..], vec![milk]), "R1340");
        w.thing(w.bot, "Bread");
        w.take_back(w.bot).unwrap();
        assert_eq!(w.says(milk, v::TEXT), ["white"], "R1340: what Ben said is not lost");
        assert!(!w.reader(Some(w.mission)).is_away(milk).unwrap());
    });
}

/// What Ada said is read afterwards as before: also what her correction only takes over keeps what it names.
#[test]
fn a_correction_by_somebody_else_keeps_all_that_it_says() {
    let since = |datum: NewDatum, day: Id| datum.link(v::STARTS_AT, day);
    for says_all in [true, false] {
        both(|mut w| {
            let (milk, ben) = (w.thing(w.bot, "Milk"), w.thing(w.bot, "Ben"));
            let buyer = w.thing(w.ada, "buyer");
            let named = w.put(w.bot, NewDatum::fact(milk, buyer).link(v::VALUE, ben));
            let day = w.thing(w.ada, "2026-12-01");
            if says_all {
                let edit = Edit {
                    value: Some(ben),
                    meaning: Some(RecordedWrongly),
                    start: Some(Start::Point(day)),
                    ..Edit::of(named, w.ada)
                };
                w.try_edit(w.ada, w.mission, edit).unwrap();
            } else {
                w.put(w.ada, since(NewDatum::fact(milk, buyer).link(v::REPLACES, named), day));
            }
            let before = w.says(milk, buyer);
            let taking = w.taking_back(w.bot);
            assert_eq!(
                (&taking.names[..], stays(&taking)),
                (&[][..], vec![ben, milk]),
                "R1340: {says_all}"
            );
            w.thing(w.bot, "Bread");
            w.take_back(w.bot).unwrap();
            assert_eq!(w.says(milk, buyer), before, "R1340: {says_all}");
            if says_all {
                assert_eq!(before, [format!("{ben}")]);
            }
            for one in [milk, ben] {
                assert!(!w.reader(Some(w.mission)).is_away(one).unwrap(), "R1340: {says_all}");
            }
        });
    }
}
