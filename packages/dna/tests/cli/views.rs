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

fn asked(place: &Place, request: &Value) -> Value {
    place.json(&["do", &request.to_string()])
}

/// store#R31, reach#R897: a name stands for the same person in every view, whichever is in use, also for a program.
#[test]
fn a_person_of_one_name_is_one_person_in_each_view() {
    let place = Place::new();
    let ada = place.json(&["view", "add", "a", "--by", "Ada"])["by"].clone();
    // The only view is in use, and DNA_VIEW can already name the one that is to be made.
    assert_eq!(place.json(&["view", "add", "b", "--by", "Ada"])["by"], ada);
    // Two views are there, and none is in use.
    let c = place.json(&["view", "add", "c", "--by", "Ada"]);
    assert_eq!((&c["by"], &c["new"]), (&ada, &Value::Null), "{c}");
    let told = place.run_in("d", &["view", "add", "d", "--by", "ada"]).done();
    assert!(told.contains(&format!("by: Ada ({})", text(&ada))), "{told}");
    let request = json!({ "do": "new-view", "name": "e", "by": "Ada", "include": ["Ada", "Bo"] });
    let e = asked(&place, &request);
    assert_eq!(e["by"], ada);
    assert_eq!(e["new"].as_array().unwrap().len(), 1, "{e}");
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
        { "connects": { "typed": "#view", "type": "view" } }, { "connects": { "view": "#view", "includes": "#ada" } },
    ] });
    let other = asked(&place, &capture)["keys"]["ada"].clone();
    let list = place.run(&["view", "list"]).done();
    for one in [&ada, &other] {
        assert!(list.contains(&format!("Ada ({})", text(one))), "{list}");
    }
    let told = place.run(&["view", "add", "c", "--by", "Ada"]);
    refused(&told, "several-named");
    assert!(
        told.out.contains("in the view a") && told.out.contains("in the view b"),
        "{}",
        told.out
    );
    let offers = told.help();
    assert_eq!(offers.len(), 2, "{offers:?}");
    place.follow(&offers[1], "").done();
    assert_eq!(place.json(&["view", "show", "c"])["includes"][0]["datum"], other);
}

