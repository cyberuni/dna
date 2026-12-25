//! `datum alias`, a datum named by the name of one that the view includes, and two of one name.

use super::names::Ada;
use serde_json::{json, Value};

/// Two that the view includes and that have the name Ann.
fn two_anns() -> (Ada, String, String) {
    let ada = Ada::new();
    let [one, two] = [(); 2].map(|()| {
        let ann = ada.add(&["--name", "Ann"]);
        ada.done(&["view", "change", "chat", "--include", &ann]);
        ann
    });
    (ada, one, two)
}

/// R984, R985
#[test]
fn an_alias_is_given_to_a_datum_that_is_there() {
    let ada = Ada::new();
    let milk = ada.add(&["--name", "Milk"]);
    let tea = ada.add(&["--name", "Tea", "--alias", "shop/tea"]);
    let out = ada.run(&["datum", "alias", &milk, "shop/milk"]);
    ada.follow_all(&out);
    let out = out.done();
    assert!(
        out.contains(&format!("datum: {milk}")) && out.contains("alias: shop/milk"),
        "{out}"
    );
    assert!(
        out.contains("dna --store ") && out.contains("datum find shop/milk"),
        "{out}"
    );
    assert_eq!(ada.json(&["datum", "get", "shop/milk"])["datums"][0]["id"], *milk);

    // A second alias for one datum, given by naming it with the first.
    ada.done(&["datum", "alias", "shop/milk", "moo"]);
    assert_eq!(ada.json(&["datum", "get", "moo"])["datums"][0]["id"], *milk);

    let refused = ada.refused(&["datum", "alias", &tea, "shop/milk"], "already-there");
    assert_eq!(refused["found"], json!([milk]));
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains(&format!("leads to {milk}")),
        "{refused}"
    );
    ada.follow_all(&ada.run(&["datum", "alias", &tea, "shop/milk"]));

    let refused = ada.refused(&["datum", "alias", &milk, "shop/milk"], "already-there");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains(&format!("is an alias of {milk}")),
        "{refused}"
    );

    for round in 0..3 {
        let alias = format!("race{round}");
        let typed = ["datum", "alias", &milk, &alias].map(String::from).to_vec();
        assert_eq!(ada.at_once(&vec![typed; 6]), 1, "R985");
    }
}

/// R986, R987
#[test]
fn what_cannot_be_an_alias_is_refused_and_so_is_one_that_would_not_count() {
    let ada = Ada::new();
    let milk = ada.add(&["--name", "Milk"]);
    for (alias, said) in [
        ("", "empty"),
        ("  ", "empty"),
        ("shop/12", "form of an identity"),
        (milk.as_str(), "form of an identity"),
        ("member", "word of DNA"),
        ("claimed-in", "word of DNA"),
        ("view", "word of DNA"),
    ] {
        let refused = ada.refused(&["datum", "alias", &milk, alias], "not-an-alias");
        assert!(refused["message"].as_str().unwrap().contains(said), "{refused}");
    }
    ada.add(&["--alias", "who/eve", "--name", "Eve"]);
    let told = ada.run(&["datum", "alias", &milk, "m", "--by", "who/eve"]);
    assert_eq!(told.status, 1, "{}", told.out);
    assert!(told.out.contains("not-included"), "{}", told.out);
    ada.follow_all(&told);
    ada.refused(&["datum", "get", "m"], "not-named");
    ada.refused(&["datum", "alias", "nothing", "m"], "not-named");
}

