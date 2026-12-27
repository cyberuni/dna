//! A store that a released DNA wrote opens in this one and answers the same, under the names that are used now (D144).
//!
//! `fixtures/by-0.1.0.dna` was written by the program of the release 0.1.0, and `by-0.1.0.json` holds what that program
//! answered about it. Neither is ever written again.

use dna::{api, sqlite::Sqlite, store::Store};
use serde_json::{json, Map, Value};
use std::{fs, path::Path};

const NOW: i64 = 1_900_000_000_000_000;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

/// What 0.1.0 called a thing, as it is called now.
fn now(text: &str) -> &str {
    match text {
        "instance" => "view",
        "instances" => "views",
        "voice" => "includes",
        "voices" => "only",
        text => text,
    }
}

fn renamed(value: &Value) -> Value {
    match value {
        Value::String(text) => now(text).into(),
        Value::Array(all) => all.iter().map(renamed).collect(),
        Value::Object(all) => {
            // A list of voices has one name in a view and another in the settings of a question.
            let of_view = all.contains_key("id");
            let parts = all.iter().map(|(name, value)| {
                let new = match of_view && name == "voices" {
                    true => "includes",
                    false => now(name),
                };
                (new.to_owned(), renamed(value))
            });
            parts.collect::<Map<_, _>>().into()
        }
        value => value.clone(),
    }
}

/// Whether `answer` says all that `before` said. A later DNA may give a part that 0.1.0 did not, and changes none.
fn says_all(answer: &Value, before: &Value) -> bool {
    match (answer, before) {
        (Value::Object(answer), Value::Object(before)) => before
            .iter()
            .all(|(name, value)| answer.get(name).is_some_and(|now| says_all(now, value))),
        (Value::Array(answer), Value::Array(before)) => {
            answer.len() == before.len() && answer.iter().zip(before).all(|(now, was)| says_all(now, was))
        }
        _ => answer == before,
    }
}

fn ask(store: &mut Sqlite, request: &Value) -> Result<Value, api::Failure> {
    let request: api::Request = serde_json::from_value(request.clone()).unwrap();
    api::run(store, &request, NOW)
}

#[test]
fn a_store_that_0_1_0_wrote_answers_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(fixture("by-0.1.0.dna"), &path).unwrap();
    let told: Value = serde_json::from_slice(&fs::read(fixture("by-0.1.0.json")).unwrap()).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    assert!(store.check().unwrap().is_whole());

    for one in told.as_array().unwrap() {
        let asked = renamed(&one["asked"]);
        let answer = ask(&mut store, &asked).unwrap();
        let before = renamed(&one["answer"]);
        assert!(says_all(&answer, &before), "{asked}\nbefore: {before}\nnow: {answer}");
    }

    // A word is asked for by its new name only, and the refusal of the old one says it.
    for (old, new) in [("instance", "view"), ("voice", "includes")] {
        let got = ask(&mut store, &json!({ "do": "get", "ids": [new] })).unwrap();
        assert_eq!(got["datums"][0]["content"], new);
        let refused = ask(&mut store, &json!({ "do": "get", "ids": [old] })).unwrap_err();
        assert_eq!(refused.cause, "not-an-identity");
        assert!(refused.message.contains(&format!("{new:?}")), "{}", refused.message);
    }

    // What is recorded now goes with what the old store holds.
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let (chat, me) = (&views["views"][0]["id"], &views["views"][0]["includes"][0]);
    let datums = json!([{ "key": "new", "content": "new" }, { "connects": { "view": chat, "includes": "#new" } }]);
    let added = ask(&mut store, &json!({ "do": "capture", "by": me, "datums": datums })).unwrap();
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let includes = views["views"][0]["includes"].as_array().unwrap();
    assert!(includes.contains(&added["keys"]["new"]), "{views}");
    assert!(store.check().unwrap().is_whole());
}

