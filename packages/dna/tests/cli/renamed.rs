//! A name that DNA gave up is refused, and the refusal says the new one (D144).

use super::{captured, Place};
use serde_json::json;
use std::process::Command;

#[test]
fn an_old_command_or_option_is_refused_with_its_new_name() {
    let place = Place::new();
    for (typed, old, new) in [
        (&["instance", "list"][..], "instance", "view"),
        (&["view", "set-up", "chat"], "set-up", "add"),
        (&["datum", "add", "--handle", "x"], "--handle", "--alias"),
        (&["datum", "add", "--handle=x"], "--handle", "--alias"),
        (&["set", "add", "x", "--handle", "y"], "--handle", "--alias"),
        (&["view", "add-voice", "Ann"], "add-voice", "change"),
        (&["datum", "show", "x", "--instance", "chat"], "--instance", "--view"),
        (&["datum", "show", "x", "-i", "chat"], "-i", "--view"),
        (&["datum", "show", "x", "--voice", "me"], "--voice", "--only"),
        (&["datum", "show", "x", "--voice", "every"], "--voice", "--all"),
        (&["datum", "show", "x", "--voice=every"], "--voice", "--all"),
        (
            &["view", "add", "x", "--by", "me", "--voice", "me"],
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
        &["view", "add", "other", "--by", "me"],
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
    run(&["datum", "add", "srv", "--alias", "srv", "--by", &me]).done();
    // As 0.1.0 made the field of `fact add srv view north`.
    let made = format!(
        r##"{{"do":"capture","by":"{me}","datums":[{{"key":"field","content":"view"}},{{"key":"alias","content":"field:view"}},
        {{"connects":{{"alias":"#alias","of":"#field"}}}},{{"connects":{{"alias":"includes","of":"#field"}}}}]}}"##
    );
    let answer = place.json(&["do", &made]);
    let field = answer["keys"]["field"].as_str().unwrap();
    run(&["fact", "add", "srv", &format!("{}=north", field), "--by", &me]).done();
    for typed in [
        &["fact", "add", "srv", "view=south", "--by", &me][..],
        &["fact", "show", "srv", "view", "--history"],
        &["fact", "change", "srv", "view=south", "--by", &me],
        &["fact", "show", "srv", "view"],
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
    let shown = run(&["fact", "show", "srv", field, "--history"]).done();
    assert!(shown.contains("north") && !shown.contains("south"), "{shown}");
}

