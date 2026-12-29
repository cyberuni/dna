//! Facts: add, change, correct, remove, and what a field held.

use super::captured;
use super::lines::plain;
use super::names::{words, Ada};
use serde_json::{json, Value};

/// The facts of a history as JSON: value and what became of it.
fn history(ada: &Ada, thing: &str, field: &str) -> Vec<(Value, String)> {
    let answer = ada.json(&["fact", "show", thing, field, "--history"]);
    answer["facts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["value"].clone(), one["became"].as_str().unwrap().to_owned()))
        .collect()
}

fn held(ada: &Ada, thing: &str, field: &str) -> Vec<Value> {
    let answer = ada.json(&["fact", "show", thing, field]);
    let facts = answer["state"][0]["facts"].as_array().cloned().unwrap_or_default();
    facts.iter().map(|fact| fact["content"].clone()).collect()
}

#[test]
fn a_fact_is_added_and_makes_its_field() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann", "--alias", "who/ann"]);
    let why = ada.add(&["she said so"]);
    let out = ada.done(&[
        "fact",
        "add",
        "who/ann",
        "age=30",
        "--since",
        "2025-03-01",
        "--because",
        &why,
    ]);
    assert!(
        out.starts_with("fact: ") && out.contains("\nfield: ") && out.contains("point: "),
        "R887, R579: {out}"
    );
    assert_eq!(held(&ada, &ann, "age"), [json!(30)], "R887");
    // The field is found again by its text.
    let field = ada.json(&["alias", "show", "field:age"])["datum"].clone();
    let fact = ada.json(&["fact", "show", &ann, "age"])["state"][0].clone();
    assert_eq!(fact["field"], field, "R887");
    let fact = fact["facts"][0].clone();
    assert_eq!(fact["connects"]["because"][0], *why, "R887");
    assert!(fact["connects"]["starts_at"][0].is_string(), "R887");
    let bob = ada.add(&["Bob"]);
    let second = ada.json(&["fact", "add", &bob, "age=\"30\""]);
    assert!(second["keys"].get("field").is_none(), "R888");
    assert_eq!(held(&ada, &bob, "age"), [json!("30")], "R887, R525");

    // Another value is added, and what the field holds is told with who said each.
    let more = ada.json(&["fact", "add", &ann, "age=31"]);
    assert_eq!(held(&ada, &ann, "age"), [json!(30), json!(31)], "R889: {more}");
    assert_eq!(more["holds"].as_array().unwrap().len(), 2, "R889: {more}");
    assert!(
        more["holds"][0]["by"] == *ada.me && more["holds"][1]["by"] == *ada.me,
        "R889: {more}"
    );
    let told = ada.done(&["fact", "add", "who/ann", "age=31"]);
    assert!(
        told.contains("holds[3]{field,value,by,fact}:") && told.contains("Ada ("),
        "R889: {told}"
    );
    ada.follow_all(&ada.run(&["fact", "add", &bob, "age=31"]));
    // The same value again is a datum of its own.
    assert_eq!(held(&ada, &ann, "age"), [json!(30), json!(31), json!(31)], "R889");

    ada.refused(&["fact", "add", &ann, "nothing/999=1"], "another-store");
    ada.refused(&["fact", "add", &ann, "since=1", "--since", "soon"], "not-a-date");
    ada.refused(&["datum", "show", "field:since"], "not-named");
    ada.done(&["view", "add", "second"]);
    let told = ada.place.run(&["fact", "add", &ann, "age=1", "--by", &ada.me]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R887: {}",
        told.out
    );
    // A field that the view reads as every, or as a total, takes another fact.
    let pets = ada.captured_alias(&["pets"], "field:pets");
    let cost = ada.captured_alias(&["cost"], "field:cost");
    let new_view = json!({
        "do": "new-view", "name": "home", "by": ada.me, "include": [ada.me],
        "reads": { (pets): "every", (cost): "sum" },
    });
    ada.done(&["request", &new_view.to_string()]);
    for (field, values) in [("pets", ["cat", "dog"]), ("cost", ["1", "2"])] {
        for value in values {
            ada.done(&["fact", "add", &ann, &format!("{}={}", field, value), "--view", "home"]);
        }
    }
    let total = ada.json(&["fact", "show", &ann, "cost", "--view", "home"]);
    assert_eq!(total["state"][0]["total"], 3, "R889");
    // A total still names its facts when one is wanted.
    let refused = ada.refused(&["fact", "remove", &ann, "cost", "--view", "home"], "several-facts");
    assert_eq!(refused["facts"].as_array().unwrap().len(), 2, "R906: {refused}");
}

