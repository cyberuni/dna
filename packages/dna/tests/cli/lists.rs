//! Lists: what was on one before, what is left out by a value, and the group `thread`, which is gone.

use super::names::Ada;
use serde_json::{json, Value};

/// A list with three things, as Ada put them there.
fn todo() -> (Ada, [String; 3]) {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    ada.add(&["Todo", "--alias", "todo"]);
    ada.add(&["Later", "--alias", "later"]);
    let made = ["Milk", "Bread", "Eggs"].map(|name| {
        ada.done(&["list", "change", "todo", "--add", name]);
        ada.json(&["datum", "show", name])["datum"].as_str().unwrap().to_owned()
    });
    (ada, made)
}

fn before(ada: &Ada, more: &[&str]) -> Vec<Value> {
    let told = ada.json(&[&["list", "show", "todo", "--history"][..], more].concat());
    told["before"].as_array().unwrap().clone()
}

/// Each member that is shown, by identity.
fn left(ada: &Ada, more: &[&str]) -> Vec<String> {
    let told = ada.json(&[&["list", "show", "todo"][..], more].concat());
    let all = told["sets"][0]["members"].as_array().unwrap().iter();
    all.map(|one| one["id"].as_str().unwrap().to_owned()).collect()
}

/// lists#R1313
#[test]
fn a_list_tells_what_was_on_it_before() {
    let (ada, [milk, bread, eggs]) = todo();
    let none = ada.done(&["list", "show", "todo", "--history"]);
    assert!(none.contains("\nbefore: nothing else was on it\n"), "{none}");
    assert!(!ada.done(&["list", "show", "todo"]).contains("before"));
    ada.done(&["list", "move", "Eggs", "--from", "todo", "--to", "later", "--by", "Ben"]);
    ada.done(&["list", "move", "Milk", "--from", "todo", "--to", "later"]);
    let told = ada.done(&["list", "show", "todo", "--history"]);
    assert!(told.contains("\nbefore[2]{datum,since,by,until,ended_by}:\n"), "{told}");
    // The one that ended last is first.
    let rows = before(&ada, &[]);
    let ids: Vec<&Value> = rows.iter().map(|row| &row["datum"]).collect();
    assert_eq!(ids, [&milk, &eggs], "{rows:?}");
    let ben = ada.json(&["datum", "show", "Ben"])["datum"].clone();
    assert_eq!((&rows[0]["by"], &rows[0]["ended_by"]), (&json!(ada.me), &json!(ada.me)));
    assert_eq!((&rows[1]["by"], &rows[1]["ended_by"]), (&json!(ada.me), &ben));
    for row in &rows {
        let (since, until) = (row["since"].as_str().unwrap(), row["until"].as_str().unwrap());
        assert!(since < until, "{row}");
    }
    // It is kept by who put it there, and not by who took it away.
    assert_eq!(before(&ada, &["--only", "Ada"]).len(), 2);
    assert!(before(&ada, &["--only", "Ben"]).is_empty());
    // It came back, and was there before all the same.
    ada.done(&["list", "move", "Eggs", "--from", "later", "--to", "todo"]);
    assert_eq!(left(&ada, &[]), [bread, eggs]);
    assert_eq!(before(&ada, &[]).len(), 2);
    for with in [
        &["--at", "2026-01-01"][..],
        &["--recorded-by", "1"],
        &["--after", "Milk"],
        &["--reverse"],
        &["--cursor", "e.x"],
        &["--depth", "2"],
    ] {
        ada.not_understood(&[&["list", "show", "todo", "--history"][..], with].concat());
    }
}

