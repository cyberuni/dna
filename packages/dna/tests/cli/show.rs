//! `fact show`: what holds, and with `--history` what no longer does and what became of it.

use super::captured;
use super::names::Ada;
use serde_json::{json, Value};

/// The identity of the fact that holds first in a field.
fn holding(ada: &Ada, thing: &str, field: &str) -> String {
    let answer = ada.json(&["fact", "show", thing, field]);
    answer["facts"][0]["fact"].as_str().unwrap().to_owned()
}

/// Each row of an answer as JSON: the value and the word of what became of it.
fn rows(answer: &Value) -> Vec<(Value, String)> {
    let all = answer["facts"].as_array().unwrap().iter();
    all.map(|one| (one["value"].clone(), one["became"].as_str().unwrap().to_owned()))
        .collect()
}

fn row(value: &str, became: &str) -> (Value, String) {
    (json!(value), became.to_owned())
}

fn header(out: &str) -> &str {
    out.lines().next().unwrap_or_default()
}

/// Ann with a field that changed, one that was corrected, one that was removed, and one with two values.
fn ann(ada: &Ada) -> String {
    let ann = ada.add(&["Ann", "--alias", "who/ann"]);
    ada.done(&["fact", "add", &ann, "job=nurse", "city=Rome", "pet=cat", "tag=a"]);
    ada.done(&["fact", "change", &ann, "job=boss"]);
    ada.done(&["fact", "correct", &ann, "city=Oslo"]);
    ada.done(&["fact", "remove", &ann, "pet"]);
    ada.done(&["fact", "add", &ann, "tag=b"]);
    ann
}

#[test]
fn what_holds_is_shown_for_every_field_and_for_one() {
    let ada = Ada::new();
    let thing = ann(&ada);
    let before = ada.last();
    let all = ada.done(&["fact", "show", "who/ann"]);
    assert_eq!(header(&all), "facts[5]{field,value,since,by,fact}:", "R1024: {all}");
    assert!(!all.contains("who/ann,"), "R1024: {all}");
    assert!(all.contains("fact show who/ann --history"), "R1024: {all}");
    ada.follow_all(&ada.run(&["fact", "show", "who/ann"]));
    let job = ada.done(&["fact", "show", &thing, "job"]);
    assert_eq!(header(&job), "facts[1]{value,since,by,fact}:", "R1024: {job}");
    assert!(job.contains("boss") && !job.contains("nurse"), "R1024: {job}");
    let none = ada.done(&["fact", "show", &thing, "pet"]);
    assert!(
        none.starts_with(&format!("facts: \"0 facts hold in \\\"pet\\\" for \\\"{thing}\\\"\"")),
        "R1025: {none}"
    );
    let answer = ada.json(&["fact", "show", &thing, "job"]);
    assert_eq!(rows(&answer), [row("boss", "holds")], "R1027: {answer}");
    assert_eq!(answer["state"][0]["rule"], "current", "R1027: {answer}");
    assert_eq!(ada.last(), before, "R1024");
}