#[test]
fn a_field_is_read_by_the_rule_that_has_effect() {
    let ada = Ada::new();
    let done = |request: Value| ada.json(&["request", &request.to_string()]);
    let view = done(json!({ "do": "views" }))["views"][0]["id"].clone();
    let [ann, cy] = ["Ann", "Cy"].map(|one| ada.add(&[one]));
    let cost = ada.captured_alias(&["cost"], "field:cost");
    // A rule has effect whoever recorded it (store#R1204).
    let says = |by: &str, connects: Value| {
        done(json!({ "do": "capture", "view": "chat", "by": by, "datums": [{ "connects": connects }] }));
    };
    says(&cy, json!({ "view": view, "reads": cost, "by_rule": "dna:every" }));
    ada.done(&["fact", "add", &ann, "cost=1"]);
    ada.done(&["fact", "add", &ann, "cost=2"]);
    let told = ada.json(&["fact", "show", &ann, "cost"]);
    let state = &told["state"][0];
    assert_eq!(
        (&state["rule"], &state["rule_set"], &state["disagree"]),
        (&json!("every"), &json!(true), &json!(false)),
        "R1018: {told}"
    );
    let shown = ada.done(&["fact", "show", &ann, "cost", "--limit", "all"]);
    assert!(!shown.contains("disagree"), "R1018: {shown}");
    // One value holds at a time, so the one that starts later comes first in the history, though it was recorded first.
    let bob = ada.add(&["Bob"]);
    let pay = ada.captured_alias(&["pay"], "field:pay");
    let mut facts = vec![];
    for (value, since) in [(5, "2026-02-01"), (4, "2026-01-01")] {
        let made = done(json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": [
            { "key": "since", "content": since },
            { "key": "fact", "content": value, "connects": { "subject": bob, "field": pay, "starts_at": "#since" } },
        ]}));
        facts.push(made["keys"]["fact"].clone());
    }
    let history = ada.json(&["fact", "show", &bob, "pay", "--history"]);
    let listed: Vec<_> = history["facts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["fact"].clone())
        .collect();
    assert_eq!(listed, facts, "{history}");

    // The new view has effect whoever wrote it.
    let new_view = json!({
        "do": "new-view", "name": "other", "by": "Dee", "include": [ada.me], "reads": { (cost): "every" },
    });
    done(new_view);
    for value in ["3", "4"] {
        ada.done(&["fact", "add", &ann, &format!("cost={}", value), "--view", "other"]);
    }
    let told = ada.json(&["fact", "show", &ann, "cost", "--view", "other"]);
    let state = &told["state"][0];
    assert_eq!(
        (&state["rule"], state["facts"].as_array().unwrap().len()),
        (&json!("every"), 4),
        "R889"
    );
}

#[test]
fn adds_at_once_make_one_field_and_keep_every_fact() {
    let ada = Ada::new();
    for round in 0..3 {
        let thing = ada.add(&["thing"]);
        let other = ada.add(&["other"]);
        let field = format!("colour{round}");
        let typed: Vec<_> = (0..6)
            .map(|at| words(&["fact", "add", &thing, &format!("{}={}", field, at)]))
            .collect();
        assert_eq!(ada.at_once(&typed), 6, "R889");
        assert_eq!(held(&ada, &thing, &field).len(), 6, "R889");
        ada.done(&["datum", "show", &format!("field:{field}")]);
        let field = format!("size{round}");
        let typed: Vec<_> = [&thing, &other]
            .iter()
            .map(|one| words(&["fact", "add", one, &format!("{}=1", field)]))
            .collect();
        assert_eq!(ada.at_once(&typed), 2, "R888");
        // One field: the alias leads to one datum.
        ada.done(&["datum", "show", &format!("field:{field}")]);
        assert_eq!(held(&ada, &other, &field), [json!(1)], "R888");
    }
}

