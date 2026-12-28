//! Which facts end which, and what a removal is (ask#R1019, R1032 to R1034). Each case was found by a review.

use super::names::{words, Ada};
use serde_json::{json, Value};

/// A request as a program sends it.
fn ask(ada: &Ada, request: &Value) -> Value {
    ada.json(&["do", &request.to_string()])
}

/// The field that a text names, which is made when there is none.
fn field(ada: &Ada, name: &str) -> String {
    let alias = format!("field:{name}");
    let known = ask(
        ada,
        &json!({ "do": "alias", "alias": alias, "asked": { "view": "chat" } }),
    );
    if let Some(field) = known["datums"][0].as_str() {
        return field.to_owned();
    }
    let datums = json!([
        { "key": "field", "content": name }, { "key": "text", "content": alias },
        { "connects": { "alias": "#text", "of": "#field" } },
    ]);
    let made = ask(
        ada,
        &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": datums }),
    );
    made["keys"]["field"].as_str().unwrap().to_owned()
}

/// Captures a fact as a program of 0.1.0 does, which says nothing of the values beside it. Gives the fact.
pub fn plain(ada: &Ada, thing: &str, name: &str, value: &str, starts: Option<&str>) -> String {
    let mut fact =
        json!({ "key": "fact", "content": value, "connects": { "subject": thing, "field": field(ada, name) } });
    let mut datums = vec![];
    if let Some(starts) = starts {
        datums.push(json!({ "key": "since", "content": starts }));
        fact["connects"]["starts_at"] = "#since".into();
    }
    datums.push(fact);
    let made = ask(
        ada,
        &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": datums }),
    );
    made["keys"]["fact"].as_str().unwrap().to_owned()
}

fn added(ada: &Ada, typed: &[&str]) -> String {
    let answer = ada.json(&[&["fact", "add"][..], typed].concat());
    answer["keys"]["fact"].as_str().unwrap().to_owned()
}

/// The values that hold in a field, sorted, with more options.
fn holds_with(ada: &Ada, thing: &str, field: &str, more: &[&str]) -> Vec<String> {
    let answer = ada.json(&[&["fact", "show", thing, field][..], more].concat());
    let rows = answer["facts"].as_array().unwrap().iter();
    let held = rows.filter(|one| one["became"] == "holds");
    let mut values: Vec<String> = held.map(|one| one["value"].as_str().unwrap().to_owned()).collect();
    values.sort();
    values
}

fn holds(ada: &Ada, thing: &str, field: &str) -> Vec<String> {
    holds_with(ada, thing, field, &[])
}

/// Each value of the history of a field, with what became of it.
fn past(ada: &Ada, thing: &str, field: &str) -> Vec<(String, String)> {
    let answer = ada.json(&["fact", "show", thing, field, "--history"]);
    let text = |one: &Value| one.as_str().unwrap().to_owned();
    let rows = answer["facts"].as_array().unwrap().iter();
    rows.map(|one| (text(&one["value"]), text(&one["became"]))).collect()
}

fn pairs(all: &[(&str, &str)]) -> Vec<(String, String)> {
    all.iter()
        .map(|(value, became)| ((*value).to_owned(), (*became).to_owned()))
        .collect()
}

#[test]
fn a_value_that_is_added_beside_plain_facts_holds() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    // What 0.1.0 captured, and what its `edit` made of it.
    let nurse = plain(&ada, &ann, "job", "nurse", None);
    let edit = json!({
        "do": "edit", "fact": nurse, "content": "doctor", "meaning": "happened", "by": ada.me, "view": "chat",
    });
    let doctor = ask(&ada, &edit);
    let connects = ada.got(doctor["fact"].as_str().unwrap())["connects"].clone();
    assert!(connects["added_beside"].is_null(), "R1021: {connects}");
    ada.done(&["fact", "add", &ann, "job=vet"]);
    assert_eq!(holds(&ada, &ann, "job"), ["doctor", "vet"], "R1019");
    ada.done(&["fact", "remove", doctor["fact"].as_str().unwrap()]);
    ada.done(&["fact", "add", &ann, "job=cook"]);
    assert_eq!(holds(&ada, &ann, "job"), ["cook", "vet"], "R1019, R1032");
    // A plain fact with a start that everything else is said after.
    plain(&ada, &ann, "city", "Rome", Some("2026-01-01"));
    ada.done(&["fact", "add", &ann, "city=Oslo"]);
    ada.done(&["fact", "add", &ann, "city=Kyiv", "--since", "2020-01-01"]);
    assert_eq!(holds(&ada, &ann, "city"), ["Kyiv", "Oslo", "Rome"], "R1019");
}

