//! Requests as a caller writes them.

use dna::{api, memory::Memory};
use serde_json::{json, Value};

const NOW: i64 = 1_800_000_000_000_000;

fn ask(store: &mut Memory, request: Value) -> Result<Value, String> {
    let request: api::Request = serde_json::from_value(request).map_err(|error| error.to_string())?;
    api::run(store, &request, NOW).map_err(|failure| failure.cause.into())
}

fn ok(store: &mut Memory, request: Value) -> Value {
    ask(store, request.clone()).unwrap_or_else(|failure| panic!("{failure}: {request}"))
}

#[test]
fn a_thread_from_start_to_erasure() {
    let store = &mut Memory::default();
    let set_up = ok(
        store,
        json!({ "do": "set-up", "name": "chat", "by": "council", "voices": ["council"] }),
    );
    let me = set_up["by"].clone();
    let post = json!({ "do": "capture", "by": me, "datums": [
        { "key": "thread", "content": "launch" },
        { "key": "text", "content": "text" },
        { "key": "message" },
        { "key": "says", "content": "shall we?", "connects": { "subject": "#message", "field": "#text" } },
        { "content": 1, "connects": { "member": "#message", "set": "#thread" } },
    ]});
    let posted = ok(store, post);
    let key = |key: &str| posted["keys"][key].clone();
    let thread =
        json!({ "do": "members", "set": key("thread"), "fields": [key("text")], "asked": { "instance": "chat" } });
    let said = |answer: &Value| answer["sets"][0]["members"][0]["state"][0]["facts"][0]["content"].clone();
    let answer = ok(store, thread.clone());
    assert_eq!(said(&answer), "shall we?");
    assert_eq!(answer["sets"][0]["members"][0]["id"], key("message"));
    assert_eq!(answer["names"][me.as_str().unwrap()], "council");
    let fact = &answer["sets"][0]["members"][0]["state"][0]["facts"][0];
    assert_eq!(fact["source"], me, "R282");

    let edit = json!({ "do": "edit", "fact": key("says"), "content": "Shall we?", "by": me, "instance": "chat" });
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
        json!({ "do": "set-up", "name": "x", "by": "me", "voices": ["me"] }),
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
        json!("memory/1000"),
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
        json!({ "do": "set-up", "name": "x", "by": "me", "voices": ["me"] }),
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
            json!({ "do": "capture", "by": "other/1000", "datums": one }),
            "another-store",
        ),
        (json!({ "do": "capture", "by": "me", "datums": one }), "not-an-identity"),
        (json!({ "do": "capture", "by": "#who", "datums": one }), "no-such-key"),
        (json!({ "do": "state", "thing": me }), "no-instance"),
        (
            json!({ "do": "state", "thing": me, "asked": { "instance": "y" } }),
            "not-an-instance",
        ),
        (
            json!({ "do": "state", "thing": "memory/9999", "asked": { "instance": "x" } }),
            "not-held",
        ),
        (
            json!({ "do": "state", "thing": me, "asked": { "instance": "x", "recorded_by": "9000" } }),
            "later-than-now",
        ),
        (
            json!({ "do": "set-up", "name": "x", "by": me, "voices": [me] }),
            "name-in-use",
        ),
        (json!({ "do": "set-up", "name": "z", "by": me }), "no-voice"),
        (json!({ "do": "set-up", "name": "z", "voices": [me] }), "no-author"),
        (
            json!({ "do": "set-up", "name": "z", "by": "memory/9999", "voices": [me] }),
            "missing",
        ),
        (
            json!({ "do": "set-up", "name": "z", "by": me, "voices": ["other/1000"] }),
            "another-store",
        ),
        (json!({ "do": "drop", "by": me, "instance": "x" }), "nothing-may-drop"),
        (json!({ "do": "erase", "by": me, "datums": ["subject"] }), "not-allowed"),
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
        json!({ "do": "set-up", "name": "x", "by": "me", "voices": ["me"] }),
    )["by"]
        .clone();
    let mut datums = vec![
        json!({ "key": "thread" }),
        json!({ "content": "launch", "connects": { "subject": "#thread", "field": "name" } }),
    ];
    for at in 0..7 {
        datums.push(json!({ "key": format!("m{at}") }));
        datums.push(
            json!({ "content": format!("text {at}"), "connects": { "subject": format!("#m{at}"), "field": "text" } }),
        );
        datums.push(json!({ "content": at, "connects": { "member": format!("#m{at}"), "set": "#thread" } }));
    }
    let made = ok(store, json!({ "do": "capture", "by": me, "datums": datums }));
    let thread = made["keys"]["thread"].clone();
    let ask = |from: &str| {
        json!({ "do": "members", "set": thread, "fields": ["text"],
        "part": { "from": from, "most": 3 }, "asked": { "instance": "x" } })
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
    other["asked"]["voices"] = "every".into();
    assert_eq!(ask_cause(store, other), "another-question");
    let mut other = ask(&next);
    other["set"] = me.clone();
    assert_eq!(ask_cause(store, other), "another-question");
    assert_eq!(ask_cause(store, ask("e...1.1.1")), "another-question");
    assert_eq!(ask_cause(store, ask("rubbish")), "another-question");

    let connecting = json!({ "do": "connecting", "connects": [{ "to": thread, "role": "set" }],
        "part": { "from": "last", "most": 2 }, "asked": { "instance": "x" } });
    let answer = ok(store, connecting);
    assert_eq!(answer["answers"][0]["datums"].as_array().unwrap().len(), 2);
    assert_eq!(answer["names"][thread.as_str().unwrap()], "launch", "a name is a fact");
    let next = &answer["answers"][0]["next"];
    let going_on = |role: &str, corrected_too: bool| {
        json!({ "do": "connecting", "connects": [{ "to": thread, "role": role }], "corrected_too": corrected_too,
            "part": { "from": next, "most": 2 }, "asked": { "instance": "x" } })
    };
    ok(store, going_on("set", false));
    assert_eq!(ask_cause(store, going_on("subject", false)), "another-question", "R274");
    assert_eq!(ask_cause(store, going_on("set", true)), "another-question", "R274");
}

