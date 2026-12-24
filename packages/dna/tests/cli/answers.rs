//! An answer that is written again in the place of an older one.

use super::names::{words, Ada};
use serde_json::{json, Value};

/// An answer worked out from a datum, and that datum.
fn kept(ada: &Ada, text: &str) -> (String, String) {
    let source = ada.add(&[&format!("source of {text}")]);
    let added = ada.json(&["answer", "keep", text, "--from", &source]);
    (added["keys"]["answer"].as_str().unwrap().to_owned(), source)
}

fn replace(ada: &Ada, older: &str, source: &str) -> String {
    let added = ada.json(&["answer", "keep", "again", "--from", source, "--replaces", older]);
    added["keys"]["answer"].as_str().unwrap().to_owned()
}

fn listed(ada: &Ada) -> Vec<String> {
    let answers = ada.json(&["answer", "list"]);
    let all = answers["answers"].as_array().unwrap().iter();
    all.map(|one| one["id"].as_str().unwrap().to_owned()).collect()
}

/// Takes a datum back.
fn withdraw(ada: &Ada, what: &str) -> String {
    let capture = json!({ "by": ada.me, "datums": [{ "key": "w", "connects": { "withdraws": what } }] });
    let answer = ada.json(&["datum", "capture", &capture.to_string()]);
    answer["keys"]["w"].as_str().unwrap().to_owned()
}

#[test]
fn an_answer_takes_the_place_of_an_older_one() {
    let ada = Ada::new();
    let (older, source) = kept(&ada, "first");
    let newer = replace(&ada, &older, &source);
    assert_eq!(listed(&ada), std::slice::from_ref(&newer), "R908");
    let connects = ada.json(&["datum", "get", &newer])["datums"][0]["connects"].clone();
    assert_eq!(connects["replaces"], json!([older]), "R908");
    assert_eq!(connects["derived from"], json!([source]), "R908");

    ada.refused(
        &["answer", "keep", "x", "--from", &source, "--replaces", &older],
        "already-replaced",
    );
    // What replaced it was taken back, and the older one stays replaced for this command.
    withdraw(&ada, &newer);
    ada.refused(
        &["answer", "keep", "x", "--from", &source, "--replaces", &older],
        "already-replaced",
    );
    let (withdrawn, source) = kept(&ada, "second");
    withdraw(&ada, &withdrawn);
    ada.refused(
        &["answer", "keep", "x", "--from", &source, "--replaces", &withdrawn],
        "already-replaced",
    );
    ada.refused(
        &["answer", "keep", "x", "--from", &source, "--replaces", &source],
        "not-a-kept-answer",
    );
    ada.refused(
        &["answer", "keep", "x", "--from", &source, "--replaces", "nothing"],
        "not-named",
    );
    let told = ada.place.run(&[
        "answer",
        "keep",
        "x",
        "--from",
        &source,
        "--replaces",
        &older,
        "--by",
        &ada.me,
    ]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-instance"),
        "R908: {}",
        told.out
    );

    // A replacement that names nothing it was derived from is a kept answer too (K38).
    let (first, source) = kept(&ada, "third");
    let capture =
        json!({ "by": ada.me, "datums": [{ "key": "r", "content": "bare", "connects": { "replaces": first } }] });
    let bare = ada.json(&["datum", "capture", &capture.to_string()])["keys"]["r"].clone();
    replace(&ada, bare.as_str().unwrap(), &source);
}

#[test]
fn an_answer_that_is_a_fact_is_replaced_by_a_fact_of_the_same() {
    let ada = Ada::new();
    let [ann, bob, source] = ["ann", "bob", "source"].map(|name| ada.add(&[name]));
    let fact = json!({ "by": ada.me, "datums": [{ "key": "f", "content": "old", "connects":
        { "subject": [ann, bob], "field": "name", "derived from": source } }] });
    let older = ada.json(&["datum", "capture", &fact.to_string()])["keys"]["f"].clone();
    let older = older.as_str().unwrap();
    let newer = replace(&ada, older, &source);
    let connects = |id: &str| ada.json(&["datum", "get", id])["datums"][0]["connects"].clone();
    let (old, new) = (connects(older), connects(&newer));
    assert_eq!(
        (&new["subject"], &new["field"]),
        (&old["subject"], &old["field"]),
        "R908"
    );
    assert_eq!(new["replaces"], json!([older]), "R908");
    // And again, from the replacement, which is a fact too.
    let third = replace(&ada, &newer, &source);
    assert_eq!(connects(&third)["subject"], old["subject"], "R908");
}

#[test]
fn of_two_replacements_at_once_one_is_kept() {
    let ada = Ada::new();
    for round in 0..3 {
        let (older, source) = kept(&ada, &format!("round {round}"));
        let typed = words(&["answer", "keep", "new", "--from", &source, "--replaces", &older]);
        assert_eq!(ada.at_once(&vec![typed; 6]), 1, "R908");
    }
}

/// The offered command that writes an answer again, if one is offered.
fn again(ada: &Ada, typed: &[&str]) -> Option<String> {
    let told = ada.run(typed);
    assert_eq!(told.status, 0, "{} {}", told.out, told.err);
    let mut all = told.help().into_iter().filter(|one| one.contains("--replaces"));
    let first = all.next();
    assert!(all.next().is_none(), "R909: {}", told.out);
    first
}

#[test]
fn a_stale_answer_offers_to_be_written_again() {
    let ada = Ada::new();
    let (first, source) = kept(&ada, "one");
    let (second, other) = kept(&ada, "two");
    for typed in [["answer", "list"].as_slice(), &["answer", "check", &first]] {
        assert_eq!(again(&ada, typed), None, "R909: {typed:?}");
    }
    let change = |source: &str| {
        let capture = json!({ "by": ada.me, "datums": [{ "content": "new", "connects": { "replaces": source } }] });
        ada.done(&["datum", "capture", &capture.to_string()]);
    };
    change(&source);
    change(&other);
    let offered = again(&ada, &["answer", "list"]).expect("R909");
    assert!(
        offered.contains(&format!(
            "answer keep <text> --replaces {first} --from <datum> --by <your-identity>"
        )),
        "R909: {offered}"
    );
    let offered = again(&ada, &["answer", "check", &second, &first]).expect("R909");
    assert!(offered.contains(&format!("--replaces {second} ")), "R909: {offered}");
    let shown: Value = ada.json(&["answer", "list"]);
    assert!(shown["answers"].is_array() && shown.get("help").is_none(), "R576");
    // Followed, it is done.
    let typed = offered.replace("<text>", "anew").replace("<datum>", &source);
    ada.follow(&typed).done();
    // `answer check` still shows the older one as stale, and offers nothing for it.
    assert_eq!(again(&ada, &["answer", "check", &second]), None, "R909");
    let offered = again(&ada, &["answer", "check", &second, &first]).expect("R909");
    assert!(offered.contains(&format!("--replaces {first} ")), "R909: {offered}");

    // By a handle, it is offered by that handle.
    ada.done(&["datum", "capture", &format!(
        r##"{{"by":"{}","datums":[{{"key":"h","content":"sum/one"}},{{"connects":{{"alias":"#h","of":"{first}"}}}}]}}"##,
        ada.me
    )]);
    let offered = again(&ada, &["answer", "check", "sum/one"]).expect("R909");
    assert!(offered.contains("--replaces sum/one "), "R583: {offered}");
}
