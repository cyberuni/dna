//! In which view something was recorded (capture#R1250 to R1254), asked of both stores as a program asks.

use dna::{api, ask::Network, datum::vocabulary as v, memory::Memory, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};

const NOW: i64 = 1_800_000_000_000_000;

struct Both {
    _folder: tempfile::TempDir,
    stores: Vec<Box<dyn Store>>,
}

impl Both {
    fn new() -> Both {
        let folder = tempfile::tempdir().unwrap();
        let file = Sqlite::open(&folder.path().join("a.dna")).unwrap();
        Both {
            _folder: folder,
            stores: vec![Box::new(Memory::default()), Box::new(file)],
        }
    }

    /// Asks both, which have to say the same but for the mark of the store.
    fn try_ask(&mut self, request: &Value) -> Result<Value, (String, String)> {
        let mut told = vec![];
        for store in &mut self.stores {
            let mark = store.marks().unwrap()[0].1.clone();
            let own = request.to_string().replace("~/", &format!("{mark}/"));
            let request: api::Request = serde_json::from_str(&own).unwrap();
            let answer = api::run(&mut **store, &request, NOW);
            let plain = |text: String| text.replace(&format!("{mark}/"), "~/");
            told.push(match answer {
                Ok(answer) => Ok(serde_json::from_str::<Value>(&plain(answer.to_string())).unwrap()),
                Err(failure) => Err((failure.cause.to_owned(), plain(failure.message))),
            });
            assert_eq!(store.check().unwrap().problems, vec![], "copy#R725: after {request:?}");
        }
        assert_eq!(told[0], told[1], "{request}");
        told.remove(0)
    }

    fn ask(&mut self, request: Value) -> Value {
        self.try_ask(&request)
            .unwrap_or_else(|refused| panic!("{request}: {refused:?}"))
    }

    fn refused(&mut self, request: Value) -> String {
        let before = self.last();
        let (cause, _) = self.try_ask(&request).unwrap_err();
        assert_eq!(self.last(), before, "nothing was recorded: {request}");
        cause
    }

    fn last(&mut self) -> Value {
        self.ask(json!({ "do": "recent", "most": 1 }))["changes"][0]["recording"].clone()
    }

    fn view(&mut self, name: &str, within: Option<&str>) -> String {
        let made = self.ask(json!({ "do": "new-view", "name": name, "by": "Ada", "include": ["Ada"], "view": within }));
        made["view"].as_str().unwrap().into()
    }

    /// Two views, `main` and `mission`, and Ada, whom both include.
    fn two() -> (Both, String, String, String) {
        let mut both = Both::new();
        let main = both.view("main", None);
        let ada = both.last()["by"].as_str().unwrap().to_owned();
        let mission = both.view("mission", Some("main"));
        (both, main, mission, ada)
    }

    fn say(&mut self, by: &str, view: Option<&str>) -> Value {
        let datums = json!([{ "content": "a thing" }]);
        self.ask(json!({ "do": "capture", "by": by, "datums": datums, "view": view }))["ids"][0].clone()
    }
}

#[test]
fn each_new_view_is_recorded_in_itself() {
    let (mut both, main, mission, _) = Both::two();
    let got = both.ask(json!({ "do": "get", "ids": [main, mission] }));
    let of = |at: usize| got["datums"][at]["recording"]["view"].clone();
    assert_eq!((of(0), of(1)), (json!(main), json!(mission)), "R1251, R1253");
}

#[test]
fn a_capture_goes_to_the_view_that_it_names_or_to_the_only_one() {
    let mut both = Both::new();
    let datums = json!([{ "key": "bo", "content": "Bo" }]);
    let bo = both.ask(json!({ "do": "capture", "by": "#bo", "datums": datums }))["ids"][0].clone();
    assert_eq!(both.last()["view"], Value::Null, "R1251: there is no view yet");
    let main = both.view("main", None);
    assert_eq!(both.last()["view"], json!(main), "R1251");
    let bo = bo.as_str().unwrap();
    both.say(bo, None);
    assert_eq!(both.last()["view"], json!(main), "R1250: the only one");
    let mission = both.view("mission", Some(&main));
    both.say(bo, None);
    assert_eq!(both.last()["view"], Value::Null, "R1250: there are several");
    both.say(bo, Some("mission"));
    assert_eq!(both.last()["view"], json!(mission), "R1250: by name");
    both.say(bo, Some(&main));
    assert_eq!(both.last()["view"], json!(main), "R1250: by identity");
}