#[test]
fn a_plain_fact_ends_none_that_was_added() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    ada.done(&["fact", "add", &ann, "job=doctor"]);
    plain(&ada, &ann, "job", "pilot", Some("2026-01-01"));
    assert_eq!(holds(&ada, &ann, "job"), ["doctor", "nurse", "pilot"], "R1019");
    // Among plain facts of one source a later one ends an earlier one, as ever.
    plain(&ada, &ann, "job", "judge", Some("2026-02-01"));
    assert_eq!(holds(&ada, &ann, "job"), ["doctor", "judge", "nurse"], "R213");
}

#[test]
fn a_store_that_0_1_0_wrote_takes_one_more_value() {
    let place = super::Place::new();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/by-0.1.0.dna");
    std::fs::copy(fixture, place.store()).unwrap();
    // Three jobs of one datum, as 0.1.0 wrote them, two by those that `chat` included. What is said of somebody in a view
    // is seen there, whoever says it.
    let ann = "nvw0csyp/15";
    let json = |typed: &[&str]| -> Value {
        let typed = [typed, &["--view", "chat", "--format", "json"]].concat();
        serde_json::from_str(&place.run(&typed).done()).unwrap()
    };
    let field = json(&["fact", "show", ann])["facts"][0]["field"]
        .as_str()
        .unwrap()
        .to_owned();
    let vet = format!("{field}=vet");
    let cook = format!("{field}=cook");
    let jobs = || -> Vec<String> {
        let answer = json(&["fact", "show", ann, &field]);
        let rows = answer["facts"].as_array().unwrap().iter();
        rows.map(|one| one["value"].as_str().unwrap().to_owned()).collect()
    };
    assert_eq!(jobs(), ["teacher", "pilot", "baker"]);
    let facts = json(&["fact", "show", ann, &field])["facts"].clone();
    let by = facts[0]["by"].as_str().unwrap().to_owned();
    json(&["fact", "add", ann, &vet, "--by", &by]);
    assert_eq!(jobs(), ["teacher", "pilot", "baker", "vet"], "R1019");
    json(&["fact", "remove", facts[0]["fact"].as_str().unwrap(), "--by", &by]);
    json(&["fact", "add", ann, &cook, "--by", &by]);
    assert_eq!(jobs(), ["pilot", "baker", "vet", "cook"], "R1019, R1032");
}

/// `changed-0.1.0.dna` was written by the program of the release 0.1.0, with its requests `capture` and `edit`: Ann was a
/// nurse, and then became a doctor.
fn from_0_1_0() -> (Ada, String) {
    let place = super::Place::new();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/changed-0.1.0.dna");
    std::fs::copy(fixture, place.store()).unwrap();
    let mut ada = Ada {
        place,
        me: String::new(),
    };
    ada.me = ask(&ada, &json!({ "do": "views" }))["views"][0]["includes"][0]
        .as_str()
        .unwrap()
        .to_owned();
    let ann = ask(
        &ada,
        &json!({ "do": "named", "name": "Ann", "asked": { "view": "chat" } }),
    )["datums"][0]
        .as_str()
        .unwrap()
        .to_owned();
    (ada, ann)
}

#[test]
fn a_fact_that_0_1_0_changed_ends_no_value_that_is_added() {
    let (ada, ann) = from_0_1_0();
    assert_eq!(holds(&ada, &ann, "job"), ["doctor"]);
    ada.done(&["fact", "add", &ann, "job=vet"]);
    assert_eq!(holds(&ada, &ann, "job"), ["doctor", "vet"], "R1019");
    let doctor = ada.json(&["fact", "show", &ann, "job"])["facts"][0]["fact"].clone();
    ada.done(&["fact", "remove", doctor.as_str().unwrap()]);
    ada.done(&["fact", "add", &ann, "job=cook"]);
    assert_eq!(holds(&ada, &ann, "job"), ["cook", "vet"], "R1019, R1032");
}

