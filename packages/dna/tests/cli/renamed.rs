//! A name that DNA gave up is refused, and the refusal says the new one (D144).

use super::Place;
use std::process::Command;

#[test]
fn an_old_command_or_option_is_refused_with_its_new_name() {
    let place = Place::new();
    for (typed, old, new) in [
        (&["instance", "list"][..], "instance", "view"),
        (&["view", "set-up", "chat"], "set-up", "new"),
        (&["datum", "add", "--handle", "x"], "--handle", "--alias"),
        (&["datum", "add", "--handle=x"], "--handle", "--alias"),
        (&["set", "add", "x", "--handle", "y"], "--handle", "--alias"),
        (&["view", "add-voice", "Ann"], "add-voice", "change"),
        (&["datum", "show", "x", "--instance", "chat"], "--instance", "--view"),
        (&["datum", "show", "x", "-i", "chat"], "-i", "--view"),
        (&["datum", "show", "x", "--voice", "me"], "--voice", "--only"),
        (&["datum", "show", "x", "--voice", "every"], "--voice", "--include-all"),
        (&["datum", "show", "x", "--voice=every"], "--voice", "--include-all"),
        (
            &["view", "new", "x", "--by", "me", "--voice", "me"],
            "--voice",
            "--include",
        ),
    ] {
        let told = place.run(typed);
        assert_eq!(told.status, 2, "{typed:?}: {}", told.out);
        assert!(
            told.out.contains(&format!("`{old}` is now `{new}`")),
            "{typed:?}: {}",
            told.out
        );
    }
    // `view change` takes the view as its argument, so no option for it has a new name there.
    let told = place.run(&["view", "change", "chat", "--instance", "chat", "--include", "Ann"]);
    assert_eq!(told.status, 2, "{}", told.out);
    assert!(told.out.contains("name the view first"), "{}", told.out);
    assert!(!place.store().exists(), "nothing was sent");
}

