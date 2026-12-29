//! What is put on a list, taken off, moved, and placed (lists#UC19), and an outline of lists.

use super::names::{words, Ada};
use serde_json::{json, Value};

/// What is on a list, by identity and in order.
fn on(ada: &Ada, list: &str, more: &[&str]) -> Vec<String> {
    let answer = ada.json(&[&["list", "show", list][..], more].concat());
    let all = answer["sets"][0]["members"].as_array().unwrap().iter();
    all.map(|one| one["id"].as_str().unwrap().to_owned()).collect()
}

/// A new thing at the end of a list.
fn put(ada: &Ada, list: &str, name: &str) -> String {
    let added = ada.json(&["list", "change", list, "--add", name]);
    assert_eq!(added["added"][0]["new"], true, "{added}");
    added["added"][0]["item"].as_str().unwrap().to_owned()
}

fn id_of(ada: &Ada, text: &str) -> String {
    ada.json(&["datum", "show", text])["datum"].as_str().unwrap().to_owned()
}

/// Ada with the list `todo`, on which these are.
fn todo<const N: usize>(items: [&str; N]) -> (Ada, [String; N]) {
    let ada = Ada::new();
    ada.done(&["list", "add", "todo"]);
    let made = items.map(|name| put(&ada, "todo", name));
    (ada, made)
}

/// lists#{R1361, R1362}, commands#R574
#[test]
fn a_list_is_made_and_listed() {
    let ada = Ada::new();
    let none = ada.run(&["list"]);
    assert_eq!(none.status, 0);
    assert!(none.out.starts_with("lists: 0 lists in the view "), "{}", none.out);
    ada.follow_all(&none);

    let made = ada.run(&["list", "add", "Groceries", "--alias", "shop"]);
    let list = id_of(&ada, "shop");
    assert!(
        made.out
            .starts_with(&format!("list: {list}\nname: Groceries\naliases: shop\npoint: ")),
        "R1362: {}",
        made.out
    );
    ada.follow_all(&made);
    put(&ada, "shop", "Milk");
    ada.done(&["list", "add", "Later"]);
    let before = ada.last();
    let all = ada.run(&["list"]);
    assert!(
        all.out.starts_with("lists[3]{list,name,items,by}:\n"),
        "R1361: {}",
        all.out
    );
    let rows: Vec<&str> = all.out.lines().skip(1).take(3).collect();
    assert!(
        rows[0].contains(",Later,0,") && rows[1].contains(",Groceries,2,"),
        "R1361: {rows:?}"
    );
    // A step that was offered made this one.
    assert!(rows[2].contains(",other,0,"), "R1361: {rows:?}");
    ada.follow(&all.help()[0]).done();
    assert!(all.help()[1].contains("list add <name>"), "R1361: {:?}", all.help());
    assert_eq!(ada.last(), before, "R1361: it records nothing");

    // A thing with something on it is a list too, and one of another view is not shown.
    ada.done(&["view", "add", "bare", "--by", "Ada"]);
    let bare = ada.run(&["list", "--view", "bare"]);
    assert!(bare.out.starts_with("lists: 0 lists"), "{}", bare.out);
    let whole = ada.run(&["list", "--all"]);
    assert!(whole.out.starts_with("lists[3]{"), "R1361: {}", whole.out);
}