#[test]
fn a_fact_is_changed_by_thing_and_field_or_by_itself() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let refused = ada.refused(&["fact", "change", &ann, "job=nurse"], "no-fact");
    assert!(
        refused["help"][0].as_str().unwrap().contains("fact add"),
        "R890: {refused}"
    );
    ada.follow_all(&ada.run(&["fact", "change", &ann, "job=nurse"]));
    assert_eq!(held(&ada, &ann, "job"), [json!("nurse")], "R890");
    let cat = ada.add(&["Cat"]);
    ada.done(&["fact", "add", &cat, "job=nurse"]);
    ada.done(&["fact", "correct", &cat, "job=doctor"]);
    ada.done(&["fact", "change", &cat, "job=surgeon", "--since", "2026-01-01"]);
    assert_eq!(held(&ada, &cat, "job"), [json!("surgeon")], "R890");
    ada.done(&["fact", "add", &cat, "age=-3"]);
    ada.done(&["fact", "correct", &cat, "age=-4"]);
    assert_eq!(held(&ada, &cat, "age"), [json!(-4)], "R890");

    // Two facts in one field, which disagree.
    ada.done(&["fact", "remove", &ann, "job"]);
    let field = ada.json(&["alias", "show", "field:job"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let facts = format!(
        r##"{{"by":"{}","datums":[{{"content":"a","connects":{{"subject":"{ann}","field":"{field}"}}}},{{"content":"b","connects":{{"subject":"{ann}","field":"{field}"}}}}]}}"##,
        ada.me
    );
    ada.done(&["request", &captured(&facts)]);
    let refused = ada.refused(&["fact", "change", &ann, "job=c"], "several-facts");
    let listed = refused["facts"].as_array().unwrap();
    assert_eq!(listed.len(), 2, "R890: {refused}");
    assert!(
        listed.iter().all(|one| one["fact"].is_string() && one["by"] == *ada.me),
        "R890: {refused}"
    );
    ada.follow_all(&ada.run(&["fact", "change", &ann, "job=c"]));
    // The offered commands changed those two, so a fact that holds now is listed anew. One that was changed is refused.
    let gone = listed[0]["fact"].as_str().unwrap();
    let not_holding = ada.refused(&["fact", "correct", gone, "d"], "not-holding");
    let one = not_holding["facts"][0]["fact"].as_str().unwrap();
    ada.done(&["fact", "correct", one, "d"]);
    ada.not_understood(&["fact", "change", &ann]);
    ada.not_understood(&["fact", "change", one, "job", "x"]);
}

/// R1026: who removed a fact is told also when it had changed or was corrected before that. A program can ask for that.
#[test]
fn who_removed_a_fact_is_told_whatever_became_of_it() {
    let ada = Ada::new();
    ada.take_in(&["Bo"]);
    let todo = ada.add(&["Ship"]);
    let removed_by = |value: &str| {
        let rows = ada.json(&["fact", "show", &todo, "size", "--history"])["facts"].clone();
        let row = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["value"] == value)
            .unwrap();
        (row["became"].as_str().unwrap().to_owned(), row["removed_by"].clone())
    };
    let remove = |fact: &str| {
        let request = json!({ "do": "remove", "datum": fact, "by": ada.me, "view": "chat" });
        ada.json(&["request", &request.to_string()])["removal"].clone()
    };
    let (value, became) = ("small", "changed");
    let added = ada.json(&["fact", "add", &todo, &format!("size={value}")]);
    let fact = added["keys"]["fact"].as_str().unwrap().to_owned();
    ada.done(&["fact", "change", &fact, "medium", "--by", "Bo"]);
    assert_eq!(removed_by(value), (became.into(), Value::Null));
    let removal = remove(&fact);
    assert_eq!(removed_by(value), (became.into(), json!(ada.me)));
    let out = ada.done(&["fact", "show", &todo, "size", "--history"]);
    assert!(out.contains("removed_by"), "{out}");
    // Nobody has once the removal is taken back.
    ada.done(&["datum", "remove", removal.as_str().unwrap()]);
    assert_eq!(removed_by(value), (became.into(), Value::Null));
    // One that was corrected gave way, and what took its place is removed.
    let first = ada.json(&["fact", "add", &todo, "size=larg"])["keys"]["fact"].clone();
    let second = ada.json(&["fact", "correct", first.as_str().unwrap(), "large", "--by", "Bo"])["fact"].clone();
    ada.done(&["fact", "change", second.as_str().unwrap(), "huge", "--by", "Bo"]);
    remove(second.as_str().unwrap());
    assert_eq!(removed_by("large"), ("changed".into(), json!(ada.me)));
}

/// R1026: what came first says what became of a fact. In a view that has the change, `fact remove` refuses it.
#[test]
fn a_fact_that_changed_and_was_removed_is_told_by_what_came_first() {
    let ada = Ada::new();
    let todo = ada.add(&["Ship"]);
    let first = ada.json(&["fact", "add", &todo, "size=small"])["keys"]["fact"].clone();
    ada.done(&["fact", "change", &todo, "size=big"]);
    let became = || {
        let rows = ada.json(&["fact", "show", &todo, "size", "--history"])["facts"].clone();
        assert_eq!(
            (&rows[0]["value"], &rows[0]["became"]),
            (&json!("big"), &json!("holds"))
        );
        assert_eq!(rows[1]["value"], "small", "{rows}");
        let text = |part: &str| rows[1][part].as_str().unwrap_or_default().to_owned();
        (text("became"), text("removed_by"))
    };
    ada.refused(&["fact", "remove", first.as_str().unwrap()], "not-holding");
    let remove = json!({ "do": "remove", "datum": first, "by": ada.me, "view": "chat" });
    ada.done(&["request", &remove.to_string()]);
    assert_eq!(
        became(),
        ("changed".into(), ada.me.clone()),
        "it was removed after that"
    );
    // A removal with no start is in effect from the beginning (ask#R1032).
    let datums = json!([{ "connects": { "removes": first } }]);
    let capture = json!({ "do": "capture", "view": "chat", "by": ada.me, "view": "chat", "datums": datums });
    ada.done(&["request", &capture.to_string()]);
    assert_eq!(became(), ("removed".into(), ada.me.clone()));
}

#[test]
fn a_fact_is_removed() {
    let ada = Ada::new();
    let todo = ada.add(&["Ship"]);
    ada.done(&["fact", "add", &todo, "done=false"]);
    let out = ada.done(&["fact", "remove", &todo, "done"]);
    assert!(
        out.starts_with("removed[1]{fact,value,by}:") && out.contains("point: "),
        "R906, R579: {out}"
    );
    assert!(held(&ada, &todo, "done").is_empty(), "R906");
    let refused = ada.refused(&["fact", "remove", &todo, "done"], "no-fact");
    assert!(refused["help"].is_array(), "R906");
    ada.follow_all(&ada.run(&["fact", "remove", &todo, "done"]));
    let refused = ada.refused(&["fact", "remove", &todo], "not-a-fact");
    assert!(
        refused["help"][0].as_str().unwrap().contains("<field>"),
        "R1014: {refused}"
    );
    let added = ada.json(&["fact", "add", &todo, "done=true"]);
    let fact = added["keys"]["fact"].as_str().unwrap();
    ada.done(&["fact", "remove", fact]);
    assert!(held(&ada, &todo, "done").is_empty(), "R906");
    ada.not_understood(&["fact", "remove", &todo, "done", "true"]);
    ada.not_understood(&["fact", "remove"]);
}

