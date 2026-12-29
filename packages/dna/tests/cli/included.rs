//! Which views include a thing, what was taken out, and the list of views.

use super::{names::Ada, Place};
use serde_json::{json, Value};

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

/// A store with `chat`, and `side` that is a part of it.
fn nested() -> (Ada, String) {
    let ada = Ada::new();
    let side = text(&ada.json(&["view", "add", "side"])["view"]);
    (ada, side)
}

/// The rows of the list of views.
fn rows(ada: &Ada, more: &[&str]) -> Vec<String> {
    let told = ada.done(&[&["view", "list"], more].concat());
    let rows = told.lines().skip(if more.is_empty() { 1 } else { 2 });
    rows.take_while(|line| !line.starts_with("help["))
        .map(str::to_owned)
        .collect()
}

/// views#R1310, lists#R899
#[test]
fn each_view_that_includes_a_thing_is_named_whatever_view_is_in_use() {
    let (ada, side) = nested();
    let chat = text(&ada.json(&["view", "show", "chat"])["view"]);
    let tom = ada.add(&["Tom", "--view", "side"]);
    let show = |view: &str| ada.json(&["datum", "show", &tom, "--view", view]);
    assert!(show("side")["included_in"].is_null(), "it was only recorded there");
    ada.done(&["view", "change", "side", "--include", "Tom"]);
    ada.done(&["view", "change", "chat", "--include", &tom]);
    // In the order in which the views were set up.
    for view in ["chat", "side"] {
        assert_eq!(show(view)["included_in"], json!([chat, side]), "R1310: {view}");
    }
    let told = ada.done(&["datum", "show", &tom]);
    assert!(
        told.contains(&format!("included_in[2]: chat ({chat}),side ({side})")),
        "{told}"
    );
    // A view that has it only through a list names the list, and not what is on it.
    ada.done(&["datum", "add", "Team"]);
    ada.done(&["list", "change", "Team", "--add", &ada.me]);
    ada.done(&["view", "change", "side", "--include", "Team"]);
    let set = ada.json(&["list", "show", "Team"]);
    assert_eq!(set["included_in"], json!([side]), "{set}");
    let deep = ada.done(&["list", "show", "Team", "--depth", "2"]);
    assert!(deep.contains(&format!("included_in: side ({side})")), "{deep}");
    assert!(ada.json(&["datum", "show", &ada.me])["included_in"].is_null());
    assert_eq!(ada.json(&["view", "show", "side"])["included_in"], json!([chat]));
    // A removed view is not named.
    ada.done(&["view", "remove", "side"]);
    assert_eq!(show("chat")["included_in"], json!([chat]));
}

/// views#R1310: 30 at most, with how many there are. As JSON all.
#[test]
fn many_views_that_include_a_thing_are_counted() {
    let place = Place::new();
    let mut store = dna::sqlite::Sqlite::open(&place.store()).unwrap();
    for at in 1..=32 {
        let request = json!({ "do": "new-view", "name": format!("v{at}"), "by": "Ada", "include": ["Ada"] });
        let request: dna::api::Request = serde_json::from_value(request).unwrap();
        dna::api::run(&mut store, &request, 1_800_000_000_000_000 + at).unwrap();
    }
    drop(store);
    let told = place.run_in("v1", &["datum", "show", "Ada"]).done();
    assert!(told.contains("included_in[30]: v1 ("), "{told}");
    assert!(told.contains("included_in_count: 32"), "{told}");
    let told = place.json_in("v1", &["datum", "show", "Ada"]);
    assert_eq!(told["included_in"].as_array().unwrap().len(), 32);
}