/// lists#R1313: an end of its own, which nobody made.
#[test]
fn what_was_on_a_list_for_a_time_ended_by_itself() {
    let (ada, [milk, ..]) = todo();
    let list = ada.json(&["datum", "show", "todo"])["datum"].clone();
    let days = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": [
        { "key": "from", "content": "2026-01-01" }, { "key": "to", "content": "2026-02-01" },
        { "key": "tea", "content": "Tea" }, { "key": "far", "content": "2999-01-01" },
        { "connects": { "member": "#tea", "set": list, "starts_at": "#from", "ends_at": "#to" } },
        { "connects": { "member": milk, "set": list, "starts_at": "#from", "ends_at": "#far" } },
    ] });
    ada.done(&["request", &days.to_string()]);
    let rows = before(&ada, &[]);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0]["since"].as_str().unwrap().starts_with("2026-01-01"));
    assert!(rows[0]["until"].as_str().unwrap().starts_with("2026-02-01"));
    assert!(rows[0].get("ended_by").is_none(), "{rows:?}");
}

/// lists#R1313: whatever ended it, a row says so.
#[test]
fn what_was_removed_or_erased_was_on_the_list_before() {
    let (ada, [milk, bread, eggs]) = todo();
    let gone = ada.done(&["datum", "remove", "Milk", "--by", "Ben"]);
    let removal = gone.lines().find_map(|line| line.strip_prefix("removal: ")).unwrap();
    ada.done(&["datum", "erase", "Bread", "--yes"]);
    ada.done(&["list", "move", "Eggs", "--from", "todo", "--to", "later"]);
    // Its place on this list ended first.
    ada.done(&["datum", "remove", "Eggs", "--by", "Ben"]);
    let rows = before(&ada, &[]);
    let ids: Vec<&Value> = rows.iter().map(|row| &row["datum"]).collect();
    assert_eq!(ids, [&eggs, &bread, &milk], "{rows:?}");
    let ben = ada.json(&["datum", "show", "Ben"])["datum"].clone();
    let by: Vec<&Value> = rows.iter().map(|row| &row["ended_by"]).collect();
    assert_eq!(by, [&json!(ada.me), &json!(ada.me), &ben], "{rows:?}");
    let told = ada.done(&["list", "show", "todo", "--history"]);
    assert!(told.contains(&format!("Milk (removed) ({milk})")), "{told}");
    assert!(!told.contains("Bread") && told.contains(&bread), "{told}");

    // What came back is on it again, and never left.
    ada.done(&["datum", "remove", removal]);
    assert_eq!(before(&ada, &[]).len(), 2);
    assert_eq!(left(&ada, &[]), [milk]);

    // That the list itself is gone says nothing of what was on it.
    let list = ada.json(&["datum", "show", "todo"])["datum"].clone();
    ada.done(&["datum", "remove", "todo"]);
    let told = ada.json(&["list", "show", list.as_str().unwrap(), "--history"]);
    assert_eq!(told["before"].as_array().unwrap().len(), 2, "{told}");
}

/// lists#R1313: what was undone ends no place, whatever ended it.
#[test]
fn an_end_that_was_undone_is_none() {
    let (ada, [milk, bread, eggs]) = todo();
    let place = |of: &str| {
        let shown = ada.json(&["list", "show", "todo"]);
        let all = shown["sets"][0]["members"].as_array().unwrap().clone();
        all.iter().find(|one| one["id"] == *of).unwrap()["membership"].clone()
    };
    let capture = |connects: Value| {
        let datums = json!([{ "connects": connects }]);
        let ask = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": datums });
        ada.json(&["request", &ask.to_string()])["ids"][0].clone()
    };
    let ends = [
        capture(json!({ "withdraws": place(&milk) })),
        capture(json!({ "removes": place(&bread) })),
        capture(json!({ "removes": eggs })),
    ];
    assert_eq!(before(&ada, &[]).len(), 3);
    for (at, end) in ends.iter().enumerate() {
        // A withdrawal is withdrawn, and a removal removed.
        capture(match at {
            0 => json!({ "withdraws": end }),
            _ => json!({ "removes": end }),
        });
        assert_eq!(
            (before(&ada, &[]).len(), left(&ada, &[]).len()),
            (2 - at, at + 1),
            "{at}"
        );
    }
    let told = ada.done(&["list", "show", "todo", "--history"]);
    assert!(told.contains("nothing else was on it"), "{told}");
}

