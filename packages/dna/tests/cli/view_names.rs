//! The name of a view names it wherever a datum is named (reach#R1240 to R1245).

use super::names::Ada;
use serde_json::json;

fn view(ada: &Ada, name: &str) -> String {
    ada.json(&["view", "show", name])["view"].as_str().unwrap().to_owned()
}

fn second(ada: &Ada, name: &str) -> String {
    let added = ada.json(&["view", "add", name, "--by", "Ada", "--include", "Ada"]);
    added["view"].as_str().unwrap().to_owned()
}

/// What the facts of a datum hold, as `fact show` tells them.
fn held(ada: &Ada, datum: &str) -> String {
    ada.done(&["fact", "show", datum, "current_date"])
}

/// The identities that a refusal of a text that leads to several lists.
fn several(ada: &Ada, typed: &[&str]) -> Vec<String> {
    let told = ada.run(&[&["--format", "json"], typed].concat());
    assert_eq!(told.status, 1, "{typed:?} {} {}", told.out, told.err);
    let refused: serde_json::Value = serde_json::from_str(&told.err).unwrap();
    assert_eq!(refused["cause"], "several-named", "{typed:?} {refused}");
    let found = refused["found"].as_array().unwrap().iter();
    found.map(|id| id.as_str().unwrap().to_owned()).collect()
}

fn cause(ada: &Ada, typed: &[&str]) -> String {
    let told = ada.run(&[&["--format", "json"], typed].concat());
    assert_eq!(told.status, 1, "{typed:?} {} {}", told.out, told.err);
    let refused: serde_json::Value = serde_json::from_str(&told.err).unwrap();
    refused["cause"].as_str().unwrap().to_owned()
}

#[test]
fn a_command_that_takes_a_datum_takes_the_name_of_a_view() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    ada.done(&["fact", "add", "chat", "current_date=0893-06-01"]);
    assert!(held(&ada, "chat").contains("0893-06-01"));
    assert!(held(&ada, &chat).contains("0893-06-01"));
    ada.done(&["fact", "change", "chat", "current_date=0894-01-01"]);
    assert!(held(&ada, "chat").contains("0894-01-01"));
    assert_eq!(ada.json(&["datum", "show", "chat"])["datum"], chat.as_str());
    // A value that links, and a search for the link.
    let ben = ada.add(&["Ben", "home=@chat"]);
    let found = ada.done(&["datum", "search", "home=@chat"]);
    assert!(found.contains(&ben), "{found}");
    // A word that is kept, and would link with an `@`.
    let told = ada.done(&["fact", "add", &ben, "place=chat"]);
    assert!(told.contains("could_link") && told.contains(&chat), "{told}");
    ada.done(&["alias", "add", "chat", "the-chat"]);
    assert_eq!(ada.json(&["datum", "show", "the-chat"])["datum"], chat.as_str());
}

#[test]
fn the_name_of_a_view_is_read_without_letter_case_when_nothing_is_exact() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    assert_eq!(ada.json(&["datum", "show", "Chat"])["datum"], chat.as_str());
}

#[test]
fn the_name_of_a_view_is_read_with_several_views_and_with_all() {
    let ada = Ada::new();
    let other = second(&ada, "mission");
    assert_eq!(ada.json(&["datum", "show", "mission"])["datum"], other.as_str());
    assert_eq!(
        ada.json(&["datum", "show", "mission", "--all"])["datum"],
        other.as_str()
    );
}

#[test]
fn a_thing_and_a_view_of_one_name_are_both_listed() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let added = ada.json(&["datum", "add", "chat"]);
    let thing = added["datum"].as_str().unwrap().to_owned();
    assert_eq!(added["name_is_also_of"], json!([chat]));
    for typed in [
        &["datum", "show", "chat"][..],
        &["fact", "show", "chat"],
        &["fact", "add", "chat", "current_date=0893-06-01"],
        &["datum", "remove", "chat"],
        &["datum", "erase", "chat", "--yes"],
    ] {
        let mut found = several(&ada, typed);
        found.sort();
        let mut both = vec![chat.clone(), thing.clone()];
        both.sort();
        assert_eq!(found, both, "{typed:?}");
    }
    assert_eq!(ada.json(&["datum", "show", &thing])["datum"], thing.as_str());
    // The view commands read views only.
    assert_eq!(view(&ada, "chat"), chat);
}

