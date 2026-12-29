//! `init`, and the commands of a view: who is included since when, one person across views, and what leads there.

use super::{names::Ada, Place, Told, DNA};
use serde_json::{json, Value};
use std::process::Command;

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

fn refused(told: &Told, cause: &str) {
    assert_ne!(told.status, 0, "{}", told.out);
    assert!(told.out.contains(&format!("cause: {cause}")), "{}", told.out);
}

/// The commands that are offered, without the store that each names.
fn help(told: &Told) -> Vec<String> {
    let plain = |one: String| match one.split_once("--store ") {
        Some((before, rest)) => format!("{before}{}", rest.split_once(' ').unwrap().1),
        None => one,
    };
    told.help().into_iter().map(plain).collect()
}

/// The names of the views that are listed.
fn listed(place: &Place) -> Vec<String> {
    let views = place.json(&["view", "list"])["views"].clone();
    let all = views.as_array().unwrap().iter().map(|one| text(&one["name"]));
    all.filter(|name| name != "dna_log:erasures").collect()
}

fn asked(place: &Place, request: &Value) -> Value {
    place.json(&["do", &request.to_string()])
}

/// A store that `init` made, with its view `general` in use.
fn started() -> (Place, String) {
    let place = Place::new();
    let ada = text(&place.json(&["init", "--by", "Ada"])["by"]);
    place.view.set("general").unwrap();
    (place, ada)
}

/// store#R31, reach#R897: a name stands for the same person in every view, whichever is in use, also for a program.
#[test]
fn a_person_of_one_name_is_one_person_in_each_view() {
    let place = Place::new();
    let ada = place.json(&["view", "add", "a", "--by", "Ada"])["by"].clone();
    // No view is in use, and DNA_VIEW can already name the one that is to be made.
    assert_eq!(place.json(&["view", "add", "b", "--by", "Ada"])["by"], ada);
    // Two views are there, and none is in use.
    let c = place.json(&["view", "add", "c", "--by", "Ada"]);
    assert_eq!((&c["by"], &c["new"]), (&ada, &Value::Null), "{c}");
    let told = place.run_in("d", &["view", "add", "d", "--by", "ada"]).done();
    assert!(told.contains(&format!("by: Ada ({})", text(&ada))), "{told}");
    let request = json!({ "do": "new-view", "name": "e", "by": "Ada", "include": ["Ada"] });
    let e = asked(&place, &request);
    assert_eq!((&e["by"], &e["new"]), (&ada, &Value::Null), "{e}");
    // Letter case counts for a program that does not say otherwise.
    let f = asked(
        &place,
        &json!({ "do": "new-view", "name": "f", "by": "ada", "include": ["ada"] }),
    );
    assert_ne!(f["by"], ada);
}

/// store#R31: a store from before can have two of one name. DNA says which, and merges none.
#[test]
fn a_name_of_two_in_two_views_is_refused_with_each() {
    let place = Place::new();
    let ada = place.json(&["view", "add", "a", "--by", "Ada"])["by"].clone();
    let capture = json!({ "do": "capture", "by": ada, "datums": [
        { "key": "ada", "content": "Ada" }, { "key": "view", "content": "b" },
        { "connects": { "typed": "#view", "type": "dna:view" } },
    ] });
    let other = asked(&place, &capture)["keys"]["ada"].clone();
    let told = place.run(&["view", "add", "c", "--by", "Ada"]);
    refused(&told, "several-named");
    let offers = told.help();
    assert_eq!(offers.len(), 2, "{offers:?}");
    assert!(
        offers[0].contains(&text(&ada)) && offers[1].contains(&text(&other)),
        "{offers:?}"
    );
    place.follow(&offers[1], "").done();
    assert_eq!(place.json(&["view", "show", "c"])["recording"]["by"], other);
    // In a view that has one of them, that one is meant.
    assert_eq!(
        place.json(&["view", "add", "d", "--by", "Ada", "--view", "b"])["by"],
        other
    );
}

/// R1179: a new view has nothing, and is a part of the view in use.
#[test]
fn a_new_view_starts_with_nothing_and_is_a_part_of_the_view_in_use() {
    let ada = Ada::new();
    let bo = ada.take_in(&["Bo"]).remove(0);
    let chat = ada.json(&["view", "show", "chat"])["view"].clone();
    let rules = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": [
        { "connects": { "view": chat, "reads": "dna:text", "by_rule": "dna:every" } },
    ] });
    ada.done(&["do", &rules.to_string()]);

    let told = ada.json(&["view", "add", "work"]);
    assert_eq!(told["included_in"], json!([chat]), "R1179: {told}");
    let work = ada.json(&["view", "show", "work"]);
    assert_eq!((&work["includes"], &work["reads"]), (&json!([]), &json!({})), "{work}");
    // It is recorded in itself, and that the other one includes it is recorded there (store#R1274).
    assert_eq!(work["recording"]["view"], told["view"], "{work}");
    let includes = || {
        let shown = ada.json(&["view", "show", "chat"])["includes"].clone();
        let all = shown.as_array().unwrap().iter();
        all.map(|one| text(&one["datum"])).collect::<Vec<_>>()
    };
    assert_eq!(includes(), [bo.clone(), text(&told["view"])]);
    // The command that is offered takes it out again.
    let offers = ada.run(&["view", "add", "night"]);
    let out = offers.help().into_iter().find(|one| one.contains("--exclude")).unwrap();
    assert!(out.contains("view change chat"), "{out}");
    assert_eq!(includes().len(), 3);
    ada.place.follow(&out, &ada.me).done();
    assert_eq!(includes().len(), 2);

    let solo = ada.json(&["view", "add", "solo", "--include", "Ada"]);
    assert_eq!(solo["includes"], json!([ada.me]), "{solo}");
    // Without a view in use it is a part of none, and a view that is not there is refused.
    let alone = ada.place.json_in("", &["view", "add", "alone", "--by", "Ada"]);
    assert!(alone["included_in"].is_null(), "{alone}");
    let told = ada.run(&["view", "add", "more", "--view", "nowhere"]);
    refused(&told, "not-a-view");
}

/// R574: the old form is refused, and offers the same command in the new words.
#[test]
fn view_new_tells_the_new_command() {
    let place = Place::new();
    let told = place.run(&["view", "new", "a b", "--by=Ada", "--include", "Ada"]);
    assert_eq!(told.status, 2);
    assert_eq!(help(&told), ["dna view add 'a b' --by Ada --include Ada"]);
    assert!(!place.store().exists(), "nothing was sent");
    place.follow(&told.help()[0], "").done();
}

