//! `dna alias`, a datum or a person named by an alias or a name, two of one name, and those that were merged.

use super::captured;
use super::names::Ada;
use super::Told;
use serde_json::{json, Value};

/// Two that the view includes and that have the name Ann.
fn two_anns() -> (Ada, String, String) {
    let ada = Ada::new();
    let [one, two] = [(); 2].map(|()| {
        let ann = ada.add(&["Ann"]);
        ada.done(&["view", "change", "chat", "--include", &ann]);
        ann
    });
    (ada, one, two)
}

/// R984, R985
#[test]
fn an_alias_is_given_to_a_datum_that_is_there() {
    let ada = Ada::new();
    let milk = ada.add(&["Milk"]);
    let tea = ada.add(&["Tea", "--alias", "shop/tea"]);
    let out = ada.run(&["alias", "add", &milk, "shop/milk"]);
    ada.follow_all(&out);
    let out = out.done();
    assert!(
        out.contains(&format!("datum: {milk}")) && out.contains("alias: shop/milk"),
        "{out}"
    );
    assert!(
        out.contains("dna --store ") && out.contains("datum show shop/milk"),
        "{out}"
    );
    assert_eq!(ada.json(&["datum", "show", "shop/milk"])["datum"], *milk);

    // A second alias for one datum, given by naming it with the first.
    ada.done(&["alias", "add", "shop/milk", "moo"]);
    assert_eq!(ada.json(&["datum", "show", "moo"])["datum"], *milk);

    let refused = ada.refused(&["alias", "add", &tea, "shop/milk"], "already-there");
    assert_eq!(refused["found"], json!([milk]));
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains(&format!("leads to Milk ({milk})")),
        "{refused}"
    );
    let told = ada.run(&["alias", "add", &tea, "shop/milk"]);

    let refused = ada.refused(&["alias", "add", &milk, "shop/milk"], "already-there");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains(&format!("is an alias of Milk ({milk})")),
        "{refused}"
    );

    // What is offered takes the alias from the first, so it can then be given to the other.
    ada.follow_all(&told);
    ada.done(&["alias", "add", &tea, "shop/milk"]);

    for round in 0..3 {
        let alias = format!("race{round}");
        let typed = ["alias", "add", &milk, &alias].map(String::from).to_vec();
        assert_eq!(ada.at_once(&vec![typed; 6]), 1, "R985");
    }
}

/// R986, R987
#[test]
fn what_cannot_be_an_alias_is_refused_and_so_is_one_that_would_not_count() {
    let ada = Ada::new();
    let milk = ada.add(&["Milk"]);
    for (alias, said) in [
        ("", "empty"),
        ("  ", "empty"),
        ("shop/12", "form of an identity"),
        (milk.as_str(), "form of an identity"),
        ("member", "word of DNA"),
        ("claimed-in", "word of DNA"),
        ("view", "word of DNA"),
    ] {
        let refused = ada.refused(&["alias", "add", &milk, alias], "not-an-alias");
        assert!(refused["message"].as_str().unwrap().contains(said), "{refused}");
    }
    ada.add(&["Eve", "--alias", "who/eve"]);
    let told = ada.run(&["alias", "add", &milk, "m", "--by", "who/eve"]);
    assert_eq!(told.status, 1, "{}", told.out);
    assert!(told.out.contains("not-included"), "{}", told.out);
    ada.follow_all(&told);
    ada.refused(&["datum", "show", "m"], "not-named");
    ada.refused(&["alias", "add", "nothing", "m"], "not-named");
}

/// R880, R988
#[test]
fn two_of_one_name_are_told_apart_by_an_alias() {
    let (ada, one, two) = two_anns();
    for typed in [
        &["datum", "show", "Ann"][..],
        &["fact", "add", "Ann", "city=Oslo"],
        &["thread", "post", "Ann", "Hello"],
        &["inbox", "--by", "Ann"],
        &["fact", "add", &one, "city=Oslo", "--by", "Ann"],
        &["view", "add", "other", "--by", "Ann"],
    ] {
        let refused = ada.refused(typed, "several-named");
        assert_eq!(refused["found"], json!([one, two]), "{typed:?}");
        let help: Vec<&str> = refused["help"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let offered = format!("alias add {one} <alias> --by <your-identity> --view chat");
        assert!(help.iter().any(|one| one.ends_with(&offered)), "{typed:?}: {help:?}");
    }
    let told = ada.run(&["fact", "add", &one, "city=Oslo", "--by", "Ann"]);
    ada.follow_all(&told);

    // The offered command was followed with `other-alias`, for the first of the two.
    ada.done(&["alias", "add", &two, "ann-work"]);
    assert_eq!(ada.json(&["datum", "show", "ann-work"])["datum"], *two);
    ada.done(&["fact", "add", "ann-work", "city=Oslo", "--by", "other-alias"]);
    let shown = ada.json(&["fact", "show", &two, "city", "--only", "other-alias"]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "Oslo");
    assert_eq!(shown["state"][0]["facts"][0]["recording"]["by"], *one);
}

/// R880: an alias is read before a name.
#[test]
fn an_alias_wins_over_a_name() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["view", "change", "chat", "--include", &ann]);
    let other = ada.add(&["Bo"]);
    assert_eq!(ada.json(&["datum", "show", "Ann"])["datum"], *ann);
    ada.done(&["alias", "add", &other, "Ann"]);
    assert_eq!(ada.json(&["datum", "show", "Ann"])["datum"], *other);
}

