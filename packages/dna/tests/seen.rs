//! From the switch on, a view decides what is seen, and the whole store decides what holds (store#R1204). Each test asks both
//! stores as a program asks.

use dna::{api, sqlite::Sqlite, store::Store};
use proptest::prelude::*;
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path};

mod both;
use both::{Both, NOW};

fn text(id: &Value) -> &str {
    id.as_str().unwrap()
}

/// What two views say of Tom.
struct Said {
    both: Both,
    ada: String,
    bo: String,
    tom: String,
    job: String,
}

impl Said {
    /// `main` knows Tom and the field `job`, and `mission` has nothing.
    fn new() -> Said {
        let (both, _, _, ada) = Both::two();
        let mut said = Said {
            both,
            ada,
            bo: String::new(),
            tom: String::new(),
            job: String::new(),
        };
        let datums = json!([
            { "key": "bo", "content": "Bo" },
            { "key": "tom" },
            { "content": "Tom", "connects": { "subject": "#tom", "field": "dna:name" } },
            { "key": "job", "content": "job" },
        ]);
        let ada = said.ada.clone();
        let keys = said.capture(&ada, "main", datums)["keys"].clone();
        (said.bo, said.tom, said.job) = (
            text(&keys["bo"]).into(),
            text(&keys["tom"]).into(),
            text(&keys["job"]).into(),
        );
        said
    }

    fn capture(&mut self, by: &str, view: &str, datums: Value) -> Value {
        self.both
            .ask(json!({ "do": "capture", "by": by, "view": view, "datums": datums }))
    }

    fn one(&mut self, view: &str, datum: Value) -> String {
        let ada = self.ada.clone();
        text(&self.capture(&ada, view, json!([datum]))["ids"][0]).into()
    }

    fn fact(&mut self, by: &str, view: &str, says: &str) -> String {
        let datum = json!({ "content": says, "connects": { "subject": self.tom, "field": self.job } });
        text(&self.capture(by, view, json!([datum]))["ids"][0]).into()
    }

    /// The jobs of Tom that hold and are seen.
    fn jobs(&mut self, asked: Value) -> Vec<String> {
        let request = json!({ "do": "state", "thing": self.tom, "field": self.job, "asked": asked });
        contents(&self.both.ask(request)["state"][0]["facts"])
    }

    fn members(&mut self, set: &str, asked: Value) -> Value {
        self.both.ask(json!({ "do": "members", "set": set, "asked": asked }))["sets"].take()
    }
}

fn contents(all: &Value) -> Vec<String> {
    let all = all.as_array().into_iter().flatten();
    all.map(|one| text(&one["content"]).to_owned()).collect()
}

fn ids(all: &Value) -> Vec<&str> {
    all.as_array().unwrap().iter().map(|one| text(&one["id"])).collect()
}

#[test]
fn a_correction_counts_whoever_made_it() {
    let mut said = Said::new();
    let (ada, bo) = (said.ada.clone(), said.bo.clone());
    let nurse = said.fact(&ada, "main", "nurse");
    let into =
        json!({ "content": "doctor", "connects": { "subject": said.tom, "field": said.job, "replaces": nurse } });
    said.capture(&bo, "main", json!([into]));
    assert_eq!(said.jobs(json!({ "view": "main" })), ["doctor"], "capture#R119");
    let got = said.both.ask(json!({ "do": "get", "ids": [nurse], "view": "main" }));
    assert_eq!(
        got["datums"][0]["content"], "nurse",
        "capture#R119: what was said is kept"
    );
    assert_eq!(got["datums"][0]["corrected_by"].as_array().unwrap().len(), 1, "R119");
    // It counts from another view too, where its own words are not seen in the first.
    let baker = said.fact(&ada, "main", "baker");
    let into = json!({ "content": "pilot", "connects": { "subject": said.tom, "field": said.job, "replaces": baker } });
    let pilot = text(&said.capture(&bo, "mission", json!([into]))["ids"][0]).to_owned();
    let got = said.both.ask(json!({ "do": "get", "ids": [baker], "view": "main" }));
    assert_eq!(got["datums"][0]["corrected_by"], json!([pilot]), "ask#R1060, R119");
}

#[test]
fn a_set_says_that_the_view_leaves_members_out() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let list = said.one("main", json!({ "content": "a list" }));
    let empty = said.members(&list, json!({ "view": "main" }));
    assert_eq!(empty[0]["members_outside"], false, "ask#R1286: {empty}");
    let datums = json!([
        { "key": "task", "content": "a task" },
        { "connects": { "member": "#task", "set": list } },
    ]);
    let task = said.capture(&ada, "mission", datums)["keys"]["task"].clone();
    let main = said.members(&list, json!({ "view": "main" }));
    assert_eq!(main[0]["members"], json!([]), "ask#R1286");
    assert_eq!(main[0]["members_outside"], true, "ask#R1286: {main}");
    assert!(!main.to_string().contains(text(&task)), "R1286: not which they are");
    let mission = said.members(&list, json!({ "view": "mission" }));
    assert_eq!(ids(&mission[0]["members"]), [text(&task)], "R1286");
    assert_eq!(mission[0]["members_outside"], false, "R1286: {mission}");
    // Each scope says it for itself.
    let tale = said.one("main", json!({ "content": "a tale" }));
    let asked = json!({ "view": "main", "scopes": [null, tale] });
    let scopes = said.members(&list, asked);
    assert_eq!(
        [&scopes[0]["members_outside"], &scopes[1]["members_outside"]],
        [&json!(true), &json!(false)],
        "R1286: {scopes}"
    );
    // What was removed is not left out because of the view.
    said.both
        .ask(json!({ "do": "remove", "datum": task, "by": ada, "view": "mission" }));
    let main = said.members(&list, json!({ "view": "main" }));
    assert_eq!(main[0]["members_outside"], false, "R1286: {main}");
}

/// ask#R1286: also when the view includes the list, and only what else a membership is about hides it.
#[test]
fn a_membership_on_two_lists_is_told_of_where_one_list_is_not_seen() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let made = said.capture(
        &ada,
        "mission",
        json!([
            { "key": "one", "content": "one list" }, { "key": "other", "content": "another list" },
            { "key": "a", "content": "a task" }, { "key": "b", "content": "a task too" },
            { "connects": { "set": ["#one", "#other"], "member": ["#a", "#b"] } },
        ]),
    );
    let keys = &made["keys"];
    said.both
        .ask(json!({ "do": "new-view", "name": "bare", "by": ada, "include": [keys["one"], keys["a"]] }));
    for count in [false, true] {
        let mut of = |set: &Value, view: &str| {
            let asked = json!({ "do": "members", "set": set, "count": count, "asked": { "view": view } });
            said.both.ask(asked)["sets"][0].clone()
        };
        let bare = of(&keys["one"], "bare");
        assert_eq!(bare["members"], json!([]), "store#K66: {bare}");
        assert_eq!(bare["members_outside"], true, "R1286: {bare}");
        let mission = of(&keys["one"], "mission");
        assert_eq!(mission["members_outside"], false, "R1286: {mission}");
    }
}

#[test]
fn following_connections_stops_at_the_edge_of_the_view() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let paris = said.one("main", json!({ "content": "Paris" }));
    let lives = said.one("main", json!({ "content": "lives in" }));
    said.one(
        "main",
        json!({ "connects": { "subject": said.tom, "field": lives, "value": paris } }),
    );
    // Only the mission knows what Paris is near to.
    let datums = json!([
        { "key": "near", "content": "near" },
        { "key": "lyon", "content": "Lyon" },
        { "connects": { "subject": paris, "field": "#near", "value": "#lyon" } },
    ]);
    let keys = said.capture(&ada, "mission", datums)["keys"].clone();
    let (near, lyon) = (&keys["near"], &keys["lyon"]);
    let steps = |asked: Value| {
        let ways = json!([{ "field": lives }, { "field": near }]);
        json!({ "do": "steps", "from": said.tom, "ways": ways, "steps": 5, "asked": asked })
    };
    let requests = [
        steps(json!({ "view": "main" })),
        steps(json!({ "all": true })),
        steps(json!({ "view": "both" })),
        steps(json!({ "view": "main", "only": [ada] })),
    ];
    let told = said.both.ask(requests[0].clone()).to_string();
    assert!(
        told.contains(&paris) && !told.contains(text(lyon)),
        "the edge of `main`: {told}"
    );
    let told = said.both.ask(requests[1].clone()).to_string();
    assert!(told.contains(text(lyon)), "the whole store has no edge: {told}");
    let include = json!(["main", "mission"]);
    said.both
        .ask(json!({ "do": "new-view", "name": "both", "by": ada, "include": include }));
    let told = said.both.ask(requests[2].clone()).to_string();
    assert!(told.contains(text(lyon)), "a view that includes both sides: {told}");
    for steps in [1, 5] {
        let mut request = requests[3].clone();
        request["steps"] = steps.into();
        let (cause, message) = said.both.try_ask(&request).unwrap_err();
        assert_eq!(cause, "not-understood", "ask#R1292");
        assert!(message.contains("only"), "ask#R1292: {message}");
    }
}