/// store#R30, store#R1198, ask#R286: what is taken out is out from then on, and not in an earlier moment.
#[test]
fn what_is_taken_out_is_out_from_then_on() {
    let ada = Ada::new();
    ada.place.run(&["view", "add", "cars", "--by", "Ada"]).done();
    let car = ada.add(&["Car", "color=red", "--view", "cars"]);
    let told = ada.json(&["view", "change", "chat", "--include", &car]);
    assert_eq!(told["included"], json!([car]), "{told}");
    let before = text(&told["point"]);
    let there = |more: &[&str]| {
        let told = ada.json(&[&["datum"][..], more].concat());
        told["datums"].as_array().unwrap().iter().any(|one| one["id"] == *car)
    };
    assert!(there(&[]));

    ada.add(&["Cy"]);
    let told = ada.run(&["view", "change", "chat", "--include", "Cy", "--exclude", "Car"]);
    assert!(
        told.out
            .contains(&format!("excluded[1]{{datum,kind}}:\n  Car ({car}),thing")),
        "{}",
        told.out
    );
    assert!(told.out.contains("stays in the store"), "{}", told.out);
    assert!(!there(&[]));
    let search = |more: &[&str]| ada.done(&[&["datum", "search", "Car"][..], more].concat());
    assert!(!search(&[]).contains(&car));
    assert!(search(&["--recorded-by", &before]).contains(&car));
    assert!(search(&["--all"]).contains(&car));

    // It is undone by the command that was offered.
    let back = told.help().into_iter().find(|one| one.contains("--include")).unwrap();
    ada.place.follow(&back, &ada.me).done();
    assert!(there(&[]));
}

/// store#R32, reach#R896: all of a change happens or nothing.
#[test]
fn a_change_of_a_view_happens_as_a_whole() {
    let ada = Ada::new();
    ada.take_in(&["Bo"]);
    ada.add(&["Cy"]);
    ada.place.run(&["view", "add", "other", "--by", "Ada"]).done();
    ada.add(&["Zoe", "--view", "other"]);
    let count = || {
        let shown = ada.json(&["view", "show", "chat"]);
        shown["includes"].as_array().unwrap().len() + shown["excludes"].as_array().unwrap().len()
    };
    let change = |more: &[&str]| ada.run(&[&["view", "change", "chat"], more].concat());
    refused(&change(&["--include", "Cy", "--exclude", "Nobody"]), "not-named");
    refused(&change(&["--include", "Cy", "--exclude", "Zoe"]), "not-in-view");
    refused(&change(&["--include", "Cy", "--include", "Bo"]), "already-there");
    assert_eq!(count(), 1);
    assert_eq!(change(&[]).status, 2);
    // Everything that is in it can be taken out, also who acts.
    change(&["--exclude", "Bo", "--exclude", "Ada"]).done();
    assert_eq!(count(), 2);
}

/// R1180: what it includes and takes out since when, and with `--history` what it did before.
#[test]
fn a_view_is_shown() {
    let ada = Ada::new();
    let shown = ada.done(&["view", "show", "chat"]);
    for part in ["includes", "excludes", "--history", "reads"] {
        assert!(!shown.contains(part), "{shown}");
    }
    ada.take_in(&["Bo"]);
    let shown = ada.done(&["view", "show", "chat"]);
    assert!(
        shown.contains("includes[1]{datum,kind,since,by}:") && !shown.contains("--history"),
        "{shown}"
    );
    ada.done(&["view", "change", "chat", "--exclude", "Bo"]);
    let told = ada.run(&["view", "show", "chat"]);
    assert_eq!(help(&told)[0], "dna view show chat --history");
    assert!(told.out.contains("excludes[1]{datum,kind,since,by}:"), "{}", told.out);
    assert!(!told.out.contains("includes["), "{}", told.out);
    let shown = ada.place.follow(&told.help()[0], &ada.me).done();
    assert!(
        shown.contains("before[1]{datum,kind,was,since,by,until,ended_by}:") && shown.contains("thing,included,"),
        "{shown}"
    );
    // It needs no view in use, also with several views.
    ada.done(&["view", "add", "work"]);
    for told in [
        ada.place.run_in("", &["view", "show", "work"]),
        ada.place.run_in("nothing", &["view", "show", "work"]),
    ] {
        assert!(told.done().contains("view: work ("));
    }
}