#[test]
fn what_is_no_view_is_refused_and_a_removed_one_takes_what_names_its_identity() {
    let (mut both, main, mission, ada) = Both::two();
    let thing = both.say(&ada, Some("main"));
    let datums = json!([{ "content": "x" }]);
    for wrong in [&json!("nobody"), &thing, &json!("subject")] {
        let asked = json!({ "do": "capture", "by": ada, "datums": datums, "view": wrong });
        assert_eq!(both.refused(asked), "not-a-view", "R1252: {wrong}");
    }
    both.ask(json!({ "do": "remove", "datum": mission, "by": ada, "view": "main" }));
    let asked = json!({ "do": "capture", "by": ada, "datums": datums, "view": "mission" });
    assert_eq!(both.refused(asked), "removed-view", "ask#R1147");
    both.say(&ada, Some(&mission));
    assert_eq!(both.last()["view"], json!(mission), "R1252");
    both.say(&ada, None);
    assert_eq!(
        both.last()["view"],
        json!(main),
        "R1250: the only one that is not removed"
    );
}

impl Both {
    /// One datum with these connections, recorded in `main`.
    fn connect(&mut self, by: &str, connects: Value) -> String {
        let datums = json!([{ "content": "one", "connects": connects }]);
        let made = self.ask(json!({ "do": "capture", "by": by, "datums": datums, "view": "main" }));
        made["ids"][0].as_str().unwrap().into()
    }

    fn takes(&mut self, by: &str, view: &str) {
        self.say(by, Some(view));
        assert_eq!(self.last()["view"], json!(view), "R1252");
    }
}

/// K69: what replaced a view stands in its place, however many came between.
#[test]
fn what_replaced_a_view_takes_what_is_recorded() {
    let (mut both, _, mission, ada) = Both::two();
    let second = both.connect(&ada, json!({ "replaces": mission }));
    let third = both.connect(&ada, json!({ "replaces": second }));
    let list = both.say(&ada, Some("main"));
    let with_a_list = both.connect(&ada, json!({ "replaces": [list, mission] }));
    for view in [&second, &third, &with_a_list, &mission] {
        both.takes(&ada, view);
    }
    // The name goes on leading to the view that was set up with it.
    both.say(&ada, Some("mission"));
    assert_eq!(both.last()["view"], json!(mission));
    both.say(&ada, None);
    assert_eq!(both.last()["view"], Value::Null, "R1250");

    // What replaced only a list never was a view, and neither was what only withdraws or removes one.
    let of_a_list = both.connect(&ada, json!({ "replaces": list }));
    let withdrawal = both.connect(&ada, json!({ "withdraws": second }));
    for wrong in [of_a_list, withdrawal] {
        let datums = json!([{ "content": "x" }]);
        let asked = json!({ "do": "capture", "by": ada, "datums": datums, "view": wrong });
        assert_eq!(both.refused(asked), "not-a-view", "R1252");
    }
}

/// It is no view beside the one that it replaced, so a store with one view still has one.
#[test]
fn what_replaced_the_only_view_is_not_a_second_one() {
    let mut both = Both::new();
    let main = both.view("main", None);
    let ada = both.last()["by"].as_str().unwrap().to_owned();
    both.connect(&ada, json!({ "replaces": main }));
    both.say(&ada, None);
    assert_eq!(both.last()["view"], json!(main), "R1250");
}

/// Its identity goes on taking what is recorded, as that of a removed view does.
#[test]
fn what_replaced_a_view_and_was_taken_back_takes_what_names_its_identity() {
    for how in ["withdraws", "removes"] {
        let (mut both, _, mission, ada) = Both::two();
        let second = both.connect(&ada, json!({ "replaces": mission }));
        both.connect(&ada, json!({ how: second }));
        both.takes(&ada, &second);
        both.takes(&ada, &mission);
        both.say(&ada, Some("mission"));
        assert_eq!(both.last()["view"], json!(mission), "{how}");
    }
}