#[test]
fn a_drop_is_refused_by_the_view_in_use_and_can_be_asked_about() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let new = json!({ "do": "new-view", "name": "lean", "by": ada, "include": ["main"], "may_drop": [said.job] });
    said.both.ask(new);
    let nurse = said.fact(&ada, "main", "nurse");
    let edit = |fact: &str, says: &str, view: &str| json!({ "do": "edit", "fact": fact, "content": says, "meaning": "recorded_wrongly", "by": ada, "view": view });
    said.both.ask(edit(&nurse, "doctor", "main"));
    // Another thing and another field of the same names, which only the mission has.
    let datums = json!([
        { "key": "tom" },
        { "key": "field", "content": "job" },
        { "content": "Tom", "connects": { "subject": "#tom", "field": "dna:name" } },
        { "key": "was", "content": "cook", "connects": { "subject": "#tom", "field": "#field" } },
    ]);
    let other = said.capture(&ada, "mission", datums)["keys"].clone();
    said.both.ask(edit(text(&other["was"]), "chef", "mission"));

    let drop = |view: &str, only_tell: bool| json!({ "do": "drop", "by": ada, "view": view, "only_tell": only_tell });
    for view in ["main", "mission"] {
        for only_tell in [false, true] {
            assert_eq!(
                said.both.refused(drop(view, only_tell)),
                "nothing-may-drop",
                "forget#R1276"
            );
        }
    }
    let before = said.both.last();
    let would = said.both.ask(drop("lean", true));
    assert_eq!(would["dropped"], json!([nurse]), "forget#R1284");
    assert_eq!(
        (&would["record"], &would["only_told"]),
        (&Value::Null, &json!(true)),
        "R1284"
    );
    assert_eq!(said.both.last(), before, "R1284: nothing is recorded");
    let got = said.both.ask(json!({ "do": "get", "ids": [nurse] }));
    assert_eq!(got["datums"][0]["content"], "nurse", "R1284: nothing changes");
    let done = said.both.ask(drop("lean", false));
    assert_eq!(
        done["dropped"], would["dropped"],
        "R1284: the answer that the drop gets"
    );
    // It reached nothing of the other Tom, and no value that holds.
    let got = said.both.ask(json!({ "do": "get", "ids": [other["was"]] }));
    assert_eq!(got["datums"][0]["content"], "cook");
    assert_eq!(said.jobs(json!({ "all": true })), ["doctor"]);
}

#[test]
fn an_erasure_takes_what_is_named_and_nothing_of_the_same_name_elsewhere() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let datums = json!([
        { "key": "tom" },
        { "key": "name", "content": "Tom", "connects": { "subject": "#tom", "field": "dna:name" } },
        { "key": "job", "content": "cook", "connects": { "subject": "#tom", "field": said.job } },
    ]);
    let other = said.capture(&ada, "mission", datums)["keys"].clone();
    said.fact(&ada, "main", "nurse");
    said.both
        .ask(json!({ "do": "erase", "datums": [said.tom], "what": "whole", "by": ada, "view": "main" }));
    let told = said
        .both
        .ask(json!({ "do": "state", "thing": said.tom, "asked": { "all": true } }));
    assert!(!told.to_string().contains("nurse"), "{told}");
    let kept = said
        .both
        .ask(json!({ "do": "get", "ids": [other["name"], other["job"]] }));
    assert_eq!(contents(&kept["datums"]), ["Tom", "cook"], "{kept}");
    // The record tells who asked, and nothing of the content.
    let last = said.both.last();
    assert_eq!(
        (&last["by"], &last["view"]),
        (&json!(ada), &json!("dna_log:erasures")),
        "forget#R406"
    );
    let held = said
        .both
        .ask(json!({ "do": "changes", "after": "beginning", "view": "dna_log:erasures" }));
    assert!(!held.to_string().contains("nurse"), "R406: {held}");
    let several = json!({ "do": "erase", "datums": [other["job"], "dna:name"], "by": ada, "view": "main" });
    assert_ne!(said.both.refused(several), "", "forget#R411: refused whole");
    let kept = said.both.ask(json!({ "do": "get", "ids": [other["job"]] }));
    assert_eq!(kept["datums"][0]["content"], "cook", "R411");
}

#[test]
fn a_fact_about_a_view_is_seen_in_it_wherever_it_was_recorded() {
    let mut said = Said::new();
    let main = text(&said.both.ask(json!({ "do": "view", "view": "main" }))["view"]).to_owned();
    let mut date = json!({ "content": "chapter 3", "connects": { "subject": main, "field": said.job } });
    said.one("mission", date.clone());
    let own = said.one("mission", json!({ "content": "own field" }));
    date["connects"]["field"] = own.as_str().into();
    said.one("mission", date);
    let told = said
        .both
        .ask(json!({ "do": "state", "thing": main, "asked": { "view": "main" } }));
    let fields: Vec<&str> = told["state"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| text(&one["field"]))
        .collect();
    assert!(fields.contains(&said.job.as_str()), "ask#R1207: {told}");
    assert!(
        !fields.contains(&own.as_str()),
        "R1207: its field is not in the view: {told}"
    );
}

#[test]
fn a_question_for_what_holds_takes_the_view_in_use_and_no_date() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let nurse = said.fact(&ada, "main", "nurse");
    let point = said.both.last()["id"].clone();
    let doctor = said.fact(&ada, "main", "doctor");
    let holding = |asked: Value| json!({ "do": "holding", "datums": [nurse], "asked": asked });
    let now = said.both.ask(holding(json!({ "view": "main" })));
    let then = said.both.ask(holding(json!({ "view": "main", "recorded_by": point })));
    assert!(
        now.to_string().contains(&doctor) && !then.to_string().contains(&doctor),
        "ask#R1090: {now} {then}"
    );
    let at = holding(json!({ "view": "main", "at": "2020-01-01" }));
    said.both.refused(at);
    let mark = nurse.split('/').next().unwrap();
    let nowhere = json!({ "do": "holding", "datums": [format!("{mark}/99999")], "asked": { "view": "main" } });
    said.both.refused(nowhere);
}

#[test]
fn a_view_includes_who_is_on_a_list_at_that_point_of_a_story() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let datums = json!([
        { "key": "tale", "content": "a tale" },
        { "key": "line" },
        { "connects": { "subject": "#tale", "timeline": "#line" } },
        { "key": "one", "content": "chapter 1" },
        { "key": "five", "content": "chapter 5" },
        { "key": "six", "content": "chapter 6" },
        { "content": 1, "connects": { "member": "#one", "set": "#line" } },
        { "content": 5, "connects": { "member": "#five", "set": "#line" } },
        { "content": 6, "connects": { "member": "#six", "set": "#line" } },
        { "key": "list", "content": "a list" },
        { "connects": { "member": said.tom, "set": "#list", "claimed_in": "#tale", "starts_at": "#five" } },
    ]);
    let keys = said.capture(&ada, "mission", datums)["keys"].clone();
    let include = json!([keys["list"]]);
    said.both
        .ask(json!({ "do": "new-view", "name": "reader", "by": ada, "include": include }));
    said.fact(&ada, "main", "nurse");
    let mut is_in = |asked: Value| {
        let request = json!({ "do": "members", "set": keys["list"], "asked": asked });
        !said.both.ask(request)["sets"][0]["members"]
            .as_array()
            .unwrap()
            .is_empty()
    };
    let at = |chapter: &str| json!({ "view": "reader", "scopes": [keys["tale"]], "at": keys[chapter] });
    assert_eq!(
        [
            is_in(at("one")),
            is_in(at("five")),
            is_in(at("six")),
            is_in(json!({ "view": "reader" }))
        ],
        [false, true, true, false],
        "ask#R1206"
    );
}

