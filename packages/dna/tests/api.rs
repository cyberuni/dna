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
