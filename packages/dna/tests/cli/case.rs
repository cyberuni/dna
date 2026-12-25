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
    // Also across parts, of which there are two, as there is a second datum.
    let annika = ada.add(&["--name", "Annika", "--alias", "annika-work"]);
    let out = ada.done(&["datum", "search", "ann", "--most", "1"]);
    let line = |out: &str| {
        out.lines()
            .find(|line| line.contains("--part"))
            .map(|line| line.trim().to_owned())
    };
    let next = line(&out).expect("a second part is offered");
    let rest = ada.follow(&next).done();
    assert!(line(&rest).is_none(), "{rest}");
    for id in [&ann, &annika] {
        assert_eq!(
            out.matches(&format!("{id},")).count() + rest.matches(&format!("{id},")).count(),
            1,
            "{out}{rest}"
        );
    }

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

/// R1005: the alias connections that count say whether a text is only an alias.
#[test]
fn what_does_not_count_leaves_a_search_for_an_alias_as_it_was() {
    let ada = Ada::new();
    let kim = ada.add(&["--name", "Kim", "--alias", "zeta"]);
    let text = ada.json(&["datum", "search", "zeta"])["answers"][0]["datums"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = ada.last();
    let found = |typed: &[&str]| ada.done(&[&["datum", "search", "zeta"], typed].concat());
    // One whom the view does not include connects something to the text of the alias.
    let mallory = ada.add(&["--name", "Mallory"]);
    let fact =
        json!({ "by": mallory, "datums": [{ "content": "x", "connects": { "subject": text, "field": "name" } }] });
    ada.done(&["datum", "capture", &fact.to_string()]);
    let lists_kim = |out: &str| out.starts_with("datums[1]") && out.contains(&format!("{kim},Kim,"));
    assert!(lists_kim(&found(&[])), "{}", found(&[]));
    // One who is included does: the text is then listed too, and Kim stays.
    let fact =
        json!({ "by": ada.me, "datums": [{ "content": "y", "connects": { "subject": text, "field": "name" } }] });
    ada.done(&["datum", "capture", &fact.to_string()]);
    let out = found(&[]);
    assert!(
        out.starts_with("datums[2]") && out.contains(&format!("{kim},Kim,")),
        "{out}"
    );
    let then = ["--recorded-by", before.as_str().unwrap()];
    assert!(lists_kim(&found(&then)), "{}", found(&then));

    // A text that was an alias only, and is none now, is not listed.
    let gone = Ada::new();
    gone.add(&["--name", "Kim", "--alias", "zeta"]);
    gone.done(&["alias", "remove", "zeta"]);
    assert_eq!(gone.done(&["datum", "search", "zeta"]), "datums: 0 datums say zeta\n");
}

/// R1002, R882: somebody who is not included and has exactly the text is not passed over for one who differs by case.
#[test]
fn a_name_of_one_who_is_not_included_is_not_taken_for_one_who_is() {
    let ada = Ada::new();
    let out = ada.json(&["view", "change", "chat", "--include", "bob"]);
    let bob = out["new"][0].as_str().unwrap().to_owned();
    ada.done(&["datum", "add", "one", "--by", "Bob"]);
    let other = ada.add(&["--name", "Bob"]);
    let thread = ada.add(&["--name", "Plans"]);
    for typed in [
        &["datum", "add", "x", "--by", "Bob"][..],
        &["thread", "post", &thread, "hi", "--awaits", "Bob"],
        &["datum", "search", "one", "--only", "Bob"],
        &["inbox", "--by", "Bob"],
    ] {
        let refused = ada.refused(typed, "not-included");
        assert_eq!(refused["found"], json!([other]), "{typed:?}");
        let message = refused["message"].as_str().unwrap();
        assert!(message.contains(&format!("The view includes bob ({bob})")), "{message}");
    }
    ada.done(&["datum", "add", "two", "--by", "bob"]);
    // The same for an alias of one who is not included.
    let cy = ada.add(&["--alias", "Cy"]);
    ada.done(&["view", "change", "chat", "--include", "Dee"]);
    ada.done(&["alias", "add", &other, "dEE"]);
    let refused = ada.refused(&["datum", "add", "x", "--by", "dEE"], "not-included");
    assert!(
        refused["message"].as_str().unwrap().contains("The view includes Dee"),
        "{refused}: {cy}"
    );
}

/// R1004
#[test]
fn set_add_says_when_a_name_differs_only_by_case() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann"]);
    let list = ada.add(&["--name", "Team"]);
    let out = ada.json(&["set", "add", &list, "--name", "ANN"]);
    assert_eq!(out["name_differs_by_case_from"], json!([ann]));
    let out = ada.done(&["set", "add", &list, "--name", "ann"]);
    assert!(out.contains("name_differs_by_case_from[2]"), "{out}");
}