/// `fixtures/excluded-form-6.dna` was written by a DNA before the switch. Bot wrote 500 notes in it, and that Tom is a pirate.
/// Then `main` excluded Bot.
#[test]
fn what_an_excluded_person_said_of_a_thing_in_the_view_is_seen_once_the_store_is_raised() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/excluded-form-6.dna");
    fs::copy(fixture, &path).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    let mut ask = |request: Value| -> Value {
        let request: api::Request = serde_json::from_value(request).unwrap();
        let told = api::run(&mut store, &request, NOW).unwrap_or_else(|why| panic!("{why:?}"));
        serde_json::from_str(&told.to_string()).unwrap()
    };
    let main = json!({ "view": "main" });
    let named = |name: &str| json!({ "do": "named", "name": name, "or_content": true, "asked": { "all": true } });
    let tom = ask(named("Tom"))["datums"][0].clone();
    assert!(tom.is_string());
    let state = ask(json!({ "do": "state", "thing": tom, "asked": main }));
    assert!(state.to_string().contains("pirate"), "store#R1289: {state}");
    let mut count = |asked: Value| {
        let words = json!({ "do": "words", "words": "note", "part": { "most": 1000 }, "asked": asked });
        ask(words)["answers"][0]["datums"].as_array().unwrap().len()
    };
    assert_eq!(
        (count(main.clone()), count(json!({ "all": true }))),
        (0, 500),
        "store#R1289"
    );
    let newest = ask(json!({ "do": "newest", "asked": main }));
    assert!(!newest.to_string().contains("note 4"), "store#R1289: {newest}");

    // By a point of before, what anybody recorded by then counts (store#R1288). Bot recorded it when `main` had Bot.
    let last = ask(json!({ "do": "recent", "most": 1 }))["changes"][0]["recording"]["id"].clone();
    let then = json!({ "view": "main", "recorded_by": last });
    let state = ask(json!({ "do": "state", "thing": tom, "asked": then }));
    assert!(state.to_string().contains("pirate"), "store#R1288: {state}");

    // Somebody removes it, and it is gone.
    let fact = state["state"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|one| one["facts"].as_array().unwrap());
    let fact = fact.into_iter().find(|one| one["content"] == "pirate").unwrap()["id"].clone();
    let ada = ask(named("Ada"))["datums"][0].clone();
    ask(json!({ "do": "remove", "datum": fact, "by": ada, "view": "main" }));
    let state = ask(json!({ "do": "state", "thing": tom, "asked": { "view": "main" } }));
    assert!(!state.to_string().contains("pirate"), "R1289: {state}");
    assert_eq!(store.check().unwrap().problems, vec![]);
}

/// `fixtures/stranger-form-6.dna` was written by a DNA before the switch. Bot, whom Ada's views never included, included
/// an intruder in `main` and removed `mission`. Neither had an effect then.
#[test]
fn what_a_stranger_did_to_a_view_has_no_effect_once_the_store_is_raised() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stranger-form-6.dna");
    fs::copy(fixture, &path).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    let mut ask = |request: Value| -> Value {
        let request: api::Request = serde_json::from_value(request).unwrap();
        let told = api::run(&mut store, &request, NOW).unwrap_or_else(|why| panic!("{why:?}"));
        serde_json::from_str(&told.to_string()).unwrap()
    };
    let views = ask(json!({ "do": "views" }))["views"].clone();
    let names: Vec<&str> = views
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["main", "bots", "mission"],
        "store#R1273: a stranger removed none"
    );
    let mut intruders = |asked: Value| {
        let named = ask(json!({ "do": "named", "name": "intruder", "asked": asked }));
        named["datums"].as_array().unwrap().len()
    };
    assert_eq!(intruders(json!({ "all": true })), 1);
    assert_eq!(
        intruders(json!({ "view": "main" })),
        0,
        "store#R1273: a stranger included nothing"
    );

    // From now on it has an effect whoever does it.
    let bot = views[1]["includes"][0].clone();
    let intruder = ask(json!({ "do": "named", "name": "intruder", "asked": { "all": true } }))["datums"][0].clone();
    let datums = json!([{ "connects": { "view": views[0]["id"], "includes": intruder } }]);
    ask(json!({ "do": "capture", "by": bot, "view": "main", "datums": datums }));
    let named = ask(json!({ "do": "named", "name": "intruder", "asked": { "view": "main" } }));
    assert_eq!(named["datums"], json!([intruder]), "store#R1204");
    assert_eq!(store.check().unwrap().problems, vec![]);
}

/// F19 of the review of the switch: `only` is a filter, so it takes away and brings nothing in.
#[test]
fn whom_a_question_wants_to_hear_brings_nothing_into_the_view() {
    let mut said = Said::new();
    let (ada, bo) = (said.ada.clone(), said.bo.clone());
    let list = said.one("mission", json!({ "content": "todo" }));
    let on_it = json!([{ "connects": { "member": bo, "set": list } }]);
    said.capture(&bo, "main", on_it);
    let plain = said.members(&list, json!({ "view": "mission" }));
    let only = said.members(&list, json!({ "view": "mission", "only": [bo] }));
    assert_eq!(plain[0]["members"], json!([]), "{plain}");
    assert_eq!(only[0]["members"], json!([]), "ask#R239: {only}");

    // Bo's thing was in the mission once.
    let thing = text(&said.capture(&bo, "main", json!([{ "content": "zebra" }]))["ids"][0]).to_owned();
    let datum = json!([{ "content": "x", "connects": { "subject": thing, "field": said.job } }]);
    let fact = text(&said.capture(&bo, "mission", datum)["ids"][0]).to_owned();
    let asked = json!({ "view": "mission", "only": [bo] });
    let questions = [
        json!({ "do": "words", "words": "zebra", "asked": asked }),
        json!({ "do": "newest", "asked": asked }),
        json!({ "do": "state", "thing": said.tom, "asked": asked }),
    ];
    let has = |said: &mut Said| {
        questions
            .clone()
            .map(|one| said.both.ask(one).to_string().contains("zebra"))
    };
    assert_eq!(has(&mut said), [true, true, false]);
    let remove = |datum: &str, view: &str| json!({ "do": "remove", "datum": datum, "by": ada, "view": view });
    said.both.ask(remove(&fact, "mission"));
    assert_eq!(has(&mut said), [false; 3]);
    said.both.ask(remove(&bo, "main"));
    assert_eq!(
        has(&mut said),
        [false; 3],
        "ask#R239: a removed person asks for no history"
    );
    let held = json!({ "view": "mission", "only": ["~/9999"] });
    assert_eq!(
        said.both.refused(json!({ "do": "newest", "asked": held })),
        "not-held",
        "whom the store never held"
    );
}

/// store#R12: the place that a question goes on after is not named by it. The view need not have it, and what it was merged
/// with stays out too.
#[test]
fn the_place_that_a_question_goes_on_after_brings_nothing_into_the_view() {
    let mut said = Said::new();
    let note = |says: &str, to: &str| json!({ "content": says, "connects": { "answers": to } });
    let tom = said.tom.clone();
    let first = said.one("mission", note("ours", &tom));
    let theirs = said.one("main", note("theirs", &tom));
    let last = said.one("mission", note("ours too", &tom));
    let late = said.one("main", note("late", &tom));
    said.one("main", json!({ "connects": { "duplicate": late, "of": theirs } }));
    let mut after = |after: &str| -> Vec<String> {
        let request =
            json!({ "do": "connecting", "connects": [{ "to": tom }], "after": after, "asked": { "view": "mission" } });
        let answer = said.both.ask(request);
        ids(&answer["answers"][0]["datums"])
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(after(&first), std::slice::from_ref(&last));
    assert_eq!(after(&theirs), [last]);
}

/// J130: a field of a membership, such as the status of a task on one list, or of another fact is dropped as one of a thing.
#[test]
fn a_drop_takes_what_is_about_a_membership_or_a_fact_that_the_view_sees() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let list = said.one("main", json!({ "content": "todo" }));
    let place = said.one("main", json!({ "connects": { "member": said.tom, "set": list } }));
    let fact = said.fact(&ada, "main", "nurse");
    let status = said.one("main", json!({ "content": "status" }));
    // Both views have the fields, and nothing that is said in them.
    let fields = json!([status, said.job]);
    for name in ["lean", "scratch"] {
        said.both
            .ask(json!({ "do": "new-view", "name": name, "by": ada, "include": fields, "may_drop": [status] }));
    }
    let replaced = |said: &mut Said, about: &str| {
        let was = said.one(
            "main",
            json!({ "content": "open", "connects": { "subject": about, "field": status } }),
        );
        said.both.ask(json!({ "do": "edit", "fact": was, "content": "done", "meaning": "recorded_wrongly", "by": ada, "view": "main" }));
        was
    };
    let of_both = [replaced(&mut said, &place), replaced(&mut said, &fact)];
    let drop = |said: &mut Said, view: &str| {
        said.both.ask(json!({ "do": "drop", "by": ada, "view": view }))["dropped"].clone()
    };
    let include = |said: &mut Said, view: &str, what: &Value| {
        let id = said.both.ask(json!({ "do": "view", "view": view }))["view"].clone();
        said.capture(&ada, view, json!([{ "connects": { "view": id, "includes": what } }]))["ids"][0].clone()
    };
    assert_eq!(drop(&mut said, "lean"), json!([]), "forget#R416: Tom is not there");

    // J129: Tom was in `scratch`, and is not there now. Its history still has what was said of him.
    said.fact(&ada, "scratch", "jester");
    let last = said.both.last()["id"].clone();
    let jester = said.both.ask(json!({ "do": "get", "ids": [last] }))["datums"][0]["connects"]["recorded"][0].clone();
    said.both
        .ask(json!({ "do": "remove", "datum": jester, "by": ada, "view": "scratch" }));
    assert_eq!(
        drop(&mut said, "scratch"),
        json!([]),
        "forget#R416: Tom is not there now"
    );

    let tom = json!(said.tom);
    include(&mut said, "lean", &tom);
    include(&mut said, "lean", &json!(list));
    assert_eq!(drop(&mut said, "lean"), json!(of_both), "forget#R416");
}

