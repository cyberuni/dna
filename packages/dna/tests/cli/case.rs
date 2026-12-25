//! Letter case in the commands, search that leads to the datum, and the end of `datum find`.

use super::names::Ada;
use serde_json::{json, Value};

fn id_of(ada: &Ada, text: &str) -> Value {
    ada.json(&["datum", "get", text])["datums"][0]["id"].clone()
}

/// R1002, R1003
#[test]
fn a_datum_is_named_without_regard_to_case_when_nothing_is_named_exactly() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann", "--alias", "Work/Ann"]);
    let elodie = ada.add(&["--name", "Élodie"]);
    for text in ["Ann", "ann", "ANN", "Work/Ann", "work/ann", "WORK/ANN"] {
        assert_eq!(id_of(&ada, text), *ann, "{text}");
    }
    for text in ["élodie", "ÉLODIE", "e\u{301}lodie"] {
        assert_eq!(id_of(&ada, text), *elodie, "{text}");
    }
    ada.refused(&["datum", "show", "elodie"], "not-named");
    // A word of DNA too.
    assert_eq!(id_of(&ada, "Name"), "name");

    // An exact name comes before an alias that differs by case.
    let other = ada.add(&["--name", "work/ANN"]);
    assert_eq!(id_of(&ada, "work/ANN"), *other);
    assert_eq!(
        id_of(&ada, "work/ann"),
        *ann,
        "an alias before a name, also without case"
    );

    // Two that fit without case, and neither exactly.
    let second = ada.add(&["--name", "ANN"]);
    assert_eq!(id_of(&ada, "Ann"), *ann);
    assert_eq!(id_of(&ada, "ANN"), *second);
    let refused = ada.refused(&["datum", "show", "ann"], "several-named");
    assert_eq!(refused["found"], json!([ann, second]));
}

/// R1002
#[test]
fn who_acts_is_named_without_regard_to_case_and_is_one_that_the_view_includes() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "one", "--by", "Ada"]);
    ada.done(&["datum", "add", "two", "--by", "ADA"]);
    ada.done(&["alias", "add", &ada.me, "Boss", "--by", "ada"]);
    ada.done(&["datum", "add", "three", "--by", "bOSS"]);
    ada.refused(&["datum", "add", "x", "--by", "Type"], "not-a-person");
    // A datum of the exact name that the view does not include does not shut out one who it includes.
    ada.add(&["--name", "ada"]);
    ada.done(&["datum", "add", "four", "--by", "ada"]);
    let out = ada.done(&["view", "change", "chat", "--include", "ADA2"]);
    assert!(out.contains("new[1]: ADA2"), "{out}");
    // It is there now, under any case, so no second one is made.
    ada.refused(&["view", "change", "chat", "--include", "ada2"], "already-there");
    let out = ada.done(&["view", "change", "chat", "--include", "Bo", "--include", "BO"]);
    assert!(out.contains("new[1]: Bo"), "{out}");
    let new = ada.json(&["view", "new", "third", "--by", "Cy", "--include", "cy"]);
    assert_eq!(new["new"].as_array().unwrap().len(), 1, "{new}");
}

/// R1002
#[test]
fn a_new_fact_goes_into_the_field_that_differs_only_by_case() {
    let ada = Ada::new();
    ada.add(&["--name", "Ann"]);
    let first = ada.json(&["fact", "add", "ann", "job", "nurse"]);
    ada.done(&["datum", "add", "--name", "Bo"]);
    let out = ada.done(&["fact", "add", "bo", "JOB", "doctor"]);
    let job = first["keys"]["field"].as_str().unwrap();
    assert!(out.contains(&format!("field: job ({job})")), "{out}");
    ada.refused(&["fact", "add", "Ann", "Job", "doctor"], "already-there");
    let edited = ada.done(&["fact", "edit", "ann", "Job", "doctor", "--meaning", "happened"]);
    assert!(edited.contains("fact: "), "{edited}");
    assert!(ada.done(&["datum", "show", "ANN", "--field", "JOB"]).contains("doctor"));
}