#[test]
fn the_history_says_what_became_of_each_value() {
    let ada = Ada::new();
    let thing = ann(&ada);
    let job = ada.done(&["fact", "show", &thing, "job", "--history"]);
    assert_eq!(
        header(&job),
        "facts[2]{value,since,until,became,into,by,fact}:",
        "R1026: {job}"
    );
    let answer = ada.json(&["fact", "show", &thing, "job", "--history"]);
    assert_eq!(rows(&answer), [row("boss", "holds"), row("nurse", "changed")], "R1026");
    assert_eq!(answer["facts"][1]["into"], json!([answer["facts"][0]["fact"]]), "R1026");
    assert_eq!(answer["facts"][1]["until"], answer["facts"][0]["since"], "R1026");
    assert_eq!(answer["facts"][1]["since"], Value::Null, "R1026");

    let city = ada.done(&["fact", "show", &thing, "city", "--history"]);
    assert_eq!(header(&city), "facts[2]{value,became,into,by,fact}:", "R1026: {city}");
    assert!(city.contains("  Rome,corrected,"), "R1026: {city}");

    let pet = ada.done(&["fact", "show", &thing, "pet", "--history"]);
    assert_eq!(
        header(&pet),
        "facts[1]{value,until,became,by,removed_by,fact}:",
        "R1026: {pet}"
    );
    assert!(pet.contains("holding: \"0 facts hold in \\\"pet\\\""), "R1025: {pet}");
    let answer = ada.json(&["fact", "show", &thing, "pet", "--history"]);
    assert_eq!(rows(&answer), [row("cat", "removed")], "R1026: {answer}");
    assert_eq!(answer["facts"][0]["removed_by"], *ada.me, "R1026");

    let tags = ada.json(&["fact", "show", &thing, "tag", "--history"]);
    assert_eq!(rows(&tags), [row("b", "holds"), row("a", "holds")], "R1026");

    // Every field, each grouped, newest first in each.
    let all = ada.done(&["fact", "show", &thing, "--history"]);
    assert!(
        header(&all).starts_with("facts[8]{field,value,since,until,became,into,by,removed_by,fact}"),
        "R1029: {all}"
    );
    let answer = ada.json(&["fact", "show", &thing, "--history"]);
    assert_eq!(
        rows(&answer),
        [
            row("Ann", "holds"),
            row("boss", "holds"),
            row("nurse", "changed"),
            row("Oslo", "holds"),
            row("Rome", "corrected"),
            row("cat", "removed"),
            row("b", "holds"),
            row("a", "holds"),
        ],
        "R1029: {answer}"
    );
    ada.follow_all(&ada.run(&["fact", "show", &thing, "--history"]));
}

#[test]
fn one_fact_says_when_it_holds_no_longer() {
    let ada = Ada::new();
    let thing = ann(&ada);
    let city = ada.json(&["fact", "show", &thing, "city", "--history"]);
    let (oslo, rome) = (
        city["facts"][0]["fact"].as_str().unwrap().to_owned(),
        city["facts"][1]["fact"].as_str().unwrap().to_owned(),
    );
    let out = ada.done(&["fact", "show", &rome]);
    assert_eq!(header(&out), "facts[1]{value,became,into,by,fact}:", "R1028: {out}");
    assert!(out.contains(&format!("fact show {oslo} ")), "R1028: {out}");
    ada.follow_all(&ada.run(&["fact", "show", &rome]));
    let held = ada.done(&["fact", "show", &oslo]);
    assert_eq!(header(&held), "facts[1]{value,by,fact}:", "R1028: {held}");

    let job = holding(&ada, &thing, "job");
    ada.done(&["fact", "add", &job, "source=cv"]);
    let about = ada.done(&["fact", "show", &job]);
    assert!(about.contains("facts_about_it: 1\n"), "R1028: {about}");
    assert!(about.contains(&format!("datum show {job}")), "R1028: {about}");
    ada.follow_all(&ada.run(&["fact", "show", &job]));
    let past = ada.json(&["fact", "show", &job, "--history"]);
    assert_eq!(
        rows(&past),
        [row("boss", "holds"), row("nurse", "changed")],
        "R1028: {past}"
    );
}