/// R880: every place that takes a datum takes the name of one that the view includes.
#[test]
fn each_place_that_takes_a_datum_takes_a_name() {
    let ada = Ada::new();
    ada.done(&["view", "change", "chat", "--include", "Ann", "--include", "Todo"]);
    let ann = ada.json(&["datum", "show", "Ann"])["datum"].clone();
    for typed in [
        &["fact", "add", "Ann", "city=Oslo"][..],
        &["fact", "show", "Ann", "city", "--history"],
        &["fact", "change", "Ann", "city=Rome"],
        &["fact", "remove", "Ann", "city"],
        &["datum", "show", "Ann"],
        &["datum", "add", "note", "about=@Ann"],
        &["set", "add", "Todo", "Ann"],
        &["set", "show", "Todo"],
        &["thread", "post", "Todo", "Hello", "--awaits", "Ann"],
        &["thread", "read", "Todo"],
        &["datum", "add", "All well", "--derived-from", "Ann"],
        &["alias", "add", "Ann", "annie"],
    ] {
        // `about` is a role that no datum is, until it is given.
        if typed.contains(&"about=@Ann") {
            ada.done(&["datum", "add", "thing", "--alias", "about"]);
        }
        ada.done(typed);
    }
    assert_eq!(ada.json(&["datum", "show", "annie"])["datum"], ann);

    // A field is never read by a name.
    let added = ada.json(&["fact", "add", "Todo", "Ann=1"]);
    assert_ne!(added["keys"]["field"], ann);
    assert!(added["keys"]["field"].is_string(), "{added}");
}

/// R989
#[test]
fn an_answer_tells_which_datums_a_name_made() {
    let ada = Ada::new();
    let bo = ada.add(&["Bo", "--alias", "who/bo"]);
    let added = ada.json(&["view", "change", "chat", "--include", "who/bo", "--include", "Cy"]);
    assert_eq!(added["new"].as_array().unwrap().len(), 1, "{added}");
    assert_eq!(added["existing"], json!([bo]));
    let out = ada.done(&["view", "change", "chat", "--include", "Di"]);
    assert!(out.contains("new[1]: Di ("), "{out}");
    let out = ada.done(&["view", "change", "chat", "--include", &ada.add(&["Ed"])]);
    assert!(!out.contains("new["), "{out}");

    let made = ada.json(&["view", "add", "team", "--by", "who/bo", "--include", "Flo"]);
    assert_eq!(made["new"].as_array().unwrap().len(), 1, "{made}");
    assert_ne!(made["new"][0], *bo);
    let out = ada.done(&[
        "view",
        "add",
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
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", "Ann", "job=nurse"]);
    assert!(ada.done(&["datum", "show", "Ann"]).contains("nurse"));
    ada.done(&["alias", "add", "Ann", "annie"]);
    assert_eq!(ada.json(&["datum", "show", "annie"])["datum"], *ann);
    // The alias `annie` is no `ann`, which the name is without regard to case.
    assert_eq!(ada.json(&["datum", "show", "ann"])["datum"], *ann);
    ada.refused(&["datum", "show", "an"], "not-named");

    // Names with no word are found as any other.
    for name in ["C++", "++", "日本"] {
        let id = ada.add(&[name]);
        assert_eq!(ada.json(&["datum", "show", name])["datum"], *id, "{name}");
    }

    // Several are refused, with each identity and an alias to give.
    let other = ada.add(&["Ann"]);
    let refused = ada.refused(&["datum", "show", "Ann"], "several-named");
    assert_eq!(refused["found"], json!([ann, other]));
    let offered = format!("alias add {ann} <alias> --by <your-identity> --view chat");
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
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "change", "Ann", "name=Anna"]);
    assert_eq!(ada.json(&["datum", "show", "Anna"])["datum"], *ann);
    ada.refused(&["datum", "show", "Ann"], "not-named");
    ada.done(&["fact", "remove", "Anna", "name"]);
    ada.refused(&["datum", "show", "Anna"], "not-named");

    // What one that the view does not include says gives no name.
    let eve = ada.add(&["--alias", "who/eve"]);
    let bo = ada.content("Bo the datum");
    ada.done(&["fact", "add", &bo, "name=Bo", "--by", &eve]);
    ada.refused(&["datum", "show", "Bo"], "not-named");

    // One that is included and has no fact in `name` is named by its content, and nothing else is.
    ada.done(&["view", "change", "chat", "--include", &bo]);
    ada.content("Loose");
    ada.refused(&["datum", "show", "Loose"], "not-named");
    let tea = ada.content("Tea");
    ada.done(&["view", "change", "chat", "--include", &tea]);
    assert_eq!(ada.json(&["datum", "show", "Tea"])["datum"], *tea);
}