/// lists#R1313: what left the list and is not in the view is counted, and `--all` shows it.
#[test]
fn what_left_a_list_and_is_not_in_the_view_is_counted() {
    let (ada, [milk, bread, _]) = todo();
    ada.done(&["view", "change", "chat", "--exclude", "Milk"]);
    ada.done(&["list", "move", &milk, "--from", "todo", "--to", "later"]);
    let told = ada.run(&["list", "show", "todo", "--history"]);
    assert!(
        !told.out.contains("nothing else was on it") && !told.out.contains(&milk),
        "{}",
        told.out
    );
    assert!(
        told.out.contains("\nbefore_outside: 1 more is not in this view\n"),
        "{}",
        told.out
    );
    let next = told.help().into_iter().find(|one| one.contains("--all")).unwrap();
    let shown = ada.follow(&next).done();
    assert!(shown.contains(&milk) && !shown.contains("before_outside"), "{shown}");
    let told = ada.json(&["list", "show", "todo", "--history"]);
    assert_eq!((&told["before"], &told["before_outside"]), (&json!([]), &json!(1)));

    ada.done(&["list", "move", "Bread", "--from", "todo", "--to", "later"]);
    let told = ada.json(&["list", "show", "todo", "--history"]);
    assert_eq!(
        (&told["before"][0]["datum"], &told["before_outside"]),
        (&json!(bread), &json!(1))
    );
    let ben = ada.json(&["list", "show", "todo", "--history", "--only", "Ben"]);
    assert!(ben["before_outside"].is_null(), "{ben}");
}

/// lists#R1313: a new place on the same list is no end, and what ends later was there since the first.
#[test]
fn a_new_place_on_a_list_is_no_end() {
    let (ada, [milk, ..]) = todo();
    let list = ada.json(&["datum", "show", "todo"])["datum"].clone();
    let of = json!({ "do": "connecting", "connects": [{ "role": "set", "to": list }], "kind": "membership",
        "asked": { "view": "chat" } });
    let first = ada.json(&["request", &of.to_string()])["answers"][0]["datums"].clone();
    let first = first
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["connects"]["member"][0] == json!(milk))
        .unwrap()
        .clone();
    let moved = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": [
        { "connects": { "member": milk, "set": list, "replaces": first["id"] } },
    ] });
    ada.done(&["request", &moved.to_string()]);
    assert!(before(&ada, &[]).is_empty());
    ada.done(&["list", "move", "Milk", "--from", "todo", "--to", "later"]);
    let rows = before(&ada, &[]);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["since"], first["recording"]["at"], "{rows:?}");
}

/// lists#R1313: at most 30, and all with `--limit all`.
#[test]
fn a_long_history_of_a_list_is_cut() {
    let (ada, _) = todo();
    for at in 0..31 {
        ada.done(&["list", "change", "todo", "--add", &format!("t{at}")]);
        ada.done(&["list", "move", &format!("t{at}"), "--from", "todo", "--to", "later"]);
    }
    let told = ada.run(&["list", "show", "todo", "--history"]);
    assert!(
        told.out.contains("\nbefore[30]{") && told.out.contains("\nbefore_count: 31\n"),
        "{}",
        told.out
    );
    let next = told.help().into_iter().find(|one| one.contains("--limit all")).unwrap();
    assert!(ada.follow(&next).done().contains("before[31]"), "{next}");
}