#[test]
fn a_text_that_named_a_thing_never_comes_to_mean_the_view() {
    // By its name in another letter case.
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let thing = ada.add(&["Chat"]);
    assert_eq!(several(&ada, &["datum", "show", "chat"]).len(), 2);
    // Its own name, exactly, still leads to the thing.
    assert_eq!(ada.json(&["datum", "show", "Chat"])["datum"], thing.as_str());
    assert_eq!(ada.json(&["datum", "show", &chat])["datum"], chat.as_str());

    // By an alias in another letter case.
    let ada = Ada::new();
    ada.add(&["Ben", "--alias", "CHAT"]);
    assert_eq!(several(&ada, &["datum", "show", "chat"]).len(), 2);
}

#[test]
fn an_alias_is_read_before_the_name_of_a_view() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let thing = ada.add(&["Ben"]);
    let told = ada.json(&["alias", "add", &thing, "chat"]);
    assert_eq!(told["also_name_of"], json!([chat]));
    assert_eq!(ada.json(&["datum", "show", "chat"])["datum"], thing.as_str());
    // Once the alias is gone, the text is the name of the view again, and the answer says so.
    let told = ada.done(&["alias", "remove", "chat"]);
    assert!(told.contains(&chat), "{told}");
    assert_eq!(ada.json(&["datum", "show", "chat"])["datum"], chat.as_str());
}

#[test]
fn an_alias_that_is_given_or_taken_says_the_view_of_that_name() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let added = ada.json(&["datum", "add", "Ben", "--alias", "chat"]);
    assert_eq!(added["also_name_of"], json!([chat]));
    let told = ada.done(&["alias", "change", "chat", "ben"]);
    assert!(told.contains(&chat), "{told}");
}

#[test]
fn a_removed_view_is_not_found_by_its_name() {
    let ada = Ada::new();
    let other = second(&ada, "mission");
    ada.done(&["view", "remove", "mission", "--by", "Ada"]);
    for typed in [
        &["datum", "show", "mission"][..],
        &["fact", "show", "mission"],
        &["fact", "add", "mission", "current_date=0893-06-01"],
    ] {
        assert_eq!(cause(&ada, typed), "removed-view", "{typed:?}");
    }
    // What takes something away takes a removed view by its name (R1285).
    assert!(ada.done(&["datum", "erase", "mission"]).contains(&other));
    assert_eq!(cause(&ada, &["datum", "remove", "mission"]), "already-removed");
    assert_eq!(ada.json(&["datum", "show", &other])["datum"], other.as_str());
    ada.done(&["fact", "add", &other, "current_date=0893-06-01"]);
    // A thing of that name is the one that the name leads to.
    let thing = ada.add(&["mission"]);
    assert_eq!(ada.json(&["datum", "show", "mission"])["datum"], thing.as_str());
}

#[test]
fn datum_show_of_a_view_leads_to_view_show() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    for typed in ["chat", &chat] {
        let told = ada.run(&["datum", "show", typed]);
        let help = told.help();
        let offered = help.iter().find(|one| one.contains("view show"));
        assert!(offered.is_some_and(|one| one.ends_with("view show chat")), "{help:?}");
    }
    let other = second(&ada, "mission");
    ada.done(&["view", "remove", "mission", "--by", "Ada"]);
    let help = ada.run(&["datum", "show", &other]).help();
    assert!(
        help.iter().any(|one| one.ends_with(&format!("view show {other}"))),
        "{help:?}"
    );
    let ben = ada.add(&["Ben"]);
    let help = ada.run(&["datum", "show", &ben]).help();
    assert!(!help.iter().any(|one| one.contains("view show")), "{help:?}");
}