/// R992: who acts is one that the view includes.
#[test]
fn a_person_who_is_not_included_is_told_so_with_how_to_include() {
    let ada = Ada::new();
    let mia = ada.add(&["Mia"]);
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
    let mia = ada.add(&["Mia"]);
    let added = ada.json(&["view", "change", "chat", "--include", "Mia"]);
    assert_eq!(added["existing"], json!([mia]));
    assert!(added["new"].is_null(), "{added}");
    assert_eq!(ada.json(&["datum", "show", "Mia"])["datum"], *mia);
    ada.refused(&["view", "change", "chat", "--include", "Mia"], "already-there");

    let lee = ada.add(&["Lee"]);
    let made = ada.json(&["view", "add", "team", "--by", "Lee", "--include", "Lee"]);
    assert_eq!(made["by"], *lee, "{made}");
    assert!(made["new"].is_null(), "{made}");

    ada.add(&["Kim"]);
    ada.add(&["Kim"]);
    ada.refused(&["view", "change", "chat", "--include", "Kim"], "several-named");
    ada.refused(
        &["view", "add", "other", "--by", "Ada", "--include", "Kim"],
        "several-named",
    );
}

/// R993: an alias is changed to another in one capture.
#[test]
fn an_alias_is_changed_for_another() {
    let ada = Ada::new();
    let milk = ada.add(&["Milk", "--alias", "moo"]);
    let tea = ada.add(&["Tea", "--alias", "leaf"]);

    // All or nothing: a taken new alias leaves the old one.
    let refused = ada.refused(&["alias", "change", "moo", "leaf"], "already-there");
    assert_eq!(refused["found"], json!([tea]));
    ada.follow_all(&ada.run(&["alias", "change", "moo", "moo"]));
    let out = ada.run(&["alias", "change", "moo", "shop/milk"]);
    ada.follow_all(&out);
    assert!(out.done().contains("removed: moo"));
    ada.refused(&["datum", "show", "moo"], "not-named");
    assert_eq!(ada.json(&["datum", "show", "shop/milk"])["datum"], *milk);
    ada.refused(&["alias", "change", "moo", "cow"], "not-named");
    ada.refused(&["alias", "change", "shop/milk", "member"], "not-an-alias");

    for round in 0..3 {
        ada.done(&["alias", "add", &milk, &format!("from{round}")]);
        let typed: Vec<Vec<String>> = (0..6)
            .map(|to| {
                let typed = ["alias", "change", &format!("from{round}"), &format!("to{round}-{to}")];
                typed.map(String::from).to_vec()
            })
            .collect();
        assert_eq!(ada.at_once(&typed), 1);
    }
}

/// R994, R995: a removed alias leads nowhere, can be given again, and was there before.
#[test]
fn a_removed_alias_leads_nowhere_and_is_still_known_of_an_earlier_moment() {
    let ada = Ada::new();
    let milk = ada.add(&["Milk"]);
    let tea = ada.add(&["Tea"]);
    ada.done(&["alias", "add", &milk, "drink"]);
    let before = ada.last();
    let before = before.as_str().unwrap();
    let out = ada.run(&["alias", "remove", "drink"]);
    ada.follow_all(&out);
    assert!(out.done().contains("removed: drink"));
    ada.refused(&["datum", "show", "drink"], "not-named");
    ada.refused(&["alias", "remove", "drink"], "not-named");
    assert_eq!(ada.json(&["alias", "list"])["count"], 0);
    let then = ada.json(&[
        "do",
        &json!({ "do": "aliases", "alias": "drink", "asked": { "view": "chat", "recorded_by": before } }).to_string(),
    ]);
    assert_eq!(then["aliases"][0]["of"], *milk, "{then}");
    let then = ada.json(&["datum", "show", &milk, "--recorded-by", before]);
    assert_eq!(then["aliases"], json!(["drink"]), "{then}");

    ada.done(&["alias", "add", &tea, "drink"]);
    assert_eq!(ada.json(&["datum", "show", "drink"])["datum"], *tea);

    // Another person the view includes removes it too.
    let bo = ada.add(&["Bo", "--alias", "who/bo"]);
    ada.done(&["view", "change", "chat", "--include", &bo]);
    ada.done(&["alias", "remove", "drink", "--by", "who/bo"]);
    ada.refused(&["datum", "show", "drink"], "not-named");
    ada.done(&["alias", "add", &milk, "drink"]);
    let eve = ada.add(&["Eve"]);
    ada.refused(&["alias", "remove", "drink", "--by", &eve], "not-included");
}

/// R996: an alias that several datums have is changed or removed for the one that is named.
#[test]
fn an_alias_of_several_is_settled_by_naming_the_datum() {
    let ada = Ada::new();
    let [one, two] = ["One", "Two"].map(|name| ada.add(&[name]));
    // One connection holds the alias for both, as a capture can.
    let datums = json!([
        { "key": "a", "content": "both" },
        { "connects": { "alias": "#a", "of": [one, two] } },
    ]);
    ada.done(&["do", &captured(&json!({ "by": ada.me, "datums": datums }).to_string())]);
    let both = json!([one, two]);
    for typed in [&["alias", "remove", "both"][..], &["alias", "change", "both", "one"]] {
        let refused = ada.refused(typed, "several-named");
        assert_eq!(refused["found"], both, "{typed:?}");
        let help = refused["help"].to_string();
        assert!(help.contains(&format!("--of {one}")), "{help}");
    }
    ada.done(&["alias", "remove", "both", "--of", &one]);
    assert_eq!(ada.json(&["datum", "show", "both"])["datum"], *two);
    ada.refused(&["alias", "remove", "both", "--of", &one], "not-named");
}