/// `instance` is a word that people use, so only a store that has facts under the old word refuses it.
#[test]
fn an_old_word_is_a_field_of_its_own_unless_facts_are_under_that_word() {
    let place = Place::new();
    let (me, _) = place.chat();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat"]].concat());
    for thing in ["a", "b"] {
        run(&["datum", "add", thing, "--alias", thing, "--by", &me]).done();
    }
    run(&["fact", "add", "a", "voice=deep", "--by", &me]).done();
    assert!(run(&["fact", "show", "a", "voice", "--history"])
        .done()
        .contains("deep"));
    // As 0.1.0 recorded `fact add a instance i-123`, in the field that is the word.
    run(&["fact", "add", "a", "view=i-123", "--by", &me]).done();
    let told = run(&["fact", "add", "b", "instance=i-999", "--by", &me]);
    assert_eq!(told.status, 1, "{}", told.out);
    assert!(told.out.contains("is now"), "{}", told.out);
    assert!(run(&["fact", "show", "b", "instance", "--history"]).status != 0);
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
        .run(&["datum", "add", "Gus", "--alias", "p/gus", "--by", &me, "--view", "chat"])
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
    let capture = captured(&json!({ "by": me, "datums": [{ "content": "Mia" }] }).to_string());
    let added = place.json(&["do", &capture]);
    let mia = added["ids"][0].as_str().unwrap();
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

/// `words-0.1.0.dna` was written by the program of the release 0.1.0. Tom has a value in a field `recorded in` and one in a
/// field `recorded in view`, and each of the two texts is an alias of another datum. Neither was a word of DNA then.
#[test]
fn a_store_of_0_1_0_keeps_what_it_calls_as_dna_calls_the_view_of_a_recording() {
    let place = Place::new();
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/words-0.1.0.dna");
    std::fs::copy(fixture, place.store()).unwrap();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat"]].concat());
    let me = place.json(&["view", "list"])["views"][0]["includes"][0].clone();
    let me = me.as_str().unwrap();

    // The word has a longer name, so the text goes on leading to what it led to (R1255).
    let shown = run(&["fact", "show", "tom", "recorded in"]).done();
    assert!(shown.contains("1999"), "{shown}");
    let shown = run(&["alias", "show", "recorded in"]).done();
    assert!(shown.contains("Tape"), "{shown}");
    run(&["fact", "change", "tom", "recorded in=2001", "--by", me]).done();
    let shown = run(&["fact", "show", "tom", "recorded in"]).done();
    assert!(shown.contains("2001") && !shown.contains("1999"), "{shown}");

    // The text that is the word itself is refused with both, and never read as the word without saying so.
    let mut fields = vec![];
    for typed in [
        &["fact", "show", "tom", "recorded in view"][..],
        &["fact", "change", "tom", "recorded in view=Oslo", "--by", me],
        &["fact", "add", "tom", "recorded in view=Oslo", "--by", me],
        &["datum", "show", "recorded in view"],
    ] {
        let told = run(typed);
        assert_eq!(told.status, 1, "{typed:?}: {}", told.out);
        assert!(told.out.contains("several-named"), "{typed:?}: {}", told.out);
        let told = run(&[typed, &["--format", "json"]].concat());
        let refused: serde_json::Value = serde_json::from_str(&told.err).unwrap();
        let found = refused["found"]
            .as_array()
            .unwrap_or_else(|| panic!("{refused}"))
            .clone();
        assert_eq!(found[0], "recorded in view", "{refused}");
        fields.push(found[1].as_str().unwrap().to_owned());
    }
    // As a person it is refused as any word is, and nobody is taken for it (R27).
    for typed in [
        &["datum", "add", "x", "--by", "recorded in view"][..],
        &["datum", "search", "a", "--only", "recorded in view"],
    ] {
        let told = run(typed);
        assert_eq!(told.status, 1, "{typed:?}: {}", told.out);
        assert!(told.out.contains("not-a-person"), "{typed:?}: {}", told.out);
    }
    // By its identity it is as before, and all of Tom is still shown.
    let shown = run(&["fact", "show", "tom", &fields[0]]).done();
    assert!(shown.contains("Rome"), "{shown}");
    let shown = run(&["fact", "show", "tom"]).done();
    assert!(shown.contains("Rome") && shown.contains("2001"), "{shown}");
    let shown = run(&["datum", "show", &fields[3]]).done();
    assert!(shown.contains("Film"), "{shown}");
}

/// A word is read before a name, and before an alias that differs by case (R880, R1002). So a datum of an older store that was
/// found by such a text is found by its identity from then on (R1255).
#[test]
fn the_word_for_the_view_of_a_recording_comes_before_a_name_and_an_alias_in_other_letters() {
    for datums in [
        json!([{ "key": "it", "content": "recorded in view" }]),
        json!([
            { "key": "it", "content": "Reel" },
            { "key": "alias", "content": "Recorded In View" },
            { "connects": { "alias": "#alias", "of": "#it" } },
        ]),
    ] {
        let place = Place::new();
        let (me, _) = place.chat();
        let added = place.json(&["do", &captured(&json!({ "by": me, "datums": datums }).to_string())]);
        let it = added["keys"]["it"].as_str().unwrap();
        let shown = place.run(&["datum", "show", "recorded in view"]).done();
        assert!(!shown.contains(it), "{shown}");
        let shown = place.run(&["datum", "show", it]).done();
        assert!(shown.to_lowercase().contains("recorded in view"), "{shown}");
        // An alias goes on leading there as it was given.
        if datums[1].is_object() {
            let shown = place.run(&["datum", "show", "Recorded In View"]).done();
            assert!(shown.contains(it), "{shown}");
        }
    }
}