fn ask_cause(store: &mut Memory, request: Value) -> String {
    ask(store, request).unwrap_err()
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
        json!({ "do": "set-up", "name": "x", "by": "me", "voices": ["me"] }),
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
        ask(store, json!({ "do": "recent", "before": "memory/5" })),
        Err("not-held".into())
    );
}

#[test]
fn a_post_comes_last_and_threads_come_newest_first() {
    let store = &mut Memory::default();
    let me = ok(
        store,
        json!({ "do": "set-up", "name": "x", "by": "me", "voices": ["me"] }),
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
        let answer = ok(store, json!({ "do": "threads", "asked": { "instance": "x" } }));
        answer["answers"][0]["threads"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["id"].clone())
            .collect()
    };
    assert_eq!(listed(store), [b.clone(), a.clone()]);
    // The instance does not count this new person, so the order of the threads stays.
    let guest = ok(
        store,
        json!({ "do": "post", "thread": a, "text": "hi", "by": "guest", "answers": first["message"] }),
    );
    assert_ne!(guest["by"], me);
    assert_eq!(listed(store), [b, a.clone()]);

    let read = |voices: Value| json!({ "do": "members", "set": a, "fields": ["text"], "asked": { "instance": "x", "voices": voices } });
    let all = ok(store, read("every".into()));
    let members = all["sets"][0]["members"].as_array().unwrap();
    assert_eq!(
        (&members[1]["id"], &members[2]["id"]),
        (&first["message"], &guest["message"])
    );
    assert_eq!(
        (&members[1]["types"], &members[2]["types"]),
        (&json!(["direction"]), &json!([]))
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
        json!({ "do": "set-up", "name": "x", "by": "me", "voices": ["me"] }),
    )["by"]
        .clone();
    let datums = json!([
        { "key": "cast" }, { "key": "story" }, { "key": "ann" }, { "key": "ben" }, { "key": "age", "content": "age" },
        { "content": "Ann", "connects": { "subject": "#ann", "field": "name" } },
        { "content": 30, "connects": { "subject": "#ann", "field": "#age", "claimed in": "#story" } },
        { "content": 1, "connects": { "member": "#ann", "set": "#cast" } },
        { "content": 2, "connects": { "member": "#ben", "set": "#cast" } },
        { "content": 1, "connects": { "member": "#ann", "set": "#cast", "claimed in": "#story" } },
    ]);
    let keys = ok(store, json!({ "do": "capture", "by": me, "datums": datums }))["keys"].clone();
    let (age, story) = (&keys["age"], &keys["story"]);
    let asked = json!({ "instance": "x", "scopes": [null, story] });
    let mut members = json!({ "do": "members", "set": keys["cast"], "fields": ["name", age], "asked": asked });
    let whole = ok(store, members.clone());
    members["part"] = json!({ "from": "first", "most": 9 });
    let part = ok(store, members);
    let mut seen = vec![];
    for sets in [&whole["sets"], &part["sets"]] {
        for set in sets.as_array().unwrap() {
            for member in set["members"].as_array().unwrap() {
                for (at, field) in [&json!("name"), age].into_iter().enumerate() {
                    let state = json!({ "do": "state", "thing": member["id"], "field": field,
                        "asked": { "instance": "x", "scopes": [set["scope"]] } });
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
        json!({ "do": "set-up", "name": "x", "by": "me", "voices": ["me"] }),
    )["by"]
        .clone();
    let mut datums = vec![json!({ "key": "set" })];
    for at in 0..1001 {
        datums.push(json!({ "key": format!("m{at}") }));
        datums.push(json!({ "content": at, "connects": { "member": format!("#m{at}"), "set": "#set" } }));
    }
    let made = ok(store, json!({ "do": "capture", "by": me, "datums": datums }));
    let set = &made["keys"]["set"];
    let asked = json!({ "instance": "x" });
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
    let both = json!({ "instance": "x", "scopes": [set, null] });
    let steps = json!({ "do": "steps", "from": set, "ways": ways, "most": 5, "asked": both });
    let steps = ok(store, steps);
    let reached = |at: usize| count(&steps["answers"][at]["reached"]);
    assert_eq!((reached(0), reached(1)), (0, 5), "R266: for each scope");
}

/// A store with a message in a thread, whose words were corrected once, and what others attached to it.
fn a_message(store: &mut Memory) -> (Value, Value, Value) {
    let set_up = json!({ "do": "set-up", "name": "chat", "by": "me", "voices": ["me", "other"] });
    let me = ok(store, set_up)["by"].clone();
    let voices = ok(store, json!({ "do": "instances" }))["instances"][0]["voices"].clone();
    let thread = ok(
        store,
        json!({ "do": "capture", "by": me, "datums": [{ "content": "launch" }] }),
    );
    let post = json!({ "do": "post", "thread": thread["ids"][0], "by": me, "text": "the key is 1234" });
    (me, voices[1].clone(), ok(store, post)["message"].clone())
}

fn the_text(store: &mut Memory, message: &Value) -> Value {
    let state = json!({ "do": "state", "thing": message, "field": "text", "asked": { "instance": "chat" } });
    ok(store, state)["state"][0]["facts"][0].clone()
}

#[test]
fn an_erasure_says_what_still_holds_content() {
    // R404, R432.
    let store = &mut Memory::default();
    let (me, other, message) = a_message(store);
    let words = the_text(store, &message)["id"].clone();
    let note = json!({ "do": "capture", "by": other, "datums": [{ "content": "a note", "connects": { "derived from": message } }] });
    let note = ok(store, note)["ids"][0].clone();
    let erase = json!({ "do": "erase", "datums": [message], "by": me });
    let left = json!([
        { "id": words, "role": "subject", "field": "text" },
        { "id": note, "role": "derived from", "field": null },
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
        "do": "edit", "fact": first, "content": "the key is gone", "by": me, "instance": "chat", "meaning": "recorded-wrongly",
    });
    let second = ok(store, edit)["fact"].clone();
    let name = json!({ "do": "capture", "by": me, "datums": [{ "content": "kept", "connects": { "subject": message, "field": "name" } }] });
    let name = ok(store, name)["ids"][0].clone();
    let answer = ok(
        store,
        json!({ "do": "erase", "datums": [message], "fields": ["text"], "by": me }),
    );
    assert_eq!(answer["erased"], json!([message, first, second]), "every version");
    assert_eq!(
        answer["left"],
        json!([{ "id": name, "role": "subject", "field": "name" }])
    );
    let held = ok(store, json!({ "do": "get", "ids": [first, second, name] }));
    let gone = |at: usize| held["datums"][at]["gone"].clone();
    assert_eq!(
        (gone(0), gone(1), gone(2)),
        (json!("erased"), json!("erased"), json!(null))
    );
}

#[test]
fn an_erasure_through_a_field_leaves_what_is_not_theirs_and_names_it() {
    // R431, R432.
    let store = &mut Memory::default();
    let (me, other, _) = a_message(store);
    let mine = ok(
        store,
        json!({ "do": "capture", "by": other, "datums": [{ "key": "it", "content": "x" }, { "content": "said by me", "connects": { "subject": "#it", "field": "text" } }] }),
    );
    let theirs = json!({ "do": "capture", "by": me, "datums": [{ "content": "said by another", "connects": { "subject": mine["ids"][0], "field": "text" } }] });
    let theirs = ok(store, theirs);
    let erase = json!({ "do": "erase", "datums": [mine["ids"][0]], "fields": ["text"], "by": other });
    let answer = ok(store, erase.clone());
    assert_eq!(answer["erased"], json!([mine["ids"][0], mine["ids"][1]]));
    let left = json!([{ "id": theirs["ids"][0], "role": "subject", "field": "text" }]);
    assert_eq!(answer["left"], left, "it is by someone else, so it stays");
    let mut named = erase.clone();
    named["datums"] = theirs["ids"].clone();
    assert_eq!(ask(store, named), Err("not-allowed".into()), "R410");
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
            json!({ "do": "erase", "datums": [message], "fields": ["text"], "by": me }),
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
        { "content": "in French", "connects": { "subject": words, "field": "text" } },
        { "connects": { "subject": message, "field": "name", "value": other } },
    ]});
    let more = ok(store, more)["ids"].clone();
    ok(store, json!({ "do": "erase", "datums": [message], "by": me }));
    let again = json!({ "do": "erase", "datums": [message], "fields": ["text"], "by": me });
    let answer = ok(store, again);
    assert_eq!(
        (&answer["already_erased"], &answer["erased"]),
        (&json!([message]), &json!([words]))
    );
    let left = json!([
        { "id": more[0], "role": "subject", "field": "text" },
        { "id": more[1], "role": "subject", "field": "name" },
    ]);
    assert_eq!(answer["left"], left);
}

#[test]
fn an_erasure_looks_at_ten_thousand_attached_datums() {
    // R432. The recording of the message is one of those that connect it, and so is its place.
    let store = &mut Memory::default();
    let (me, _, message) = a_message(store);
    let erase = json!({ "do": "erase", "datums": [message], "fields": ["text"], "by": me });
    let attach = |count: usize| {
        let empty: Vec<_> = (0..count).map(|_| json!({ "connects": { "part": message } })).collect();
        json!({ "do": "capture", "by": me, "datums": empty })
    };
    ok(store, attach(9_900));
    assert_eq!(ok(store, erase.clone())["more_left"], json!(false));
    ok(store, attach(200));
    assert_eq!(ok(store, erase)["more_left"], json!(true));
}