/// R997: the aliases of the view, each with its datum, and those of one datum where it is shown.
#[test]
fn aliases_are_listed_with_a_count_and_shown_with_the_datum() {
    let ada = Ada::new();
    assert!(ada.done(&["alias", "list"]).contains("aliases: 0 aliases"));
    let ann = ada.add(&["Ann"]);
    ada.not_understood(&["alias", "list", &ann]);
    assert!(!ada.done(&["datum", "show", &ann]).contains("aliases"));
    ada.done(&["alias", "add", &ann, "annie"]);
    ada.done(&["alias", "add", &ann, "ann"]);
    ada.add(&["Bo", "--alias", "bo"]);

    let out = ada.run(&["alias", "list"]);
    ada.follow_all(&out);
    let out = out.done();
    assert!(out.starts_with("count: 3\naliases[3]{alias,datum,name}:"), "{out}");
    assert!(out.contains(&format!("ann,{ann},Ann")), "{out}");
    assert!(ada.done(&["alias"]).contains("aliases[3]"));

    let shown = ada.done(&["datum", "show", "Ann"]);
    assert!(shown.contains("\naliases: ann, annie\n"), "{shown}");
    assert!(ada
        .done(&["datum", "show", "Ann", "--format", "text"])
        .contains("aliases: ann, annie"));
    assert_eq!(ada.json(&["datum", "show", "Ann"])["aliases"], json!(["ann", "annie"]));
    assert_eq!(
        ada.json(&["datum", "show", "Ann"])["facts"].as_array().unwrap().len(),
        1
    );

    for at in 0..30 {
        ada.add(&["--alias", &format!("many{at:02}")]);
    }
    let out = ada.done(&["alias", "list"]);
    assert!(
        out.starts_with("count: 33\naliases[30]") && out.contains("more: true"),
        "{out}"
    );
    assert_eq!(ada.json(&["alias", "list"])["aliases"].as_array().unwrap().len(), 33);
}

/// R998, R999: a text that is both an alias and a name is said.
#[test]
fn an_answer_says_when_a_text_is_an_alias_and_a_name() {
    let ada = Ada::new();
    let [one, two] = [(); 2].map(|()| ada.add(&["Ada the second"]));
    let out = ada.done(&["alias", "add", &two, "Ada the second"]);
    assert!(
        out.contains(&format!("also_name_of[1]: Ada the second ({one})")),
        "{out}"
    );
    assert_eq!(ada.json(&["datum", "show", "Ada the second"])["datum"], *two);

    for typed in [
        &["datum", "add", "Ada the second"][..],
        &["datum", "add", "Ada the second", "--alias", "third"],
    ] {
        let out = ada.done(typed);
        assert!(
            out.contains(&format!("name_is_alias_of[1]: Ada the second ({two})")),
            "{out}"
        );
    }
    let made = ada.json(&["datum", "add", "Ada the second"]);
    assert_eq!(made["name_is_alias_of"], json!([two]));
    let todo = ada.add(&["Todo"]);
    let out = ada.done(&["set", "add", &todo, "--name", "Ada the second"]);
    assert!(out.contains("name_is_alias_of[1]"), "{out}");
    let out = ada.done(&["datum", "add", "Nobody else"]);
    assert!(!out.contains("name_is_alias_of"), "{out}");
}

/// R1000: one alias leads to its datum, and each alias of that datum says who gave it and when.
#[test]
fn an_alias_is_shown_with_every_alias_of_its_datum() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let empty = ada.run(&["alias", "show", "Ann"]);
    ada.follow_all(&empty);
    let empty = empty.done();
    assert!(
        empty.contains("aliases: 0 aliases") && empty.contains("alias add"),
        "{empty}"
    );
    // The offered command gave `other-alias`.
    ada.done(&["alias", "add", &ann, "annie"]);
    ada.done(&["alias", "add", &ann, "gone"]);
    ada.done(&["alias", "remove", "gone"]);

    for typed in ["annie", "Ann", ann.as_str()] {
        let out = ada.run(&["alias", "show", typed]);
        ada.follow_all(&out);
        let out = out.done();
        assert!(
            out.starts_with(&format!(
                "datum: {ann}\nname: Ann\ncount: 2\naliases[2]{{alias,by,recorded_at}}:"
            )),
            "{out}"
        );
        assert!(out.contains("annie,Ada (") && !out.contains("gone"), "{out}");
    }
    let json = ada.json(&["alias", "show", "annie"]);
    assert_eq!(json["datum"], *ann);
    assert!(json["aliases"][0]["recorded_at"].is_string() && json["aliases"][0]["by"].is_string());
    assert!(ada.done(&["datum", "show", "Ann"]).contains("alias show"));

    ada.refused(&["alias", "show", "nothing"], "not-named");
    let other = ada.add(&["Ann"]);
    let refused = ada.refused(&["alias", "show", "Ann"], "several-named");
    assert_eq!(refused["found"], json!([ann, other]));
}