/// lists#R1362, datums#{R886, R1045}
#[test]
fn a_list_that_cannot_be_made_is_told_of() {
    let (ada, [_]) = todo(["Milk"]);
    for name in ["todo", "TODO"] {
        let refused = ada.run(&["list", "add", name]);
        assert!(refused.out.contains("is a list already") && refused.out.contains("cause: already-there"));
        assert!(
            refused.help()[0].contains(&format!("list show {name}")),
            "{:?}",
            refused.help()
        );
        assert!(refused.help()[1].contains(&format!("list change {name} --add <item>")));
        ada.follow_all(&refused);
    }
    // The name of a thing that is no list is free, and it is told.
    let made = ada.done(&["list", "add", "Milk"]);
    assert!(made.contains("\nname_is_also_of[1]: Milk ("), "R1045: {made}");
    let made = ada.done(&["list", "add", "due=today"]);
    assert!(made.contains("note: ") && made.contains("`fact add`"), "R1045: {made}");
    ada.refused(
        &["list", "add", "Other", "--alias", "a", "--alias", "A"],
        "not-an-alias",
    );
    ada.done(&["list", "add", "Work", "--alias", "w"]);
    ada.refused(&["list", "add", "Other", "--alias", "W"], "already-there");
    ada.refused(&["list", "add", " "], "not-named");
    ada.refused(&["list", "add", "dna:x"], "not-a-name");

    // More than one text.
    for (typed, offered) in [
        (
            &["list", "add", "todo", "Eggs"][..],
            &["list change todo --add Eggs"][..],
        ),
        (
            &["list", "add", "new", "Eggs"],
            &["list add new", "list add 'new Eggs'"],
        ),
    ] {
        ada.not_understood(typed);
        let told = ada.run(typed);
        assert_eq!(told.help().len(), offered.len(), "R1362: {}", told.out);
        for (one, says) in told.help().iter().zip(offered) {
            assert!(one.contains(says), "R1362: {one}");
        }
        ada.follow(&told.help()[0]).done();
    }
}

/// lists#R1362: what is offered means the list that the refusal tells of, and an alias is read before a name.
#[test]
fn a_list_whose_name_is_an_alias_of_something_else_is_offered_by_its_identity() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "groceries", "--alias", "gg"]);
    let list = ada.json(&["list", "add", "gg"])["list"].as_str().unwrap().to_owned();
    for name in ["gg", "GG"] {
        let refused = ada.run(&["list", "add", name]);
        assert!(refused.out.contains("is a list already"), "R1362: {}", refused.out);
        let offered = refused.help();
        assert_eq!(offered.len(), 2, "R1362: {offered:?}");
        assert!(offered[0].contains(&format!("list show {list}")), "R1362: {offered:?}");
        assert!(
            offered[1].contains(&format!("list change {list} --add <item>")),
            "R1362: {offered:?}"
        );
        ada.follow_all(&refused);
    }
    let told = ada.run(&["list", "add", "gg", "Milk"]);
    let offered = told.help();
    assert_eq!(offered.len(), 1, "R1362: {offered:?}");
    assert!(
        offered[0].contains(&format!("list change {list} --add Milk")),
        "R1362: {offered:?}"
    );
    // An alias of what is no list does not make it one.
    ada.done(&["datum", "add", "Tea", "--alias", "tt"]);
    let told = ada.run(&["list", "add", "tt", "Milk"]);
    assert!(told.help()[0].contains("list add tt"), "R1362: {:?}", told.help());
}