/// J131: `work` sees the field by the job of Ann, and only its history still has Tom there. So the job of Tom is not seen in it.
#[test]
fn a_drop_leaves_a_fact_of_which_the_view_sees_only_the_field() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let king = said.fact(&ada, "main", "king");
    said.both.ask(json!({ "do": "edit", "fact": king, "content": "queen", "meaning": "recorded_wrongly", "by": ada, "view": "main" }));
    said.both
        .ask(json!({ "do": "new-view", "name": "work", "by": ada, "may_drop": [said.job] }));
    let ann = said.one("work", json!({ "content": "Ann" }));
    let judge = json!({ "content": "judge", "connects": { "subject": ann, "field": said.job } });
    let judge = said.one("work", judge);
    let jester = said.fact(&ada, "work", "jester");
    said.both
        .ask(json!({ "do": "remove", "datum": jester, "by": ada, "view": "work" }));
    let drop = json!({ "do": "drop", "by": ada, "view": "work" });
    assert_eq!(said.both.ask(drop.clone())["dropped"], json!([]), "forget#R416");

    // The job of Ann is seen there, by its thing and its field.
    said.both.ask(json!({ "do": "edit", "fact": judge, "content": "pilot", "meaning": "recorded_wrongly", "by": ada, "view": "work" }));
    assert_eq!(said.both.ask(drop)["dropped"], json!([judge]), "forget#R416");
    let got = said.both.ask(json!({ "do": "get", "ids": [king] }));
    assert_eq!(got["datums"][0]["content"], "king", "forget#R416");
}

/// F21 of the review of the switch.
#[test]
fn a_drop_takes_only_what_is_seen_in_the_view_in_use() {
    let mut said = Said::new();
    let ada = said.ada.clone();
    let replaced = |said: &mut Said, view: &str, was: &str, now: &str| {
        let fact = said.fact(&ada, view, was);
        let edit = json!({ "do": "edit", "fact": fact, "content": now, "meaning": "recorded_wrongly", "by": ada, "view": view });
        said.both.ask(edit);
        fact
    };
    let king = replaced(&mut said, "main", "king", "queen");
    let new = json!({ "do": "new-view", "name": "scratch", "by": ada, "may_drop": [said.job] });
    said.both.ask(new);
    let drop = json!({ "do": "drop", "by": ada, "view": "scratch" });
    assert_eq!(said.both.ask(drop.clone())["dropped"], json!([]), "forget#R416");
    let got = said.both.ask(json!({ "do": "get", "ids": [king] }));
    assert_eq!(got["datums"][0]["content"], "king", "forget#R416");

    // Something was once said of Tom there, and taken back. That gives the view no part in him.
    let said_there = said.fact(&ada, "scratch", "jester");
    said.both
        .ask(json!({ "do": "remove", "datum": said_there, "by": ada, "view": "scratch" }));
    assert_eq!(said.both.ask(drop.clone())["dropped"], json!([]), "forget#R416");

    // It goes once both views see it: the thing and the field. The field was there only by what was taken back (F31).
    let scratch = said.both.ask(json!({ "do": "view", "view": "scratch" }))["view"].clone();
    let include = |what: &str| json!([{ "connects": { "view": scratch, "includes": what } }]);
    let (tom, job) = (include(&said.tom), include(&said.job));
    said.capture(&ada, "scratch", tom);
    assert_eq!(
        said.both.ask(drop.clone())["dropped"],
        json!([]),
        "forget#R416: the field is not there"
    );
    said.capture(&ada, "scratch", job);
    assert_eq!(said.both.ask(drop)["dropped"], json!([king]), "forget#R416");
}

#[test]
fn a_drop_leaves_what_its_author_stands_by_again() {
    let mut said = Said::new();
    let (ada, bo) = (said.ada.clone(), said.bo.clone());
    let new = json!({ "do": "new-view", "name": "lean", "by": ada, "include": ["main"], "may_drop": [said.job] });
    said.both.ask(new);
    let cook = said.fact(&bo, "main", "cook");
    let over = |fact: &str, says: &str, tom: &str, job: &str| json!([{ "content": says, "connects": { "subject": tom, "field": job, "replaces": fact } }]);
    let (tom, job) = (said.tom.clone(), said.job.clone());
    let baker = text(&said.capture(&bo, "main", over(&cook, "baker", &tom, &job))["ids"][0]).to_owned();
    said.capture(&bo, "main", json!([{ "connects": { "withdraws": baker } }]));
    said.capture(&ada, "main", over(&cook, "judge", &tom, &job));
    assert_eq!(said.jobs(json!({ "view": "main" })), ["judge"]);
    let drop = json!({ "do": "drop", "by": ada, "view": "lean" });
    let dropped = said.both.ask(drop.clone())["dropped"].clone();
    assert_eq!(dropped, json!([]), "forget#R418: Bo took the correction back");
    said.capture(&bo, "main", over(&cook, "pilot", &tom, &job));
    let dropped = said.both.ask(drop)["dropped"].clone();
    assert_eq!(dropped, json!([cook]), "forget#R418: now Bo corrected it too");
}

/// Two views. Sam records in `quotes`, and Me in `talk`, which sees nothing of the other but what Me connects there.
struct Quoted {
    both: Both,
    me: String,
    sam: String,
    talk: String,
    /// What `talk` has: Homer, Tom and a field.
    things: Vec<String>,
    /// All that was recorded in `quotes`, and what of it can be the text of an alias.
    secrets: Vec<String>,
    texts: Vec<String>,
    connections: Vec<String>,
}

impl Quoted {
    fn new() -> Quoted {
        let mut both = Both::new();
        let mut new_view = |name: &str, by: &str| {
            let made = both.ask(json!({ "do": "new-view", "name": name, "by": by, "include": [by] }));
            (text(&made["view"]).to_owned(), text(&both.last()["by"]).to_owned())
        };
        let (_, sam) = new_view("quotes", "Sam Secret");
        let (talk, me) = new_view("talk", "Me");
        let mut quoted = Quoted {
            both,
            me,
            sam,
            talk,
            things: vec![],
            secrets: vec![],
            texts: vec![],
            connections: vec![],
        };
        quoted.things = quoted.here(json!([{ "content": "Homer" }, { "content": "Tom" }, { "content": "trade" }]));
        quoted
    }