/// What a view says is still read from the one that was set up. So a request that asks a view to decide is told which.
#[test]
fn what_replaced_a_view_decides_nothing_yet_and_the_refusal_names_the_view() {
    let (mut both, _, mission, ada) = Both::two();
    let thing = both.say(&ada, Some("main"));
    // Bo writes a view of their own into a replacement, which must not let them erase or drop.
    let datums = json!([
        { "key": "bo", "content": "Bo" },
        { "key": "second", "content": "second", "connects": { "replaces": mission } },
        { "connects": { "view": "#second", "includes": "#bo" } },
        { "connects": { "view": "#second", "may erase": "#bo" } },
    ]);
    let made = both.ask(json!({ "do": "capture", "by": "#bo", "datums": datums, "view": "main" }));
    let (bo, second) = (&made["keys"]["bo"], &made["keys"]["second"]);
    let before = both.last();
    for asked in [
        json!({ "do": "erase", "datums": [thing], "by": bo, "view": second }),
        json!({ "do": "drop", "by": bo, "view": second }),
        json!({ "do": "remove", "datum": thing, "by": bo, "view": second }),
        json!({ "do": "view", "view": second }),
    ] {
        let (cause, message) = both.try_ask(&asked).unwrap_err();
        assert_eq!(cause, "not-a-view", "R1253: {asked}");
        assert!(message.contains(&mission), "{message}");
    }
    assert_eq!(both.last(), before, "nothing was recorded");
}

#[test]
fn a_capture_that_sets_up_views_itself_is_recorded_in_the_first() {
    let mut both = Both::new();
    let datums = json!([
        { "key": "me", "content": "me" },
        { "key": "one", "content": "one" },
        { "connects": { "typed": "#one", "type": "view" } },
        { "connects": { "view": "#one", "includes": "#me" } },
        { "key": "two", "content": "two" },
        { "connects": { "typed": "#two", "type": "view" } },
        { "connects": { "view": "#two", "includes": "#me" } },
    ]);
    let made = both.ask(json!({ "do": "capture", "by": "#me", "datums": datums }));
    assert_eq!(both.last()["view"], made["keys"]["one"], "R1251");
}

/// A capture that sets up a view and names none is recorded in that view, with one view there and with several.
#[test]
fn a_capture_that_sets_up_a_view_goes_to_it_unless_it_names_another() {
    let (mut both, main, mission, ada) = Both::two();
    let scratch = both.view("scratch", None);
    assert_eq!(both.last()["view"], json!(scratch), "R1251, R1253: the request");
    let typed = |of: &str| json!({ "connects": { "typed": of, "type": "view" } });
    let datums = json!([
        { "key": "a", "content": "a" }, { "key": "b", "content": "b" }, typed("#b"), typed("#a"),
        { "connects": { "view": "#a", "includes": ada } },
    ]);
    let capture = json!({ "do": "capture", "by": ada, "datums": datums });
    let made = both.ask(capture.clone());
    assert_eq!(
        both.last()["view"],
        made["keys"]["b"],
        "R1251: the first that it makes a view"
    );
    let mut named = capture;
    named["view"] = json!(mission);
    named["datums"][0]["content"] = "c".into();
    named["datums"][1]["content"] = "d".into();
    both.ask(named);
    assert_eq!(both.last()["view"], json!(mission), "R1250: the one that is named");
    both.say(&ada, None);
    assert_eq!(both.last()["view"], Value::Null, "R1250: it sets up none");
    both.ask(json!({ "do": "change-view", "view": "main", "by": ada, "include": ["Cy"] }));
    assert_eq!(both.last()["view"], json!(main), "R1253: the one that is changed");
    let mut both = Both::new();
    both.view("main", None);
    let ada = both.last()["by"].clone();
    let datums = json!([{ "key": "a", "content": "a" }, typed("#a")]);
    let made = both.ask(json!({ "do": "capture", "by": ada, "datums": datums }));
    assert_eq!(
        both.last()["view"],
        made["keys"]["a"],
        "R1251: also with one view there"
    );
    let gone = json!({ "do": "new-view", "name": "b", "by": ada, "include": [ada], "view": "nothing" });
    assert_eq!(
        both.refused(gone),
        "not-a-view",
        "R1253: the view in use has to be there"
    );
}

/// Both stores find a view by its name alike, whatever was captured by hand (capture#R1252, ask#R1147).
#[test]
fn the_name_of_a_view_leads_to_the_first_one_that_has_it() {
    let (mut both, main, mission, ada) = Both::two();
    let thing = both.say(&ada, Some("main"));
    let typed = |of: &str| json!({ "connects": { "typed": of, "type": "view" } });
    // The same name twice, a view that has no text, and a thing that becomes a view later.
    let datums = json!([
        { "key": "again", "content": "mission" }, typed("#again"),
        { "key": "number", "content": 7 }, typed("#number"),
        { "key": "none" }, typed("#none"),
        typed(thing.as_str().unwrap()),
    ]);
    let made = both.ask(json!({ "do": "capture", "by": ada, "datums": datums, "view": "main" }));
    for (name, view) in [
        ("main", Some(main.as_str())),
        ("mission", Some(&mission)),
        ("a thing", thing.as_str()),
        ("Mission", None),
        ("7", None),
        ("", None),
    ] {
        let asked = json!({ "do": "capture", "by": ada, "datums": [{ "content": "x" }], "view": name });
        match view {
            Some(view) => {
                both.ask(asked);
                assert_eq!(both.last()["view"], view, "{name}");
            }
            None => assert_eq!(both.refused(asked), "not-a-view", "{name}"),
        }
    }
    // An erased view has no name any more. The other one of that name is found then.
    both.ask(json!({ "do": "erase", "datums": [mission], "by": ada, "view": "main" }));
    both.say(&ada, Some("mission"));
    assert_eq!(both.last()["view"], made["keys"]["again"]);
}

