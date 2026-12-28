//! In which view a command records (reach#R1257, R1258).

use super::{names::Ada, Place};
use serde_json::{json, Value};

/// The view of the newest recording.
fn newest(place: &Place) -> Value {
    let recent = place.json(&["do", &json!({ "do": "recent", "most": 1 }).to_string()]);
    recent["changes"][0]["recording"]["view"].clone()
}

/// Ada with two views. Where the environment names one, it is `chat`.
fn two() -> (Ada, Value, Value) {
    let ada = Ada::new();
    let chat = newest(&ada.place);
    ada.done(&["view", "add", "mission"]);
    let views = ada.place.json(&["view", "list"])["views"].clone();
    let of = |name: &str| {
        let all = views.as_array().unwrap().iter();
        let found = all.into_iter().find(|view| view["name"] == name);
        found.unwrap_or_else(|| panic!("{views}"))["id"].clone()
    };
    let mission = of("mission");
    assert_eq!(of("chat"), chat, "R1257: the first view");
    assert_eq!(
        newest(&ada.place),
        mission,
        "R1257: another one, also where DNA_VIEW names one"
    );
    (ada, chat, mission)
}

#[test]
fn each_command_that_records_names_the_view_in_use() {
    let (ada, chat, mission) = two();
    let tom = ada.add(&["Tom", "--alias", "who/tom"]);
    assert_eq!(newest(&ada.place), chat, "R1257: DNA_VIEW");
    ada.done(&["fact", "add", &tom, "job=cook"]);
    let list = ada.add(&["crew"]);
    let thread = ada.add(&["talk"]);
    let commands: &[&[&str]] = &[
        &["datum", "add", "Ben"],
        &["fact", "add", &tom, "city=Rome"],
        &["fact", "change", &tom, "job=nurse"],
        &["fact", "correct", &tom, "job=doctor"],
        &["fact", "remove", &tom, "city"],
        &["alias", "add", &tom, "who/thomas"],
        &["alias", "change", "who/thomas", "who/tommy"],
        &["alias", "remove", "who/tommy"],
        &["set", "add", &list, &tom],
        &["thread", "post", &thread, "hello"],
        &["datum", "remove", &thread],
        &["datum", "erase", &tom, "--yes"],
    ];
    for typed in commands {
        let before = ada.last();
        ada.done(&[*typed, &["--view", "mission"]].concat());
        assert_ne!(ada.last(), before, "{typed:?} records");
        assert_eq!(newest(&ada.place), mission, "R1257: {typed:?}");
    }
    assert_eq!(ada.place.json(&["store", "check"])["whole"], true);
}

/// store#R1200: a copy is of the whole store, and an erasure goes only to a view that the command names.
#[test]
fn a_copy_and_an_erasure_are_recorded_in_no_view() {
    let (ada, _, mission) = two();
    let copied = |name: &str| ada.place.folder.path().join(name).display().to_string();
    ada.done(&["store", "copy", &copied("a.copy")]);
    assert_eq!(newest(&ada.place), Value::Null, "DNA_VIEW is set");
    ada.done(&["store", "copy", &copied("b.copy"), "--view", "mission"]);
    assert_eq!(
        newest(&ada.place),
        Value::Null,
        "also with --view, which only says how names are read"
    );
    let [tom, ben] = ["Tom", "Ben"].map(|name| ada.add(&[name]));
    ada.done(&["datum", "erase", &tom, "--yes"]);
    assert_eq!(newest(&ada.place), Value::Null, "DNA_VIEW is set");
    ada.done(&["datum", "erase", &ben, "--yes", "--view=mission"]);
    assert_eq!(newest(&ada.place), mission);
    assert_eq!(ada.place.json(&["store", "check"])["whole"], true);

    // It is so with one view too.
    let place = Place::new();
    place.run(&["init", "--by", "Ann"]).done();
    place.run(&["datum", "add", "Tea", "--by", "Ann"]).done();
    place.run(&["datum", "erase", "Tea", "--by", "Ann", "--yes"]).done();
    assert_eq!(newest(&place), Value::Null);
}

#[test]
fn a_view_that_is_changed_takes_the_change_and_do_names_none() {
    let (ada, chat, mission) = two();
    ada.done(&["view", "change", "mission", "--include", "Ben"]);
    assert_eq!(newest(&ada.place), mission, "R1257: view change");
    ada.add(&["x"]);
    assert_eq!(newest(&ada.place), chat);
    ada.content("raw");
    assert_eq!(
        newest(&ada.place),
        Value::Null,
        "R1257: do names none, and there are two"
    );
}

#[test]
fn a_view_does_not_list_what_was_recorded_in_it() {
    let (ada, chat, _) = two();
    let chat = chat.as_str().unwrap();
    let recording = ada.last().as_str().unwrap().to_owned();
    let told = ada.done(&["datum", "show", &recording]);
    assert!(
        told.contains("recorded in view") && told.contains(chat),
        "R1258: {told}"
    );
    let told = ada.done(&["datum", "show", chat]);
    assert!(!told.contains("recorded in view"), "R1258: {told}");
}

#[test]
fn each_view_that_is_added_is_recorded_in_itself() {
    let place = Place::new();
    place.run(&["init", "--by", "Ann"]).done();
    let adds = |name: &str, view: Option<&str>, set: Option<&str>| {
        let mut typed = vec![
            "view",
            "add",
            name,
            "--by",
            "Ann",
            "--include",
            "Ann",
            "--include",
            "Bo",
        ];
        typed.extend(view.into_iter().flat_map(|view| ["--view", view]));
        let told = match set {
            Some(set) => place.run_in(set, &typed),
            None => place.run(&typed),
        };
        told.done();
        let new = place.json(&["do", &json!({ "do": "view", "view": name }).to_string()]);
        let first = json!({ "do": "get", "ids": [new["view"]] }).to_string();
        let first = place.json(&["do", &first])["datums"][0]["recording"]["view"].clone();
        assert_eq!(first, new["view"], "R1257: {name}");
        assert_eq!(newest(&place), new["view"], "R1257: the names of new people, {name}");
    };
    adds("mission", None, None);
    adds("scratch", None, None);
    adds("named", Some("mission"), None);
    adds("set", None, Some("mission"));
    // Without --include it starts from the one that is named, and is recorded in itself too.
    let made = place.json(&["view", "add", "after", "--by", "Ann", "--view", "mission"]);
    assert!(made["from"].is_string(), "R1179: {made}");
    assert_eq!(newest(&place), made["view"], "R1257");
    assert_eq!(place.json(&["store", "check"])["whole"], true);
}

/// reach#R883: a variable that is set to an empty text is not set.
#[test]
fn an_empty_variable_names_no_view() {
    let place = Place::new();
    place.run(&["init", "--by", "Ann"]).done();
    let main = newest(&place);
    place.run_in("", &["datum", "add", "Tea", "--by", "Ann"]).done();
    assert_eq!(newest(&place), main, "the only view is in use");
    place.run_in("", &["datum"]).done();
    place.run_in("", &["view", "add", "two", "--by", "Ann"]).done();
    let several = ["datum", "add", "Milk", "--by", "Ann"];
    let [empty, unset] = [place.run_in("", &several), place.run(&several)];
    assert!(empty.out.contains("cause: no-view"), "R1183: {}", empty.out);
    assert_eq!(empty.out, unset.out);
    let typed = place.run_in("", &["datum", "--view", ""]);
    assert!(typed.out.contains("cause: not-a-view"), "{}", typed.out);
}