#[test]
fn the_view_that_always_stays_is_neither_removed_nor_erased() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    assert_eq!(cause(&ada, &["datum", "remove", "Chat"]), "not-named", "R1285");
    assert_eq!(cause(&ada, &["datum", "erase", "Chat"]), "not-named", "R1285");
    for typed in ["chat", &chat] {
        assert_eq!(cause(&ada, &["datum", "remove", typed]), "view-stays");
        assert_eq!(cause(&ada, &["datum", "erase", typed]), "view-stays");
        assert_eq!(cause(&ada, &["datum", "erase", typed, "--yes"]), "view-stays");
    }
    assert_eq!(cause(&ada, &["view", "remove", "chat", "--by", "Ada"]), "view-stays");
    assert_eq!(view(&ada, "chat"), chat);
}

#[test]
fn a_new_name_says_which_view_differs_from_it_only_by_case() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let added = ada.json(&["datum", "add", "Chat"]);
    assert_eq!(added["name_differs_by_case_from"], json!([chat]));
}

#[test]
fn a_view_is_listed_with_several_things_of_its_name() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    ada.add(&["chat"]);
    ada.add(&["chat"]);
    let found = several(&ada, &["datum", "show", "chat"]);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(found.contains(&chat), "{found:?}");
}

#[test]
fn the_name_of_a_removed_view_does_not_lead_to_one_that_differs_by_case() {
    let ada = Ada::new();
    second(&ada, "mission");
    let other = second(&ada, "Mission");
    ada.done(&["view", "remove", "mission", "--by", "Ada"]);
    assert_eq!(cause(&ada, &["datum", "show", "mission"]), "removed-view");
    assert_eq!(
        cause(&ada, &["fact", "add", "mission", "current_date=0893-06-01"]),
        "removed-view"
    );
    assert_eq!(ada.json(&["datum", "show", "Mission"])["datum"], other.as_str());
}

#[test]
fn list_add_says_which_view_differs_from_a_new_name_only_by_case() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let added = ada.json(&["list", "add", "Chat"]);
    assert_eq!(added["name_differs_by_case_from"], json!([chat]));
}

/// Q149: a name is looked up when it is used. Once it leads to no thing, it leads to the view of that name, as it would
/// lead to another thing of that name.
#[test]
fn a_name_that_no_longer_leads_to_a_thing_leads_to_the_view_of_that_name() {
    let wrote_on_the_view = |ada: &Ada, chat: &str| {
        ada.done(&["fact", "add", "chat", "current_date=0893-06-01"]);
        assert!(held(ada, chat).contains("0893-06-01"));
    };
    // The thing is removed.
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let thing = ada.add(&["chat"]);
    assert_eq!(
        several(&ada, &["fact", "add", "chat", "current_date=0893-06-01"]).len(),
        2
    );
    ada.done(&["datum", "remove", &thing]);
    wrote_on_the_view(&ada, &chat);

    // The thing is renamed.
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let thing = ada.add(&["chat"]);
    ada.done(&["fact", "change", &thing, "dna:name=Ben"]);
    wrote_on_the_view(&ada, &chat);

    // Its alias is taken off.
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    ada.add(&["Ben", "--alias", "chat"]);
    ada.done(&["alias", "remove", "chat"]);
    wrote_on_the_view(&ada, &chat);

    // The command is typed with a view that does not see the alias.
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let thing = ada.add(&["Ben", "--alias", "chat"]);
    ada.done(&["view", "add", "other", "--by", "Ada"]);
    assert_eq!(ada.json(&["datum", "show", "chat"])["datum"], thing.as_str());
    // The alias is found in the whole store, and is read before the name of a view.
    assert_eq!(
        ada.json(&["datum", "show", "chat", "--view", "other"])["datum"],
        thing.as_str()
    );
    ada.done(&["alias", "remove", "chat"]);
    assert_eq!(
        ada.json(&["datum", "show", "chat", "--view", "other"])["datum"],
        chat.as_str()
    );
}

/// A view `mission` that was removed, beside one that differs by case.
fn a_removed_view_beside_one_that_differs_by_case() -> Ada {
    let ada = Ada::new();
    second(&ada, "mission");
    second(&ada, "Mission");
    ada.done(&["view", "remove", "mission", "--by", "Ada"]);
    ada
}