/// R880, R988
#[test]
fn two_of_one_name_are_told_apart_by_an_alias() {
    let (ada, one, two) = two_anns();
    for typed in [
        &["datum", "get", "Ann"][..],
        &["fact", "add", "Ann", "city", "Oslo"],
        &["thread", "post", "Ann", "Hello"],
        &["inbox", "--by", "Ann"],
        &["fact", "add", &one, "city", "Oslo", "--by", "Ann"],
        &["view", "new", "other", "--by", "Ann"],
    ] {
        let refused = ada.refused(typed, "several-named");
        assert_eq!(refused["found"], json!([one, two]), "{typed:?}");
        let help: Vec<&str> = refused["help"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let offered = format!("datum alias {one} <alias> --by <your-identity> --view chat");
        assert!(help.iter().any(|one| one.ends_with(&offered)), "{typed:?}: {help:?}");
    }
    let told = ada.run(&["fact", "add", &one, "city", "Oslo", "--by", "Ann"]);
    ada.follow_all(&told);

    // The offered command was followed with `other-alias`, for the first of the two.
    ada.done(&["datum", "alias", &two, "ann-work"]);
    assert_eq!(ada.json(&["datum", "get", "ann-work"])["datums"][0]["id"], *two);
    ada.done(&["fact", "add", "ann-work", "city", "Oslo", "--by", "other-alias"]);
    let shown = ada.json(&["datum", "show", &two, "--field", "city", "--only", "other-alias"]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "Oslo");
    assert_eq!(shown["state"][0]["facts"][0]["recording"]["by"], *one);
}

/// R880: an alias is read before a name.
#[test]
fn an_alias_wins_over_a_name() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann"]);
    ada.done(&["view", "change", "chat", "--include", &ann]);
    let other = ada.add(&["--name", "Bo"]);
    assert_eq!(ada.json(&["datum", "get", "Ann"])["datums"][0]["id"], *ann);
    ada.done(&["datum", "alias", &other, "Ann"]);
    assert_eq!(ada.json(&["datum", "get", "Ann"])["datums"][0]["id"], *other);
}

/// R880: every place that takes a datum takes the name of one that the view includes.
#[test]
fn each_place_that_takes_a_datum_takes_a_name() {
    let ada = Ada::new();
    ada.done(&["view", "change", "chat", "--include", "Ann", "--include", "Todo"]);
    let ann = ada.json(&["datum", "get", "Ann"])["datums"][0]["id"].clone();
    for typed in [
        &["fact", "add", "Ann", "city", "Oslo"][..],
        &["fact", "history", "Ann", "city"],
        &["fact", "edit", "Ann", "city", "Rome", "--meaning", "happened"],
        &["fact", "withdraw", "Ann", "city"],
        &["datum", "show", "Ann"],
        &["datum", "connections", "Ann"],
        &["datum", "add", "note", "--connect", "about=Ann"],
        &["set", "add", "Todo", "Ann"],
        &["set", "show", "Todo"],
        &["thread", "post", "Todo", "Hello", "--awaits", "Ann"],
        &["thread", "read", "Todo"],
        &["answer", "keep", "All well", "--from", "Ann"],
        &["datum", "alias", "Ann", "annie"],
    ] {
        // `about` is a role that no datum is, until it is given.
        if typed.contains(&"about=Ann") {
            ada.done(&["datum", "add", "--alias", "about"]);
        }
        ada.done(typed);
    }
    assert_eq!(ada.json(&["datum", "get", "annie"])["datums"][0]["id"], ann);

    // A field is never read by a name.
    let added = ada.json(&["fact", "add", "Todo", "Ann", "1"]);
    assert_ne!(added["keys"]["field"], ann);
    assert!(added["keys"]["field"].is_string(), "{added}");
}

/// R989
#[test]
fn an_answer_tells_which_datums_a_name_made() {
    let ada = Ada::new();
    let bo = ada.add(&["--alias", "who/bo", "--name", "Bo"]);
    let added = ada.json(&["view", "change", "chat", "--include", "who/bo", "--include", "Cy"]);
    assert_eq!(added["new"], json!([added["keys"]["who1"]]));
    let out = ada.done(&["view", "change", "chat", "--include", "Di"]);
    assert!(out.contains("new[1]: Di ("), "{out}");
    let out = ada.done(&["view", "change", "chat", "--include", &ada.add(&["--name", "Ed"])]);
    assert!(!out.contains("new["), "{out}");

    let made = ada.json(&["view", "new", "team", "--by", "who/bo", "--include", "Flo"]);
    assert_eq!(made["new"].as_array().unwrap().len(), 1, "{made}");
    assert_ne!(made["new"][0], *bo);
    let out = ada.done(&[
        "view",
        "new",
        "pair",
        "--by",
        "Gil",
        "--include",
        "Gil",
        "--include",
        &bo,
    ]);
    assert!(out.contains("new[1]: Gil ("), "{out}");
}