#[test]
fn the_history_of_a_field_is_listed_newest_first() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    // A plain fact, as a program captures it, so that a later one of its author ends it.
    plain(&ada, &ann, "job", "nurse", None);
    ada.done(&["fact", "correct", &ann, "job=doctor"]);
    ada.done(&["fact", "change", &ann, "job=surgeon", "--since", "2026-01-01"]);
    assert_eq!(
        history(&ada, &ann, "job"),
        [
            (json!("surgeon"), "holds".to_owned()),
            (json!("doctor"), "changed".to_owned()),
            (json!("nurse"), "corrected".to_owned()),
        ],
        "R891"
    );
    let before = ada.last();
    let out = ada.done(&["fact", "show", &ann, "job", "--history"]);
    assert!(
        out.starts_with("facts[3]{value,since,until,became,into,by,fact}:\n  surgeon,2026-01-01,\"\",holds,\"\",Ada ("),
        "R891: {out}"
    );
    assert_eq!(ada.last(), before, "R891");

    // A fact that was recorded later, about an earlier time, stands before what ended it.
    let field = ada.json(&["alias", "show", "field:job"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let earlier = format!(
        r##"{{"by":"{}","datums":[{{"key":"d","content":"2020-01-01"}},{{"content":"student","connects":{{"subject":"{ann}","field":"{field}","starts_at":"#d"}}}}]}}"##,
        ada.me
    );
    ada.done(&["request", &captured(&earlier)]);
    // A fact that starts in the future is there as a plan, and one counts whoever recorded it.
    let later = earlier
        .replace("2020-01-01", "2999-01-01")
        .replace("student", "retired");
    ada.done(&["request", &captured(&later)]);
    let stranger = ada.add(&["stranger"]);
    let other = earlier.replace(&ada.me, &stranger).replace("student", "pirate");
    ada.done(&["request", &captured(&other)]);
    let values: Vec<_> = history(&ada, &ann, "job").into_iter().map(|one| one.0).collect();
    assert_eq!(
        values,
        [
            json!("pirate"),
            json!("retired"),
            json!("surgeon"),
            json!("student"),
            json!("doctor"),
            json!("nurse")
        ],
        "R891"
    );

    let fact = |value: &str| {
        let told = ada.json(&["fact", "show", &ann, "job", "--history"])["facts"].clone();
        let of_it = told.as_array().unwrap().iter().find(|one| one["value"] == value);
        of_it.unwrap()["fact"].as_str().unwrap().to_owned()
    };
    ada.done(&["fact", "remove", &fact("pirate")]);
    ada.done(&["fact", "remove", &ann, "job"]);
    let answer = ada.json(&["fact", "show", &ann, "job", "--history"]);
    let facts = answer["facts"].as_array().unwrap();
    let surgeon = facts.iter().find(|one| one["value"] == "surgeon").unwrap();
    assert_eq!(
        (&surgeon["became"], &surgeon["removed_by"]),
        (&json!("removed"), &json!(ada.me)),
        "R891: {answer}"
    );
    // What was removed still ends the student.
    assert!(held(&ada, &ann, "job").is_empty(), "R1016");
    let retired = facts.iter().find(|one| one["value"] == "retired").unwrap();
    assert_eq!(retired["became"], "not-yet", "R891: {answer}");
    assert_eq!(answer["history_dropped"], false);
    assert!(
        ada.done(&["fact", "show", &ann, "job", "--history"])
            .contains("removed_by"),
        "R891"
    );

    let empty = ada.add(&["x"]);
    let out = ada.done(&["fact", "show", &empty, "job", "--history"]);
    assert!(
        out.starts_with(&format!("facts: \"0 facts of \\\"job\\\" about \\\"{empty}\\\"\"")),
        "R891: {out}"
    );
    ada.refused(&["fact", "show", &ann, "shoe size", "--history"], "not-named");
    ada.follow_all(&ada.run(&["fact", "show", &ann, "job", "--history"]));
}

#[test]
fn a_long_history_stops_at_30_and_says_what_was_dropped() {
    let ada = Ada::new();
    let thing = ada.add(&["x"]);
    ada.done(&["fact", "add", &thing, "count=0"]);
    for at in 1..32 {
        ada.done(&["fact", "correct", &thing, &format!("count={at}")]);
    }
    let first = ada.run(&["fact", "show", &thing, "count", "--history"]);
    assert!(
        first.out.starts_with("facts_count: 32\nfacts[30]") && first.out.contains("\nmore: true\n"),
        "R581: {}",
        first.out
    );
    let next = first
        .help()
        .into_iter()
        .find(|one| one.contains("--limit all"))
        .unwrap();
    assert!(ada.follow(&next).done().starts_with("facts[32]"), "R581, R583: {next}");
    assert_eq!(history(&ada, &thing, "count").len(), 32, "R576");

    let field = ada.json(&["alias", "show", "field:count"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let new_view = json!({ "do": "new-view", "name": "tidy", "by": ada.me, "include": ["chat"], "may_drop": [field] });
    ada.done(&["request", &new_view.to_string()]);
    let drop = json!({ "do": "drop", "view": "tidy", "by": ada.me });
    let dropped = ada.json(&["request", &drop.to_string()]);
    assert!(!dropped["dropped"].as_array().unwrap().is_empty(), "{dropped}");
    let answer = ada.json(&["fact", "show", &thing, "count", "--history"]);
    assert_eq!(answer["history_dropped"], true, "R891: {answer}");
    assert!(
        ada.done(&["fact", "show", &thing, "count", "--history"])
            .contains("history_dropped: true"),
        "R891"
    );
}

#[test]
fn the_drop_of_replaced_facts_is_asked_for_by_programs() {
    let ada = Ada::new();
    let thing = ada.add(&["x"]);
    ada.done(&["fact", "add", &thing, "count=0"]);
    ada.done(&["fact", "correct", &thing, "count=1"]);
    let told = ada.run(&["fact", "drop-replaced", "--view", "tidy"]);
    assert_eq!(told.status, 2, "R1017: {}", told.out);
    let all = format!("{}{}", told.out, told.err);
    assert!(all.contains("the request `drop`"), "R1017: {all}");
    // No command that would be refused is offered.
    assert!(told.help().iter().all(|one| !one.contains(" do ")), "R1017: {all}");
    ada.follow_all(&told);
    ada.not_understood(&["store", "drop-replaced", "--view", "chat"]);
}

#[test]
fn a_change_offers_the_history_of_the_field() {
    let ada = Ada::new();
    let ann = ada.add(&["--alias", "who/ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    let told = ada.run(&["fact", "correct", "who/ann", "job=doctor"]);
    let help = told.help();
    assert_eq!(help.len(), 1, "{help:?}");
    assert!(help[0].contains("fact show who/ann job --history "), "{help:?}");
    ada.follow_all(&told);
    let held = ada.json(&["fact", "show", &ann])["state"].clone();
    let fact = held[0]["facts"][0]["id"].as_str().unwrap().to_owned();
    let field = held[0]["field"].as_str().unwrap().to_owned();
    let told = ada.run(&["fact", "correct", &fact, "surgeon"]);
    assert!(
        told.help()[0].contains(&format!("fact show {ann} {field} --history ")),
        "{:?}",
        told.help()
    );
    ada.follow_all(&told);
}

/// The first offered command of a command that is not understood, which changes nothing.
fn offered(ada: &Ada, typed: &[&str]) -> Vec<String> {
    let before = ada.last();
    let told = ada.run(typed);
    assert_eq!(told.status, 2, "{typed:?}: {}{}", told.out, told.err);
    assert_eq!(ada.last(), before, "{typed:?} changed the store");
    told.help()
}

#[test]
fn several_fields_are_written_together_or_none_is() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let added = ada.json(&["fact", "add", &ann, "job=nurse", "city=Rome", "note=a=b"]);
    assert!(added["keys"]["fact3"].is_string(), "R887: {added}");
    assert_eq!(held(&ada, &ann, "note"), [json!("a=b")], "R1010");
    ada.done(&["fact", "change", &ann, "job=doctor", "city=Oslo"]);
    assert_eq!(held(&ada, &ann, "job"), [json!("doctor")], "R890");
    assert_eq!(held(&ada, &ann, "city"), [json!("Oslo")], "R890");
    // One field holds nothing, so neither is changed.
    ada.refused(&["fact", "correct", &ann, "job=vet", "age=3"], "no-fact");
    assert_eq!(held(&ada, &ann, "job"), [json!("doctor")], "R890, R1022");
    // Each is offered by what its field holds.
    ada.follow_all(&ada.run(&["fact", "correct", &ann, "job=vet", "age=3"]));
    assert_eq!(held(&ada, &ann, "job"), [json!("vet")], "R890");
    assert_eq!(held(&ada, &ann, "age"), [json!(3)], "R890");
    ada.refused(&["fact", "change", &ann, "job=a", "Job=b"], "twice");
}

#[test]
fn a_word_without_an_equals_sign_is_refused_with_the_right_form() {
    let ada = Ada::new();
    let ann = ada.add(&["--alias", "ann"]);
    let help = offered(&ada, &["fact", "add", "ann", "likes", "tea"]);
    assert!(help[0].contains("fact add ann likes=tea"), "R1010: {help:?}");
    let told = ada.run(&["fact", "add", "ann", "likes", "tea"]);
    ada.follow_all(&told);
    assert_eq!(held(&ada, &ann, "likes"), [json!("tea")], "R1010");
    for typed in [["fact", "add", "Buy milk"], ["fact", "add", "job=nurse"]] {
        let told = ada.run(&typed);
        assert_ne!(told.status, 0, "R1010: {}", told.out);
        assert!(told.out.contains("datum add"), "R1010: {}", told.out);
        ada.follow_all(&told);
    }
    // A field that is found by a text with `=` is not taken for the part before it.
    let likes = ada.json(&["alias", "show", "field:likes"])["datum"].clone();
    ada.done(&["alias", "add", likes.as_str().unwrap(), "a=b"]);
    ada.refused(&["fact", "add", "ann", "a=b=c"], "two-fields");
    for typed in [["fact", "add"], ["fact", "change"], ["fact", "correct"]] {
        let help = ada.done(&[typed[0], typed[1], "--help"]);
        assert!(help.contains("quotes"), "R1010: {help}");
    }
}

#[test]
fn one_fact_takes_a_new_value_after_it() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let fact = ada.json(&["fact", "add", &ann, "note=nuts"])["keys"]["fact"]
        .as_str()
        .unwrap()
        .to_owned();
    ada.done(&["alias", "add", &fact, "allergy"]);
    ada.done(&["fact", "change", "allergy", "all nuts"]);
    assert_eq!(held(&ada, &ann, "note"), [json!("all nuts")], "R1012");
    let holds = ada.json(&["fact", "show", &ann, "note"])["state"][0]["facts"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    ada.refused(&["fact", "change", &holds, "a=b"], "two-readings");
    ada.done(&["fact", "correct", &holds, "=a=b"]);
    assert_eq!(held(&ada, &ann, "note"), [json!("a=b")], "R1012");
    // The fact that was replaced is refused, and what holds is shown and offered.
    let refused = ada.refused(&["fact", "correct", &holds, "x"], "not-holding");
    assert_eq!(refused["facts"][0]["value"], "a=b", "R1013: {refused}");
    ada.follow_all(&ada.run(&["fact", "remove", &holds]));
    assert!(held(&ada, &ann, "note").is_empty(), "R1013, R1016");
    ada.refused(&["fact", "change", &ann, "x"], "not-a-fact");
}

/// store#R1204: whoever recorded a fact, anyone changes it.
#[test]
fn a_fact_of_anybody_is_edited_by_its_identity() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let stranger = ada.add(&["stranger"]);
    let fact = ada.json(&["fact", "add", &ann, "job=pirate", "--by", &stranger])["keys"]["fact"]
        .as_str()
        .unwrap()
        .to_owned();
    let now = ada.json(&["fact", "correct", &fact, "pilot"])["fact"].clone();
    assert_eq!(held(&ada, &ann, "job"), [json!("pilot")], "R1013");
    ada.done(&["fact", "remove", now.as_str().unwrap()]);
    assert!(held(&ada, &ann, "job").is_empty(), "R1016");
}

#[test]
fn a_fact_about_more_than_was_named_is_changed_only_when_named() {
    let ada = Ada::new();
    let [ann, bo] = ["Ann", "Bo"].map(|one| ada.add(&[one]));
    ada.done(&["fact", "add", &ann, "city=Oslo"]);
    ada.done(&["fact", "remove", &ann, "city"]);
    let field = ada.json(&["alias", "show", "field:city"])["datum"].clone();
    let both = json!({ "by": ada.me, "datums": [{ "content": "Rome", "connects": { "subject": [ann, bo], "field": field } }] });
    ada.done(&["request", &captured(&both.to_string())]);
    ada.refused(&["fact", "remove", &ann, "city"], "shared-fact");
    ada.follow_all(&ada.run(&["fact", "remove", &ann, "city"]));
}

/// What holds in a field, at a time or as recorded by a point.
fn held_then(ada: &Ada, thing: &str, field: &str, option: &str, when: &str) -> Vec<Value> {
    let answer = ada.json(&["fact", "show", thing, field, option, when]);
    let facts = answer["state"][0]["facts"].as_array().cloned().unwrap_or_default();
    facts.iter().map(|fact| fact["content"].clone()).collect()
}

fn made(ada: &Ada, typed: &[&str]) -> String {
    ada.json(typed)["keys"]["fact"].as_str().unwrap().to_owned()
}

#[test]
fn a_removal_brings_nothing_back() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    let changed = ada.json(&["fact", "change", &ann, "job=doctor"]);
    let as_recorded = changed["point"].as_str().unwrap().to_owned();
    let before = ada.got(changed["fact"].as_str().unwrap())["recording"]["at"]
        .as_str()
        .unwrap()
        .to_owned();
    let out = ada.done(&["fact", "remove", &ann, "job"]);
    assert!(!out.contains("holds") && !out.contains("fact remove"), "R1016: {out}");
    assert!(held(&ada, &ann, "job").is_empty(), "R1016");
    assert_eq!(
        held_then(&ada, &ann, "job", "--at", &before),
        [json!("doctor")],
        "R1016"
    );
    assert_eq!(
        held_then(&ada, &ann, "job", "--recorded-by", &as_recorded),
        [json!("doctor")],
        "R1016"
    );
    // Doctor was removed by Ada. Nurse ended when doctor began, and nobody removed it.
    let facts = ada.json(&["fact", "show", &ann, "job", "--history"])["facts"].clone();
    let listed: Vec<_> = facts
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["value"].clone(), one["became"].clone(), one["removed_by"].clone()))
        .collect();
    assert_eq!(
        listed,
        [
            (json!("doctor"), json!("removed"), json!(ada.me)),
            (json!("nurse"), json!("changed"), Value::Null)
        ],
        "R891"
    );

    // Through a chain of changes and corrections, and a mistake does not come back.
    ada.done(&["fact", "add", &ann, "city=Rome"]);
    ada.done(&["fact", "correct", &ann, "city=Oslo"]);
    ada.done(&["fact", "change", &ann, "city=Kyiv"]);
    ada.done(&["fact", "correct", &ann, "city=Lima"]);
    let lima = ada.json(&["fact", "show", &ann, "city"])["state"][0]["facts"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    ada.done(&["fact", "remove", &lima]);
    assert!(held(&ada, &ann, "city").is_empty(), "R1016");
    ada.refused(&["fact", "remove", &lima], "not-holding");

    // What stands beside the removed one stays.
    let cat = made(&ada, &["fact", "add", &ann, "pet=cat"]);
    ada.done(&["fact", "add", &ann, "pet=dog"]);
    ada.done(&["fact", "change", &cat, "eel"]);
    let eel = ada.json(&["fact", "show", &ann, "pet"])["state"][0]["facts"][1]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    ada.done(&["fact", "remove", &eel]);
    assert_eq!(held(&ada, &ann, "pet"), [json!("dog")], "R1016");
    ada.done(&["fact", "add", &ann, "pet=cat"]);
    assert_eq!(held(&ada, &ann, "pet"), [json!("dog"), json!("cat")], "R1016");
}

#[test]
fn a_removal_holds_for_a_fact_of_another_a_rival_and_a_merged_thing() {
    let ada = Ada::new();
    let [ann, twin] = ["Ann", "Twin"].map(|one| ada.add(&[one]));
    ada.take_in(&["Bo"]);
    ada.done(&["fact", "add", &twin, "job=nurse", "--by", "Bo"]);
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": twin, "of": ann } }] });
    ada.done(&["request", &captured(&merge.to_string())]);
    ada.done(&["fact", "change", &ann, "job=doctor"]);
    ada.done(&["fact", "remove", &ann, "job"]);
    for thing in [&ann, &twin] {
        assert!(held(&ada, thing, "job").is_empty(), "R1016");
    }

    // Two changes of one fact: each is removed on its own, and the first fact comes back through neither.
    let first = made(&ada, &["fact", "add", &ann, "city=Rome"]);
    let field = ada.json(&["alias", "show", "field:city"])["datum"].clone();
    for city in ["Oslo", "Kyiv"] {
        let rival = json!({ "by": ada.me, "datums": [{ "content": city, "connects": {
            "subject": ann, "field": field, "follows": first, "added_beside": field, "starts_at": "#recording",
        } }] });
        ada.done(&["request", &captured(&rival.to_string())]);
    }
    while !held(&ada, &ann, "city").is_empty() {
        let holds = ada.json(&["fact", "show", &ann, "city"])["state"][0]["facts"][0]["id"].clone();
        ada.done(&["fact", "remove", holds.as_str().unwrap()]);
        assert!(!held(&ada, &ann, "city").contains(&json!("Rome")), "R1016");
    }
}

#[test]
fn a_removal_holds_in_a_field_that_keeps_what_has_ended() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "dna:mentions=bo"]);
    ada.done(&["fact", "correct", &ann, "dna:mentions=cy"]);
    ada.done(&["fact", "remove", &ann, "dna:mentions"]);
    assert!(held(&ada, &ann, "dna:mentions").is_empty(), "R1016");
}