/// R1004
#[test]
fn a_new_alias_that_differs_only_by_case_from_one_in_use_is_refused() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann", "--alias", "annie"]);
    let bo = ada.add(&["--name", "Bo"]);
    for typed in [
        &["alias", "add", &bo, "Annie"][..],
        &["alias", "add", &ann, "ANNIE"],
        &["datum", "add", "--alias", "Annie"],
        &["set", "add", &bo, "--alias", "aNNie"],
    ] {
        let refused = ada.refused(typed, "already-there");
        let message = refused["message"].as_str().unwrap();
        assert!(
            message.contains("differs only by case from the alias \"annie\""),
            "{message}"
        );
        assert_eq!(refused["found"], json!([ann]));
    }
    // What is offered takes the alias that stands in the way, as it is written.
    let told = ada.run(&["alias", "add", &bo, "Annie"]);
    assert!(
        told.err.contains("alias remove annie") || told.out.contains("alias remove annie"),
        "{}",
        told.out
    );
    ada.follow_all(&told);
    ada.done(&["alias", "add", &ann, "annie"]);
    ada.refused(&["datum", "add", "--alias", "k", "--alias", "K"], "not-an-alias");
    ada.refused(&["alias", "add", &bo, "Field:x"], "not-an-alias");
    ada.done(&["alias", "add", &bo, "bobby"]);
    ada.refused(&["alias", "change", "bobby", "ANNIE"], "already-there");

    // The case of an alias can be changed, also when it is typed in another case.
    let out = ada.done(&["alias", "change", "ANNIE", "Annie"]);
    assert!(
        out.contains("removed: annie") && !out.contains("still_leads_to"),
        "{out}"
    );
    let shown = ada.json(&["alias", "show", "annie"]);
    assert_eq!(shown["aliases"][0]["alias"], "Annie");
    assert_eq!(shown["count"], 1);
    let out = ada.done(&["alias", "remove", "BOBBY"]);
    assert!(out.contains("removed: bobby"), "{out}");

    // Of two at once that differ by case, one is kept.
    for round in 0..3 {
        let typed: Vec<Vec<String>> = ["race", "Race", "RACE", "rAce"]
            .iter()
            .map(|alias| {
                ["alias", "add", &ann, &format!("{alias}{round}")]
                    .map(String::from)
                    .to_vec()
            })
            .collect();
        assert_eq!(ada.at_once(&typed), 1, "R1004");
    }
}

/// R1004, R999
#[test]
fn a_name_that_differs_only_by_case_is_kept_and_said() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann"]);
    let bo = ada.add(&["--alias", "bo"]);
    for (name, like) in [("ANN", &ann), ("Bo", &bo)] {
        let out = ada.json(&["datum", "add", "--name", name]);
        assert_eq!(out["name_differs_by_case_from"], json!([like]), "{name}");
    }
    let out = ada.done(&["datum", "add", "--name", "Cy"]);
    assert!(!out.contains("differs"), "{out}");
}

/// R1002: a store can hold aliases that differ only by case, as one of 0.1.0 can. Each is found as it is written.
#[test]
fn aliases_that_differ_only_by_case_are_each_found_by_their_text() {
    let ada = Ada::new();
    let one = ada.captured_alias(&["--name", "One"], "key");
    let two = ada.captured_alias(&["--name", "Two"], "Key");
    assert_eq!(id_of(&ada, "key"), *one);
    assert_eq!(id_of(&ada, "Key"), *two);
    let refused = ada.refused(&["datum", "show", "KEY"], "several-named");
    assert_eq!(refused["found"], json!([one, two]));
    ada.follow_all(&ada.run(&["datum", "show", "KEY"]));
    // What stands in the way is one alias, so only what it leads to is named.
    let refused = ada.refused(&["alias", "add", &one, "kEy"], "already-there");
    let message = refused["message"].as_str().unwrap();
    assert_eq!(refused["found"].as_array().unwrap().len(), 1, "{message}");
    ada.refused(&["alias", "remove", "KEY"], "several-named");
    ada.done(&["alias", "remove", "Key"]);
    assert_eq!(id_of(&ada, "KEY"), *one);
}