/// lists#{R899, R900}, ask#R294
#[test]
fn members_are_left_out_by_the_value_of_a_field() {
    let (ada, [milk, bread, eggs]) = todo();
    ada.done(&["fact", "add", "Milk", "state=done", "count=2", "for=@Ben"]);
    ada.done(&["fact", "add", "Eggs", "state=open", "done=false"]);
    assert_eq!(left(&ada, &["--without", "state"]), std::slice::from_ref(&bread));
    assert_eq!(left(&ada, &["--without", "state=done"]), [bread.clone(), eggs.clone()]);
    assert_eq!(left(&ada, &["--without", "for=@Ben"]), [bread.clone(), eggs.clone()]);
    // A number and a text are two values, as in a fact.
    assert_eq!(left(&ada, &["--without", "count=2"]), [bread.clone(), eggs.clone()]);
    assert_eq!(left(&ada, &["--without", "count=\"2\""]).len(), 3);
    assert_eq!(left(&ada, &["--without", "done"]), [milk.clone(), bread.clone()]);
    assert_eq!(left(&ada, &["--without", "done=true"]).len(), 3);
    assert_eq!(
        left(&ada, &["--without", "state=done", "--without", "state=open"]),
        std::slice::from_ref(&bread)
    );
    let refused = ada.refused(&["list", "show", "todo", "--without", "for=@Nobody"], "not-named");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("\"Nobody\" does not exist"),
        "{refused}"
    );
    ada.not_understood(&["list", "show", "todo", "--without", r#"{"role":"answers"}"#]);
    let told = ada.run(&["list", "show", "todo", "--without-field", "state", "--limit", "3"]);
    assert_eq!(told.status, 2);
    assert!(
        told.help()[0].contains("list show todo --without state --limit 3"),
        "{}",
        told.out
    );

    // A content is that of a fact, so it stands beside a field.
    let without = json!([{ "role": "subject", "content": "done" }]);
    let list = ada.json(&["datum", "show", "todo"])["datum"].clone();
    let ask = json!({ "do": "members", "set": list, "without": without, "asked": { "view": "chat" } });
    let told = ada.run(&["request", &ask.to_string()]);
    assert!(told.status != 0 && told.out.contains("`content`"), "{}", told.out);
}

/// lists#R894
#[test]
fn the_group_thread_is_gone_and_leads_on() {
    let (ada, _) = todo();
    for (typed, offered) in [
        (&["thread"][..], &["request '{\"do\":\"threads\""][..]),
        (&["thread", "list", "--most", "3"], &["\"most\":3"]),
        (
            &["thread", "read", "todo", "--most", "2"],
            &["list show todo --limit 2"],
        ),
        (
            &["thread", "post", "todo", "Shall we?", "--awaits", "Ben"],
            &[
                "datum add <name> 'dna:text=Shall we?' dna:awaits=@Ben",
                "list change todo --add <datum>",
            ],
        ),
        (
            &["thread", "post", "todo", "Yes", "--answers", "Milk"],
            &["request '{\"do\":\"capture\""],
        ),
    ] {
        ada.not_understood(typed);
        let told = ada.run(typed);
        assert!(told.out.contains("`thread` is no command any more"), "{}", told.out);
        let help = told.help();
        assert_eq!(help.len(), offered.len(), "{help:?}");
        for (one, says) in help.iter().zip(offered) {
            assert!(one.contains(says), "{typed:?}: {one}");
        }
    }
    // What answers a message is captured as before.
    let ben = ada.json(&["datum", "show", "Ben"])["datum"].clone();
    let todo = ada.json(&["datum", "show", "todo"])["datum"].clone();
    let asked = ada.post(todo.as_str().unwrap(), "Shall we?", json!({ "awaits": [ben] }));
    let waits = ada.done(&["datum", "search", "dna:awaits=@Ben"]);
    assert!(waits.contains("Shall we?"), "{waits}");
    let told = ada.run(&["thread", "post", "todo", "Yes", "--answers", &asked, "--by", "Ben"]);
    ada.follow(&told.help()[0]).done();
    assert!(ada.done(&["list", "show", "todo"]).contains("Yes"));
}

/// lists#R894: the offer records the message letter by letter, as a text.
#[test]
fn a_post_that_is_offered_keeps_the_message_as_a_text() {
    let (ada, _) = todo();
    for text in [
        "x=1", "=x", "@Ada", "@@Ada", "12", "1.0", "true", "\"q\"", " it is ", "-x", "a\nb",
    ] {
        let told = ada.run(&["thread", "post", "todo", "--awaits", "Ben", "--", text]);
        let offered = told.help()[0].replace("<name>", "Said");
        let new = ada.follow(&format!("{offered} --format json")).done();
        let new: Value = serde_json::from_str(&new).unwrap();
        let shown = ada.json(&["fact", "show", new["keys"]["it"].as_str().unwrap(), "dna:text"]);
        assert_eq!(
            shown["state"][0]["facts"][0]["content"],
            json!(text),
            "R894: {offered}: {shown}"
        );
    }
}

/// lists#R894, commands#R583: what leads to nothing is a placeholder, in a command and in a request.
#[test]
fn what_was_typed_for_a_thread_and_is_not_there_is_no_part_of_an_offer() {
    let (ada, _) = todo();
    for typed in [
        &["thread", "post", "Nolist", "hi"][..],
        &["thread", "post", "Nolist", "hi", "--answers", "X", "--awaits", "Nobody"],
        &["thread", "post", "todo", "hi", "--claimed-in", "X", "--by", "Zed"],
        &["thread", "read", "Nolist"],
        &["thread", "zork"],
        &["thread", "read", "todo", "--zork"],
        &["thread", "zork", "--view", "chat"],
        &["answer", "zork"],
        &["thread", "post", "todo", "hi", "--by", "Zed", "--awaits", "Zed"],
        &["thread", "post", "todo", "hi", "--direction", "--by", "Zed"],
        &[
            "thread", "read", "todo", "--only", "Nobody", "--after", "Zed", "--scope", "X",
        ],
        &["thread", "list", "--only", "Nobody"],
        &["thread", "list", "--view", "Nolist"],
        &["thread", "post", "todo", "hi", "--view", "Nolist"],
        &["thread", "post", "todo", "hi", "--direction", "--view", "Nolist"],
        &["thread", "read", "todo", "--view", "Nolist"],
        &["thread", "zork", "--view", "Nolist"],
    ] {
        ada.not_understood(typed);
        let told = ada.run(typed);
        let offered = told.help().join(" ");
        for gone in ["Nolist", "\"X\"", "Nobody", "Zed", "zork", "--help"] {
            assert!(!offered.contains(gone), "{typed:?}: {}", told.out);
        }
        assert!(!told.out.contains("unrecognized"), "{typed:?}: {}", told.out);
        assert!(!told.help().is_empty(), "{typed:?}: {}", told.out);
        for next in told.help() {
            // A request takes identities, and nothing is put on a list twice.
            let somebody = ada.add(&["Somebody"]);
            let next = next
                // Only one that was on the list can stand there.
                .replace(" --after <item>", "")
                .replace("<list>", "todo")
                .replace("\"<datum>\"", &json!(somebody).to_string())
                .replace("<datum>", &somebody)
                .replace("<view>", "chat")
                .replace("<name>", "Said");
            ada.follow(&next).done();
        }
    }
}

/// lists#R900, ask#R294: a value fits as in a search.
#[test]
fn a_value_that_is_left_out_is_compared_as_in_a_search() {
    let (ada, [milk, bread, eggs]) = todo();
    ada.done(&["fact", "add", "Milk", "n=2", "state=done"]);
    ada.done(&["fact", "add", "Bread", "n=2.0", "state=Done"]);
    ada.done(&["fact", "add", "Eggs", "n=3", "state=undone"]);
    for (value, rest) in [
        ("n=2", vec![&eggs]),
        ("n=2.0", vec![&eggs]),
        ("n=3", vec![&milk, &bread]),
        ("state=DONE", vec![&eggs]),
    ] {
        assert_eq!(
            left(&ada, &["--without", value]).iter().collect::<Vec<_>>(),
            rest,
            "{value}"
        );
        let found = ada.json(&["datum", "search", value]);
        assert_eq!(found["answers"][0]["count"], 3 - rest.len(), "{value}: {found}");
    }
}

/// lists#R900, facts#R1281, commands#R583: what is not there is told of the field, with the word that fits.
#[test]
fn a_field_that_is_not_there_is_told_before_its_value() {
    let (ada, _) = todo();
    let refused = ada.refused(&["list", "show", "todo", "--without", "who=@Nobody"], "not-named");
    assert!(refused["message"].as_str().unwrap().contains("\"who\""), "{refused}");
    ada.follow_all(&ada.run(&["list", "show", "todo", "--without", "who=@Nobody"]));
    for (typed, offer) in [("name=Milk", "--without dna:name=Milk"), ("name", "--without dna:name")] {
        let told = ada.run(&["list", "show", "todo", "--without", typed]);
        assert!(told.help()[0].contains(offer), "{}", told.out);
        ada.follow_all(&told);
    }
}

/// store#K86, ask#R1360: what has something on it is a list, also when nothing says so, and when what is on it has no
/// text. An older DNA recorded every list so.
#[test]
fn a_thing_with_something_on_it_is_listed() {
    let ada = Ada::new();
    let add = |name: &str| ada.json(&["datum", "add", name])["datum"].as_str().unwrap().to_owned();
    let (milk, groceries) = (add("Milk"), add("groceries"));
    assert!(ada.done(&["list"]).contains("0 lists"));
    let membership = serde_json::json!({ "do": "capture", "by": ada.me, "view": "chat",
        "datums": [{ "connects": { "member": milk, "set": groceries } }] });
    ada.done(&["request", &membership.to_string()]);
    assert_eq!(ada.json(&["list", "show", "groceries"])["is_list"], true);
    let lists = ada.json(&["list"]);
    assert_eq!(lists["lists"].as_array().unwrap().len(), 1, "{lists}");
    assert_eq!(
        (&lists["lists"][0]["id"], &lists["lists"][0]["items"]),
        (&groceries.into(), &1.into()),
        "{lists}"
    );
}

/// teach#R924: what the help says of a message, of a wait, and of the end of it can be done as it stands.
#[test]
fn what_the_help_says_of_a_message_can_be_done() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    ada.done(&["list", "add", "plans"]);
    // The commands of a help that are written with what they are given.
    let said = |path: &[&str], holds: &str| -> String {
        let help = ada.done(&[path, &["--help"]].concat());
        let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
        let found = help
            .split('`')
            .find(|code| code.starts_with("dna ") && code.contains(holds));
        found.unwrap_or_else(|| panic!("{holds}: {help}")).to_owned()
    };
    let store = format!("dna --store '{}' ", ada.place.store().display());
    let follow = |line: String| ada.follow(&line.replacen("dna ", &store, 1)).done();
    let add = said(&["list", "change"], "datum add");
    follow(format!("{add} dna:awaits=@Ben"));
    follow(said(&["list", "change"], "--add").replace("<list>", "plans"));
    assert!(ada.done(&["list", "show", "plans"]).contains("Shall we ship?"));

    let waits = said(&["datum", "search"], "awaits").replace("<person>", "Ben");
    assert!(follow(waits).contains("Ship it?"));
    let state = ada.json(&["fact", "show", "ask:ship", "dna:awaits"])["facts"][0]["fact"].clone();
    let fact = state.as_str().unwrap().to_owned();
    follow(said(&["datum", "search"], "dealt_with").replace("<fact>", &fact));
}