    fn capture(&mut self, by: &str, view: &str, datums: Value, why: Option<&str>) -> Vec<String> {
        self.both.now += 1_000_000;
        let asked = json!({ "do": "capture", "by": by, "view": view, "datums": datums, "why": why });
        let told = self.both.ask(asked);
        told["ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| text(id).to_owned())
            .collect()
    }

    fn here(&mut self, datums: Value) -> Vec<String> {
        let me = self.me.clone();
        self.capture(&me, "talk", datums, None)
    }

    fn there(&mut self, datums: Value, why: Option<&str>) -> Vec<String> {
        let sam = self.sam.clone();
        let made = self.capture(&sam, "quotes", datums, why);
        self.secrets.extend(made.clone());
        made
    }

    /// A story in `talk` with a timeline of its own, and the first chapter on it.
    fn story(&mut self) -> [String; 2] {
        let made = self.here(json!([
            { "key": "story", "content": "a story" },
            { "key": "one", "content": "chapter 1" },
            { "key": "two", "content": "chapter 2" },
            { "key": "line" },
            { "connects": { "subject": "#story", "timeline": "#line" } },
            { "content": 1, "connects": { "member": "#one", "set": "#line" } },
            { "content": 2, "connects": { "member": "#two", "set": "#line" } },
        ]));
        [made[0].clone(), made[1].clone()]
    }

    fn step(&mut self, (what, one, other): (usize, usize, usize)) {
        let at = self.secrets.len();
        let texts = self.texts.clone();
        let known = (!texts.is_empty()).then(|| &texts[one % texts.len()]);
        match (what % 9, known) {
            // A fact of a secret thing in a secret field, for a secret reason, and worked out from the reason.
            (0, _) => {
                let made = self.there(
                    json!([
                        { "content": format!("person{at} secret") },
                        { "content": format!("field{at} secret") },
                        { "content": format!("source{at} secret") },
                    ]),
                    None,
                );
                let mut fact = json!({ "subject": made[0], "field": made[1], "because": made[2] });
                if other.is_multiple_of(3) {
                    fact["claimed_in"] = self.there(json!([{ "content": format!("story{at} secret") }]), None)[0]
                        .as_str()
                        .into();
                }
                if other.is_multiple_of(2) {
                    fact["derived_from"] = made[2].as_str().into();
                }
                let fact = json!([{ "content": format!("zeta fact{at}"), "connects": fact }]);
                let said = self.there(fact, Some(&made[2]));
                self.texts.extend(said);
                // Then the kept answer is stale.
                if other.is_multiple_of(4) {
                    self.there(
                        json!([{ "content": format!("newer{at} secret"), "connects": { "replaces": made[2] } }]),
                        None,
                    );
                }
            }
            (1, _) => {
                let said = self.there(json!([{ "content": format!("zeta thing{at}") }]), None);
                self.texts.extend(said);
            }
            (2, Some(known)) => {
                let name = json!({ "subject": known, "field": "dna:name" });
                self.there(
                    json!([{ "content": format!("name{at} secret"), "connects": name }]),
                    None,
                );
            }
            (3, Some(known)) => {
                let got = self.both.ask(json!({ "do": "get", "ids": [known] }));
                let mut connects = json!({ "replaces": known });
                for role in ["subject", "field"] {
                    if let Some(its) = got["datums"][0]["connects"].get(role) {
                        connects[role] = its.clone();
                    }
                }
                let said = match other % 3 {
                    0 => json!({ "connects": { "removes": known } }),
                    _ => json!({ "content": format!("zeta mended{at}"), "connects": connects }),
                };
                let made = self.there(json!([said]), None);
                if other % 3 != 0 {
                    self.texts.extend(made);
                }
            }
            (4..=6, Some(known)) => {
                let alias = json!({ "alias": known, "of": self.things[other % 2] });
                let made = self.here(json!([{ "connects": alias }]));
                self.connections.extend(made);
            }
            (4..=6, None) => {
                let fact = json!({ "subject": self.things[other % 2], "field": self.things[2] });
                self.here(json!([{ "content": "poet", "connects": fact }]));
            }
            // A label and its connection have one recording. The connection is seen here, because Homer is.
            (8, _) => {
                let sam = self.sam.clone();
                let label = json!([
                    { "key": "label", "content": format!("zeta label{at}") },
                    { "connects": { "alias": "#label", "of": self.things[other % 2] } },
                ]);
                let made = self.capture(&sam, "quotes", label, None);
                self.secrets.push(made[0].clone());
                self.texts.push(made[0].clone());
                self.connections.push(made[1].clone());
            }
            (7, _) if !self.connections.is_empty() => {
                let gone = self.connections[one % self.connections.len()].clone();
                self.here(json!([{ "connects": { "withdraws": gone } }]));
            }
            _ => {}
        }
    }

    fn asked(&mut self, request: &Value) -> Value {
        let mut request = request.clone();
        request["asked"]["view"] = "talk".into();
        self.both.ask(request)
    }

    fn got(&mut self, id: &str) -> Value {
        self.both.ask(json!({ "do": "get", "ids": [id] }))["datums"][0].take()
    }

    /// What no answer in `talk` may tell of `quotes`: all but the text and the identity of an alias that is listed there, or
    /// was, when the question is for the history.
    fn hidden(&mut self, history_too: bool) -> Vec<String> {
        let listed = self.asked(&json!({ "do": "aliases" }));
        let aliases = listed["aliases"].as_array().unwrap();
        let connections: Vec<String> = match history_too {
            true => self.connections.clone(),
            false => aliases.iter().map(|one| text(&one["connection"]).to_owned()).collect(),
        };
        let mut told = BTreeSet::new();
        for one in &connections {
            told.insert(text(&self.got(one)["connects"]["alias"][0]).to_owned());
        }
        let mut hidden = vec![self.sam.clone(), "quotes".into()];
        for id in self.secrets.clone() {
            let got = self.got(&id);
            hidden.extend(["id", "at"].map(|part| text(&got["recording"][part]).to_owned()));
            if !told.contains(&id) {
                hidden.extend(got["content"].as_str().map(str::to_owned));
                hidden.push(id);
            }
        }
        hidden
    }

    fn questions(&self) -> Vec<Value> {
        let mut all = vec![
            json!({ "do": "aliases" }),
            json!({ "do": "newest" }),
            json!({ "do": "aliases", "of": self.things[0] }),
        ];
        for words in ["zeta", "secret", "zeta fact", "thing"] {
            for more in [
                json!({}),
                json!({ "corrected_too": true }),
                json!({ "asked": { "only": [self.me] } }),
            ] {
                let mut asked = json!({ "do": "words", "words": words });
                asked.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
                all.push(asked);
            }
            for more in [json!({}), json!({ "history_too": true }), json!({ "stale": true })] {
                let mut asked = json!({ "do": "search", "words": words });
                asked.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
                all.push(asked);
            }
        }
        all.push(json!({ "do": "search", "stale": true }));
        all.push(json!({ "do": "search", "stale": true, "history_too": true }));
        for thing in &self.things[..2] {
            all.push(json!({ "do": "search", "derived_from": [thing] }));
            all.push(json!({ "do": "state", "thing": thing }));
            let trade = json!([{ "field": self.things[2], "content": "poet" }]);
            all.push(json!({ "do": "search", "words": "zeta", "facts": trade }));
        }
        all
    }
}

/// What a text belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    None,
    Asked,
    Another,
}

/// One case of the table below.
#[derive(Clone, Copy, Debug)]
struct Case {
    is_fact: bool,
    is_seen: bool,
    /// What became of the text: nothing, it was corrected, or it was removed.
    became: Option<&'static str>,
    /// Whether that was recorded where the text was.
    became_there: bool,
    by_named: bool,
    /// Whether one whom the question names connected it as an alias. `None` when nobody did.
    connected_by_named: Option<bool>,
    /// The text belongs to no story, to the one that is asked about, or to another one.
    of: Of,
    /// The question names one person, takes in what no longer holds, or asks for a story.
    names_one: bool,
    old_too: bool,
    asks_story: bool,
    /// The question is of a time of that story, a chapter.
    at_chapter: bool,
}

impl Case {
    fn all() -> Vec<Case> {
        let mut all = vec![];
        for at in 0..128 {
            let bit = |place: usize| at >> place & 1 == 1;
            if bit(6) && !bit(5) {
                continue;
            }
            for (became, became_there) in [
                (None, true),
                (Some("replaces"), true),
                (Some("replaces"), false),
                (Some("removes"), true),
                (Some("removes"), false),
            ] {
                for (connected_by_named, of) in [None, Some(true), Some(false)]
                    .into_iter()
                    .flat_map(|by| [Of::None, Of::Asked, Of::Another].map(|of| (by, of)))
                {
                    all.push(Case {
                        is_fact: bit(0),
                        is_seen: bit(1),
                        became,
                        became_there,
                        by_named: bit(2),
                        connected_by_named,
                        of,
                        names_one: bit(3),
                        old_too: bit(4),
                        asks_story: bit(5),
                        at_chapter: bit(6),
                    });
                }
            }
        }
        all
    }

    /// What does not depend on the question. One store is made for each of these.
    fn world(&self) -> String {
        let one = (self.is_fact, self.is_seen, self.became, self.became_there);
        format!("{one:?} {:?}", (self.by_named, self.connected_by_named, self.of))
    }

    /// The rule of R1390, as it is written.
    fn stands(&self) -> bool {
        // What was corrected or removed in `talk` is in it for a question about the past (store#R1202).
        let is_seen = self.is_seen || self.old_too && self.became.is_some() && !self.became_there;
        is_seen && (self.became.is_none() || self.old_too) && (!self.names_one || self.by_named)
    }

    /// Whether it is a match for what it says itself. That goes by the scope as well.
    fn is_match(&self) -> bool {
        let of = if self.asks_story { Of::Asked } else { Of::None };
        self.stands() && self.of == of
    }

    fn is_told_as_alias(&self) -> bool {
        self.connected_by_named
            .is_some_and(|by_named| !self.names_one || by_named)
    }
}