/// lists#{R902, R1363, R1364}
#[test]
fn a_change_adds_and_removes_in_one_capture() {
    let (ada, [milk, bread]) = todo(["Milk", "Bread"]);
    let tea = ada.add(&["Tea"]);
    let told = ada.run(&[
        "list", "change", "todo", "--add", "Tea", "--add", "Eggs", "--add", "Tea", "--remove", "Milk",
    ]);
    let eggs = id_of(&ada, "Eggs");
    let list = id_of(&ada, "todo");
    let rows = format!(
        "list: todo ({list})\nadded[2]{{item,name,new}}:\n  {tea},Tea,false\n  {eggs},Eggs,true\n\
         removed[1]{{item,name}}:\n  {milk},Milk\nremoval: "
    );
    assert!(told.out.starts_with(&rows), "R902: {}", told.out);
    assert_eq!(on(&ada, "todo", &[]), [&bread, &tea, &eggs].map(Clone::clone));
    // What was taken off comes back at its old place.
    let undo = told
        .help()
        .into_iter()
        .find(|one| one.contains("datum remove"))
        .unwrap();
    ada.follow(&undo).done();
    assert_eq!(
        on(&ada, "todo", &[]),
        [&milk, &bread, &tea, &eggs].map(Clone::clone),
        "R1364"
    );

    ada.not_understood(&["list", "change", "todo"]);
    ada.not_understood(&["list", "change", "todo", "--remove", "Milk", "--first"]);
    ada.refused(
        &["list", "change", "todo", "--add", "Tea", "--remove", "Tea"],
        "not-understood",
    );
    ada.refused(&["list", "change", "todo", "--add", "nothing/1"], "another-store");
    ada.refused(&["list", "change", "todo", "--add", "dna:x"], "not-a-name");
    ada.refused(
        &["list", "change", "todo", "--remove", "Tea", "--remove", "todo"],
        "not-a-member",
    );
    assert_eq!(on(&ada, "todo", &[]).len(), 4);
    let note = ada.done(&["list", "change", "todo", "--add", "due=today"]);
    assert!(note.contains("note: ") && note.contains("`fact add`"), "R1363: {note}");
    // An item can have items of its own.
    ada.done(&["list", "change", "Milk", "--add", "Whole"]);
    assert_eq!(on(&ada, "Milk", &[]).len(), 1, "R902");

    // A list that is not there can be made.
    let told = ada.run(&["list", "change", "Later", "--add", "Milk"]);
    assert!(told.out.contains("\"Later\\\" does not exist"), "{}", told.out);
    assert!(told.help()[0].contains("list add Later"), "R902: {}", told.out);
    ada.follow(&told.help()[0]).done();
    ada.done(&["list", "change", "Later", "--add", "Milk"]);
}

/// lists#R903
#[test]
fn what_is_on_a_list_already_is_told_with_what_became_of_it() {
    let (ada, [milk, bread]) = todo(["Milk", "Bread"]);
    ada.done(&["fact", "add", "Milk", "state=done"]);
    let told = ada.run(&["list", "change", "todo", "--add", "milk", "--add", "Eggs"]);
    assert_eq!(told.status, 1);
    assert!(
        told.out.contains(&format!(
            "\nfacts[1]{{item,field,value}}:\n  Milk ({milk}),state,done\n"
        )),
        "R903: {}",
        told.out
    );
    assert!(
        told.help()[0].contains("list change todo --add Eggs"),
        "R903: {:?}",
        told.help()
    );
    ada.follow(&told.help()[0]).done();
    ada.follow(&told.help()[1]).done();

    let told = ada.run(&["list", "change", "todo", "--add", "Bread", "--first"]);
    assert!(
        told.help()[0].contains("list move Bread --in todo --first"),
        "R903: {:?}",
        told.help()
    );
    ada.follow(&told.help()[0]).done();
    assert_eq!(on(&ada, "todo", &[])[..2], [bread.clone(), milk.clone()]);
    // What is left to do needs no place.
    let told = ada.run(&["list", "change", "todo", "--add", "Bread", "--last", "--remove", "Eggs"]);
    assert!(
        told.help()[0].contains("list change todo --remove Eggs "),
        "{:?}",
        told.help()
    );
    assert!(!told.help()[0].contains("--last"), "{:?}", told.help());
    ada.follow(&told.help()[0]).done();

    // A view that does not show the item.
    let list = id_of(&ada, "todo");
    ada.done(&["view", "add", "bare", "--by", "Ada", "--include", "Ada"]);
    let typed = ["list", "change", &list, "--add", &milk, "--view", "bare"];
    let told = ada.run(&typed);
    assert!(told.out.contains("not_in_view[2]: "), "R903: {}", told.out);
    assert!(
        told.help()[0].contains(&format!("view change bare --include {list}")),
        "R903: {:?}",
        told.help()
    );
    ada.follow(&told.help()[0]).done();
    assert!(
        on(&ada, &list, &["--view", "bare"]).contains(&milk),
        "R903: then the membership is seen"
    );
}