/// The file keeps the name that 0.1.0 gave a word, and an alias that is attached now is kept under its name of today.
#[test]
fn a_word_with_a_new_name_can_be_a_handle_in_a_store_that_0_1_0_wrote() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(fixture("by-0.1.0.dna"), &path).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let (chat, me) = (&views["views"][0]["id"], &views["views"][0]["includes"][0]);
    let datums = json!([{ "key": "new", "content": "new" }, { "connects": { "alias": "includes", "of": "#new" } }]);
    let added = ask(&mut store, &json!({ "do": "capture", "by": me, "datums": datums })).unwrap();
    let asked = json!({ "do": "alias", "alias": "includes", "asked": { "view": chat } });
    let found = ask(&mut store, &asked).unwrap();
    assert_eq!(found["datums"], json!([added["keys"]["new"]]));
    assert!(store.check().unwrap().is_whole());
}

/// Without the view of each recording, which only this DNA tells (capture#R1254).
fn without_views(value: &Value) -> Value {
    match value {
        Value::Array(all) => all.iter().map(without_views).collect(),
        Value::Object(all) => {
            let is_recording = all.contains_key("by") && all.contains_key("from") && all.contains_key("why");
            let parts = all.iter().filter(|(name, value)| {
                let is_the_view = is_recording && *name == "view";
                assert!(!is_the_view || value.is_null(), "R1255: an old recording names no view");
                !is_the_view
            });
            let parts = parts.map(|(name, value)| (name.clone(), without_views(value)));
            parts.collect::<Map<_, _>>().into()
        }
        value => value.clone(),
    }
}

/// `form-6.dna` was written by the last DNA whose recordings named no view, and `form-6.json` holds what it answered.
#[test]
fn a_store_whose_recordings_name_no_view_answers_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(fixture("form-6.dna"), &path).unwrap();
    let told: Value = serde_json::from_slice(&fs::read(fixture("form-6.json")).unwrap()).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    assert!(store.is_raised);
    assert_eq!(store.check().unwrap().problems, vec![], "R725");
    for one in told.as_array().unwrap() {
        let answer = ask(&mut store, &one["asked"]).unwrap();
        assert_eq!(without_views(&answer), one["answer"], "R28, R1255: {}", one["asked"]);
    }

    // What is recorded now names its view, also what takes the place of something old.
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let (mission, ada) = (&views["views"][1]["id"], &views["views"][0]["includes"][0]);
    let tom = &told[4]["asked"]["thing"];
    let datums = json!([{ "content": "here", "connects": { "subject": tom, "field": "text" } }]);
    let asked = json!({ "do": "capture", "by": ada, "datums": datums, "view": "mission" });
    let made = ask(&mut store, &asked).unwrap();
    let got = ask(&mut store, &json!({ "do": "get", "ids": made["ids"] })).unwrap();
    assert_eq!(&got["datums"][0]["recording"]["view"], mission, "R1250: {got}");
    assert_eq!(store.check().unwrap().problems, vec![], "R725");
}

/// The older forms that a released DNA, or one before the release, wrote.
#[test]
fn a_store_of_each_older_form_is_whole_once_it_is_opened() {
    for name in ["before-words.dna", "by-0.1.0.dna", "form-6.dna"] {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("old.dna");
        fs::copy(fixture(name), &path).unwrap();
        let before = dna::sqlite::form_of(&path).unwrap().unwrap();
        assert!(before < dna::sqlite::FORM, "{name}");
        let store = Sqlite::open(&path).unwrap();
        assert_eq!(store.check().unwrap().problems, vec![], "{name}");
        for change in store.changes(dna::follow::BEGINNING, usize::MAX).unwrap() {
            assert_eq!(change.recording.view, None, "R1255: {name}");
        }
        drop(store);
        assert_eq!(dna::sqlite::form_of(&path), Ok(Some(dna::sqlite::FORM)), "{name}");
    }
}
