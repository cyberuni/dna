//! What was worked out from something, and whether it still stands: `.agents/spec/store/reach` R1080 to R1083.

use super::captured;
use super::names::Ada;
use proptest::prelude::*;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// What the column `stale` says of a field of a thing.
fn stale(ada: &Ada, thing: &str, field: &str) -> Value {
    let shown = ada.json(&["fact", "show", thing, field]);
    let facts = shown["facts"].as_array().unwrap();
    assert_eq!(facts.len(), 1, "{shown}");
    assert!(facts[0].get("state").is_some(), "R1081: {shown}");
    facts[0]["stale"].clone()
}

fn trip() -> (Ada, String) {
    let ada = Ada::new();
    let trip = ada.add(&["Trip", "hotel=Hilton", "flight=10", "--alias", "trip"]);
    ada.done(&[
        "fact",
        "add",
        "trip",
        "summary=Stay at the Hilton",
        "--derived-from",
        "trip",
    ]);
    (ada, trip)
}

fn sources(ada: &Ada, fact: &Value) -> Value {
    ada.got(fact.as_str().unwrap())["connects"]["derived_from"].clone()
}

#[test]
fn each_command_that_says_something_can_name_what_it_was_worked_out_from() {
    let ada = Ada::new();
    let [one, two] = ["One", "Two"].map(|name| ada.add(&[name]));
    let from = ["--derived-from", "One", "--derived-from", &two];
    // Each fact names them.
    let made = ada.json(&[&["datum", "add", "Sum", "a=1", "b=2"][..], &from].concat());
    for fact in made["facts"].as_array().unwrap() {
        assert_eq!(sources(&ada, &fact["fact"]), json!([one, two]), "R1080");
    }
    let found = |source: &str| ada.json(&["datum", "search", "--derived-from", source]);
    let sum = &found("One")["answers"][0]["datums"][0];
    assert_eq!(sum["id"], made["datum"], "R1080");
    let of = |one: &Value| one["content"].clone();
    let fits: Vec<Value> = sum["fits"].as_array().unwrap().iter().map(of).collect();
    assert!(
        !fits.contains(&json!("Sum")),
        "R1080: the name was not worked out: {fits:?}"
    );
    // Without a fact, the name does.
    let made = ada.json(&["datum", "add", "Best season", "--derived-from", "One"]);
    let first = &found("One")["answers"][0]["datums"][0];
    assert_eq!(
        (&first["id"], &first["fits"][0]["content"]),
        (&made["datum"], &json!("Best season")),
        "R1080"
    );

    let added = ada.json(&["fact", "add", "Sum", "c=3", "--derived-from", "Two"]);
    let c = added["keys"]["fact"].clone();
    assert_eq!(sources(&ada, &c), json!([two]), "R1080");
    // A change keeps them, by the field and by the fact, and with others too.
    let changed = ada.json(&["fact", "change", "Sum", "c=4", "a=5"]);
    assert_eq!(sources(&ada, &changed["fact"]), json!([two]), "R1080");
    assert_eq!(sources(&ada, &changed["also"][0]), json!([one, two]), "R1080");
    let id = changed["fact"].as_str().unwrap().to_owned();
    let changed = ada.json(&["fact", "change", &id, "6"]);
    assert_eq!(sources(&ada, &changed["fact"]), json!([two]), "R1080");
    // Unless others are named.
    let changed = ada.json(&["fact", "change", "Sum", "c=7", "--derived-from", "One"]);
    assert_eq!(sources(&ada, &changed["fact"]), json!([one]), "R1080");
    let corrected = ada.json(&["fact", "correct", "Sum", "c=8", "--derived-from", &two]);
    assert_eq!(sources(&ada, &corrected["fact"]), json!([two]), "R1080");
    assert_eq!(stale(&ada, "Sum", "c"), Value::Null, "R1081");
    // A correction that names none is a kept answer all the same.
    ada.done(&["fact", "correct", "Sum", "c=9"]);
    assert_eq!(stale(&ada, "Sum", "c"), Value::Null, "R1080");
}

#[test]
fn a_source_that_is_nobody_is_refused_and_a_step_keeps_the_option() {
    let ada = Ada::new();
    ada.add(&["One"]);
    ada.add(&["Twin"]);
    ada.add(&["Twin"]);
    ada.add(&["Sum", "a=1"]);
    for typed in [
        &["datum", "add", "x"][..],
        &["datum", "add", "x", "a=1"],
        &["fact", "add", "Sum", "b=1"],
        &["fact", "change", "Sum", "a=2"],
        &["fact", "correct", "Sum", "a=2"],
    ] {
        for (source, cause) in [("nobody", "not-named"), ("Twin", "several-named")] {
            ada.refused(&[typed, &["--derived-from", source]].concat(), cause);
        }
    }
    let kept = "--derived-from One";
    for typed in [
        &["datum", "add", "Two", "words", "--derived-from", "One"][..],
        &["datum", "add", "x", "friend=@nobody", "--derived-from", "One"],
        &["fact", "add", "Sum", "note=two", "words", "--derived-from", "One"],
        &["fact", "add", "Sum", "b =1", "--derived-from", "One"],
        &["fact", "add", "lone", "--derived-from", "One"],
        &["fact", "change", "Sum", "zz=1", "--derived-from", "One"],
        &["fact", "change", "Sum", "a=two", "words", "--derived-from", "One"],
        &["fact", "correct", "Sum", "a=@nobody", "--derived-from", "One"],
        &[
            "fact",
            "change",
            "Sum",
            "a=1",
            "--starts",
            "2026-01-01",
            "--derived-from",
            "One",
        ],
    ] {
        let told = ada.run(typed);
        assert_ne!(told.status, 0, "{typed:?}");
        assert!(
            told.help().iter().any(|one| one.contains(kept)),
            "R1080: {typed:?}: {}",
            told.out
        );
        let last = told.help().pop().unwrap();
        assert_eq!(ada.follow(&last).status, 0, "R1080: {last}");
    }
}

#[test]
fn a_text_says_that_it_is_stale_and_why() {
    let (ada, trip) = trip();
    let told = ada.run(&["datum", "show", "trip"]);
    assert!(
        told.out.contains("\nderived_from_it: 1 thing or note\n"),
        "R1082: {}",
        told.out
    );
    assert!(!told.out.contains("stale"), "R1081: {}", told.out);
    assert!(!told.help().iter().any(|one| one.contains("--stale")), "R1082");
    assert_eq!(stale(&ada, "trip", "summary"), Value::Null, "R1081");
    assert!(found(&ada).is_empty());

    ada.done(&["fact", "change", "trip", "hotel=Ritz"]);
    assert_eq!(stale(&ada, "trip", "summary"), "hotel was Hilton, now Ritz", "R1081");
    for typed in [
        &["datum", "show", "trip"][..],
        &["fact", "show", "trip"],
        &["fact", "show", "trip", "summary"],
        &["fact", "show", "trip", "--history"],
        &["fact", "show", "trip", "summary", "--history"],
        &["datum", "search", "--stale"],
        &["datum", "search", "Hilton", "--stale"],
        &["datum", "search", "--derived-from", "trip"],
        &["datum", "show", "trip", "--history"],
    ] {
        let told = ada.run(typed);
        assert!(
            told.out.contains("stale") && told.out.contains("\"hotel was Hilton, now Ritz\""),
            "R1081: {typed:?}: {}",
            told.out
        );
        ada.follow_all(&told);
    }
    assert_eq!(found(&ada), [trip.as_str()], "R1077");
    let told = ada.run(&["datum", "show", "trip"]);
    assert!(
        told.out
            .contains("\nderived_from_it: 1 thing or note\nstale_from_it: 1 thing or note\n"),
        "R1082: {}",
        told.out
    );
    assert!(
        told.help()
            .iter()
            .any(|one| one.contains("--derived-from trip --stale")),
        "R1082"
    );
    let json = ada.json(&["datum", "show", "trip"]);
    assert_eq!(
        (&json["derived_from_it_count"], &json["stale_from_it_count"]),
        (&json!(1), &json!(1)),
        "R1082"
    );
    let facts = json["facts"].as_array().unwrap();
    let kept: Vec<&Value> = facts.iter().filter(|one| one.get("state").is_some()).collect();
    assert_eq!((kept.len(), &kept[0]["state"]), (1, &json!("stale")), "R1081: {json}");
    assert_eq!(kept[0]["because"][0]["cause"], "changed", "R1081");
    // At a moment in the world, nothing is said of it.
    let then = ada.json(&["datum", "show", "trip", "--at", "2199-01-01"]);
    assert!(
        then.get("derived_from_it_count").is_none() && !then.to_string().contains("\"state\""),
        "R1081, R1082: {then}"
    );

    // Said again, it is fresh. A change that names no source keeps it.
    ada.done(&["fact", "change", "trip", "summary=Stay at the Ritz"]);
    assert_eq!(stale(&ada, "trip", "summary"), Value::Null, "R1081");
    assert!(found(&ada).is_empty(), "R1081");
    ada.done(&["fact", "remove", "trip", "hotel"]);
    assert_eq!(stale(&ada, "trip", "summary"), "hotel was Ritz, now nothing", "R1081");
}