#[test]
fn a_fact_that_now_says_nothing_about_is_not_removed() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    made(&ada, &["fact", "add", &ann, "job=vet"]);
    let field = ada.json(&["alias", "show", "field:job"])["datum"].clone();
    let story = json!({ "by": ada.me, "datums": [
        { "key": "story", "content": "story" },
        { "key": "day", "content": "chapter 1" },
        { "key": "line", "content": "line" },
        { "connects": { "member": "#day", "set": "#line" } },
        { "connects": { "subject": "#story", "timeline": "#line" } },
        { "key": "told", "content": "pirate", "connects": { "subject": ann, "field": field, "claimed_in": "#story" } },
        { "key": "essay", "content": "essay" },
        { "key": "dated", "content": "judge", "connects": { "subject": ann, "field": field, "claimed_in": "#essay" } },
    ] });
    let keys = ada.json(&["request", &captured(&story.to_string())])["keys"].clone();
    let told = keys["told"].as_str().unwrap();
    ada.refused(&["fact", "remove", told], "no-end");
    // A scope that counts in dates ends its fact as anywhere.
    let dated = keys["dated"].as_str().unwrap();
    ada.done(&["fact", "remove", dated]);
    ada.refused(&["fact", "remove", dated], "not-holding");
}

#[test]
fn of_two_removals_at_once_the_field_ends_empty() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    for round in 0..3 {
        let field = format!("job{round}");
        ada.done(&["fact", "add", &ann, &format!("{field}=nurse")]);
        ada.done(&["fact", "change", &ann, &format!("{field}=doctor")]);
        let typed = words(&["fact", "remove", &ann, &field]);
        assert!(ada.at_once(&[typed.clone(), typed]) >= 1, "R1016");
        assert!(held(&ada, &ann, &field).is_empty(), "R1016");
    }
}