/// views#R1311
#[test]
fn the_views_are_a_tree_for_a_person_and_a_table_for_an_agent() {
    let (ada, side) = nested();
    ada.done(&["view", "add", "deep", "--view", "side"]);
    ada.place.run_in("", &["view", "add", "own", "--by", "Ada"]).done();
    // Two views include `deep`, which includes `deeper`.
    ada.done(&["view", "change", "own", "--include", "deep"]);
    ada.done(&["view", "add", "deeper", "--view", "deep"]);
    let plain = |line: &String| line.split_whitespace().next().unwrap().to_owned();
    let level = |line: &String| (line.len() - line.trim_start().len()) / 2;
    let tree = rows(&ada, &["--format", "text"]);
    let told: Vec<(usize, String)> = tree.iter().map(|line| (level(line), plain(line))).collect();
    let is = [
        (1, "chat"),
        (2, "side"),
        (3, "deep"),
        (4, "deeper"),
        (1, "own"),
        (2, "deep"),
        (1, "dna_log:erasures"),
    ];
    assert_eq!(told, is.map(|(level, name)| (level, name.to_owned())), "{tree:#?}");
    assert!(tree[0].ends_with("true") && tree[6].ends_with("true"), "{tree:#?}");

    let table = rows(&ada, &[]);
    assert_eq!(table.len(), 6, "{table:#?}");
    assert!(table[0].ends_with(",chat,\"\",true"), "{table:#?}");
    assert_eq!(table[1], format!("  {side},side,chat,\"\""));
    assert!(table[2].ends_with(",deep,side; own,\"\""), "{table:#?}");
    assert_eq!(table[5], r#"  "dna_log:erasures","dna_log:erasures","",true"#);
    let all = ada.json(&["view", "list"])["views"].clone();
    assert_eq!(all[0]["includes"], json!([side]), "{all}");
    assert_eq!(all[5]["built_in"], true, "store#R1277");
    // The view alone, and `dna` alone, show the same.
    for typed in [&["view"][..], &[]] {
        assert!(ada.done(typed).contains(&table.join("\n")), "{typed:?}");
        assert!(
            ada.done(&[typed, &["--format", "text"]].concat())
                .contains(tree[2].trim_end()),
            "{typed:?}"
        );
    }
    // What was in a view that is gone is at the top, until that one is back.
    let gone = ada.json(&["view", "remove", "side"]);
    let told: Vec<String> = rows(&ada, &["--format", "text"]).iter().map(plain).collect();
    assert_eq!(told[..4], ["chat", "own", "deep", "deeper"]);
    ada.done(&["datum", "remove", gone["removal"].as_str().unwrap()]);
    assert_eq!(rows(&ada, &["--format", "text"]), tree);
}

/// views#R1311: views that include each other are shown too, each gone into once.
#[test]
fn a_circle_of_views_is_shown() {
    let (ada, _) = nested();
    ada.done(&["view", "change", "side", "--include", "chat"]);
    let tree = rows(&ada, &["--format", "text"]);
    let names: Vec<&str> = tree
        .iter()
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(names, ["chat", "side", "chat", "dna_log:erasures"], "{tree:#?}");
}

/// store#R1277, views#R1311: a store without a view shows none.
#[test]
fn a_store_without_a_view_lists_none() {
    let place = Place::new();
    for typed in [&["view", "list"][..], &["view"], &[]] {
        let told = place.run(typed).done();
        assert!(!told.contains("erasures"), "{typed:?}: {told}");
    }
}

/// views#R1312, store#R1198
#[test]
fn what_was_taken_out_stays_out_and_is_said_to_be() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom"]);
    ada.done(&["list", "change", &tom, "--add", "Bag"]);
    ada.done(&["datum", "add", "Team"]);
    ada.done(&["datum", "add", "Crew"]);
    let change = |what: &str| ada.json(&["view", "change", "chat", what, &tom]);
    let out = change("--exclude");
    let back = format!("view change chat --include {tom} --by");
    let told = ada.run(&["datum", "show", "Tom"]);
    let at = text(&out["recorded_at"]);
    assert!(
        told.out.contains(&format!("excluded_by: Ada ({})", ada.me)),
        "{}",
        told.out
    );
    assert!(told.out.contains(&format!("excluded_at: \"{at}\"")), "{}", told.out);
    assert!(told.help()[0].contains(&back), "{}", told.out);
    let told = ada.json(&["list", "show", &tom]);
    assert_eq!(
        (&told["excluded_by"], &told["excluded_at"]),
        (&json!(ada.me), &json!(at)),
        "{told}"
    );
    let fact = ada.json(&["fact", "add", "Tom", "job=nurse"])["keys"]["fact"].clone();
    for typed in [
        &["fact", "add", "Tom", "town=Bern"][..],
        &["fact", "change", fact.as_str().unwrap(), "doctor"],
        &["alias", "add", "Tom", "tommy"],
        &["list", "change", "Team", "--add", "Tom"],
        &["list", "move", &tom, "--from", "Team", "--to", "Crew"],
        &["fact", "remove", &tom, "town"],
    ] {
        let told = ada.run(typed);
        let note = "Tom is not in chat, because Ada took Tom out. This does not bring Tom back";
        assert!(told.out.contains(note), "{typed:?}: {}", told.out);
        assert!(
            told.help().iter().any(|one| one.contains(&back)),
            "{typed:?}: {}",
            told.out
        );
    }
    assert!(!ada.done(&["datum"]).contains(&tom), "store#R1198");
    // In another view nothing took it out.
    ada.place.run_in("", &["view", "add", "own", "--by", "Ada"]).done();
    assert!(!ada
        .done(&["datum", "show", &tom, "--view", "own"])
        .contains("excluded_"));
    change("--include");
    assert!(!ada.done(&["datum", "show", "Tom"]).contains("excluded_"));
}

