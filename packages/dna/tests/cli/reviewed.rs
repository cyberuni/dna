//! What a review of the command line found.

use super::captured;
use super::names::Ada;
use serde_json::{json, Value};

fn capture(ada: &Ada, datums: Value) -> Value {
    let request = json!({ "by": ada.me, "datums": datums });
    ada.json(&["request", &captured(&request.to_string())])["keys"].clone()
}

fn members(ada: &Ada, set: &str) -> Vec<String> {
    let answer = ada.json(&["list", "show", set]);
    let all = answer["sets"][0]["members"].as_array().unwrap().iter();
    all.map(|one| one["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn one_included_with_no_name_fact_is_known_by_its_content() {
    let ada = Ada::new();
    // Set up as `do` sends it, which records no name, and as a new view that was stopped half way leaves it.
    let request = json!({ "do": "new-view", "name": "home", "by": "Cy", "include": ["Cy"] });
    ada.done(&["request", &request.to_string()]);
    let thing = ada.add(&["x", "--by", "Cy", "--view", "home"]);
    assert!(!thing.is_empty(), "R882");
    ada.refused(
        &["view", "change", "home", "--include", "Cy", "--by", "Cy"],
        "already-there",
    );

    // One that has a name is known by that alone.
    let dee = capture(
        &ada,
        json!([
            { "key": "p", "content": "old" },
            { "content": "Dee", "connects": { "subject": "#p", "field": "dna:name" } },
        ]),
    )["p"]
        .as_str()
        .unwrap()
        .to_owned();
    ada.done(&["view", "change", "chat", "--include", &dee]);
    ada.done(&["datum", "add", "y", "--by", "Dee"]);
    ada.refused(&["datum", "add", "y", "--by", "old"], "not-named");
    // Once its name is withdrawn, no fact holds, and the content counts again.
    let shown = ada.json(&["fact", "show", &dee, "dna:name"]);
    let fact = shown["state"][0]["facts"][0]["id"].as_str().unwrap().to_owned();
    ada.done(&["fact", "remove", &fact]);
    ada.done(&["datum", "add", "y", "--by", "old"]);
}

#[test]
fn a_number_is_taken_only_as_it_was_typed() {
    let ada = Ada::new();
    let thing = ada.add(&["x"]);
    for (field, typed, held) in [
        ("a", "1.10", json!("1.10")),
        ("b", "7654e12", json!("7654e12")),
        ("c", "12345678901234567890123", json!("12345678901234567890123")),
        ("d", " 12", json!(" 12")),
        ("e", "12", json!(12)),
        ("f", "-1.5", json!(-1.5)),
        ("g", "9007199254740993", json!(9_007_199_254_740_993_u64)),
        ("h", "true", json!(true)),
        ("i", "\"12\"", json!("12")),
        ("j", "false", json!(false)),
        ("k", "\"a\\nb\"", json!("a\nb")),
        ("l", "\"a\"b\"", json!("\"a\"b\"")),
        ("m", " \"12\"", json!(" \"12\"")),
        ("n", " true", json!(" true")),
    ] {
        ada.done(&["fact", "add", &thing, &format!("{}={}", field, typed)]);
        let shown = ada.json(&["fact", "show", &thing, field]);
        assert_eq!(shown["state"][0]["facts"][0]["content"], held, "R525: {typed}");
        let added = ada.add(&[typed]);
        // A name is the text as it was typed.
        assert_eq!(ada.json(&["datum", "show", &added])["name"], typed, "R885: {typed}");
    }
    ada.done(&["fact", "correct", &thing, "e=2.50"]);
    let shown = ada.json(&["fact", "show", &thing, "e"]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "2.50", "R525");
    for typed in [["datum", "add"].as_slice(), &["fact", "add"], &["fact", "change"]] {
        let help = ada.done(&[typed, &["--help"]].concat());
        assert!(help.contains("'\"12\"'"), "{typed:?}: {help}");
    }
}

#[test]
fn a_move_keeps_the_others_that_a_membership_holds() {
    let ada = Ada::new();
    let [from, to, other, a, b] = ["from", "to", "other", "a", "b"].map(|text| ada.add(&[text]));
    capture(
        &ada,
        json!([{ "content": 1, "connects": { "member": [a, b], "set": [from, other] } }]),
    );
    ada.done(&["list", "move", &a, "--from", &from, "--to", &to]);
    assert_eq!(members(&ada, &from), std::slice::from_ref(&b), "R904");
    assert_eq!(members(&ada, &to), std::slice::from_ref(&a), "R904");
    let mut kept = members(&ada, &other);
    kept.sort();
    let mut both = vec![a.clone(), b.clone()];
    both.sort();
    assert_eq!(kept, both, "R904");
}

#[test]
fn a_withdrawal_does_not_take_a_fact_from_another_thing() {
    let ada = Ada::new();
    let [a, b] = ["a", "b"].map(|text| ada.add(&[text]));
    let field = ada.captured_alias(&["colour"], "field:colour");
    let shared = json!([{ "content": 3, "connects": { "subject": [a, b], "field": field } }]);
    capture(&ada, shared);
    let refused = ada.refused(&["fact", "remove", &a, "colour"], "shared-fact");
    assert!(refused["message"].as_str().unwrap().contains(&b), "R906: {refused}");
    ada.follow_all(&ada.run(&["fact", "remove", &a, "colour"]));
}

#[test]
fn a_field_that_is_called_like_a_column_is_shown_beside_it() {
    let ada = Ada::new();
    let set = ada.add(&["set"]);
    let member = ada.json(&["list", "change", &set, "--add", "one"])["added"][0]["item"]
        .as_str()
        .unwrap()
        .to_owned();
    for field in ["item", "by", "depth", "marks"] {
        ada.done(&["fact", "add", &member, &format!("{}=zzz", field)]);
    }
    for more in [[].as_slice(), &["--depth", "2"]] {
        let fields = [
            "--field", "item", "--field", "by", "--field", "depth", "--field", "marks",
        ];
        let typed = [&["list", "show", &set][..], &fields, more].concat();
        let told = ada.run(&typed);
        let head = told.out.lines().next().unwrap();
        assert!(
            head.contains("field:item") && head.contains("field:by"),
            "{typed:?}: {}",
            told.out
        );
        assert!(told.out.contains(&format!("\n  {member},")), "R578: {}", told.out);
        assert!(
            told.help()
                .iter()
                .any(|one| one.contains(&format!("datum show {member} "))),
            "R583: {}",
            told.out
        );
    }
}

#[test]
fn a_history_takes_in_what_was_merged_and_marks_doubt() {
    let ada = Ada::new();
    let [one, two] = ["one", "two"].map(|text| ada.add(&[text]));
    let cause = ada.add(&["cause"]);
    ada.done(&["fact", "add", &two, "job=nurse", "--because", &cause]);
    capture(&ada, json!([{ "connects": { "duplicate": two, "of": one } }]));
    let history = ada.json(&["fact", "show", &one, "job", "--history"]);
    assert_eq!(history["facts"][0]["value"], "nurse", "R891: {history}");
    assert_eq!(history["facts"][0]["marks"], json!([]), "R891: {history}");
    capture(
        &ada,
        json!([{ "content": "no cause", "connects": { "replaces": cause } }]),
    );
    let history = ada.json(&["fact", "show", &one, "job", "--history"]);
    assert_eq!(history["facts"][0]["marks"], json!(["in-doubt"]), "R578: {history}");
    assert!(
        ada.done(&["fact", "show", &one, "job", "--history"])
            .contains("in-doubt"),
        "R578"
    );
}