/// R883: some commands ignore a `DNA_VIEW` that the store does not hold, and every other one refuses it.
#[test]
fn a_wrong_view_of_the_environment_is_ignored_or_refused() {
    let ada = Ada::new();
    ada.done(&["view", "add", "work"]);
    let milk = ada.add(&["Milk"]);
    ada.add(&["Bo"]);
    let fact = ada.json(&["fact", "add", &milk, "size=small"])["keys"]["fact"].clone();
    let (milk, fact, me) = (milk.as_str(), fact.as_str().unwrap(), ada.me.as_str());
    let copy = ada.place.folder.path().join("copy.dna");
    for typed in [
        &[][..],
        &["view"],
        &["view", "list"],
        &["view", "show", "work"],
        &["view", "change", "work", "--include", "Bo", "--by", me],
        &["init", "--by", me],
        &["do", r#"{"do":"views"}"#],
        &["open", "--no-browser"],
        &["docs"],
        &["skill"],
        &["store"],
        &["store", "show"],
        &["store", "check"],
        &["service"],
        &["service", "status"],
    ] {
        let told = ada.place.run_in("nothing", typed).done();
        let looks_at_it = !typed
            .first()
            .is_some_and(|one| ["do", "open", "docs", "skill", "service"].contains(one));
        let says = told.contains("note: \"DNA_VIEW names \\\"nothing\\\", which is no view of this store\"");
        assert_eq!(says, looks_at_it, "{typed:?}: {told}");
        assert_eq!(
            told.contains("  unset DNA_VIEW\n"),
            looks_at_it,
            "R583: {typed:?}: {told}"
        );
    }
    ada.place
        .run_in("nothing", &["store", "copy", copy.to_str().unwrap(), "--by", me])
        .done();
    for typed in [["change", "list"], ["change", "recent"]] {
        ada.place.run(&typed).done();
    }
    for typed in [
        &["datum"][..],
        &["fact"],
        &["set"],
        &["change"],
        &["alias"],
        &["change", "list"],
        &["change", "recent"],
        &["change", "list", "--follow"],
        &["inbox", "--by", me],
        &["view", "add", "new", "--by", me],
        &["datum", "show", milk],
        &["datum", "show", milk, "--all"],
        &["datum", "search", "Milk"],
        &["datum", "add", "Tea", "--by", me],
        &["datum", "remove", milk, "--by", me],
        &["datum", "erase", milk, "--by", me],
        &["alias", "list"],
        &["alias", "show", "m"],
        &["alias", "add", milk, "m", "--by", me],
        &["alias", "change", "m", "n", "--by", me],
        &["alias", "remove", "m", "--by", me],
        &["set", "show", milk],
        &["set", "add", milk, milk, "--by", me],
        &["set", "move", milk, "--from", milk, "--to", milk, "--by", me],
        &["fact", "show", milk],
        &["fact", "add", milk, "a=b", "--by", me],
        &["fact", "change", fact, "big", "--by", me],
        &["fact", "correct", fact, "big", "--by", me],
        &["fact", "remove", fact, "--by", me],
    ] {
        let told = ada.place.run_in("nothing", typed);
        assert!(
            told.status == 1 && format!("{}{}", told.out, told.err).contains("not-a-view"),
            "{typed:?}"
        );
        let says = "\\\"nothing\\\" does not exist, and DNA_VIEW names it as the view to use";
        assert!(
            format!("{}{}", told.out, told.err).contains(says),
            "{typed:?}: {}{}",
            told.out,
            told.err
        );
    }
    // It is recorded in the view that it removes (R1181).
    ada.place
        .run_in("nothing", &["view", "remove", "work", "--by", me])
        .done();
}

/// R1181, ask#R1147: a removed view is listed no more, and comes back.
#[test]
fn a_view_is_removed_and_brought_back() {
    let (place, ada) = started();
    let side = text(&place.json(&["view", "add", "side", "--by", "Ada"])["view"]);
    refused(
        &place.run_in("side", &["view", "remove", "side", "--by", "Ada"]),
        "view-in-use",
    );
    // Who acts is looked for as in any other command.
    refused(&place.run(&["view", "remove", "side", "--by", "Zed"]), "not-named");
    // The name of a view is read exactly as it is typed.
    refused(&place.run(&["view", "remove", "Side", "--by", "Ada"]), "not-a-view");
    let told = place.run(&["view", "remove", "side", "--by", "Ada"]);
    assert!(told.out.contains("removed: side ("), "{}", told.out);
    // It is recorded in the view that it removes.
    let shown = asked(&place, &json!({ "do": "view", "view": side }));
    let removal = asked(
        &place,
        &json!({ "do": "get", "ids": [shown["removed_by"][0]], "view": "general" }),
    );
    assert_eq!(
        removal["datums"][0]["recording"]["view"], *side,
        "store#R1200: {removal}"
    );
    assert!(!listed(&place).contains(&"side".into()));
    let gone = place.run(&["datum", "--view", "side"]);
    refused(&gone, "removed-view");
    let shown = place.follow(&gone.help()[1], "Ada");
    assert!(shown.out.contains("became: removed"), "{}", shown.out);
    // Its name still tells which one is meant (R1180).
    let shown = place.run(&["view", "show", "side"]);
    assert!(shown.out.contains("became: removed"), "{}", shown.out);
    // The name stays taken.
    refused(&place.run(&["view", "add", "side", "--by", "Ada"]), "name-in-use");
    // What brings it back names no view, and no view has to be in use.
    let back = told.help()[0].clone();
    assert!(back.contains(" datum remove ") && !back.contains("--view"), "{back}");
    place.follow(&back, &ada).done();
    assert!(listed(&place).contains(&"side".into()));
}

/// R1177: `init` makes the first view and its person, once.
#[test]
fn a_view_that_was_made_by_hand_is_listed_and_can_be_removed() {
    let (place, ada) = started();
    let odd = json!({ "do": "capture", "by": ada, "datums": [
        { "key": "odd", "content": "odd" }, { "connects": { "typed": "#odd", "type": "dna:view" } },
    ] });
    let odd = text(&asked(&place, &odd)["keys"]["odd"]);
    let list = place.run(&["view", "list"]).done();
    assert!(list.contains("odd") && list.contains("general"), "{list}");
    let shown = place.run(&["view", "show", "odd"]);
    for one in shown.help() {
        place.follow(&one, "Ada").done();
    }
    let used = place
        .run(&["view", "remove", "odd", "--by", "Ada", "--view", "odd"])
        .done();
    assert!(used.contains("removed: odd"), "{used}");
    place
        .follow(&place.run(&["view", "show", "odd"]).help()[0], "Ada")
        .done();
    let removed = place.json(&["view", "remove", "odd", "--by", "Ada"]);
    assert!(!listed(&place).contains(&"odd".into()));
    place.run(&["view", "show", &odd]).done();
    refused(&place.run(&["view", "remove", "odd", "--by", "Ada"]), "removed-view");
    place
        .run(&["datum", "remove", &text(&removed["removal"]), "--by", "Ada"])
        .done();
    assert!(listed(&place).contains(&"odd".into()));
}

/// R1180: what `view show` offers works as it stands, whatever view is in use, or is not offered.
#[test]
fn what_is_offered_for_a_view_works_whatever_view_is_in_use() {
    let (place, ada) = started();
    for name in ["team", "gone"] {
        place.run(&["view", "add", name, "--by", "Ada"]).done();
    }
    let gone = text(&place.json(&["view", "show", "gone"])["view"]);
    let made = json!({ "do": "capture", "by": ada, "datums": [
        { "key": "old", "content": "old" }, { "connects": { "typed": "#old", "type": "dna:view" } },
    ] });
    let old = asked(&place, &made)["keys"]["old"].clone();
    // One that was replaced is not removed, so that is not offered.
    let replaced = json!({ "do": "capture", "by": ada, "view": "general", "datums": [
        { "content": "new", "connects": { "replaces": old } },
    ] });
    asked(&place, &replaced);
    let asked = [
        ("general", "general", "view change general"),
        ("team", "general", "view change general"),
        ("team", "team", "view change team"),
        ("", "team", "view change team"),
        ("general", &gone, "datum remove"),
        ("gone", "gone", "datum remove"),
        ("", &gone, "datum remove"),
    ];
    for (at, (used, shown, offers)) in asked.into_iter().enumerate() {
        if offers == "datum remove" {
            place.run(&["view", "remove", "gone", "--by", "Ada"]).done();
        }
        let told = place.run_in(used, &["view", "show", shown]);
        let is_offered = told.help().iter().any(|one| one.contains(offers));
        assert!(is_offered, "{used}, {shown}: {}", told.out);
        let new = format!("new-{at}");
        place
            .run(&["datum", "add", &new, "--by", "Ada", "--view", "general"])
            .done();
        for one in told.help() {
            place.follow_in(used, &one.replace("<datum>", &new), &ada).done();
        }
    }
    let told = place.run_in("team", &["view", "remove", "team", "--by", &ada]);
    refused(&told, "view-in-use");
    assert!(help(&told)[0].contains("--view team"), "R1181: {}", told.out);
    place.follow_in("team", &told.help()[0], "").done();
    assert!(!listed(&place).contains(&"team".into()));
}

#[test]
fn init_makes_the_first_view_and_says_how_to_go_on() {
    let place = Place::new();
    let told = place.run(&["init"]);
    assert_eq!(told.status, 2);
    assert_eq!(help(&told), ["dna init --by <you>"]);
    assert!(!place.store().exists(), "nothing was made");

    let first = place.run(&["init", "--by", "Ada"]);
    let again = place.run(&["init", "--by", "ada"]);
    assert_eq!(first.out.lines().next(), Some("store: ~/a.dna"), "{}", first.out);
    assert!(
        first.out.contains("view: general (") && first.out.contains("by: Ada ("),
        "{}",
        first.out
    );
    assert_eq!(first.out.replace("Ada", "ada"), again.out.replace("Ada", "ada"));
    assert_eq!(listed(&place).len(), 1);
    let offers = first.help();
    assert_eq!(offers[..2], ["export DNA_VIEW=general", "export DNA_BY=Ada"]);
    for offered in &offers {
        place.follow(offered, "Ada").done();
    }
    let shown = place.json(&["view", "show", "general"]);
    assert_eq!(
        shown["includes"],
        json!([]),
        "Ada is in it, because that was recorded there: {shown}"
    );

    // Somebody whom the store does not hold is added by the command that is offered.
    let told = place.run(&["init", "--by", "Zoe"]);
    refused(&told, "not-named");
    place.follow(&told.help()[0], "Ada").done();
    place.run(&["init", "--by", "Zoe"]).done();
}

/// R1184: in a store without a view, each command that needs one leads to `init`, and so do those that show nothing yet.
#[test]
fn a_store_without_a_view_leads_to_init() {
    let place = Place::new();
    const INIT: &str = "dna init --by <you>";
    let told = place.run(&["datum", "add", "milk"]);
    assert_eq!(told.status, 2);
    assert!(told.out.contains("--by") && told.out.contains("DNA_BY"), "{}", told.out);
    assert_eq!(help(&told)[0], INIT);
    assert!(!place.store().exists(), "nothing was made to find that out");
    for typed in [&[][..], &["view"], &["view", "list"], &["datum"], &["alias"]] {
        let told = place.run(typed);
        assert_eq!(told.status, 0, "{typed:?}: {}", told.out);
        assert!(help(&told).contains(&INIT.into()), "{typed:?}: {}", told.out);
    }
    for typed in [
        &["datum", "add", "milk", "--by", "Ada"][..],
        &["datum", "search", "milk"],
        &["datum", "show", "milk"],
        &["fact", "add", "x", "a=1", "--by", "Ada"],
        &["fact", "show", "x"],
        &["set", "show", "x"],
        &["alias", "list"],
        &["inbox", "--by", "Ada"],
        &["datum", "add", "milk", "--by", "Ada", "--view", "general"],
        &["view", "show", "general"],
        &["view", "change", "general", "--include", "Bo", "--by", "Ada"],
    ] {
        let told = place.run(typed);
        assert_eq!(told.status, 1, "{typed:?}: {}", told.out);
        assert!(
            told.out.contains("the store has no view yet"),
            "{typed:?}: {}",
            told.out
        );
        assert_eq!(help(&told)[0], INIT, "{typed:?}");
    }
    place.run(&["init", "--by", "Ada"]).done();
    // With a view there, only who acts is missing.
    let told = place.run(&["datum", "add", "milk"]);
    assert_eq!(help(&told), ["dna datum add --help"], "{}", told.out);
}

/// store#R1214, R883: no view is used that is not named, also when the store has only one.
#[test]
fn the_only_view_is_named_too() {
    let (place, _) = started();
    let milk = place.json(&["datum", "add", "Milk", "price=2", "--by", "Ada"]);
    let milk = text(&milk["ids"][0]);
    place.run(&["alias", "add", "Milk", "m", "--by", "Ada"]).done();
    let before = place.json(&["store", "show"]);
    for typed in [
        &["datum", "add", "Tea", "--by", "Ada"][..],
        &["fact", "change", "Milk", "price=3", "--by", "Ada"],
        &["alias", "add", "Milk", "n", "--by", "Ada"],
        &["set", "add", "m", "--name", "Oat milk", "--by", "Ada"],
        &["fact", "show", "m"],
        &["set", "show", "m"],
        &["inbox", "--by", "Ada"],
        &["datum", "show", "m", "--history"],
        &["datum", "search", "oat"],
        &["datum", "remove", "Milk", "--by", "Ada"],
        &["datum", "erase", "Milk", "--by", "Ada", "--yes"],
    ] {
        let told = place.run_in("", typed);
        refused(&told, "no-view");
        assert!(told.out.contains("views[1]: general"), "R1183: {}", told.out);
        let offers = help(&told);
        assert_eq!(offers[0], "export DNA_VIEW=general", "R1183");
        assert!(
            offers[1].ends_with("--view general") && !offers[1].contains("--yes"),
            "R1183: {offers:?}"
        );
        assert_eq!(offers[2], "dna view list", "R1183");
    }
    assert_eq!(place.json(&["store", "show"]), before, "nothing was recorded");
    let told = place.run(&["datum", "remove", "Milk", "--by", "Ada"]);
    assert!(told.out.contains(&milk), "{}", told.out);
    place.follow_in("general", &told.help()[0], "Ada").done();
}

/// R1182: what anybody recorded can be read without a view.
#[test]
fn all_needs_no_view() {
    let ada = Ada::new();
    ada.done(&["view", "add", "side", "--include", "Zed", "--by", "Zed"]);
    ada.done(&["datum", "add", "Car", "color=red", "--alias", "my-car"]);
    ada.done(&["set", "add", "Car", "--name", "Wheel"]);
    let place = &ada.place;
    for typed in [
        &["datum", "search", "car"][..],
        &["datum", "show", "Car"],
        &["datum", "show", "my-car", "--history"],
        &["fact", "show", "Car"],
        &["fact", "show", "Car", "color", "--history"],
        &["set", "show", "my-car"],
        &["set", "show", "my-car", "--depth", "2"],
        &["alias", "list"],
        &["inbox", "--by", &ada.me],
    ] {
        // Aliases are listed of a view, and an inbox is of one.
        if !["inbox", "alias"].contains(&typed[0]) {
            let told = place.run_in("", &[typed, &["--all"]].concat());
            assert_eq!(told.status, 0, "{typed:?}: {}", told.out);
            for offered in told.help() {
                let offered = offered.replace("<view>", "chat");
                let told = place.follow(&offered, &ada.me);
                assert_eq!(told.status, 0, "{offered}: {}", told.out);
            }
        }
        refused(&place.run_in("", typed), "no-view");
    }
}

/// R1102, R880: a view can always say what it includes, also when that was named in another view.
#[test]
fn a_view_says_what_it_includes_that_was_named_elsewhere() {
    let ada = Ada::new();
    let zoe = ada.add(&["Zoe", "--alias", "zed"]);
    ada.place
        .run(&["view", "add", "hers", "--by", "Ada", "--include", &zoe])
        .done();
    let shown = ada.done(&["view", "show", "hers"]);
    assert_eq!(shown.matches(&format!("Zoe ({zoe})")).count(), 1, "{shown}");
    let run = |typed: &[&str]| ada.place.run_in("hers", typed);
    let told = run(&["datum", "add", "tea", "--by", "Zoe"]).done();
    assert!(told.contains("tea"), "{told}");
    // What says something of what is in the view is seen there, wherever it was recorded (store#K66).
    assert!(run(&["fact", "show", "zed"]).done().contains("Zoe,"));
}

/// store#R30: one datum can include several, and somebody can be included twice. Excluding one leaves the others.
#[test]
fn excluding_one_leaves_what_was_included_beside_it() {
    let ada = Ada::new();
    ada.place.run(&["view", "add", "other", "--by", "Ada"]).done();
    let (bo, cy) = (ada.add(&["Bo", "--view", "other"]), ada.add(&["Cy", "--view", "other"]));
    let chat = ada.json(&["view", "list"])["views"][0]["id"].clone();
    for both in [json!([bo, cy]), json!([bo])] {
        let part = json!({ "connects": { "view": chat, "includes": both } });
        let request = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": [part] });
        ada.done(&["do", &request.to_string()]);
    }
    let told = ada.json(&["view", "change", "chat", "--exclude", "Bo"]);
    assert_eq!(told["includes"], json!([cy]), "{told}");
    let shown = ada.json(&["view", "show", "chat"]);
    assert_eq!(shown["includes"].as_array().unwrap().len(), 1, "{shown}");
    assert_eq!(shown["excludes"][0]["datum"], *bo, "{shown}");
}

const WHICH_VIEW: &str = "say which view to use: set DNA_VIEW, or give --view";

/// R1183, R1179: a new view says how to go on in it, and a command that names none says which there are.
#[test]
fn a_new_view_says_how_to_choose_it() {
    let place = Place::new();
    let first = place.run(&["view", "add", "a b", "--by", "Ada"]);
    assert_eq!(first.help()[0], "export DNA_VIEW='a b'", "{}", first.out);
    let third = place.run_in("a b", &["view", "add", "third", "--by", "Ada"]);
    assert_eq!(third.help()[0], "export DNA_VIEW=third", "{}", third.out);
    // The name of the new one counts as not set.
    let own = place.run_in("own", &["view", "add", "own", "--by", "Ada", "--include", "Ada"]);
    assert!(own.status == 0 && !own.out.contains("included_in"), "{}", own.out);

    let told = place.run(&["datum", "add", "Tea", "price=2", "--by", "Ada"]);
    refused(&told, "no-view");
    assert!(told.out.contains(WHICH_VIEW), "{}", told.out);
}

/// R1183: up to three views are all named, and what is offered can be used as it stands.
#[test]
fn two_or_three_views_are_all_named() {
    let place = Place::new();
    place.run(&["view", "add", "a b", "--by", "Ada"]).done();
    place.run(&["view", "add", "work", "--by", "Bo"]).done();
    for typed in [
        &["fact", "show", "Tea"][..],
        &["datum", "add", "Tea", "price=2", "--by", "bo"],
        &["datum", "add", "Tea", "--by", "Zed"],
    ] {
        let told = place.run(typed);
        refused(&told, "no-view");
        assert!(told.out.contains(WHICH_VIEW), "{}", told.out);
        assert!(told.out.contains("views[2]: a b,work"), "{}", told.out);
        // DNA never picks one of them.
        let offers = told.help();
        assert_eq!(offers[0], "export DNA_VIEW=<view>", "{}", told.out);
        assert!(offers[1].contains("--view <view>"), "{offers:?}");
        assert!(offers[2].ends_with("view list"), "{offers:?}");
    }
    let added = place.run(&["datum", "add", "Tea", "price=2", "--by", "Bo"]);
    place
        .follow_in("work", &added.help()[1].replace("<view>", "work"), "Bo")
        .done();
    place.run(&["view", "add", "third", "--by", "Ada"]).done();
    let told = place.run(&["fact", "show", "Tea"]);
    assert!(told.out.contains("views[3]: a b,work,third"), "{}", told.out);
    assert_eq!(told.help().len(), 3, "{}", told.out);
}

/// R1183: with more views than three, the refusal names three and stays as short, however many there are.
#[test]
fn many_views_are_not_all_named() {
    let place = Place::new();
    let view = |at: usize| json!({ "do": "new-view", "name": format!("v{at}"), "by": "Ada" });
    made(&place, (1..=50).map(view));
    for typed in [
        &["set", "add", "Tea", "--name", "Oat", "--by", "Ada"][..],
        &["set", "add", "Tea", "--name", "Oat", "--by", "Zed"],
        &["fact", "show", "Tea"],
    ] {
        let told = place.run(typed);
        refused(&told, "no-view");
        assert!(told.out.contains(WHICH_VIEW), "{}", told.out);
        assert!(
            told.out.contains("views_count: 50\nnewest[3]: v50,v49,v48"),
            "{}",
            told.out
        );
        assert!(told.out.lines().count() <= 10, "{}", told.out);
        let offers = told.help();
        assert_eq!(offers[0], "export DNA_VIEW=<view>", "{}", told.out);
        assert!(offers[1].ends_with("--view <view>"), "{}", told.out);
        assert!(offers[2].ends_with("view list"), "{}", told.out);
    }
    // The answer for programs says the same.
    let told = place.run(&["fact", "show", "Tea", "--format", "json"]);
    let told: Value = serde_json::from_str(&told.err).unwrap();
    assert_eq!(told["newest"], json!(["v50", "v49", "v48"]), "{told}");
    assert_eq!(told["views_count"], 50, "{told}");

    // A list of views stops, says how many there are, and offers all of them.
    for typed in [&["view", "list"][..], &["view"], &[]] {
        let list = place.run(typed).done();
        assert!(list.contains("views_count: 50\nviews[31]"), "{list}");
        assert!(list.contains("view list --full"), "{list}");
    }
    let all = place.run(&["view", "list", "--full"]).done();
    assert!(all.contains("views[51]") && !all.contains("views_count"), "{all}");
    let all = place.json(&["view", "list"]);
    assert_eq!(all["views"].as_array().unwrap().len(), 51, "and the one of erasures");
}

/// R1179: the name of a removed view stays taken, and the refusal offers to bring that view back.
#[test]
fn a_name_of_a_removed_view_offers_that_view_again() {
    let (place, _) = started();
    place.run(&["view", "add", "work", "--by", "Ada"]).done();
    place.run(&["view", "remove", "work", "--by", "Ada"]).done();
    let request = json!({ "do": "new-view", "name": "work", "by": "Ada", "include": ["Ada"] });
    let program = place.run(&["do", &request.to_string()]);
    refused(&program, "name-in-use");
    assert!(program.out.contains("when it was removed"), "{}", program.out);
    // Anybody can bring it back, but somebody who is new is not there yet.
    let bo = place.run(&["view", "add", "work", "--by", "Bo"]);
    assert!(bo.help()[0].contains("--by <your-identity>"), "{}", bo.out);
    let told = place.run(&["view", "add", "work", "--by", "Ada"]);
    refused(&told, "name-in-use");
    assert!(told.out.contains("was removed"), "{}", told.out);
    place.follow(&told.help()[0], "Ada").done();
    assert!(listed(&place).contains(&"work".into()));
}

/// R1178: the answers of the commands of a view call the time of a recording `recorded_at`, also as JSON.
#[test]
fn the_time_of_a_view_is_recorded_at() {
    let ada = Ada::new();
    ada.done(&["view", "add", "side"]);
    ada.add(&["Bo"]);
    ada.add(&["Cy"]);
    for typed in [
        &["view", "change", "chat", "--include", "Bo"][..],
        &["view", "show", "chat"],
        &["view", "remove", "side"],
    ] {
        let told = ada.done(typed);
        assert_eq!(told.matches("\nrecorded_at: ").count(), 1, "{told}");
        assert!(!told.contains("\nat: "), "{told}");
    }
    let shown = ada.json(&["view", "show", "chat"]);
    assert!(shown["recording"]["recorded_at"].is_string(), "{shown}");
    let told = ada.json(&["view", "change", "chat", "--include", "Cy"]);
    assert!(told["recorded_at"].is_string() && told["at"].is_null(), "{told}");
}

/// store#R25, R30, R31, reach#R897: an alias stands for the same person as their name, with no view in use too.
#[test]
fn an_alias_makes_no_second_person() {
    let (place, ada) = started();
    place.run(&["alias", "add", "Ada", "boss", "--by", "Ada"]).done();
    for (typed, name, view) in [("boss", "b", "general"), ("Boss", "c", ""), ("boss", "d", "b")] {
        let made = place.json_in(view, &["view", "add", name, "--by", "Ada", "--include", typed]);
        assert_eq!(made["includes"], json!([ada]), "{made}");
    }
    let by = place.json(&["view", "add", "e", "--by", "boss", "--include", "boss"]);
    assert_eq!((&by["by"], &by["includes"]), (&json!(ada), &json!([ada])), "{by}");
    let request = json!({ "do": "new-view", "name": "f", "by": "boss", "include": ["boss"] });
    assert_eq!(asked(&place, &request)["by"], ada);

    // An alias of two is not clear without a view that has only one of them.
    let zed = text(&place.json_in("", &["view", "add", "g", "--by", "Zed"])["by"]);
    place
        .run_in("g", &["alias", "add", "Zed", "boss", "--by", "Zed"])
        .done();
    assert_eq!(place.json_in("g", &["view", "add", "h", "--by", "boss"])["by"], zed);
    let told = place.run_in("", &["view", "add", "i", "--by", "Ada", "--include", "boss"]);
    refused(&told, "several-named");
    assert!(told.out.contains(&ada) && told.out.contains(&zed), "{}", told.out);
    let request = json!({ "do": "new-view", "name": "i", "by": "boss", "include": ["boss"] });
    let told = place.run(&["do", &request.to_string()]);
    refused(&told, "several-named");
    assert!(told.out.contains(&ada) && told.out.contains(&zed), "{}", told.out);
}

/// A store that is made in this process, since that is much quicker for many views or people.
fn made(place: &Place, requests: impl Iterator<Item = Value>) -> Value {
    let mut store = dna::sqlite::Sqlite::open(&place.store()).unwrap();
    let mut last = Value::Null;
    for (request, at) in requests.zip(1..) {
        let read: dna::api::Request = serde_json::from_value(request).unwrap();
        last = dna::api::run(&mut store, &read, 1_800_000_000_000_000 + at).unwrap();
    }
    last
}

/// reach#R1177, R1183: a name is found with one question, however many views or people there are.
#[test]
fn many_views_and_many_people_are_read_at_once() {
    let place = Place::new();
    let view = |at: usize| json!({ "do": "new-view", "name": format!("v{at}"), "by": format!("P{at}"), "include": [format!("P{at}")] });
    made(&place, (1..=300).map(view));
    let since = std::time::Instant::now();
    let told = place.run(&["init", "--by", "P299"]).done();
    assert!(
        told.contains("views_count: 300") && told.contains("by: P299 ("),
        "{told}"
    );
    assert!(since.elapsed().as_secs() < 5, "{:?}", since.elapsed());

    let place = Place::new();
    let people: Vec<String> = (1..=1000).map(|at| format!("P{at}")).collect();
    let one = |request: Value| made(&place, [request].into_iter());
    let by = one(json!({ "do": "new-view", "name": "big", "by": "P1", "include": ["P1"] }))["by"].clone();
    let others: Vec<Value> = people[1..].iter().map(|name| json!({ "content": name })).collect();
    let others = one(json!({ "do": "capture", "by": by, "view": "big", "datums": others }))["ids"].clone();
    one(json!({ "do": "change-view", "view": "big", "by": by, "include": others }));
    let since = std::time::Instant::now();
    place.view.set("big").unwrap();
    place.run(&["datum", "add", "Tea", "--by", "P500"]).done();
    let excluded: Vec<&str> = people[100..110].iter().flat_map(|one| ["--exclude", one]).collect();
    place
        .run(&[&["view", "change", "big", "--by", "P1"][..], &excluded].concat())
        .done();
    assert!(since.elapsed().as_secs() < 10, "{:?}", since.elapsed());
}

/// reach#R1185: a removed view is said to be removed wherever it is named, with what brings it back.
#[test]
fn a_removed_view_is_said_to_be_removed() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let work = text(&place.json(&["view", "add", "work", "--by", "Ada"])["view"]);
    place
        .run(&["view", "remove", "work", "--by", "Ada", "--view", "general"])
        .done();
    for view in ["work", work.as_str()] {
        for typed in [
            &["view", "change", view, "--include", "Bo", "--by", "Ada"][..],
            &["datum", "add", "Tea", "--by", "Ada", "--view", view],
            &["alias", "add", "Ada", "boss", "--by", "Ada", "--view", view],
        ] {
            let told = place.run(typed);
            refused(&told, "removed-view");
            assert!(told.out.contains("was removed"), "{typed:?} {}", told.out);
            let first = &told.help()[0];
            assert!(
                first.contains(" datum remove ") && first.contains("--by Ada"),
                "{typed:?} {}",
                told.out
            );
        }
    }
    let told = place.run(&["datum", "search", "x", "--view", "work"]);
    refused(&told, "removed-view");
    let first = &told.help()[0];
    assert!(first.contains("<your-identity>"), "{}", told.out);
    place.follow(first, "Ada").done();
    assert!(listed(&place).contains(&"work".into()));
}