/// R1179: a view starts from the one in use, and from nothing with `--include`.
#[test]
fn a_new_view_starts_from_the_view_in_use() {
    let ada = Ada::new();
    let bo = text(&ada.json(&["view", "change", "chat", "--include", "Bo"])["new"][0]);
    let rules = json!({ "do": "capture", "by": ada.me, "datums": [
        { "connects": { "view": ada.json(&["view", "list"])["views"][0]["id"], "reads": "text", "by rule": "every" } },
    ] });
    ada.done(&["do", &rules.to_string()]);

    let told = ada.done(&["view", "add", "work"]);
    assert!(told.contains("from: chat ("), "{told}");
    assert!(
        told.contains(&format!("includes[2]: Ada ({}),Bo ({bo})", ada.me)),
        "{told}"
    );
    let work = ada.json(&["view", "show", "work"]);
    assert_eq!(work["reads"], ada.json(&["view", "show", "chat"])["reads"]);
    assert_eq!(work["reads"].as_object().unwrap().len(), 1, "{work}");
    // They are apart from then on.
    ada.done(&["view", "change", "chat", "--include", "Cy"]);
    assert_eq!(
        ada.json(&["view", "show", "work"])["includes"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    let fresh = ada.json(&["view", "add", "solo", "--include", "Ada"]);
    assert_eq!(fresh["includes"], json!([ada.me]), "{fresh}");
    assert!(fresh["from"].is_null(), "{fresh}");
    assert_eq!(ada.json(&["view", "show", "solo"])["reads"], json!({}));

    // Who makes it has to be in the view that it starts from.
    let told = ada.run(&["view", "add", "zeds", "--by", "Zed"]);
    refused(&told, "not-included");
    let offers = told.help();
    assert_eq!(offers.len(), 2, "{offers:?}");
    ada.place.follow(&offers[0], &ada.me).done();
    ada.place.follow(&offers[1], &ada.me).done();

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

/// store#R30, store#R32, ask#R286: an exclusion counts from then on, and not in an earlier moment.
#[test]
fn somebody_is_excluded_from_then_on() {
    let ada = Ada::new();
    let bo = text(&ada.json(&["view", "change", "chat", "--include", "Bo"])["new"][0]);
    ada.done(&["datum", "add", "Car", "color=red"]);
    let before = text(&ada.json(&["fact", "add", "Car", "owner=Bo", "--by", "Bo"])["point"]);

    let told = ada.run(&["view", "change", "chat", "--include", "Cy", "--exclude", "Bo"]);
    assert!(told.out.contains(&format!("excluded[1]: Bo ({bo})")), "{}", told.out);
    let shown = ada.done(&["fact", "show", "Car"]);
    assert!(!shown.contains("owner"), "{shown}");
    let shown = ada.done(&["fact", "show", "Car", "--recorded-by", &before]);
    assert!(shown.contains("owner"), "{shown}");
    let shown = ada.done(&["fact", "show", "Car", "--all"]);
    assert!(shown.contains("owner"), "{shown}");
    refused(&ada.run(&["datum", "add", "x", "--by", "Bo"]), "not-included");

    // It is undone by the command that was offered.
    let back = told.help().into_iter().find(|one| one.contains("--include")).unwrap();
    ada.place.follow(&back, &ada.me).done();
    assert!(ada.done(&["fact", "show", "Car"]).contains("owner"));
}

/// store#R32: all of a change happens or nothing, and somebody stays.
#[test]
fn a_change_of_a_view_happens_as_a_whole() {
    let ada = Ada::new();
    ada.done(&["view", "change", "chat", "--include", "Bo"]);
    let count = || {
        ada.json(&["view", "show", "chat"])["includes"]
            .as_array()
            .unwrap()
            .len()
    };
    let change = |more: &[&str]| ada.run(&[&["view", "change", "chat"], more].concat());
    refused(&change(&["--include", "Cy", "--exclude", "Nobody"]), "not-included");
    refused(&change(&["--include", "Cy", "--include", "Bo"]), "already-there");
    let all = change(&["--exclude", "Bo", "--exclude", "Ada"]);
    refused(&all, "nothing-included");
    assert_eq!(count(), 2);
    assert_eq!(change(&[]).status, 2);
    // Who acts can leave when somebody stays.
    change(&["--exclude", "Ada"]).done();
    assert_eq!(count(), 1);
}

/// R1180: who included whom since when, and with `--history` who was excluded.
#[test]
fn a_view_is_shown() {
    let ada = Ada::new();
    let shown = ada.done(&["view", "show", "chat"]);
    assert!(shown.contains("includes[1]{datum,since,by}:"), "{shown}");
    assert!(!shown.contains("--history") && !shown.contains("reads"), "{shown}");
    ada.done(&["view", "change", "chat", "--include", "Bo"]);
    ada.done(&["view", "change", "chat", "--exclude", "Bo"]);
    let told = ada.run(&["view", "show", "chat"]);
    assert_eq!(help(&told)[0], "dna view show chat --history");
    assert!(!told.out.contains("Bo ("), "{}", told.out);
    let shown = ada.place.follow(&told.help()[0], &ada.me).done();
    assert!(
        shown.contains("excluded[1]{datum,since,by,until,excluded_by}:") && shown.contains("Bo ("),
        "{shown}"
    );
    // It needs no view in use, also with several views.
    ada.done(&["view", "add", "work"]);
    for told in [
        ada.place.run(&["view", "show", "work"]),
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
    let fact = ada.json(&["fact", "add", &milk, "size=small"])["keys"]["fact"].clone();
    let (milk, fact, me) = (milk.as_str(), fact.as_str().unwrap(), ada.me.as_str());
    let copy = ada.place.folder.path().join("copy.dna");
    for typed in [
        &[][..],
        &["view"],
        &["fact"],
        &["set"],
        &["change"],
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
        ada.place.run_in("nothing", typed).done();
    }
    for typed in [["change", "list"], ["change", "recent"]] {
        ada.place.run(&typed).done();
    }
    for typed in [
        &["datum"][..],
        &["alias"],
        &["thread"],
        &["change", "list"],
        &["change", "recent"],
        &["change", "list", "--follow"],
        &["inbox", "--by", me],
        &["view", "add", "new", "--by", me],
        &["store", "copy", copy.to_str().unwrap(), "--by", me],
        &["view", "remove", "work", "--by", me],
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
        &["thread", "list"],
        &["thread", "read", milk],
        &["thread", "post", milk, "Hello", "--by", me],
    ] {
        let told = ada.place.run_in("nothing", typed);
        assert!(
            told.status == 1 && format!("{}{}", told.out, told.err).contains("not-a-view"),
            "{typed:?}"
        );
    }
}

/// R1181, ask#R1147: a removed view is listed no more, and comes back.
#[test]
fn a_view_is_removed_and_brought_back() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place
        .run(&["view", "add", "side", "--by", "Ada", "--view", "main"])
        .done();
    refused(
        &place.run_in("side", &["view", "remove", "side", "--by", "Ada"]),
        "view-in-use",
    );
    refused(
        &place.run(&["view", "remove", "side", "--by", "Zed"]),
        "no-such-included",
    );
    let told = place.run(&["view", "remove", "side", "--by", "Ada"]);
    assert!(told.out.contains("removed: side ("), "{}", told.out);
    assert!(!place.run(&["view", "list"]).done().contains("side"));
    let gone = place.run(&["datum", "--view", "side"]);
    refused(&gone, "removed-view");
    let shown = place.follow(&gone.help()[1], "Ada");
    assert!(shown.out.contains("became: removed"), "{}", shown.out);
    // The name stays taken.
    refused(
        &place.run(&["view", "add", "side", "--by", "Ada", "--view", "main"]),
        "name-in-use",
    );
    place.follow(&told.help()[0], "Ada").done();
    assert!(place.run(&["view", "list"]).done().contains("side"));
}

/// R1177: `init` makes the first view and its person, once.
/// F316: one view that was made by hand and includes nobody.
#[test]
fn a_view_that_includes_nobody_is_listed_and_can_be_removed() {
    let place = Place::new();
    assert_eq!(place.run(&["init", "--by", "Ada"]).status, 0);
    let odd = json!({ "do": "capture", "by": place.json(&["view", "list"])["views"][0]["includes"][0], "datums": [
        { "key": "odd", "content": "odd" }, { "connects": { "typed": "#odd", "type": "view" } },
    ] });
    let odd = text(&asked(&place, &odd)["keys"]["odd"]);
    let done = |typed: &[&str]| {
        let told = place.run(typed);
        assert_eq!(told.status, 0, "{typed:?}: {}{}", told.out, told.err);
        told
    };
    let listed = done(&["view", "list"]).out;
    assert!(listed.contains("odd") && listed.contains("main"), "{listed}");
    let shown = done(&["view", "show", "odd"]);
    assert!(shown.out.contains("view remove odd --by"), "{}", shown.out);
    done(&["view", "add", "mission", "--by", "Ada", "--view", "main"]);
    done(&["view", "add", "night", "--by", "Ada", "--include", "Ada"]);
    done(&["view", "change", "mission", "--by", "Ada", "--include", "Ben"]);
    done(&["view", "remove", "mission", "--by", "Ada"]);
    refused(
        &place.run(&["view", "remove", "odd", "--by", "Ada", "--view", "odd"]),
        "view-in-use",
    );
    let removed = done(&["view", "remove", "odd", "--by", "Ada"]);
    let removal = removed
        .out
        .lines()
        .find_map(|line| line.strip_prefix("removal: "))
        .unwrap();
    assert!(!done(&["view", "list"]).out.contains("odd"));
    done(&["view", "show", &odd]);
    refused(&place.run(&["view", "remove", "odd", "--by", "Ada"]), "removed-view");
    done(&[
        "datum",
        "remove",
        removal.trim_matches('"'),
        "--by",
        "Ada",
        "--view",
        "main",
    ]);
    assert!(done(&["view", "list"]).out.contains("odd"));
}

/// reach#R1179, R583: nobody can include Ada in a view that includes nobody, so that is not offered.
#[test]
fn a_view_that_would_start_from_one_that_includes_nobody_is_offered_only_what_works() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let ada = place.json(&["view", "list"])["views"][0]["includes"][0].clone();
    let odd = json!({ "do": "capture", "by": ada, "datums": [
        { "key": "odd", "content": "odd" }, { "connects": { "typed": "#odd", "type": "view" } },
        { "connects": { "view": "#odd", "may drop": "name" } },
    ] });
    asked(&place, &odd);
    let told = place.run(&["view", "add", "next", "--by", "Ada", "--view", "odd"]);
    refused(&told, "not-included");
    assert_eq!(help(&told), ["dna view add next --include Ada --by Ada"]);
    assert!(!told.out.contains("let somebody include you"), "{}", told.out);
    place.follow(&told.help()[0], "Ada").done();
}

/// capture#R1137: DNA 0.1.0 let a view lose everybody. What anybody records of it has no effect, so it is not taken for one
/// that never included anybody.
#[test]
fn a_view_that_lost_everybody_is_removed_by_nobody() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let ada = place.json(&["view", "list"])["views"][0]["includes"][0].clone();
    place
        .run(&["view", "add", "side", "--by", "Ada", "--view", "main"])
        .done();
    let bo = json!({ "do": "capture", "by": ada, "view": "main", "datums": [{ "content": "Bo" }] });
    let bo = asked(&place, &bo)["ids"][0].clone();
    // Bo is in no view, so that has no effect until the file says that Ada did it.
    let side = asked(&place, &json!({ "do": "views" }))["views"][1]["id"].clone();
    // It is the third datum of the capture that set the view up.
    let (mark, number) = side.as_str().unwrap().split_once('/').unwrap();
    let include = format!("{mark}/{}", number.parse::<u32>().unwrap() + 2);
    let lost =
        json!({ "do": "capture", "by": bo, "view": "main", "datums": [{ "connects": { "withdraws": include } }] });
    asked(&place, &lost);
    place.run(&["service", "stop"]).done();
    let file = rusqlite::Connection::open(place.store()).unwrap();
    let by_ada = "update recording set by = (select by from recording order by id limit 1) where at = \
        (select at from recording order by id desc limit 1)";
    assert_eq!(file.execute(by_ada, []).unwrap(), 1);
    drop(file);

    let shown = asked(&place, &json!({ "do": "view", "view": "side" }));
    assert_eq!(shown["includes"], json!([]), "{shown}");
    assert_eq!(shown["excluded"][0]["datum"], ada);
    let told = place.run(&["view", "show", "side"]);
    // Nobody can change it or remove it.
    assert_eq!(help(&told).last().unwrap(), "dna view list", "{}", told.out);
    let told = place.run(&[
        "view",
        "change",
        "side",
        "--include",
        "Bo",
        "--by",
        ada.as_str().unwrap(),
    ]);
    assert_eq!(help(&told), ["dna view list"], "{}", told.out);
    let before = place.json(&["store", "show"]);
    for by in [&ada, &bo] {
        let request = json!({ "do": "remove", "datum": side, "by": by, "view": "main" });
        refused(
            &place.run(&["do", &request.to_string(), "--format", "toon"]),
            "not-allowed",
        );
    }
    assert_eq!(
        place
            .run(&["view", "remove", "side", "--by", ada.as_str().unwrap()])
            .status,
        1
    );
    assert_eq!(place.json(&["store", "show"]), before, "nothing was recorded");
    place
        .run(&["view", "add", "third", "--by", "Ada", "--view", "main"])
        .done();
}

/// reach#R583: what is offered is not refused.
#[test]
fn a_first_view_that_includes_nobody_offers_no_removal() {
    let place = Place::new();
    let odd = json!({ "do": "capture", "by": "#ada", "datums": [
        { "key": "ada", "content": "Ada" }, { "key": "odd", "content": "odd" },
        { "connects": { "typed": "#odd", "type": "view" } },
    ] });
    let ada = text(&asked(&place, &odd)["keys"]["ada"]);
    place.run(&["view", "add", "main", "--by", &ada]).done();
    refused(&place.run(&["view", "remove", "odd", "--by", &ada]), "view-stays");
    let shown = place.run(&["view", "show", "odd"]);
    assert!(!shown.out.contains("view remove"), "{}", shown.out);
    assert!(shown.out.contains("view list"), "{}", shown.out);
}

/// Two views that were made by hand and include nobody, the first of which always stays. Gives Ann, who recorded them.
fn of_nobody(place: &Place) -> String {
    let typed = |of: &str| json!({ "connects": { "typed": of, "type": "view" } });
    let made = json!({ "do": "capture", "by": "#ann", "datums": [
        { "key": "ann", "content": "Ann" }, { "content": "Ann", "connects": { "subject": "#ann", "field": "name" } },
        { "key": "one", "content": "one" }, typed("#one"), { "key": "two", "content": "two" }, typed("#two"),
    ] });
    text(&asked(place, &made)["keys"]["ann"])
}

/// R1180, R1181: where no other view includes anybody, no view is removed, and what is offered gets one out of it.
#[test]
fn where_no_view_includes_anybody_a_new_view_is_offered() {
    let place = Place::new();
    let ann = of_nobody(&place);
    let before = place.json(&["store", "show"]);
    for by in ["Ann", &ann] {
        for view in [&["--view", "one"][..], &["--view", "two"], &[]] {
            let told = place.run(&[&["view", "remove", "two", "--by", by], view].concat());
            refused(&told, "no-view");
            assert!(
                told.out.contains("set up a view that includes somebody"),
                "{}",
                told.out
            );
            assert!(help(&told)[0].contains("view add <name> --by"), "{}", told.out);
        }
        refused(&place.run(&["view", "remove", "one", "--by", by]), "view-stays");
    }
    for view in ["one", "two"] {
        let shown = place.run(&["view", "show", view]);
        assert_eq!(help(&shown).len(), 1, "{}", shown.out);
        assert!(help(&shown)[0].contains("view add <name> --by"), "{}", shown.out);
    }
    assert_eq!(place.json(&["store", "show"]), before, "nothing was recorded");

    // It works as offered, also when DNA_VIEW names a view in which nothing can be recorded.
    let told = place.run_in("two", &["view", "remove", "two", "--by", &ann]);
    let words = help(&told)[0].replace("<name>", "main");
    let words: Vec<&str> = words.split_whitespace().skip(1).collect();
    place.run_in("two", &words).done();
    let shown = place.run_in("two", &["view", "show", "two"]);
    let words = help(&shown)[0].clone();
    assert!(
        words.contains("view remove two --by") && words.ends_with("--view main"),
        "{words}"
    );
    let words: Vec<&str> = words.split_whitespace().skip(1).collect();
    place.run_in("two", &words).done();
    assert!(!place.run(&["view", "list"]).done().contains("two"));
}

/// R1180: what `view show` offers works as it stands, whatever view is in use, or is not offered.
#[test]
fn what_is_offered_for_a_view_works_whatever_view_is_in_use() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let ada = text(&place.json(&["view", "list"])["views"][0]["includes"][0]);
    for name in ["team", "gone"] {
        place
            .run(&["view", "add", name, "--by", "Ada", "--view", "main"])
            .done();
    }
    let gone = asked(&place, &json!({ "do": "view", "view": "gone" }))["view"].clone();
    place.run(&["view", "remove", "gone", "--by", "Ada"]).done();
    let made = json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "key": "blank", "content": "blank" }, { "connects": { "typed": "#blank", "type": "view" } },
        { "key": "old", "content": "old" }, { "connects": { "typed": "#old", "type": "view" } },
        { "key": "bo", "content": "Bo" },
    ] });
    let made = asked(&place, &made)["keys"].clone();
    // One that was replaced is not removed, so that is not offered.
    let replaced = json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "content": "new", "connects": { "replaces": made["old"] } },
    ] });
    asked(&place, &replaced);
    let gone = gone.as_str().unwrap();
    for (used, shown, offers) in [
        ("blank", "blank", "view remove blank"),
        ("gone", gone, "datum remove"),
        ("team", "blank", "view remove blank"),
        ("main", gone, "datum remove"),
        ("team", "team", "view change team"),
        ("old", "old", "view list"),
    ] {
        let told = place.run_in(used, &["view", "show", shown]);
        let last = help(&told).pop().unwrap();
        assert!(last.contains(offers), "{used}, {shown}: {}", told.out);
        let words = last.replace("<your-identity>", &ada).replace("<name>", "Cy");
        let words: Vec<&str> = words.split_whitespace().skip(1).collect();
        place.run_in(used, &words).done();
        if offers == "datum remove" {
            place.run(&["view", "remove", "gone", "--by", "Ada"]).done();
        }
        if offers == "view remove blank" {
            let removal = place.json(&["view", "show", made["blank"].as_str().unwrap()])["removed_by"][0].clone();
            place
                .run(&[
                    "datum",
                    "remove",
                    removal.as_str().unwrap(),
                    "--by",
                    &ada,
                    "--view",
                    "main",
                ])
                .done();
        }
    }
    // Who did not record it is told so, and gets no command that is refused too.
    let bo = made["bo"].as_str().unwrap();
    refused(
        &place.run_in("blank", &["view", "remove", "blank", "--by", bo]),
        "not-allowed",
    );
    let told = place.run_in("blank", &["view", "remove", "blank", "--by", &ada]);
    refused(&told, "view-in-use");
    assert!(help(&told)[0].contains("--view main"), "{}", told.out);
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
        first.out.contains("view: main (") && first.out.contains("by: Ada ("),
        "{}",
        first.out
    );
    assert_eq!(first.out.replace("Ada", "ada"), again.out.replace("Ada", "ada"));
    assert_eq!(place.json(&["view", "list"])["views"].as_array().unwrap().len(), 1);
    let offers = first.help();
    assert_eq!(offers[0], "export DNA_BY=Ada");
    for offered in &offers[1..] {
        place.follow(offered, "Ada").done();
    }

    let told = place.run(&["init", "--by", "Zoe"]);
    refused(&told, "not-included");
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
    for typed in [
        &[][..],
        &["view"],
        &["view", "list"],
        &["datum"],
        &["alias"],
        &["thread"],
    ] {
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
        &["thread", "list"],
        &["inbox", "--by", "Ada"],
        &["datum", "add", "milk", "--by", "Ada", "--view", "main"],
        &["view", "show", "main"],
        &["view", "change", "main", "--include", "Bo", "--by", "Ada"],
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

/// R883: the only view of a store is used without its name.
#[test]
fn the_only_view_needs_no_name() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let milk = place.json(&["datum", "add", "Milk", "price=2", "--by", "Ada"]);
    let milk = text(&milk["ids"][0]);
    for typed in [
        &["fact", "change", "Milk", "price=3", "--by", "Ada"][..],
        &["alias", "add", "Milk", "m", "--by", "Ada"],
        &["set", "add", "m", "--name", "Oat milk", "--by", "Ada"],
        &["thread", "post", "m", "Buy it", "--by", "Ada"],
        &["fact", "show", "m"],
        &["set", "show", "m"],
        &["inbox", "--by", "Ada"],
        &["datum", "show", "m", "--history"],
        &["datum", "search", "oat"],
    ] {
        place.run(typed).done();
    }
    let told = place.run(&["datum", "remove", "Milk", "--by", "Ada"]);
    assert!(told.out.contains(&milk), "{}", told.out);
    place.follow(&told.help()[0], "Ada").done();
    place.run(&["view", "add", "side", "--by", "Ada"]).done();
    refused(&place.run(&["datum", "search", "oat"]), "no-view");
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
        &["thread", "read", "my-car"],
        &["thread", "list"],
        &["alias", "list"],
        &["inbox", "--by", &ada.me],
    ] {
        // Aliases are kept by a view, and an inbox is of one.
        if !["inbox", "alias"].contains(&typed[0]) {
            let told = place.run(&[typed, &["--all"]].concat());
            assert_eq!(told.status, 0, "{typed:?}: {}", told.out);
            for offered in told.help() {
                let told = place.follow(&offered, &ada.me);
                assert_eq!(told.status, 0, "{offered}: {}", told.out);
            }
        }
        refused(&place.run(typed), "no-view");
    }
}