#[test]
fn a_plain_fact_in_a_store_of_0_1_0_ends_only_the_plain_one() {
    let (ada, ann) = from_0_1_0();
    ada.done(&["fact", "add", &ann, "job=vet"]);
    ada.done(&["fact", "add", &ann, "job=cook"]);
    // As the program of 0.1.0 captures it, with the time of its recording as its start.
    let pilot = json!([{ "content": "pilot", "connects":
        { "subject": ann, "field": field(&ada, "job"), "starts_at": "#recording" } }]);
    ask(
        &ada,
        &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": pilot }),
    );
    assert_eq!(holds(&ada, &ann, "job"), ["cook", "pilot", "vet"], "R213, R1019");
}

#[test]
fn an_erased_value_is_nowhere_also_when_somebody_removed_it() {
    let ada = Ada::new();
    ada.done(&["view", "change", "chat", "--include", "Bo"]);
    let ann = ada.add(&["Ann"]);
    let fact = added(&ada, &[&ann, "note=xyzzy-secret"]);
    ada.done(&["fact", "remove", &fact, "--by", "Bo"]);
    let removal = ada.json(&["fact", "show", &fact]);
    assert_eq!(removal["facts"][0]["became"], "removed", "{removal}");
    let answer = ada.json(&["datum", "erase", &fact, "--yes"]);
    assert_eq!(answer["left"], json!([]), "R432: {answer}");
    let then = ada.json(&["fact", "show", &ann, "note", "--recorded-by", &fact]);
    assert!(!then.to_string().contains("xyzzy"), "R1032: {then}");
    let all = ada.json(&["do", r#"{"do":"changes"}"#]);
    assert!(!all.to_string().contains("xyzzy"), "R1032: {all}");
}

#[test]
fn a_fact_is_removed_also_when_what_it_replaced_was_dropped() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let tag = field(&ada, "tag");
    let view = ask(&ada, &json!({ "do": "views" }))["views"][0]["id"].clone();
    let schema = json!([{ "connects": { "view": view, "reads": tag, "by_rule": "dna:every" } },
        { "connects": { "view": view, "may_drop": tag } }]);
    ask(
        &ada,
        &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": schema }),
    );
    ada.done(&["fact", "add", &ann, "tag=a"]);
    ada.done(&["fact", "correct", &ann, "tag=b"]);
    let dropped = ask(&ada, &json!({ "do": "drop", "by": ada.me, "view": "chat" }));
    assert_eq!(dropped["dropped"].as_array().map(Vec::len), Some(1), "{dropped}");
    ada.done(&["fact", "remove", &ann, "tag"]);
    assert!(holds(&ada, &ann, "tag").is_empty(), "R1016");
    // A fact that was removed was right in its time, so it is not dropped.
    let dropped = ask(&ada, &json!({ "do": "drop", "by": ada.me, "view": "chat" }));
    assert_eq!(dropped["dropped"], json!([]), "R418: {dropped}");
}

#[test]
fn of_a_change_and_a_removal_at_once_one_is_refused() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    for round in 0..6 {
        let (field, verb) = (format!("job{round}"), ["change", "correct"][round % 2]);
        let nurse = ada.json(&["fact", "add", &ann, &format!("{field}=nurse")])["keys"]["fact"].clone();
        let nurse = nurse.as_str().unwrap();
        // Both name the fact, so whichever comes second is refused, also when it begins after the first is done.
        let both = [
            words(&["fact", verb, nurse, "doctor"]),
            words(&["fact", "remove", nurse]),
        ];
        assert_eq!(ada.at_once(&both), 1, "R906, R1034: {verb}");
    }
}

#[test]
fn a_removal_holds_whatever_rule_a_view_reads_by() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let tag = field(&ada, "tag");
    for (name, rule) in [("keeps", "every"), ("one", "current")] {
        let request = json!({ "do": "new-view", "name": name, "by": ada.me, "include": [ada.me], "reads": { tag.as_str(): rule } });
        ask(&ada, &request);
    }
    ada.done(&["fact", "add", &ann, "tag=a"]);
    ada.done(&["fact", "add", &ann, "tag=b"]);
    let first = ada.json(&["fact", "show", &ann, "tag"])["facts"][0]["fact"].clone();
    ada.done(&["fact", "remove", first.as_str().unwrap(), "--view", "one"]);
    for view in ["one", "keeps", "chat"] {
        assert_eq!(holds_with(&ada, &ann, "tag", &["--view", view]), ["b"], "R1032: {view}");
    }
}

