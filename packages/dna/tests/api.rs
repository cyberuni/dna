//! Requests as a caller writes them.

mod in_use;

use dna::ask::Network;
use dna::{api, memory::Memory};
use serde_json::{json, Value};

const NOW: i64 = 1_800_000_000_000_000;

fn ask(store: &mut Memory, request: Value) -> Result<Value, String> {
    let request = in_use::in_the_only_view(store, request, NOW);
    let request: api::Request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    api::run(store, &request, NOW).map_err(|failure| failure.cause.into())
}

fn ok(store: &mut Memory, request: Value) -> Value {
    ask(store, request.clone()).unwrap_or_else(|failure| panic!("{failure}: {request}"))
}

#[test]
fn a_question_that_names_what_is_not_held_is_refused() {
    let store = &mut Memory::default();
    let new_view = ok(
        store,
        json!({ "do": "new-view", "name": "work", "by": "me", "include": ["me"] }),
    );
    let me = new_view["by"].clone();
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [{ "key": "ann", "content": "Ann" }, { "key": "set" }] }),
    );
    let (ann, set) = (&made["keys"]["ann"], &made["keys"]["set"]);
    let mark = me.as_str().unwrap().split('/').next().unwrap().to_owned();
    let no = json!(format!("{mark}/9999"));
    let asked = json!({ "view": "work" });
    let with = |part: &str, value: Value| {
        let mut asked = asked.clone();
        asked[part] = value;
        asked
    };
    let questions = [
        json!({ "do": "state", "thing": no, "asked": asked }),
        json!({ "do": "state", "thing": ann, "field": no, "asked": asked }),
        json!({ "do": "state", "thing": ann, "asked": with("only", json!([me, no])) }),
        json!({ "do": "state", "thing": ann, "asked": with("scopes", json!([no])) }),
        json!({ "do": "state", "thing": ann, "asked": with("at", no.clone()) }),
        json!({ "do": "state", "thing": ann, "asked": with("recorded_by", no.clone()) }),
        json!({ "do": "alias", "alias": "x", "asked": with("only", no.clone()) }),
        json!({ "do": "members", "set": no, "asked": asked }),
        json!({ "do": "members", "set": set, "fields": ["dna:text", no], "asked": asked }),
        json!({ "do": "members", "set": set, "without": [{ "role": no }], "asked": asked }),
        json!({ "do": "connecting", "connects": [{ "to": no }], "asked": asked }),
        json!({ "do": "connecting", "connects": [{ "to": ann, "role": no }], "asked": asked }),
        json!({ "do": "steps", "from": no, "ways": [{ "role": "member" }], "asked": asked }),
        json!({ "do": "steps", "from": ann, "ways": [{ "role": no }], "asked": asked }),
        json!({ "do": "steps", "from": ann, "ways": [{ "field": no }], "asked": asked }),
        json!({ "do": "steps", "from": ann, "ways": [{ "pair": ["member", no] }], "asked": asked }),
        json!({ "do": "timeline", "scope": no, "asked": asked }),
        json!({ "do": "derived", "from": [no], "asked": asked }),
        json!({ "do": "state", "thing": ann, "asked": { "view": "work", "scopes": [], "at": no } }),
        json!({ "do": "members", "set": no, "part": {}, "asked": with("scopes", json!([])) }),
        json!({ "do": "connecting", "connects": [{ "to": no }], "part": {}, "asked": with("scopes", json!([])) }),
    ];
    for question in questions {
        let request: api::Request = serde_json::from_value(question.clone()).expect("a question");
        let refused = api::run(store, &request, NOW).expect_err(&question.to_string());
        assert_eq!(refused.cause, "not-held", "R222: {question}");
        assert!(
            refused.message.contains(no.as_str().unwrap()),
            "R222: {}",
            refused.message
        );
    }
    let unless = json!([{ "do": "connecting", "connects": [{ "to": no }], "asked": with("scopes", json!([])) }]);
    let capture = json!({ "do": "capture", "by": me, "datums": [{ "content": "x" }], "unless": unless });
    assert_eq!(ask(store, capture), Err("not-held".into()), "R222");
    // Somebody who came later was not held at an earlier moment either.
    let later = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [{ "key": "bob", "content": "Bob" }] }),
    );
    let mut past = with("only", later["keys"]["bob"].clone());
    let question = |asked: &Value| json!({ "do": "state", "thing": ann, "asked": asked });
    ok(store, question(&past));
    past["recorded_by"] = made["point"].clone();
    assert_eq!(ask(store, question(&past)), Err("not-held".into()), "R222");
}

#[test]
fn a_thread_from_start_to_erasure() {
    let store = &mut Memory::default();
    let new_view = ok(
        store,
        json!({ "do": "new-view", "name": "chat", "by": "council", "include": ["council"] }),
    );
    let me = new_view["by"].clone();
    let post = json!({ "do": "capture", "by": me, "datums": [
        { "key": "thread", "content": "launch" },
        { "key": "text", "content": "text" },
        { "key": "message" },
        { "key": "says", "content": "shall we?", "connects": { "subject": "#message", "field": "#text" } },
        { "content": 1, "connects": { "member": "#message", "set": "#thread" } },
    ]});
    let posted = ok(store, post);
    let key = |key: &str| posted["keys"][key].clone();
    let thread = json!({ "do": "members", "set": key("thread"), "fields": [key("text")], "asked": { "view": "chat" } });
    let said = |answer: &Value| answer["sets"][0]["members"][0]["state"][0]["facts"][0]["content"].clone();
    let answer = ok(store, thread.clone());
    assert_eq!(said(&answer), "shall we?");
    assert_eq!(answer["sets"][0]["members"][0]["id"], key("message"));
    assert_eq!(answer["names"][me.as_str().unwrap()], "council");
    let fact = &answer["sets"][0]["members"][0]["state"][0]["facts"][0];
    assert_eq!(fact["source"], me, "R282");

    let edit = json!({ "do": "edit", "fact": key("says"), "content": "Shall we?", "by": me, "view": "chat" });
    assert_eq!(ask(store, edit.clone()), Err("which-meaning".into()));
    let mut edit = edit;
    edit["meaning"] = "recorded-wrongly".into();
    let edited = ok(store, edit);
    assert_eq!(said(&ok(store, thread.clone())), "Shall we?");
    let mut before = thread.clone();
    before["asked"]["recorded_by"] = posted["point"].clone();
    assert_eq!(said(&ok(store, before)), "shall we?");

    ok(store, json!({ "do": "erase", "datums": [edited["fact"]], "by": me }));
    let after = ok(store, thread);
    assert_eq!(after["sets"][0]["members"][0]["state"][0]["facts"][0]["gone"], "erased");
    let changes = ok(store, json!({ "do": "changes", "after": posted["point"] }));
    let kinds: Vec<_> = changes["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|change| change["kind"].clone())
        .collect();
    assert_eq!(kinds, ["captured", "erased"]);
    let none = ok(store, json!({ "do": "changes", "after": changes["point"] }));
    assert_eq!((&none["changes"], &none["point"]), (&json!([]), &changes["point"]));
}

#[test]
fn content_is_kept_exactly() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let all = [
        json!(""),
        json!(null),
        json!(0),
        json!(1.0),
        json!(-1.5),
        json!(true),
        json!(i64::MIN),
        json!("memory/1"),
    ];
    for content in all {
        let id = ok(
            store,
            json!({ "do": "capture", "by": me, "datums": [{ "content": content }] }),
        )["ids"][0]
            .clone();
        let datum = ok(store, json!({ "do": "get", "ids": [id] }))["datums"][0].clone();
        assert_eq!(datum["content"].to_string(), content.to_string());
    }
    let too_large = json!({ "do": "capture", "by": me, "datums": [{ "content": u64::MAX }] });
    assert_eq!(ask(store, too_large), Err("not-content".into()));
}

#[test]
fn each_refusal_has_its_own_cause() {
    // R14, R15, R16, R23, R25.
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let one = json!([{ "content": 1 }]);
    for (request, cause) in [
        (json!({ "do": "capture", "by": me, "datums": [] }), "no-datum"),
        (json!({ "do": "capture", "datums": one }), "no-author"),
        (
            json!({ "do": "capture", "by": "memory/9999", "datums": one }),
            "missing",
        ),
        (
            json!({ "do": "capture", "by": "other/1", "datums": one }),
            "another-store",
        ),
        (json!({ "do": "capture", "by": "me", "datums": one }), "not-an-identity"),
        (json!({ "do": "capture", "by": "#who", "datums": one }), "no-such-key"),
        (json!({ "do": "state", "thing": me }), "no-view"),
        (
            json!({ "do": "state", "thing": me, "asked": { "view": "y" } }),
            "not-a-view",
        ),
        (
            json!({ "do": "state", "thing": "memory/9999", "asked": { "view": "x" } }),
            "not-held",
        ),
        (
            json!({ "do": "state", "thing": me, "asked": { "view": "x", "recorded_by": "9000" } }),
            "later-than-now",
        ),
        (
            json!({ "do": "new-view", "name": "x", "by": me, "include": [me] }),
            "name-in-use",
        ),
        (json!({ "do": "new-view", "name": "z", "include": [me] }), "no-author"),
        (
            json!({ "do": "new-view", "name": "z", "by": "memory/9999", "include": [me] }),
            "missing",
        ),
        (
            json!({ "do": "new-view", "name": "z", "by": me, "include": ["other/1"] }),
            "another-store",
        ),
        (json!({ "do": "drop", "by": me, "view": "x" }), "nothing-may-drop"),
        (
            json!({ "do": "erase", "by": me, "datums": ["dna:subject"] }),
            "not-allowed",
        ),
    ] {
        assert_eq!(ask(store, request.clone()), Err(cause.into()), "{request}");
    }
    let misspelled = json!({ "do": "state", "thing": me, "asked": { "instnace": "x" } });
    assert!(
        ask(store, misspelled).unwrap_err().contains("instnace"),
        "a misspelled setting is never ignored"
    );
}

#[test]
fn a_long_thread_is_read_in_parts_from_its_end() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let mut datums = vec![
        json!({ "key": "thread" }),
        json!({ "content": "launch", "connects": { "subject": "#thread", "field": "dna:name" } }),
    ];
    for at in 0..7 {
        datums.push(json!({ "key": format!("m{at}") }));
        datums.push(
            json!({ "content": format!("text {at}"), "connects": { "subject": format!("#m{at}"), "field": "dna:text" } }),
        );
        datums.push(json!({ "content": at, "connects": { "member": format!("#m{at}"), "set": "#thread" } }));
    }
    let made = ok(store, json!({ "do": "capture", "by": me, "datums": datums }));
    let thread = made["keys"]["thread"].clone();
    let ask = |from: &str| {
        json!({ "do": "members", "set": thread, "fields": ["dna:text"],
        "part": { "from": from, "most": 3 }, "asked": { "view": "x" } })
    };
    let texts = |answer: &Value| -> Vec<String> {
        let members = answer["sets"][0]["members"].as_array().unwrap().iter();
        members
            .map(|member| member["state"][0]["facts"][0]["content"].as_str().unwrap().into())
            .collect()
    };
    let last = ok(store, ask("last"));
    assert_eq!(texts(&last), ["text 6", "text 5", "text 4"]);
    let next = last["sets"][0]["next"].as_str().unwrap().to_owned();
    let middle = ok(store, ask(&next));
    assert_eq!(texts(&middle), ["text 3", "text 2", "text 1"]);
    let first = ok(store, ask(middle["sets"][0]["next"].as_str().unwrap()));
    assert_eq!(
        (texts(&first), &first["sets"][0]["more"]),
        (vec!["text 0".into()], &json!(false))
    );

    // R274: a part goes on only from its own question.
    let mut other = ask(&next);
    other["asked"]["only"] = "every".into();
    assert_eq!(ask_cause(store, other), "another-question");
    let mut other = ask(&next);
    other["set"] = me.clone();
    assert_eq!(ask_cause(store, other), "another-question");
    assert_eq!(ask_cause(store, ask("e...1.1.1")), "another-question");
    assert_eq!(ask_cause(store, ask("rubbish")), "another-question");

    let connecting = json!({ "do": "connecting", "connects": [{ "to": thread, "role": "set" }],
        "part": { "from": "last", "most": 2 }, "asked": { "view": "x" } });
    let answer = ok(store, connecting);
    assert_eq!(answer["answers"][0]["datums"].as_array().unwrap().len(), 2);
    assert_eq!(answer["names"][thread.as_str().unwrap()], "launch", "a name is a fact");
    let next = &answer["answers"][0]["next"];
    let going_on = |role: &str, corrected_too: bool| {
        json!({ "do": "connecting", "connects": [{ "to": thread, "role": role }], "corrected_too": corrected_too,
            "part": { "from": next, "most": 2 }, "asked": { "view": "x" } })
    };
    ok(store, going_on("set", false));
    assert_eq!(ask_cause(store, going_on("subject", false)), "another-question", "R274");
    assert_eq!(ask_cause(store, going_on("set", true)), "another-question", "R274");
}

/// A word can be in a list too, and can be where a part ends.
#[test]
fn a_part_goes_on_after_a_word() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let words = ["dna:starts_at", "dna:subject", "dna:newest_from_its_owner"];
    let mut datums = vec![json!({ "key": "set" })];
    for (at, word) in words.iter().enumerate() {
        datums.push(json!({ "content": at, "connects": { "member": word, "set": "#set", "claimed_in": "dna:type" } }));
    }
    let set = ok(store, json!({ "do": "capture", "by": me, "datums": datums }))["keys"]["set"].clone();
    let (mut read, mut from) = (vec![], json!("first"));
    while !from.is_null() {
        let answer = ok(
            store,
            json!({ "do": "members", "set": set, "part": { "from": from, "most": 1 },
                "asked": { "view": "x", "scopes": ["dna:type"] } }),
        );
        read.push(answer["sets"][0]["members"][0]["id"].clone());
        from = answer["sets"][0]["next"].clone();
    }
    assert_eq!(read, words, "R274");
}