/// R1005, R1007: merged datums are one in a search.
#[test]
fn merged_datums_are_listed_once_as_the_one_they_were_merged_into() {
    let ada = Ada::new();
    let robert = ada.add(&["--name", "Robert", "--alias", "bob-home"]);
    let bobby = ada.add(&["--name", "Bobby", "--alias", "bob-work"]);
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": bobby, "of": robert } }] });
    ada.done(&["datum", "capture", &merge.to_string()]);
    let out = ada.done(&["datum", "search", "bob"]);
    assert!(out.starts_with("datums[1]"), "{out}");
    assert!(
        out.contains(&format!("{robert},")) && !out.contains(&format!("{bobby},")),
        "{out}"
    );
    assert!(out.contains("bob-home bob-work"), "{out}");
    assert!(out.contains(&format!("datum show {robert}")), "{out}");
}

/// R1007: a part lists as many datums as it is asked for.
#[test]
fn a_part_of_a_search_is_filled_with_datums_that_it_lists() {
    let ada = Ada::new();
    let plum = ada.add(&["plum", "--alias", "plum-one", "--name", "plum"]);
    let out = ada.done(&["datum", "search", "plum", "--most", "1"]);
    assert!(out.starts_with("datums[1]") && out.contains(&plum), "{out}");
    assert!(!out.contains("more: true"), "{out}");
    let full = ada.done(&["datum", "search", "plum", "--most", "1", "--full"]);
    assert!(full.contains(&plum), "{full}");
}

/// R1004: the alias that is changed is not the one that stands in the way.
#[test]
fn a_change_of_case_names_the_other_alias_that_is_in_the_way() {
    let ada = Ada::new();
    ada.captured_alias(&["--name", "One"], "vid-A");
    let two = ada.captured_alias(&["--name", "Two"], "vid-a");
    let refused = ada.refused(&["alias", "change", "vid-A", "VID-A"], "already-there");
    let message = refused["message"].as_str().unwrap();
    assert!(message.contains("from the alias \"vid-a\""), "{message}");
    assert_eq!(refused["found"], json!([two]));
}

/// R1005: what a datum has is found once, however many of its aliases match.
#[test]
fn a_datum_with_very_many_aliases_is_searched_soon() {
    let ada = Ada::new();
    let it = ada.add(&["many"]);
    // A few at a time, as an argument of a command has a limit.
    for round in 0..4 {
        let mut datums = vec![];
        for at in round * 500..(round + 1) * 500 {
            datums.push(json!({ "key": format!("a{at}"), "content": format!("tag{at}") }));
            datums.push(json!({ "connects": { "alias": format!("#a{at}"), "of": it } }));
        }
        ada.done(&[
            "datum",
            "capture",
            &json!({ "by": ada.me, "datums": datums }).to_string(),
        ]);
    }
    let begun = std::time::Instant::now();
    let out = ada.done(&["datum", "search", "tag", "--most", "1000"]);
    assert!(out.starts_with("datums[1]"), "{}", &out[..200]);
    assert!(begun.elapsed().as_secs() < 5, "{:?}", begun.elapsed());
}