/// What only adds a hint to an answer never makes the command fail, and a write is never told as failed.
#[test]
fn a_word_that_is_the_name_of_a_removed_view_is_only_kept() {
    let ada = a_removed_view_beside_one_that_differs_by_case();
    let ben = ada.add(&["Ben"]);
    let told = ada.done(&["fact", "add", &ben, "place=mission"]);
    assert!(!told.contains("could_link"), "{told}");
    ada.done(&["datum", "add", "Cy", "place=mission"]);
    ada.done(&["fact", "change", &ben, "place=mission"]);
    ada.done(&["datum", "search", "place=nowhere"]);
    ada.done(&["datum", "search", "place=mission"]);
    // Only a thing takes a name, and this one belongs to the removed view.
    ada.refused(&["list", "change", &ben, "--add", "mission"], "removed-view");
}

#[test]
fn a_search_that_finds_nothing_for_the_name_of_a_removed_view_is_not_refused() {
    let ada = a_removed_view_beside_one_that_differs_by_case();
    ada.add(&["Ben", "place=home"]);
    ada.done(&["datum", "search", "place=mission"]);
}

#[test]
fn datum_show_of_what_is_no_view_is_not_refused_for_a_view_of_a_like_name() {
    let ada = Ada::new();
    // The identity of a person can be the name of another view.
    let me = ada.me.clone();
    for name in ["text", &me] {
        second(&ada, name);
        ada.done(&["view", "remove", name, "--by", "Ada"]);
    }
    for typed in ["Ada", &me] {
        let help = ada.run(&["datum", "show", typed]);
        assert_eq!(help.status, 0, "{typed} {} {}", help.out, help.err);
    }
    second(&ada, "Name");
    let help = ada.run(&["datum", "show", "dna:name"]).help();
    assert!(!help.iter().any(|one| one.contains("view show")), "{help:?}");
}

#[test]
fn a_name_in_the_form_of_an_identity_is_no_name_of_the_view_with_that_identity() {
    let ada = Ada::new();
    let chat = view(&ada, "chat");
    let added = ada.json(&["datum", "add", &chat]);
    assert!(added["name_is_also_of"].is_null(), "{added}");
}

#[test]
fn what_is_offered_with_no_view_in_use_names_no_view() {
    let ada = Ada::new();
    second(&ada, "team");
    ada.add(&["team"]);
    ada.add(&["pair"]);
    ada.add(&["pair"]);
    for name in ["team", "pair"] {
        let mut command = ada.command(&["datum", "show", name, "--all"]);
        command.env_remove("DNA_VIEW");
        let told = super::Place::told(command);
        let printed = format!("{}{}", told.out, told.err);
        let offered: Vec<&str> = printed
            .lines()
            .filter(|line| line.trim_start().starts_with("dna "))
            .collect();
        assert!(!offered.is_empty(), "{printed}");
        for line in offered {
            assert!(!line.contains("--view") && !line.contains("alias add"), "{line}");
            let words: Vec<&str> = line.split_whitespace().collect();
            let at = words.iter().position(|word| *word == "datum").unwrap();
            let mut next = ada.command(&words[at..]);
            next.env_remove("DNA_VIEW");
            super::Place::told(next).done();
        }
    }
}

#[test]
fn the_facts_of_the_view_that_always_stays_can_still_be_erased() {
    let ada = Ada::new();
    ada.done(&["fact", "add", "chat", "current_date=0893-06-01"]);
    ada.done(&["datum", "erase", "chat", "--field", "current_date", "--yes"]);
    assert!(!held(&ada, "chat").contains("0893-06-01"));
}

#[test]
fn a_thing_found_only_with_all_counts_beside_the_view() {
    let ada = Ada::new();
    // Named by one whom the view does not include.
    let ben = ada.content("Ben");
    let thing = ada.content(1);
    let datums = json!([{ "connects": { "subject": thing, "field": "dna:name" }, "content": "chat" }]);
    let capture = json!({ "do": "capture", "view": "chat", "by": ben, "datums": datums });
    ada.done(&["request", &capture.to_string()]);
    assert_eq!(several(&ada, &["datum", "show", "chat", "--all"]).len(), 2);
}