/// lists#R894, commands#R583: one text for two is no part of an offer, and a removed view neither.
#[test]
fn a_post_offers_no_text_of_several_and_no_removed_view() {
    let (ada, _) = todo();
    ada.add(&["Dup"]);
    ada.done(&["datum", "add", "Dup"]);
    ada.done(&["view", "add", "old"]);
    ada.done(&["view", "remove", "old"]);
    for (typed, gone) in [
        (&["thread", "post", "todo", "hi", "--awaits", "Dup"][..], "Dup"),
        (&["thread", "post", "todo", "hi", "--view", "old"], "old"),
    ] {
        let told = ada.run(typed);
        assert_eq!(told.help().len(), 2, "{typed:?}: {}", told.out);
        assert!(!told.help().join(" ").contains(gone), "{typed:?}: {}", told.out);
        assert!(told.out.contains(". Besides, "), "commands#R1369: {}", told.out);
    }
}

/// lists#R894: a message is kept as it was typed, also with a line break at its end.
#[test]
fn a_post_that_ends_in_a_line_break_is_offered_whole() {
    let (ada, _) = todo();
    for (at, text) in ["hi\n", "a\nb\n\n", "it's\r\n"].into_iter().enumerate() {
        let told = ada.run(&["thread", "post", "todo", text]);
        let add = told.help().into_iter().find(|one| one.contains("dna:text=")).unwrap();
        let name = format!("Said{at}");
        ada.follow(&add.replace("<name>", &name)).done();
        let said = ada.json(&["fact", "show", &name, "dna:text"]);
        assert!(said.to_string().contains(&json!(text).to_string()), "{text:?}: {said}");
    }
}