fn ask_cause(store: &mut Memory, request: Value) -> String {
    ask(store, request).unwrap_err()
}

#[test]
fn an_unknown_part_of_a_connection_is_named() {
    let store = &mut Memory::default();
    let why = |store: &mut Memory, to: Value| {
        let datums = json!([{ "connects": { "subject": to } }]);
        ask_cause(store, json!({ "do": "capture", "by": "me", "datums": datums }))
    };
    let expected = "expected a string or a list of strings, in `connects`, for the role `subject`";
    for to in [json!({ "idd": "a/1" }), json!(["a/1", { "idd": "a/1" }])] {
        assert_eq!(why(store, to), format!("unknown field `idd`, {expected}"), "R557");
    }
    let number = why(store, json!(5));
    assert!(number.starts_with("invalid type: integer `5`"), "{number}");
    assert!(number.ends_with("for the role `subject`"), "{number}");
    let broken = json!({ "do": "state", "thing": "a/1", "asked": { "only": { "but": "a/1" } } });
    assert!(ask_cause(store, broken).starts_with("unknown field `but`"), "R557");
}

#[test]
fn the_newest_changes_come_first() {
    let store = &mut Memory::default();
    assert_eq!(
        ok(store, json!({ "do": "recent" })),
        json!({ "changes": [], "point": null, "more": false, "names": {} })
    );
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    for at in 0..3 {
        ok(
            store,
            json!({ "do": "capture", "by": me, "datums": [{ "content": at }] }),
        );
    }
    let said = |answer: &Value| -> Vec<Value> {
        answer["changes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|change| change["datums"][0]["content"].clone())
            .collect()
    };
    let newest = ok(store, json!({ "do": "recent", "most": 2 }));
    assert_eq!(
        (said(&newest), &newest["more"]),
        (vec![json!(2), json!(1)], &json!(true))
    );
    let rest = ok(store, json!({ "do": "recent", "most": 2, "before": newest["point"] }));
    assert_eq!((said(&rest)[0].clone(), &rest["more"]), (json!(0), &json!(false)));
    assert_eq!(
        ask(store, json!({ "do": "recent", "before": "memory/1" })),
        Err("not-held".into()),
        "R319"
    );
}

#[test]
fn a_post_comes_last_and_threads_come_newest_first() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [{ "key": "a" }, { "key": "b" }, { "key": "old" },
        { "content": 41.5, "connects": { "member": "#old", "set": "#a" } }] }),
    );
    let (a, b) = (made["keys"]["a"].clone(), made["keys"]["b"].clone());
    let first = ok(
        store,
        json!({ "do": "post", "thread": a, "text": "do it", "by": me, "direction": true }),
    );
    ok(store, json!({ "do": "post", "thread": b, "text": "hello", "by": me }));
    let listed = |store: &mut Memory| -> Vec<Value> {
        let answer = ok(store, json!({ "do": "threads", "asked": { "view": "x" } }));
        answer["answers"][0]["threads"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["id"].clone())
            .collect()
    };
    assert_eq!(listed(store), [b.clone(), a.clone()]);
    // Who posted does not matter, so the thread of this new person comes first.
    let guest = ok(
        store,
        json!({ "do": "post", "thread": a, "text": "hi", "by": "guest", "answers": first["message"] }),
    );
    assert_ne!(guest["by"], me);
    assert_eq!(listed(store), [a.clone(), b]);

    let read = |only: Value| json!({ "do": "members", "set": a, "fields": ["dna:text"], "asked": { "view": "x", "only": only } });
    let all = ok(store, read("every".into()));
    let members = all["sets"][0]["members"].as_array().unwrap();
    assert_eq!(
        (&members[1]["id"], &members[2]["id"]),
        (&first["message"], &guest["message"])
    );
    assert_eq!(
        (&members[1]["types"], &members[2]["types"]),
        (&json!(["dna:direction"]), &json!([]))
    );
    assert_eq!(members[1]["state"][0]["facts"][0]["content"], "do it");

    assert_eq!(
        ask_cause(store, json!({ "do": "post", "thread": a, "text": " ", "by": me })),
        "no-text"
    );
    assert_eq!(
        ask_cause(store, json!({ "do": "post", "thread": a, "text": "x" })),
        "no-author"
    );
    assert_eq!(
        ask_cause(
            store,
            json!({ "do": "post", "thread": a, "text": "x", "by": "memory/99999" })
        ),
        "missing"
    );
}

#[test]
fn members_come_with_the_state_of_the_fields_asked_for() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let datums = json!([
        { "key": "cast" }, { "key": "story" }, { "key": "ann" }, { "key": "ben" }, { "key": "age", "content": "age" },
        { "content": "Ann", "connects": { "subject": "#ann", "field": "dna:name" } },
        { "content": 30, "connects": { "subject": "#ann", "field": "#age", "claimed_in": "#story" } },
        { "content": 1, "connects": { "member": "#ann", "set": "#cast" } },
        { "content": 2, "connects": { "member": "#ben", "set": "#cast" } },
        { "content": 1, "connects": { "member": "#ann", "set": "#cast", "claimed_in": "#story" } },
    ]);
    let keys = ok(store, json!({ "do": "capture", "by": me, "datums": datums }))["keys"].clone();
    let (age, story) = (&keys["age"], &keys["story"]);
    let asked = json!({ "view": "x", "scopes": [null, story] });
    let mut members = json!({ "do": "members", "set": keys["cast"], "fields": ["dna:name", age], "asked": asked });
    let whole = ok(store, members.clone());
    members["part"] = json!({ "from": "first", "most": 9 });
    let part = ok(store, members);
    let mut seen = vec![];
    for sets in [&whole["sets"], &part["sets"]] {
        for set in sets.as_array().unwrap() {
            for member in set["members"].as_array().unwrap() {
                for (at, field) in [&json!("dna:name"), age].into_iter().enumerate() {
                    let state = json!({ "do": "state", "thing": member["id"], "field": field,
                        "asked": { "view": "x", "scopes": [set["scope"]] } });
                    let state = &ok(store, state)["state"][0];
                    assert_eq!(&member["state"][at], state, "R278");
                    seen.push(state["facts"].as_array().unwrap().len());
                }
            }
        }
    }
    // Ann, Ben, and Ann in the story: a name and an age each. Whole, then as a part.
    assert_eq!(seen, [[1, 0, 0, 0, 0, 1], [1, 0, 0, 0, 0, 1]].concat(), "R278");
}

#[test]
fn a_question_with_no_number_has_a_stated_one() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let mut datums = vec![json!({ "key": "set" })];
    for at in 0..1001 {
        datums.push(json!({ "key": format!("m{at}") }));
        datums.push(json!({ "content": at, "connects": { "member": format!("#m{at}"), "set": "#set" } }));
    }
    let made = ok(store, json!({ "do": "capture", "by": me, "datums": datums }));
    let set = &made["keys"]["set"];
    let asked = json!({ "view": "x" });
    let count = |list: &Value| list.as_array().unwrap().len();
    let members = ok(store, json!({ "do": "members", "set": set, "asked": asked }));
    assert_eq!(count(&members["sets"][0]["members"]), 1001, "R280");
    let part = ok(
        store,
        json!({ "do": "members", "set": set, "part": {}, "asked": asked }),
    );
    let part = &part["sets"][0];
    assert_eq!((count(&part["members"]), &part["more"]), (100, &json!(true)), "R285");
    let to = json!([{ "to": set, "role": "set" }]);
    let all = ok(store, json!({ "do": "connecting", "connects": to, "asked": asked }));
    assert_eq!(count(&all["answers"][0]["datums"]), 1001, "R280");
    let part = ok(
        store,
        json!({ "do": "connecting", "connects": to, "part": {}, "asked": asked }),
    );
    let part = &part["answers"][0];
    assert_eq!((count(&part["datums"]), &part["more"]), (100, &json!(true)), "R285");
    let ways = json!([{ "pair": ["set", "member"] }]);
    let steps = ok(
        store,
        json!({ "do": "steps", "from": set, "ways": ways, "asked": asked }),
    );
    let steps = &steps["answers"][0];
    assert_eq!((count(&steps["reached"]), &steps["more"]), (1000, &json!(true)), "R283");
    let first = |answer: &Value| answer["sets"][0]["members"][0]["id"].clone();
    let from = json!({ "do": "members", "set": set, "part": { "most": 1 }, "asked": asked });
    assert_eq!(first(&ok(store, from)), made["keys"]["m0"], "R285: from the first");
    let both = json!({ "view": "x", "scopes": [set, null] });
    let steps = json!({ "do": "steps", "from": set, "ways": ways, "most": 5, "asked": both });
    let steps = ok(store, steps);
    let reached = |at: usize| count(&steps["answers"][at]["reached"]);
    assert_eq!((reached(0), reached(1)), (0, 5), "R266: for each scope");
}

/// A store with a message in a thread, whose words were corrected once, and what others attached to it.
fn a_message(store: &mut Memory) -> (Value, Value, Value) {
    let new_view = json!({ "do": "new-view", "name": "chat", "by": "me", "include": ["me"] });
    let me = ok(store, new_view)["by"].clone();
    let thread = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [{ "content": "launch" }, { "content": "other" }] }),
    );
    let post = json!({ "do": "post", "thread": thread["ids"][0], "by": me, "text": "the key is 1234" });
    (me, thread["ids"][1].clone(), ok(store, post)["message"].clone())
}

fn the_text(store: &mut Memory, message: &Value) -> Value {
    let state = json!({ "do": "state", "thing": message, "field": "dna:text", "asked": { "view": "chat" } });
    ok(store, state)["state"][0]["facts"][0].clone()
}

#[test]
fn an_erasure_says_what_still_holds_content() {
    // R404, R432.
    let store = &mut Memory::default();
    let (me, other, message) = a_message(store);
    let words = the_text(store, &message)["id"].clone();
    let note = json!({ "do": "capture", "by": other, "datums": [{ "content": "a note", "connects": { "derived_from": message } }] });
    let note = ok(store, note)["ids"][0].clone();
    let erase = json!({ "do": "erase", "datums": [message], "by": me });
    let left = json!([
        { "id": words, "what": "fact", "alias": null, "role": "subject", "field": "dna:text", "by": me, "also_about": [] },
        { "id": note, "what": "links", "alias": null, "role": "derived_from", "field": null, "by": other, "also_about": [] },
    ]);
    // Neither the place in the thread nor a recording is named. Asked again, the answer is the same.
    for _ in 0..2 {
        let answer = ok(store, erase.clone());
        assert_eq!((&answer["left"], &answer["more_left"]), (&left, &json!(false)), "R432");
    }
    assert_eq!(the_text(store, &message)["content"], "the key is 1234", "R404");
}

#[test]
fn an_erasure_takes_the_facts_of_the_named_fields_along() {
    // R431.
    let store = &mut Memory::default();
    let (me, _, message) = a_message(store);
    let first = the_text(store, &message)["id"].clone();
    let edit = json!({
        "do": "edit", "fact": first, "content": "the key is gone", "by": me, "view": "chat", "meaning": "recorded-wrongly",
    });
    let second = ok(store, edit)["fact"].clone();
    let name = json!({ "do": "capture", "by": me, "datums": [{ "content": "kept", "connects": { "subject": message, "field": "dna:name" } }] });
    let name = ok(store, name)["ids"][0].clone();
    let answer = ok(
        store,
        json!({ "do": "erase", "datums": [message], "fields": ["dna:text"], "by": me }),
    );
    assert_eq!(answer["erased"], json!([message, first, second]), "every version");
    assert_eq!(
        answer["left"],
        json!([{ "id": name, "what": "fact", "alias": null, "role": "subject", "field": "dna:name", "by": me, "also_about": [] }])
    );
    let held = ok(store, json!({ "do": "get", "ids": [first, second, name] }));
    let gone = |at: usize| held["datums"][at]["gone"].clone();
    assert_eq!(
        (gone(0), gone(1), gone(2)),
        (json!("erased"), json!("erased"), json!(null))
    );
}

#[test]
fn an_erasure_through_a_field_takes_what_anybody_said_and_leaves_what_is_about_something_else() {
    // R431, R432.
    let store = &mut Memory::default();
    let (me, other, _) = a_message(store);
    let mine = ok(
        store,
        json!({ "do": "capture", "by": other, "datums": [{ "key": "it", "content": "x" }, { "content": "said by me", "connects": { "subject": "#it", "field": "dna:text" } }] }),
    );
    let theirs = json!({ "do": "capture", "by": me, "datums": [{ "content": "said by another", "connects": { "subject": mine["ids"][0], "field": "dna:text" } }] });
    let theirs = ok(store, theirs);
    let about_both = json!({ "do": "capture", "by": other, "datums": [{ "content": "of both", "connects": { "subject": [mine["ids"][0], me], "field": "dna:text" } }] });
    let about_both = ok(store, about_both);
    let erase = json!({ "do": "erase", "datums": [mine["ids"][0]], "fields": ["dna:text"], "by": other });
    let answer = ok(store, erase.clone());
    assert_eq!(
        answer["erased"],
        json!([mine["ids"][0], mine["ids"][1], theirs["ids"][0]]),
        "whoever said it"
    );
    let left = json!([{ "id": about_both["ids"][0], "what": "fact", "alias": null, "role": "subject", "field": "dna:text", "by": other, "also_about": [me] }]);
    assert_eq!(answer["left"], left, "it is about something else too, so it stays");
    let mut misspelled = erase;
    misspelled["fields"] = json!(["memory/99999"]);
    assert_eq!(ask(store, misspelled), Err("not-held".into()));
}