/// lists#R1365
#[test]
fn an_item_is_placed_by_hand() {
    let (ada, [a, b, c]) = todo(["a", "b", "c"]);
    let order = |wanted: [&String; 3], why: &str| {
        assert_eq!(on(&ada, "todo", &[]), wanted.map(Clone::clone), "R1365: {why}");
    };
    let moved = ada.done(&["list", "move", "c", "--in", "todo", "--first"]);
    assert!(
        moved.contains(&format!("\nmoved[1]{{item,name}}:\n  {c},c\n")),
        "{moved}"
    );
    order([&c, &a, &b], "--first");
    ada.done(&["list", "move", "c", "--in", "todo", "--after", "a"]);
    order([&a, &c, &b], "--after");
    ada.done(&["list", "move", "b", "--in", "todo", "--before", "a"]);
    order([&b, &a, &c], "--before");
    ada.done(&["list", "move", "b", "--in", "todo", "--last"]);
    order([&a, &c, &b], "--last");
    ada.done(&["list", "change", "todo", "--add", "x", "--add", "y", "--before", "c"]);
    let (x, y) = (id_of(&ada, "x"), id_of(&ada, "y"));
    assert_eq!(
        on(&ada, "todo", &[]),
        [&a, &x, &y, &c, &b].map(Clone::clone),
        "in the order typed"
    );

    for typed in [
        &["list", "move", "a", "--in", "todo"][..],
        &["list", "move", "a", "--in", "todo", "--first", "--last"],
        &["list", "move", "a", "--in", "todo", "--from", "todo", "--first"],
        &["list", "change", "todo", "--add", "z", "--first", "--before", "a"],
        &["list", "change", "todo", "--first"],
    ] {
        ada.not_understood(typed);
    }
    // Beside what is not on the list, or is not seen there.
    ada.add(&["Elsewhere"]);
    let told = ada.run(&["list", "move", "a", "--in", "todo", "--after", "Elsewhere"]);
    assert!(told.out.contains("Elsewhere is not on todo") && told.out.contains("cause: not-a-member"));
    assert_eq!(told.help().len(), 2, "R1365: {}", told.out);
    assert!(
        told.help()[0].contains("--first") && told.help()[1].contains("--last"),
        "R1365: {}",
        told.out
    );
    ada.follow_all(&told);
    ada.refused(&["list", "move", "a", "--in", "todo", "--after", "a"], "not-understood");
}