#[test]
fn a_history_reads_truthfully() {
    let ada = Ada::new();
    let thing = ada.add(&["x"]);
    // What a change from an earlier time overtakes never held.
    ada.done(&["fact", "add", &thing, "old=a", "--since", "2020-01-01"]);
    ada.done(&["fact", "change", &thing, "old=b", "--since", "2019-01-01"]);
    let old = ada.json(&["fact", "show", &thing, "old", "--history"]);
    assert_eq!(rows(&old), [row("b", "holds"), row("a", "never-held")], "R1026: {old}");

    // Two who said a value each, and a merged datum.
    let other = ada.add(&["y"]);
    ada.done(&["view", "change", "chat", "--include", "Bo"]);
    ada.done(&["fact", "add", &other, "tag=bo", "--by", "Bo"]);
    ada.done(&["fact", "add", &thing, "tag=ada"]);
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": other, "of": thing } }] });
    ada.done(&["do", &captured(&merge.to_string())]);
    let tags = ada.done(&["fact", "show", &thing, "tag", "--history"]);
    assert!(
        tags.contains("bo,holds,Bo (") && tags.contains("ada,holds,Ada ("),
        "R1026: {tags}"
    );

    // An erased value stays, marked.
    ada.done(&["fact", "add", &thing, "nick=al"]);
    let nick = holding(&ada, &thing, "nick");
    ada.done(&["datum", "erase", &nick, "--yes"]);
    let out = ada.done(&["fact", "show", &thing, "nick", "--history"]);
    assert!(out.contains("null,holds,") && out.contains("erased"), "R1026: {out}");

    // One that starts later is a plan, with its start.
    ada.done(&["fact", "add", &thing, "hat=red", "--since", "2999-01-01"]);
    for typed in [
        &["fact", "show", &thing, "hat"][..],
        &["fact", "show", &thing, "hat", "--history"],
    ] {
        let hat = ada.done(typed);
        assert!(hat.contains("red,2999-01-01,not-yet,"), "R1026: {hat}");
        assert!(hat.contains("holding: \"0 facts hold in \\\"hat\\\""), "R1025: {hat}");
    }
}

#[test]
fn the_old_ways_to_ask_lead_to_fact_show() {
    let ada = Ada::new();
    ann(&ada);
    let told = ada.run(&["fact", "history", "who/ann", "job"]);
    assert_eq!(told.status, 2, "R1030: {}", told.out);
    assert!(
        told.help()[0].contains("fact show who/ann job --history"),
        "R1030: {}",
        told.out
    );
    ada.follow_all(&told);
    let typed = [
        "datum",
        "show",
        "who/ann",
        "--field",
        "job",
        "--at",
        "2026-01-01",
        "--only",
        "Ada",
    ];
    let told = ada.run(&typed);
    assert_eq!(told.status, 2, "R1030: {}", told.out);
    assert!(
        told.help()[0].contains("fact show who/ann job --at 2026-01-01 --only Ada"),
        "R1030: {}",
        told.out
    );
    ada.follow_all(&told);
    let last = ada.last().as_str().unwrap().to_owned();
    for typed in [
        &["fact", "show", "who/ann", "job", "--history", "--at", "2026-01-01"][..],
        &[
            "fact",
            "show",
            "who/ann",
            "job",
            "--history",
            "--recorded-by",
            last.as_str(),
        ],
    ] {
        let told = ada.run(typed);
        assert_eq!(told.status, 2, "R1030: {}", told.out);
        ada.follow_all(&told);
    }
}

#[test]
fn a_fact_that_was_said_anew_before_it_started_holds_no_longer() {
    let ada = Ada::new();
    let thing = ada.add(&["x"]);
    let added = ada.json(&["fact", "add", &thing, "hat=red", "--since", "2999-01-01"]);
    let red = added["keys"]["fact"].as_str().unwrap().to_owned();
    ada.done(&["fact", "correct", &red, "blue"]);
    for typed in [
        &["fact", "correct", red.as_str(), "green"][..],
        &["fact", "change", &red, "green"],
        &["fact", "remove", &red],
    ] {
        let refused = ada.refused(typed, "not-holding");
        assert_eq!(refused["facts"][0]["value"], "blue", "R1013: {refused}");
    }
    let shown = ada.json(&["fact", "show", &red]);
    assert_eq!(rows(&shown), [row("red", "corrected")], "R1028: {shown}");
    ada.follow_all(&ada.run(&["fact", "correct", &red, "green"]));
}