/// A view that was typed by hand includes nobody, so no one in it can say that it is removed. Who recorded it can (capture#R1250).
#[test]
fn a_view_that_includes_nobody_can_be_removed_and_stops_nothing() {
    let mut both = Both::new();
    both.ask(json!({ "do": "new-view", "name": "main", "by": "Ada", "include": ["Ada"] }));
    let main = both.last()["view"].as_str().unwrap().to_owned();
    let ada = both.last()["by"].as_str().unwrap().to_owned();
    let made = both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "key": "bare", "content": "bare" }, { "connects": { "typed": "#bare", "type": "view" } },
    ] }));
    let bare = &made["keys"]["bare"];
    let inside =
        both.ask(json!({ "do": "capture", "by": ada, "view": "bare", "datums": [{ "key": "x", "content": "x" }] }));
    let inside = &inside["keys"]["x"];
    let no_view = json!({ "do": "capture", "by": ada, "datums": [{ "content": "y" }] });
    both.ask(no_view.clone());
    assert_eq!(both.last()["view"], Value::Null, "two are there");
    let gone = both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "key": "gone", "connects": { "removes": bare } },
    ] }));
    both.ask(no_view.clone());
    assert_eq!(both.last()["view"], json!(main), "one is there");
    for view in [json!("main"), Value::Null] {
        let got = both.ask(json!({ "do": "get", "ids": [inside], "view": view }));
        assert_eq!(got["datums"][0]["recording"]["view"], *bare, "{got}");
    }
    assert_eq!(both.ask(json!({ "do": "views" }))["views"].as_array().unwrap().len(), 1);
    both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "connects": { "removes": gone["keys"]["gone"] } },
    ] }));
    both.ask(no_view);
    assert_eq!(both.last()["view"], Value::Null, "it is back");
}