#[test]
fn an_erasure_names_no_more_than_a_hundred() {
    // R432.
    for (count, more) in [(100, false), (101, true)] {
        let store = &mut Memory::default();
        let (me, _, message) = a_message(store);
        ok(
            store,
            json!({ "do": "erase", "datums": [message], "fields": ["dna:text"], "by": me }),
        );
        let notes: Vec<_> = (0..count)
            .map(|at| json!({ "content": at, "connects": { "part": message } }))
            .collect();
        ok(store, json!({ "do": "capture", "by": me, "datums": notes }));
        let answer = ok(store, json!({ "do": "erase", "datums": [message], "by": me }));
        assert_eq!(answer["left"].as_array().unwrap().len(), 100);
        assert_eq!(answer["more_left"], json!(more), "{count}");
    }
}

#[test]
fn what_was_left_can_be_erased_by_asking_again_with_the_field() {
    // R413, R431: also a fact about a fact stays, and a fact with a value is named.
    let store = &mut Memory::default();
    let (me, other, message) = a_message(store);
    let words = the_text(store, &message)["id"].clone();
    let more = json!({ "do": "capture", "by": me, "datums": [
        { "content": "in French", "connects": { "subject": words, "field": "dna:text" } },
        { "connects": { "subject": message, "field": "dna:name", "value": other } },
    ]});
    let more = ok(store, more)["ids"].clone();
    ok(store, json!({ "do": "erase", "datums": [message], "by": me }));
    let again = json!({ "do": "erase", "datums": [message], "fields": ["dna:text"], "by": me });
    let answer = ok(store, again);
    assert_eq!(
        (&answer["already_erased"], &answer["erased"]),
        (&json!([message]), &json!([words]))
    );
    let left = json!([
        { "id": more[0], "what": "fact", "alias": null, "role": "subject", "field": "dna:text", "by": me, "also_about": [] },
        { "id": more[1], "what": "fact", "alias": null, "role": "subject", "field": "dna:name", "by": me, "also_about": [] },
    ]);
    assert_eq!(answer["left"], left);
}

#[test]
fn an_erasure_looks_at_ten_thousand_attached_datums() {
    // R432. The recording of the message is one of those that connect it, and so is its place.
    let store = &mut Memory::default();
    let (me, _, message) = a_message(store);
    let erase = json!({ "do": "erase", "datums": [message], "fields": ["dna:text"], "by": me });
    let attach = |count: usize| {
        let empty: Vec<_> = (0..count).map(|_| json!({ "connects": { "part": message } })).collect();
        json!({ "do": "capture", "by": me, "datums": empty })
    };
    ok(store, attach(9_900));
    assert_eq!(ok(store, erase.clone())["more_left"], json!(false));
    ok(store, attach(200));
    assert_eq!(ok(store, erase)["more_left"], json!(true));
}

fn refused(store: &mut Memory, request: Value) -> Value {
    let request: api::Request = serde_json::from_value(request).unwrap();
    serde_json::to_value(api::run(store, &request, NOW).unwrap_err()).unwrap()
}

#[test]
fn a_capture_is_refused_when_a_question_finds_something() {
    // R131, R132, R134.
    let store = &mut Memory::default();
    let (me, _, message) = a_message(store);
    let words = the_text(store, &message)["id"].clone();
    let asked = json!({ "view": "chat" });
    let first = json!({ "do": "capture", "view": "chat", "by": me, "datums": [
        { "key": "it" },
        { "key": "alias", "content": "job:1" },
        { "connects": { "alias": "#alias", "of": "#it" } },
        { "content": "me", "connects": { "subject": "#it", "field": "dna:name" } },
        { "connects": { "answers": message } },
    ], "unless": [{ "do": "alias", "alias": "job:1", "asked": asked }] });
    // Its own alias does not stand in its way.
    let held = ok(store, first.clone())["ids"].clone();
    let again = refused(store, first);
    assert_eq!(
        (&again["cause"], &again["question"]),
        (&json!("already-there"), &json!(0))
    );
    assert_eq!(
        again["found"],
        json!([held[0]]),
        "sent again, it leads to the first one"
    );

    let before = ok(store, json!({ "do": "about" }))["last"].clone();
    let nothing = json!({ "do": "alias", "alias": "job:2", "asked": asked });
    for (question, found) in [
        (
            json!({ "do": "state", "thing": held[0], "field": "dna:name", "asked": asked }),
            held[3].clone(),
        ),
        (json!({ "do": "state", "thing": message, "asked": asked }), words),
        (
            json!({ "do": "connecting", "connects": [{ "to": message, "role": "answers" }], "asked": asked }),
            held[4].clone(),
        ),
    ] {
        let capture = json!({ "do": "capture", "view": "chat", "by": me, "datums": [{ "content": 1 }], "unless": [nothing, question] });
        let answer = refused(store, capture);
        assert_eq!(
            (&answer["question"], &answer["found"]),
            (&json!(1), &json!([found])),
            "{answer}"
        );
    }
    assert_eq!(
        ok(store, json!({ "do": "about" }))["last"],
        before,
        "nothing was captured"
    );
}

#[test]
fn a_question_that_must_find_nothing_is_refused_when_it_cannot_say_so() {
    // R131, R135, R136.
    let store = &mut Memory::default();
    let (me, other, message) = a_message(store);
    let set = json!({ "do": "new-view", "name": "sums", "by": me, "include": [me], "reads": { "dna:name": "sum" } });
    ok(store, set);
    let fact = |by: &Value, view: &str, more: Value| {
        let mut connects = json!({ "subject": message, "field": "dna:name" });
        connects
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        json!({ "do": "capture", "by": by, "view": view, "datums": [{ "content": 2, "connects": connects }] })
    };
    let unless = |asked: Value| json!([{ "do": "state", "thing": message, "field": "dna:name", "asked": asked }]);
    let post = |asked: Value| json!({ "do": "capture", "by": me, "view": "chat", "datums": [{ "content": 1 }], "unless": unless(asked) });
    ok(store, post(json!({ "view": "sums" })));
    for (asked, cause) in [
        (json!({ "view": "sums", "recorded_by": "2020-01-01" }), "about-the-past"),
        (json!({ "view": "none" }), "not-a-view"),
        (json!({}), "no-view"),
    ] {
        assert_eq!(ask(store, post(asked)), Err(cause.into()));
    }
    // Only what is in the view is seen, unless the whole store is asked.
    // A thing that a question names counts as in the view (store#R12), so what is said about it is found.
    let said = ok(store, fact(&other, "chat", json!({})))["ids"][0].clone();
    let named = refused(store, post(json!({ "view": "sums" })));
    assert_eq!(named["found"], json!([message]));
    let total = refused(store, post(json!({ "view": "sums", "only": "every" })));
    assert_eq!(total["found"], json!([message]), "a total is named by its thing");
    let withdraw = json!([{ "connects": { "withdraws": said } }]);
    ok(
        store,
        json!({ "do": "capture", "by": other, "view": "chat", "datums": withdraw }),
    );

    // A fact that starts at no date is unplaced, so nobody can tell whether it holds.
    let odd = ok(
        store,
        json!({ "do": "capture", "by": me, "view": "sums", "datums": [{ "content": "some day" }] }),
    )["ids"][0]
        .clone();
    ok(store, fact(&me, "sums", json!({ "starts_at": odd })));
    assert_eq!(ask(store, post(json!({ "view": "sums" }))), Err("cannot-tell".into()));
}

#[test]
fn a_message_is_posted_only_when_nobody_answered() {
    // R137.
    let store = &mut Memory::default();
    let (me, other, message) = a_message(store);
    let thread =
        ok(store, json!({ "do": "threads", "asked": { "view": "chat" } }))["answers"][0]["threads"][0]["id"].clone();
    let answer = |by: &Value| {
        let question = json!({ "do": "connecting", "connects": [{ "to": message, "role": "answers" }], "asked": { "view": "chat" } });
        json!({ "do": "post", "thread": thread, "text": "I will", "by": by, "answers": message, "unless": [question],
            "view": "chat" })
    };
    let first = ok(store, answer(&me))["message"].clone();
    assert_eq!(refused(store, answer(&other))["found"], json!([first]));
}

#[test]
fn a_claim_that_ran_out_is_not_in_the_way() {
    let store = &mut Memory::default();
    let (me, other, thing) = a_message(store);
    let claim = |by: &Value, until: &str| {
        json!({ "do": "capture", "by": by, "datums": [
            { "key": "until", "content": until },
            { "connects": { "subject": thing, "field": "dna:name", "value": by, "ends_at": "#until" } },
        ], "unless": [{ "do": "state", "thing": thing, "field": "dna:name", "asked": { "view": "chat" } }] })
    };
    ok(store, claim(&me, "2020-01-01"));
    ok(store, claim(&other, "2100-01-01"));
    assert_eq!(ask(store, claim(&me, "2100-01-01")), Err("already-there".into()));
}

/// The texts of the members of a set that a question gives, or of what connects a datum.
fn texts(store: &mut Memory, mut request: Value) -> Vec<String> {
    request["asked"]["view"] = "chat".into();
    let members = request["do"] == "members";
    let answer = ok(store, request);
    let list = if members {
        &answer["sets"][0]["members"]
    } else {
        &answer["answers"][0]["datums"]
    };
    let text = |one: &Value| one["content"].as_str().unwrap_or("-").to_owned();
    list.as_array().unwrap().iter().map(text).collect()
}

#[test]
fn a_question_leaves_out_what_something_is_attached_to() {
    // R294 to R297.
    let store = &mut Memory::default();
    let (me, other, _) = a_message(store);
    let capture = |by: &Value, datums: Value| json!({ "do": "capture", "by": by, "datums": datums });
    let mine = json!([
        { "key": "set" }, { "key": "done", "content": "done" },
        { "key": "a", "content": "a" }, { "content": 1, "connects": { "member": "#a", "set": "#set" } },
        { "key": "b", "content": "b" }, { "content": 2, "connects": { "member": "#b", "set": "#set" } },
    ]);
    let keys = ok(store, capture(&me, mine))["keys"].clone();
    let theirs =
        json!([{ "key": "c", "content": "c" }, { "content": 3, "connects": { "member": "#c", "set": keys["set"] } }]);
    let c = ok(store, capture(&other, theirs))["keys"]["c"].clone();
    let done = json!([{ "content": true, "connects": { "subject": keys["b"], "field": keys["done"] } }, { "content": "yes", "connects": { "answers": c } }]);
    let done = ok(store, capture(&me, done))["ids"].clone();

    let is_done = json!({ "role": "subject", "connects": [{ "role": "field", "to": keys["done"] }] });
    let left = |without: Value| json!({ "do": "members", "set": keys["set"], "without": without });
    assert_eq!(texts(store, left(json!([]))), ["a", "b", "c"]);
    assert_eq!(texts(store, left(json!([is_done]))), ["a", "c"]);
    assert_eq!(
        texts(store, left(json!([is_done, { "role": "answers" }]))),
        ["a"],
        "one is enough"
    );
    let not_mine = json!([{ "role": "recorded", "connects": [{ "role": "by", "to": me }] }]);
    assert_eq!(texts(store, left(not_mine.clone())), ["c"], "R296");
    let mut only_mine = left(not_mine);
    only_mine["asked"]["only"] = json!([other]);
    assert_eq!(
        texts(store, only_mine),
        ["c"],
        "R296: also when that author does not count"
    );

    // A part counts only what is left.
    let mut part = left(json!([is_done]));
    part["part"] = json!({ "most": 1 });
    part["asked"] = json!({ "view": "chat" });
    let first = ok(store, part.clone())["sets"][0].clone();
    assert_eq!(
        (&first["members"][0]["content"], &first["more"]),
        (&json!("a"), &json!(true))
    );
    part["part"]["from"] = first["next"].clone();
    let second = ok(store, part.clone())["sets"][0].clone();
    assert_eq!(
        (&second["members"][0]["content"], &second["more"]),
        (&json!("c"), &json!(false))
    );
    part["without"] = json!([]);
    assert_eq!(ask(store, part), Err("another-question".into()), "R274");
    let mut back = left(json!([is_done]));
    back["part"] = json!({ "from": "last" });
    assert_eq!(texts(store, back), ["c", "a"]);

    // Who still waits for me: the fact is about a message, and the answer is attached to the message.
    let waits = json!([
        { "content": "wait b", "connects": { "subject": keys["b"], "field": keys["done"], "value": me } },
        { "content": "wait c", "connects": { "subject": c, "field": "dna:name", "value": me } },
    ]);
    ok(store, capture(&other, waits));
    let mut asked = json!({ "do": "connecting", "connects": [{ "role": "value", "to": me }] });
    assert_eq!(texts(store, asked.clone()), ["wait b", "wait c"]);
    asked["without"] = json!([{ "role": "answers", "step": "subject" }]);
    assert_eq!(texts(store, asked.clone()), ["wait b"], "R295");
    // In a capture too: nobody waits, other than those who were answered.
    asked["connects"][0]["to"] = other.clone();
    let mut request = capture(&me, json!([{ "content": 1 }]));
    request["unless"] = json!([asked]);
    request["unless"][0]["asked"]["view"] = "chat".into();
    ok(store, request);

    // Withdrawn, it leaves nothing out.
    ok(store, capture(&me, json!([{ "connects": { "withdraws": done[0] } }])));
    let field_is_true = json!([{ "role": "subject", "connects": [{ "role": "field", "to": keys["done"] }, { "role": "value", "to": other }] }]);
    assert_eq!(texts(store, left(field_is_true)), ["a", "b", "c"]);
}

