//! Sets: what they hold, what is put in them, and what is moved between them.

use super::names::{words, Ada};
use serde_json::{json, Value};

fn members(ada: &Ada, set: &str, more: &[&str]) -> Vec<String> {
    let answer = ada.json(&[&["set", "show", set][..], more].concat());
    let all = answer["sets"][0]["members"].as_array().unwrap().iter();
    all.map(|one| one["id"].as_str().unwrap().to_owned()).collect()
}

fn put(ada: &Ada, set: &str, name: &str) -> String {
    let added = ada.json(&["set", "add", set, "--name", name]);
    added["keys"]["it"].as_str().unwrap().to_owned()
}

#[test]
fn a_set_is_shown_in_order_with_what_is_left_out() {
    let ada = Ada::new();
    let todo = ada.add(&["Todo", "--alias", "list:todo"]);
    let milk = put(&ada, "list:todo", "Milk");
    let eggs = put(&ada, "list:todo", "Eggs");
    let out = ada.done(&["set", "add", "list:todo", "--name", "Tea", "--alias", "shop/tea"]);
    assert!(
        out.starts_with("datum: ") && out.contains("\nmembership: ") && out.contains("point: "),
        "R902: {out}"
    );
    let tea = ada.json(&["alias", "show", "shop/tea"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let other = ada.content("Bread");
    ada.done(&["set", "add", "list:todo", &other]);
    assert_eq!(
        members(&ada, "list:todo", &[]),
        [milk.clone(), eggs.clone(), tea.clone(), other.clone()],
        "R899, R902"
    );
    let before = ada.last();
    let shown = ada.done(&["set", "show", "list:todo"]);
    assert!(
        shown.starts_with("members[4]{id,by,content,\"dna:name\"}:\n"),
        "R899, R578: {shown}"
    );
    assert_eq!(ada.last(), before, "R899");

    ada.done(&["fact", "add", &milk, "done=true"]);
    ada.done(&["fact", "add", &eggs, "done=false"]);
    assert_eq!(
        members(&ada, "list:todo", &["--without-field", "done"]),
        [tea.clone(), other.clone()],
        "R900"
    );
    let help = ada.done(&["set", "show", "--help"]);
    assert!(help.contains("false"), "R900: {help}");
    ada.refused(&["set", "show", "list:todo", "--without-field", "nope"], "not-named");
    let condition = json!({ "role": "subject", "connects": [{ "role": "field", "to": "dna:name" }] }).to_string();
    assert_eq!(
        members(&ada, "list:todo", &["--without", &condition]),
        std::slice::from_ref(&other),
        "R899"
    );
    assert_eq!(
        members(&ada, "list:todo", &["--after", &eggs]),
        [tea.clone(), other.clone()],
        "R899"
    );
    assert_eq!(
        members(&ada, "list:todo", &["--after", "shop/tea"]),
        std::slice::from_ref(&other),
        "R899, R880"
    );
    assert_eq!(
        members(&ada, "list:todo", &["--part", "last", "--most", "1"]),
        std::slice::from_ref(&other),
        "R899"
    );
    let shown = ada.done(&["set", "show", "list:todo", "--field", "done"]);
    assert!(shown.starts_with("members[4]{id,by,content,done}:\n"), "R899: {shown}");

    let read = ada.done(&["thread", "read", "list:todo", "--most", "2"]);
    assert!(read.starts_with("members[2]{id,by,\"dna:name\"}:\n"), "R894: {read}");
    let read = ada.json(&["thread", "read", "list:todo", "--after", &tea]);
    assert_eq!(read["sets"][0]["members"][0]["id"], *other, "R894");
    assert!(
        ada.done(&["thread", "read", &milk])
            .starts_with("members: 0 members of "),
        "R894"
    );

    let refused = ada.refused(&["set", "add", "list:todo", &other], "already-there");
    assert!(
        refused["help"][0].as_str().unwrap().contains("set show list:todo"),
        "R903: {refused}"
    );
    ada.refused(
        &["set", "add", &todo, "--name", "Again", "--alias", "shop/tea"],
        "already-there",
    );
    ada.not_understood(&["set", "add", &todo]);
    ada.not_understood(&["set", "add", &todo, &other, "--name", "x"]);
    ada.not_understood(&["set", "add", &todo, &other, "--alias", "x/y"]);
    ada.done(&["view", "add", "second"]);
    let told = ada.place.run(&["set", "add", &todo, "--name", "x", "--by", &ada.me]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R902: {}",
        told.out
    );
    let told = ada.place.run(&["set", "show", &todo]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R899: {}",
        told.out
    );
    ada.follow_all(&ada.run(&["set", "show", "list:todo"]));
}

#[test]
fn a_datum_moves_from_one_set_to_another() {
    let ada = Ada::new();
    let todo = ada.add(&["--alias", "list:todo"]);
    let done = ada.add(&["--alias", "list:done"]);
    let first = put(&ada, &done, "First");
    let milk = put(&ada, &todo, "Milk");
    let eggs = put(&ada, &todo, "Eggs");
    let out = ada.done(&["set", "move", &milk, "--from", "list:todo", "--to", "list:done"]);
    assert!(
        out.starts_with("datum: ") && out.contains("\nwithdrawn[1]: ") && out.contains("point: "),
        "R904: {out}"
    );
    assert_eq!(members(&ada, &todo, &[]), std::slice::from_ref(&eggs), "R904");
    assert_eq!(members(&ada, &done, &[]), [first.clone(), milk.clone()], "R904");

    let refused = ada.refused(&["set", "move", &milk, "--from", &todo, "--to", &done], "not-a-member");
    assert!(refused["message"].is_string());
    ada.done(&["set", "add", &todo, &milk]);
    ada.refused(&["set", "move", &milk, "--from", &todo, "--to", &done], "already-there");
    ada.refused(&["set", "move", &milk, "--from", &todo, "--to", &todo], "already-there");
    ada.follow_all(&ada.run(&["set", "move", &milk, "--from", &todo, "--to", "list:done"]));

    for round in 0..4 {
        let from = ada.add(&["from"]);
        let to: Vec<_> = (0..4).map(|at| ada.add(&[&format!("to{at}")])).collect();
        let thing = put(&ada, &from, "thing");
        // Half of the moves go to one set, and half each to another.
        let typed: Vec<_> = (0..6)
            .map(|at| {
                let to = &to[if round % 2 == 0 { at % 4 } else { 0 }];
                words(&["set", "move", &thing, "--from", &from, "--to", to])
            })
            .collect();
        assert_eq!(ada.at_once(&typed), 1, "R905");
        assert!(members(&ada, &from, &[]).is_empty(), "R904");
        let held: usize = to.iter().map(|to| members(&ada, to, &[]).len()).sum();
        assert_eq!(held, 1, "R905");
    }
    for _ in 0..3 {
        let set = ada.add(&["set"]);
        let thing = ada.add(&["thing"]);
        let typed = words(&["set", "add", &set, &thing]);
        assert_eq!(ada.at_once(&vec![typed; 6]), 1, "R903");
        assert_eq!(members(&ada, &set, &[]), [thing], "R903");
    }
}

/// The names and depths of an outline, in order.
fn outline(ada: &Ada, set: &str, depth: &str, more: &[&str]) -> Vec<(String, u64)> {
    let answer = ada.json(&[&["set", "show", set, "--depth", depth][..], more].concat());
    answer["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            let name = &one["state"][0]["facts"][0]["content"];
            (
                name.as_str().unwrap_or_default().to_owned(),
                one["depth"].as_u64().unwrap(),
            )
        })
        .collect()
}

fn rows(all: &[(&str, u64)]) -> Vec<(String, u64)> {
    all.iter().map(|(name, depth)| ((*name).to_owned(), *depth)).collect()
}

#[test]
fn an_outline_goes_into_each_set_once_at_its_least_depth() {
    let ada = Ada::new();
    let root = ada.add(&["--alias", "map/root"]);
    let a = put(&ada, &root, "a");
    let b = put(&ada, &root, "b");
    let a1 = put(&ada, &a, "a1");
    let shared = put(&ada, &a1, "shared");
    put(&ada, &shared, "below");
    ada.done(&["set", "add", &b, &shared]);
    // A cycle back to the set asked for.
    ada.done(&["set", "add", &b, &a]);
    ada.done(&["set", "add", &shared, &root]);
    let found = outline(&ada, "map/root", "9", &[]);
    assert_eq!(
        found,
        rows(&[
            ("a", 1),
            ("a1", 2),
            ("shared", 3),
            ("b", 1),
            // At depth 2 it is met first here, so it is gone into here and not under a1.
            ("shared", 2),
            ("below", 3),
            ("thing", 3),
            ("a", 2),
        ]),
        "R901"
    );
    assert_eq!(outline(&ada, "map/root", "1", &[]), rows(&[("a", 1), ("b", 1)]), "R901");
    ada.done(&["fact", "add", &a, "done=true"]);
    let left = outline(&ada, "map/root", "3", &["--without-field", "done"]);
    assert_eq!(
        left,
        rows(&[("b", 1), ("shared", 2), ("below", 3), ("thing", 3)]),
        "R901"
    );

    let out = ada.done(&["set", "show", "map/root", "--depth", "2"]);
    assert!(
        out.starts_with("members[5]{id,depth,set,by,\"dna:name\"}:\n"),
        "R901: {out}"
    );
    ada.follow_all(&ada.run(&["set", "show", "map/root", "--depth", "2"]));
    for typed in [
        ["--depth", "0"].as_slice(),
        &["--depth", "2", "--most", "1"],
        &["--depth", "2", "--part", "last"],
        &["--depth", "2", "--after", &a],
    ] {
        ada.not_understood(&[&["set", "show", "map/root"][..], typed].concat());
    }
    assert!(!a1.is_empty());
    for at in 0..31 {
        put(&ada, &b, &format!("m{at}"));
    }
    let first = ada.run(&["set", "show", "map/root", "--depth", "2"]);
    assert!(
        first.out.starts_with("members[30]") && first.out.contains("\nmore: true\n"),
        "R581: {}",
        first.out
    );
    let next = first.help().into_iter().find(|one| one.contains("--full")).unwrap();
    assert!(ada.follow(&next).done().starts_with("members[36]"), "R581: {next}");
    assert_eq!(
        ada.json(&["set", "show", "map/root", "--depth", "2"])["members"]
            .as_array()
            .unwrap()
            .len(),
        36,
        "R576"
    );
    let empty: Value = ada.json(&["set", "show", &shared, "--depth", "1", "--without-field", "done"]);
    assert!(empty["members"].is_array());
    assert!(
        ada.done(&["set", "show", &ada.me, "--depth", "2"])
            .starts_with("members: 0 members of "),
        "R901"
    );
}