#[test]
fn a_command_of_an_older_dna_tells_the_command_of_today() {
    let ada = Ada::new();
    let ann = ada.add(&["--alias", "ann"]);
    ada.done(&["fact", "add", "ann", "job=nurse"]);
    for (typed, new) in [
        (
            &["fact", "edit", "ann", "job", "vet", "--meaning", "happened"][..],
            "fact change ann job=vet",
        ),
        (
            &["fact", "edit", "ann", "job", "vet", "--meaning", "recorded-wrongly"],
            "fact correct ann job=vet",
        ),
        (&["fact", "edit", "ann", "job", "vet"], "fact correct ann job=vet"),
        (&["fact", "withdraw", "ann", "job"], "fact remove ann job"),
        (&["fact", "add", "ann", "job", "nurse"], "fact add ann job=nurse"),
        (
            &["fact", "change", "ann", "job=vet", "--meaning", "happened"],
            "fact change ann job=vet",
        ),
    ] {
        let help = offered(&ada, typed);
        assert!(help.iter().any(|one| one.contains(new)), "R1015: {typed:?}: {help:?}");
    }
    let fact = ada.json(&["fact", "show", &ann, "job"])["state"][0]["facts"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let help = offered(&ada, &["fact", "edit", "--fact", &fact, "vet", "--meaning", "happened"]);
    assert!(help[0].contains(&format!("fact change {fact} vet")), "R1015: {help:?}");
    let help = offered(&ada, &["fact", "remove", "--fact", &fact]);
    assert!(help[0].contains(&format!("fact remove {fact}")), "R1015: {help:?}");
}

#[test]
fn the_start_of_a_fact_is_told_with_since() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    // The old name is refused, records nothing, and tells the command of today, which is done.
    for (typed, new) in [
        (&["add", &ann, "job=nurse"][..], "job=nurse --since 2020-01-01"),
        (&["change", &ann, "job=vet"], "job=vet --since 2020-01-01"),
        (&["correct", &ann, "job=judge"], "job=judge --since 2020-01-01"),
    ] {
        let mut old = vec!["fact"];
        old.extend(typed);
        old.extend(["--starts", "2020-01-01"]);
        let told = ada.run(&old);
        assert_eq!(told.status, 2, "R1015: {}", told.out);
        assert!(told.out.contains("`--starts` is now `--since`"), "R1015: {}", told.out);
        assert!(told.out.contains(new), "R1015: {}", told.out);
        ada.follow_all(&told);
        let said = typed[2].split_once('=').unwrap().1;
        let facts = ada.json(&["fact", "show", &ann, "job"])["facts"].clone();
        assert_eq!(facts[0]["value"], said, "R1015: {facts}");
        assert_eq!(facts[0]["since"], "2020-01-01", "R1015: {facts}");
    }
    let old = [
        "fact",
        "edit",
        &ann,
        "job",
        "cook",
        "--meaning",
        "happened",
        "--starts",
        "2021-01-01",
    ];
    let told = ada.run(&old).out;
    assert!(told.contains("job=cook --since 2021-01-01"), "R1015: {told}");
    for verb in ["add", "change", "correct"] {
        let help = ada.done(&["fact", verb, "--help"]);
        assert!(
            help.contains("--since <DATE>") && !help.contains("--starts"),
            "R1015: {help}"
        );
    }
    // A shorter form of the old name leads there too.
    let told = ada.run(&["fact", "add", &ann, "hat=red", "--start", "2020-01-01"]);
    assert_eq!(told.status, 2, "R1015: {}", told.out);
    assert!(told.out.contains("hat=red --since 2020-01-01"), "R1015: {}", told.out);
    for typed in [["add", "hat=red"], ["change", "job=vet"], ["correct", "job=vet"]] {
        let told = ada
            .run(&["fact", typed[0], &ann, typed[1], "--since", "not a date"])
            .out;
        assert!(told.contains("cause: not-a-date"), "R890: {told}");
        assert!(
            told.contains("is not a date or a point") && told.contains("2025-03-01"),
            "R890: {told}"
        );
    }
}

#[test]
fn a_plan_that_is_moved_up_names_all_that_ended() {
    for by_another in [false, true] {
        let ada = Ada::new();
        ada.take_in(&["Bob"]);
        let ann = ada.add(&["Ann"]);
        ada.done(&["fact", "add", &ann, "job=nurse"]);
        ada.done(&["fact", "add", &ann, "job=singer"]);
        let nurse = ada.json(&["fact", "show", &ann, "job"])["state"][0]["facts"][0]["id"].clone();
        let nurse = nurse.as_str().unwrap();
        let plan = ada.json(&["fact", "change", nurse, "vet", "--since", "2090-01-01"])["fact"].clone();
        let mut change = vec!["fact", "change", plan.as_str().unwrap(), "surgeon"];
        if by_another {
            change.extend(["--by", "Bob"]);
        }
        let out = ada.done(&change);
        assert!(out.contains("was[2]"), "R890: {out}");
        assert!(out.contains("vet,") && out.contains("nurse,"), "R890: {out}");
        // What stands beside them goes on, and is not told.
        assert!(!out.contains("singer"), "R890: {out}");
        assert_eq!(held(&ada, &ann, "job"), ["singer", "surgeon"], "capture#R1037");
    }
}