/// R882: an alias of one that the view does not include records nothing, and neither does it count.
#[test]
fn an_alias_of_one_that_is_not_included_names_no_person() {
    let ada = Ada::new();
    let cyd = ada.add(&["Cyd"]);
    ada.done(&["alias", "add", &cyd, "Cy"]);
    let thread = ada.add(&["Todo"]);
    for typed in [
        &["datum", "add", "x", "--by", "Cy"][..],
        &["inbox", "--by", "Cy"],
        &["datum", "show", &thread, "--only", "Cy"],
        &["thread", "post", &thread, "hi", "--awaits", "Cy"],
    ] {
        let refused = ada.refused(typed, "not-included");
        assert_eq!(refused["found"], json!([cyd]), "{typed:?}");
    }
    // An identity is taken as it is typed, as before.
    ada.done(&["thread", "post", &thread, "hi", "--awaits", &cyd]);
    ada.done(&["inbox", "--by", &cyd]);
    ada.done(&["datum", "add", "x", "--by", &cyd]);
    ada.follow_all(&ada.run(&["inbox", "--by", "Cy"]));
    ada.done(&["inbox", "--by", "Cy"]);
}

/// R880, R888, R986: a plain alias names a field only when it leads to one.
#[test]
fn an_alias_of_a_datum_that_is_no_field_names_no_field() {
    let ada = Ada::new();
    let [bob, thing] = ["Bob", "Thing"].map(|name| ada.add(&[name]));
    ada.done(&["alias", "add", &bob, "job"]);
    let added = ada.json(&["fact", "add", &thing, "job=doctor"]);
    assert_ne!(added["keys"]["field"], *bob);
    assert!(added["keys"]["field"].is_string(), "{added}");
    let field = added["keys"]["field"].as_str().unwrap();
    let shown = ada.json(&["fact", "show", &thing, "job"]);
    assert_eq!(shown["state"][0]["field"], field);

    // An alias that somebody gave to a field goes on working.
    ada.done(&["alias", "add", field, "work"]);
    assert_eq!(ada.json(&["fact", "show", &thing, "work"])["state"][0]["field"], field);
    ada.done(&["alias", "add", field, "field:work2"]);
    ada.refused(&["fact", "show", &thing, "Bob"], "not-named");
    ada.done(&["alias", "add", &bob, "robert"]);
    let refused = ada.refused(&["fact", "show", &thing, "robert"], "not-named");
    assert!(refused["message"].as_str().unwrap().contains("no field"), "{refused}");

    for typed in [
        &["alias", "add", &bob, "field:age"][..],
        &["alias", "change", "robert", "field:age"],
        &["datum", "add", "x", "--alias", "field:age"],
        &["set", "add", &thing, "--alias", "field:age"],
    ] {
        ada.refused(typed, "not-an-alias");
    }
}

/// R886, R986: `--alias` refuses what `alias add` refuses.
#[test]
fn the_alias_of_a_new_datum_is_refused_as_any_alias_is() {
    let ada = Ada::new();
    let set = ada.add(&["Todo"]);
    for alias in ["", " ", "x/4", "member", "field:x"] {
        ada.refused(&["datum", "add", "x", "--alias", alias], "not-an-alias");
        ada.refused(&["set", "add", &set, "--alias", alias], "not-an-alias");
    }
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    let refused = ada.refused(&["datum", "add", "thing", "--alias", "ann"], "already-there");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains(&format!("leads to Ann ({ann}) already")),
        "{refused}"
    );
    let help = refused["help"].to_string();
    assert!(
        help.contains("alias remove ann") && help.contains("datum show"),
        "{help}"
    );
}

/// R993, R994: what a text still leads to after it was taken from a datum is said.
#[test]
fn an_alias_that_is_taken_away_says_where_the_text_still_leads() {
    let ada = Ada::new();
    let [ann, bo] = ["Ann", "Bo"].map(|name| ada.add(&[name]));
    ada.done(&["alias", "add", &bo, "Ann"]);
    let out = ada.done(&["alias", "remove", "Ann"]);
    assert!(out.contains(&format!("still_leads_to[1]: Ann ({ann})")), "{out}");
    ada.done(&["alias", "add", &bo, "Ann"]);
    let changed = ada.json(&["alias", "change", "Ann", "bee"]);
    assert_eq!(changed["still_leads_to"], json!([ann]));
    let out = ada.done(&["alias", "remove", "bee"]);
    assert!(!out.contains("still_leads_to"), "{out}");
}

/// R583: the next step names a datum as it was typed only while that still leads to it.
#[test]
fn a_command_that_takes_a_name_away_offers_what_still_leads_there() {
    let ada = Ada::new();
    let offers = |out: &str, what: &str| assert!(out.contains(what), "{what}: {out}");
    let ann = ada.add(&["Ann"]);
    let edited = ada.run(&["fact", "change", "Ann", "name=Bo"]);
    ada.follow_all(&edited);
    offers(&edited.done(), &format!("fact show {ann} name --history"));
    let withdrawn = ada.run(&["fact", "remove", "Bo", "name"]);
    ada.follow_all(&withdrawn);
    offers(&withdrawn.done(), &format!("fact show {ann} name --history"));

    let todo = ada.add(&["Todo"]);
    let other = ada.add(&["Later"]);
    // A member with the name of the set makes that name lead to two.
    let added = ada.run(&["set", "add", "Todo", "--name", "Todo"]);
    ada.follow_all(&added);
    offers(&added.done(), &format!("set show {todo}"));
    let added = ada.run(&["set", "add", "Later", "--name", "more"]);
    ada.follow_all(&added);
    offers(&added.done(), "set show Later");
    assert!(!other.is_empty());
}