#[test]
fn a_plan_ends_what_was_said_before_it_starts() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    ada.done(&["fact", "change", &ann, "job=doctor", "--since", "2999-01-01"]);
    ada.done(&["fact", "change", &ann, "job=vet"]);
    ada.done(&["fact", "change", &ann, "job=surgeon"]);
    assert_eq!(holds(&ada, &ann, "job"), ["surgeon"], "R1019");
    let then = ["--at", "2999-06-01"];
    assert_eq!(holds_with(&ada, &ann, "job", &then), ["doctor"], "R1019");
    assert_eq!(
        past(&ada, &ann, "job"),
        pairs(&[
            ("surgeon", "holds"),
            ("vet", "changed"),
            ("doctor", "not-yet"),
            ("nurse", "changed"),
        ]),
        "R1026"
    );
}

#[test]
fn a_plan_is_shown_and_can_be_cancelled() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    ada.done(&["fact", "change", &ann, "job=doctor", "--since", "2999-01-01"]);
    for typed in [
        &["fact", "show", &ann, "job"][..],
        &["fact", "show", &ann, "job", "--history"],
        &["fact", "show", &ann],
    ] {
        let answer = ada.json(typed);
        let plan = answer["facts"].as_array().unwrap().iter();
        let plan: Vec<_> = plan.filter(|one| one["became"] == "not-yet").collect();
        assert_eq!(plan.len(), 1, "R1024: {answer}");
        assert_eq!(
            (&plan[0]["value"], &plan[0]["since"]),
            (&json!("doctor"), &json!("2999-01-01")),
            "R1024: {answer}"
        );
        assert!(ada.done(typed).contains("not-yet"), "R1024");
    }
    let doctor = ada.json(&["fact", "show", &ann, "job"])["facts"][1]["fact"]
        .as_str()
        .unwrap()
        .to_owned();
    ada.done(&["fact", "remove", &doctor]);
    // The plan never took the place of the nurse.
    let then = ["--at", "2999-06-01"];
    assert_eq!(holds_with(&ada, &ann, "job", &then), ["nurse"], "R1032");
    assert_eq!(
        past(&ada, &ann, "job"),
        pairs(&[("doctor", "removed"), ("nurse", "holds")]),
        "R1026"
    );
    let row = ada.json(&["fact", "show", &doctor])["facts"][0].clone();
    assert_eq!(
        (&row["until"], &row["removed_by"]),
        (&Value::Null, &json!(ada.me)),
        "R1026: {row}"
    );
    ada.refused(&["fact", "remove", &doctor], "not-holding");
    ada.refused(&["fact", "change", &doctor, "vet"], "not-holding");
    // One that stands alone and was only planned.
    ada.done(&["fact", "add", &ann, "hat=red", "--since", "2999-01-01"]);
    let told = ada.run(&["fact", "show", &ann, "hat"]);
    assert!(told.out.contains("holding: \"0 facts hold in"), "R1025: {}", told.out);
}

#[test]
fn a_change_from_an_earlier_time_holds() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    // Beside others, plain with a start, and plain and planned.
    ada.done(&["fact", "add", &ann, "a=old", "--since", "2020-01-01"]);
    ada.done(&["fact", "change", &ann, "a=new", "--since", "2019-01-01"]);
    ada.done(&["fact", "change", &ann, "a=newer", "--since", "2018-01-01"]);
    assert_eq!(holds(&ada, &ann, "a"), ["newer"], "R1019");
    plain(&ada, &ann, "b", "old", Some("2020-01-01"));
    ada.done(&["fact", "change", &ann, "b=new", "--since", "2019-01-01"]);
    assert_eq!(holds(&ada, &ann, "b"), ["new"], "R1021");
    let plan = plain(&ada, &ann, "c", "old", Some("2999-01-01"));
    ada.done(&["fact", "change", &plan, "new"]);
    assert_eq!(holds_with(&ada, &ann, "c", &["--at", "2999-06-01"]), ["new"], "R1021");
}

#[test]
fn a_change_of_one_plain_fact_leaves_the_others_of_its_capture() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let pet = field(&ada, "pet");
    let datums = json!([
        { "key": "cat", "content": "cat", "connects": { "subject": ann, "field": pet } },
        { "content": "dog", "connects": { "subject": ann, "field": pet } },
    ]);
    let made = ask(
        &ada,
        &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": datums }),
    );
    let cat = made["keys"]["cat"].as_str().unwrap();
    ada.done(&["fact", "change", cat, "fox", "--since", "2999-01-01"]);
    let fox = ada.json(&["fact", "change", cat, "eel"]);
    assert_eq!(holds(&ada, &ann, "pet"), ["dog", "eel"], "R1021");
    ada.done(&["fact", "change", fox["fact"].as_str().unwrap(), "hen"]);
    assert_eq!(holds(&ada, &ann, "pet"), ["dog", "hen"], "R1021");
    // The two changes of the cat are one line, so the plan ends what was said since.
    let then = ["--at", "2999-06-01"];
    assert_eq!(holds_with(&ada, &ann, "pet", &then), ["dog", "fox"], "R1019");
}

