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
fn a_capture_goes_to_the_view_that_it_names_and_else_is_refused_when_there_is_one() {
    let mut both = Both::new();
    let datums = json!([{ "key": "bo", "content": "Bo" }]);
    let bo = both.ask(json!({ "do": "capture", "by": "#bo", "datums": datums }))["ids"][0].clone();
    assert_eq!(
        both.last()["view"],
        Value::Null,
        "store#R1200 (8): there is no view yet"
    );
    let main = both.view("main", None);
    assert_eq!(both.last()["view"], json!(main), "store#R1213");
    let bo = bo.as_str().unwrap();
    let unnamed = json!({ "do": "capture", "by": bo, "datums": [{ "content": "a thing" }] });
    assert_eq!(
        both.refused(unnamed.clone()),
        "no-view",
        "store#R1214: also when it is the only one"
    );
    let mission = both.view("mission", Some(&main));
    assert_eq!(both.refused(unnamed.clone()), "no-view", "store#R1200 (7)");
    both.say(bo, Some("mission"));
    assert_eq!(both.last()["view"], json!(mission), "store#R1200 (3): by name");
    both.say(bo, Some(&main));
    assert_eq!(both.last()["view"], json!(main), "store#R1200 (3): by identity");
    let mut fixed = unnamed;
    fixed["fixed_view"] = json!("mission");
    both.ask(fixed.clone());
    assert_eq!(both.last()["view"], json!(mission), "store#R1200 (6)");
    fixed["view"] = json!("main");
    both.ask(fixed);
    assert_eq!(both.last()["view"], json!(main), "store#R1200 (3)");
}

/// store#R1277: nothing but erasures is recorded in the view of erasures, and nothing changes it.
#[test]
fn the_view_of_erasures_is_built_in_and_only_read() {
    let (mut both, main, _, ada) = Both::two();
    let thing = both.say(&ada, Some("main"));
    let own = "dna_log:erasures";
    let capture =
        |connects: Value| json!({ "do": "capture", "by": ada, "view": "main", "datums": [{ "connects": connects }] });
    let there = json!({ "do": "capture", "by": ada, "view": own, "datums": [{ "content": "x" }] });
    for asked in [
        there,
        capture(json!({ "view": own, "includes": thing })),
        capture(json!({ "replaces": own })),
        capture(json!({ "removes": own })),
        capture(json!({ "withdraws": own })),
        capture(json!({ "duplicate": own, "of": main })),
        json!({ "do": "change-view", "view": own, "by": ada, "include": [thing] }),
    ] {
        assert_eq!(both.refused(asked.clone()), "built-in-view", "store#R1277: {asked}");
    }
    for asked in [
        json!({ "do": "remove", "datum": own, "by": ada, "view": "main" }),
        json!({ "do": "erase", "datums": [own], "by": ada }),
    ] {
        both.refused(asked);
    }
    let listed = both.ask(json!({ "do": "views" }));
    assert_eq!(listed["views"].as_array().unwrap().len(), 2, "store#R1277: {listed}");
    let told = both.ask(json!({ "do": "view", "view": own }));
    assert_eq!(
        (&told["built_in"], &told["recording"]),
        (&json!(true), &Value::Null),
        "store#R33"
    );
}