/// R1102, R880: a view can always say whom it includes, also when it does not count who named them.
#[test]
fn a_view_says_whom_it_includes_when_nobody_there_named_them() {
    let ada = Ada::new();
    let zoe = ada.add(&["Zoe"]);
    ada.done(&["view", "add", "hers", "--include", "Zoe"]);
    let list = ada.done(&["view", "list"]);
    assert_eq!(list.matches(&format!("Zoe ({})", zoe.as_str())).count(), 1, "{list}");
    let run = |typed: &[&str]| ada.place.run_in("hers", typed);
    let told = run(&["datum", "add", "tea", "--by", "Zoe"]).done();
    assert!(told.contains("tea"), "{told}");
    // The name is still not a fact that counts there.
    assert!(!run(&["fact", "show", &zoe]).done().contains("Zoe,"));
}

/// store#R30: one datum can include several, and somebody can be included twice. Excluding one leaves the others.
#[test]
fn excluding_one_leaves_those_who_were_included_beside_them() {
    let ada = Ada::new();
    let (bo, cy) = (ada.add(&["Bo"]), ada.add(&["Cy"]));
    let chat = ada.json(&["view", "list"])["views"][0]["id"].clone();
    for both in [json!([bo, cy]), json!([bo])] {
        let part = json!({ "connects": { "view": chat, "includes": both } });
        ada.done(&[
            "do",
            &json!({ "do": "capture", "by": ada.me, "datums": [part] }).to_string(),
        ]);
    }
    let told = ada.json(&["view", "change", "chat", "--exclude", "Bo"]);
    assert_eq!(told["includes"], json!([ada.me, cy]), "{told}");
    let shown = ada.json(&["view", "show", "chat"]);
    let included = shown["includes"].as_array().unwrap();
    assert_eq!(included.len(), 2, "{shown}");
    assert_eq!(shown["excluded"][0]["datum"], *bo, "{shown}");
}