/// store#R31, reach#R895: a name of several offers a change of a view for each of them.
#[test]
fn a_change_with_a_name_of_several_offers_each() {
    let (place, ada) = started();
    place.run_in("", &["view", "add", "two", "--by", "Zed"]).done();
    let other = text(&place.json_in("two", &["datum", "add", "Ada", "--by", "Zed"])["datum"]);
    place.run_in("", &["view", "add", "three", "--by", "Zed"]).done();
    // What the view that changes has is meant before all else, and that has neither.
    let told = place.run(&["view", "change", "three", "--include", "Ada", "--by", &ada]);
    refused(&told, "several-named");
    let offers = told.help();
    let is_change = |one: &&String| one.contains("view change three --include");
    let changes: Vec<&String> = offers.iter().filter(is_change).collect();
    assert_eq!(changes.len(), 2, "{}", told.out);
    assert!(changes.iter().any(|one| one.contains(&other)), "{}", told.out);
    place.follow(changes[1], &ada).done();
}

/// store#R25, reach#R1177: an empty text names no view and nobody.
#[test]
fn an_empty_name_is_refused() {
    let place = Place::new();
    for by in ["", "  "] {
        let told = place.run(&["init", "--by", by]);
        assert_eq!(told.status, 2, "{}", told.out);
        assert_eq!(help(&told), ["dna init --by <you>"], "{}", told.out);
        assert!(!place.store().exists(), "nothing was made");
    }
    place.run(&["init", "--by", "Ada"]).done();
    for name in ["", "  "] {
        refused(&place.run(&["view", "add", name, "--by", "Ada"]), "not-a-name");
        let request = json!({ "do": "new-view", "name": name, "by": "Ada", "include": ["Ada"] });
        refused(&place.run(&["do", &request.to_string()]), "not-a-name");
    }
    assert_eq!(
        asked(&place, &json!({ "do": "views" }))["views"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

/// reach#R1049: with several views, `dna datum` offers nothing that would be refused for want of a view.
#[test]
fn the_datums_of_several_views_offer_a_view() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place.run(&["view", "add", "work", "--by", "Ada"]).done();
    let told = place.run(&["datum"]);
    let offers = told.help();
    let adds: Vec<&String> = offers.iter().filter(|one| one.contains("datum add")).collect();
    assert!(adds.len() == 1 && adds[0].contains("--view <view>"), "{offers:?}");
    for one in &offers {
        let told = place.follow(one, "Ada");
        assert_eq!(told.status, 0, "{one}: {}", told.out);
    }
}

/// reach#R1177: a person who is included is told, whatever else has their name, and two of one name are not guessed at.
#[test]
fn init_again_finds_who_is_there() {
    let (place, ada) = started();
    place.run_in("", &["view", "add", "other", "--by", "Bo"]).done();
    let other = text(&place.json_in("other", &["datum", "add", "Ada", "--by", "Bo"])["datum"]);
    // The view that is asked about comes first, and then the whole store.
    let again = place.run(&["init", "--by", "Ada"]).done();
    assert!(
        again.contains("view: general (") && again.contains(&format!("by: Ada ({ada})")),
        "{again}"
    );
    let again = place.run_in("other", &["init", "--by", "Ada"]).done();
    assert!(
        again.contains("view: other (") && again.contains(&format!("by: Ada ({other})")),
        "{again}"
    );
    // With several views and none in use, DNA picks neither a view nor a person.
    let told = place.run_in("", &["init", "--by", "Ada"]);
    refused(&told, "several-named");
    let offers = told.help();
    assert!(
        offers.len() == 2 && offers[0].ends_with(&ada) && offers[1].ends_with(&other),
        "{offers:?}"
    );
    for (one, who) in offers.iter().zip([&ada, &other]) {
        let told = place.follow(one, "").done();
        assert!(told.contains("views[2]: general,other"), "R1177: {told}");
        assert!(told.contains(&format!("by: Ada ({who})")), "{told}");
        assert!(told.contains("export DNA_VIEW=<view>"), "{told}");
        assert!(told.contains(&format!("--by {who} --view <view>")), "{told}");
    }
}

/// reach#R1185: who acts is offered as the author, by identity, by name, or by alias.
#[test]
fn a_removed_view_offers_who_acts_as_the_author() {
    let (place, _) = started();
    let bob = text(&place.json_in("", &["view", "add", "work", "--by", "Bob"])["by"]);
    place
        .run_in("work", &["alias", "add", "Bob", "chief", "--by", "Bob"])
        .done();
    place.run(&["view", "remove", "work", "--by", "Bob"]).done();
    for by in [bob.as_str(), "Bob", "chief"] {
        let told = place.run(&["datum", "add", "Tea", "--by", by, "--view", "work"]);
        refused(&told, "removed-view");
        let first = help(&told)[0].clone();
        assert!(
            !first.contains("--view") && !first.contains("<your-identity>"),
            "{}",
            told.out
        );
        place.follow(&told.help()[0], "").done();
        let shown = place.json(&["view", "show", "work"]);
        assert_eq!(shown["removed_by"], json!([]), "{shown}");
        place.run(&["view", "remove", "work", "--by", "Bob"]).done();
    }
}

/// reach#R1185: a command that says who acts is refused in a removed view before it records anything.
#[test]
fn nothing_is_recorded_in_a_removed_view() {
    let (place, ada) = started();
    let milk = place.json(&["datum", "add", "Milk", "price=2", "--by", "Ada"]);
    let (milk, price) = (text(&milk["datum"]), text(&milk["facts"][0]["fact"]));
    let work = text(&place.json(&["view", "add", "work", "--by", "Ada"])["view"]);
    place.run(&["view", "remove", "work", "--by", "Ada"]).done();
    let all = || asked(&place, &json!({ "do": "changes", "most": 100 }));
    let before = all();
    for typed in [
        &["datum", "add", "Tea"][..],
        &["fact", "add", &milk, "size=1"],
        &["fact", "change", &price, "3"],
        &["fact", "correct", &price, "3"],
        &["fact", "remove", &price],
        &["alias", "add", &milk, "m"],
        &["set", "add", &milk, "--name", "Oat"],
        &["datum", "remove", &milk],
        &["view", "add", "new", "--include", &ada],
    ] {
        let told = place.run(&[typed, &["--by", &ada, "--view", &work]].concat());
        refused(&told, "removed-view");
        assert_eq!(all(), before, "{typed:?}");
    }
    // What only shows something is done, also by a name (ask#R1147).
    for typed in [
        &["datum", "show", &milk][..],
        &["datum", "show", "Milk"],
        &["fact", "show", &price],
        &["fact", "show", &milk, "--history"],
        &["inbox", "--by", &ada],
        &["datum", "search", "Milk"],
    ] {
        place.run(&[typed, &["--view", &work]].concat()).done();
    }
    place.run(&["view", "show", &work]).done();
}

/// capture#R1141, forget#R1166, reach#R1181: the first view always stays, and no command that cannot work is offered.
#[test]
fn the_first_view_always_stays() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let shown = place.json(&["view", "show", "general"]);
    let (general, ada) = (text(&shown["view"]), text(&shown["recording"]["by"]));
    let erase = json!({ "do": "erase", "datums": [general], "by": ada, "what": "whole" }).to_string();
    let capture = json!({ "do": "capture", "by": ada, "datums": [{ "connects": { "removes": general } }] }).to_string();
    let check = |told: Told, asked: &str| {
        refused(&told, "view-stays");
        let said = format!("general ({general}) is a built-in view and cannot be {asked}");
        assert!(told.out.contains(&said), "{}", told.out);
        for one in told.help() {
            place.follow(&one, "Ada").done();
        }
    };
    let stays = || {
        for typed in [
            &["view", "remove", "general", "--by", "Ada"][..],
            &["view", "remove", &general, "--by", "Ada"],
            &["view", "remove", "general", "--by", "Ada", "--view", "general"],
            &["datum", "remove", "general", "--by", "Ada", "--view", "general"],
            &["datum", "erase", &general, "--by", "Ada", "--view", "general"],
            &["datum", "erase", &general, "--by", "Ada", "--view", "general", "--yes"],
            &["do", &erase],
            &["do", &capture],
        ] {
            let is_erasure = typed.contains(&"erase") || typed.contains(&erase.as_str());
            check(place.run(typed), if is_erasure { "erased" } else { "removed" });
        }
    };
    stays();
    let work = text(&place.json(&["view", "add", "work", "--by", "Ada"])["view"]);
    stays();
    let remove = ["view", "remove", "general", "--by", "Ada"];
    check(place.run_in("work", &remove), "removed");
    check(place.run(&[&remove[..], &["--view", "work"]].concat()), "removed");
    place.run(&["view", "remove", "work", "--by", "Ada"]).done();
    stays();
    // The environment is ignored when it names a removed view, but `--view` is not (R1181).
    check(place.run_in(&work, &remove), "removed");
    place
        .run(&["view", "add", "side", "--by", "Ada", "--view", "general"])
        .done();
    for goes in ["side", "general"] {
        let remove = ["view", "remove", goes, "--by", "Ada"];
        refused(&place.run(&[&remove[..], &["--view", &work]].concat()), "removed-view");
    }
}

/// capture#R1141: of two views that are removed at once, each asked in the other by its identity, the first one stays.
#[test]
fn of_two_views_removed_at_once_the_first_one_stays() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let there = || text(&asked(&place, &json!({ "do": "views" }))["views"][0]["id"]);
    let general = there();
    for turn in 0..10 {
        let other = text(&place.json(&["view", "add", &format!("v{turn}"), "--by", "Ada", "--view", &general])["view"]);
        let go = |goes: &str, used: &str| place.run(&["view", "remove", goes, "--by", "Ada", "--view", used]);
        let told = std::thread::scope(|scope| {
            let first = scope.spawn(|| go(&general, &other));
            let second = scope.spawn(|| go(&other, &general));
            [first.join().unwrap(), second.join().unwrap()]
        });
        assert_eq!(told[0].status, 1, "{}", told[0].out);
        assert_eq!((told[1].status, there()), (0, general.clone()), "{}", told[1].out);
    }
}