#[test]
fn a_request_with_an_old_name_is_refused_with_its_new_name() {
    let place = Place::new();
    place.chat();
    for (request, said) in [
        (r#"{"do":"set-up","name":"x"}"#, "`set-up` is now `new-view`"),
        (r#"{"do":"instances"}"#, "`instances` is now `views`"),
        (r#"{"do":"handle","handle":"a"}"#, "`handle` is now `alias`"),
        (r#"{"do":"alias","handle":"a"}"#, "`handle` is now `alias`"),
        (
            r#"{"do":"capture","by":"me","datums":[],"unless":[{"do":"handle","handle":"a"}]}"#,
            "`handle` is now `alias`",
        ),
        (r#"{"do":"get","ids":[],"instance":"chat"}"#, "`instance` is now `view`"),
        (
            r#"{"do":"alias","alias":"a","asked":{"voices":"every"}}"#,
            "`voices` is now `only`",
        ),
        (
            r#"{"do":"new-view","name":"x","by":"me","voices":["me"]}"#,
            "`voices` is now `include`",
        ),
        (r#"{"do":"get","ids":["voice"]}"#, "the word is now \\\"includes\\\""),
    ] {
        let told = place.run(&["do", request, "--format", "json"]);
        assert_ne!(told.status, 0, "{request}: {}", told.out);
        assert!(told.err.contains(said), "{request}: {}", told.err);
    }
}

#[test]
fn the_old_variable_is_refused_unless_the_new_one_or_the_option_names_the_view() {
    let place = Place::new();
    place.chat();
    let run = |typed: &[&str], new: bool| {
        let mut command = Command::new(super::DNA);
        Place::set(&mut command, place.folder.path());
        command.env("DNA_INSTANCE", "chat");
        if new {
            command.env("DNA_VIEW", "chat");
        }
        command.arg("--store").arg(place.store()).args(typed);
        Place::told(command)
    };
    for typed in [
        &["datum", "search", "a"][..],
        &["thread"],
        &["answer"],
        &["change", "recent"],
        &["view", "new", "other", "--by", "me"],
    ] {
        let told = run(typed, false);
        assert_eq!(told.status, 2, "{typed:?}: {}", told.out);
        assert!(told.out.contains("DNA_INSTANCE is now DNA_VIEW"), "{}", told.out);
    }
    run(&["datum", "search", "a"], true).done();
    run(&["datum", "search", "a", "--view", "chat"], false).done();
    // These take no view, so they read neither.
    run(&["view", "list"], false).done();
    run(&["store", "show"], false).done();
}

/// In a store of 0.1.0 a person could name a field or a datum `view`, which was no word of DNA then.
#[test]
fn a_name_that_became_a_word_is_never_taken_for_the_word_without_saying_so() {
    let place = Place::new();
    let (me, _) = place.chat();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat"]].concat());
    run(&["datum", "add", "--name", "srv", "--alias", "srv", "--by", &me]).done();
    // As 0.1.0 made the field of `fact add srv view north`.
    let made = format!(
        r##"{{"do":"capture","by":"{me}","datums":[{{"key":"field","content":"view"}},{{"key":"alias","content":"field:view"}},
        {{"connects":{{"alias":"#alias","of":"#field"}}}},{{"connects":{{"alias":"includes","of":"#field"}}}}]}}"##
    );
    let answer = place.json(&["do", &made]);
    let field = answer["keys"]["field"].as_str().unwrap();
    run(&["fact", "add", "srv", field, "north", "--by", &me]).done();
    for typed in [
        &["fact", "add", "srv", "view", "south", "--by", &me][..],
        &["fact", "history", "srv", "view"],
        &[
            "fact",
            "edit",
            "srv",
            "view",
            "south",
            "--meaning",
            "happened",
            "--by",
            &me,
        ],
        &["datum", "show", "srv", "--field", "view"],
        &["datum", "show", "includes"],
    ] {
        let told = run(typed);
        assert_eq!(told.status, 1, "{typed:?}: {}", told.out);
        assert!(
            told.out.contains("several-named") && told.out.contains(field),
            "{typed:?}: {}",
            told.out
        );
    }
    let shown = run(&["fact", "history", "srv", field]).done();
    assert!(shown.contains("north") && !shown.contains("south"), "{shown}");
}

/// `instance` is a word that people use, so only a store that has facts under the old word refuses it.
#[test]
fn an_old_word_is_a_field_of_its_own_unless_facts_are_under_that_word() {
    let place = Place::new();
    let (me, _) = place.chat();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat"]].concat());
    for thing in ["a", "b"] {
        run(&["datum", "add", "--name", thing, "--alias", thing, "--by", &me]).done();
    }
    run(&["fact", "add", "a", "voice", "deep", "--by", &me]).done();
    assert!(run(&["fact", "history", "a", "voice"]).done().contains("deep"));
    // As 0.1.0 recorded `fact add a instance i-123`, in the field that is the word.
    run(&["fact", "add", "a", "view", "i-123", "--by", &me]).done();
    let told = run(&["fact", "add", "b", "instance", "i-999", "--by", &me]);
    assert_eq!(told.status, 1, "{}", told.out);
    assert!(told.out.contains("is now"), "{}", told.out);
    assert!(run(&["fact", "history", "b", "instance"]).status != 0);
}

#[test]
fn an_old_way_to_include_leads_to_a_command_that_works() {
    let place = Place::new();
    place.chat();
    let told = place.run(&["view", "add-voice", "Kim", "--view", "chat", "--by", "me"]);
    assert!(
        told.out.contains("`view change <view> --include <who>`"),
        "{}",
        told.out
    );
    let told = place.run(&["view", "change", "Kim", "--view", "chat", "--by", "me"]);
    assert!(told.out.contains("name the view first"), "{}", told.out);
    let told = place.run(&["view", "change", "chat", "--voice", "Kim", "--by", "me"]);
    assert!(told.out.contains("`--voice` is now `--include`"), "{}", told.out);
    place
        .run(&["view", "change", "chat", "--include", "Kim", "--by", "me"])
        .done();
}

/// R896
#[test]
fn a_new_name_beside_a_datum_that_has_it_is_refused() {
    let place = Place::new();
    let (me, _) = place.chat();
    place
        .run(&[
            "datum", "add", "--name", "Gus", "--alias", "p/gus", "--by", &me, "--view", "chat",
        ])
        .done();
    // A name that the datum has is that datum, so both ways include it once, and no second Gus is made.
    let told = place.run(&[
        "view",
        "change",
        "chat",
        "--include",
        "Gus",
        "--include",
        "p/gus",
        "--by",
        &me,
    ]);
    assert!(
        told.status == 0 && told.out.contains("included[1]: Gus ("),
        "{}",
        told.out
    );
    assert!(!told.out.contains("new["), "{}", told.out);
    // A datum with only content has no name until the view includes it, so a new name beside it is still refused.
    let added = place.json(&["datum", "add", "Mia", "--by", &me, "--view", "chat"]);
    let mia = added["keys"]["it"].as_str().unwrap();
    let before = place.run(&["view", "list"]).done();
    for two in [["Mia", mia], [mia, "Mia"]] {
        let told = place.run(&[
            "view",
            "change",
            "chat",
            "--include",
            two[0],
            "--include",
            two[1],
            "--by",
            &me,
        ]);
        assert_eq!(told.status, 1, "{two:?}: {}", told.out);
        assert!(told.out.contains("already-there"), "{two:?}: {}", told.out);
    }
    assert_eq!(place.run(&["view", "list"]).done(), before, "nothing was kept");
}
