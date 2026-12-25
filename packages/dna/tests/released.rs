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

/// The file keeps the name that 0.1.0 gave a word, and a handle that is attached now is kept under its name of today.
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
    let asked = json!({ "do": "handle", "handle": "includes", "asked": { "view": chat } });
    let found = ask(&mut store, &asked).unwrap();
    assert_eq!(found["datums"], json!([added["keys"]["new"]]));
    assert!(store.check().unwrap().is_whole());
}