/// reach#R1185: what was erased for good is said to be, and nothing is offered to bring it back.
#[test]
fn an_erased_view_is_not_offered_back() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let made = place.json(&["view", "add", "work", "--by", "Ada"]);
    let (work, ada) = (text(&made["view"]), text(&made["by"]));
    place
        .run(&["datum", "erase", &work, "--by", &ada, "--view", "general", "--yes"])
        .done();
    for told in [
        place.run(&["view", "show", &work]),
        place.run(&["datum", "add", "Tea", "--by", &ada, "--view", &work]),
        place.run(&["view", "change", &work, "--include", "Bo", "--by", &ada]),
        place.run(&["view", "remove", &work, "--by", &ada, "--view", "general"]),
    ] {
        assert!(told.out.contains("erased for good"), "{}", told.out);
        assert!(!told.out.contains("datum remove"), "{}", told.out);
        for one in told.help() {
            place.follow(&one, &ada).done();
        }
    }
    // R1179: its name went with it, so another view can have it.
    place
        .run(&["view", "add", "work", "--by", "Ada", "--view", "general"])
        .done();
}

/// reach#R1177: what `init` offers works as it stands, whomever else the text can mean.
#[test]
fn what_init_offers_is_done_as_the_same_person() {
    let (place, ada) = started();
    let bob = text(&place.json(&["datum", "add", "Bob", "--by", "Ada"])["datum"]);
    // The text leads to them alone, so it is offered as it was typed.
    let told = place.run(&["init", "--by", "Bob"]);
    assert_eq!(told.help()[1], "export DNA_BY=Bob", "{}", told.out);
    assert!(told.out.contains(&format!("by: Bob ({bob})")), "{}", told.out);
    // An alias comes before a name, and an identity says who is meant.
    place.run(&["alias", "add", &bob, "Ada", "--by", &ada]).done();
    for (typed, who) in [("Ada", &bob), (&ada, &ada), (&bob, &bob)] {
        let told = place.run(&["init", "--by", typed]);
        assert!(told.out.contains(&format!("({who})")), "{typed}: {}", told.out);
        let add = told.help().pop().unwrap();
        let added = place.follow_in("general", &add, "").done();
        let id = added.lines().find_map(|line| line.strip_prefix("datum: ")).unwrap();
        let shown = place.json(&["datum", "show", id.trim_matches('"')]);
        assert_eq!(shown["by"], **who, "{add}: {shown}");
    }
}

