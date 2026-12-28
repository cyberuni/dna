//! The inbox.

use super::names::Ada;
use serde_json::{json, Value};

#[test]
fn the_inbox_lists_what_waits_the_longest_first() {
    let ada = Ada::new();
    ada.done(&["view", "change", "chat", "--include", "Ben"]);
    let thread = ada.add(&["Launch", "--alias", "t/launch"]);
    let empty = ada.done(&["inbox", "--by", "Ben"]);
    assert!(
        empty.starts_with("messages: 0 messages wait for Ben\n"),
        "R892: {empty}"
    );
    let ben = ada.json(&["datum", "show", "Ben"])["datum"].clone();
    let post = |text: &str, awaits: &str| {
        let awaits = if awaits == "Ben" { ben.clone() } else { json!(ada.me) };
        ada.post(&thread, text, json!({ "awaits": [awaits] }))
    };
    let one = post("first?", "Ben");
    let two = post("second?", "Ben");
    post("for me", "Ada");
    let before = ada.last();
    let out = ada.done(&["inbox", "--by", "Ben"]);
    assert!(
        out.starts_with("messages[2]{id,threads,by,text,recorded_at}:\n"),
        "R892: {out}"
    );
    assert!(
        out.find("first?").unwrap() < out.find("second?").unwrap(),
        "R892: {out}"
    );
    assert!(out.contains(&thread) && out.contains(&ada.me), "R892: {out}");
    assert_eq!(ada.last(), before, "R892");

    let ids = |answer: Value| -> Vec<String> {
        let all = answer["messages"].as_array().unwrap().iter();
        all.map(|one| one["id"].as_str().unwrap().to_owned()).collect()
    };
    // The answer of somebody else leaves the message in the inbox. The answer of the one who is waited for takes it
    // out, and so does dealing with the wait.
    ada.post(&thread, "ask Ben", json!({ "answers": one }));
    assert_eq!(
        ids(ada.json(&["inbox", "--by", "Ben"])),
        [one.clone(), two.clone()],
        "R892"
    );
    ada.post(&thread, "yes", json!({ "answers": one, "by": ben }));
    assert_eq!(
        ids(ada.json(&["inbox", "--by", "Ben"])),
        std::slice::from_ref(&two),
        "R892"
    );
    let waits = json!({
        "do": "connecting", "asked": { "view": "chat" },
        "connects": [{ "role": "subject", "to": two }, { "role": "field", "to": "dna:awaits" }],
    });
    let wait = ada.json(&["do", &waits.to_string()])["answers"][0]["datums"][0]["id"].clone();
    let dealt = json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": [{ "content": true, "connects": { "subject": wait, "field": "dna:dealt_with" } }] });
    ada.done(&["do", &dealt.to_string()]);
    assert!(ids(ada.json(&["inbox", "--by", "Ben"])).is_empty(), "R892");

    // Somebody who is not included counts beside those who are, for their own inbox.
    let eve = ada.add(&["Eve"]);
    ada.post(&thread, "hello Eve", json!({ "awaits": [eve] }));
    assert_eq!(ids(ada.json(&["inbox", "--by", &eve])).len(), 1, "R892");
    // One of the offered commands answers the message, so this comes after what counts the inbox.
    ada.follow_all(&ada.run(&["inbox", "--by", &eve]));
    ada.done(&["view", "add", "second"]);
    let told = ada.place.run(&["inbox", "--by", &ada.me]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R892: {}",
        told.out
    );

    for at in 0..31 {
        post(&format!("m{at}"), "Ben");
    }
    let first = ada.run(&["inbox", "--by", "Ben"]);
    assert!(
        first.out.starts_with("messages[30]") && first.out.contains("\nmore: true\n"),
        "R581: {}",
        first.out
    );
    let next = first.help().into_iter().find(|one| one.contains("--full")).unwrap();
    assert!(ada.follow(&next).done().starts_with("messages[31]"), "R581: {next}");
    assert_eq!(ids(ada.json(&["inbox", "--by", "Ben"])).len(), 31, "R576");
}