/// A store in which `talk` has a text as a case has it, with the text, what became of it, the connection, and the story.
fn world_of(case: Case) -> (Quoted, String, Option<String>, Option<String>, [String; 2]) {
    let mut quoted = Quoted::new();
    let (me, sam) = (quoted.me.clone(), quoted.sam.clone());
    let (own, other) = if case.is_seen {
        ("talk", "quotes")
    } else {
        ("quotes", "talk")
    };
    let [story, chapter] = quoted.story();
    let about = quoted.capture(&sam, own, json!([{ "content": "Ann" }]), None).remove(0);
    let mut connects = json!({});
    if case.is_fact {
        connects = json!({ "subject": about, "field": quoted.things[2] });
    }
    let another = quoted.here(json!([{ "content": "another story" }])).remove(0);
    match case.of {
        Of::None => {}
        Of::Asked => connects["claimed_in"] = story.as_str().into(),
        Of::Another => connects["claimed_in"] = another.as_str().into(),
    }
    let by = if case.by_named { &me } else { &sam };
    let text = json!([{ "content": "zeta", "connects": connects }]);
    let text = quoted.capture(by, own, text, None).remove(0);
    let name = json!([{ "content": "a hidden name", "connects": { "subject": text, "field": "dna:name" } }]);
    quoted.capture(&sam, "quotes", name, None);
    let became = case.became.map(|role| {
        let mut one = json!({ "connects": { role: text } });
        if role == "replaces" {
            one["content"] = "omega".into();
            for (role, to) in connects.as_object().unwrap() {
                one["connects"][role] = to.clone();
            }
        }
        let view = if case.became_there { own } else { other };
        quoted.capture(&sam, view, json!([one]), None).remove(0)
    });
    let connection = case.connected_by_named.map(|by_named| {
        let by = if by_named { &me } else { &sam };
        let alias = json!([{ "connects": { "alias": text, "of": quoted.things[0] } }]);
        quoted.capture(by, "talk", alias, None).remove(0)
    });
    (quoted, text, became, connection, [story, chapter])
}

/// ask#R1390, over every case that the rule speaks of: `words` and `search` tell a text as itself where it stands, else only
/// as an alias where it is one, and else not at all.
#[test]
fn a_text_is_told_as_itself_where_it_stands_and_else_only_as_an_alias() {
    let mut worlds = std::collections::HashMap::new();
    let mut seen = [0; 3];
    for case in Case::all() {
        let world = worlds.entry(case.world()).or_insert_with(|| world_of(case));
        let (quoted, id, became, connection, [story, chapter]) = world;
        let homer = quoted.things[0].clone();
        let mut asked = json!({ "scopes": [if case.asks_story { json!(story) } else { Value::Null }] });
        if case.names_one {
            asked["only"] = json!([quoted.me]);
        }
        if case.at_chapter {
            asked["at"] = chapter.as_str().into();
        }
        let (stands, is_match, is_alias) = (case.stands(), case.is_match(), case.is_told_as_alias());
        let is_told = is_match || is_alias;
        seen[if !is_told { 0 } else { 1 + usize::from(stands) }] += 1;

        let words = json!({ "do": "words", "words": "zeta", "corrected_too": case.old_too, "asked": asked });
        let told = quoted.asked(&words);
        let datums = told["answers"][0]["datums"].as_array().unwrap();
        assert_eq!(datums.len(), usize::from(is_told), "{case:?} {told}");
        let leads: Vec<&Value> = datums
            .iter()
            .filter_map(|one| one["leads_to"].as_array())
            .flatten()
            .filter(|lead| lead["datum"] == homer)
            .collect();
        assert_eq!(leads.len(), usize::from(is_alias), "{case:?} {told}");
        assert!(leads.iter().all(|lead| lead["listed"] == true), "{case:?} {told}");
        if stands && is_told {
            let one = &datums[0];
            assert!(
                one["recording"]["by"].is_string() && one.get("only_as_alias").is_none(),
                "{case:?} {told}"
            );
            assert_eq!(one["corrected"], case.became == Some("replaces"), "{case:?} {told}");
            assert_eq!(
                one["removed_by"].is_array(),
                case.became == Some("removes"),
                "{case:?} {told}"
            );
            assert_eq!(
                one["connects"] == json!({}),
                !case.is_fact && case.of == Of::None,
                "{case:?}"
            );
        } else if is_alias {
            let as_alias = json!({
                "id": id, "content": "zeta", "connects": {}, "recording": null, "only_as_alias": true,
                "connections": [connection],
                "leads_to": [{ "datum": homer, "aliases": ["zeta"], "listed": true }],
            });
            assert_eq!(datums[0], as_alias, "{case:?}");
            let mut names = json!({ &*id: "zeta", &homer: "Homer" });
            if case.asks_story {
                names[&*story] = "a story".into();
            }
            assert_eq!(told["names"], names, "{case:?}");
            assert!(
                told.get("removed").is_none_or(|removed| removed.get(&*id).is_none()),
                "{case:?} {told}"
            );
            assert!(
                became
                    .as_ref()
                    .is_none_or(|by| !told.to_string().contains(&format!("\"{by}\""))),
                "{case:?}"
            );
        }

        let search = json!({ "do": "search", "words": "zeta", "history_too": case.old_too, "asked": asked });
        let told = quoted.asked(&search);
        let found = told["answers"][0]["datums"].as_array().unwrap();
        let fits: Vec<(&Value, &Value)> = found
            .iter()
            .flat_map(|thing| thing["fits"].as_array().unwrap().iter().map(move |fit| (thing, fit)))
            .filter(|(_, fit)| fit["id"] == *id)
            .collect();
        let by_alias: Vec<_> = fits.iter().filter(|(_, fit)| fit.get("alias").is_some()).collect();
        assert_eq!(by_alias.len(), usize::from(is_alias), "{case:?} {told}");
        for (thing, fit) in by_alias {
            assert_eq!(
                (&thing["id"], &fit["alias"]),
                (&json!(homer), &json!(connection)),
                "{case:?}"
            );
            assert_eq!(fit.get("only_as_alias").is_some(), !stands, "{case:?} {told}");
            let mut nothing_else = (*fit).clone();
            let told = nothing_else.as_object_mut().unwrap();
            for part in ["id", "content", "holds", "alias", "alias_recording", "only_as_alias"] {
                told.remove(part);
            }
            let is_none = nothing_else == json!({ "connects": {}, "recording": null });
            assert_eq!(is_none, !stands, "{case:?} {nothing_else}");
        }
        // The text of a thing counts in a story too, when it belongs to none (R1064).
        let counts = is_match || stands && !case.is_fact && case.of == Of::None;
        assert_eq!(
            fits.iter().any(|(_, fit)| fit.get("alias").is_none()),
            counts,
            "{case:?} {told}"
        );
        assert!(stands || !told.to_string().contains("another story"), "{case:?} {told}");
        // A name that belongs to no story is not read in one.
        if !fits.is_empty() && !case.asks_story {
            let name = if stands { "a hidden name" } else { "zeta" };
            assert_eq!(told["names"][&*id], name, "{case:?} {told}");
        }
    }
    assert!(
        seen.iter().all(|times| *times > 50),
        "not told, only as an alias, and as itself: {seen:?}"
    );
}

/// ask#R1390, R236: an alias belongs to every scope, so a time of a story is no reason to refuse, whoever gave it.
#[test]
fn a_question_at_a_chapter_is_answered_where_a_text_is_an_alias() {
    let mut quoted = Quoted::new();
    let [story, chapter] = quoted.story();
    let [homer, tom, trade] = <[String; 3]>::try_from(quoted.things.clone()).unwrap();
    let fact = json!({ "subject": tom, "field": trade, "claimed_in": story });
    let king = quoted
        .here(json!([{ "content": "zeta king", "connects": fact }]))
        .remove(0);
    let sam = quoted.sam.clone();
    let asked = json!({ "scopes": [story], "at": chapter });
    let told = |quoted: &mut Quoted, what: &str, words: &str| -> Vec<Value> {
        let told = quoted.asked(&json!({ "do": what, "words": words, "asked": asked }));
        told["answers"][0]["datums"].as_array().unwrap().clone()
    };
    let ids = |datums: &[Value]| {
        datums
            .iter()
            .map(|one| text(&one["id"]).to_owned())
            .collect::<BTreeSet<_>>()
    };
    let set = |ids: &[&String]| ids.iter().map(|id| (*id).clone()).collect::<BTreeSet<_>>();
    assert_eq!(ids(&told(&mut quoted, "words", "zeta")), set(&[&king]));

    // A label of no story.
    let label = quoted.here(json!([
        { "key": "label", "content": "zeta label" },
        { "connects": { "alias": "#label", "of": homer } },
    ]));
    assert_eq!(ids(&told(&mut quoted, "words", "zeta")), set(&[&king, &label[0]]));
    assert_eq!(ids(&told(&mut quoted, "search", "zeta")), set(&[&tom, &homer]));
    // The whole text, which a search looks up by itself.
    assert_eq!(ids(&told(&mut quoted, "search", "zeta label")), set(&[&homer]));

    // The field has a name that is an alias, which is read for the answer.
    quoted.here(json!([
        { "key": "name", "content": "field:zeta-trade" },
        { "connects": { "alias": "#name", "of": trade } },
    ]));
    assert!(ids(&told(&mut quoted, "words", "zeta")).contains(&king));
    assert!(ids(&told(&mut quoted, "search", "zeta")).contains(&tom));

    // The fact itself is an alias, by another person.
    quoted.capture(
        &sam,
        "talk",
        json!([{ "connects": { "alias": king, "of": homer } }]),
        None,
    );
    let words = told(&mut quoted, "words", "king");
    assert_eq!(ids(&words), set(&[&king]));
    assert_eq!(words[0]["recording"]["by"], quoted.me, "{words:?}");
    assert_eq!(words[0]["leads_to"].as_array().unwrap().len(), 2, "{words:?}");
    assert_eq!(ids(&told(&mut quoted, "search", "king")), set(&[&tom, &homer]));
}