#[test]
fn a_condition_can_name_who_captured_what_it_finds() {
    // R910, and the wait of K36.
    let store = &mut Memory::default();
    let new_view = json!({ "do": "new-view", "name": "chat", "by": "me", "include": ["me"] });
    let me = ok(store, new_view)["by"].clone();
    let capture = |by: &Value, datums: Value| json!({ "do": "capture", "by": by, "datums": datums });
    let people = json!([{ "key": "ann", "content": "ann" }, { "key": "bob", "content": "bob" }, { "key": "robert", "content": "robert" }]);
    let people = ok(store, capture(&me, people))["keys"].clone();
    let [ann, bob, robert] = ["ann", "bob", "robert"].map(|name| people[name].clone());
    let q = ok(store, capture(&me, json!([{ "content": "q" }])))["ids"][0].clone();
    let wait = |name: &str, person: &Value| json!({ "content": name, "connects": { "subject": q, "field": "dna:awaits", "value": person } });
    let waits = ok(
        store,
        capture(
            &me,
            json!([wait("ann", &ann), wait("bob", &bob), wait("ann too", &ann)]),
        ),
    )["ids"]
        .clone();
    let answer = |store: &mut Memory, by: &Value, to: &Value| {
        ok(
            store,
            capture(by, json!([{ "content": "so", "connects": { "answers": to } }])),
        )["ids"][0]
            .clone()
    };
    let withdraw = |store: &mut Memory, one: &Value| {
        ok(store, capture(&me, json!([{ "connects": { "withdraws": one } }])))["ids"][0].clone()
    };
    let by_the_awaited = json!([{ "role": "answers", "step": "subject", "author": "value" }]);
    let asked = |without: &Value| {
        let connects = json!([{ "role": "field", "to": "dna:awaits" }]);
        json!({ "do": "connecting", "connects": connects, "without": without, "asked": { "only": "every" } })
    };
    let left = |store: &mut Memory| texts(store, asked(&by_the_awaited));
    assert_eq!(left(store), ["ann", "bob", "ann too"]);
    answer(store, &me, &q);
    assert_eq!(left(store), ["ann", "bob", "ann too"], "nobody awaited answered");
    let hers = answer(store, &ann, &q);
    assert_eq!(left(store), ["bob"], "with a step");
    // A part counts only what is left.
    let mut part = asked(&by_the_awaited);
    part["asked"]["view"] = "chat".into();
    part["part"] = json!({ "most": 1 });
    let first = ok(store, part.clone())["answers"][0].clone();
    assert_eq!(
        (&first["datums"][0]["content"], &first["more"]),
        (&json!("bob"), &json!(false))
    );
    withdraw(store, &hers);
    assert_eq!(left(store), ["ann", "bob", "ann too"], "a withdrawn answer");
    let first = ok(store, part.clone())["answers"][0].clone();
    assert_eq!(
        (&first["datums"][0]["content"], &first["more"]),
        (&json!("ann"), &json!(true))
    );
    part["part"]["from"] = first["next"].clone();
    assert_eq!(ok(store, part.clone())["answers"][0]["datums"][0]["content"], "bob");
    part["without"][0]["author"] = "by".into();
    assert_eq!(ask(store, part), Err("another-question".into()), "R274");

    // Without a step, the datums that connect the match itself are looked at.
    answer(store, &ann, &waits[1]);
    let on_it = json!([{ "role": "answers", "author": "value" }]);
    assert_eq!(
        texts(store, asked(&on_it)),
        ["ann", "bob", "ann too"],
        "not the author it names"
    );
    let his = answer(store, &bob, &waits[1]);
    assert_eq!(texts(store, asked(&on_it)), ["ann", "ann too"]);
    withdraw(store, &his);

    // Merged people are one, whichever of them the wait names, until the merge is withdrawn.
    answer(store, &robert, &q);
    assert_eq!(left(store), ["ann", "bob", "ann too"]);
    let merge = |store: &mut Memory, one: &Value, of: &Value| {
        ok(
            store,
            capture(&me, json!([{ "connects": { "duplicate": one, "of": of } }])),
        )["ids"][0]
            .clone()
    };
    let merged = merge(store, &robert, &bob);
    assert_eq!(left(store), ["ann", "ann too"]);
    withdraw(store, &merged);
    assert_eq!(left(store), ["ann", "bob", "ann too"]);
    let merged = merge(store, &bob, &robert);
    assert_eq!(left(store), ["ann", "ann too"]);
    withdraw(store, &merged);

    // A match that connects none in that role is not left out, though something answers it.
    let none = json!([{ "role": "answers", "step": "subject", "author": "member" }]);
    assert_eq!(texts(store, asked(&none)), ["ann", "bob", "ann too"]);

    // The author of a recording is the one that it names in the role `by`.
    let own = json!([{ "content": "self", "connects": { "subject": q, "field": "dna:awaits", "value": robert } }]);
    ok(store, capture(&robert, own));
    let self_made = json!([{ "role": "recorded", "author": "value" }]);
    assert_eq!(texts(store, asked(&self_made)), ["ann", "bob", "ann too"]);
    let named = json!([{ "role": "recorded", "connects": [{ "role": "by", "to": me }], "author": "value" }]);
    assert_eq!(
        texts(store, asked(&named)),
        ["ann", "bob", "ann too", "self"],
        "both must hold"
    );

    // In a capture too: the answer of another does not stand in the way.
    let mut nobody_waits = asked(&by_the_awaited);
    nobody_waits["connects"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "role": "value", "to": bob }));
    nobody_waits["asked"]["view"] = "chat".into();
    let mut request = capture(&me, json!([{ "content": 1 }]));
    request["unless"] = json!([nobody_waits]);
    assert_eq!(ask(store, request.clone()), Err("already-there".into()));
    answer(store, &bob, &q);
    ok(store, request);
}

#[test]
fn a_replacement_of_a_fact_names_what_the_fact_names() {
    // R911.
    let store = &mut Memory::default();
    let (me, _, _) = a_message(store);
    let capture = |datums: Value| json!({ "do": "capture", "by": me, "datums": datums });
    let things =
        json!([{ "key": "a", "content": "a" }, { "key": "b", "content": "b" }, { "key": "c", "content": "c" }]);
    let things = ok(store, capture(things))["keys"].clone();
    let [a, b, c] = ["a", "b", "c"].map(|name| things[name].clone());
    let fact = json!([{ "content": "both", "connects": { "subject": [a, b], "field": "dna:name" } }]);
    let fact = ok(store, capture(fact))["ids"][0].clone();
    let point = ok(store, json!({ "do": "recent", "most": 1 }))["changes"][0]["point"].clone();
    let replacing = |connects: Value| {
        let mut connects = connects;
        connects["replaces"] = fact.clone();
        capture(json!([{ "content": "kept or not" }, { "content": "new", "connects": connects }]))
    };
    for (connects, told) in [
        (json!({}), "does not name"),
        (json!({ "subject": [a, b] }), "field"),
        (json!({ "field": "dna:name" }), "subject"),
        (json!({ "subject": a, "field": "dna:name" }), "lacks"),
        (json!({ "subject": [a, b, c], "field": "dna:name" }), "also names"),
        (json!({ "subject": [a, c], "field": "dna:name" }), "lacks"),
        (json!({ "subject": [a, b], "field": "dna:text" }), "field"),
        (
            json!({ "subject": [a, b], "field": ["dna:name", "dna:text"] }),
            "also names",
        ),
    ] {
        let failure = refused(store, replacing(connects));
        assert_eq!(failure["cause"], "replaces-another-fact");
        let message = failure["message"].as_str().unwrap();
        assert!(message.starts_with("datum 1 of the capture replaces "), "{message}");
        assert!(message.contains(fact.as_str().unwrap()), "{message}");
        assert!(message.contains(told), "{told}: {message}");
    }
    let after = ok(store, json!({ "do": "changes", "after": point }));
    assert_eq!(after["changes"], json!([]), "none of it is held");
    ok(store, replacing(json!({ "field": "dna:name", "subject": [b, a, b] })));

    // What is no fact has no thing and field to keep.
    let note = ok(store, capture(json!([{ "content": "a note" }])))["ids"][0].clone();
    ok(
        store,
        capture(json!([{ "content": "better", "connects": { "replaces": note } }])),
    );
}

#[test]
fn an_edit_keeps_every_thing_and_field_of_the_fact() {
    // R125.
    let store = &mut Memory::default();
    let (me, _, _) = a_message(store);
    let capture = |datums: Value| json!({ "do": "capture", "by": me, "datums": datums });
    let things = json!([{ "key": "a", "content": "a" }, { "key": "b", "content": "b" }]);
    let things = ok(store, capture(things))["keys"].clone();
    let [a, b] = ["a", "b"].map(|name| things[name].clone());
    for meaning in ["recorded-wrongly", "happened"] {
        let fact = json!([{ "content": "old", "connects": { "subject": [a, b], "field": ["dna:name", "dna:text"] } }]);
        let fact = ok(store, capture(fact))["ids"][0].clone();
        let edit =
            json!({ "do": "edit", "fact": fact, "content": meaning, "meaning": meaning, "by": me, "view": "chat" });
        let new = ok(store, edit)["fact"].clone();
        let got = ok(store, json!({ "do": "get", "ids": [new] }));
        assert_eq!(got["datums"][0]["connects"]["subject"], json!([a, b]), "{meaning}");
        assert_eq!(
            got["datums"][0]["connects"]["field"].as_array().unwrap().len(),
            2,
            "{meaning}"
        );
    }
}

#[test]
fn a_question_begins_after_a_datum() {
    // R298, R299.
    let store = &mut Memory::default();
    let (me, stranger, _) = a_message(store);
    let capture = |by: &Value, datums: Value| json!({ "do": "capture", "by": by, "datums": datums, "view": "chat" });
    let place =
        |key: &str, at: i64| json!({ "content": at, "connects": { "member": format!("#{key}"), "set": "#set" } });
    let datums = json!([
        { "key": "set" }, { "key": "d", "content": "d" }, { "key": "x", "content": "x" }, { "key": "y", "content": "y" },
        { "key": "odd", "content": "odd" }, place("d", 1), place("x", 3), place("d", 5), place("y", 7),
    ]);
    let written = ok(store, capture(&me, datums));
    let (keys, ids) = (&written["keys"], &written["ids"]);
    let after = |key: &str| json!({ "do": "members", "set": keys["set"], "after": keys[key] });
    assert_eq!(texts(store, after("d")), ["x", "y"], "it is listed at its first place");
    assert_eq!(texts(store, after("x")), ["y"]);
    assert_eq!(texts(store, after("y")), Vec::<String>::new());
    let mut request = after("odd");
    request["asked"]["view"] = "chat".into();
    assert_eq!(ask(store, request), Err("not-a-member".into()));
    let mut request = after("d");
    request["asked"]["view"] = "chat".into();
    request["part"] = json!({ "from": "last" });
    assert_eq!(ask(store, request), Err("after-and-last".into()));

    // Someone who does not count cannot move the place.
    let far = json!([{ "content": 1000, "connects": { "member": keys["x"], "set": keys["set"] } }]);
    ok(store, capture(&stranger, far));
    let mut request = after("x");
    request["asked"]["only"] = json!([me]);
    assert_eq!(texts(store, request), ["y"]);

    // Taken out, it has the place that its last membership gave.
    let out = json!([{ "connects": { "withdraws": [ids[5], ids[7]] } }]);
    ok(store, capture(&me, out));
    assert_eq!(texts(store, after("d")), ["y"], "it was at 5 last");

    let later = |datum: &Value| json!({ "do": "connecting", "connects": [{ "role": "set", "to": keys["set"] }], "after": datum });
    assert_eq!(
        texts(store, later(&ids[6])).len(),
        2,
        "one was withdrawn, and one is new"
    );
}

#[test]
fn only_a_set_with_a_message_among_its_last_hundred_is_a_thread() {
    // browse#R642, by the parent's K30.
    let store = &mut Memory::default();
    let (me, _, _) = a_message(store);
    let capture = |datums: Value| json!({ "do": "capture", "by": me, "datums": datums });
    let place = |member: &str, at: i64| json!({ "content": at, "connects": { "member": member, "set": "#set" } });
    let threads = |store: &mut Memory| {
        let answer = ok(store, json!({ "do": "threads", "asked": { "view": "chat" } }));
        let id = |one: &Value| one["id"].clone();
        answer["answers"][0]["threads"]
            .as_array()
            .unwrap()
            .iter()
            .map(id)
            .collect::<Vec<_>>()
    };
    let before = threads(store);
    let line = ok(
        store,
        capture(json!([{ "key": "set" }, { "key": "c", "content": "chapter 1" }, place("#c", 1)])),
    );
    let line = line["keys"]["set"].clone();
    assert_eq!(threads(store), before, "a timeline is none");
    ok(
        store,
        json!({ "do": "post", "thread": line, "text": "about chapter 1", "by": me }),
    );
    assert_eq!(threads(store)[0], line);
    let many = |count: i64| {
        let mut datums = vec![];
        for at in 0..count {
            datums.push(json!({ "key": format!("p{at}"), "content": at }));
            datums.push(json!({ "content": 10 + at, "connects": { "member": format!("#p{at}"), "set": line } }));
        }
        json!(datums)
    };
    ok(store, capture(many(99)));
    assert_eq!(threads(store)[0], line, "the message is the first of the last 100");
    ok(store, capture(many(1)));
    let one_more =
        json!([{ "key": "z", "content": "z" }, { "content": 1000, "connects": { "member": "#z", "set": line } }]);
    ok(store, capture(one_more));
    assert_eq!(threads(store), before);
}