/// views#R1312: two that were merged are one, so what took out the one took out the other.
#[test]
fn what_was_merged_with_what_was_taken_out_is_out_too() {
    let ada = Ada::new();
    let (tom, thomas) = (ada.add(&["Tom"]), ada.add(&["Thomas"]));
    let merges = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": [
        { "connects": { "duplicate": thomas, "of": tom } },
    ] });
    ada.done(&["request", &merges.to_string()]);
    ada.done(&["view", "change", "chat", "--exclude", &tom]);
    for one in [&tom, &thomas] {
        let told = ada.done(&["datum", "show", one]);
        assert!(told.contains(&format!("excluded_by: Ada ({})", ada.me)), "{told}");
    }
}

/// views#R1180: the first kind that fits.
#[test]
fn what_a_view_includes_has_a_kind() {
    let (ada, side) = nested();
    let tom = ada.add(&["Tom"]);
    let team = ada.add(&["Team"]);
    let fact = text(&ada.json(&["fact", "add", "Tom", "job=nurse"])["keys"]["fact"]);
    let include = |what: &str| ada.done(&["view", "change", "side", "--include", what]);
    for what in [&tom, &team, &fact] {
        include(what);
    }
    ada.done(&["list", "change", "Team", "--add", "Tom"]);
    let kinds = |part: &str, view: &str| {
        let shown = ada.json(&["view", "show", view]);
        let rows = shown[part].as_array().unwrap().iter();
        rows.map(|row| (text(&row["datum"]), text(&row["kind"])))
            .collect::<Vec<_>>()
    };
    let of = |id: &String, kind: &str| (id.clone(), kind.to_owned());
    assert_eq!(kinds("includes", "chat"), [of(&side, "view")]);
    assert_eq!(
        kinds("includes", "side"),
        [of(&tom, "thing"), of(&team, "list"), of(&fact, "saying")]
    );
    ada.done(&["view", "change", "side", "--exclude", "Team"]);
    assert_eq!(kinds("excludes", "side"), [of(&team, "list")]);
    // The first view, and the one of erasures, are built in.
    for (view, is) in [("chat", true), ("side", false), ("dna_log:erasures", true)] {
        let shown = ada.done(&["view", "show", view]);
        assert_eq!(shown.contains("built-in"), is, "{view}: {shown}");
        assert_eq!(
            shown.contains("view change"),
            view != "dna_log:erasures",
            "{view}: {shown}"
        );
    }
}