/// ask#R1390, R1141: who gave an alias is told also where the text stands, and a text that is gone along with its thing does
/// not stand.
#[test]
fn a_search_tells_who_gave_an_alias_and_not_what_went_along() {
    let mut quoted = Quoted::new();
    let (me, sam) = (quoted.me.clone(), quoted.sam.clone());
    let (homer, field) = (quoted.things[0].clone(), quoted.things[2].clone());
    let made = quoted.here(json!([
        { "key": "ann", "content": "Ann" },
        { "content": "zeta", "connects": { "subject": "#ann", "field": field } },
    ]));
    let alias = json!([{ "connects": { "alias": made[1], "of": homer } }]);
    let alias = quoted.capture(&sam, "talk", alias, None).remove(0);
    let fit_of_homer = |quoted: &mut Quoted| {
        let told = quoted.asked(&json!({ "do": "search", "words": "zeta" }));
        let things = told["answers"][0]["datums"].as_array().unwrap();
        things.iter().find(|one| one["id"] == *homer).unwrap()["fits"][0].clone()
    };
    let fit = fit_of_homer(&mut quoted);
    assert_eq!(
        (&fit["alias"], &fit["recording"]["by"]),
        (&json!(alias), &json!(me)),
        "{fit}"
    );
    assert_eq!(fit["alias_recording"]["by"], sam, "{fit}");

    quoted.here(json!([{ "connects": { "removes": made[0] } }]));
    let fit = fit_of_homer(&mut quoted);
    assert_eq!(fit["only_as_alias"], true, "{fit}");
    assert_eq!(fit["alias_recording"]["by"], sam, "{fit}");
    let told = quoted.asked(&json!({ "do": "words", "words": "zeta" }));
    assert_eq!(told["answers"][0]["datums"][0]["only_as_alias"], true, "{told}");
}

/// ask#R1005, R261: a question that takes in what was removed names the alias of a removed thing too.
#[test]
fn an_alias_of_a_removed_thing_is_named_to_who_asks_for_what_was_removed() {
    let mut quoted = Quoted::new();
    let homer = quoted.things[0].clone();
    let text = quoted.there(json!([{ "content": "zeta" }]), None).remove(0);
    let alias = quoted
        .here(json!([{ "connects": { "alias": text, "of": homer } }]))
        .remove(0);
    quoted.here(json!([{ "connects": { "removes": homer } }]));
    let told = quoted.asked(&json!({ "do": "words", "words": "zeta" }));
    assert_eq!(told["answers"][0]["datums"], json!([]), "{told}");
    let told = quoted.asked(&json!({ "do": "words", "words": "zeta", "corrected_too": true }));
    let one = &told["answers"][0]["datums"][0];
    assert_eq!(
        (&one["id"], &one["connections"]),
        (&json!(text), &json!([alias])),
        "{told}"
    );
}

/// ask#R1067, R1069: a label is a thing for a search with the history as long as something was ever said of it.
#[test]
fn a_label_of_which_something_was_said_is_a_thing_with_the_history() {
    let mut quoted = Quoted::new();
    let (homer, field) = (quoted.things[0].clone(), quoted.things[2].clone());
    let made = quoted.here(json!([
        { "key": "label", "content": "zeta" },
        { "connects": { "alias": "#label", "of": homer } },
        { "content": "poet", "connects": { "subject": "#label", "field": field } },
    ]));
    let found = |quoted: &mut Quoted, history: bool| -> BTreeSet<String> {
        let told = quoted.asked(&json!({ "do": "search", "words": "zeta", "history_too": history }));
        let things = told["answers"][0]["datums"].as_array().unwrap();
        things.iter().map(|one| text(&one["id"]).to_owned()).collect()
    };
    let both = BTreeSet::from([made[0].clone(), homer.clone()]);
    assert_eq!(found(&mut quoted, false), both);
    quoted.here(json!([{ "connects": { "removes": made[2] } }]));
    assert_eq!(found(&mut quoted, false), BTreeSet::from([homer]));
    assert_eq!(found(&mut quoted, true), both);
}

/// ask#R1390, R239: a thing of Sam is given for what Me said of it, and beside that as the text of an alias.
#[test]
fn a_thing_that_is_told_both_ways_is_called_by_its_name() {
    let mut quoted = Quoted::new();
    let (me, sam, homer) = (quoted.me.clone(), quoted.sam.clone(), quoted.things[0].clone());
    let made = json!([
        { "key": "text", "content": "zeta" },
        { "content": "its name", "connects": { "subject": "#text", "field": "dna:name" } },
    ]);
    let text = quoted.capture(&sam, "talk", made, None).remove(0);
    let field = quoted.things[2].clone();
    quoted.here(json!([
        { "connects": { "alias": text, "of": homer } },
        { "content": "zeta too", "connects": { "subject": text, "field": field } },
    ]));
    let told = quoted.asked(&json!({ "do": "search", "words": "zeta", "asked": { "only": [me] } }));
    let things = told["answers"][0]["datums"].as_array().unwrap();
    let of = |id: &str| things.iter().find(|one| one["id"] == *id).unwrap();
    assert_eq!(things.len(), 2, "{told}");
    assert_eq!(of(&homer)["fits"][0]["only_as_alias"], true, "{told}");
    assert_eq!(of(&text)["recording"]["by"], sam, "{told}");
    assert_eq!(told["names"][&text], "its name", "{told}");
}

/// ask#R1390: a story is no reason to tell less of a label. Its thing is found in the story by a fact that is claimed there.
#[test]
fn a_search_in_a_story_tells_a_label_in_one_way() {
    let mut quoted = Quoted::new();
    let (homer, field) = (quoted.things[0].clone(), quoted.things[2].clone());
    let story = quoted.here(json!([{ "content": "a story" }])).remove(0);
    let label = quoted
        .here(json!([
            { "key": "label", "content": "zeta" },
            { "connects": { "alias": "#label", "of": homer } },
            { "content": "poet", "connects": { "subject": "#label", "field": field, "claimed_in": story } },
        ]))
        .remove(0);
    let told = quoted.asked(&json!({ "do": "search", "words": "zeta", "asked": { "scopes": [story] } }));
    let things = told["answers"][0]["datums"].as_array().unwrap();
    assert_eq!(things.len(), 2, "{told}");
    for thing in things {
        let fit = &thing["fits"][0];
        assert_eq!(fit["id"], label, "{told}");
        assert!(
            fit.get("only_as_alias").is_none() && fit["recording"]["by"].is_string(),
            "{told}"
        );
    }
}

fn take_alias_recordings(value: &mut Value, taken: &mut Vec<Value>) {
    match value {
        Value::Array(all) => all.iter_mut().for_each(|one| take_alias_recordings(one, taken)),
        Value::Object(all) => {
            taken.extend(all.remove("alias_recording"));
            all.values_mut().for_each(|one| take_alias_recordings(one, taken));
        }
        _ => {}
    }
}