/// F316: views made by hand that include nobody. One has nothing but its type, one has a rule, and one was given somebody
/// by an author who is not in it.
#[test]
fn a_view_that_includes_nobody_takes_no_request_away() {
    let (mut both, main, mission, ada) = Both::two();
    let made = both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "key": "bare", "content": "bare" }, { "connects": { "typed": "#bare", "type": "view" } },
        { "key": "field", "content": "job" },
        { "key": "rule", "content": "rule" }, { "connects": { "typed": "#rule", "type": "view" } },
        { "connects": { "view": "#rule", "reads": "#field", "by rule": "every" } },
        { "key": "late", "content": "late" }, { "connects": { "typed": "#late", "type": "view" } },
        { "key": "bo", "content": "Bo" }, { "key": "tom", "content": "Tom" },
    ] }))["keys"]
        .clone();
    both.connect(&ada, json!({ "view": made["late"], "includes": ada }));
    let bo = made["bo"].as_str().unwrap();
    let odd = [&made["bare"], &made["rule"], &made["late"]];

    let listed = both.ask(json!({ "do": "views" }))["views"].clone();
    let ids: Vec<&Value> = listed.as_array().unwrap().iter().map(|view| &view["id"]).collect();
    assert_eq!(ids, [&json!(main), &json!(mission), odd[0], odd[1], odd[2]]);
    for at in 2..5 {
        assert_eq!(listed[at]["includes"], json!([]), "store#K18");
    }
    let having = both.ask(json!({ "do": "views", "including": "Ada" }));
    assert_eq!(having["including_count"], 2, "{having}");
    both.view("third", Some("main"));
    both.ask(json!({ "do": "change-view", "view": "mission", "by": "Ada", "include": [bo] }));
    both.connect(&ada, json!({ "view": main, "may drop": made["field"] }));
    let about = json!({ "subject": bo, "field": made["field"] });
    let old = both.connect(&ada, about.clone());
    let mut new = about;
    new["replaces"] = json!(old);
    both.connect(&ada, new);
    let dropped = both.ask(json!({ "do": "drop", "by": ada, "view": "main" }));
    assert_eq!(dropped["dropped"], json!([old]));

    for view in odd {
        assert_eq!(both.ask(json!({ "do": "view", "view": view }))["includes"], json!([]));
        let itself = json!({ "do": "remove", "datum": view, "by": ada, "view": view });
        assert_eq!(both.refused(itself), "view-in-use");
        let by_another = json!({ "do": "remove", "datum": view, "by": bo, "view": "main" });
        assert_eq!(both.refused(by_another), "not-allowed", "capture#R1250");
        let removed = both.ask(json!({ "do": "remove", "datum": view, "by": ada, "view": "main" }));
        assert_eq!(removed["taken_away"], json!([view]), "capture#R1250");
        let left = both.ask(json!({ "do": "views" }))["views"].clone();
        assert!(left.as_array().unwrap().iter().all(|one| one["id"] != *view), "{left}");
        let again = json!({ "do": "remove", "datum": view, "by": ada, "view": "main" });
        assert_eq!(both.refused(again), "already-removed");
        let told = both.ask(json!({ "do": "view", "view": view }));
        assert_eq!(told["removed_by"], json!([removed["removal"]]));
        let back = json!({ "do": "remove", "datum": removed["removal"], "by": ada, "view": "main" });
        assert_eq!(both.ask(back)["brought_back"], json!([view]));
        let there = both.ask(json!({ "do": "views" }))["views"].clone();
        assert!(
            there.as_array().unwrap().iter().any(|one| one["id"] == *view),
            "{there}"
        );
    }
    // It is told before, and then nothing is recorded.
    let before = both.last();
    let only_tell = json!({ "do": "remove", "datum": mission, "by": ada, "view": "main", "only_tell": true });
    assert_eq!(
        both.ask(only_tell),
        json!({ "only_told": true, "removes": [mission], "names": { mission.clone(): "mission" } })
    );
    assert_eq!(both.last(), before);
    // A view that includes somebody is still removed only by one of them.
    let of_others = json!({ "do": "remove", "datum": mission, "by": made["tom"], "view": "main" });
    assert_eq!(both.refused(of_others), "not-allowed", "R1137");
}

impl Both {
    /// `main` with Ada and Cy, a note of Ada in it, and Bo, whom no view includes.
    fn with_a_stranger() -> (Both, [String; 4]) {
        let mut both = Both::new();
        let made = both.ask(json!({ "do": "new-view", "name": "main", "by": "Ada", "include": ["Ada", "Cy"] }));
        let ada = made["by"].as_str().unwrap().to_owned();
        let includes = both.ask(json!({ "do": "views" }))["views"][0]["includes"].clone();
        let cy = includes
            .as_array()
            .unwrap()
            .iter()
            .find(|one| **one != json!(ada))
            .unwrap();
        let cy = cy.as_str().unwrap().to_owned();
        let datums = json!([{ "key": "bo", "content": "Bo" }]);
        let bo = both.ask(json!({ "do": "capture", "by": "#bo", "view": "main", "datums": datums }));
        let datums = json!([{ "content": "a note about tea" }]);
        let note = both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": datums }));
        let ids = [bo, note].map(|made| made["ids"][0].as_str().unwrap().to_owned());
        let [bo, note] = ids;
        (both, [ada, cy, bo, note])
    }

    /// What `main` tells of what is there, and of what is not.
    fn told_in_main(&mut self, note: &str) -> Vec<Value> {
        let asked = json!({ "view": "main" });
        let requests = [
            json!({ "do": "newest", "asked": asked }),
            json!({ "do": "search", "words": "tea", "asked": asked }),
            json!({ "do": "removed", "asked": asked }),
            json!({ "do": "get", "ids": [note], "view": "main" }),
        ];
        let mut told: Vec<Value> = requests.map(|request| self.ask(request)).into();
        // In which roles anybody connects it is told whoever did.
        told[3]["datums"][0].as_object_mut().unwrap().remove("connected_as");
        told
    }
}