#[test]
fn a_value_beside_others_is_shown_with_who_said_it() {
    let ada = Ada::new();
    ada.done(&["view", "change", "chat", "--include", "Bo"]);
    let thread = ada.add(&["Launch", "--alias", "t/launch"]);
    let posted = ada.json(&["thread", "post", &thread, "Hello?", "--by", "Bo", "--awaits", "Ada"]);
    let message = posted["message"].as_str().unwrap().to_owned();
    ada.done(&["fact", "add", &message, "text=Other text"]);
    for typed in [&["thread", "read", "t/launch"][..], &["inbox", "--by", "Ada"]] {
        let out = ada.done(typed);
        assert!(
            out.contains("Hello? (Bo) / Other text (Ada)"),
            "R1018: {typed:?}: {out}"
        );
    }
}

#[test]
fn an_offered_command_keeps_what_was_typed() {
    let ada = Ada::new();
    let thing = ada.add(&["x", "--alias", "a/x"]);
    let why = ada.add(&["why"]);
    let typed = [
        "fact",
        "add",
        "job=nurse",
        "city=Rome",
        "--since",
        "2030-01-01",
        "--because",
        &why,
    ];
    let told = ada.run(&typed);
    for offered in told.help() {
        assert!(
            offered.contains("--since 2030-01-01") && offered.contains("--because"),
            "R583: {offered}"
        );
    }
    ada.follow_all(&told);
    let typed = ["fact", "add", "job=nurse", "city=Rome", "--because", &why];
    ada.follow_all(&ada.run(&typed));
    let told = ada.run(&["fact", "change", "a/x", "a", "b", "--since", "2030-01-01"]);
    assert!(
        told.err.contains("--since 2030-01-01") || told.out.contains("--since 2030-01-01"),
        "R583: {}",
        told.out
    );
    let _ = thing;
}

#[test]
fn a_field_that_was_used_is_named() {
    let ada = Ada::new();
    let thing = ada.add(&["x"]);
    ada.done(&["fact", "add", &thing, "job=nurse", "city=Rome"]);
    for typed in [
        ["fact", "change", &thing, "JOB=vet", "CITY=Oslo"],
        ["fact", "correct", &thing, "JOB=cook", "CITY=Lima"],
    ] {
        let answer = ada.json(&typed);
        assert_eq!(
            answer["used_fields"].as_array().map(Vec::len),
            Some(2),
            "R1002: {answer}"
        );
    }
    let answer = ada.json(&["fact", "add", &thing, "JOB=a", "CITY=b", "size=1"]);
    assert_eq!(
        answer["used_fields"].as_array().map(Vec::len),
        Some(2),
        "R888: {answer}"
    );
    let out = ada.done(&["fact", "add", &thing, "JOB=c", "CITY=d"]);
    assert!(
        out.contains("used_fields: \"job (") && out.contains("city ("),
        "R888: {out}"
    );
}

#[test]
fn a_field_has_no_space_around_it() {
    let ada = Ada::new();
    let thing = ada.add(&["x", "--alias", "a/x"]);
    let before = ada.last();
    for typed in [
        &["fact", "add", "a/x", "job = nurse"][..],
        &["fact", "add", "a/x", " job=nurse"],
    ] {
        let refused = ada.refused(typed, "not-named");
        assert!(
            refused["help"][0].as_str().unwrap().contains("fact add a/x job=nurse "),
            "R1031: {refused}"
        );
    }
    assert_eq!(ada.last(), before, "R1031");
    ada.follow_all(&ada.run(&["fact", "add", "a/x", "job = nurse"]));
    assert_eq!(
        rows(&ada.json(&["fact", "show", &thing, "job"])),
        [row("nurse", "holds")]
    );
}