/// R880, R991, R1000: two that were merged are one, the one that they were merged into.
#[test]
fn a_name_and_the_aliases_of_merged_datums_are_those_of_one() {
    let ada = Ada::new();
    let [into, gone] = [(); 2].map(|()| ada.add(&["Beth"]));
    ada.done(&["alias", "add", &gone, "bee"]);
    ada.done(&["alias", "add", &into, "beth1"]);
    ada.refused(&["datum", "show", "Beth"], "several-named");
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": gone, "of": into } }] });
    ada.done(&["do", &captured(&merge.to_string())]);
    assert_eq!(ada.json(&["datum", "show", "Beth"])["datum"], *into);
    let shown = ada.json(&["alias", "show", "Beth"]);
    assert_eq!(shown["datum"], *into);
    let aliases: Vec<&Value> = shown["aliases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["alias"])
        .collect();
    assert_eq!(aliases, ["bee", "beth1"]);
    assert!(ada.done(&["datum", "show", "Beth"]).contains("\naliases: bee, beth1\n"));

    // Both of them included are one person.
    ada.done(&["view", "change", "chat", "--include", &gone, "--include", &into]);
    ada.done(&["datum", "add", "x", "--by", "Beth"]);
    ada.done(&["inbox", "--by", "Beth"]);
}

/// R997: the list leaves out the aliases that DNA made for fields, says how many, and goes on in parts.
#[test]
fn the_list_of_aliases_counts_all_and_leaves_out_those_of_fields() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    assert!(!ada.done(&["alias", "list"]).contains("not_shown"));
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    let out = ada.done(&["alias", "list"]);
    assert!(
        out.contains("count: 0\nnot_shown: 1 alias that DNA made for a field\naliases: 0 aliases"),
        "{out}"
    );
    ada.done(&["fact", "add", &ann, "age=30"]);
    assert!(ada
        .done(&["alias", "list"])
        .contains("not_shown: 2 aliases that DNA made for fields"));
    assert_eq!(ada.json(&["alias", "show", "field:job"])["count"], 1);

    for at in 0..35 {
        ada.add(&["--alias", &format!("many{at:02}")]);
    }
    let first = ada.run(&["alias", "list"]);
    let next = first.help().into_iter().find(|one| one.contains("--part")).unwrap();
    let first = first.done();
    assert!(
        first.starts_with("count: 35\n") && first.contains("aliases[30]"),
        "{first}"
    );
    let rest = ada.follow(&next).done();
    assert!(rest.starts_with("count: 35\n") && rest.contains("aliases[5]"), "{rest}");
    assert!(
        rest.contains("many30") && !rest.contains("many29") && !rest.contains("more: true"),
        "{rest}"
    );
    assert_eq!(ada.json(&["alias", "list"])["aliases"].as_array().unwrap().len(), 35);
    let last = ada.json(&["alias", "list", "--part", "last", "--most", "2"]);
    assert_eq!(last["aliases"][0]["alias"], "many33", "{last}");
    let before = ada.json(&["alias", "list", "--part", last["next"].as_str().unwrap(), "--most", "2"]);
    assert_eq!(before["aliases"][0]["alias"], "many31", "{before}");
}

/// R997: `alias` alone offers to show one of them.
#[test]
fn the_group_alone_offers_to_show_an_alias() {
    let ada = Ada::new();
    ada.add(&["--alias", "moo"]);
    let out = ada.run(&["alias"]);
    ada.follow_all(&out);
    let out = out.done();
    assert!(out.contains("alias show moo") && !out.contains("thread"), "{out}");
}

/// R989: what a view already had in the store is told apart from what is made for it.
#[test]
fn a_view_change_tells_which_were_there_and_which_are_new() {
    let ada = Ada::new();
    let paris = ada.add(&["Paris"]);
    let out = ada.done(&["view", "change", "chat", "--include", "Paris", "--include", "Di"]);
    assert!(out.contains(&format!("existing[1]: Paris ({paris})")), "{out}");
    assert!(out.contains("new[1]: Di ("), "{out}");
    let added = ada.json(&["view", "change", "chat", "--include", "Ed"]);
    assert!(added["existing"].is_null(), "{added}");
}