/// views#R895, commands#R1242: the name of a removed view makes nothing.
#[test]
fn the_name_of_a_removed_view_makes_no_new_datum() {
    let (ada, side) = nested();
    ada.done(&["view", "remove", "side"]);
    let before = ada.last();
    let program = |request: Value| ada.run(&["request", &request.to_string()]);
    for told in [
        ada.run(&["view", "change", "chat", "--include", "side"]),
        ada.run(&["view", "add", "new", "--include", "side"]),
        program(json!({ "do": "change-view", "view": "chat", "include": ["side"], "by": ada.me })),
        program(json!({ "do": "new-view", "name": "new", "include": ["side"], "by": ada.me })),
    ] {
        assert_ne!(told.status, 0);
        assert!(
            told.out.contains("cause: removed-view") && told.out.contains(&side),
            "{}",
            told.out
        );
    }
    assert_eq!(ada.last(), before);
}

/// views#R1177, store#R1214, capture#R1140: the first view of a new store is `general`, and an old one keeps `main`.
#[test]
fn an_old_store_keeps_the_name_of_its_first_view() {
    let new = Place::new();
    assert_eq!(new.json(&["init", "--by", "Ada"])["name"], "general");
    let old = Place::new();
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/form-7.dna");
    std::fs::copy(fixture, old.store()).unwrap();
    let ada = old.json(&["view", "show", "main"])["recording"]["by"].clone();
    let told = old.json_in("main", &["init", "--by", ada.as_str().unwrap()]);
    assert_eq!(told["name"], "main", "{told}");
    let views = old.json(&["view", "list"])["views"].clone();
    let names: Vec<&Value> = views.as_array().unwrap().iter().map(|one| &one["name"]).collect();
    assert_eq!(names, ["main", "mission", "dna_log:erasures"]);
    assert_eq!(views[0]["built_in"], true, "capture#R1141");
    let told = old.run(&["view", "remove", "main", "--by", ada.as_str().unwrap()]);
    assert!(
        told.out.contains("is a built-in view and cannot be removed"),
        "{}",
        told.out
    );
    // `general` is a name like any other there.
    let told = old.run(&["view", "add", "general", "--by", ada.as_str().unwrap()]);
    assert_eq!(told.status, 0, "{}", told.out);
}

/// store#R1294: nobody allows an erasure any more, and what an older DNA recorded so stays.
#[test]
fn nothing_new_is_said_with_may_erase() {
    let old = Place::new();
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/by-0.1.0.dna");
    std::fs::copy(fixture, old.store()).unwrap();
    let shown = old.json(&["view", "show", "chat"]);
    let (chat, by) = (&shown["view"], &shown["recording"]["by"]);
    let ask = |request: Value| old.run(&["request", &request.to_string(), "--format", "json"]);
    let found = |id: usize| {
        let mark = chat.as_str().unwrap().split_once('/').unwrap().0;
        let told = ask(json!({ "do": "get", "ids": [format!("{mark}/{id}")] }));
        serde_json::from_str::<Value>(&told.out).unwrap_or_default()["datums"][0].clone()
    };
    let before = (1..200).map(found).find(|one| one["connects"]["may_erase"].is_array());
    let before = before.expect("0.1.0 let a view allow it")["id"].clone();
    for connects in [
        json!({ "view": chat, "may_erase": by }),
        json!({ "replaces": before, "view": chat }),
        json!({ "follows": before, "view": chat }),
    ] {
        let told = ask(json!({ "do": "capture", "by": by, "view": "chat", "datums": [{ "connects": connects }] }));
        assert_ne!(told.status, 0, "{connects}: {}", told.out);
        assert!(
            told.err.contains("takes-no-fact") && told.err.contains("may_erase"),
            "{}",
            told.err
        );
    }
    // As every part of a view it is taken back by a withdrawal.
    let withdraws = json!({ "connects": { "withdraws": before } });
    let told = ask(json!({ "do": "capture", "by": by, "view": "chat", "datums": [withdraws] }));
    assert_eq!(told.status, 0, "{}", told.err);
}

/// views#R1311: the view of erasures is not counted, in the heading either.
#[test]
fn the_view_of_erasures_is_not_counted() {
    let (ada, _) = nested();
    let views = ada.json(&["view", "list"])["views"].as_array().unwrap().len();
    let told = ada.done(&["view", "list", "--format", "text"]);
    assert!(told.contains("dna_log:erasures"), "{told}");
    assert!(told.starts_with(&format!("views ({}):", views - 1)), "{told}");
}
