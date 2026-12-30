//! A name that a request, or a word of DNA, had before is refused, and the refusal says the new one (D144).

use super::{captured, Place};
use serde_json::json;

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
        (
            r#"{"do":"get","ids":["voice"]}"#,
            "the word is now \\\"dna:includes\\\"",
        ),
    ] {
        let told = place.run(&["request", request, "--format", "json"]);
        assert_ne!(told.status, 0, "{request}: {}", told.out);
        assert!(told.err.contains(said), "{request}: {}", told.err);
    }
}

/// In a store of 0.1.0 a person could name a field `view`. No plain word is a word of DNA, so it is that field (K74, R983).
#[test]
fn a_field_of_a_person_that_is_called_as_a_word_of_dna_stays_theirs() {
    let place = Place::new();
    let (me, _) = place.chat();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat"]].concat());
    run(&["datum", "add", "srv", "--alias", "srv", "--by", &me]).done();
    // As 0.1.0 made the field of `fact add srv view north`.
    let made = format!(
        r##"{{"do":"capture","view":"chat","by":"{me}","datums":[{{"key":"field","content":"view"}},{{"key":"alias","content":"field:view"}},
        {{"connects":{{"alias":"#alias","of":"#field"}}}}]}}"##
    );
    let answer = place.json(&["request", &made]);
    let field = answer["keys"]["field"].as_str().unwrap();
    // The answer names the word of DNA until the thing holds a value in the field.
    let told = run(&["fact", "show", "srv", "view"]);
    assert!(told.out.contains("dna:view"), "R1281: {}", told.out);
    run(&["fact", "add", "srv", &format!("{field}=north"), "--by", &me]).done();
    for typed in [
        &["fact", "show", "srv", "view"][..],
        &["fact", "show", "srv", "view", "--history"],
        &["fact", "change", "srv", "view=south", "--by", &me],
        &["fact", "add", "srv", "view=west", "--by", &me],
    ] {
        let told = run(typed).done();
        assert!(!told.contains("dna:view"), "R1281 {typed:?}: {told}");
    }
    let shown = run(&["fact", "show", "srv", field, "--history"]).done();
    assert!(
        shown.contains("north") && shown.contains("south") && shown.contains("west"),
        "{shown}"
    );
}

/// What words of DNA were called before is free for anybody too (R1279).
#[test]
fn an_old_word_is_a_field_of_its_own() {
    let place = Place::new();
    let (me, _) = place.chat();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat"]].concat());
    run(&["datum", "add", "a", "--alias", "a", "--by", &me]).done();
    for (field, value) in [("voice", "deep"), ("instance", "i-123")] {
        run(&["fact", "add", "a", &format!("{field}={value}"), "--by", &me]).done();
        let shown = run(&["fact", "show", "a", field, "--history"]).done();
        assert!(shown.contains(value), "{shown}");
    }
}

#[test]
fn a_view_change_with_the_view_as_an_option_says_how_to_name_it() {
    let place = Place::new();
    place.chat();
    let told = place.run(&["view", "change", "Kim", "--view", "chat", "--by", "me"]);
    assert!(told.out.contains("name the view first"), "{}", told.out);
    place
        .run(&["datum", "add", "Kim", "--view", "chat", "--by", "me"])
        .done();
    place
        .run(&["view", "change", "chat", "--include", "Kim", "--by", "me"])
        .done();
}

/// R896
#[test]
fn a_name_beside_the_datum_that_has_it_is_that_datum() {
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
        told.status == 0 && told.out.contains("included[1]{datum,kind}:\n  Gus ("),
        "{}",
        told.out
    );
    assert!(!told.out.contains("new["), "{}", told.out);
    // A thing with only content is named by it, so it is that datum too (reach#R880).
    let capture = captured(&json!({ "by": me, "datums": [{ "content": "Mia" }] }).to_string());
    let added = place.json(&["request", &capture]);
    let mia = added["ids"][0].as_str().unwrap();
    let typed = [
        "view",
        "change",
        "chat",
        "--include",
        "Mia",
        "--include",
        mia,
        "--by",
        &me,
    ];
    let told = place.run(&typed).done();
    assert!(
        told.contains("included[1]{datum,kind}:\n  Mia (") && !told.contains("new["),
        "{told}"
    );
}

/// `words-0.1.0.dna` was written by the program of the release 0.1.0. Tom has a value in a field `recorded in` and one in a
/// field `recorded in view`, and each of the two texts is an alias of another datum. All of it stays what it was (K74).
#[test]
fn a_store_of_0_1_0_keeps_what_it_calls_as_dna_calls_the_view_of_a_recording() {
    let place = Place::new();
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/words-0.1.0.dna");
    std::fs::copy(fixture, place.store()).unwrap();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat"]].concat());
    let me = place.json(&["view", "list"])["views"][0]["includes"][0].clone();
    let me = me.as_str().unwrap();
    for (text, value, new, thing) in [
        ("recorded in", "1999", "2001", "Tape"),
        ("recorded in view", "Rome", "Oslo", "Film"),
    ] {
        let shown = run(&["fact", "show", "tom", text]).done();
        assert!(shown.contains(value), "{shown}");
        let shown = run(&["datum", "show", text]).done();
        assert!(shown.contains(thing), "{shown}");
        let pair = format!("{text}={new}");
        run(&["fact", "change", "tom", &pair, "--by", me]).done();
        let shown = run(&["fact", "show", "tom", text]).done();
        assert!(shown.contains(new) && !shown.contains(value), "{shown}");
    }
    let shown = run(&["fact", "show", "tom"]).done();
    assert!(shown.contains("Oslo") && shown.contains("2001"), "{shown}");
}