/// How many histories the random test looks at.
fn histories() -> u32 {
    std::env::var("HISTORIES").map_or(40, |all| all.parse().unwrap())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: histories(), failure_persistence: None, ..Default::default() })]

    /// ask#R1005, store#R1198: no question in a view tells an identity, a name, a person, a time or a text of another one,
    /// but for the text and the identity of an alias that `aliases` gives there.
    #[test]
    fn a_view_tells_nothing_of_another_but_the_text_of_an_alias(
        steps in prop::collection::vec((0usize..9, 0usize..50, 0usize..50), 1..14),
    ) {
        let mut quoted = Quoted::new();
        for step in steps {
            quoted.step(step);
        }
        let hidden = [false, true].map(|history_too| quoted.hidden(history_too));
        for question in quoted.questions() {
            let mut answer = quoted.asked(&question);
            // Who recorded the connection of an alias, when and where is told (R1390), and nothing else is.
            let mut told = vec![];
            take_alias_recordings(&mut answer, &mut told);
            for one in told.iter().flat_map(|by| by.as_object().unwrap().values()) {
                if let Some(id) = one.as_str() {
                    answer["names"].as_object_mut().unwrap().remove(id);
                }
            }
            let said = answer.to_string();
            for one in &hidden[usize::from(question["history_too"] == true)] {
                prop_assert!(!said.contains(&format!("\"{one}\"")), "{}: {} {}", question, one, answer);
            }
        }
    }

    /// ask#R1390, R239: the things that a search counts are those that the question for words lists, whoever is named.
    #[test]
    fn a_search_counts_what_the_words_list(
        steps in prop::collection::vec((0usize..8, 0usize..50, 0usize..50, any::<bool>()), 1..30),
    ) {
        let mut quoted = Quoted::new();
        let (me, sam) = (quoted.me.clone(), quoted.sam.clone());
        let (targets, field) = (quoted.things[..2].to_vec(), quoted.things[2].clone());
        let (mut texts, mut others): (Vec<String>, Vec<String>) = (vec![], vec![]);
        for (at, (what, one, other, is_mine)) in steps.into_iter().enumerate() {
            let by = if is_mine { &me } else { &sam };
            let known = (!texts.is_empty()).then(|| texts[one % texts.len()].clone());
            let target = targets[other % 2].clone();
            let of = |text: &str| json!({ "connects": { "alias": text, "of": target } });
            let datums = match (what, known) {
                (0, _) | (2.., None) => json!([{ "content": format!("zeta {at}") }]),
                (1, _) => json!([{ "key": "label", "content": format!("zeta {at}") }, of("#label")]),
                (2 | 3, Some(known)) => json!([of(&known)]),
                (4, Some(known)) => json!([{ "content": "poet", "connects": { "subject": known, "field": field } }]),
                (5, Some(known)) => json!([{ "content": format!("omega {at}"), "connects": { "replaces": known } }]),
                (6, Some(known)) => json!([{ "connects": { "removes": known } }]),
                (_, Some(_)) if others.is_empty() => continue,
                (_, Some(_)) => {
                    let gone: &String = &others[one % others.len()];
                    json!([{ "connects": { "withdraws": gone } }])
                }
            };
            let asked = json!({ "do": "capture", "by": by, "view": "talk", "datums": datums });
            // A text that was corrected cannot be corrected again.
            let Ok(told) = quoted.both.try_ask(&asked) else { continue };
            let made: Vec<String> = told["ids"].as_array().unwrap().iter().map(|id| text(id).to_owned()).collect();
            if datums[0]["content"].as_str().is_some_and(|said| said.starts_with("zeta")) {
                texts.push(made[0].clone());
                others.extend(made.get(1).cloned());
            } else if what < 5 {
                others.extend(made);
            }
        }
        for only in [vec![], vec![me.clone()], vec![sam.clone()]] {
            let asked = if only.is_empty() { json!({}) } else { json!({ "only": only }) };
            let found = quoted.asked(&json!({ "do": "search", "words": "zeta", "most": 100, "asked": asked }));
            let answer = &found["answers"][0];
            let searched: BTreeSet<&str> = answer["datums"].as_array().unwrap().iter().map(|one| text(&one["id"])).collect();
            prop_assert_eq!(&answer["count"], &json!(searched.len()));
            let told = quoted.asked(&json!({ "do": "words", "words": "zeta", "asked": asked }));
            let mut listed = vec![];
            for one in told["answers"][0]["datums"].as_array().unwrap() {
                match one["leads_to"].as_array() {
                    Some(leads) => listed.extend(leads.iter().filter(|lead| lead["listed"] == true).map(|lead| text(&lead["datum"]))),
                    None => listed.push(text(&one["id"])),
                }
            }
            let count = listed.len();
            let listed: BTreeSet<&str> = listed.into_iter().collect();
            prop_assert_eq!(count, listed.len(), "each once: {}", told);
            prop_assert_eq!(&searched, &listed, "{:?} {} {}", only, found, told);
        }
    }
}

/// ask#R1005, R1064, R1066: how a text is told that the view does not see.
#[test]
fn an_unseen_text_is_told_only_as_an_alias() {
    let mut quoted = Quoted::new();
    quoted.step((0, 0, 4));
    let (fact, homer) = (quoted.texts[0].clone(), quoted.things[0].clone());
    // Here the fact goes by another name, which the view does not see either.
    quoted.step((2, 0, 0));
    quoted.step((4, 0, 0));
    let connection = quoted.connections[0].clone();
    let told = quoted.asked(&json!({ "do": "words", "words": "zeta" }));
    let as_alias = json!({
        "id": fact, "content": "zeta fact0", "connects": {}, "recording": null, "only_as_alias": true,
        "connections": [connection],
        "leads_to": [{ "datum": homer, "aliases": ["zeta fact0"], "listed": true }],
    });
    assert_eq!(told["answers"][0]["datums"], json!([as_alias]), "R1005");
    assert_eq!(told["names"], json!({ &fact: "zeta fact0", &homer: "Homer" }), "R1198");
    let by = quoted.got(&connection)["recording"].clone();
    let found = quoted.asked(&json!({ "do": "search", "words": "zeta" }));
    let fit = json!({
        "id": fact, "content": "zeta fact0", "connects": {}, "recording": null, "only_as_alias": true, "holds": true,
        "alias": connection, "alias_recording": by,
    });
    assert_eq!(found["answers"][0]["datums"][0]["fits"], json!([fit]), "R1066");
    for more in [json!({ "stale": true }), json!({ "words": "zeta", "stale": true })] {
        let mut asked = json!({ "do": "search" });
        asked.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let found = quoted.asked(&asked);
        assert_eq!(found["answers"][0]["datums"], json!([]), "R1064: {asked}");
        assert!(
            found.get("unsure").is_none_or(|unsure| *unsure == json!([])),
            "R1064: {found}"
        );
    }
}

/// store#R1198: a text that the view took out is still told as an alias, and not as itself.
#[test]
fn a_text_that_the_view_took_out_is_still_told_as_an_alias() {
    let mut quoted = Quoted::new();
    let own = quoted.here(json!([{ "content": "zeta said here" }])).remove(0);
    let homer = quoted.things[0].clone();
    quoted.here(json!([{ "connects": { "alias": own, "of": homer } }]));
    let words = json!({ "do": "words", "words": "zeta" });
    let search = json!({ "do": "search", "words": "zeta" });
    let of = |answer: &Value| -> Vec<String> {
        let leads = answer["answers"][0]["datums"][0]["leads_to"].as_array().unwrap();
        leads.iter().map(|lead| text(&lead["datum"]).to_owned()).collect()
    };
    let before = quoted.asked(&words);
    assert_eq!(of(&before).len(), 2);
    assert!(before["answers"][0]["datums"][0].get("only_as_alias").is_none());
    let (talk, me) = (quoted.talk.clone(), quoted.me.clone());
    quoted
        .both
        .ask(json!({ "do": "change-view", "view": talk, "by": me, "exclude": [own] }));
    let told = quoted.asked(&words);
    assert_eq!(of(&told), [&*homer], "R1198");
    let one = &told["answers"][0]["datums"][0];
    assert_eq!(
        (&one["only_as_alias"], &one["recording"]),
        (&json!(true), &Value::Null),
        "R1198"
    );
    let found = quoted.asked(&search);
    let things = found["answers"][0]["datums"].as_array().unwrap();
    assert_eq!((things.len(), &things[0]["id"]), (1, &json!(homer)), "R1198");
    assert_eq!(things[0]["fits"][0]["only_as_alias"], true, "R1198");
}

/// store#R31: only a thing that has no name is found by its own words, whatever view made these an alias of something.
#[test]
fn a_person_is_named_by_a_text_of_their_own_and_not_by_a_reason() {
    let mut quoted = Quoted::new();
    let ann = quoted.here(json!([{ "content": "Ann" }])).remove(0);
    let other = quoted.there(json!([{ "content": "Kim" }]), None).remove(0);
    quoted.there(json!([{ "connects": { "alias": ann, "of": other } }]), None);
    let called = |quoted: &mut Quoted, name: &str| {
        let told = quoted.asked(&json!({ "do": "named", "name": name, "or_content": true }));
        told["datums"].clone()
    };
    assert_eq!(called(&mut quoted, "Ann"), json!([ann]), "R31");
    // One was recorded for an alias as well, and the other never was.
    let homer = quoted.things[0].clone();
    let me = quoted.me.clone();
    for (reason, more) in [
        ("tired", json!([])),
        (
            "bored",
            json!([{ "key": "a", "connects": { "alias": "#why", "of": homer } }]),
        ),
    ] {
        let mut datums = json!([{ "key": "why", "content": reason }, { "content": "a remark" }]);
        datums.as_array_mut().unwrap().extend(more.as_array().unwrap().clone());
        let made = quoted.capture(&me, "talk", datums, Some("#why"));
        if let Some(connection) = made.get(2) {
            quoted.here(json!([{ "connects": { "withdraws": connection } }]));
        }
        assert_eq!(called(&mut quoted, reason), json!([]), "R31: {reason}");
    }
    // A field that is made with its name, before any fact is in it.
    let field = quoted.here(json!([
        { "key": "field", "content": "hobby" },
        { "key": "name", "content": "field:pastime" },
        { "connects": { "alias": "#name", "of": "#field" } },
    ]));
    assert_eq!(called(&mut quoted, "hobby"), json!([field[0]]), "R31");
}