fn membership(ada: &Ada, connects: Value) {
    let ask = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": [{ "connects": connects }] });
    ada.done(&["request", &ask.to_string()]);
}

/// lists#R1313: a place ends no earlier than it began.
#[test]
fn what_was_gone_before_it_was_put_on_a_list_was_never_there() {
    let (ada, _) = todo();
    let list = ada.json(&["datum", "show", "todo"])["datum"].clone();
    let tea = ada.add(&["Tea"]);
    ada.done(&["datum", "remove", &tea]);
    membership(&ada, json!({ "member": tea, "set": list }));
    assert_eq!(before(&ada, &[]), Vec::<Value>::new());
    assert_eq!(left(&ada, &[]).len(), 3);
}

/// lists#R1313, store#K60: of those that were merged, none is gone while one is there.
#[test]
fn a_removed_thing_that_was_merged_with_one_that_is_there_is_shown_once() {
    let (ada, [milk, ..]) = todo();
    let cream = ada.add(&["Cream"]);
    ada.done(&["datum", "remove", &milk]);
    assert_eq!(before(&ada, &[]).len(), 1);
    membership(&ada, json!({ "duplicate": milk, "of": cream }));
    assert_eq!(left(&ada, &[]).len(), 3);
    assert_eq!(before(&ada, &[]), Vec::<Value>::new());
    membership(&ada, json!({ "removes": cream }));
    assert_eq!(left(&ada, &[]).len(), 2);
    let rows = before(&ada, &[]);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0]["until"].as_str() > rows[0]["since"].as_str(), "{rows:?}");
}

/// lists#R1313: whichever end is first.
#[test]
fn a_place_that_was_over_before_the_thing_was_removed_ended_by_itself() {
    let (ada, _) = todo();
    let list = ada.json(&["datum", "show", "todo"])["datum"].clone();
    let tea = ada.add(&["Tea"]);
    let days = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": [
        { "key": "from", "content": "2026-01-01" }, { "key": "to", "content": "2026-02-01" },
        { "connects": { "member": tea, "set": list, "starts_at": "#from", "ends_at": "#to" } },
    ] });
    ada.done(&["request", &days.to_string()]);
    ada.done(&["datum", "remove", &tea]);
    let rows = before(&ada, &[]);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0]["until"].as_str().unwrap().starts_with("2026-02-01"), "{rows:?}");
    assert!(rows[0].get("ended_by").is_none(), "{rows:?}");
}