/// F318: somebody whom `main` does not include says that a note of Ada is a view, and takes it away. In `main` nothing
/// of that has effect, in whatever order it was recorded.
#[test]
fn a_stranger_takes_nothing_away_by_calling_it_a_view() {
    let typed = |note: &str| json!({ "connects": { "typed": note, "type": "view" } });
    for role in ["removes", "withdraws", "replaces"] {
        for (is_typed_first, is_one) in [(true, true), (true, false), (false, true), (false, false)] {
            let (mut both, [ada, cy, bo, note]) = Both::with_a_stranger();
            let before = both.told_in_main(&note);
            assert!(before[0].to_string().contains(&note) && before[1].to_string().contains(&note));
            let mut datums = vec![json!({ "connects": { role: note } }), typed(&note)];
            if is_typed_first {
                datums.reverse();
            }
            let captures = match is_one {
                true => vec![datums],
                false => datums.into_iter().map(|one| vec![one]).collect(),
            };
            for datums in captures {
                both.ask(json!({ "do": "capture", "by": bo, "view": "main", "datums": datums }));
            }
            let context = format!("{role}, typed first: {is_typed_first}, in one: {is_one}");
            assert_eq!(both.told_in_main(&note), before, "{context}");
            // Nor by a request, in whatever view.
            for view in ["main", &note] {
                for asked in [
                    json!({ "do": "remove", "datum": note, "by": bo, "view": view }),
                    json!({ "do": "erase", "datums": [note], "by": bo, "view": view }),
                    json!({ "do": "erase", "datums": [note], "what": "whole", "by": bo, "view": view }),
                    json!({ "do": "drop", "by": bo, "view": view }),
                ] {
                    both.refused(asked);
                }
            }
            assert_eq!(both.told_in_main(&note), before, "{context}");
            // Whom `main` includes still takes it away there.
            both.ask(
                json!({ "do": "capture", "by": cy, "view": "main", "datums": [{ "connects": { "removes": note } }] }),
            );
            assert!(!both.told_in_main(&note)[0].to_string().contains(&note), "{context}");
            assert_ne!(ada, cy);
        }
    }
}

/// capture#R1250: it is not who said that it is a view.
#[test]
fn a_view_that_includes_nobody_is_decided_on_by_who_recorded_it() {
    let (mut both, [ada, cy, bo, note]) = Both::with_a_stranger();
    let datums =
        json!([{ "connects": { "typed": note, "type": "view" } }, { "connects": { "view": note, "includes": bo } }]);
    both.ask(json!({ "do": "capture", "by": bo, "view": "main", "datums": datums }));
    let is_listed = |both: &mut Both| both.ask(json!({ "do": "views" }))["views"][1]["id"] == json!(note);
    assert!(is_listed(&mut both));
    for other in [&bo, &cy] {
        let asked = json!({ "do": "remove", "datum": note, "by": other, "view": "main" });
        assert_eq!(both.refused(asked), "not-allowed");
        let removes = json!([{ "key": "gone", "connects": { "removes": note } }]);
        both.ask(json!({ "do": "capture", "by": other, "view": "main", "datums": removes }));
        assert!(is_listed(&mut both), "{other}");
        assert_eq!(both.ask(json!({ "do": "view", "view": note }))["removed_by"], json!([]));
    }
    let removed = both.ask(json!({ "do": "remove", "datum": note, "by": ada, "view": "main" }));
    assert!(!is_listed(&mut both));
    let back = json!({ "do": "remove", "datum": removed["removal"], "by": bo, "view": "main" });
    assert_eq!(both.refused(back.clone()), "not-allowed");
    let mut by_ada = back;
    by_ada["by"] = json!(ada);
    both.ask(by_ada);
    assert!(is_listed(&mut both));
}

/// F315: whom the view includes is not read for that.
#[test]
fn the_identity_of_a_view_is_told_alone() {
    let (mut both, _, mission, ada) = Both::two();
    let asked = json!({ "do": "view", "view": "mission", "only_identity": true });
    assert_eq!(both.ask(asked.clone()), json!({ "view": mission }));
    both.ask(json!({ "do": "remove", "datum": mission, "by": ada, "view": "main" }));
    assert_eq!(both.refused(asked), "removed-view");
}

/// F324 (R1252): a fixed view that is not there is refused also when the request names another one, and nothing is done.
#[test]
fn a_fixed_view_that_is_not_there_is_refused_beside_a_named_one() {
    let (mut both, _, mission, ada) = Both::two();
    let made = both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": [{ "content": "a note" }] }));
    let note = made["ids"][0].clone();
    both.ask(json!({ "do": "remove", "datum": mission, "by": ada, "view": "main" }));
    for (fixed, cause) in [("nothing", "not-a-view"), ("mission", "removed-view")] {
        let capture = json!({ "do": "capture", "datums": [{ "content": "x" }] });
        let erase = json!({ "do": "erase", "datums": [note] });
        let tell = json!({ "do": "erase", "datums": [note], "only_tell": true });
        for mut request in [capture, erase, tell] {
            request["by"] = json!(ada);
            request["view"] = json!("main");
            request["fixed_view"] = json!(fixed);
            assert_eq!(both.refused(request.clone()), cause, "{request}");
        }
    }
    let held = both.ask(json!({ "do": "get", "ids": [note] }));
    assert_eq!(held["datums"][0]["content"], "a note");
    let erase = json!({ "do": "erase", "datums": [note], "by": ada, "view": "main", "fixed_view": "main" });
    assert_eq!(both.ask(erase)["erased"], json!([note]));
}

