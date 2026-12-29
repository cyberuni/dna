//! From the switch on, a view decides what is seen, and the whole store decides what holds (store#R1204). Each test asks both
//! stores as a program asks.

use dna::{api, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};
use std::{fs, path::Path};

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