/// store#R1278, capture#R1253: whatever view the request names, and also when the fixed one is none.
#[test]
fn an_erasure_is_recorded_and_seen_in_the_view_of_erasures() {
    let (mut both, main, _, ada) = Both::two();
    let own = both.ask(json!({ "do": "view", "view": "dna_log:erasures" }))["view"].clone();
    for named in [
        json!({}),
        json!({ "view": "main" }),
        json!({ "view": "dna_log:erasures" }),
        json!({ "fixed_view": "nothing" }),
    ] {
        let thing = both.say(&ada, Some("main"));
        let mut asked = json!({ "do": "erase", "datums": [thing], "by": ada, "what": "whole" });
        for (key, view) in named.as_object().unwrap() {
            asked[key] = view.clone();
        }
        let record = both.ask(asked)["record"].clone();
        assert_eq!(both.last()["view"], own, "{named}");
        let newest = |both: &mut Both, view: &str| {
            let told = both.ask(json!({ "do": "newest", "asked": { "view": view } }));
            told["datums"]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| one["id"].clone())
                .collect::<Vec<_>>()
        };
        let seen = newest(&mut both, "dna_log:erasures");
        assert!(
            seen.contains(&record) && !seen.contains(&thing),
            "store#R1278: {seen:?}"
        );
        assert!(!newest(&mut both, "main").contains(&record));
    }
    // A view can have it, and let it go.
    let change = |how: &str| json!({ "do": "change-view", "view": "main", "by": ada, how: ["dna_log:erasures"] });
    both.ask(change("include"));
    let told = both
        .ask(json!({ "do": "newest", "asked": { "view": main } }))
        .to_string();
    let record =
        both.ask(json!({ "do": "newest", "asked": { "view": "dna_log:erasures" } }))["datums"][0]["id"].clone();
    assert!(told.contains(record.as_str().unwrap()), "store#R1278");
    both.ask(change("exclude"));
    let told = both
        .ask(json!({ "do": "newest", "asked": { "view": main } }))
        .to_string();
    assert!(!told.contains(record.as_str().unwrap()), "store#R1278");
    both.refused(change("exclude"));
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
    let unnamed = json!({ "do": "capture", "by": ada, "datums": datums });
    assert_eq!(both.refused(unnamed.clone()), "no-view", "store#R1200 (7)");
    assert_eq!(both.ask(json!({ "do": "views" }))["views"][0]["id"], json!(main));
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

    // What replaced only a list never was a view, and neither was what only withdraws or removes one.
    let of_a_list = both.connect(&ada, json!({ "replaces": list }));
    let withdrawal = both.connect(&ada, json!({ "withdraws": second }));
    for wrong in [of_a_list, withdrawal] {
        let datums = json!([{ "content": "x" }]);
        let asked = json!({ "do": "capture", "by": ada, "datums": datums, "view": wrong });
        assert_eq!(both.refused(asked), "not-a-view", "R1252");
    }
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
    let datums = json!([
        { "key": "bo", "content": "Bo" },
        { "key": "second", "content": "second", "connects": { "replaces": mission } },
        { "connects": { "view": "#second", "includes": "#bo" } },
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

/// store#R1200 (4), R1213, R1274.
#[test]
fn a_capture_that_sets_up_a_view_is_recorded_in_it_and_sets_up_no_other() {
    let (mut both, _, mission, ada) = Both::two();
    let typed = |of: &str| json!({ "connects": { "typed": of, "type": "dna:view" } });
    let one = json!([{ "key": "a", "content": "a" }, typed("#a"), { "connects": { "view": "#a", "includes": ada } }]);
    let capture = json!({ "do": "capture", "by": ada, "datums": one });
    let mut named = capture.clone();
    named["view"] = json!(mission);
    assert_eq!(both.refused(named), "new-view-and-view", "store#R1274");
    let mut fixed = capture.clone();
    fixed["fixed_view"] = json!("mission");
    let made = both.ask(fixed);
    assert_eq!(both.last()["view"], made["keys"]["a"], "store#R1200 (4)");
    let two = json!([{ "key": "b", "content": "b" }, { "key": "c", "content": "c" }, typed("#b"), typed("#c")]);
    let two = json!({ "do": "capture", "by": ada, "datums": two });
    assert_eq!(both.refused(two), "several-views", "store#R1274");
    both.ask(json!({ "do": "change-view", "view": "main", "by": ada, "include": ["mission"] }));
    let main = both.ask(json!({ "do": "view", "view": "main", "only_identity": true }))["view"].clone();
    assert_eq!(both.last()["view"], main, "store#R1200 (5): the one that is changed");
    // The same goes for the first of all.
    let mut both = Both::new();
    let datums = json!([{ "key": "me", "content": "me" }, { "key": "a", "content": "a" }, typed("#a")]);
    let made = both.ask(json!({ "do": "capture", "by": "#me", "datums": datums }));
    assert_eq!(both.last()["view"], made["keys"]["a"], "store#R1213");
    let gone = json!({ "do": "new-view", "name": "b", "by": made["keys"]["me"], "view": "nothing" });
    assert_eq!(
        both.refused(gone),
        "not-a-view",
        "the view that it becomes a part of has to be there"
    );
}

/// store#R1275: only the capture that records a datum can make it a view.
#[test]
fn nothing_becomes_a_view_by_what_is_said_of_it_later() {
    let (mut both, _, _, ada) = Both::two();
    let thing = both.say(&ada, Some("main"));
    let typed = json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "connects": { "typed": thing, "type": "dna:view" } },
    ] });
    assert_eq!(both.refused(typed), "typed-as-view", "store#R1275");
    assert_eq!(both.refused(json!({ "do": "view", "view": thing })), "not-a-view");
}