#[test]
fn a_post_says_who_it_waits_for() {
    // browse#R668, by the parent's K36.
    let store = &mut Memory::default();
    let (me, other, thing) = a_message(store);
    let post = |text: &str, more: Value| {
        let mut request = json!({ "do": "post", "thread": thing, "text": text, "by": me });
        request
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        request
    };
    let asks = ok(store, post("Shall we?", json!({ "awaits": [other, me] })))["message"].clone();
    let waits = |store: &mut Memory, person: &Value| {
        let request = json!({
            "do": "connecting",
            "connects": [{ "role": "value", "to": person }, { "role": "field", "to": "dna:awaits" }],
            "without": [
                { "role": "answers", "step": "subject", "author": "value" },
                { "role": "subject", "connects": [{ "role": "field", "to": "dna:dealt_with" }] },
            ],
            "asked": { "view": "chat" },
        });
        ok(store, request)["answers"][0]["datums"].as_array().unwrap().clone()
    };
    assert_eq!(waits(store, &other)[0]["connects"]["subject"], json!([asks]));
    let mine = waits(store, &me)[0]["id"].clone();
    let deal = json!([{ "content": true, "connects": { "subject": mine, "field": "dna:dealt_with" } }]);
    let dealt = ok(store, json!({ "do": "capture", "by": me, "datums": deal }))["ids"][0].clone();
    assert_eq!(
        (waits(store, &me).len(), waits(store, &other).len()),
        (0, 1),
        "it still waits for the other"
    );
    let back = json!([{ "connects": { "withdraws": dealt } }]);
    ok(store, json!({ "do": "capture", "by": me, "datums": back }));
    assert_eq!(waits(store, &me).len(), 1);
    ok(store, post("Yes", json!({ "answers": asks })));
    assert_eq!(
        (waits(store, &me).len(), waits(store, &other).len()),
        (0, 1),
        "an answer ends the wait of its author only"
    );
    ok(store, post("No", json!({ "answers": asks, "by": other })));
    assert_eq!((waits(store, &me).len(), waits(store, &other).len()), (0, 0));
    let nobody = post("Well?", json!({ "awaits": ["nobody"] }));
    assert!(ask(store, nobody).is_err());
}

/// U4: a source changes, and DNA names what was derived from it.
#[test]
fn what_went_stale_is_named_with_the_reason() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "work", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let asked = json!({ "view": "work" });
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "says", "content": "statement" },
            { "key": "r7", "content": "R7" },
            { "key": "r8", "content": "R8" },
            { "key": "seven", "content": "It adds.", "connects": { "subject": "#r7", "field": "#says" } },
            { "key": "eight", "content": "It stops.", "connects": { "subject": "#r8", "field": "#says" } },
        ]}),
    );
    let key = |key: &str| made["keys"][key].clone();
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "read", "connects": { "of": key("r7"), "part": key("says") } },
            { "key": "test", "content": "test of R7", "connects": { "derived_from": "#read" } },
            { "key": "other", "content": "test of R8", "connects": { "derived_from": [key("eight")] } },
        ]}),
    );
    let kept = |key: &str| made["keys"][key].clone();
    let both = json!({ "do": "fresh", "answers": [kept("test"), kept("other")], "asked": asked });
    let answer = ok(store, both.clone());
    assert_eq!(answer["answers"][0]["state"], "fresh");
    assert_eq!(answer["answers"][0]["because"], json!([]));

    let edit = json!({
        "do": "edit", "fact": key("seven"), "content": "It adds up.", "by": me, "meaning": "recorded-wrongly",
        "view": "work",
    });
    let edited = ok(store, edit)["fact"].clone();
    let answer = ok(store, both);
    assert_eq!(answer["answers"][1]["state"], "fresh", "R8 did not change");
    let stale = &answer["answers"][0];
    assert_eq!(
        (&stale["state"], &stale["content"]),
        (&json!("stale"), &json!("test of R7"))
    );
    let because = json!([{ "source": kept("read"), "cause": "changed", "why": null, "was": [key("seven")], "now": [edited], "totals": [] }]);
    assert_eq!(stale["because"], because, "R822");

    for from in [json!([edited]), json!([key("r7")]), Value::Null] {
        let found = ok(
            store,
            json!({ "do": "derived", "from": from, "states": ["stale"], "asked": asked }),
        );
        assert_eq!(found["answers"], json!([stale]), "R829 to R833");
        assert_eq!((&found["more"], &found["next"]), (&json!(false), &Value::Null));
        assert_eq!(found["history_dropped"], false);
    }
    let first = ok(store, json!({ "do": "derived", "most": 1, "asked": asked }));
    assert_eq!((&first["more"], &first["next"]), (&json!(true), &kept("test")), "R834");
    let rest = ok(
        store,
        json!({ "do": "derived", "most": 1, "after": first["next"], "asked": asked }),
    );
    assert_eq!(rest["answers"][0]["id"], kept("other"), "R835");

    let mut fresh = |id: Value, asked: Value| ask(store, json!({ "do": "fresh", "answers": [id], "asked": asked }));
    assert_eq!(fresh(key("r7"), asked.clone()), Err("not-derived".into()), "R825");
    let r7 = key("r7");
    let missing = format!("{}/99999", r7.as_str().unwrap().split('/').next().unwrap());
    assert_eq!(fresh(json!(missing), asked), Err("not-held".into()), "R824");
    let dated = json!({ "view": "work", "at": "2026-01-01" });
    assert_eq!(fresh(kept("test"), dated.clone()), Err("no-world-time".into()), "R826");
    let listed = ask(store, json!({ "do": "derived", "asked": dated }));
    assert_eq!(listed, Err("no-world-time".into()), "R826");
}

/// R27. A word has a text that somebody may take for a free name.
#[test]
fn a_word_of_dna_is_never_a_person() {
    let store = &mut Memory::default();
    let new_view = json!({ "do": "new-view", "name": "chat", "by": "me", "include": ["me"] });
    let made = ok(store, new_view);
    let (me, chat) = (made["by"].clone(), made["view"].clone());
    let thread = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [{ "content": "plan" }] }),
    )["ids"][0]
        .clone();
    let said = ok(store, json!({ "do": "post", "thread": thread, "text": "hi", "by": me }))["message"].clone();
    let before = Network::last(store).unwrap();
    for word in ["dna:awaits", "dna:read-to", "dna:every"] {
        let capture = json!({ "do": "capture", "by": word, "datums": [{ "content": "x" }] });
        let post = |by: &Value, awaits: Value| json!({ "do": "post", "thread": thread, "text": "hi", "by": by, "awaits": awaits });
        let new =
            |by: &Value, include: Value| json!({ "do": "new-view", "name": "other", "by": by, "include": include });
        let refused = [
            capture,
            post(&json!(word), json!([])),
            post(&me, json!([word])),
            new(&json!(word), json!([me])),
            new(&me, json!([me, word])),
            json!({ "do": "erase", "datums": [said], "by": word }),
            json!({ "do": "drop", "view": chat, "by": word }),
            json!({ "do": "state", "thing": thread, "asked": { "view": "chat", "only": [word] } }),
        ];
        for request in refused {
            let read: api::Request = serde_json::from_value(request.clone()).unwrap();
            let failure = api::run(store, &read, NOW).unwrap_err();
            assert_eq!(failure.cause, "not-a-person", "{request}");
            assert!(
                failure
                    .message
                    .starts_with(&format!("{} is a word", word.replace('-', "_"))),
                "{}",
                failure.message
            );
            assert!(
                failure.message.contains("Use another name, or the identity"),
                "{}",
                failure.message
            );
        }
    }
    assert_eq!(Network::last(store).unwrap(), before, "nothing was recorded");

    // A list with only the word `every` still means everyone, and what is captured as datums is not checked.
    let all = json!({ "do": "state", "thing": thread, "asked": { "view": "chat", "only": "every" } });
    ok(store, all);
    let wait = json!([{ "connects": { "subject": said, "field": "dna:awaits", "value": "dna:awaits" } }]);
    ok(store, json!({ "do": "capture", "by": me, "datums": wait }));
    ok(
        store,
        json!({ "do": "new-view", "name": "third", "by": "mentioned", "include": ["mentioned"] }),
    );
}

#[test]
fn each_match_has_every_role_whatever_the_order() {
    let store = &mut Memory::default();
    let new_view = json!({ "do": "new-view", "name": "x", "by": "me", "include": ["me"] });
    let me = ok(store, new_view)["by"].clone();
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "ann" }, { "key": "bob" },
            { "key": "first", "connects": { "subject": "#ann", "value": ["#ann", "#bob"] } },
            { "key": "second", "connects": { "subject": "#bob", "value": ["#ann", "#bob"] } },
        ]}),
    )["keys"]
        .clone();
    let (ann, bob) = (made["ann"].clone(), made["bob"].clone());
    let ask = |store: &mut Memory, order: [&Value; 2], part: Value| {
        let named = json!([{ "to": order[0] }, { "to": order[1] }]);
        let asked = json!({ "view": "x" });
        let question = json!({ "do": "connecting", "connects": named, "part": part, "asked": asked });
        ok(store, question)["answers"][0].clone()
    };
    let one = ask(store, [&ann, &bob], json!({ "most": 1 }));
    assert_eq!(one["datums"].as_array().unwrap().len(), 1, "R270");
    assert_eq!(one["datums"][0]["id"], made["first"]);
    assert_eq!(
        one["datums"][0]["all_roles"],
        json!([["subject", "value"], ["value"]]),
        "R260"
    );
    assert_eq!(
        one["datums"][0]["roles"],
        json!(["subject", "value"]),
        "as DNA 0.1.0 gave them"
    );
    // The rest is the same question, also with the names in another order.
    let rest = ask(store, [&bob, &ann], json!({ "most": 1, "from": one["next"] }));
    assert_eq!(rest["datums"][0]["id"], made["second"], "R272");
    assert_eq!(
        rest["datums"][0]["all_roles"],
        json!([["subject", "value"], ["value"]]),
        "R260"
    );
    let other = ask(store, [&bob, &ann], json!({ "most": 1 }));
    assert_eq!(
        other["datums"][0]["all_roles"],
        json!([["value"], ["subject", "value"]]),
        "R260"
    );
}

#[test]
fn a_program_says_one_more_value_and_removes_one() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "work", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let capture = |datums: Value| json!({ "do": "capture", "by": me, "datums": datums });
    let made = ok(
        store,
        capture(json!([
            { "key": "ann", "content": "ann" }, { "key": "job", "content": "job" }, { "key": "far", "content": "2999-01-01" },
            { "key": "nurse", "content": "nurse", "connects": { "subject": "#ann", "field": "#job" } },
            { "key": "vet", "content": "vet", "connects": { "subject": "#ann", "field": "#job", "added_beside": "#job" } },
            { "key": "pope", "content": "pope", "connects":
                { "subject": "#ann", "field": "#job", "added_beside": "#job", "starts_at": "#far" } },
        ])),
    )["keys"]
        .clone();
    let (ann, vet) = (&made["ann"], &made["vet"]);
    let removal = ok(
        store,
        capture(json!([{ "connects": { "removes": vet, "starts_at": "#recording" } }])),
    )["ids"][0]
        .clone();
    let asked = json!({ "view": "work" });
    let plain = ok(store, json!({ "do": "state", "thing": ann, "asked": asked }));
    let ids = |all: &Value| {
        all.as_array()
            .unwrap()
            .iter()
            .map(|one| one["id"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&plain["state"][0]["facts"]), [made["nurse"].clone()], "ask#R1032");
    assert_eq!(plain["state"][0].get("others"), None, "ask#R1033: only when asked");
    let told = ok(
        store,
        json!({ "do": "state", "thing": ann, "others_too": true, "asked": asked }),
    );
    let others = &told["state"][0]["others"];
    assert_eq!(ids(others), [vet.clone(), made["pope"].clone()], "ask#R1033");
    assert_eq!(others[0]["removed_by"], json!([removal]));
    assert_eq!(
        (&others[0]["starts_later"], &others[1]["starts_later"]),
        (&json!(false), &json!(true))
    );
    for question in [
        json!({ "do": "connecting", "connects": [{ "to": ann, "role": "subject" }] }),
        json!({ "do": "words", "words": "vet" }),
    ] {
        let mut question = question;
        question["asked"] = asked.clone();
        let finds = |all: &Value| ids(&all["answers"][0]["datums"]).contains(vet);
        assert!(!finds(&ok(store, question.clone())), "ask#R1032");
        question["corrected_too"] = true.into();
        let all = ok(store, question);
        let found = all["answers"][0]["datums"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["id"] == *vet);
        let found = found.expect("ask#R1035");
        assert_eq!(
            (&found["corrected"], &found["removed_by"]),
            (&json!(false), &json!([removal])),
            "ask#R1035"
        );
        assert!(all["answers"][0]["datums"]
            .as_array()
            .unwrap()
            .iter()
            .all(|one| one["id"] == *vet || one.get("removed_by").is_none()));
    }
    let edit = json!({ "do": "edit", "fact": vet, "content": "x", "meaning": "happened", "by": me, "view": "work" });
    assert_eq!(ask(store, edit), Err("removed".into()), "capture#R1034");
    let own = capture(json!([{ "key": "a", "content": "a" }, { "connects": { "removes": "#a" } }]));
    assert_eq!(ask(store, own), Err("corrects-its-own-capture".into()), "capture#R120");
}