/// R990: a name that `handle` had is refused, with the new one.
#[test]
fn what_handle_was_called_is_told() {
    let ada = Ada::new();
    let refused = ada.run(&["do", r#"{"do":"handle","handle":"a"}"#]);
    assert!(refused.out.contains("`handle` is now `alias`"), "{}", refused.out);
    let refused = ada.run(&["datum", "add", "--handle", "x"]);
    assert!(refused.out.contains("--alias"), "{}", refused.out);
}

/// R252, R1001: the requests `alias` and `aliases`, of a text, of a datum, and in parts.
#[test]
fn the_requests_of_aliases_answer_for_a_text_and_for_a_datum() {
    let ada = Ada::new();
    let [one, two] = ["One", "Two"].map(|name| ada.add(&[name]));
    ada.done(&["alias", "add", &one, "b"]);
    ada.done(&["alias", "add", &one, "a"]);
    ada.done(&["alias", "add", &two, "c"]);
    let ask = |request: Value| ada.json(&["do", &request.to_string()]);
    let asked = json!({ "view": "chat" });
    assert_eq!(
        ask(json!({ "do": "alias", "alias": "a", "asked": asked }))["datums"],
        json!([one])
    );
    let of = ask(json!({ "do": "aliases", "of": one, "asked": asked }));
    assert_eq!(
        (&of["count"], &of["aliases"][0]["alias"]),
        (&json!(2), &json!("a")),
        "{of}"
    );
    assert!(of["aliases"][1]["connection"].is_string(), "{of}");
    let part = ask(json!({ "do": "aliases", "part": { "most": 2 }, "asked": asked }));
    assert_eq!(
        (&part["count"], part["aliases"].as_array().unwrap().len()),
        (&json!(3), 2),
        "{part}"
    );
    let rest = ask(json!({ "do": "aliases", "part": { "from": part["next"], "most": 2 }, "asked": asked }));
    assert_eq!(rest["aliases"][0]["of"], *two, "{rest}");
    assert!(rest["next"].is_null(), "{rest}");

    let eve = ada.add(&["Eve"]);
    let datums = json!([{ "key": "a", "content": "unseen" }, { "connects": { "alias": "#a", "of": one } }]);
    ada.done(&["do", &captured(&json!({ "by": eve, "datums": datums }).to_string())]);
    let unseen = ask(json!({ "do": "aliases", "alias": "unseen", "asked": asked }));
    assert_eq!(unseen["count"], 0, "what one that is not counted says: {unseen}");
}

/// R880, R888: a field with facts in a scope only is a field, and a new field that an alias of another datum names is said.
#[test]
fn a_field_of_a_scope_is_a_field_and_a_new_one_beside_an_alias_is_said() {
    let ada = Ada::new();
    let [cat, story, bob] = ["Cat", "Story", "Bob"].map(|name| ada.add(&[name]));
    let field = ada.add(&["Humor"]);
    ada.done(&["alias", "add", &field, "humour"]);
    let datums = json!([{ "content": "dry", "connects": { "subject": cat, "field": field, "claimed in": story } }]);
    ada.done(&["do", &captured(&json!({ "by": ada.me, "datums": datums }).to_string())]);
    let shown = ada.json(&["fact", "show", &cat, "humour", "--scope", &story]);
    assert_eq!(shown["state"][0]["facts"][0]["content"], "dry", "{shown}");
    let added = ada.json(&["fact", "add", &cat, "humour=great"]);
    assert!(added["keys"]["field"].is_null() && added["note"].is_null(), "{added}");

    ada.done(&["alias", "add", &bob, "job"]);
    let out = ada.done(&["fact", "add", &cat, "job=doctor"]);
    assert!(
        out.contains("a new field was made") && out.contains(&format!("Bob ({bob})")),
        "{out}"
    );
}

/// R882, R993: an alias that is the name of one that the view includes does not shut that one out.
#[test]
fn one_whose_name_an_alias_takes_is_told_who_they_are_and_how_to_get_it_back() {
    let ada = Ada::new();
    let bob = ada.add(&["Bob"]);
    let out = ada.done(&["alias", "add", &bob, "Ada"]);
    assert!(
        out.contains(&format!("is refused as long as the view does not include Bob ({bob})")),
        "{out}"
    );
    let refused = ada.refused(&["datum", "add", "x", "--by", "Ada"], "not-included");
    let message = refused["message"].as_str().unwrap();
    assert!(
        message.contains(&format!("includes Ada ({}), whose name", ada.me)),
        "{message}"
    );
    let help = refused["help"].as_array().unwrap();
    assert!(
        help[0]
            .as_str()
            .unwrap()
            .contains(&format!("alias remove Ada --by {}", ada.me)),
        "{help:?}"
    );
    ada.follow(help[0].as_str().unwrap()).done();
    ada.done(&["datum", "add", "x", "--by", "Ada"]);

    let cy = ada.add(&["Cy"]);
    ada.done(&["view", "change", "chat", "--include", &cy]);
    let out = ada.done(&["alias", "add", &cy, "Ada"]);
    assert!(out.contains(&format!("`--by Ada` now means Cy ({cy})")), "{out}");
}

/// R583: an offered command with a text that begins with a hyphen is understood.
#[test]
fn an_offered_command_is_understood_with_a_text_that_begins_with_a_hyphen() {
    let ada = Ada::new();
    let milk = ada.add(&["Milk"]);
    let tea = ada.add(&["Tea"]);
    ada.follow_all(&ada.run(&["alias", "add", &milk, "--", "-d"]));
    ada.follow_all(&ada.run(&["alias"]));
    let taken = ada.run(&["alias", "add", &tea, "--", "-d"]);
    ada.follow_all(&taken);
    // The offered command took the alias from the first.
    let gone = ada.run(&["datum", "show", "--", "-d"]);
    assert!(gone.out.contains("cause: not-named"), "{}", gone.out);
}

/// R583: a name that is also an option stays a name in each command that is offered.
#[test]
fn an_offered_command_is_understood_with_a_name_that_is_an_option() {
    for name in ["--by", "--view", "--of", "--full"] {
        let ada = Ada::new();
        let [_, milk, tea] = ["Bo", "Milk", "Tea"].map(|one| ada.add(&[one]));
        let in_view = format!("--view={name}");
        ada.done(&["alias", "add", &milk, "--", name]);
        ada.done(&["view", "add", "--include", "Ada", "--", name]);
        // Somebody whom the view does not include.
        let told = ada.run(&["datum", "add", "x", &in_view, "--by", "Bo"]);
        assert!(told.out.contains("not-included"), "{}", told.out);
        ada.understands(&told);
        // What was offered included Bo there.
        ada.done(&["datum", "add", "x", &in_view, "--by", "Bo"]);
        // The alias, where it is taken, leads to several, or is not there.
        let typed: [&[&str]; 12] = [
            &["alias", "add", &tea, "--", name],
            &["alias"],
            &["alias", "show", "--", name],
            &["alias", "change", "--", name, "Milk"],
            &["fact", "remove", "--", name, "text"],
            &["fact", "history", "--", name, "text"],
            &["fact", "add", "--", name, "text=white"],
            &["view"],
            &["view", "list"],
            &["set", "show", "--", name],
            &["thread", "read", "--", name],
            &[
                "do",
                &json!({ "do": "alias", "alias": name, "asked": { "view": "chat" } }).to_string(),
            ],
        ];
        for one in typed {
            // An offered command can have taken it away.
            ada.run(&["alias", "add", &milk, "--", name]);
            ada.understands(&ada.run(one));
        }
    }
}

/// R583: each command that names a list, a thread or a field by an option leads on.
#[test]
fn a_list_and_a_field_are_named_by_an_option_in_an_offered_command() {
    for name in ["--by", "--view", "--of", "--full"] {
        let ada = Ada::new();
        let milk = ada.add(&["Milk"]);
        let list = ada.add(&["Shop"]);
        ada.done(&["alias", "add", &list, "--", name]);
        let typed: [&[&str]; 7] = [
            &["set", "add", "--", name, &milk],
            &["set", "add", "--", name, &milk],
            &["set", "show", "--", name],
            &["thread", "post", "--", name, "hello"],
            &["thread", "read", "--", name],
            &["set", "move", &milk, &format!("--from={list}"), &format!("--to={name}")],
            &["fact", "remove", "--", &milk, name],
        ];
        for one in typed {
            ada.understands(&ada.run(one));
        }
    }
}

impl Ada {
    /// Follows each offered step of an answer, of which one can undo what another one needs.
    fn understands(&self, told: &Told) {
        // The help is all that is offered for a command that a test wrote wrongly.
        assert!(!told.out.contains(" --help"), "{}", told.out);
        for one in told.help() {
            let next = self.place.follow(&one, &self.me);
            assert_ne!(
                next.status, 2,
                "R583: {one}: {}{}\noffered by {}",
                next.out, next.err, told.out
            );
        }
    }
}

/// F322, R583: nothing is offered for a field with an empty name, because it would be refused.
#[test]
fn a_field_with_an_empty_name_is_offered_nowhere() {
    let ada = Ada::new();
    ada.add(&["Milk", "colour=white"]);
    for typed in [
        &["fact", "change", "Milk", " =5"][..],
        &["fact", "change", "Milk", "colour=red", " = 5"],
        &["fact", "correct", "Milk", "\t=5", "a=1"],
        &["fact", "change", "Milk", " ", "5"],
        &["fact", "add", "Milk", " ", "5"],
        &["fact", "add", "Milk", " =5", "b"],
        &["fact", "add", " =5"],
        &["fact", "remove", "Milk", " =5"],
        &["fact", "history", "Milk", " "],
        &["datum", "add", "Tea", " =5", "c"],
        &["datum", "add", "--name", "Tea", " =5"],
    ] {
        let told = ada.run(typed);
        assert_ne!(told.status, 0, "{typed:?}");
        for one in told.help() {
            let next = ada.place.follow(&one, &ada.me);
            assert_eq!(next.status, 0, "{typed:?}: {one}: {}{}", next.out, next.err);
        }
        // What is not understood leads to the help at least.
        assert!(told.status != 2 || !told.help().is_empty(), "{typed:?}: {}", told.out);
    }
}

/// R991: datums merged in a circle are one.
#[test]
fn datums_merged_in_a_circle_are_one_by_name() {
    let ada = Ada::new();
    let [x, y, z] = [(); 3].map(|()| ada.add(&["Beth"]));
    for (duplicate, of) in [(&x, &y), (&y, &z), (&z, &y)] {
        let datums = json!([{ "connects": { "duplicate": duplicate, "of": of } }]);
        ada.done(&["do", &captured(&json!({ "by": ada.me, "datums": datums }).to_string())]);
    }
    let named = ada.json(&[
        "do",
        &json!({ "do": "named", "name": "Beth", "asked": { "view": "chat" } }).to_string(),
    ]);
    assert_eq!(named["datums"], json!([y]), "{named}");
    assert_eq!(ada.json(&["datum", "show", "Beth"])["datum"], *y);
}