/// lists#{R904, R905}, commands#E856
#[test]
fn an_item_moves_from_one_list_to_another() {
    let (ada, [milk, eggs]) = todo(["Milk", "Eggs"]);
    ada.done(&["list", "add", "done"]);
    let first = put(&ada, "done", "First");
    let told = ada.done(&["list", "move", "Milk", "--from", "todo", "--to", "done"]);
    let (todo, done) = (id_of(&ada, "todo"), id_of(&ada, "done"));
    assert!(
        told.starts_with(&format!(
            "list: done ({done})\nfrom: todo ({todo})\nmoved[1]{{item,name}}:\n  {milk},Milk\npoint: "
        )),
        "R904: {told}"
    );
    assert_eq!(on(&ada, "todo", &[]), std::slice::from_ref(&eggs), "R904");
    assert_eq!(on(&ada, "done", &[]), [first.clone(), milk.clone()], "R904");
    ada.done(&[
        "list", "move", "Eggs", "--from", "todo", "--to", "done", "--before", "Milk",
    ]);
    assert_eq!(on(&ada, "done", &[]), [first, eggs, milk.clone()], "R1365");
    assert!(on(&ada, "todo", &[]).is_empty(), "store#K86: it is a list all the same");

    ada.refused(
        &["list", "move", "Milk", "--from", "todo", "--to", "done"],
        "not-a-member",
    );
    ada.done(&["list", "change", "todo", "--add", "Milk"]);
    ada.refused(
        &["list", "move", "Milk", "--from", "todo", "--to", "done"],
        "already-there",
    );
    ada.not_understood(&["list", "move", "Milk", "--from", "todo"]);
    // Without the list that it leaves, each that it is on is offered.
    ada.done(&["list", "add", "third"]);
    let told = ada.run(&["list", "move", "Milk", "--to", "third"]);
    assert_eq!((told.status, told.help().len()), (2, 2), "R904: {}", told.out);
    ada.follow(&told.help()[0]).done();
    assert_eq!(on(&ada, "third", &[]), std::slice::from_ref(&milk));

    for round in 0..4 {
        let from = ada.add(&["from"]);
        let to: Vec<_> = (0..4).map(|at| ada.add(&[&format!("to{at}")])).collect();
        let thing = put(&ada, &from, &format!("thing {round}"));
        // Half of the moves go to one list, and half each to another.
        let typed: Vec<_> = (0..6)
            .map(|at| {
                let to = &to[if round % 2 == 0 { at % 4 } else { 0 }];
                words(&["list", "move", &thing, "--from", &from, "--to", to])
            })
            .collect();
        assert_eq!(ada.at_once(&typed), 1, "R905");
        assert!(on(&ada, &from, &[]).is_empty(), "R904");
        let held: usize = to.iter().map(|to| members(&ada, to)).sum();
        assert_eq!(held, 1, "R905");
    }
    for _ in 0..3 {
        let list = ada.add(&["a list"]);
        let thing = ada.add(&["a thing"]);
        let typed = words(&["list", "change", &list, "--add", &thing]);
        assert_eq!(ada.at_once(&vec![typed; 6]), 1, "R903");
        assert_eq!(on(&ada, &list, &[]), [thing], "R903");
    }
}

/// How many are on a thing that need not be a list yet.
fn members(ada: &Ada, of: &str) -> usize {
    let ask = json!({ "do": "members", "set": of, "asked": { "view": "chat" } });
    let answer = ada.json(&["request", &ask.to_string()]);
    answer["sets"][0]["members"].as_array().unwrap().len()
}

/// lists#R1366
#[test]
fn a_list_is_removed_and_what_was_on_it_stays() {
    let (ada, [milk]) = todo(["Milk"]);
    let told = ada.run(&["list", "remove", "Milk"]);
    assert!(
        told.out.contains("is no list") && told.out.contains("cause: not-a-list"),
        "{}",
        told.out
    );
    assert!(told.help()[0].contains("datum remove Milk"), "R1366: {}", told.out);
    ada.not_understood(&["list", "remove", "todo", "Milk"]);
    let told = ada.run(&["list", "remove", "todo", "Milk"]);
    assert!(
        told.help()[0].contains("list change todo --remove Milk"),
        "R1366: {}",
        told.out
    );
    let list = id_of(&ada, "todo");
    let told = ada.run(&["list", "remove", "todo"]);
    assert!(
        told.out.starts_with(&format!("removed: todo ({list})\nremoval: ")),
        "R1366: {}",
        told.out
    );
    assert_eq!(id_of(&ada, "Milk"), milk);
    assert!(ada.done(&["list"]).starts_with("lists: 0 lists"));
    ada.follow(&told.help()[0]).done();
    assert_eq!(on(&ada, "todo", &[]), [milk]);
}