const WHICH_VIEW: &str = "say which view to use: set DNA_VIEW, or give --view";

/// R1183, R1179: the second view says how to go on in either, and a command that names none says which there are.
#[test]
fn a_second_view_says_how_to_choose_one() {
    let place = Place::new();
    let first = place.run(&["view", "add", "a b", "--by", "Ada"]);
    assert!(!first.out.contains("DNA_VIEW"), "{}", first.out);
    let second = place.run(&["view", "add", "work", "--by", "Ada"]);
    let note = "note: \"from now on, say which view to use: set DNA_VIEW, or give --view\"";
    assert!(second.out.contains(note), "{}", second.out);
    let offers = second.help();
    for one in ["export DNA_VIEW=work", "export DNA_VIEW='a b'"] {
        assert!(offers.contains(&one.to_owned()), "{offers:?}");
    }
    // With DNA_VIEW set, nothing changes by itself.
    let third = place.run_in("work", &["view", "add", "third", "--by", "Ada"]);
    assert!(!third.out.contains("note:"), "{}", third.out);
    assert!(
        third.help().contains(&"export DNA_VIEW=third".to_owned()),
        "{}",
        third.out
    );
    let own = place.run_in("own", &["view", "add", "own", "--by", "Ada", "--include", "Ada"]);
    assert!(!own.out.contains("export"), "{}", own.out);

    let told = place.run(&["datum", "add", "Tea", "price=2", "--by", "Ada"]);
    refused(&told, "no-view");
    assert!(told.out.contains(WHICH_VIEW), "{}", told.out);
}