/// R1007: with `--full`, each item says which datum it is of, and the next command shows that datum.
#[test]
fn a_full_search_names_the_datum_of_each_item() {
    let ada = Ada::new();
    let one = ada.captured_alias(&["--name", "One"], "pair");
    let text = ada.json(&["datum", "search", "pair"])["answers"][0]["datums"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let two = ada.add(&["--name", "Two"]);
    let connects = json!({ "by": ada.me, "datums": [{ "connects": { "alias": text, "of": two } }] });
    ada.done(&["datum", "capture", &connects.to_string()]);
    let out = ada.done(&["datum", "search", "pair", "--full", "--format", "text"]);
    assert!(out.contains(&one) && out.contains(&two), "{out}");
    let shown = [&one, &two].iter().any(|id| out.contains(&format!("datum show {id}")));
    assert!(shown && !out.contains(&format!("datum show {text}")), "{out}");
}

/// R1002: two new names of one command that differ only by case are one person.
#[test]
fn who_sets_up_a_view_names_the_person_as_by_gives_it() {
    let ada = Ada::new();
    let new = ada.json(&["view", "new", "third", "--by", "Zoe", "--include", "zoe"]);
    let names = ada.json(&["datum", "get", new["by"].as_str().unwrap()]);
    assert_eq!(names["datums"][0]["content"], "Zoe", "{new}");
}

/// R1002
#[test]
fn an_edit_and_a_withdrawal_name_the_field_that_differs_only_by_case() {
    let ada = Ada::new();
    ada.add(&["--name", "Ann"]);
    let first = ada.json(&["fact", "add", "Ann", "job", "nurse"]);
    let job = format!("field: job ({})", first["keys"]["field"].as_str().unwrap());
    let out = ada.done(&["fact", "edit", "Ann", "JOB", "doctor", "--meaning", "happened"]);
    assert!(out.contains(&job), "{out}");
    let out = ada.done(&["fact", "withdraw", "Ann", "Job"]);
    assert!(out.contains(&job), "{out}");
}

/// R897: an exact name comes before one by case, also when the view in use does not include its datum.
#[test]
fn a_new_view_is_set_up_by_the_datum_of_the_exact_name() {
    let ada = Ada::new();
    let bob = ada.json(&["view", "change", "chat", "--include", "bob"])["new"][0].clone();
    let other = ada.add(&["--name", "Bob"]);
    let new = ada.json(&["view", "new", "one", "--by", "Bob"]);
    assert_eq!(new["by"], *other, "{new}");
    let new = ada.json(&["view", "new", "two", "--by", "bob"]);
    assert_eq!(new["by"], bob, "{new}");
    // One that matches only by case is taken.
    let new = ada.json(&["view", "new", "three", "--by", "BOB2", "--include", "Ada"]);
    assert_eq!(new["new"].as_array().unwrap().len(), 1, "{new}");
    let cy = ada.add(&["--name", "Cy"]);
    let new = ada.json(&["view", "new", "four", "--by", "cy"]);
    assert_eq!(new["by"], *cy, "{new}");
    // By case, the one that the view includes comes before any other.
    let new = ada.json(&["view", "new", "five", "--by", "BOB"]);
    assert_eq!(new["by"], bob, "{new}");
    ada.add(&["--name", "Bob"]);
    ada.refused(&["view", "new", "six", "--by", "Bob"], "several-named");
}

/// R897: who sets up a view is looked for first among those that the view in use includes.
#[test]
fn who_sets_up_a_view_is_the_included_one_of_the_name() {
    let ada = Ada::new();
    let dee = ada.json(&["view", "change", "chat", "--include", "Dee"])["new"][0].clone();
    let dee = dee.as_str().unwrap();
    let other = ada.add(&["--name", "Dee", "--alias", "other-dee"]);

    // Exactly: the included one of the name, also given to `--include` with the same text.
    let new = ada.json(&["view", "new", "one", "--by", "Dee"]);
    assert_eq!(new["by"], dee, "{new}");
    let new = ada.json(&["view", "new", "two", "--by", "Dee", "--include", "Dee"]);
    assert_eq!(new["by"], dee, "{new}");
    assert!(new["new"].is_null(), "{new}");
    ada.refused(
        &["view", "new", "three", "--by", "Ada", "--include", "Dee"],
        "several-named",
    );
    // The answer shows the name and the identity.
    let shown = ada.done(&["view", "new", "four", "--by", "Dee"]);
    assert!(shown.contains(&format!("by: Dee ({dee})")), "{shown}");
    // An alias of one that is not included is taken.
    let new = ada.json(&["view", "new", "five", "--by", "other-dee"]);
    assert_eq!(new["by"], *other, "{new}");
    // By case: the included one first.
    let new = ada.json(&["view", "new", "six", "--by", "DEE"]);
    assert_eq!(new["by"], dee, "{new}");
    // Then any other, and several of them are refused.
    let eve = ada.add(&["--name", "Eve"]);
    let new = ada.json(&["view", "new", "seven", "--by", "eve"]);
    assert_eq!(new["by"], *eve, "{new}");
    ada.add(&["--name", "Eve"]);
    ada.refused(&["view", "new", "eight", "--by", "Eve"], "several-named");
    ada.refused(&["view", "new", "nine", "--by", "eve"], "several-named");
    // Two included ones of the name are refused.
    ada.json(&["view", "change", "chat", "--include", other.as_str()]);
    ada.refused(&["view", "new", "ten", "--by", "Dee"], "several-named");
    // Else a new one.
    let new = ada.json(&["view", "new", "eleven", "--by", "Fay"]);
    assert_eq!(new["new"].as_array().unwrap().len(), 1, "{new}");
}

/// R897: the answer names one that the view in use does not include, by the name that this view gives now.
#[test]
fn a_new_view_shows_the_name_of_one_who_was_not_included() {
    let ada = Ada::new();
    let cy = ada.add(&["--name", "Cy", "--alias", "cyd"]);
    let id = cy.as_str();
    for text in ["Cy", "cy", "cyd", id] {
        let shown = ada.done(&["view", "new", &format!("by {text}"), "--by", text]);
        assert!(shown.contains(&format!("by: Cy ({id})")), "{text}: {shown}");
        assert!(shown.contains(&format!("includes[1]: Cy ({id})")), "{text}: {shown}");
    }
    ada.json(&["fact", "edit", id, "name", "Hal", "--meaning", "happened"]);
    let shown = ada.done(&["view", "new", "renamed", "--by", "Hal"]);
    assert!(shown.contains(&format!("by: Hal ({id})")), "{shown}");
    let shown = ada.done(&["view", "new", "made", "--by", "Zoe"]);
    assert!(shown.contains("by: Zoe ("), "{shown}");
    assert!(shown.contains("new[1]: Zoe ("), "{shown}");
}

/// R1009: a program asks for the matches that list a datum, in parts, from either end.
#[test]
fn a_question_for_listing_matches_goes_on_in_parts_from_either_end() {
    let ada = Ada::new();
    for at in 0..3 {
        ada.add(&[&format!("fig {at}"), "--alias", &format!("fig-{at}")]);
    }
    let ask = |part: Value, listed_only: bool| {
        let request = json!({
            "do": "words", "words": "fig", "listed_only": listed_only, "part": part, "asked": { "view": "chat" },
        });
        ada.json(&["do", &request.to_string()])["answers"][0].clone()
    };
    // `first` begins with the one recorded last (K25), and `last` with the one recorded first.
    for (from, expected) in [
        ("first", ["fig 2", "fig 1", "fig 0"]),
        ("last", ["fig 0", "fig 1", "fig 2"]),
    ] {
        let mut part = json!({ "from": from, "most": 1 });
        let mut said = vec![];
        loop {
            let answer = ask(part, true);
            let datums = answer["datums"].as_array().unwrap().clone();
            assert!(datums.len() <= 1, "{answer}");
            said.extend(datums.iter().map(|one| one["content"].as_str().unwrap().to_owned()));
            let Some(next) = answer["next"].as_str() else { break };
            part = json!({ "from": next, "most": 1 });
        }
        assert_eq!(said, expected, "{from}");
    }
    // Without it, the texts of the aliases are given too.
    assert_eq!(
        ask(json!({ "most": 100 }), false)["datums"].as_array().unwrap().len(),
        6
    );
    assert_eq!(ask(json!({ "most": 100 }), true)["datums"].as_array().unwrap().len(), 3);
}

/// R1005: a datum that was merged into two is listed as one of them, and no datum is named that nothing lists.
#[test]
fn a_datum_merged_into_two_leaves_none_named_and_not_listed() {
    let ada = Ada::new();
    let [a, b, d] =
        ["plum a", "plum b", "plum d"].map(|name| ada.add(&["--name", name, "--alias", &name.replace(' ', "-")]));
    for of in [&a, &b] {
        let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": d, "of": of } }] });
        ada.done(&["datum", "capture", &merge.to_string()]);
    }
    let answer = ada.json(&["datum", "search", "plum"]);
    let leads: Vec<&Value> = answer["answers"][0]["datums"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|one| one["leads_to"].as_array().into_iter().flatten())
        .collect();
    let mut named: Vec<&str> = leads.iter().map(|lead| lead["datum"].as_str().unwrap()).collect();
    let mut listed: Vec<&str> = leads
        .iter()
        .filter(|lead| lead["listed"] == true)
        .map(|lead| lead["datum"].as_str().unwrap())
        .collect();
    named.sort_unstable();
    named.dedup();
    listed.sort_unstable();
    assert_eq!(named, listed, "{answer}");
}