/// reach#R896, R1173: no command that is offered would remove the view that always stays.
#[test]
fn nothing_offers_to_remove_the_first_view() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let work = text(&place.json(&["view", "add", "work", "--by", "Ada"])["view"]);
    for typed in [
        &["view", "show", "general"][..],
        &["view", "change", "general", "--exclude", "Ada", "--by", "Ada"],
        &["view", "remove", "general", "--by", "Ada"],
    ] {
        let told = place.run(typed);
        assert!(!told.out.contains("remove general"), "{}", told.out);
        for one in told.help() {
            place.follow(&one, "Ada").done();
        }
    }
    place.run(&["view", "remove", "work", "--by", "Ada"]).done();
    assert!(place.run(&["view", "show", &work]).out.contains("became: removed"));
}

/// reach#R1184: at the usual place, whose folder is made with the store, the first command offers `init`.
#[test]
fn the_first_command_of_all_offers_init() {
    let place = Place::new();
    let run = |typed: &[&str]| {
        let mut command = Command::new(DNA);
        Place::set(&mut command, place.folder.path());
        command.args(typed);
        Place::told(command)
    };
    let told = run(&["datum", "add", "Tea"]);
    assert_eq!(told.status, 2, "{}", told.out);
    assert_eq!(told.help()[0], "dna init --by <you>", "{}", told.out);
    assert!(!place.folder.path().join(".local").exists(), "it makes nothing");
    run(&["init", "--by", "Ada"]).done();
    run(&["service", "stop"]).done();
}