/// R1183: up to three views are all named, and what is offered can be used as it stands.
#[test]
fn two_or_three_views_are_all_named() {
    let place = Place::new();
    place.run(&["view", "add", "a b", "--by", "Ada"]).done();
    place
        .run(&["view", "add", "work", "--by", "Bo", "--include", "Bo"])
        .done();
    for (typed, listed, first) in [
        (&["fact", "show", "Tea"][..], "views[2]: a b,work", "'a b'"),
        (
            &["datum", "add", "Tea", "price=2", "--by", "bo"],
            "views[2]: a b,work",
            "work",
        ),
        (&["datum", "add", "Tea", "--by", "Zed"], "views[2]: a b,work", "'a b'"),
    ] {
        let told = place.run(typed);
        refused(&told, "no-view");
        assert!(told.out.contains(WHICH_VIEW), "{}", told.out);
        assert!(told.out.contains(listed), "{}", told.out);
        assert_eq!(told.out.contains("not clear"), typed.contains(&"Zed"), "{}", told.out);
        let offers = told.help();
        assert_eq!(offers[0], format!("export DNA_VIEW={first}"), "{}", told.out);
        assert!(offers[1].contains(&format!("--view {first}")), "{offers:?}");
        assert!(offers[2].ends_with("view list"), "{offers:?}");
    }
    let added = place.run(&["datum", "add", "Tea", "price=2", "--by", "Bo"]);
    place.follow(&added.help()[1], "Bo").done();
    place
        .run(&["view", "add", "third", "--by", "Ada", "--include", "Ada"])
        .done();
    let told = place.run(&["fact", "show", "Tea"]);
    assert!(told.out.contains("views[3]: a b,work,third"), "{}", told.out);
    assert_eq!(told.help().len(), 3, "{}", told.out);
}

/// R1183: with more views than three, the refusal names three and stays as short, however many there are.
#[test]
fn many_views_are_not_all_named() {
    let place = Place::new();
    place.run(&["view", "add", "v1", "--by", "Ada"]).done();
    let ada = text(&place.json(&["view", "list"])["views"][0]["includes"][0]);
    let add = |at: usize| {
        let who = if at.is_multiple_of(2) { "Bo" } else { ada.as_str() };
        let request = json!({ "do": "new-view", "name": format!("v{at}"), "by": who, "include": [who] });
        place.run(&["do", &request.to_string()]).done();
    };
    (2..=4).for_each(add);
    let ask = |by: &[&str]| {
        let told = place.run(&[&["set", "add", "Tea", "--name", "Oat"], by].concat());
        refused(&told, "no-view");
        assert!(told.out.lines().count() <= 10, "{}", told.out);
        let offers = told.help();
        assert_eq!(offers[0], "export DNA_VIEW=<view>", "{}", told.out);
        assert!(offers[1].ends_with("--view <view>"), "{}", told.out);
        assert!(offers[2].ends_with("view list"), "{}", told.out);
        told.out
    };
    let four = ask(&["--by", "Ada"]);
    assert!(
        four.contains("yours[2]: v3,v1") && !four.contains("yours_count"),
        "{four}"
    );
    (5..=50).for_each(add);
    let theirs = ask(&["--by", "ada"]);
    assert!(theirs.contains(WHICH_VIEW), "{theirs}");
    assert!(theirs.contains("views_count: 50"), "{theirs}");
    assert!(theirs.contains("yours_count: 25\nyours[3]: v49,v47,v45"), "{theirs}");
    let nobody = ask(&["--by", "Zed"]);
    assert!(nobody.contains("not clear which views include"), "{nobody}");
    assert!(nobody.contains("newest[3]: v50,v49,v48"), "{nobody}");
    let unknown = place.run(&["fact", "show", "Tea"]);
    assert!(unknown.out.contains("newest[3]: v50,v49,v48"), "{}", unknown.out);
    assert!(!unknown.out.contains("yours"), "{}", unknown.out);
    // The answer for programs says the same.
    let told = place.run(&["fact", "show", "Tea", "--format", "json"]);
    let told: Value = serde_json::from_str(&told.err).unwrap();
    assert_eq!(told["newest"], json!(["v50", "v49", "v48"]), "{told}");
    assert_eq!(told["views_count"], 50, "{told}");

    // Somebody whom a view no longer includes, or includes later, is told by what holds now.
    place
        .run(&["view", "change", "v49", "--include", "Bo", "--by", "Ada"])
        .done();
    place
        .run(&["view", "change", "v49", "--exclude", "Ada", "--by", "Ada"])
        .done();
    let theirs = ask(&["--by", "Ada"]);
    assert!(theirs.contains("yours_count: 24\nyours[3]: v47,v45,v43"), "{theirs}");
    let bo = ask(&["--by", "Bo"]);
    assert!(bo.contains("yours_count: 26\nyours[3]: v50,v49,v48"), "{bo}");

    // A list of views stops, says how many there are, and offers all of them.
    for typed in [&["view", "list"][..], &["view"], &[]] {
        let list = place.run(typed).done();
        assert!(list.contains("views_count: 50\nviews[30]"), "{list}");
        assert!(list.contains("view list --full"), "{list}");
    }
    let all = place.run(&["view", "list", "--full"]).done();
    assert!(all.contains("views[50]") && !all.contains("views_count"), "{all}");
    let all = place.json(&["view", "list"]);
    assert_eq!(all["views"].as_array().unwrap().len(), 50);
}

/// R1179: the name of a removed view stays taken, and the refusal offers to bring that view back.
#[test]
fn a_name_of_a_removed_view_offers_that_view_again() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place.run(&["view", "add", "work", "--by", "Ada"]).done();
    place.run(&["view", "remove", "work", "--by", "Ada"]).done();
    place
        .run(&["view", "change", "main", "--include", "Bo", "--by", "Ada"])
        .done();
    let request = json!({ "do": "new-view", "name": "work", "by": "Ada", "include": ["Ada"] });
    let program = place.run(&["do", &request.to_string()]);
    refused(&program, "name-in-use");
    assert!(program.out.contains("when it was removed"), "{}", program.out);
    // Somebody whom the removed view does not include cannot bring it back.
    let bo = place.run(&["view", "add", "work", "--by", "Bo"]);
    assert!(bo.help()[0].contains("--by <your-identity>"), "{}", bo.out);
    let told = place.run(&["view", "add", "work", "--by", "Ada"]);
    refused(&told, "name-in-use");
    assert!(told.out.contains("was removed"), "{}", told.out);
    place.follow(&told.help()[0], "Ada").done();
    assert!(place.run(&["view", "list"]).done().contains("work"));
    let taken = place.run(&["view", "add", "work", "--by", "Ada", "--view", "main"]);
    assert!(taken.out.contains("another view has this name"), "{}", taken.out);
}