/// The datum that makes a view one is another than the view. It can be corrected, removed and erased, and the view stays one.
#[test]
fn a_view_stays_one_when_what_makes_it_a_view_is_gone() {
    let typing = |of: &str| json!({ "typed": of, "type": "view" });
    let ways: [&dyn Fn(&str, &str) -> Value; 5] = [
        &|by, typed| json!({ "do": "remove", "datum": typed, "by": by, "view": "main" }),
        &|by, typed| json!({ "do": "erase", "datums": [typed], "by": by }),
        &|by, typed| json!({ "do": "erase", "datums": [typed], "what": "whole", "by": by }),
        &|by, typed| json!({ "do": "capture", "by": by, "view": "main", "datums": [{ "connects": { "withdraws": typed } }] }),
        &|by, typed| json!({ "do": "capture", "by": by, "view": "main", "datums": [{ "connects": { "replaces": typed } }] }),
    ];
    for way in ways {
        let mut both = Both::new();
        both.view("main", None);
        let ada = both.last()["by"].as_str().unwrap().to_owned();
        let made = both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": [
            { "key": "crew", "content": "crew" }, { "key": "is", "connects": typing("#crew") },
        ] }));
        let [crew, is] = ["crew", "is"].map(|key| made["keys"][key].as_str().unwrap().to_owned());
        let request = way(&ada, &is);
        both.ask(request.clone());
        both.takes(&ada, &crew);
        both.say(&ada, Some("crew"));
        assert_eq!(both.last()["view"], json!(crew), "by its name: {request}");
        both.say(&ada, None);
        assert_eq!(both.last()["view"], Value::Null, "there are still two: {request}");
        // Nothing but its type was recorded with it, so nothing is decided in it, whatever is said of it later.
        both.connect(&ada, json!({ "view": crew, "includes": ada }));
        let asked = json!({ "do": "newest", "asked": { "view": crew } });
        assert_eq!(both.refused(asked), "not-a-view", "{request}");
    }
}

#[test]
fn every_request_that_records_says_where() {
    let (mut both, main, mission, ada) = Both::two();
    let datums = json!([
        { "key": "tom", "content": "Tom" },
        { "key": "job", "content": "job" },
        { "key": "is", "content": "cook", "connects": { "subject": "#tom", "field": "#job" } },
        { "key": "thread" },
    ]);
    let keys = both.ask(json!({ "do": "capture", "by": ada, "datums": datums, "view": "main" }))["keys"].clone();
    let requests = [
        json!({ "do": "post", "thread": keys["thread"], "text": "hello" }),
        json!({ "do": "edit", "fact": keys["is"], "content": "nurse", "meaning": "recorded wrongly" }),
        json!({ "do": "remove", "datum": keys["thread"] }),
        json!({ "do": "erase", "datums": [keys["tom"]] }),
        json!({ "do": "change-view", "include": ["Cy"] }),
    ];
    for mut request in requests {
        request["by"] = ada.as_str().into();
        request["view"] = "mission".into();
        both.ask(request.clone());
        assert_eq!(both.last()["view"], json!(mission), "R1253: {request}");
    }

    let reads = json!([{ "connects": { "view": main, "may drop": keys["job"] } }]);
    both.ask(json!({ "do": "capture", "by": ada, "datums": reads, "view": "main" }));
    let dropped = both.ask(json!({ "do": "drop", "by": ada, "view": "main" }));
    assert_eq!(dropped["dropped"], json!([keys["is"]]));
    assert_eq!(both.last()["view"], json!(main), "R1253: a drop");
}