#[test]
fn a_store_that_0_1_0_wrote_is_shown() {
    let place = super::Place::new();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/by-0.1.0.dna");
    std::fs::copy(fixture, place.store()).unwrap();
    // Ann and the one who recorded it each said a job of one datum, as 0.1.0 wrote it. Bob, whom `chat` does not include,
    // said a third.
    let thing = "nvw0csyp/15";
    let told = place.run(&["fact", "show", thing, "--history", "--view", "chat", "--format", "json"]);
    let answer: Value = serde_json::from_str(&told.done()).unwrap();
    assert_eq!(
        rows(&answer),
        [row("pilot", "holds"), row("teacher", "holds")],
        "R891: {answer}"
    );
}

#[test]
fn a_history_in_a_story_goes_by_its_timeline_and_not_by_the_names_of_its_points() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=none", "home=none"]);
    let field = |name: &str| ada.json(&["alias", "show", &format!("field:{name}")])["datum"].clone();
    let (job, home) = (field("job"), field("home"));
    // The names of the points sort the other way round than the timeline does.
    let story = json!({ "by": ada.me, "datums": [
        { "key": "story", "content": "story" },
        { "key": "nine", "content": "chapter 9" },
        { "key": "ten", "content": "chapter 10" },
        { "key": "line", "content": "line" },
        { "connects": { "member": "#nine", "set": "#line" } },
        { "connects": { "member": "#ten", "set": "#line" } },
        { "connects": { "subject": "#story", "timeline": "#line" } },
        { "key": "nurse", "content": "nurse",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#nine" } },
        { "content": "vet",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#ten", "follows": "#nurse" } },
        { "key": "inn", "content": "inn",
          "connects": { "subject": ann, "field": home, "claimed in": "#story", "starts at": "#ten" } },
        { "content": "ship",
          "connects": { "subject": ann, "field": home, "claimed in": "#story", "starts at": "#nine", "follows": "#inn" } },
    ] });
    let keys = ada.json(&["do", &captured(&story.to_string())])["keys"].clone();
    let scope = keys["story"].as_str().unwrap();
    let past = |field: &str| ada.json(&["fact", "show", &ann, field, "--history", "--scope", scope]);

    let jobs = past("job");
    assert_eq!(
        rows(&jobs),
        [row("vet", "holds"), row("nurse", "changed")],
        "R1026: {jobs}"
    );
    assert_eq!(jobs["facts"][1]["until"], "chapter 10", "R1026: {jobs}");
    let nurse = keys["nurse"].as_str().unwrap();
    let one = ada.json(&["fact", "show", nurse]);
    assert_eq!(rows(&one), [row("nurse", "changed")], "R1028: {one}");

    // What a fact that starts at an earlier point follows never held.
    let homes = past("home");
    let inn = homes["facts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["value"] == "inn");
    assert_eq!(inn.unwrap()["became"], "never-held", "R1026: {homes}");
}

#[test]
fn a_history_of_points_with_no_known_order_does_not_say_that_a_fact_never_held() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=none", "home=none"]);
    let field = |name: &str| ada.json(&["alias", "show", &format!("field:{name}")])["datum"].clone();
    let (job, home) = (field("job"), field("home"));
    // "chapter 9" is not on the timeline, so nothing says whether it is before "chapter 10".
    let story = json!({ "by": ada.me, "datums": [
        { "key": "story", "content": "story" },
        { "key": "ten", "content": "chapter 10" },
        { "key": "loose", "content": "chapter 9" },
        { "key": "line", "content": "line" },
        { "connects": { "member": "#ten", "set": "#line" } },
        { "connects": { "subject": "#story", "timeline": "#line" } },
        { "key": "nurse", "content": "nurse",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#loose" } },
        { "content": "vet",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#ten", "follows": "#nurse" } },
        { "key": "inn", "content": "inn",
          "connects": { "subject": ann, "field": home, "claimed in": "#story", "starts at": "#ten" } },
        { "content": "ship",
          "connects": { "subject": ann, "field": home, "claimed in": "#story", "starts at": "#loose", "follows": "#inn" } },
    ] });
    let keys = ada.json(&["do", &captured(&story.to_string())])["keys"].clone();
    let scope = keys["story"].as_str().unwrap();

    // Each row: the value, since when, until when, and what became of it.
    let told = |typed: &[&str]| -> Vec<Value> {
        let text = ada.done(typed);
        assert!(!text.contains("never-held"), "R1026: {text}");
        let all = ada.json(typed)["facts"].as_array().unwrap().clone();
        let row = |one: &Value| json!([one["value"], one["since"], one["until"], one["became"]]);
        all.iter().map(row).collect()
    };
    // Whether the point without a place is that of the fact before or of the one that follows it, DNA says which fact has
    // no place, and no end of the other.
    for (field, rows) in [
        (
            "job",
            [
                json!(["vet", "chapter 10", null, "holds"]),
                json!(["nurse", "chapter 9", null, "unplaced"]),
            ],
        ),
        (
            "home",
            [
                json!(["ship", "chapter 9", null, "unplaced"]),
                json!(["inn", "chapter 10", null, "holds"]),
            ],
        ),
    ] {
        let typed = ["fact", "show", &ann, field, "--history", "--scope", scope];
        assert_eq!(told(&typed), rows, "R1026: {field}");
    }
    let nurse = keys["nurse"].as_str().unwrap();
    assert_eq!(
        told(&["fact", "show", nurse]),
        [json!(["nurse", "chapter 9", null, "unplaced"])],
        "R1028"
    );
    let shown = ada.done(&["datum", "show", nurse]);
    assert!(
        shown.contains("became: unplaced\n") && !shown.contains("until:"),
        "R1046: {shown}"
    );
}

#[test]
fn a_history_takes_the_timeline_that_the_question_takes() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=none"]);
    let job = ada.json(&["alias", "show", "field:job"])["datum"].clone();
    let story = json!({ "by": ada.me, "datums": [
        { "key": "story", "content": "story" },
        { "key": "one", "content": "chapter 1" },
        { "key": "two", "content": "chapter 2" },
        { "key": "three", "content": "chapter 3" },
        { "key": "line", "content": "line" },
        { "connects": { "member": "#one", "set": "#line" } },
        { "connects": { "member": "#two", "set": "#line" } },
        { "connects": { "member": "#three", "set": "#line" } },
        { "connects": { "subject": "#story", "timeline": "#line" } },
        { "key": "smith", "content": "smith",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#one" } },
        { "content": "captain",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#two", "follows": "#smith" } },
    ] });
    let keys = ada.json(&["do", &captured(&story.to_string())])["keys"].clone();
    let key = |name: &str| keys[name].as_str().unwrap().to_owned();
    // Eve, whom the view leaves out, gives the story a timeline in the reverse order.
    let eve = ada.add(&["Eve"]);
    let reverse = json!({ "by": eve, "datums": [
        { "key": "line", "content": "reverse" },
        { "connects": { "member": key("three"), "set": "#line" } },
        { "connects": { "member": key("two"), "set": "#line" } },
        { "connects": { "member": key("one"), "set": "#line" } },
        { "connects": { "subject": key("story"), "timeline": "#line" } },
    ] });
    ada.done(&["do", &captured(&reverse.to_string())]);
    let (scope, smith, one) = (key("story"), key("smith"), key("one"));

    let then = ada.json(&["fact", "show", &ann, "job", "--scope", &scope, "--at", &one]);
    assert_eq!(then["facts"][0]["value"], "smith", "R234: {then}");
    let history = ["fact", "show", &ann, "job", "--history", "--scope", &scope];
    for typed in [
        &history[..],
        &["fact", "show", &smith],
        &[&history[..], &["--only", "Ada"]].concat(),
    ] {
        let answer = ada.json(typed);
        let told = answer["facts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["value"] == "smith");
        let told = told.unwrap();
        assert_eq!(told["became"], "changed", "R1026: {typed:?}: {answer}");
        if typed.len() > 3 {
            assert_eq!(told["until"], "chapter 2", "R1026: {typed:?}: {answer}");
        }
    }
}

#[test]
fn what_a_fact_with_no_start_follows_never_held() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "job=none", "home=none"]);
    let field = |name: &str| ada.json(&["alias", "show", &format!("field:{name}")])["datum"].clone();
    let (job, home) = (field("job"), field("home"));
    let story = json!({ "by": ada.me, "datums": [
        { "key": "story", "content": "story" },
        { "key": "ten", "content": "chapter 10" },
        { "key": "eleven", "content": "chapter 11" },
        { "key": "line", "content": "line" },
        { "connects": { "member": "#ten", "set": "#line" } },
        { "connects": { "member": "#eleven", "set": "#line" } },
        { "connects": { "subject": "#story", "timeline": "#line" } },
        { "key": "inn", "content": "inn",
          "connects": { "subject": ann, "field": home, "claimed in": "#story", "starts at": "#ten" } },
        { "content": "ship",
          "connects": { "subject": ann, "field": home, "claimed in": "#story", "follows": "#inn" } },
        // Of two that follow one, the one with no start still starts first.
        { "key": "cook", "content": "cook",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#ten" } },
        { "content": "mate",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "follows": "#cook" } },
        { "content": "pilot",
          "connects": { "subject": ann, "field": job, "claimed in": "#story", "starts at": "#eleven", "follows": "#cook" } },
    ] });
    let keys = ada.json(&["do", &captured(&story.to_string())])["keys"].clone();
    let scope = keys["story"].as_str().unwrap();

    for (field, value, point) in [
        ("home", "inn", "ten"),
        ("job", "cook", "ten"),
        ("job", "cook", "eleven"),
    ] {
        let at = keys[point].as_str().unwrap();
        let then = ada.done(&["fact", "show", &ann, field, "--scope", scope, "--at", at]);
        assert!(!then.contains(value), "R234: {then}");
    }
    for (field, value) in [("home", "inn"), ("job", "cook")] {
        let answer = ada.json(&["fact", "show", &ann, field, "--history", "--scope", scope]);
        let told = answer["facts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["value"] == value);
        let told = told.unwrap();
        assert_eq!(
            (&told["became"], &told["until"]),
            (&json!("never-held"), &Value::Null),
            "R1026: {answer}"
        );
    }
}

#[test]
fn a_fact_with_no_start_that_another_with_none_follows_changed() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    ada.done(&["fact", "add", &ann, "home=none"]);
    let home = ada.json(&["alias", "show", "field:home"])["datum"].clone();
    let said = |value: &str, follows: Option<&str>| {
        let mut connects = json!({ "subject": ann, "field": home });
        if let Some(follows) = follows {
            connects["follows"] = follows.into();
        }
        let capture = json!({ "by": ada.me, "datums": [{ "key": "said", "content": value, "connects": connects }] });
        let answer = ada.json(&["do", &captured(&capture.to_string())]);
        answer["keys"]["said"].as_str().unwrap().to_owned()
    };
    let inn = said("inn", None);
    let ship = said("ship", Some(&inn));
    said("tent", Some(&ship));

    let answer = ada.json(&["fact", "show", &ann, "home", "--history"]);
    let told = |value: &str| {
        let all = answer["facts"].as_array().unwrap().iter();
        let row = all.clone().find(|row| row["value"] == value).unwrap();
        (row["became"].clone(), row["until"].clone())
    };
    for value in ["inn", "ship"] {
        assert_eq!(told(value), (json!("changed"), Value::Null), "R1026: {answer}");
    }
    let one = ada.json(&["fact", "show", &inn]);
    assert_eq!(rows(&one), [row("inn", "changed")], "R1028: {one}");
}