/// R1178: the answers of the commands of a view call the time of a recording `recorded_at`, also as JSON.
#[test]
fn the_time_of_a_view_is_recorded_at() {
    let ada = Ada::new();
    ada.done(&["view", "add", "side"]);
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

/// ask#R1147, capture#R1136: whether a view is there does not change with whom it includes.
#[test]
fn excluding_who_brought_a_view_back_does_not_take_it_away() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let ada = text(&asked(&place, &json!({ "do": "views", "including": "Ada" }))["including"]);
    place
        .run(&["view", "change", "main", "--include", "Bob", "--by", "Ada"])
        .done();
    place
        .run(&[
            "view",
            "add",
            "work",
            "--by",
            "Ada",
            "--include",
            "Ada",
            "--include",
            "Bob",
        ])
        .done();
    let there = || {
        let listed = asked(&place, &json!({ "do": "views" }));
        let views = listed["views"].as_array().unwrap().clone();
        views.iter().map(|one| text(&one["name"])).collect::<Vec<_>>()
    };
    let (goes, other) = ("work", "main");
    let gone = place.json(&["view", "remove", goes, "--by", "Bob", "--view", other]);
    assert_eq!(there(), [other], "{gone}");
    let removal = text(&gone["removal"]);
    place
        .run(&["datum", "remove", &removal, "--by", &ada, "--view", other])
        .done();
    place
        .run(&["view", "change", goes, "--exclude", "Ada", "--by", "Bob"])
        .done();
    assert_eq!(there(), ["main", "work"]);
    place.run(&["init", "--by", "Bob"]).done();
}

/// ask#R1147: neither does excluding who removed it, and what somebody did to it who came in later says nothing.
#[test]
fn excluding_who_removed_a_view_does_not_bring_it_back() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place
        .run(&["view", "change", "main", "--include", "Bob", "--by", "Ada"])
        .done();
    let work = place.json(&[
        "view",
        "add",
        "work",
        "--by",
        "Ada",
        "--include",
        "Ada",
        "--include",
        "Bob",
    ]);
    let work = text(&work["view"]);
    place
        .run(&["view", "remove", "work", "--by", "Bob", "--view", "main"])
        .done();
    let change = json!({ "do": "change-view", "view": work, "by": "Ada", "exclude": ["Bob"] });
    asked(&place, &change);
    let is_there = || place.run(&["view", "list"]).done().contains("work");
    assert!(!is_there());

    let side = text(
        &place.json(&[
            "view",
            "add",
            "side",
            "--by",
            "Ada",
            "--include",
            "Ada",
            "--view",
            "main",
        ])["view"],
    );
    let bob = asked(&place, &json!({ "do": "views", "including": "Bob" }));
    let raw = json!({ "do": "capture", "by": bob["including"], "datums": [{ "connects": { "removes": side } }] });
    asked(&place, &raw);
    place
        .run(&["view", "change", "side", "--include", "Bob", "--by", "Ada"])
        .done();
    assert!(place.run(&["view", "list"]).done().contains("side"));
}

/// capture#R1136, R1137: the view itself says who can remove it and bring it back, whatever view is in use.
#[test]
fn the_view_itself_says_who_removes_it_and_brings_it_back() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place
        .run(&["view", "change", "main", "--include", "Cy", "--by", "Ada"])
        .done();
    place
        .run(&[
            "view",
            "add",
            "work",
            "--by",
            "Ada",
            "--include",
            "Ada",
            "--include",
            "Bob",
            "--view",
            "main",
        ])
        .done();
    place
        .run(&[
            "view",
            "add",
            "bobs",
            "--by",
            "Bob",
            "--include",
            "Bob",
            "--view",
            "work",
        ])
        .done();
    let remove = |view: &str| place.run(&["view", "remove", "work", "--by", "Ada", "--view", view]);
    let gone = place.json(&["view", "remove", "work", "--by", "Ada", "--view", "main"]);
    let removal = text(&gone["removal"]);

    let last = || asked(&place, &json!({ "do": "changes", "most": 100 }));
    let before = last();
    let cy = place.run(&["datum", "remove", &removal, "--by", "Cy", "--view", "main"]);
    refused(&cy, "not-allowed");
    assert_eq!(last(), before, "nothing was recorded");

    let back = place.run(&["datum", "remove", &removal, "--by", "Bob", "--view", "bobs"]);
    assert!(back.out.contains("brought_back: work"), "{}", back.out);
    assert!(place.run(&["view", "list"]).done().contains("work"));
    remove("main").done();
    assert!(!place.run(&["view", "list"]).done().contains("work"));
}

/// store#R25, R30, R31, reach#R897: an alias stands for the same person as their name, with no view in use too.
#[test]
fn an_alias_makes_no_second_person() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place.run(&["alias", "add", "Ada", "boss", "--by", "Ada"]).done();
    place.run(&["view", "add", "b", "--by", "Ada"]).done();
    let ada = text(&asked(&place, &json!({ "do": "views", "including": "Ada" }))["including"]);
    for (typed, name) in [("boss", "c"), ("Boss", "d")] {
        let made = place.json(&["view", "add", name, "--by", "Ada", "--include", typed]);
        assert_eq!(made["includes"], json!([ada]), "{made}");
    }
    let by = place.json(&["view", "add", "e", "--by", "boss", "--include", "boss"]);
    assert_eq!((&by["by"], &by["includes"]), (&json!(ada), &json!([ada])), "{by}");
    let request = json!({ "do": "new-view", "name": "f", "by": "boss", "include": ["boss"] });
    assert_eq!(asked(&place, &request)["by"], ada);
    let having = asked(&place, &json!({ "do": "views", "including": "boss" }));
    assert_eq!(having["including"], ada, "{having}");

    // An alias of one and the name of another is not clear.
    place
        .run(&["view", "add", "g", "--by", "Zed", "--include", "Zed"])
        .done();
    let zed = json!({ "do": "views", "including": "Zed" });
    let zed = text(&asked(&place, &zed)["including"]);
    place
        .run(&["alias", "add", &zed, "boss", "--by", "Zed", "--view", "g"])
        .done();
    let told = place.run(&["view", "add", "h", "--by", "Ada", "--include", "boss"]);
    refused(&told, "several-named");
    assert!(told.out.contains(&ada) && told.out.contains(&zed), "{}", told.out);
    let request = json!({ "do": "new-view", "name": "h", "by": "boss", "include": ["boss"] });
    let told = place.run(&["do", &request.to_string()]);
    refused(&told, "several-named");
    assert!(told.out.contains(&ada) && told.out.contains(&zed), "{}", told.out);
}

/// A store that is made in this process, since that is much quicker for many views or people.
fn made(place: &Place, requests: impl Iterator<Item = Value>) {
    let mut store = dna::sqlite::Sqlite::open(&place.store()).unwrap();
    for (request, at) in requests.zip(1..) {
        let read: dna::api::Request = serde_json::from_value(request).unwrap();
        dna::api::run(&mut store, &read, 1_800_000_000_000_000 + at).unwrap();
    }
}

/// reach#R1177, R1183: a name is found with one question, however many views or people there are.
#[test]
fn many_views_and_many_people_are_read_at_once() {
    let place = Place::new();
    let view = |at: usize| json!({ "do": "new-view", "name": format!("v{at}"), "by": format!("P{at}"), "include": [format!("P{at}")] });
    made(&place, (1..=300).map(view));
    let since = std::time::Instant::now();
    let told = place.run(&["init", "--by", "P299"]).done();
    assert!(told.contains("view: v299 ("), "{told}");
    assert!(since.elapsed().as_secs() < 5, "{:?}", since.elapsed());

    let place = Place::new();
    let people: Vec<String> = (1..=1000).map(|at| format!("P{at}")).collect();
    made(
        &place,
        [json!({ "do": "new-view", "name": "big", "by": "P1", "include": people })].into_iter(),
    );
    let since = std::time::Instant::now();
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
        .run(&["view", "remove", "work", "--by", "Ada", "--view", "main"])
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
    assert!(place.run(&["view", "list"]).done().contains("work"));
}