/// lists#{R1367, R899}, commands#R988
#[test]
fn a_text_that_leads_to_several_means_the_one_that_fits() {
    let (ada, [eggs]) = todo(["Eggs"]);
    let other = ada.add(&["Eggs"]);
    // One `todo` is a list.
    ada.add(&["todo"]);
    ada.done(&["list", "show", "todo"]);
    ada.done(&["list", "change", "todo", "--add", "Milk", "--before", "Eggs"]);
    let told = ada.run(&["list", "change", "todo", "--add", "Eggs"]);
    assert!(
        told.out.contains("cause: already-there") && told.out.contains(&other),
        "R1367: {}",
        told.out
    );
    ada.done(&["list", "move", "Eggs", "--in", "todo", "--first"]);
    assert_eq!(on(&ada, "todo", &[])[0], eggs, "R1367");
    ada.done(&["list", "change", "todo", "--remove", "Eggs"]);
    assert_eq!(on(&ada, "todo", &[]).len(), 1, "R1367");
    // Neither is on it now.
    ada.refused(&["list", "change", "todo", "--add", "Eggs"], "several-named");
    ada.refused(&["list", "change", "todo", "--remove", "Eggs"], "several-named");
    ada.done(&["list", "change", &eggs, "--add", "Shell"]);
    ada.done(&["list", "show", "Eggs"]);
}

/// lists#{R899, R900}
#[test]
fn a_list_is_shown_in_order_with_what_is_left_out() {
    let ada = Ada::new();
    ada.done(&["list", "add", "Todo", "--alias", "list:todo"]);
    let milk = put(&ada, "list:todo", "Milk");
    let eggs = put(&ada, "list:todo", "Eggs");
    let tea = ada.add(&["Tea", "--alias", "shop/tea"]);
    let other = ada.content("Bread");
    ada.done(&["list", "change", "list:todo", "--add", "shop/tea", "--add", &other]);
    assert_eq!(
        on(&ada, "list:todo", &[]),
        [&milk, &eggs, &tea, &other].map(Clone::clone),
        "R899, R902"
    );
    let before = ada.last();
    let shown = ada.done(&["list", "show", "list:todo"]);
    assert!(shown.starts_with("items[4]{item,name,by}:\n"), "R899, R578: {shown}");
    assert_eq!(ada.last(), before, "R899");

    ada.done(&["fact", "add", &milk, "done=true"]);
    ada.done(&["fact", "add", &eggs, "done=false"]);
    let with = |more: &[&str]| on(&ada, "list:todo", more);
    assert_eq!(with(&["--without", "done"]), [tea.clone(), other.clone()], "R900");
    let help = ada.done(&["list", "show", "--help"]);
    assert!(help.contains("false"), "R900: {help}");
    ada.refused(&["list", "show", "list:todo", "--without", "nope"], "not-named");
    assert_eq!(
        with(&["--without", "done=true"]),
        [&eggs, &tea, &other].map(Clone::clone),
        "R900: a value leaves out only what has it"
    );
    assert_eq!(with(&["--without", "dna:name"]), std::slice::from_ref(&other), "R899");
    assert_eq!(with(&["--after", &eggs]), [tea.clone(), other.clone()], "R899");
    assert_eq!(
        with(&["--after", "shop/tea"]),
        std::slice::from_ref(&other),
        "R899, R880"
    );
    assert_eq!(
        with(&["--reverse", "--limit", "1"]),
        std::slice::from_ref(&other),
        "R899"
    );
    let shown = ada.done(&["list", "show", "list:todo", "--field", "done"]);
    assert!(shown.starts_with("items[4]{item,name,done,by}:\n"), "R578: {shown}");
    ada.follow_all(&ada.run(&["list", "show", "list:todo"]));

    let told = ada.run(&["list", "show", "Milk"]);
    assert!(
        told.out.contains("\\\"Milk\\\" is no list") && told.out.contains("cause: not-a-list"),
        "{}",
        told.out
    );
    assert!(told.help()[0].contains("datum show Milk"), "R899: {}", told.out);
    ada.follow_all(&told);
    ada.refused(&["list", "show", "Milk", "--depth", "2"], "not-a-list");
}