#[test]
fn a_removal_is_taken_back_by_withdrawing_it() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    ada.done(&["fact", "change", &ann, "job=doctor"]);
    let removed = ada.json(&["fact", "remove", &ann, "job"]);
    let removal = removed["ids"][0].clone();
    let undo =
        json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": [{ "connects": { "withdraws": removal } }] });
    ask(&ada, &undo);
    assert_eq!(holds(&ada, &ann, "job"), ["doctor"], "R1032");
    assert_eq!(
        past(&ada, &ann, "job"),
        pairs(&[("doctor", "holds"), ("nurse", "changed")]),
        "R1032"
    );
    ada.done(&["fact", "remove", &ann, "job"]);
    assert!(holds(&ada, &ann, "job").is_empty(), "R1032");
}

#[test]
fn a_search_with_history_marks_what_was_removed() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "note=quokka"]);
    ada.done(&["fact", "remove", &ann, "note"]);
    assert_eq!(
        ada.json(&["datum", "search", "quokka"])["answers"][0]["datums"],
        json!([]),
        "R1032"
    );
    let found = ada.json(&["datum", "search", "quokka", "--history"]);
    let one = &found["answers"][0]["datums"][0]["fits"][0];
    assert!(one.get("corrected_by").is_none(), "R1035: {found}");
    assert!(one["removed_by"][0].is_string(), "R1035: {found}");
    let out = ada.done(&["datum", "search", "quokka", "--history"]);
    assert!(out.contains("removed") && !out.contains("corrected"), "R578: {out}");
}

/// The request that a program sends for a change of one fact.
fn edited(ada: &Ada, fact: &str, value: &str) -> Value {
    let edit = json!({
        "do": "edit", "fact": fact, "content": value, "meaning": "happened", "by": ada.me, "view": "chat",
    });
    ask(ada, &edit)["fact"].clone()
}

#[test]
fn a_program_that_keeps_the_first_identity_has_the_latest_value() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let first = [
        plain(&ada, &ann, "status", "todo", None),
        added(&ada, &[&ann, "mood=todo"]),
    ];
    for (fact, field) in first.iter().zip(["status", "mood"]) {
        for value in ["doing", "review", "done"] {
            edited(&ada, fact, value);
            assert_eq!(holds(&ada, &ann, field), [value], "R1021");
        }
        let all = [
            ("done", "holds"),
            ("review", "changed"),
            ("doing", "changed"),
            ("todo", "changed"),
        ];
        assert_eq!(past(&ada, &ann, field), pairs(&all), "R1026");
    }
}

#[test]
fn of_two_changes_at_once_the_later_one_holds() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    for round in 0..6 {
        let field = format!("status{round}");
        match round % 2 {
            0 => plain(&ada, &ann, &field, "todo", None),
            _ => added(&ada, &[&ann, &format!("{field}=todo")]),
        };
        let both = ["review", "done"].map(|value| words(&["fact", "change", &ann, &format!("{field}={value}")]));
        assert_eq!(ada.at_once(&both), 2, "R1021");
        assert_eq!(holds(&ada, &ann, &field).len(), 1, "R1021");
    }
}

#[test]
fn a_change_from_before_an_earlier_value_is_what_holds() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse", "--since", "2020-01-01"]);
    plain(&ada, &ann, "role", "nurse", Some("2020-01-01"));
    for field in ["job", "role"] {
        ada.done(&["fact", "change", &ann, &format!("{field}=boss")]);
        ada.done(&[
            "fact",
            "change",
            &ann,
            &format!("{field}=cook"),
            "--since",
            "2018-01-01",
        ]);
        for more in [&[][..], &["--at", "2021-01-01"]] {
            assert_eq!(holds_with(&ada, &ann, field, more), ["cook"], "R1036: {field}");
        }
        let all = [("cook", "holds"), ("boss", "never-held"), ("nurse", "never-held")];
        assert_eq!(past(&ada, &ann, field), pairs(&all), "R1036: {field}");
    }
}

