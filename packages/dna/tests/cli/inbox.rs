//! The inbox, and kept answers.

use super::names::Ada;
use serde_json::{json, Value};

#[test]
fn the_inbox_lists_what_waits_the_longest_first() {
    let ada = Ada::new();
    ada.done(&["view", "change", "chat", "--include", "Ben"]);
    let thread = ada.add(&["--name", "Launch", "--handle", "t/launch"]);
    let empty = ada.done(&["inbox", "--by", "Ben"]);
    assert!(
        empty.starts_with("messages: 0 messages wait for Ben\n"),
        "R892: {empty}"
    );
    let post = |text: &str, awaits: &str| {
        let posted = ada.json(&["thread", "post", "t/launch", text, "--awaits", awaits]);
        posted["message"].as_str().unwrap().to_owned()
    };
    let one = post("first?", "Ben");
    let two = post("second?", "Ben");
    post("for me", "Ada");
    let before = ada.last();
    let out = ada.done(&["inbox", "--by", "Ben"]);
    assert!(out.starts_with("messages[2]{id,threads,by,text,at}:\n"), "R892: {out}");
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
    ada.done(&["thread", "post", &thread, "ask Ben", "--answers", &one, "--by", &ada.me]);
    assert_eq!(
        ids(ada.json(&["inbox", "--by", "Ben"])),
        [one.clone(), two.clone()],
        "R892"
    );
    ada.done(&["thread", "post", &thread, "yes", "--answers", &one, "--by", "Ben"]);
    assert_eq!(
        ids(ada.json(&["inbox", "--by", "Ben"])),
        std::slice::from_ref(&two),
        "R892"
    );
    let waits = json!({
        "do": "connecting", "asked": { "view": "chat" },
        "connects": [{ "role": "subject", "to": two }, { "role": "field", "to": "awaits" }],
    });
    let wait = ada.json(&["do", &waits.to_string()])["answers"][0]["datums"][0]["id"].clone();
    let dealt = json!({ "do": "capture", "by": ada.me, "datums": [{ "content": true, "connects": { "subject": wait, "field": "dealt with" } }] });
    ada.done(&["do", &dealt.to_string()]);
    assert!(ids(ada.json(&["inbox", "--by", "Ben"])).is_empty(), "R892");

    // Somebody who is not included counts beside those who are, for their own inbox.
    let eve = ada.add(&["--name", "Eve"]);
    ada.done(&["thread", "post", &thread, "hello Eve", "--awaits", &eve]);
    assert_eq!(ids(ada.json(&["inbox", "--by", &eve])).len(), 1, "R892");
    // One of the offered commands answers the message, so this comes after what counts the inbox.
    ada.follow_all(&ada.run(&["inbox", "--by", &eve]));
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

#[test]
fn a_kept_answer_names_what_it_was_worked_out_from() {
    let ada = Ada::new();
    let ann = ada.add(&["--name", "Ann", "--handle", "who/ann"]);
    let out = ada.done(&["answer", "keep", "12", "--from", "who/ann", "--from", &ada.me]);
    assert!(out.starts_with("answer: ") && out.contains("point: "), "R893: {out}");
    ada.follow_all(&ada.run(&["answer", "keep", "Ann is here", "--from", "who/ann"]));
    let listed = ada.json(&["answer", "list", "who/ann"]);
    let first = &listed["answers"][0];
    assert_eq!(first["content"], "12", "R893: {listed}");
    assert_eq!(first["connects"]["derived from"], json!([ann, ada.me]), "R893");
    let id = first["id"].as_str().unwrap();
    assert!(ada.done(&["answer", "check", id]).contains("fresh"));
    ada.not_understood(&["answer", "keep", "nothing behind it"]);
    ada.refused(&["answer", "keep", "x", "--from", "nope"], "not-named");
}