/// store#R31, reach#R895: a name of several offers a change of a view for each of them.
#[test]
fn a_change_with_a_name_of_several_offers_each() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let two = json!({ "do": "new-view", "name": "two", "by": "Zed", "include": ["Zed"] });
    asked(&place, &two);
    let zed = text(&asked(&place, &json!({ "do": "views", "including": "Zed" }))["including"]);
    let other = asked(
        &place,
        &json!({ "do": "capture", "by": zed, "datums": [{ "content": "Ada" }] }),
    );
    let other = text(&other["ids"][0]);
    place
        .run(&["view", "change", "two", "--include", &other, "--by", "Zed"])
        .done();
    asked(
        &place,
        &json!({ "do": "new-view", "name": "three", "by": zed, "include": [zed] }),
    );
    let told = place.run(&["view", "change", "three", "--include", "Ada", "--by", "Zed"]);
    refused(&told, "several-named");
    let offers = told.help();
    let changes: Vec<&String> = offers
        .iter()
        .filter(|one| one.contains("view change three --include"))
        .collect();
    assert_eq!(changes.len(), 2, "{}", told.out);
    assert!(changes.iter().any(|one| one.contains(&other)), "{}", told.out);
    place.follow(changes[1], &zed).done();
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
fn init_again_finds_who_is_included() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place.run(&["datum", "add", "Note", "--by", "Ada"]).done();
    let ada = text(&asked(&place, &json!({ "do": "views", "including": "Ada" }))["including"]);
    let alias = place.run(&["alias", "add", "Note", "Ada", "--by", &ada]);
    assert_eq!(alias.status, 0, "{}", alias.out);
    let again = place.run(&["init", "--by", "Ada"]);
    assert!(again.out.contains(&format!("by: Ada ({ada})")), "{}", again.out);

    let other = asked(
        &place,
        &json!({ "do": "capture", "by": ada, "datums": [{ "content": "Ada" }] }),
    );
    let other = text(&other["ids"][0]);
    asked(
        &place,
        &json!({ "do": "change-view", "view": "main", "by": ada, "include": [other] }),
    );
    let told = place.run(&["init", "--by", "Ada"]);
    refused(&told, "several-named");
    let offers = told.help();
    assert!(
        offers.len() == 2
            && [&ada, &other]
                .iter()
                .all(|id| offers.iter().any(|one| one.ends_with(*id))),
        "{offers:?}"
    );
    for one in &offers {
        place.follow(one, "Ada").done();
    }
}

/// reach#R1185: who acts is offered as the author when the removed view alone knows them, by identity or by alias.
#[test]
fn a_removed_view_offers_the_author_that_it_includes() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place
        .run(&["view", "add", "work", "--by", "Bob", "--include", "Bob"])
        .done();
    let bob = text(&asked(&place, &json!({ "do": "views", "including": "Bob" }))["including"]);
    place
        .run(&["alias", "add", "Bob", "chief", "--by", "Bob", "--view", "work"])
        .done();
    place
        .run(&["view", "remove", "work", "--by", "Bob", "--view", "main"])
        .done();
    for by in [bob.as_str(), "Bob", "chief"] {
        let told = place.run(&["datum", "add", "Tea", "--by", by, "--view", "work"]);
        refused(&told, "removed-view");
        assert!(
            told.help()[0].contains(&format!("--by {bob} --view main")),
            "{}",
            told.out
        );
    }
    place
        .follow(
            &place
                .run(&["view", "change", "work", "--include", "Cy", "--by", "chief"])
                .help()[0],
            "",
        )
        .done();
    assert!(place.run(&["view", "list"]).done().contains("work"));
}

/// reach#R1185: a command that says who acts is refused in a removed view before it records anything.
#[test]
fn nothing_is_recorded_in_a_removed_view() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let milk = place.json(&["datum", "add", "Milk", "price=2", "--by", "Ada"]);
    let (milk, price) = (text(&milk["datum"]), text(&milk["facts"][0]["fact"]));
    let made = place.json(&["view", "add", "work", "--by", "Ada"]);
    let (work, ada) = (text(&made["view"]), text(&made["by"]));
    place
        .run(&["view", "remove", "work", "--by", "Ada", "--view", "main"])
        .done();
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
        &["thread", "post", &milk, "hello"],
        &["datum", "remove", &milk],
        &["view", "add", "new", "--include", &ada],
        &["inbox"],
    ] {
        let told = place.run(&[typed, &["--by", &ada, "--view", &work]].concat());
        refused(&told, "removed-view");
        assert_eq!(all(), before, "{typed:?}");
    }
    for typed in [
        &["datum", "show", &milk][..],
        &["fact", "show", &price],
        &["fact", "show", &milk, "--history"],
        &["view", "show", &work],
    ] {
        let mut typed = typed.to_vec();
        if typed[0] != "view" {
            typed.extend(["--view", &work]);
        }
        place.run(&typed).done();
    }
}