#[test]
fn a_changed_value_is_removed_where_the_change_did_not_end_it() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let (tag, price) = (field(&ada, "tag"), field(&ada, "price"));
    let reads = json!({ tag.as_str(): "every", price.as_str(): "sum" });
    ask(
        &ada,
        &json!({ "do": "new-view", "name": "rules", "by": ada.me, "include": [ada.me], "reads": reads }),
    );
    // `dna:mentions` is read as "every" in each view.
    for (field, view) in [("dna:mentions", "chat"), ("tag", "rules")] {
        let bob = added(&ada, &[&ann, &format!("{field}=bob")]);
        ada.done(&["fact", "change", &bob, "cid"]);
        let refused = ada.refused(&["fact", "remove", &ann, field, "--view", view], "several-facts");
        assert!(
            refused["help"].to_string().contains(&format!("fact remove {bob}")),
            "R906: {refused}"
        );
        ada.done(&["fact", "remove", &bob, "--view", view]);
        assert_eq!(holds_with(&ada, &ann, field, &["--view", view]), ["cid"], "R906");
        ada.done(&["fact", "remove", &ann, field, "--view", view]);
        assert!(holds_with(&ada, &ann, field, &["--view", view]).is_empty(), "R906");
    }
    let two = added(&ada, &[&ann, "price=2"]);
    ada.done(&["fact", "change", &two, "3", "--view", "rules"]);
    let total = || {
        let asked = json!({ "do": "state", "thing": ann, "field": price, "asked": { "view": "rules" } });
        ask(&ada, &asked)["state"][0]["total"].clone()
    };
    assert_eq!(total(), 5);
    ada.done(&["fact", "remove", &two, "--view", "rules"]);
    assert_eq!(total(), 3, "R906");
}

#[test]
fn a_removal_tells_what_is_planned() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    ada.done(&["fact", "change", &ann, "job=doctor", "--since", "2999-01-01"]);
    let doctor = ada.json(&["fact", "show", &ann, "job"])["facts"][1]["fact"].clone();
    let typed = ["fact", "remove", &ann, "job"];
    let told = ada.run(&typed);
    assert_eq!(holds_with(&ada, &ann, "job", &["--at", "2999-06-01"]), ["doctor"]);
    ada.follow_all(&told);
    let told = told.done();
    assert!(told.contains("planned[1]{fact,value,since,by}:"), "R1016: {told}");
    assert!(told.contains("doctor,2999-01-01,"), "R1016: {told}");
    let cancel = format!("fact remove {}", doctor.as_str().unwrap());
    // The steps that were offered brought the first back and cancelled the plan. JSON tells the same, and nothing where nothing is planned.
    assert!(told.contains(&cancel), "R1016: {told}");
    let then = holds_with(&ada, &ann, "job", &["--at", "2999-06-01"]);
    assert_eq!(then, ["nurse"], "R1016, R1170");
    ada.done(&typed);
    ada.done(&["fact", "add", &ann, "job=vet"]);
    ada.done(&["fact", "change", &ann, "job=judge", "--since", "2999-01-01"]);
    let judge = ada.json(&["fact", "show", &ann, "job"])["facts"][1]["fact"].clone();
    let answer = ada.json(&typed);
    let plan = json!([{ "fact": judge, "value": "judge", "links_to": null, "since": "2999-01-01", "by": ada.me }]);
    assert_eq!(answer["planned"], plan, "R1016: {answer}");
    ada.done(&["fact", "add", &ann, "hat=red"]);
    assert!(ada.json(&["fact", "remove", &ann, "hat"])["planned"].is_null(), "R1016");
}