/// A store with a view, and what it says: Ada is a nurse in Rome, and her age and whether she is in are facts too.
fn searchable() -> (Memory, Value, Value) {
    let mut store = Memory::default();
    let view = ok(
        &mut store,
        json!({ "do": "new-view", "name": "work", "by": "me", "include": ["me"] }),
    );
    let me = view["by"].clone();
    let fact = |of: &str, field: &str, content: Value| json!({ "content": content, "connects": { "subject": of, "field": field } });
    let made = ok(
        &mut store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "job", "content": "job" }, { "key": "age", "content": "age" }, { "key": "in", "content": "in" },
            { "key": "friend", "content": "friend" }, { "key": "ada" }, { "key": "ben" },
            fact("#ada", "dna:name", json!("Ada")), fact("#ada", "#job", json!("Nurse")), fact("#ada", "#age", json!(42)),
            fact("#ada", "#in", json!(true)), fact("#ben", "dna:name", json!("Ben")), fact("#ben", "#age", json!(2.5)),
            { "key": "link", "connects": { "subject": "#ben", "field": "#friend", "value": "#ada" } },
            { "key": "note", "content": "Ada likes tea", "connects": { "derived_from": "#link" } },
        ] }),
    );
    (store, me, made["keys"].clone())
}

/// The things that a search finds.
fn found(store: &mut Memory, mut search: Value) -> Vec<Value> {
    search["do"] = "search".into();
    search["asked"]["view"] = "work".into();
    let answer = ok(store, search);
    let all = answer["answers"][0]["datums"].as_array().unwrap().iter();
    let all: Vec<Value> = all.map(|one| one["id"].clone()).collect();
    assert_eq!(answer["answers"][0]["count"], all.len(), "R1065");
    all
}

#[test]
fn a_search_reads_a_value_by_what_it_is() {
    let (mut store, _, keys) = searchable();
    let (ada, ben) = (&keys["ada"], &keys["ben"]);
    let one = |field: &str, content: Value| json!({ "facts": [{ "field": keys[field], "content": content }] });
    for (search, expected) in [
        (one("job", json!("nurse")), vec![ada]),
        (one("job", json!("NURSE")), vec![ada]),
        (one("job", json!("nurs")), vec![]),
        (one("age", json!(42)), vec![ada]),
        (one("age", json!(42.0)), vec![ada]),
        (one("age", json!("42")), vec![]),
        (one("age", json!(2.5)), vec![ben]),
        (one("in", json!(true)), vec![ada]),
        (one("in", json!(false)), vec![]),
        (
            json!({ "facts": [{ "field": keys["friend"], "value": ada }] }),
            vec![ben],
        ),
        (json!({ "facts": [{ "field": keys["friend"], "value": ben }] }), vec![]),
        (json!({ "words": "ada" }), vec![ada, &keys["note"]]),
        (json!({ "words": "nurse ADA" }), vec![ada]),
        (json!({ "words": "tea", "derived_from": [ben] }), vec![&keys["note"]]),
        (json!({ "derived_from": [ben, keys["link"]] }), vec![&keys["note"]]),
        (json!({ "stale": true }), vec![]),
    ] {
        assert_eq!(
            found(&mut store, search.clone()).iter().collect::<Vec<_>>(),
            expected,
            "R1062: {search}"
        );
    }
}

#[test]
fn a_search_that_cannot_be_asked_is_refused() {
    let (mut store, me, keys) = searchable();
    let no = json!(format!("{}/9999", me.as_str().unwrap().split('/').next().unwrap()));
    let (ada, job) = (&keys["ada"], &keys["job"]);
    for (search, cause) in [
        (json!({}), "not-understood"),
        (json!({ "words": "" }), "not-understood"),
        (json!({ "words": " - " }), "not-understood"),
        (json!({ "facts": [{ "field": job }] }), "not-understood"),
        (
            json!({ "facts": [{ "field": job, "content": "x", "value": ada }] }),
            "not-understood",
        ),
        (json!({ "facts": [{ "field": no, "content": "x" }] }), "not-held"),
        (json!({ "facts": [{ "field": job, "value": no }] }), "not-held"),
        (json!({ "derived_from": [no] }), "not-held"),
        (json!({ "derived_from": [ada, no] }), "not-held"),
        (json!({ "words": "x", "asked": { "scopes": [no] } }), "not-held"),
        (
            json!({ "stale": true, "asked": { "at": "2026-01-01" } }),
            "no-world-time",
        ),
        (
            json!({ "derived_from": [ada], "asked": { "at": "2026-01-01" } }),
            "no-world-time",
        ),
    ] {
        let mut request = search.clone();
        request["do"] = "search".into();
        request["asked"]["view"] = "work".into();
        assert_eq!(ask(&mut store, request).unwrap_err(), cause, "R1061: {search}");
    }
}

#[test]
fn an_edit_keeps_what_a_text_was_worked_out_from() {
    let (mut store, me, keys) = searchable();
    let (ada, ben) = (&keys["ada"], &keys["ben"]);
    let made = ok(
        &mut store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "text", "content": "A nurse", "connects": { "subject": ada, "field": "dna:text", "derived_from": keys["job"] } },
            { "key": "more", "content": "Old", "connects": { "subject": ben, "field": "dna:text", "derived_from": [ada, ben] } },
        ] }),
    );
    let mut edit = |fact: &Value, more: Value| {
        let mut request =
            json!({ "do": "edit", "fact": fact, "content": "x", "by": me, "view": "work", "meaning": "happened" });
        request
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        let done = ok(&mut store, request);
        let mut ids = vec![done["fact"].clone()];
        ids.extend(done["also"].as_array().into_iter().flatten().cloned());
        let held = ok(&mut store, json!({ "do": "get", "ids": ids }));
        let all = held["datums"].as_array().unwrap().iter();
        (
            ids,
            all.map(|one| one["connects"]["derived_from"].clone())
                .collect::<Vec<_>>(),
        )
    };
    let also = json!({ "also": [{ "fact": made["keys"]["more"], "content": "y" }] });
    let (ids, sources) = edit(&made["keys"]["text"], also);
    assert_eq!(sources, [json!([keys["job"]]), json!([ada, ben])], "R1074");
    let (_, sources) = edit(&ids[0], json!({ "derived_from": [ben] }));
    assert_eq!(sources, [json!([ben])], "R1074");
    // A correction names only what is given, and stands on what it replaced had all the same.
    let (wrong, sources) = edit(&ids[1], json!({ "meaning": "recorded_wrongly" }));
    assert_eq!(sources, [Value::Null], "R1074");
    let (_, sources) = edit(&wrong[0], json!({ "meaning": "happened" }));
    assert_eq!(sources, [json!([ada, ben])], "R1074: through what it replaced");
}

#[test]
fn a_text_that_is_changed_with_its_source_is_based_on_the_new_one() {
    let (mut store, me, keys) = searchable();
    let ada = &keys["ada"];
    let made = ok(
        &mut store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "job", "content": "nurse", "connects": { "subject": ada, "field": keys["job"] } },
            { "key": "text", "content": "A nurse", "connects": { "subject": ada, "field": "dna:text", "derived_from": "#job" } },
        ] }),
    );
    let (text, job) = (&made["keys"]["text"], &made["keys"]["job"]);
    let edit = |more: Value| {
        let mut request = json!({ "do": "edit", "by": me, "view": "work", "meaning": "happened" });
        request
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        request
    };
    // It cannot rest on itself, nor on what the same edit ends.
    let itself = edit(json!({ "fact": text, "content": "x", "derived_from": [text] }));
    assert_eq!(refused(&mut store, itself)["cause"], "source-ended", "R1087");
    let done = ok(
        &mut store,
        edit(json!({ "fact": text, "content": "A pilot", "also": [{ "fact": job, "content": "pilot" }] })),
    );
    let (new, new_job) = (&done["fact"], &done["also"][0]);
    assert_eq!(
        done["sources_moved"],
        json!([{ "datum": job, "now": [new_job] }]),
        "R1074"
    );
    assert!(done.get("sources_left_out").is_none(), "R1074");
    let asked = json!({ "view": "work" });
    let state = |store: &mut Memory| {
        let told = ok(store, json!({ "do": "fresh", "answers": [new], "asked": asked }));
        told["answers"][0]["state"].clone()
    };
    assert_eq!(state(&mut store), "fresh", "R1074");
    let holding = ok(
        &mut store,
        json!({ "do": "holding", "datums": [job, new_job, ada], "asked": asked }),
    );
    let told = |datum: &Value, now: &Value| json!({ "datum": datum, "now": [now] });
    assert_eq!(
        holding["holding"],
        json!([told(job, new_job), told(new_job, new_job), told(ada, ada)]),
        "derive#R1086"
    );
    // Named by itself, a source that has ended is refused, with what holds now.
    let named = edit(json!({ "fact": new, "content": "x", "derived_from": [job] }));
    assert_eq!(refused(&mut store, named)["cause"], "source-ended", "R1087");
    ok(&mut store, edit(json!({ "fact": new_job, "content": "vet" })));
    assert_eq!(state(&mut store), "stale", "R1074");
}

/// capture#R1022, R1074, R1087: what a datum under `datums` ends counts as what an edit ends.
#[test]
fn a_text_does_not_rest_on_what_a_datum_beside_its_edit_ends() {
    for (how, takes_its_place) in [
        ("replaces", true),
        ("follows", true),
        ("comes later in its line", true),
        ("is a plain later one", true),
        ("follows later", false),
        ("has nothing to do with it", false),
        ("removes", false),
        ("withdraws", false),
    ] {
        let (mut store, me, keys) = searchable();
        let (ada, job) = (&keys["ada"], &keys["job"]);
        let made = ok(
            &mut store,
            json!({ "do": "capture", "by": me, "view": "work", "datums": [
                { "key": "job", "content": "nurse", "connects": { "subject": ada, "field": job } },
                { "key": "text", "content": "A nurse", "connects": { "subject": ada, "field": "dna:text", "derived_from": "#job" } },
            ] }),
        );
        let (text, nurse) = (&made["keys"]["text"], &made["keys"]["job"]);
        let mut connects = json!({ "subject": ada, "field": job });
        match how {
            "replaces" | "follows" => connects[how] = nurse.clone(),
            "follows later" => {
                connects["follows"] = nurse.clone();
                connects["starts_at"] = "#date".into();
            }
            "comes later in its line" => connects["starts_at"] = "#recording".into(),
            "is a plain later one" => {}
            "has nothing to do with it" => connects["added_beside"] = job.clone(),
            _ => connects = json!({ how: nurse }),
        }
        let datums = json!([{ "key": "date", "content": "2999-01-01" }, { "content": "pilot", "connects": connects }]);
        let edit = |more: Value| {
            let mut edit = json!({ "do": "edit", "by": me, "view": "work", "meaning": "happened",
                "fact": text, "content": "Changed", "datums": datums });
            edit.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            edit
        };
        let is_ended = takes_its_place || ["removes", "withdraws"].contains(&how);
        if is_ended && !takes_its_place {
            let named = refused(&mut store, edit(json!({ "derived_from": [nurse] })));
            assert_eq!(named["cause"], "source-ended", "R1087: {how}");
        }
        let done = match takes_its_place {
            // Named, it gives way as it does when nothing is named.
            true => ok(&mut store, edit(json!({ "derived_from": [nurse] }))),
            false => ok(&mut store, edit(json!({}))),
        };
        let shown = ok(
            &mut store,
            json!({ "do": "get", "ids": [done["fact"]], "view": "work" }),
        );
        let sources = shown["datums"][0]["connects"]["derived_from"].clone();
        if takes_its_place {
            assert!(sources[0].is_string() && sources[0] != *nurse, "R1074: {how}: {shown}");
        } else if is_ended {
            assert_eq!(sources, Value::Null, "R1074: {how}");
            assert_eq!(
                done["sources_left_out"],
                json!([{ "datum": nurse, "why": "removed" }]),
                "R1074: {how}"
            );
        } else {
            assert_eq!(sources, json!([nurse]), "R1074: {how}");
        }
        if !sources.is_null() {
            let fresh = json!({ "do": "fresh", "answers": [done["fact"]], "asked": { "view": "work" } });
            assert_eq!(ok(&mut store, fresh)["answers"][0]["state"], "fresh", "R1074: {how}");
        }
        // What holds in its place, read afterwards, is the same.
        let holding = json!({ "do": "holding", "datums": [nurse], "asked": { "view": "work" } });
        let now = ok(&mut store, holding)["holding"][0]["now"].clone();
        let sources = if sources.is_null() { json!([]) } else { sources };
        assert_eq!(now, sources, "derive#R1086: {how}");
    }
}

/// capture#R1022: a new field of the same edit can be named by its key also where it connects something.
#[test]
fn a_datum_beside_an_edit_can_connect_in_a_role_that_is_new() {
    let (mut store, me, keys) = searchable();
    let made = ok(
        &mut store,
        json!({ "do": "capture", "by": me, "view": "work", "datums": [
            { "key": "job", "content": "nurse", "connects": { "subject": keys["ada"], "field": keys["job"] } },
        ] }),
    );
    let done = ok(
        &mut store,
        json!({ "do": "edit", "by": me, "view": "work", "meaning": "happened", "fact": made["keys"]["job"], "content": "vet",
            "datums": [{ "key": "role", "content": "seen in" }, { "key": "note", "content": "a note", "connects": { "#role": keys["ada"] } }] }),
    );
    let new = |more: u64| {
        let (mark, number) = done["fact"].as_str().unwrap().split_once('/').unwrap();
        json!(format!("{mark}/{}", number.parse::<u64>().unwrap() + more))
    };
    let shown = ok(&mut store, json!({ "do": "get", "ids": [new(2)], "view": "work" }));
    let connects = shown["datums"][0]["connects"].as_object().unwrap();
    assert_eq!(
        connects.keys().next().unwrap(),
        new(1).as_str().unwrap(),
        "R1022: {shown}"
    );
}