#[test]
fn the_view_of_a_recording_changes_no_answer() {
    // The same is recorded in one view, in another and in none.
    let mut told = vec![];
    for view in [Some("main"), Some("mission"), None] {
        let (mut both, main, _, ada) = Both::two();
        let datums = json!([
            { "key": "tom", "content": "Tom" },
            { "key": "job", "content": "job" },
            { "content": "cook", "connects": { "subject": "#tom", "field": "#job" } },
        ]);
        let keys = both.ask(json!({ "do": "capture", "by": ada, "datums": datums, "view": view }))["keys"].clone();
        let mut answers = vec![];
        for request in [
            json!({ "do": "views" }),
            json!({ "do": "view", "view": "main" }),
            json!({ "do": "state", "thing": keys["tom"], "asked": { "view": "main" } }),
            json!({ "do": "search", "words": "cook", "asked": { "view": "mission" } }),
            json!({ "do": "newest", "asked": { "view": "mission" } }),
        ] {
            let mut answer = both.ask(request);
            forget_views(&mut answer);
            answers.push(answer);
        }
        // Only the role itself tells it.
        let asked = json!({ "do": "connecting", "connects": [{ "to": main, "role": "recorded in view" }], "asked": { "view": "main" } });
        let found = both.ask(asked)["answers"][0]["datums"].as_array().unwrap().len();
        assert_eq!(
            found,
            1 + usize::from(view == Some("main")),
            "R1254: main itself, and what names it"
        );
        told.push(answers);
    }
    for (nth, answer) in told[0].iter().enumerate() {
        assert_eq!(&told[1][nth], answer, "R1254");
        assert_eq!(&told[2][nth], answer, "R1254");
    }
}

/// Takes out the view of each recording, and the name that is given for it.
fn forget_views(answer: &mut Value) {
    match answer {
        Value::Array(all) => all.iter_mut().for_each(forget_views),
        Value::Object(all) => {
            if all.contains_key("why") && all.contains_key("from") {
                all.shift_remove("view");
            }
            if let Some(Value::Object(names)) = all.get_mut("names") {
                names.retain(|_, name| *name != "main" && *name != "mission");
            }
            all.values_mut().for_each(forget_views);
        }
        _ => {}
    }
}

/// Each is noted once, whatever an entry connects twice.
#[test]
fn an_entry_that_names_one_thing_in_two_roles_is_recorded() {
    let (mut both, _, _, ada) = Both::two();
    let thing = both.say(&ada, Some("main"));
    for connects in [
        json!({ "set": thing, "member": thing }),
        json!({ "subject": thing, "field": thing, "value": thing }),
        json!({ "view": thing, "set": thing, "member": [thing, ada] }),
        json!({ "confirms": thing, "withdraws": thing }),
    ] {
        both.ask(json!({ "do": "capture", "by": ada, "datums": [{ "connects": connects }], "view": "main" }));
    }
}

#[test]
fn a_recording_read_as_a_datum_connects_its_view() {
    let (mut both, main, _, ada) = Both::two();
    both.say(&ada, Some("main"));
    let recording = both.last()["id"].clone();
    let got = both.ask(json!({ "do": "get", "ids": [recording] }));
    assert_eq!(
        got["datums"][0]["connects"]["recorded in view"],
        json!([main]),
        "R1250, R1254: {got}"
    );
    for store in &both.stores {
        let recording = store.last().unwrap().unwrap();
        let roles = store.roles(recording.view.unwrap()).unwrap();
        assert!(roles.contains(&v::RECORDED_IN), "{roles:?}");
    }
}

/// The withdrawal of a copy goes to where the copy was recorded: in no view.
#[test]
fn a_copy_and_its_withdrawal_are_recorded_in_no_view() {
    let folder = tempfile::tempdir().unwrap();
    let mut store = Sqlite::open(&folder.path().join("a.dna")).unwrap();
    let ask =
        |store: &mut Sqlite, request: Value| api::run(store, &serde_json::from_value(request).unwrap(), NOW).unwrap();
    let made = ask(
        &mut store,
        json!({ "do": "new-view", "name": "main", "by": "Ada", "include": ["Ada"] }),
    );
    let made = ask(
        &mut store,
        json!({ "do": "new-view", "name": "mission", "by": made["by"], "include": [made["by"]] }),
    );
    let by = store.last().unwrap().unwrap().by;
    let request = dna::copy::Request {
        place: folder.path().join("b.dna"),
        by,
        why: None,
    };
    let begun = store.begin_copy(&request, NOW).unwrap();
    assert_eq!(begun.recording.view, None, "store#R1200");
    let token = begun.token.clone();
    drop(begun);
    ask(
        &mut store,
        json!({ "do": "remove", "datum": made["view"], "by": made["by"], "view": "main" }),
    );
    store.settle_copy(&token, NOW).unwrap();
    assert_eq!(store.last().unwrap().unwrap().view, None, "store#R1200, copy#R711");
    assert_eq!(store.check().unwrap().problems, vec![]);
}