#[test]
fn an_offered_command_asks_about_the_same_scope_and_people() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let home = field(&ada, "home");
    let plan = ada.add(&["plan b"]);
    let mut said = vec![];
    for value in ["Rome", "Oslo", "Kyiv"] {
        let connects = json!({ "subject": ann, "field": home, "claimed_in": plan, "added_beside": home });
        let datums = json!([{ "key": "fact", "content": value, "connects": connects }]);
        let made = ask(
            &ada,
            &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": datums }),
        );
        said.push(made["keys"]["fact"].as_str().unwrap().to_owned());
    }
    let scope = format!("--scope {plan}");
    let offers = |typed: &[&str], wanted: &[&str]| {
        let told = ada.run(typed);
        ada.follow_all(&told);
        let told = told.done();
        let lines: Vec<&str> = told.lines().filter(|line| line.contains("dna fact show")).collect();
        assert!(!lines.is_empty(), "R583: {told}");
        for line in lines {
            assert!(wanted.iter().all(|one| line.contains(one)), "R583: {line}");
        }
    };
    offers(&["fact", "change", &said[0], "Bern"], &[&scope]);
    offers(&["fact", "correct", &said[1], "Bonn"], &[&scope]);
    offers(&["fact", "remove", &said[2]], &[&scope]);
    offers(&["fact", "show", &said[2], "--history"], &[&scope]);
    let more = ["--scope", &plan, "--only", &ada.me, "--all"];
    for asked in [&more[..4], &[&more[..2], &more[4..]].concat()] {
        let wanted: Vec<String> = match asked.len() {
            4 => vec![scope.clone(), format!("--only {}", ada.me)],
            _ => vec![scope.clone(), "--all".to_owned()],
        };
        let wanted: Vec<&str> = wanted.iter().map(String::as_str).collect();
        offers(&[&["fact", "show", &ann, "home"], asked].concat(), &wanted);
        offers(&[&["fact", "show", &ann, "home", "--history"], asked].concat(), &wanted);
        offers(&[&["fact", "show", &ann, "--history"], asked].concat(), &wanted);
        offers(&[&["fact", "show", &said[0]], asked].concat(), &wanted);
        offers(&[&["fact", "show", &said[0], "--history"], asked].concat(), &wanted);
    }
    // Where nothing holds in the scope any more, a refusal offers its past.
    let connects = json!({ "subject": ann, "field": home, "claimed_in": ada.add(&["plan c"]) });
    let datums = json!([{ "key": "fact", "content": "Rome", "connects": connects }]);
    let made = ask(
        &ada,
        &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": datums }),
    );
    let alone = made["keys"]["fact"].as_str().unwrap();
    ada.done(&["fact", "remove", alone]);
    let refused = ada.refused(&["fact", "remove", alone], "not-holding");
    let scope = format!("--scope {}", connects["claimed_in"].as_str().unwrap());
    assert!(refused["help"][0].as_str().unwrap().contains(&scope), "R583: {refused}");
}

#[test]
fn a_removal_cuts_a_long_list_of_what_is_planned() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse"]);
    let plans: Vec<String> = (0..31).map(|at| format!("job=plan{at}")).collect();
    let mut typed = vec!["fact", "add", &ann];
    typed.extend(plans.iter().map(String::as_str));
    typed.extend(["--since", "2999-01-01"]);
    ada.done(&typed);
    let told = ada.run(&["fact", "remove", &ann, "job"]).done();
    assert!(told.contains("planned_count: 31"), "R1016: {told}");
    assert!(told.contains("planned[30]{fact,value,since,by}:"), "R1016: {told}");
    assert_eq!(told.matches("fact remove ").count(), 30, "R1016: {told}");
    ada.done(&["fact", "add", &ann, "job=vet"]);
    let answer = ada.json(&["fact", "remove", &ann, "job"]);
    assert_eq!(answer["planned"].as_array().unwrap().len(), 31, "R1016: {answer}");
}

#[test]
fn a_long_list_of_what_holds_is_cut() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let values: Vec<String> = (0..32).map(|at| format!("pet=pet{at}")).collect();
    let mut typed = vec!["fact", "add", &ann];
    typed.extend(values.iter().map(String::as_str));
    let told = ada.run(&typed).done();
    assert!(told.contains("holds_count: 32"), "R889: {told}");
    assert!(told.contains("holds[30]{"), "R889: {told}");
    let facts = ada.json(&["fact", "show", &ann, "pet"])["state"][0]["facts"].clone();
    let removed = |at: usize| facts[at]["id"].as_str().unwrap().to_owned();
    let told = ada.run(&["fact", "remove", &removed(0)]).done();
    assert!(
        told.contains("holds_count: 31") && told.contains("holds[30]{"),
        "R1016: {told}"
    );
    assert!(
        ada.run(&["fact", "remove", &removed(1), "--full"])
            .done()
            .contains("holds[30]{"),
        "R1016"
    );
    let answer = ada.json(&["fact", "add", &ann, "pet=cat"]);
    assert_eq!(answer["holds"].as_array().unwrap().len(), 31, "R889: {answer}");
}