#[test]
fn a_text_is_derived_from_the_fact_that_an_edit_beside_it_makes_of_an_older_one() {
    let (mut store, me, keys) = searchable();
    let made = ok(
        &mut store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "job", "content": "nurse", "connects": { "subject": keys["ada"], "field": keys["job"] } },
        ] }),
    );
    let edit = |fact: &Value, content: &str| json!({ "do": "edit", "by": me, "view": "work", "meaning": "happened", "fact": fact, "content": content });
    let nurse = &made["keys"]["job"];
    let doctor = ok(&mut store, edit(nurse, "doctor"))["fact"].clone();
    let made = ok(
        &mut store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "text", "content": "A doctor", "connects":
                { "subject": keys["ada"], "field": "dna:text", "derived_from": doctor } },
        ] }),
    );
    // The older fact is named, and its new value ends the one that holds.
    let mut both = edit(&made["keys"]["text"], "A vet");
    both["also"] = json!([{ "fact": nurse, "content": "vet" }]);
    let done = ok(&mut store, both);
    assert_eq!(
        done["sources_moved"],
        json!([{ "datum": doctor, "now": [done["also"][0]] }]),
        "R1074"
    );
    let told = ok(
        &mut store,
        json!({ "do": "fresh", "answers": [done["fact"]], "asked": { "view": "work" } }),
    );
    assert_eq!(told["answers"][0]["state"], "fresh", "R1074");
}

/// Ann with a field `job`, and who recorded them.
fn ann_with_a_job(store: &mut Memory) -> (Value, Value, Value) {
    let new_view = ok(
        store,
        json!({ "do": "new-view", "name": "work", "by": "me", "include": ["me"] }),
    );
    let me = new_view["by"].clone();
    let datums = json!([{ "key": "ann", "content": "Ann" }, { "key": "job", "content": "job" }]);
    let made = ok(store, json!({ "do": "capture", "by": me, "datums": datums }));
    (me, made["keys"]["ann"].clone(), made["keys"]["job"].clone())
}

/// Captures datums one by one, of which each can name the one before as `$`.
fn one_after_the_other(store: &mut Memory, me: &Value, many: usize, datum: impl Fn(usize) -> Value) -> Vec<Value> {
    let mut ids: Vec<Value> = vec![];
    for n in 0..many {
        let before = ids.last().and_then(Value::as_str).unwrap_or_default();
        let datum: Value = serde_json::from_str(&datum(n).to_string().replace('$', before)).unwrap();
        ids.push(ok(store, json!({ "do": "capture", "by": me, "datums": [datum] }))["ids"][0].clone());
    }
    ids
}

#[test]
fn a_replacement_tells_what_it_takes_over() {
    let store = &mut Memory::default();
    let (me, ann, job) = ann_with_a_job(store);
    let fact = |more: Value| {
        let mut connects = json!({ "subject": ann, "field": job });
        connects
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        connects
    };
    let ids = one_after_the_other(store, &me, 4, |n| {
        json!({ "content": n, "connects": match n {
            0 => fact(json!({ "starts_at": "#recording", "derived_from": ann })),
            1 => fact(json!({ "replaces": "$", "derived_from": job })),
            _ => fact(json!({ "replaces": "$" })),
        } })
    });
    let roles = ["starts_at", "ends_at", "claimed_in", "derived_from", "follows"];
    let get = json!({ "do": "get", "ids": ids, "view": "work", "takes_over": roles });
    let got = ok(store, get.clone());
    let start = got["datums"][0]["connects"]["starts_at"].clone();
    assert!(
        start[0].is_string() && got["datums"][0]["takes_over"].is_null(),
        "R1110: {got}"
    );
    assert_eq!(
        got["datums"][1]["takes_over"],
        json!({ "starts_at": start, "derived_from": [ann] }),
        "R1110"
    );
    let takes_over = json!({ "starts_at": start, "derived_from": [job] });
    assert_eq!(got["datums"][3]["takes_over"], takes_over, "R1110");
    let state =
        json!({ "do": "state", "thing": ann, "others_too": true, "takes_over": roles, "asked": { "view": "work" } });
    let told = ok(store, state.clone());
    assert_eq!(told["state"][0]["facts"][0]["takes_over"], takes_over, "R1110");
    assert_eq!(told["state"][0]["others"][2]["takes_over"], takes_over, "R1110");
    // Only the roles that are asked for, and none without.
    for mut question in [get, state] {
        let facts = |told: &Value| match told["datums"].is_null() {
            true => told["state"][0]["facts"][0].clone(),
            false => told["datums"][3].clone(),
        };
        question["takes_over"] = json!(["starts_at"]);
        let told = ok(store, question.clone());
        assert_eq!(facts(&told)["takes_over"], json!({ "starts_at": start }), "R1110");
        question["takes_over"] = json!([]);
        let told = ok(store, question.clone());
        assert!(facts(&told)["takes_over"].is_null(), "R1110: {told}");
        question["takes_over"] = json!(["subject"]);
        assert_eq!(refused(store, question)["cause"], "not-understood", "R1110");
    }
    // What counts is said by a view.
    let without = json!({ "do": "get", "ids": ids, "takes_over": roles });
    assert_eq!(refused(store, without)["cause"], "not-understood", "R1110");
}

/// What another value was before is beside the named one too, so an edit leaves what stands in its place.
#[test]
fn an_edit_leaves_a_value_beside_it_that_was_corrected() {
    let store = &mut Memory::default();
    let made = ok(
        store,
        json!({ "do": "new-view", "name": "work", "by": "Ann", "include": ["Ann"] }),
    );
    let ann = made["by"].clone();
    let others = json!([{ "content": "Bob" }, { "content": "Cleo" }]);
    let others = ok(store, json!({ "do": "capture", "by": ann, "datums": others }))["ids"].clone();
    let (bob, cleo) = (&others[0], &others[1]);
    let named = ok(
        store,
        json!({ "do": "capture", "by": ann, "datums": [{ "key": "dan", "content": "Dan" }, { "key": "job", "content": "job" }] }),
    );
    let (dan, job) = (&named["keys"]["dan"], &named["keys"]["job"]);
    let mut keep = |by: &Value, content: &str, role: &str, of: &Value| {
        let mut connects = json!({ "subject": dan, "field": job });
        if role == "withdraws" {
            connects = json!({ "withdraws": of });
        } else if !role.is_empty() {
            connects[role] = of.clone();
        }
        if role == "follows" {
            connects["starts_at"] = "#recording".into();
        }
        let datum = json!({ "content": content, "connects": connects });
        ok(store, json!({ "do": "capture", "by": by, "datums": [datum] }))["ids"][0].clone()
    };
    let cook = keep(bob, "cook", "", &Value::Null);
    let vet = keep(bob, "vet", "follows", &cook);
    let pilot = keep(&ann, "pilot", "follows", &vet);
    keep(bob, "", "withdraws", &vet);
    let corrected = keep(cleo, "cook2", "replaces", &cook);
    let holds = |store: &mut Memory| {
        let told = ok(
            store,
            json!({ "do": "state", "thing": dan, "field": job, "asked": { "view": "work" } }),
        );
        let facts = told["state"][0]["facts"].as_array().unwrap().clone();
        facts.into_iter().map(|one| one["id"].clone()).collect::<Vec<_>>()
    };
    let mut all = vec![corrected.clone(), pilot.clone()];
    all.sort_by_key(Value::to_string);
    let mut now = holds(store);
    now.sort_by_key(Value::to_string);
    assert_eq!(now, all, "both hold");
    let edited = ok(
        store,
        json!({ "do": "edit", "fact": pilot, "content": "driver", "by": ann, "view": "work", "meaning": "happened", "starts": "2021-01-01" }),
    );
    let now = holds(store);
    assert!(
        now.contains(&corrected) && now.contains(&edited["fact"]) && now.len() == 2,
        "capture#R1037: {now:?}"
    );
}

#[test]
fn a_question_for_a_state_names_the_facts_that_it_wants() {
    let store = &mut Memory::default();
    let (me, ann, job) = ann_with_a_job(store);
    let connects = |role: &str| json!({ "subject": ann, "field": job, role: "$" });
    let ids = one_after_the_other(store, &me, 4, |n| match n {
        0 => json!({ "content": 0, "connects": { "subject": ann, "field": job } }),
        _ => json!({ "content": n, "connects": connects("replaces") }),
    });
    let later = json!([
        { "key": "then", "content": "2099-01-01T00:00:00Z" },
        { "key": "plan", "content": "boss", "connects": { "subject": ann, "field": job, "follows": ids[3], "starts_at": "#then" } },
    ]);
    let made = ok(store, json!({ "do": "capture", "by": me, "datums": later }));
    let plan = &made["keys"]["plan"];
    let about = |more: Value| {
        let mut request = json!({ "do": "state", "thing": ann, "asked": { "view": "work" } });
        request
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        request
    };
    let named = |all: &Value| -> Vec<Value> { all.as_array().unwrap().iter().map(|one| one["id"].clone()).collect() };
    let whole = ok(store, about(json!({ "others_too": true })));
    assert_eq!(
        whole["state"][0]["others"].as_array().unwrap().len(),
        4,
        "R1033: {whole}"
    );
    let only = ok(store, about(json!({ "others_too": true, "only": [ids[1]] })));
    let mut expected = whole["state"][0].clone();
    expected["facts"] = json!([]);
    expected["others"] = json!([whole["state"][0]["others"][1]]);
    assert_eq!(only["state"], json!([expected]), "R1111");
    let only = ok(store, about(json!({ "others_too": true, "only": [ids[3]] })));
    assert_eq!(only["state"][0]["facts"], whole["state"][0]["facts"], "R1111");
    assert_eq!(only["state"][0]["others"], json!([]), "R1111");
    let planned = ok(store, about(json!({ "planned_too": true })));
    assert_eq!(named(&planned["state"][0]["facts"]), [ids[3].clone()], "R1111");
    assert_eq!(planned["state"][0]["others"][0]["id"], *plan, "R1111");
    assert_eq!(planned["state"][0]["others"].as_array().unwrap().len(), 1, "R1111");
    for wrong in [
        json!({ "only": [ids[0]] }),
        json!({ "count_to": 3 }),
        json!({ "others_too": true, "planned_too": true }),
        json!({ "others_too": true, "most": 3 }),
    ] {
        assert_eq!(ask(store, about(wrong)), Err("not-understood".into()), "R1111, R1112");
    }
}

#[test]
fn a_question_for_a_state_gives_the_first_facts_and_counts_the_rest() {
    let store = &mut Memory::default();
    let (me, ann, _) = ann_with_a_job(store);
    let fields = one_after_the_other(store, &me, 10, |n| json!({ "content": format!("field {n}") }));
    let facts = one_after_the_other(
        store,
        &me,
        20,
        |n| json!({ "content": n, "connects": { "subject": ann, "field": fields[n / 2] } }),
    );
    let asked = json!({ "view": "work" });
    let whole = ok(store, json!({ "do": "state", "thing": ann, "asked": asked }));
    assert_eq!(whole["state"].as_array().unwrap().len(), 10);
    let first = |state: &Value| -> Vec<Value> {
        let all = state["state"].as_array().unwrap().iter();
        all.flat_map(|field| field["facts"].as_array().unwrap().clone())
            .collect()
    };
    assert_eq!(first(&whole).len(), 10, "{facts:?}");
    let part = |store: &mut Memory, most: usize, count_to: Option<usize>| {
        let request = json!({ "do": "state", "thing": ann, "most": most, "count_to": count_to, "asked": asked });
        ok(store, request)
    };
    let some = part(store, 3, None);
    assert_eq!(first(&some), first(&whole)[..3], "R1112");
    assert_eq!(
        (&some["count"], &some["counted_all"]),
        (&json!(10), &json!(true)),
        "R1112: {some}"
    );
    assert_eq!(
        (&some["planned_count"], &some["scopes"]),
        (&json!(0), &json!([null])),
        "R1112: {some}"
    );
    let some = part(store, 3, Some(5));
    assert_eq!(
        (&some["count"], &some["counted_all"]),
        (&json!(5), &json!(false)),
        "R1112: {some}"
    );
    let some = part(store, 3, Some(10));
    assert_eq!(
        (&some["count"], &some["counted_all"]),
        (&json!(10), &json!(true)),
        "R1112: {some}"
    );
}