/// R880: the plain case, for a datum that the view does not include.
#[test]
fn a_datum_that_was_added_with_a_name_is_named_by_it() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann"]);
    ada.done(&["fact", "add", "Ann", "job", "nurse"]);
    assert!(ada.done(&["datum", "show", "Ann"]).contains("nurse"));
    ada.done(&["datum", "alias", "Ann", "annie"]);
    assert_eq!(ada.json(&["datum", "get", "annie"])["datums"][0]["id"], *ann);
    ada.refused(&["datum", "show", "ann"], "not-named");

    // Names with no word are found as any other.
    for name in ["C++", "++", "日本"] {
        let id = ada.add(&["--name", name]);
        assert_eq!(ada.json(&["datum", "get", name])["datums"][0]["id"], *id, "{name}");
    }

    // Several are refused, with each identity and an alias to give.
    let other = ada.add(&["--name", "Ann"]);
    let refused = ada.refused(&["datum", "show", "Ann"], "several-named");
    assert_eq!(refused["found"], json!([ann, other]));
    let offered = format!("datum alias {ann} <alias> --by <your-identity> --view chat");
    let help = refused["help"].as_array().unwrap();
    assert!(
        help.iter().any(|one| one.as_str().unwrap().ends_with(&offered)),
        "{help:?}"
    );
}

/// R880, R991: a name follows what holds now, and only what counts.
#[test]
fn a_name_that_was_changed_withdrawn_or_not_counted_finds_nothing() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann"]);
    ada.done(&["fact", "edit", "Ann", "name", "Anna", "--meaning", "happened"]);
    assert_eq!(ada.json(&["datum", "get", "Anna"])["datums"][0]["id"], *ann);
    ada.refused(&["datum", "get", "Ann"], "not-named");
    ada.done(&["fact", "withdraw", "Anna", "name"]);
    ada.refused(&["datum", "get", "Anna"], "not-named");

    // What one that the view does not include says gives no name.
    let eve = ada.add(&["--alias", "who/eve"]);
    let bo = ada.add(&["Bo the datum"]);
    ada.done(&["fact", "add", &bo, "name", "Bo", "--by", &eve]);
    ada.refused(&["datum", "get", "Bo"], "not-named");

    // One that is included and has no fact in `name` is named by its content, and nothing else is.
    ada.done(&["view", "change", "chat", "--include", &bo]);
    ada.add(&["Loose"]);
    ada.refused(&["datum", "get", "Loose"], "not-named");
    let tea = ada.add(&["Tea"]);
    ada.done(&["view", "change", "chat", "--include", &tea]);
    assert_eq!(ada.json(&["datum", "get", "Tea"])["datums"][0]["id"], *tea);
}

/// R992: who acts is one that the view includes.
#[test]
fn a_person_who_is_not_included_is_told_so_with_how_to_include() {
    let ada = Ada::new();
    let mia = ada.add(&["--name", "Mia"]);
    for typed in [
        &["datum", "add", "x", "--by", "Mia"][..],
        &["inbox", "--by", "Mia"],
        &["datum", "show", "name", "--only", "Mia"],
        &["thread", "post", &mia, "Hello", "--awaits", "Mia"],
    ] {
        let refused = ada.refused(typed, "not-included");
        assert_eq!(refused["found"], json!([mia]), "{typed:?}");
        let message = refused["message"].as_str().unwrap();
        assert!(
            message.contains("does not include") && message.contains(&mia),
            "{message}"
        );
    }
    let told = ada.run(&["inbox", "--by", "Mia"]);
    assert!(
        told.out.contains(&format!("view change chat --include {mia}")),
        "{}",
        told.out
    );
    ada.follow_all(&told);
    ada.done(&["inbox", "--by", "Mia"]);
}

/// R895, R897, R989: a name that one datum has includes that datum.
#[test]
fn including_a_name_that_a_datum_has_makes_no_second_one() {
    let ada = Ada::new();
    let mia = ada.add(&["--name", "Mia"]);
    let added = ada.json(&["view", "change", "chat", "--include", "Mia"]);
    assert_eq!(added["keys"], json!({}));
    assert!(added["new"].is_null(), "{added}");
    assert_eq!(ada.json(&["datum", "get", "Mia"])["datums"][0]["id"], *mia);
    ada.refused(&["view", "change", "chat", "--include", "Mia"], "already-there");

    let lee = ada.add(&["--name", "Lee"]);
    let made = ada.json(&["view", "new", "team", "--by", "Lee", "--include", "Lee"]);
    assert_eq!(made["by"], *lee, "{made}");
    assert!(made["new"].is_null(), "{made}");

    ada.add(&["--name", "Kim"]);
    ada.add(&["--name", "Kim"]);
    ada.refused(&["view", "change", "chat", "--include", "Kim"], "several-named");
    ada.refused(
        &["view", "new", "other", "--by", "Ada", "--include", "Kim"],
        "several-named",
    );
}