/// capture#R1141, forget#R1166, reach#R1181: the first view always stays, and no command that cannot work is offered.
#[test]
fn the_first_view_always_stays() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let ada = asked(&place, &json!({ "do": "views", "including": "Ada" }));
    let (main, ada) = (text(&ada["views"][0]["id"]), text(&ada["including"]));
    let erase = json!({ "do": "erase", "datums": [main], "by": ada, "what": "whole" }).to_string();
    let capture = json!({ "do": "capture", "by": ada, "datums": [{ "connects": { "removes": main } }] }).to_string();
    let check = |told: Told, asked: &str| {
        refused(&told, "view-stays");
        let said = format!("main ({main}) is a built-in view and cannot be {asked}");
        assert!(told.out.contains(&said), "{}", told.out);
        for one in told.help() {
            place.follow(&one, "Ada").done();
        }
    };
    let stays = || {
        for typed in [
            &["view", "remove", "main", "--by", "Ada"][..],
            &["view", "remove", &main, "--by", "Ada"],
            &["view", "remove", "main", "--by", "Ada", "--view", "main"],
            &["datum", "remove", "main", "--by", "Ada", "--view", "main"],
            &["datum", "erase", &main, "--by", "Ada", "--view", "main"],
            &["datum", "erase", &main, "--by", "Ada", "--view", "main", "--yes"],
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
    let remove = ["view", "remove", "main", "--by", "Ada"];
    check(place.run_in("work", &remove), "removed");
    check(place.run(&[&remove[..], &["--view", "work"]].concat()), "removed");
    place.run(&["view", "remove", "work", "--by", "Ada"]).done();
    stays();
    // It is so for somebody whom the view does not include too, who could not remove it once included.
    check(place.run(&["view", "remove", "main", "--by", "Bob"]), "removed");
    // Nothing is done in a view that was removed, also when it is named by its identity.
    place
        .run(&["view", "add", "side", "--by", "Ada", "--view", "main"])
        .done();
    for goes in ["side", "main"] {
        let remove = ["view", "remove", goes, "--by", "Ada"];
        refused(&place.run(&[&remove[..], &["--view", &work]].concat()), "removed-view");
        refused(&place.run_in(&work, &remove), "removed-view");
    }
}

/// capture#R1141: of two views that are removed at once, each asked in the other by its identity, the first one stays.
#[test]
fn of_two_views_removed_at_once_the_first_one_stays() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let there = || text(&asked(&place, &json!({ "do": "views" }))["views"][0]["id"]);
    let main = there();
    for turn in 0..10 {
        let other = text(&place.json(&["view", "add", &format!("v{turn}"), "--by", "Ada", "--view", &main])["view"]);
        let go = |goes: &str, used: &str| place.run(&["view", "remove", goes, "--by", "Ada", "--view", used]);
        let told = std::thread::scope(|scope| {
            let first = scope.spawn(|| go(&main, &other));
            let second = scope.spawn(|| go(&other, &main));
            [first.join().unwrap(), second.join().unwrap()]
        });
        assert_eq!(told[0].status, 1, "{}", told[0].out);
        assert_eq!((told[1].status, there()), (0, main.clone()), "{}", told[1].out);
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
        .run(&["datum", "erase", &work, "--by", &ada, "--view", "main", "--yes"])
        .done();
    for told in [
        place.run(&["view", "show", &work]),
        place.run(&["datum", "add", "Tea", "--by", &ada, "--view", &work]),
        place.run(&["view", "change", &work, "--include", "Bo", "--by", &ada]),
        place.run(&["view", "remove", &work, "--by", &ada, "--view", "main"]),
    ] {
        assert!(told.out.contains("erased for good"), "{}", told.out);
        assert!(!told.out.contains("datum remove"), "{}", told.out);
        for one in told.help() {
            place.follow(&one, &ada).done();
        }
    }
    // R1179: its name went with it, so another view can have it.
    place
        .run(&["view", "add", "work", "--by", "Ada", "--view", "main"])
        .done();
}

/// reach#R1177: what `init` offers works as it stands, whomever else the text can mean.
#[test]
fn what_init_offers_is_done_as_the_same_person() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let ada = text(&asked(&place, &json!({ "do": "views", "including": "Ada" }))["including"]);
    place.run(&["datum", "add", "Note", "--by", "Ada"]).done();
    place.run(&["alias", "add", "Note", "Ada", "--by", &ada]).done();
    let told = place.run(&["init", "--by", "Ada"]);
    let offers = told.help();
    assert_eq!(offers[0], format!("export DNA_BY={ada}"), "{}", told.out);
    for one in &offers {
        place.follow(one, "").done();
    }

    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place
        .run(&["view", "change", "main", "--include", "Bob", "--by", "Ada"])
        .done();
    place.run(&["alias", "add", "Bob", "Ada", "--by", "Ada"]).done();
    let told = place.run(&["init", "--by", "Ada"]);
    refused(&told, "several-named");
    assert!(
        told.out.contains("can mean 2 persons: Ada (") && told.out.contains("and Bob ("),
        "{}",
        told.out
    );
    assert_eq!(told.help().len(), 2, "{}", told.out);
    for one in told.help() {
        let id = one.rsplit(' ').next().unwrap().to_owned();
        let told = place.follow(&one, "");
        assert!(told.out.contains(&format!("({id})")), "{}", told.out);
        // The last one includes somebody else, and is the same for both.
        for next in &told.help()[..2] {
            place.follow(next, "").done();
        }
    }
}

/// reach#R1177: when no view includes the person, and their name stands for something there already, that is told, and
/// each command says by an identity what it includes.
#[test]
fn init_tells_what_a_name_stands_for_that_no_view_includes() {
    let place = Place::new();
    place.run(&["init", "--by", "Bob"]).done();
    place.run(&["datum", "add", "Note", "--by", "Bob"]).done();
    place.run(&["alias", "add", "Note", "Ada", "--by", "Bob"]).done();
    let note = place.json(&["alias", "show", "Ada"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let told = place.run(&["init", "--by", "Ada"]);
    refused(&told, "not-included");
    assert!(told.out.contains(&format!("stands for Note ({note})")), "{}", told.out);
    assert_eq!(
        help(&told),
        [format!("dna view change main --include {note} --by <your-identity>")]
    );
    place.follow(&told.help()[0], "Bob").done();

    for _ in 0..2 {
        place.run(&["datum", "add", "Cy", "--by", "Bob"]).done();
    }
    let told = place.run(&["init", "--by", "Cy"]);
    refused(&told, "not-included");
    assert_eq!(told.help().len(), 2, "{}", told.out);
    place.follow(&told.help()[1], "Bob").done();
    place.run(&["init", "--by", "Cy"]).done();
}

/// reach#R896, R1173: no command that is offered would remove the view that always stays.
#[test]
fn nothing_offers_to_remove_the_first_view() {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    let work = text(&place.json(&["view", "add", "work", "--by", "Ada"])["view"]);
    let told = place.run(&["view", "change", "main", "--exclude", "Ada", "--by", "Ada"]);
    refused(&told, "nothing-included");
    assert_eq!(told.help().len(), 1, "{}", told.out);
    place.follow(&told.help()[0], "Ada").done();
    let told = place.run(&["view", "change", "work", "--exclude", "Ada", "--by", "Ada"]);
    refused(&told, "nothing-included");
    assert_eq!(help(&told)[1], "dna view remove work --by Ada --view main");
    place.follow(&told.help()[1], "Ada").done();
    refused(&place.run(&["view", "show", "work"]), "removed-view");
    assert!(place.run(&["view", "show", &work]).out.contains("became: removed"));

    // An older store, whose first view was removed. DNA records that now only before the datum is said to be a view.
    let place = Place::new();
    let capture = |by: &str, datums: Value| {
        let ask = json!({ "do": "capture", "by": by, "datums": datums }).to_string();
        text(&place.json(&["do", &ask])["ids"][0])
    };
    let ada = capture("#ada", json!([{ "key": "ada", "content": "Ada" }]));
    let old = capture(
        &ada,
        json!([{ "key": "view", "content": "old" }, { "connects": { "view": "#view", "includes": ada } }]),
    );
    let removal = capture(&ada, json!([{ "connects": { "removes": old } }]));
    capture(&ada, json!([{ "connects": { "typed": old, "type": "view" } }]));
    place
        .run(&["view", "add", "main", "--by", &ada, "--include", &ada])
        .done();
    let back = text(&place.json(&["datum", "remove", &removal, "--by", &ada, "--view", "main"])["removal"]);
    for told in [
        place.run(&["datum", "show", &removal, "--view", "main"]),
        place.run(&["datum", "remove", &removal, "--by", &ada, "--view", "main"]),
    ] {
        assert!(told.out.contains(&back), "{}", told.out);
        assert!(!told.out.contains("dna datum remove"), "{}", told.out);
        for one in told.help() {
            place.follow(&one, &ada).done();
        }
    }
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