#[test]
fn a_replaced_text_is_in_no_name_of_what_holds() {
    let store = &mut Memory::default();
    let view = json!({ "do": "new-view", "name": "work", "by": "me", "include": ["me"] });
    let me = ok(store, view)["by"].clone();
    let post = json!({ "do": "capture", "by": me, "datums": [
        { "key": "decisions", "content": "Decisions" },
        { "key": "one" },
        { "key": "says", "content": "Linux only", "connects": { "subject": "#one", "field": "dna:text" } },
        { "content": 1, "connects": { "member": "#one", "set": "#decisions" } },
    ]});
    let posted = ok(store, post);
    let key = |key: &str| posted["keys"][key].clone();
    let asked = json!({ "view": "work" });
    let questions = [
        json!({ "do": "members", "set": key("decisions"), "fields": ["dna:text"], "asked": asked }),
        json!({ "do": "state", "thing": key("one"), "asked": asked }),
        json!({ "do": "state", "thing": key("one"), "field": "dna:text", "asked": asked }),
    ];
    let mut fact = key("says");
    let texts = ["Linux and macOS", "Linux, macOS and Windows"];
    for (meaning, text) in ["happened", "recorded-wrongly"].into_iter().zip(texts) {
        let edit = json!({ "do": "edit", "fact": fact, "content": text, "meaning": meaning, "by": me, "view": "work" });
        let old = std::mem::replace(&mut fact, ok(store, edit)["fact"].clone());
        for question in &questions {
            let answer = ok(store, question.clone());
            let names = &answer["names"];
            assert!(names[old.as_str().unwrap()].is_null(), "R1102: {names}");
            assert_eq!(names[fact.as_str().unwrap()], text, "R1102");
            assert!(!answer.to_string().contains("Linux only"), "R1102: {answer}");
            // The identity stays, so that the old one can be asked for.
            assert!(answer.to_string().contains(old.as_str().unwrap()), "R1102: {answer}");
        }
        let got = ok(store, json!({ "do": "get", "ids": [old] }));
        assert!(got["datums"][0]["content"].is_string(), "R1102");
    }
    // An edit from an earlier time names the old one as `added_beside` too.
    let edit = json!({ "do": "edit", "fact": fact, "content": "Any system", "meaning": "happened", "by": me, "view": "work", "starts": "2026-01-01" });
    let edited = ok(store, edit);
    let old = fact.as_str().unwrap();
    let got = ok(store, json!({ "do": "get", "ids": [edited["fact"]] }));
    assert_eq!(
        got["datums"][0]["connects"]["added_beside"],
        json!([old]),
        "capture#R1036"
    );
    for question in &questions {
        let names = ok(store, question.clone())["names"].clone();
        assert!(names[old].is_null(), "R1102: {names}");
        assert_eq!(names[edited["fact"].as_str().unwrap()], "Any system", "R1102");
    }
    // A question about the past gives what held then.
    for mut question in questions {
        question["asked"]["recorded_by"] = posted["point"].clone();
        let answer = ok(store, question);
        assert_eq!(answer["names"][key("says").as_str().unwrap()], "Linux only", "R1102");
    }
}

#[test]
fn a_source_that_the_view_leaves_out_gives_way_to_an_edit_beside_it() {
    for ben in ["corrects", "corrects, and the edit names the first", "plans"] {
        let store = &mut Memory::default();
        let new_view = |store: &mut Memory, name: &str, by: Value, include: Value| {
            ok(
                store,
                json!({ "do": "new-view", "name": name, "by": by, "include": include }),
            )["by"]
                .clone()
        };
        let me = new_view(store, "mine", json!("me"), json!(["me"]));
        let bens = new_view(store, "bens", json!("Ben"), json!(["Ben"]));
        new_view(store, "both", me.clone(), json!(["mine", "bens"]));
        let made = ok(
            store,
            json!({ "do": "capture", "view": "mine", "by": me, "datums": [{ "key": "ada", "content": "Ada" }, { "key": "job", "content": "job" }] }),
        );
        let (ada, field) = (&made["keys"]["ada"], &made["keys"]["job"]);
        let posted = ok(
            store,
            json!({ "do": "capture", "view": "bens", "by": bens, "datums": [
            { "key": "job", "content": "nurse", "connects": { "subject": ada, "field": field } },
        ] }),
        );
        let job = &posted["keys"]["job"];
        let mut edit = json!({ "do": "edit", "fact": job, "content": "Nurse", "by": bens, "view": "bens", "meaning": "recorded-wrongly" });
        if ben == "plans" {
            edit["meaning"] = "happened".into();
            edit["starts"] = "2031-01-01".into();
        }
        let corrected = ok(store, edit);
        let named = if ben == "corrects" { &corrected["fact"] } else { job };
        let made = ok(
            store,
            json!({ "do": "capture", "view": "mine", "by": me, "datums": [
                { "key": "text", "content": "A nurse", "connects": { "subject": ada, "field": "dna:text", "derived_from": job } },
            ] }),
        );
        let text = &made["keys"]["text"];
        // The view does not have what Ben said there, which my edit follows all the same.
        let done = ok(
            store,
            json!({ "do": "edit", "fact": text, "content": "A pilot", "by": me, "view": "mine", "meaning": "happened",
                "also": [{ "fact": named, "content": "pilot" }] }),
        );
        let pilot = &done["also"][0];
        assert_eq!(
            done["sources_moved"],
            json!([{ "datum": job, "now": [pilot] }]),
            "R1074"
        );
        assert!(done.get("sources_left_out").is_none(), "R1074");
        for view in ["mine", "both"] {
            let told = ok(
                store,
                json!({ "do": "fresh", "answers": [done["fact"]], "asked": { "view": view } }),
            );
            assert_eq!(told["answers"][0]["state"], "fresh", "R1074: {ben}: {view}: {told}");
        }
    }
}

#[test]
fn what_an_erasure_would_take_is_asked_without_writing() {
    // R1164.
    let store = &mut Memory::default();
    let (me, _, message) = a_message(store);
    let erase = json!({ "do": "erase", "datums": [message], "what": "whole", "by": me, "view": "chat" });
    let mut tell = erase.clone();
    tell["only_tell"] = true.into();
    let tell: api::Request = serde_json::from_value(tell).unwrap();
    let erase: api::Request = serde_json::from_value(erase).unwrap();
    assert!(!tell.changes_the_store() && erase.changes_the_store());
    let told = api::read(store, &tell, 0).unwrap();
    assert_eq!(told["erased"].as_array().unwrap().len(), 2, "R1164: {told}");
}

/// Nobody gives anything a name that begins as only the names of DNA do, but for what a raw capture holds (store#R1279).
#[test]
fn a_request_gives_no_name_in_the_form_of_a_name_of_dna() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "new-view", "name": "chat", "by": "me", "include": ["me"] }),
    )["by"]
        .clone();
    let made = json!([
        { "key": "it", "content": "Tom" },
        { "key": "name", "content": "Tom", "connects": { "subject": "#it", "field": "dna:name" } },
        { "key": "raw", "content": "dna:colour" },
    ]);
    let made = ok(store, json!({ "do": "capture", "by": me, "datums": made }));
    let (it, name) = (&made["keys"]["it"], &made["keys"]["name"]);
    let before = Network::last(store).unwrap();
    for request in [
        json!({ "do": "new-view", "name": "dna:mine", "by": me }),
        json!({ "do": "new-view", "name": "other", "by": "DNA:Kim" }),
        json!({ "do": "new-view", "name": "other", "by": me, "include": ["dna_x:y"] }),
        json!({ "do": "change-view", "view": "chat", "by": me, "include": ["dna:kim"] }),
        json!({ "do": "post", "thread": it, "text": "hi", "by": "dna:kim" }),
        json!({ "do": "edit", "fact": name, "content": "dna:tom", "by": me }),
    ] {
        let failure = refused(store, request.clone());
        assert_eq!(
            failure["cause"], "not-a-name",
            "store#R1279: {request}: {}",
            failure["message"]
        );
    }
    assert_eq!(Network::last(store).unwrap(), before, "nothing was recorded");
    ok(
        store,
        json!({ "do": "new-view", "name": "DNA: The Secret of Life", "by": me, "include": [me] }),
    );
}

/// capture#R1403: the author of a post is looked for as the author of a new view is.
#[test]
fn a_post_by_a_name_is_by_the_one_who_has_it() {
    let store = &mut Memory::default();
    let made = ok(store, json!({ "do": "new-view", "name": "work", "by": "me" }));
    let me = made["by"].clone();
    let ben = ok(store, json!({ "do": "new-view", "name": "other", "by": "Ben" }))["by"].clone();
    let datums = json!([
        { "key": "thread" },
        { "key": "text", "content": "benny" },
        { "connects": { "alias": "#text", "of": ben } },
    ]);
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "view": "other", "datums": datums }),
    );
    let thread = made["keys"]["thread"].clone();
    let post = |by: &str| json!({ "do": "post", "thread": thread, "text": "hi", "by": by, "view": "work" });

    let ada = ok(store, post("Ada"))["by"].clone();
    assert_eq!(ok(store, post("Ada"))["by"], ada, "somebody new is made once");
    let before = Network::last(store).unwrap().unwrap().id;
    assert_eq!(ok(store, post("me"))["by"], me);
    // Ben is only in the other view, and a new view finds him there too.
    assert_eq!(ok(store, post("Ben"))["by"], ben);
    assert_eq!(ok(store, post("benny"))["by"], ben, "by an alias");
    let after = Network::last(store).unwrap().unwrap().id;
    let new_view = |name: &str, by: &str| json!({ "do": "new-view", "name": name, "by": by });
    for (name, by, is) in [("a", "Ada", &ada), ("b", "Ben", &ben), ("c", "benny", &ben)] {
        assert_eq!(&ok(store, new_view(name, by))["by"], is);
    }
    assert_eq!(after, before.later(12), "three posts, and nobody new");
    assert_ne!(ok(store, post("ada"))["by"], ada, "letter case counts");

    // With two of the name, both requests are refused, with the same words.
    let another = json!({ "do": "capture", "by": me, "view": "other", "datums": [{ "content": "Ada" }] });
    let another = ok(store, another)["ids"][0].clone();
    let last = Network::last(store).unwrap();
    let failure = refused(store, post("Ada"));
    assert_eq!(failure["cause"], "several-named", "{failure}");
    assert_eq!(failure["found"], json!([ada, another]), "{failure}");
    assert_eq!(failure, refused(store, new_view("d", "Ada")));
    // `#` is how a request names a part of itself (store#R25).
    for request in [post("#t"), new_view("d", "#t")] {
        assert_eq!(refused(store, request.clone())["cause"], "not-a-name", "{request}");
    }
    assert_eq!(Network::last(store).unwrap(), last, "nothing was recorded");

    // One that has such a name already is still found.
    let old = json!({ "do": "capture", "by": me, "view": "work", "datums": [{ "content": "#old" }] });
    let old = ok(store, old)["ids"][0].clone();
    assert_eq!(ok(store, post("#old"))["by"], old);
}

/// capture#R1404: `#recording` names the recording, so no datum of the capture can be named so.
#[test]
fn no_datum_of_a_capture_has_the_key_recording() {
    let store = &mut Memory::default();
    let me = ok(store, json!({ "do": "new-view", "name": "work", "by": "me" }))["by"].clone();
    let last = Network::last(store).unwrap();
    let capture = |key: &str| {
        json!({ "do": "capture", "by": me, "view": "work", "datums": [
            { "key": key, "content": "x" },
            { "content": "y", "connects": { "subject": format!("#{key}"), "field": "dna:text" } },
        ] })
    };
    let failure = refused(store, capture("recording"));
    assert_eq!(failure["cause"], "not-a-name", "{failure}");
    assert_eq!(Network::last(store).unwrap(), last, "nothing was recorded");
    ok(store, capture("recordings"));
}

/// ask#R1001: each alias is given, whatever it looks like. A raw capture can record one that has the form of an identity.
#[test]
fn an_alias_that_looks_like_an_identity_that_is_not_held_is_listed() {
    let store = &mut Memory::default();
    let me = ok(store, json!({ "do": "new-view", "name": "work", "by": "me" }))["by"].clone();
    let mark = me.as_str().unwrap().split('/').next().unwrap().to_owned();
    let text = format!("{mark}/9999");
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "view": "work", "datums": [
            { "key": "ann", "content": "Ann" },
            { "key": "text", "content": text },
            { "connects": { "alias": "#text", "of": "#ann" } },
        ] }),
    );
    let ann = &made["keys"]["ann"];
    for asked in [json!({ "view": "work" }), json!({ "view": "work", "all": true })] {
        let told = ok(store, json!({ "do": "aliases", "of": ann, "asked": asked }));
        assert_eq!(told["aliases"][0]["alias"], text, "R1001");
        assert_eq!(told["names"][ann.as_str().unwrap()], "Ann");
        assert!(told["names"].get(&text).is_none(), "{told}");
    }
}

/// store#R1202, ask#R1033: a question that asks for the others too sees all that ever had a place in the view, and also reads
/// what holds so. This fact held in 2021. Its removal is in effect by now, so without the history the view has no `ben`, and
/// not the fact about both.
#[test]
fn what_holds_is_not_told_as_one_of_the_others() {
    let store = &mut Memory::default();
    let me = ok(store, json!({ "do": "new-view", "name": "work", "by": "me" }))["by"].clone();
    let made = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [
            { "key": "ann", "content": "Ann" }, { "key": "ben", "content": "Ben" }, { "key": "met", "content": "met" },
            { "key": "then", "content": "2021-01-01" }, { "key": "later", "content": "2026-01-01" },
            { "key": "fact", "content": "in Rome", "connects": { "subject": ["#ann", "#ben"], "field": "#met" } },
        ]}),
    );
    let keys = &made["keys"];
    ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [
            { "connects": { "removes": keys["fact"], "starts_at": keys["later"] } },
            { "connects": { "removes": keys["ben"] } },
        ]}),
    );
    for at in [&keys["then"], &json!("2021-01-01")] {
        let asked = json!({ "view": "work", "at": at });
        for only in [Value::Null, json!([keys["fact"]])] {
            let state =
                json!({ "do": "state", "thing": keys["ann"], "others_too": true, "only": only, "asked": asked });
            let state = ok(store, state)["state"][0].clone();
            assert_eq!(state["facts"][0]["id"], keys["fact"], "{at}: {state}");
            assert_eq!(state["others"], json!([]), "{at}: {state}");
        }
    }
}