/// The names and depths of an outline, in order.
fn outline(ada: &Ada, set: &str, depth: &str, more: &[&str]) -> Vec<(String, u64)> {
    let answer = ada.json(&[&["list", "show", set, "--depth", depth][..], more].concat());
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

/// lists#R901
#[test]
fn an_outline_goes_into_each_list_once_at_its_least_depth() {
    let ada = Ada::new();
    let root = ada.add(&["--alias", "map/root"]);
    let a = put(&ada, &root, "a");
    let b = put(&ada, &root, "b");
    let a1 = put(&ada, &a, "a1");
    let shared = put(&ada, &a1, "shared");
    put(&ada, &shared, "below");
    ada.done(&["list", "change", &b, "--add", &shared]);
    // A cycle back to the set asked for.
    ada.done(&["list", "change", &b, "--add", &a]);
    ada.done(&["list", "change", &shared, "--add", &root]);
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
    let left = outline(&ada, "map/root", "3", &["--without", "done"]);
    assert_eq!(
        left,
        rows(&[("b", 1), ("shared", 2), ("below", 3), ("thing", 3)]),
        "R901"
    );

    let out = ada.done(&["list", "show", "map/root", "--depth", "2"]);
    assert!(out.starts_with("items[5]{item,depth,list,name,by}:\n"), "R901: {out}");
    ada.follow_all(&ada.run(&["list", "show", "map/root", "--depth", "2"]));
    for typed in [
        ["--depth", "0"].as_slice(),
        &["--depth", "2", "--cursor", "e.x"],
        &["--depth", "2", "--reverse"],
        &["--depth", "2", "--after", &a],
    ] {
        ada.not_understood(&[&["list", "show", "map/root"][..], typed].concat());
    }
    assert!(!a1.is_empty());
    for at in 0..31 {
        put(&ada, &b, &format!("m{at}"));
    }
    let first = ada.run(&["list", "show", "map/root", "--depth", "2"]);
    assert!(
        first.out.starts_with("items_count: 36\nitems[30]") && first.out.contains("\nmore: true\n"),
        "R581: {}",
        first.out
    );
    let next = first
        .help()
        .into_iter()
        .find(|one| one.contains("--limit all"))
        .unwrap();
    assert!(ada.follow(&next).done().starts_with("items[36]"), "R581: {next}");
    assert_eq!(
        ada.json(&["list", "show", "map/root", "--depth", "2"])["members"]
            .as_array()
            .unwrap()
            .len(),
        36,
        "R576"
    );
    let empty: Value = ada.json(&["list", "show", &shared, "--depth", "1", "--without", "done"]);
    assert!(empty["members"].is_array());
    ada.done(&["list", "add", "empty"]);
    let none = ada.done(&["list", "show", "empty", "--depth", "2"]);
    assert!(none.starts_with("items: 0 items on empty"), "R901: {none}");
}

/// lists#R1365: of an item that the view does not show, no more is told than was typed.
#[test]
fn a_place_beside_what_the_view_does_not_show_is_refused() {
    let ada = Ada::new();
    ada.done(&["list", "add", "todo"]);
    ada.done(&["list", "change", "todo", "--add", "a", "--add", "b"]);
    ada.done(&["view", "add", "side", "--by", "Ada", "--include", "todo"]);
    ada.done(&["view", "change", "chat", "--exclude", "side"]);
    let made = ada.json(&["list", "change", "todo", "--add", "hid", "--view", "side"]);
    let hidden = made["added"][0]["item"].as_str().unwrap().to_owned();
    for typed in [
        &["list", "change", "todo", "--add", "new", "--after", "hid"][..],
        &["list", "move", "a", "--in", "todo", "--before", "hid"],
    ] {
        let told = ada.refused(typed, "not-a-member").to_string();
        assert!(told.contains("hid is not on todo"), "R1365: {told}");
        assert!(!told.contains(&hidden), "R1365: {told}");
        let offered = ada.run(typed).help();
        assert!(
            offered.len() == 2 && offered[0].contains("--first") && offered[1].contains("--last"),
            "R1365: {offered:?}"
        );
    }
    assert!(!ada.done(&["list", "show", "todo"]).contains(&hidden));
}

/// lists#{R904, R1364}
#[test]
fn what_a_change_does_beside_is_told() {
    let ada = Ada::new();
    ada.done(&["list", "add", "todo"]);
    ada.done(&["list", "change", "todo", "--add", "a", "--add", "b", "--add", "c"]);
    let told = ada.done(&["list", "change", "todo", "--remove", "a", "--add", "x", "--after", "b"]);
    assert!(
        told.contains("would come back at another place among them"),
        "R1364: {told}"
    );

    ada.done(&["view", "add", "side", "--by", "Ada"]);
    ada.done(&["view", "change", "chat", "--exclude", "side"]);
    let id = |name: &str| ada.json(&["datum", "show", name])["datum"].as_str().unwrap().to_owned();
    let (todo, tea) = (id("todo"), id("c"));
    let datums = json!([
        { "key": "it" }, { "content": "Secret", "connects": { "subject": "#it", "field": "dna:name" } },
        { "connects": { "member": [tea, "#it"], "set": todo } },
    ]);
    let request = json!({ "do": "capture", "by": id("Ada"), "view": "side", "datums": datums });
    let secret = ada.json(&["request", &request.to_string()])["ids"][0].clone();
    let secret = secret.as_str().unwrap();
    let told = ada.done(&["list", "change", "todo", "--remove", "c"]);
    assert!(
        told.contains(&format!(
            "now_in_view: \"Secret ({secret}) was not in the view, and is now"
        )),
        "R904: {told}"
    );
}

/// lists#{R899, R1361}
#[test]
fn the_items_of_a_merged_list_are_not_lost_from_sight() {
    let ada = Ada::new();
    let lists: Vec<String> = ["one", "two"]
        .map(|name| ada.json(&["list", "add", name])["list"].as_str().unwrap().to_owned())
        .into();
    ada.done(&["list", "change", "one", "--add", "a"]);
    ada.done(&["list", "change", "two", "--add", "b", "--add", "c"]);
    assert!(!ada.done(&["list"]).contains("on_merged_lists"));
    let merge = json!([{ "connects": { "duplicate": lists[1], "of": lists[0] } }]);
    let request = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": merge });
    ada.done(&["request", &request.to_string()]);
    let all = ada.done(&["list"]);
    assert!(
        all.starts_with("lists[1]{list,name,items,on_merged_lists,by}:"),
        "R1361: {all}"
    );
    assert!(all.lines().nth(1).unwrap().contains(",1,2,"), "R1361: {all}");
    let told = ada.run(&["list", "show", &lists[0]]);
    let named = format!("on_merged_lists[1]{{list,items}}:\n  {},2\n", lists[1]);
    assert!(told.out.contains(&named), "R899: {}", told.out);
    let other = ada.follow(&told.help()[0]).done();
    assert!(other.contains("items[2]"), "R899: {other}");
    // Also in an outline, for each list that it goes into.
    let told = ada.run(&["list", "show", &lists[0], "--depth", "2"]);
    assert!(told.out.contains(&named), "R899: {}", told.out);
    assert!(
        told.help().iter().any(|line| line.contains(&lists[1])),
        "R899: {}",
        told.out
    );
    ada.done(&["list", "add", "above"]);
    ada.done(&["list", "change", "above", "--add", &lists[0]]);
    let told = ada.done(&["list", "show", "above", "--depth", "2"]);
    let row = format!("on_merged_lists[1]{{list,items,merged_with}}:\n  {},2,", lists[1]);
    assert!(told.contains(&row), "R899: {told}");
    let told = ada.json(&["list", "show", "above", "--depth", "2"]);
    assert_eq!(
        told["merged"],
        json!([{ "id": lists[1], "items": 2, "set": lists[0] }]),
        "R899"
    );
    assert!(ada.json(&["list", "show", "above"])["merged"].is_null(), "R899");
}