#[test]
fn a_removed_view_is_named_only_by_its_exact_name() {
    let ada = Ada::new();
    second(&ada, "Work");
    ada.done(&["view", "remove", "Work", "--by", "Ada"]);
    assert_eq!(cause(&ada, &["datum", "show", "work"]), "not-named");
    let added = ada.json(&["datum", "add", "Work"]);
    assert!(added["name_is_also_of"].is_null(), "{added}");
}

/// What `alias remove` or `alias change` says of where the old text still leads.
fn still_leads(ada: &Ada, typed: &[&str]) -> Vec<String> {
    let told = ada.json(typed);
    let found = told["still_leads_to"].as_array().into_iter().flatten();
    let mut found: Vec<String> = found.map(|id| id.as_str().unwrap().to_owned()).collect();
    found.sort();
    found
}

/// Where `datum show` then finds that the text leads.
fn shown_to_lead(ada: &Ada, text: &str) -> Vec<String> {
    let told = ada.run(&["--format", "json", "datum", "show", text]);
    let answer: serde_json::Value = match told.status {
        0 => serde_json::from_str(&told.out).unwrap(),
        _ => serde_json::from_str(&told.err).unwrap(),
    };
    let found = match answer["cause"].as_str() {
        None => vec![answer["datum"].clone()],
        Some("several-named") => answer["found"].as_array().unwrap().clone(),
        Some(_) => vec![],
    };
    let mut found: Vec<String> = found.iter().map(|id| id.as_str().unwrap().to_owned()).collect();
    found.sort();
    found
}

#[test]
fn a_text_taken_from_a_datum_does_not_lead_past_a_removed_view() {
    for typed in [&["alias", "remove", "m"][..], &["alias", "change", "m", "q"]] {
        let ada = Ada::new();
        second(&ada, "m");
        second(&ada, "M");
        ada.done(&["view", "remove", "m", "--by", "Ada"]);
        ada.add(&["Ben", "--alias", "m"]);
        assert_eq!(still_leads(&ada, typed), Vec::<String>::new(), "{typed:?}");
        assert_eq!(cause(&ada, &["datum", "show", "m"]), "removed-view");
    }
}

#[test]
fn a_text_that_then_leads_to_a_view_and_a_thing_is_told_to_lead_to_both() {
    for typed in [&["alias", "remove", "team"][..], &["alias", "change", "team", "q"]] {
        let ada = Ada::new();
        let team = second(&ada, "team");
        let thing = ada.add(&["Team"]);
        ada.add(&["Ben", "--alias", "team"]);
        let mut both = vec![team, thing];
        both.sort();
        assert_eq!(still_leads(&ada, typed), both, "{typed:?}");
    }
}

#[test]
fn where_a_taken_text_is_said_to_lead_is_where_datum_show_then_goes() {
    // The views of each case, those of them that are removed, and the names of the things.
    type Case<'a> = (&'a [&'a str], &'a [&'a str], &'a [&'a str]);
    let cases: [Case; 9] = [
        (&[], &[], &[]),
        (&[], &[], &["team"]),
        (&[], &[], &["Team"]),
        (&["team"], &[], &[]),
        (&["team"], &[], &["team"]),
        (&["team"], &[], &["Team"]),
        (&["Team"], &[], &["team"]),
        (&["team", "Team"], &["team"], &[]),
        (&["team", "Team"], &["team"], &["Team"]),
    ];
    for (views, removed, things) in cases {
        let ada = Ada::new();
        for name in views {
            second(&ada, name);
        }
        for name in removed {
            ada.done(&["view", "remove", name, "--by", "Ada"]);
        }
        for name in things {
            ada.add(&[name]);
        }
        ada.add(&["Ben", "--alias", "team"]);
        let said = still_leads(&ada, &["alias", "remove", "team"]);
        assert_eq!(said, shown_to_lead(&ada, "team"), "{views:?} {removed:?} {things:?}");
    }
}