/// Both stores find a view by its name alike, whatever was captured by hand (capture#R1252, ask#R1147).
#[test]
fn the_name_of_a_view_leads_to_the_first_one_that_has_it() {
    let (mut both, main, mission, ada) = Both::two();
    let mut by_hand = |content: Value| {
        let datums =
            json!([{ "key": "it", "content": content }, { "connects": { "typed": "#it", "type": "dna:view" } }]);
        both.ask(json!({ "do": "capture", "by": ada, "datums": datums }))["keys"]["it"].clone()
    };
    // The same name twice, a view whose name is a number, and one that has no name.
    let again = by_hand(json!("mission"));
    by_hand(json!(7));
    by_hand(Value::Null);
    for (name, view) in [
        ("main", Some(main.as_str())),
        ("mission", Some(&mission)),
        ("a thing", None),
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
    assert_eq!(both.last()["view"], again);
}

/// store#R18, ask#R1147: anybody removes a view and brings it back, whomever it includes.
#[test]
fn anybody_removes_a_view_and_brings_it_back() {
    let (mut both, main, mission, ada) = Both::two();
    let made = both.ask(json!({ "do": "capture", "by": ada, "datums": [
        { "key": "bare", "content": "bare" }, { "connects": { "typed": "#bare", "type": "dna:view" } },
    ] }));
    let bare = made["keys"]["bare"].as_str().unwrap().to_owned();
    let bo = both.ask(json!({ "do": "capture", "by": ada, "view": "main", "datums": [{ "content": "Bo" }] }));
    let bo = bo["ids"][0].clone();
    let inside = both.say(&ada, Some("bare"));
    let listed = |both: &mut Both| {
        let told = both.ask(json!({ "do": "views" }))["views"].clone();
        told.as_array()
            .unwrap()
            .iter()
            .map(|one| one["id"].clone())
            .collect::<Vec<_>>()
    };
    for view in [&bare, &mission] {
        let itself = json!({ "do": "remove", "datum": view, "by": bo, "fixed_view": view });
        assert_eq!(both.refused(itself), "view-in-use", "R1137");
        let removed = both.ask(json!({ "do": "remove", "datum": view, "by": bo }));
        assert_eq!(removed["taken_away"], json!([view]), "ask#R1147");
        assert_eq!(both.last()["view"], json!(view), "store#R1200 (5)");
        assert!(!listed(&mut both).contains(&json!(view)));
        assert_eq!(
            both.refused(json!({ "do": "remove", "datum": view, "by": ada })),
            "already-removed"
        );
        let told = both.ask(json!({ "do": "view", "view": view }));
        assert_eq!(told["removed_by"], json!([removed["removal"]]));
        let got = both.ask(json!({ "do": "get", "ids": [inside], "view": "main" }));
        assert_eq!(got["datums"][0]["recording"]["view"], json!(bare), "R1251: {got}");
        let back = json!({ "do": "remove", "datum": removed["removal"], "by": ada });
        assert_eq!(both.ask(back)["brought_back"], json!([view]));
        assert_eq!(both.last()["view"], json!(view), "store#R1200 (5)");
        assert_eq!(listed(&mut both), [json!(main), json!(mission), json!(bare)]);
    }
    // One that names a view is recorded there.
    both.ask(json!({ "do": "remove", "datum": mission, "by": bo, "view": "main" }));
    assert_eq!(both.last()["view"], json!(main), "store#R1200 (3)");
    // It is told before, and then nothing is recorded.
    let before = both.last();
    let only_tell = json!({ "do": "remove", "datum": bare, "by": ada, "view": "main", "only_tell": true });
    assert_eq!(
        both.ask(only_tell),
        json!({ "only_told": true, "removes": [bare], "names": { bare.clone(): "bare" } })
    );
    assert_eq!(both.last(), before);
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
    let note = both.say(&ada, Some("main"));
    both.ask(json!({ "do": "remove", "datum": mission, "by": ada, "view": "main" }));
    for (fixed, cause) in [("nothing", "not-a-view"), ("mission", "removed-view")] {
        let capture = json!({ "do": "capture", "datums": [{ "content": "x" }] });
        let mut request = capture;
        request["by"] = json!(ada);
        request["view"] = json!("main");
        request["fixed_view"] = json!(fixed);
        assert_eq!(both.refused(request.clone()), cause, "{request}");
    }
    // It says nothing of where an erasure is recorded (R1253).
    let erase = json!({ "do": "erase", "datums": [note], "by": ada, "view": "main", "fixed_view": "nothing" });
    assert_eq!(both.ask(erase)["erased"], json!([note]));
}

/// The datum that makes a view one is another than the view. It can be corrected, removed and erased, and the view stays one.
#[test]
fn a_view_stays_one_when_what_makes_it_a_view_is_gone() {
    let typing = |of: &str| json!({ "typed": of, "type": "dna:view" });
    let ways = |by: &str, typed: &str| {
        [
            json!({ "do": "remove", "datum": typed, "by": by, "view": "main" }),
            json!({ "do": "erase", "datums": [typed], "by": by }),
            json!({ "do": "erase", "datums": [typed], "what": "whole", "by": by }),
            json!({ "do": "capture", "by": by, "view": "main", "datums": [{ "connects": { "withdraws": typed } }] }),
            json!({ "do": "capture", "by": by, "view": "main", "datums": [{ "connects": { "replaces": typed } }] }),
        ]
    };
    for way in 0..5 {
        let mut both = Both::new();
        both.view("main", None);
        let ada = both.last()["by"].as_str().unwrap().to_owned();
        let made = both.ask(json!({ "do": "capture", "by": ada, "datums": [
            { "key": "crew", "content": "crew" }, { "key": "is", "connects": typing("#crew") },
        ] }));
        let [crew, is] = ["crew", "is"].map(|key| made["keys"][key].as_str().unwrap().to_owned());
        let request = ways(&ada, &is)[way].clone();
        both.ask(request.clone());
        both.takes(&ada, &crew);
        both.say(&ada, Some("crew"));
        assert_eq!(both.last()["view"], json!(crew), "by its name: {request}");
        both.ask(json!({ "do": "change-view", "view": "crew", "by": ada, "include": [ada] }));
        let told = both.ask(json!({ "do": "view", "view": crew }));
        assert_eq!(told["includes"][0]["datum"], json!(ada), "store#R1275: {request}");
        both.ask(json!({ "do": "newest", "asked": { "view": crew } }));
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
        json!({ "do": "change-view", "include": ["job"] }),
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

/// store#R12: what holds is the same in whichever view it was recorded, and what is seen is not.
#[test]
fn the_view_of_a_recording_changes_what_is_seen_and_not_what_holds() {
    let (mut both, main, mission, ada) = Both::two();
    let datums = json!([
        { "key": "tom", "content": "Tom" },
        { "key": "job", "content": "job" },
        { "key": "is", "content": "cook", "connects": { "subject": "#tom", "field": "#job" } },
    ]);
    let keys = both.ask(json!({ "do": "capture", "by": ada, "datums": datums, "view": "main" }))["keys"].clone();
    let state =
        |view: &str| json!({ "do": "state", "thing": keys["tom"], "field": keys["job"], "asked": { "view": view } });
    let search = |view: &str| json!({ "do": "search", "words": "cook", "asked": { "view": view } });
    let found = |told: &Value| told["answers"][0]["datums"].as_array().unwrap().len();
    let told = both.ask(search("main"));
    assert_eq!(found(&told), 1, "{told}");
    let told = both.ask(search("mission"));
    assert_eq!(found(&told), 0, "{told}");
    // Named by its identity it counts as in the view, and the answer says that it is not.
    let told = both.ask(state("mission"));
    assert_eq!(told["state"][0]["facts"][0]["id"], keys["is"], "{told}");
    assert!(
        told["not_in_view"].as_array().unwrap().contains(&keys["tom"]),
        "store#R12: {told}"
    );
    assert_eq!(both.ask(state("main"))["not_in_view"], Value::Null);
    // What another view says ends it in both.
    let new = json!([{ "key": "new", "content": "nurse", "connects": {
        "subject": keys["tom"], "field": keys["job"], "replaces": keys["is"],
    } }]);
    let new = both.ask(json!({ "do": "capture", "by": ada, "datums": new, "view": "mission" }))["keys"]["new"].clone();
    for view in ["main", "mission"] {
        assert_eq!(
            both.ask(state(view))["state"][0]["facts"][0]["id"],
            new,
            "store#R12: {view}"
        );
    }
    // Only the role itself tells where it was recorded.
    let asked = json!({ "do": "connecting", "connects": [{ "to": mission, "role": "recorded in" }], "asked": { "view": "mission" } });
    let told = both.ask(asked);
    assert_eq!(
        told["answers"][0]["datums"].as_array().unwrap().len(),
        2,
        "R1254: itself, and the nurse. {told} {main}"
    );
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
        got["datums"][0]["connects"]["recorded in"],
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