fn found(ada: &Ada) -> Vec<String> {
    let json = ada.json(&["datum", "search", "--stale"]);
    let all = json["answers"][0]["datums"].as_array().unwrap().iter();
    all.map(|one| one["id"].as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_reasons_name_what_changed() {
    let (ada, _) = trip();
    let ben = ada.add(&["Ben"]);
    // One more value beside the one that stays.
    ada.done(&["fact", "add", "trip", "hotel=Inn"]);
    assert_eq!(
        stale(&ada, "trip", "summary"),
        "hotel was Hilton, now Hilton / Inn",
        "R1081"
    );
    // A link is shown by its name.
    ada.done(&["fact", "add", "trip", "guide=@Ben"]);
    let told = stale(&ada, "trip", "summary");
    let told = told.as_str().unwrap();
    assert!(
        told.contains("guide was nothing, now Ben") && !told.contains(&ben),
        "R1081: {told}"
    );
    // Three are told, and how many more there are.
    for at in 0..4 {
        ada.done(&["fact", "add", "trip", &format!("extra{at}={at}")]);
    }
    let out = ada.done(&["fact", "show", "trip", "summary"]);
    assert!(out.contains("; and 3 more, --limit all shows all"), "R1081: {out}");
    let out = ada.done(&["fact", "show", "trip", "summary", "--limit", "all"]);
    for part in ["extra0 was nothing, now 0", "extra3 was nothing, now 3", "guide was"] {
        assert!(out.contains(part), "R1081: {out}");
    }
    // A correction, of two things.
    let two = ada.add(&["Two", "size=1"]);
    ada.add(&["One", "size=1"]);
    ada.done(&[
        "datum",
        "add",
        "Both",
        "sum=2",
        "--derived-from",
        "One",
        "--derived-from",
        &two,
    ]);
    ada.done(&["fact", "correct", "Two", "size=2"]);
    assert_eq!(
        stale(&ada, "Both", "sum"),
        "Two: size was 1, now 2",
        "R1081: another thing is named"
    );
    ada.done(&["fact", "change", "One", "size=3"]);
    let told = stale(&ada, "Both", "sum");
    let told = told.as_str().unwrap();
    assert!(
        told.contains("One: size was 1, now 3") && told.contains("Two: size was 1, now 2"),
        "R1081: {told}"
    );
    // What rests on it is stale by it.
    ada.done(&["datum", "add", "Report", "says=x", "--derived-from", "Both"]);
    let told = stale(&ada, "Report", "says");
    assert!(told.as_str().unwrap().contains("sum is stale itself"), "R1081: {told}");
}

#[test]
fn members_corrections_and_erasure_are_told_apart() {
    let ada = Ada::new();
    let team = ada.add(&["Team"]);
    ada.done(&["list", "change", "Team", "--add", "Ann"]);
    ada.done(&["datum", "add", "About the team", "size=1", "--derived-from", "Team"]);
    ada.done(&["list", "change", "Team", "--add", "Bob"]);
    assert_eq!(stale(&ada, "About the team", "size"), "Bob is new in Team", "R1081");

    let note = ada.content("a note");
    ada.done(&["datum", "add", "Of the note", "says=x", "--derived-from", &note]);
    let other = json!({ "by": ada.me, "datums": [{ "content": "new", "connects": { "replaces": note } }] });
    ada.done(&["request", &captured(&other.to_string())]);
    assert_eq!(stale(&ada, "Of the note", "says"), "a note was corrected", "R1081");

    ada.add(&["Secret", "code=1234"]);
    ada.done(&["datum", "add", "Of the secret", "says=x", "--derived-from", "Secret"]);
    let code = ada.json(&["fact", "show", "Secret", "code"])["facts"][0]["fact"].clone();
    ada.done(&["datum", "erase", code.as_str().unwrap(), "--yes"]);
    assert_eq!(stale(&ada, "Of the secret", "says"), "Secret: code was erased", "R1081");

    // Whoever recorded the source, it is counted (store#R1204).
    let eve = ada.add(&["Eve"]);
    let said = ada.json(&["fact", "add", &team, "mood=low", "--by", &eve]);
    let said = said["keys"]["fact"].as_str().unwrap();
    ada.done(&["datum", "add", "Of Eve", "says=x", "--derived-from", said]);
    let shown = ada.json(&["fact", "show", "Of Eve", "says"]);
    assert_eq!(shown["facts"][0]["state"], "fresh", "R1081: {shown}");
}

#[test]
fn a_datum_whose_name_or_text_was_worked_out_has_a_line() {
    let ada = Ada::new();
    let sales = ada.add(&["Sales", "spring=9"]);
    let best = ada.add(&["Spring was best", "--derived-from", "Sales"]);
    let note = json!({ "by": ada.me, "datums": [{ "content": "of 0.1.0", "connects": { "derived_from": sales } }] });
    let note = ada.json(&["request", &captured(&note.to_string())])["ids"][0].clone();
    let note = note.as_str().unwrap();
    for id in [best.as_str(), note] {
        let json = ada.json(&["datum", "show", id]);
        assert_eq!(
            (&json["state"], &json["stale"]),
            (&json!("fresh"), &Value::Null),
            "R1081"
        );
    }
    assert!(ada.json(&["datum", "show", &sales]).get("state").is_none(), "R1081");
    ada.done(&["fact", "correct", "Sales", "spring=2"]);
    for id in [best.as_str(), note] {
        let told = ada.run(&["datum", "show", id]);
        assert!(
            told.out.contains("\nstale: \"Sales: spring was 9, now 2\"\n"),
            "R1081: {}",
            told.out
        );
        ada.follow_all(&told);
        assert_eq!(
            ada.json(&["datum", "show", id])["stale"],
            "Sales: spring was 9, now 2",
            "R1081"
        );
    }
    let mut stale = found(&ada);
    stale.sort();
    let mut all = [best, note.to_owned()];
    all.sort();
    assert_eq!(stale, all, "R1083: a note of 0.1.0 is found as any other");
}

#[test]
fn the_group_answer_is_gone_and_each_command_tells_its_new_form() {
    let ada = Ada::new();
    let one = ada.add(&["One"]);
    ada.add(&["Two", "said=x", "--derived-from", "One"]);
    let fact = ada.json(&["fact", "show", "Two", "said"])["facts"][0]["fact"].clone();
    let fact = fact.as_str().unwrap();
    let view = "--view chat";
    for (typed, new) in [
        (&["answer"][..], vec![format!("datum search --stale {view}")]),
        (&["answer", "list"], vec![format!("datum search --stale {view}")]),
        (
            &["answer", "list", "--state", "stale", "--most", "3"],
            vec![format!("datum search --stale {view}")],
        ),
        (
            &["answer", "list", "One", "Two"],
            vec![
                format!("datum search --derived-from One {view}"),
                format!("datum search --derived-from Two {view}"),
            ],
        ),
        (
            &["answer", "check", &one, "Two"],
            vec![format!("datum show {one} {view}"), format!("datum show Two {view}")],
        ),
        (
            &["answer", "keep", "All well", "--from", "One", "--from", "Two"],
            vec![format!(
                "datum add 'All well' --derived-from One --derived-from Two --by Ada {view}"
            )],
        ),
        (
            &["answer", "keep", "a=b", "--from", "One", "--replaces", fact],
            vec![
                format!("datum add a=b --derived-from One --by Ada {view}"),
                format!("fact change {fact} '=a=b' --derived-from One --by Ada {view}"),
            ],
        ),
    ] {
        ada.not_understood(typed);
        let told = ada.run(typed);
        let help = told.help();
        assert_eq!(help.len(), new.len(), "R1083: {}", told.out);
        for (offered, new) in help.iter().zip(&new) {
            assert!(offered.ends_with(new), "R1083: {offered} is not {new}");
        }
        ada.follow_all(&told);
    }
    assert_eq!(
        ada.json(&["fact", "show", fact])["facts"][0]["became"],
        "changed",
        "R1083"
    );
    // The requests stay.
    let derived = json!({ "do": "derived", "from": [one], "asked": { "view": "chat" } });
    let out = ada.done(&["request", &derived.to_string()]);
    assert!(out.starts_with("answers["), "R1083: {out}");
    ada.follow_all(&ada.run(&["request", &derived.to_string()]));
}

/// R1081: a field that holds many values does not fill the answer (dna#132).
#[test]
fn a_reason_with_many_values_counts_them() {
    let ada = Ada::new();
    ada.add(&["Ann", "--alias", "ann", "job=nurse"]);
    let text = ada.add(&["Ann is a nurse.", "--derived-from", "ann"]);
    ada.done(&["fact", "add", "ann", "note=n0"]);
    let shown = |full: &[&str]| ada.done(&[&["datum", "show", &text][..], full].concat());
    assert!(
        shown(&[]).contains("Ann: note was nothing, now n0"),
        "R1081: {}",
        shown(&[])
    );
    ada.done(&["fact", "add", "ann", "note=n1"]);
    assert!(
        shown(&[]).contains("Ann: note: 2 new, n0 / n1"),
        "R1081: {}",
        shown(&[])
    );
    for at in 2..40 {
        ada.done(&["fact", "add", "ann", &format!("note=n{at}")]);
    }
    let told = shown(&[]);
    assert!(
        told.contains("Ann: note: 40 new, such as n0 / n1 / n2"),
        "R1081: {told}"
    );
    assert!(!told.contains("/ n3") && told.contains("--limit all"), "R1081: {told}");
    assert!(
        shown(&["--limit", "all"]).contains("n3 / n4 / n5"),
        "R1081: {}",
        shown(&["--limit", "all"])
    );
    let found = ada.done(&["datum", "search", "--stale"]);
    assert!(
        found.contains("40 new, such as n0 / n1 / n2") && !found.contains("/ n3"),
        "R1081: {found}"
    );
    let json = ada.json(&["datum", "show", &text]);
    assert!(json["stale"].as_str().unwrap().contains("n39"), "R1081: {json}");
    assert_eq!(json["because"][0]["now"].as_array().unwrap().len(), 40, "R1081");
    // One of many changes, and then of many some go.
    let second = ada.add(&["Ann has many notes.", "--derived-from", "ann"]);
    let shown = |full: &[&str]| ada.done(&[&["datum", "show", &second][..], full].concat());
    let notes = ada.json(&["fact", "show", "ann", "note"])["facts"].clone();
    let fact = |value: &str| {
        let one = notes.as_array().unwrap().iter().find(|one| one["value"] == value);
        one.unwrap()["fact"].as_str().unwrap().to_owned()
    };
    ada.done(&["fact", "correct", &fact("n39"), "other"]);
    assert!(
        shown(&[]).contains("note: 1 new, other, 1 gone, n39"),
        "R1081: {}",
        shown(&[])
    );
    for at in 0..4 {
        ada.done(&["fact", "remove", &fact(&format!("n{at}"))]);
    }
    assert!(shown(&[]).contains("5 gone, such as "), "R1081: {}", shown(&[]));
    let whole = shown(&["--limit", "all"]);
    assert!(
        whole.contains("5 gone, n") && !whole.contains("such as"),
        "R1081: {whole}"
    );
}

/// R1081: values that are said again are the same ones, and of many only the first are named.
#[test]
fn a_value_that_was_said_again_is_told_as_that() {
    let ada = Ada::new();
    ada.add(&["Ann", "--alias", "ann", "note=n0"]);
    let one = ada.add(&["Ann has a note.", "--derived-from", "ann"]);
    ada.done(&["fact", "add", "ann", "note=n0"]);
    assert_eq!(
        stale(&ada, &one, "dna:name"),
        "Ann: note is n0 still, and was said again",
        "R1081"
    );
    for at in 1..5 {
        ada.done(&["fact", "add", "ann", &format!("note=n{at}")]);
    }
    let many = ada.add(&["Ann has many notes.", "--derived-from", "ann"]);
    ada.done(&["fact", "add", "ann", "note=n4"]);
    let shown = |full: &[&str]| ada.done(&[&["datum", "show", &many][..], full].concat());
    let short = shown(&[]);
    assert!(
        short.contains("note is n0 / n1 / n2 and 2 more still, and was said again; --limit all"),
        "R1081: {short}"
    );
    let whole = shown(&["--limit", "all"]);
    assert!(
        whole.contains("note is n0 / n1 / n2 / n3 / n4 still, and was said again"),
        "R1081: {whole}"
    );
}

/// R1081: what was there before a fact was corrected or changed is not new.
#[test]
fn a_changed_fact_counts_only_what_came_in_its_place() {
    for change in ["correct", "change"] {
        let ada = Ada::new();
        ada.add(&["Eel"]);
        let few = ada.add(&["Few"]);
        for at in 1..6 {
            ada.done(&["fact", "add", "Eel", &format!("note=v{at}")]);
        }
        ada.done(&["fact", "add", "Few", "note=v1"]);
        ada.done(&["fact", "add", &few, "note=v2"]);
        let fact = |thing: &str, value: &str| {
            let shown = ada.json(&["fact", "show", thing, "note"]);
            let facts = shown["facts"].as_array().unwrap();
            let one = facts.iter().find(|one| one["value"] == value);
            one.unwrap_or_else(|| panic!("{shown}"))["fact"]
                .as_str()
                .unwrap()
                .to_owned()
        };
        let (second, one) = (fact("Eel", "v2"), fact("Few", "v1"));
        // A fact named by its identity is what the text rests on, and not its thing.
        let of_many = ada.add(&["Of many", "--derived-from", &second]);
        let of_few = ada.add(&["Of few", "--derived-from", &one]);
        ada.done(&["fact", change, &second, "w2"]);
        ada.done(&["fact", change, &one, "w1"]);
        assert_eq!(
            stale(&ada, &of_many, "dna:name"),
            "Eel: note: 1 new, w2, 1 gone, v2",
            "R1081: {change}"
        );
        assert_eq!(
            stale(&ada, &of_few, "dna:name"),
            "Few: note was v2 / v1, now v2 / w1",
            "R1081: {change}"
        );
        // Nothing was left out, so `--limit all` shows no more (F119).
        let shown = ada.done(&["datum", "show", &of_many]);
        assert!(!shown.contains("shows all"), "R1081: {shown}");
    }
}

/// R1081: the same values are the same in any order.
#[test]
fn values_that_came_back_in_another_order_are_the_same() {
    let ada = Ada::new();
    ada.add(&["Ann", "note=a"]);
    ada.done(&["fact", "add", "Ann", "note=b"]);
    let text = ada.add(&["Two notes", "--derived-from", "Ann"]);
    let shown = ada.json(&["fact", "show", "Ann", "note"]);
    for fact in shown["facts"].as_array().unwrap() {
        ada.done(&["fact", "remove", fact["fact"].as_str().unwrap()]);
    }
    ada.done(&["fact", "add", "Ann", "note=b"]);
    ada.done(&["fact", "add", "Ann", "note=a"]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Ann: note is a / b still, and was said again",
        "R1081"
    );
}

/// R1081: of two who say the same, one can take it back.
#[test]
fn a_value_that_one_of_two_took_back_was_not_said_again() {
    let ada = Ada::new();
    ada.take_in(&["Bot"]);
    ada.add(&["Eel", "note=x"]);
    ada.done(&["fact", "add", "Eel", "note=x", "--by", "Bot"]);
    let text = ada.add(&["A note", "--derived-from", "Eel"]);
    let shown = ada.json(&["fact", "show", "Eel", "note"]);
    ada.done(&["fact", "remove", shown["facts"][0]["fact"].as_str().unwrap()]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Eel: note is x still, and a fact that said so is gone",
        "R1081"
    );
}

/// R1081: what was recorded before a text, and held only later, was not there when the text was made.
#[test]
fn a_planned_value_that_came_to_hold_is_new() {
    let ada = Ada::new();
    ada.add(&["Trip"]);
    ada.done(&["fact", "add", "Trip", "note=a"]);
    let shown = ada.json(&["fact", "show", "Trip", "note"]);
    let one = shown["facts"][0]["fact"].as_str().unwrap().to_owned();
    ada.done(&["fact", "add", "Trip", "note=z"]);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    let soon = dna::ask::moment::format((now + std::time::Duration::from_secs(4)).as_micros() as i64);
    ada.done(&["fact", "add", "Trip", "note=b", "--since", &soon]);
    let text = ada.add(&["Plan", "--derived-from", &one]);
    // It keeps the sources, as of when they were read (derive#R815).
    ada.done(&["fact", "add", "Trip", "note=c"]);
    ada.done(&["fact", "correct", &text, "dna:name=The plan"]);
    std::thread::sleep(std::time::Duration::from_secs(5));
    ada.done(&["fact", "remove", &one]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(told, "Trip: note was z / a, now z / b / c", "R1081");
}

/// R1081: how many said the same and took it back.
#[test]
fn a_value_that_two_of_three_took_back_counts_them() {
    let ada = Ada::new();
    ada.take_in(&["Bot", "Cat"]);
    ada.add(&["Eel", "note=x"]);
    ada.done(&["fact", "add", "Eel", "note=x", "--by", "Bot"]);
    ada.done(&["fact", "add", "Eel", "note=x", "--by", "Cat"]);
    let text = ada.add(&["A note", "--derived-from", "Eel"]);
    let shown = ada.json(&["fact", "show", "Eel", "note"]);
    for at in [0, 1] {
        ada.done(&["fact", "remove", shown["facts"][at]["fact"].as_str().unwrap()]);
    }
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Eel: note is x still, and 2 facts that said so are gone",
        "R1081"
    );
}

/// R1081: beside a plan that was given up, what holds in the field is told.
#[test]
fn a_plan_that_was_given_up_leaves_what_holds() {
    let ada = Ada::new();
    ada.add(&["Trip", "hotel=Hilton"]);
    ada.done(&["fact", "add", "Trip", "hotel=Ritz", "--since", "2999-01-01"]);
    let shown = ada.json(&["fact", "show", "Trip", "hotel", "--history"]);
    let facts = shown["facts"].as_array().unwrap();
    let plan = facts.iter().find(|one| one["value"] == "Ritz");
    let plan = plan.unwrap_or_else(|| panic!("{shown}"))["fact"].as_str().unwrap();
    let text = ada.add(&["A plan", "--derived-from", plan]);
    ada.done(&["fact", "remove", plan]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Trip: hotel was to be Ritz, now Hilton",
        "R1081"
    );
}

/// R1081: a text can say when its sources were read, by a recording or by a time.
#[test]
fn what_came_after_the_sources_were_read_is_new() {
    let ada = Ada::new();
    ada.add(&["Trip", "note=a"]);
    ada.done(&["fact", "add", "Trip", "note=z"]);
    let shown = ada.json(&["fact", "show", "Trip", "note"]);
    let facts = shown["facts"].as_array().unwrap();
    let id = |value: &str| {
        facts.iter().find(|one| one["value"] == value).unwrap()["fact"]
            .as_str()
            .unwrap()
    };
    let (one, last) = (id("a"), ada.got(id("z"))["recording"].clone());
    ada.done(&["fact", "add", "Trip", "note=b"]);
    let texts: Vec<String> = ["id", "at"]
        .map(|named| {
            let mut datums =
                vec![json!({ "content": "a text", "connects": { "derived_from": [one], "seen_at": ["#t"] } })];
            match named {
                "id" => datums[0]["connects"]["seen_at"] = json!([last["id"]]),
                _ => datums.push(json!({ "key": "t", "content": last["at"] })),
            }
            let request = json!({ "by": ada.me, "datums": datums }).to_string();
            ada.json(&["request", &captured(&request)])["ids"][0]
                .as_str()
                .unwrap()
                .to_owned()
        })
        .into();
    ada.done(&["fact", "remove", one]);
    for text in texts {
        let shown = ada.json(&["datum", "show", &text]);
        assert_eq!(shown["stale"], "Trip: note was z / a, now z / b", "R1081: {shown}");
    }
}

/// The identity of the fact that says this value now, in the field `note`.
fn note_of(ada: &Ada, thing: &str, value: &str) -> String {
    let shown = ada.json(&["fact", "show", thing, "note"]);
    let facts = shown["facts"].as_array().unwrap();
    let one = facts.iter().find(|one| one["value"] == value);
    one.unwrap_or_else(|| panic!("{shown}"))["fact"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// R1081: a value that another fact says now is no new value.
#[test]
fn a_value_beside_the_source_that_was_said_again_is_not_new() {
    let ada = Ada::new();
    ada.add(&["Eel"]);
    for at in 1..6 {
        ada.done(&["fact", "add", "Eel", &format!("note=v{at}")]);
    }
    let second = note_of(&ada, "Eel", "v2");
    let text = ada.add(&["t6", "--derived-from", &second]);
    ada.done(&["fact", "remove", &note_of(&ada, "Eel", "v1")]);
    ada.done(&["fact", "add", "Eel", "note=v1"]);
    ada.done(&["fact", "correct", &second, "w2"]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Eel: note: 1 new, w2, 1 gone, v2",
        "R1081"
    );
}

/// R1081: a plan is told as a plan, and what took its place as what is there now.
#[test]
fn a_plan_that_was_changed_is_not_told_as_if_it_had_held() {
    let ada = Ada::new();
    ada.add(&["Trip", "hotel=Hilton"]);
    ada.done(&["fact", "add", "Trip", "hotel=Ritz", "--since", "2999-01-01"]);
    let shown = ada.json(&["fact", "show", "Trip", "hotel", "--history"]);
    let facts = shown["facts"].as_array().unwrap();
    let plan = facts.iter().find(|one| one["value"] == "Ritz").unwrap()["fact"]
        .as_str()
        .unwrap();
    let text = ada.add(&["A plan", "--derived-from", plan]);
    ada.done(&["fact", "change", plan, "Astoria", "--since", "2998-01-01"]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Trip: hotel was to be Ritz, now Astoria",
        "R1081"
    );
    // The same for another day is no other value.
    let shown = ada.json(&["fact", "show", "Trip", "hotel", "--history"]);
    let facts = shown["facts"].as_array().unwrap();
    let is_plan = |one: &&Value| one["value"] == "Astoria" && one["became"] == "not-yet";
    let plan = facts.iter().find(is_plan).unwrap_or_else(|| panic!("{shown}"));
    let plan = plan["fact"].as_str().unwrap();
    let text = ada.add(&["Another plan", "--derived-from", plan]);
    ada.done(&["fact", "change", plan, "Astoria", "--since", "2997-01-01"]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(
        told, "Trip: hotel was to be Astoria, and is planned for another day",
        "R1081"
    );
    // Recorded again for the same day, it is the same plan.
    let plan = plan_of(&ada, "Trip", "hotel", "Astoria");
    let text = ada.add(&["A third plan", "--derived-from", &plan]);
    let mut connects = ada.got(&plan)["connects"].clone();
    connects["replaces"] = json!([plan]);
    let again = json!({ "by": ada.me, "datums": [{ "content": "Astoria", "connects": connects }] });
    ada.done(&["request", &captured(&again.to_string())]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(told, "Trip: hotel was to be Astoria, and was said again", "R1081");
    // It came true before its day.
    let plan = plan_of(&ada, "Trip", "hotel", "Astoria");
    let text = ada.add(&["A fourth plan", "--derived-from", &plan]);
    ada.done(&["fact", "change", &plan, "Astoria", "--since", "2020-01-01"]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(told, "Trip: hotel was to be Astoria, and holds already", "R1081");
}

/// What somebody does to the field `note` of one thing.
#[derive(Clone, Debug)]
enum Does {
    Add {
        value: usize,
        by: usize,
    },
    Remove(usize),
    Correct(usize, usize),
    Change(usize, usize),
    /// Works out a text, from the thing or from one fact.
    Text(Option<usize>),
}

fn does() -> impl Strategy<Value = Does> {
    prop_oneof![
        4 => (0..6usize, 0..2usize).prop_map(|(value, by)| Does::Add { value, by }),
        2 => any::<usize>().prop_map(Does::Remove),
        1 => (any::<usize>(), 0..6usize).prop_map(|(at, value)| Does::Correct(at, value)),
        1 => (any::<usize>(), 0..6usize).prop_map(|(at, value)| Does::Change(at, value)),
        3 => proptest::option::weighted(0.7, any::<usize>()).prop_map(Does::Text),
    ]
}

/// The values that a reason names or counts: those that it had, that it has, and how it ends when nothing differs.
#[derive(Debug, Default, PartialEq)]
struct Counted {
    gone: BTreeSet<String>,
    new: BTreeSet<String>,
    /// Only named when they are few.
    still: Option<BTreeSet<String>>,
    why: String,
}

fn counted(words: &str) -> Counted {
    let set = |words: &str| -> BTreeSet<String> {
        let all = words.split(" / ").filter(|one| *one != "nothing").map(str::to_owned);
        all.collect()
    };
    let words = words.strip_prefix("Eel: note").unwrap_or_else(|| panic!("{words}"));
    if let Some((was, now)) = words.strip_prefix(" was ").and_then(|words| words.split_once(", now ")) {
        let (was, now) = (set(was), set(now));
        return Counted {
            gone: &was - &now,
            new: &now - &was,
            still: Some(&was & &now),
            why: String::new(),
        };
    }
    if let Some((still, why)) = words
        .strip_prefix(" is ")
        .and_then(|words| words.split_once(" still, and "))
    {
        return Counted {
            still: Some(set(still)),
            why: why.to_owned(),
            ..Default::default()
        };
    }
    let mut counted = Counted::default();
    let words: Vec<&str> = words
        .strip_prefix(": ")
        .unwrap_or_else(|| panic!("{words}"))
        .split(", ")
        .collect();
    for part in words.chunks(2) {
        let (count, what) = part[0].split_once(' ').unwrap();
        let named = set(part[1]);
        assert_eq!(named.len().to_string(), count, "{words:?}");
        match what {
            "new" => counted.new = named,
            _ => counted.gone = named,
        }
    }
    counted
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: std::env::var("HISTORIES").ok().and_then(|all| all.parse().ok()).unwrap_or(6),
        failure_persistence: None,
        max_shrink_iters: 200,
        ..Default::default()
    })]

    /// R1081: each value that a reason counts is counted here once more, from what was done.
    #[test]
    fn a_reason_counts_what_became_of_each_value(steps in proptest::collection::vec(does(), 4..24)) {
        let ada = Ada::new();
        ada.take_in(&["Bot"]);
        ada.add(&["Eel"]);
        // What holds, by the identity of the fact, and each text with its source and what held then.
        let mut holds: BTreeMap<String, String> = BTreeMap::new();
        let mut texts: Vec<(String, Option<String>, BTreeMap<String, String>)> = vec![];
        for step in &steps {
            let pick = |at: usize| holds.keys().nth(at % holds.len().max(1)).cloned();
            match step {
                Does::Add { value, by } => {
                    let by = if *by == 0 { &ada.me } else { "Bot" };
                    ada.done(&["fact", "add", "Eel", &format!("note=v{value}"), "--by", by]);
                }
                Does::Remove(at) => {
                    let Some(fact) = pick(*at) else { continue };
                    ada.done(&["fact", "remove", &fact]);
                }
                Does::Correct(at, value) | Does::Change(at, value) => {
                    let Some(fact) = pick(*at) else { continue };
                    // What already says so is refused.
                    if holds[&fact] == format!("v{value}") {
                        continue;
                    }
                    let how = if matches!(step, Does::Correct(..)) { "correct" } else { "change" };
                    ada.done(&["fact", how, &fact, &format!("v{value}")]);
                }
                Does::Text(from) => {
                    let source = match from {
                        Some(at) => match pick(*at) {
                            None => continue,
                            fact => fact,
                        },
                        None => None,
                    };
                    let text = ada.add(&["A text", "--derived-from", source.as_deref().unwrap_or("Eel")]);
                    texts.push((text, source, holds.clone()));
                    continue;
                }
            }
            let shown = ada.json(&["fact", "show", "Eel", "note", "--limit", "all"]);
            let word = |one: &Value, part: &str| one[part].as_str().unwrap().to_owned();
            let facts = shown["facts"].as_array().unwrap().iter();
            holds = facts.map(|one| (word(one, "fact"), word(one, "value"))).collect();
        }
        let values = |facts: &BTreeMap<String, String>| facts.values().cloned().collect::<BTreeSet<String>>();
        let now = values(&holds);
        for (text, source, held) in &texts {
            let told = stale(&ada, text, "dna:name");
            let went: Vec<&String> = held.keys().filter(|fact| !holds.contains_key(*fact)).collect();
            let came: Vec<&String> = holds.keys().filter(|fact| !held.contains_key(*fact)).collect();
            let then = values(held);
            let (gone, went, is_said_again) = match source {
                Some(fact) if holds.contains_key(fact) => {
                    prop_assert_eq!(&told, &Value::Null, "{:?}", steps);
                    continue;
                }
                Some(fact) => {
                    let value = BTreeSet::from([held[fact].clone()]);
                    (&value - &now, 1, came.iter().any(|fact| value.contains(&holds[*fact])))
                }
                None if went.is_empty() && came.is_empty() => {
                    prop_assert_eq!(&told, &Value::Null, "{:?}", steps);
                    continue;
                }
                None => (&then - &now, went.len(), !came.is_empty()),
            };
            let told = counted(told.as_str().unwrap_or_else(|| panic!("{text} is not stale: {steps:?}")));
            let new = &now - &then;
            let why = match (gone.is_empty() && new.is_empty(), is_said_again, went) {
                (false, ..) => String::new(),
                (true, true, _) => "was said again".into(),
                (true, false, 1) => "a fact that said so is gone".into(),
                (true, false, went) => format!("{went} facts that said so are gone"),
            };
            let still = told.still.is_some().then(|| &now & &then);
            prop_assert_eq!(&told, &Counted { gone, new, still, why }, "{:?}", steps);
        }
    }
}

/// The plan of a field, by its value.
fn plan_of(ada: &Ada, thing: &str, field: &str, value: &str) -> String {
    let shown = ada.json(&["fact", "show", thing, field, "--history"]);
    let facts = shown["facts"].as_array().unwrap();
    let is_plan = |one: &&Value| one["value"] == value && one["became"] == "not-yet";
    let plan = facts.iter().find(is_plan).unwrap_or_else(|| panic!("{shown}"));
    plan["fact"].as_str().unwrap().to_owned()
}

/// R1081: what took the place of a plan is told, and else what holds, by the first three.
#[test]
fn what_is_there_in_place_of_a_plan_is_told() {
    let ada = Ada::new();
    ada.add(&["Trip", "hotel=Hilton"]);
    let planned = |thing: &str, fact: &str| {
        ada.done(&["fact", "add", thing, fact, "--since", "2999-01-01"]);
        let (field, value) = fact.split_once('=').unwrap();
        let plan = plan_of(&ada, thing, field, value);
        (ada.add(&["A plan", "--derived-from", &plan]), plan)
    };
    let (text, plan) = planned("Trip", "hotel=Ritz");
    ada.done(&["fact", "correct", &plan, "Astoria"]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Trip: hotel was to be Ritz, now Astoria",
        "R1081"
    );
    // The same holds already, and nobody said it again.
    let (text, plan) = planned("Trip", "hotel=Hilton");
    ada.done(&["fact", "remove", &plan]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Trip: hotel is Hilton, and the plan is gone",
        "R1081"
    );
    for at in 1..6 {
        ada.done(&["fact", "add", "Trip", &format!("note=n{at}")]);
    }
    let (text, plan) = planned("Trip", "note=later");
    ada.done(&["fact", "remove", &plan]);
    let all = "Trip: note was to be later, now n1 / n2 / n3 / n4 / n5";
    assert_eq!(stale(&ada, &text, "dna:name"), all, "R1081");
    let shown = ada.done(&["datum", "show", &text]);
    let first = "Trip: note was to be later, now n1 / n2 / n3 and 2 more; --limit all shows all";
    assert!(shown.contains(first), "R1081: {shown}");
    let shown = ada.done(&["datum", "show", &text, "--limit", "all"]);
    assert!(shown.contains(all), "R1081: {shown}");
}

fn add_word(ada: &Ada, thing: &str, field: &str) -> String {
    let connects = json!({ "subject": [thing], "field": [field] });
    let fact = json!({ "by": ada.me, "datums": [{ "content": "large", "connects": connects }] });
    let made = ada.json(&["request", &captured(&fact.to_string())]);
    made["ids"][0].as_str().unwrap().to_owned()
}

/// R1081: a field that is read as a sum gives its total, also when the text rests on one of its facts.
#[test]
fn a_fact_of_a_sum_that_is_gone_is_told_by_the_total() {
    let ada = Ada::new();
    let size = ada.content("size");
    let view = json!({ "do": "views" });
    let view = ada.json(&["request", &view.to_string()])["views"][0]["id"].clone();
    let sum =
        json!({ "by": ada.me, "datums": [{ "connects": { "view": view, "reads": size, "by_rule": "dna:sum" } }] });
    ada.done(&["request", &captured(&sum.to_string())]);
    let eel = ada.add(&["Eel"]);
    let add = |value: i64| {
        let fact = json!({ "by": ada.me, "datums": [
            { "content": value, "connects": { "subject": [eel], "field": [size] } }
        ] });
        let made = ada.json(&["request", &captured(&fact.to_string())]);
        made["ids"][0].as_str().unwrap().to_owned()
    };
    let (five, seven) = (add(5), add(7));
    let texts = [&five, &seven].map(|fact| ada.add(&["A text", "--derived-from", fact]));
    ada.done(&["fact", "remove", &five]);
    assert_eq!(stale(&ada, &texts[0], "dna:name"), "Eel: size was 12, now 7", "R1081");
    ada.done(&["fact", "correct", &seven, "12"]);
    let told = stale(&ada, &texts[1], "dna:name");
    assert_eq!(told, "Eel: size is 12 still, and a fact about it is gone", "R1081");
    // What is no number leaves a sum without a total.
    let word = add_word(&ada, &eel, &size);
    let text = ada.add(&["A text", "--derived-from", &word]);
    ada.done(&["fact", "remove", &word]);
    assert_eq!(stale(&ada, &text, "dna:name"), "Eel: size was nothing, now 12", "R1081");
    let words = [add_word(&ada, &eel, &size), add_word(&ada, &eel, &size)];
    let text = ada.add(&["A text", "--derived-from", &words[0]]);
    ada.done(&["fact", "remove", &words[0]]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(
        told, "Eel: size still has no total, and a fact about it is gone",
        "R1081"
    );
}

/// R1081: a fact that was over when it was read was no plan.
#[test]
fn a_fact_that_had_ended_is_not_told_as_a_plan() {
    let ada = Ada::new();
    ada.add(&["Trip", "hotel=Hilton"]);
    let shown = ada.json(&["fact", "show", "Trip", "hotel"]);
    let old = shown["facts"][0]["fact"].as_str().unwrap();
    ada.done(&["fact", "change", old, "Ritz"]);
    let text = json!({ "by": ada.me, "datums": [{ "content": "a text", "connects": { "derived_from": [old] } }] });
    let made = ada.json(&["request", &captured(&text.to_string())]);
    let mut connects = ada.got(old)["connects"].clone();
    connects["replaces"] = json!([old]);
    let request = json!({ "by": ada.me, "datums": [{ "content": "Hotel", "connects": connects }] });
    ada.done(&["request", &captured(&request.to_string())]);
    let shown = ada.json(&["datum", "show", made["ids"][0].as_str().unwrap()]);
    assert_eq!(shown["stale"], "Trip: hotel Hilton was corrected", "R1081: {shown}");
}

/// R1081: what is said of a thing and of one that it was merged with is told as one field.
#[test]
fn a_fact_of_a_merged_thing_is_beside_the_source() {
    let ada = Ada::new();
    let one = ada.add(&["Eel", "note=a"]);
    let two = ada.add(&["Aal", "note=b"]);
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": [two], "of": [one] } }] });
    ada.done(&["request", &captured(&merge.to_string())]);
    let source = note_of(&ada, &one, "a");
    let text = ada.add(&["A text", "--derived-from", &source]);
    ada.done(&["fact", "correct", &source, "c"]);
    let told = stale(&ada, &text, "dna:name");
    let told = told.as_str().unwrap();
    let words = told.split_once(": ").unwrap().1;
    assert_eq!(words, "note was b / a, now b / c", "R1081");
}

/// R1081: a text that rests on a place in a list names the list when that is removed.
#[test]
fn a_removed_list_is_named_as_the_reason() {
    let ada = Ada::new();
    let ben = ada.add(&["Ben"]);
    let trip = ada.add(&["Trip to Rome"]);
    let member = json!({ "by": ada.me, "datums": [{ "connects": { "member": ben, "set": trip } }] });
    let made = ada.json(&["request", &captured(&member.to_string())]);
    let member = made["ids"][0].as_str().unwrap();
    let text = ada.add(&["Ben comes along", "--derived-from", member]);
    assert_eq!(stale(&ada, &text, "dna:name"), Value::Null);
    ada.done(&["datum", "remove", &trip]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(told, "Trip to Rome was removed", "R1081");
    ada.done(&["datum", "remove", &ben]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(told, "Ben was removed; Trip to Rome was removed", "R1081");
    // Taking Ben off the list was a reason before, and is one still (derive#R1190).
    let list = ada.add(&["Trip to Oslo"]);
    let cleo = ada.add(&["Cleo"]);
    let member = json!({ "by": ada.me, "datums": [{ "connects": { "member": cleo, "set": list } }] });
    let made = ada.json(&["request", &captured(&member.to_string())]);
    let member = made["ids"][0].as_str().unwrap();
    let text = ada.add(&["Cleo comes along", "--derived-from", member]);
    ada.done(&["datum", "remove", member]);
    assert_eq!(
        stale(&ada, &text, "dna:name"),
        "Cleo is no longer in Trip to Oslo",
        "R1081"
    );
}

/// R1081: values are the same when they link to the same, and not when they are only called the same.
#[test]
fn two_of_one_name_are_told_apart() {
    let ada = Ada::new();
    let cleo = ada.add(&["Cleo"]);
    let friend = |name: &str| {
        let id = ada.add(&[name]);
        ada.done(&["fact", "add", &cleo, &format!("friend=@{id}")]);
        id
    };
    let ben = friend("Ben");
    let text = ada.add(&["Friends", "--derived-from", &cleo]);
    let other = friend("Ben");
    let told = stale(&ada, &text, "dna:name");
    let was = format!("Cleo: friend was Ben ({ben}), now Ben ({ben}) / Ben ({other})");
    assert_eq!(told, was.as_str(), "R1081");
    for name in ["Dan", "Eve"] {
        friend(name);
    }
    let text = ada.add(&["More friends", "--derived-from", &cleo]);
    let third = friend("Ben");
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(told, format!("Cleo: friend: 1 new, Ben ({third})").as_str(), "R1081");
    // Those that were merged are one, so nobody new is there.
    let text = ada.add(&["Still friends", "--derived-from", &cleo]);
    let twin = ada.add(&["Ben"]);
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": [twin], "of": [ben] } }] });
    ada.done(&["request", &captured(&merge.to_string())]);
    ada.done(&["fact", "add", &cleo, &format!("friend=@{twin}")]);
    let told = stale(&ada, &text, "dna:name");
    let told = told.as_str().unwrap();
    assert!(told.ends_with("still, and was said again"), "R1081: {told}");
}

/// R1081: the number 5 and the text `5` are two values.
#[test]
fn a_number_and_the_same_as_a_text_are_told_apart() {
    let ada = Ada::new();
    let eel = ada.add(&["Eel"]);
    let code = ada.content("code");
    let put = |content: Value, more: Value| {
        let mut connects = json!({ "subject": [eel], "field": [code] });
        connects
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        let fact = json!({ "by": ada.me, "datums": [{ "content": content, "connects": connects }] });
        let made = ada.json(&["request", &captured(&fact.to_string())]);
        made["ids"][0].as_str().unwrap().to_owned()
    };
    let number = put(json!(5), json!({}));
    let text = ada.add(&["A text", "--derived-from", &number]);
    put(json!("5"), json!({ "replaces": [number] }));
    assert_eq!(stale(&ada, &text, "dna:name"), "Eel: code was 5, now \"5\"", "R1081");
}

/// R1081: what is said of a place in a list has the names of both, and one that was erased is told in words.
#[test]
fn a_place_in_a_list_is_named_by_its_member_and_its_list() {
    let ada = Ada::new();
    let role = ada.content("role");
    let trip = |name: &str| {
        let (ben, trip) = (ada.add(&["Ben"]), ada.add(&[name]));
        let datums = json!([
            { "key": "place", "connects": { "member": ben, "set": trip } },
            { "content": "driver", "connects": { "subject": "#place", "field": [role] } },
            { "connects": { "of": "#place" } },
        ]);
        let made = ada.json(&[
            "request",
            &captured(&json!({ "by": ada.me, "datums": datums }).to_string()),
        ]);
        let ids: Vec<String> = made["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap().to_owned())
            .collect();
        let texts = [0, 1, 2].map(|at| ada.add(&["A text", "--derived-from", &ids[at]]));
        (ben, trip, ids, texts)
    };
    let all = |texts: &[String; 3]| texts.clone().map(|text| stale(&ada, &text, "dna:name"));
    let (_, rome, _, texts) = trip("Trip to Rome");
    ada.done(&["datum", "remove", &rome]);
    assert_eq!(all(&texts), ["Trip to Rome was removed"; 3], "R1081");
    let (_, _, ids, texts) = trip("Trip to Oslo");
    ada.done(&["datum", "remove", &ids[0]]);
    assert_eq!(all(&texts), ["Ben is no longer in Trip to Oslo"; 3], "R1081");
    let (_, _, ids, texts) = trip("Trip to Bern");
    ada.done(&["fact", "correct", &ids[1], "cook"]);
    assert_eq!(
        all(&texts),
        ["Ben in Trip to Bern: role was driver, now cook"; 3],
        "R1081"
    );
    let (ben, bonn, _, texts) = trip("Trip to Bonn");
    ada.done(&["datum", "erase", &bonn, "--yes"]);
    assert_eq!(all(&texts), ["a list was erased"; 3], "R1081");
    ada.done(&["datum", "erase", &ben, "--yes"]);
    assert_eq!(all(&texts), ["a member was erased; a list was erased"; 3], "R1081");
    let (ben, _, _, texts) = trip("Trip to Kiel");
    ada.done(&["datum", "erase", &ben, "--yes"]);
    assert_eq!(all(&texts), ["a member of Trip to Kiel was erased"; 3], "R1081");
    // What DNA cannot tell names the place too.
    let (_, _, ids, _) = trip("Trip to Linz");
    ada.done(&["fact", "change", &ids[1], "cook"]);
    let text = json!({ "content": "a text", "connects": { "derived_from": [ids[1]] } });
    let made = ada.json(&[
        "request",
        &captured(&json!({ "by": ada.me, "datums": [text] }).to_string()),
    ]);
    let shown = ada.json(&["datum", "show", made["ids"][0].as_str().unwrap()]);
    assert_eq!(
        shown["unsure"], "role driver of Ben in Trip to Linz had ended before this was said",
        "R1081"
    );
    // The list was erased before the text was worked out, so that is no reason.
    let (_, bern, ids, _) = trip("Trip to Bern");
    ada.done(&["datum", "remove", &bern]);
    let text = ada.add(&["A text", "--derived-from", &ids[1]]);
    ada.done(&["datum", "erase", &bern, "--yes"]);
    assert_eq!(stale(&ada, &text, "dna:name"), Value::Null, "R1081");
    ada.done(&["fact", "correct", &ids[1], "cook"]);
    let told = stale(&ada, &text, "dna:name");
    assert_eq!(
        told, "Ben in a list that was erased: role was driver, now cook",
        "R1081"
    );
}

/// R1081: an erased thing that still has a name is told by it, and so is what changed in its fields. One that has no name
/// any more is told in words or by its identity, and nothing of its fields is.
#[test]
fn erased_and_without_a_name_are_two_things() {
    let ada = Ada::new();
    let [role, job, hotel] = ["role", "job", "hotel"].map(|field| ada.content(field));
    // Only what it holds goes, and its name stays.
    let content = |id: &str| {
        ada.json(&[
            "request",
            &json!({ "do": "erase", "datums": [id], "by": ada.me }).to_string(),
        ]);
    };
    let whole = |id: &str| {
        ada.done(&["datum", "erase", id, "--yes"]);
    };
    let told = |erase: &dyn Fn(&str, &str)| {
        let datums = json!([
            { "key": "ben", "content": "Ben B" },
            { "content": "Ben", "connects": { "subject": "#ben", "field": ["dna:name"] } },
            { "key": "job", "content": "nurse", "connects": { "subject": "#ben", "field": [job] } },
            { "key": "trip", "content": "a trip" },
            { "content": "Rome", "connects": { "subject": "#trip", "field": ["dna:name"] } },
            { "key": "hotel", "content": "Hilton", "connects": { "subject": "#trip", "field": [hotel] } },
            { "key": "place", "connects": { "member": "#ben", "set": "#trip" } },
            { "key": "role", "content": "driver", "connects": { "subject": "#place", "field": [role] } },
        ]);
        let made = ada.json(&[
            "request",
            &captured(&json!({ "by": ada.me, "datums": datums }).to_string()),
        ]);
        let id = |key: &str| made["keys"][key].as_str().unwrap().to_owned();
        let [ben, job, trip, hotel, role] = ["ben", "job", "trip", "hotel", "role"].map(id);
        let from = |sources: &[&String]| {
            let mut words = vec!["A text"];
            words.extend(sources.iter().flat_map(|one| ["--derived-from", one.as_str()]));
            ada.add(&words)
        };
        let texts = [
            from(&[&ben]),
            from(&[&job]),
            from(&[&ben, &job]),
            from(&[&trip]),
            from(&[&hotel]),
            from(&[&trip, &hotel]),
            from(&[&role]),
            from(&[&ben, &role]),
            from(&[&trip, &role]),
        ];
        erase(&ben, &trip);
        for (fact, value) in [(&job, "doctor"), (&hotel, "Ritz"), (&role, "cook")] {
            ada.done(&["fact", "correct", fact, value]);
        }
        texts.map(|text| {
            let told = stale(&ada, &text, "dna:name");
            let told = told.as_str().unwrap_or("fresh");
            told.replace(&ben, "<Ben>").replace(&trip, "<Rome>")
        })
    };
    // What the texts rest on: Ben, the job of Ben, or both; the list, its hotel, or both; the role, or it with Ben or the list.
    // Nothing was erased.
    assert_eq!(
        told(&|_, _| ()),
        [
            "Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Rome: hotel was Hilton, now Ritz",
            "Rome: hotel was Hilton, now Ritz",
            "Rome: hotel was Hilton, now Ritz",
            "Ben in Rome: role was driver, now cook",
            "Ben: job was nurse, now doctor; Ben in Rome: role was driver, now cook",
            "Rome: hotel was Hilton, now Ritz; Ben in Rome: role was driver, now cook"
        ],
        "R1081"
    );
    // The content of Ben.
    assert_eq!(
        told(&|ben, _| content(ben)),
        [
            "Ben was erased; Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Ben was erased; Ben: job was nurse, now doctor",
            "Rome: hotel was Hilton, now Ritz",
            "Rome: hotel was Hilton, now Ritz",
            "Rome: hotel was Hilton, now Ritz",
            "Ben in Rome: role was driver, now cook",
            "Ben was erased; Ben: job was nurse, now doctor; Ben in Rome: role was driver, now cook",
            "Rome: hotel was Hilton, now Ritz; Ben in Rome: role was driver, now cook"
        ],
        "R1081"
    );
    // The content of the list.
    assert_eq!(
        told(&|_, trip| content(trip)),
        [
            "Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Rome was erased; Rome: hotel was Hilton, now Ritz",
            "Rome: hotel was Hilton, now Ritz",
            "Rome was erased; Rome: hotel was Hilton, now Ritz",
            "Ben in Rome: role was driver, now cook",
            "Ben: job was nurse, now doctor; Ben in Rome: role was driver, now cook",
            "Rome was erased; Rome: hotel was Hilton, now Ritz; Ben in Rome: role was driver, now cook"
        ],
        "R1081"
    );
    // The content of both.
    assert_eq!(
        told(&|ben, trip| {
            content(ben);
            content(trip);
        }),
        [
            "Ben was erased; Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Ben was erased; Ben: job was nurse, now doctor",
            "Rome was erased; Rome: hotel was Hilton, now Ritz",
            "Rome: hotel was Hilton, now Ritz",
            "Rome was erased; Rome: hotel was Hilton, now Ritz",
            "Ben in Rome: role was driver, now cook",
            "Ben was erased; Ben: job was nurse, now doctor; Ben in Rome: role was driver, now cook",
            "Rome was erased; Rome: hotel was Hilton, now Ritz; Ben in Rome: role was driver, now cook"
        ],
        "R1081"
    );
    // All of Ben.
    assert_eq!(told(&|ben, _| whole(ben)), ["<Ben> was erased", "<Ben> was removed; <Ben>: job was something that was erased, now doctor", "<Ben> was erased; <Ben> was removed", "Rome: hotel was Hilton, now Ritz; a member that was erased is no longer in Rome", "Rome: hotel was Hilton, now Ritz", "Rome: hotel was Hilton, now Ritz; a member that was erased is no longer in Rome", "a member of Rome was erased", "<Ben> was erased; a member of Rome was erased", "Rome: hotel was Hilton, now Ritz; a member that was erased is no longer in Rome; a member of Rome was erased"], "R1081");
    // All of the list.
    assert_eq!(
        told(&|_, trip| whole(trip)),
        [
            "Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "<Rome> was erased",
            "<Rome> was removed; <Rome>: hotel was something that was erased, now Ritz",
            "<Rome> was erased; <Rome> was removed",
            "a list was erased",
            "Ben: job was nurse, now doctor; a list was erased",
            "<Rome> was erased; a list was erased"
        ],
        "R1081"
    );
    // All of both.
    assert_eq!(told(&|ben, trip| { whole(ben); whole(trip); }), ["<Ben> was erased", "<Ben> was removed; <Ben>: job was something that was erased, now doctor", "<Ben> was erased; <Ben> was removed", "<Rome> was erased; a member that was erased is no longer in a list that was erased", "<Rome> was removed; <Rome>: hotel was something that was erased, now Ritz", "<Rome> was erased; a member that was erased is no longer in a list that was erased; <Rome> was removed", "a member was erased; a list was erased", "<Ben> was erased; a member was erased; a list was erased", "<Rome> was erased; a member that was erased is no longer in a list that was erased; a member was erased; a list was erased"], "R1081");
    // All of Ben, and the content of the list.
    assert_eq!(told(&|ben, trip| { whole(ben); content(trip); }), ["<Ben> was erased", "<Ben> was removed; <Ben>: job was something that was erased, now doctor", "<Ben> was erased; <Ben> was removed", "Rome was erased; Rome: hotel was Hilton, now Ritz; a member that was erased is no longer in Rome", "Rome: hotel was Hilton, now Ritz", "Rome was erased; Rome: hotel was Hilton, now Ritz; a member that was erased is no longer in Rome", "a member of Rome was erased", "<Ben> was erased; a member of Rome was erased", "Rome was erased; Rome: hotel was Hilton, now Ritz; a member that was erased is no longer in Rome; a member of Rome was erased"], "R1081");
    // The content of Ben, and all of the list.
    assert_eq!(
        told(&|ben, trip| {
            content(ben);
            whole(trip);
        }),
        [
            "Ben was erased; Ben: job was nurse, now doctor",
            "Ben: job was nurse, now doctor",
            "Ben was erased; Ben: job was nurse, now doctor",
            "<Rome> was erased",
            "<Rome> was removed; <Rome>: hotel was something that was erased, now Ritz",
            "<Rome> was erased; <Rome> was removed",
            "a list was erased",
            "Ben was erased; Ben: job was nurse, now doctor; a list was erased",
            "<Rome> was erased; a list was erased"
        ],
        "R1081"
    );
}
