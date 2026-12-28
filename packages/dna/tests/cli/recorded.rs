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
    assert_eq!(newest(&ada.place), chat, "R1257: a view is recorded in the one in use");
    let views = ada.place.json(&["view", "list"])["views"].clone();
    let of = |name: &str| {
        let all = views.as_array().unwrap().iter();
        let found = all.into_iter().find(|view| view["name"] == name);
        found.unwrap_or_else(|| panic!("{views}"))["id"].clone()
    };
    assert_eq!(
        of("chat"),
        chat,
        "R1257, capture#R1251: the first is recorded in itself"
    );
    let mission = of("mission");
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
    let copied = ada.place.folder.path().join("copied.dna").display().to_string();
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
        &["store", "copy", &copied],
        &["datum", "remove", &thread],
        &["datum", "erase", &tom, "--yes"],
        &["view", "add", "third"],
    ];
    for typed in commands {
        let before = ada.last();
        ada.done(&[*typed, &["--view", "mission"]].concat());
        assert_ne!(ada.last(), before, "{typed:?} records");
        assert_eq!(newest(&ada.place), mission, "R1257: {typed:?}");
    }
    assert_eq!(ada.place.json(&["store", "check"])["whole"], true);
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
fn a_view_that_is_added_with_none_in_use_is_recorded_in_itself() {
    let place = Place::new();
    place.run(&["init", "--by", "Ann"]).done();
    place.run(&["view", "add", "mission", "--by", "Ann"]).done();
    // Ann, of whom two views know, and Bo, whom the new view makes.
    let told = place
        .run(&[
            "view",
            "add",
            "scratch",
            "--by",
            "Ann",
            "--include",
            "Ann",
            "--include",
            "Bo",
        ])
        .done();
    let changes = place.json(&["do", &json!({ "do": "recent", "most": 9 }).to_string()])["changes"].clone();
    let scratch = place.json(&["do", &json!({ "do": "view", "view": "scratch" }).to_string()])["view"].clone();
    assert_eq!(newest(&place), scratch, "R1257: {told}");
    let nowhere = changes.as_array().unwrap().iter();
    let nowhere = nowhere.filter(|change| change["recording"]["view"].is_null());
    assert_eq!(nowhere.count(), 0, "R1257: {changes}");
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
    assert_eq!(newest(&place), main);
    let several = ["datum", "add", "Milk", "--by", "Ann"];
    let [empty, unset] = [place.run_in("", &several), place.run(&several)];
    assert!(empty.out.contains("cause: no-view"), "R1183: {}", empty.out);
    assert_eq!(empty.out, unset.out);
    let typed = place.run_in("", &["datum", "--view", ""]);
    assert!(typed.out.contains("cause: not-a-view"), "{}", typed.out);
}