/// R1002: a request of a program is exact unless it asks.
#[test]
fn a_request_of_a_program_is_exact_unless_it_asks() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann", "--alias", "annie"]);
    for (request, key) in [
        (
            json!({ "do": "alias", "alias": "Annie", "asked": { "view": "chat" } }),
            "datums",
        ),
        (
            json!({ "do": "named", "name": "ann", "asked": { "view": "chat" } }),
            "datums",
        ),
        (
            json!({ "do": "aliases", "alias": "Annie", "asked": { "view": "chat" } }),
            "aliases",
        ),
    ] {
        let mut request = request;
        let exact = ada.json(&["do", &request.to_string()]);
        assert_eq!(exact[key], json!([]), "{request}");
        request["any_case"] = true.into();
        let found = ada.json(&["do", &request.to_string()]);
        assert_eq!(found[key].as_array().unwrap().len(), 1, "{request}: {ann}");
    }
}

/// R1005
#[test]
fn a_search_lists_the_datum_that_an_alias_leads_to_once() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann", "--alias", "annie"]);
    let out = ada.done(&["datum", "search", "annie"]);
    assert!(
        out.starts_with("datums[1]") && out.contains(&format!("{ann},Ann,")),
        "{out}"
    );
    assert!(out.contains(",alias}") && out.contains(",annie\n"), "{out}");
    assert!(out.contains(&format!("datum show {ann}")), "{out}");

    // Two aliases and the name hold the word: the datum is listed once.
    ada.done(&["alias", "add", &ann, "ann-work"]);
    let out = ada.done(&["datum", "search", "ann"]);
    assert!(out.starts_with("datums[1]"), "{out}");
    assert!(out.contains("ann-work annie"), "{out}");
    // Also across parts.
    let out = ada.done(&["datum", "search", "ann", "--most", "1"]);
    let rest = out.lines().any(|line| line.contains("--part"));
    let mut rows = out.matches(&format!("{ann},")).count();
    if rest {
        let mut next = out
            .lines()
            .find(|line| line.contains("--part"))
            .unwrap()
            .trim()
            .to_owned();
        loop {
            let more = ada.follow(&next).done();
            rows += more.matches(&format!("{ann},")).count();
            match more.lines().find(|line| line.contains("--part")) {
                Some(line) => next = line.trim().to_owned(),
                None => break,
            }
        }
    }
    assert_eq!(rows, 1);

    // A datum that holds the words itself has its own row, with the alias.
    let milk = ada.add(&["Buy milk", "--alias", "shop/milk"]);
    let out = ada.done(&["datum", "search", "milk"]);
    assert!(
        out.starts_with("datums[1]") && out.contains("Buy milk") && out.contains("shop/milk"),
        "{out}"
    );

    // A fact shows the datum that it is about, as before.
    ada.done(&["fact", "add", &ann, "note", "likes annie songs"]);
    let out = ada.done(&["datum", "search", "songs"]);
    assert!(out.contains("likes annie songs") && !out.contains("alias"), "{out}");

    // A program gets the match as it was, with where it leads.
    let json = ada.json(&["datum", "search", "shop"]);
    let found = &json["answers"][0]["datums"][0];
    assert_eq!(found["content"], "shop/milk");
    assert_eq!(
        found["leads_to"],
        json!([{ "datum": milk, "aliases": ["shop/milk"], "listed": true }])
    );

    // An alias that was removed is not listed by itself.
    ada.done(&["alias", "remove", "shop/milk"]);
    assert_eq!(
        ada.done(&["datum", "search", "shop"]).lines().next(),
        Some("datums: 0 datums say shop")
    );
}

/// R1006
#[test]
fn datum_find_is_gone_and_says_what_to_use() {
    let ada = Ada::new();
    for typed in [&["datum", "find", "x"][..], &["datum", "find"]] {
        let told = ada.run(typed);
        assert_eq!(told.status, 2, "{}", told.out);
        assert!(
            told.out.contains("datum search <text>") && told.out.contains("datum show <alias>"),
            "{}",
            told.out
        );
    }
}
