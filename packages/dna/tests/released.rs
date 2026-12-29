//! A store that a released DNA wrote opens in this one and answers the same, under the names that are used now (D144).
//!
//! `fixtures/by-0.1.0.dna` was written by the program of the release 0.1.0, and `by-0.1.0.json` holds what that program
//! answered about it. Neither is ever written again.

use dna::{api, sqlite::Sqlite, store::Store};
use serde_json::{json, Map, Value};
use std::{fs, path::Path};

const NOW: i64 = 1_900_000_000_000_000;

fn fixture(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name)
}

/// What an older DNA called a part, a role or a request, as it is called now.
fn now(text: &str) -> &str {
    let plain = dna::datum::vocabulary::plainly(&text.replace(' ', "_")).map(dna::datum::vocabulary::plain);
    if let Some(word) = plain {
        return word;
    }
    match text {
        "instance" => "view",
        "instances" => "views",
        "voice" => "includes",
        "voices" => "only",
        "recorded in view" => "recorded_in",
        text => text,
    }
}

/// What it called a datum. A word of DNA has a prefix now (store#K74).
fn datum_now(text: &str) -> String {
    match dna::datum::vocabulary::plainly(now(text)) {
        Some(word) => dna::datum::vocabulary::named_as(word).into(),
        None => text.into(),
    }
}

fn renamed(value: &Value) -> Value {
    renamed_in(value, false)
}

/// The same for what is in a part that names datums, or in one that does not.
fn renamed_in(value: &Value, names_datums: bool) -> Value {
    match value {
        Value::String(text) if names_datums => datum_now(text).into(),
        Value::String(text) => now(text).into(),
        Value::Array(all) => all.iter().map(|one| renamed_in(one, names_datums)).collect(),
        Value::Object(all) if names_datums => {
            let parts = all
                .iter()
                .map(|(name, value)| (now(name).to_owned(), renamed_in(value, true)));
            parts.collect::<Map<_, _>>().into()
        }
        Value::Object(all) => {
            let is_word = all.get("id").is_some_and(|id| !id.to_string().contains('/'));
            // A list of voices has one name in a view and another in the settings of a question.
            let of_view = all.contains_key("id");
            let parts = all.iter().map(|(name, value)| {
                let new = match of_view && name == "voices" {
                    true => "includes",
                    false => now(name),
                };
                // What `connects` names in its roles, and the word itself.
                let names_datums = match name.as_str() {
                    "connects" => value.is_object(),
                    "id" | "ids" | "to" | "field" | "fields" | "types" | "may_drop" => true,
                    name => is_word && name == "content",
                };
                (new.to_owned(), renamed_in(value, names_datums))
            });
            parts.collect::<Map<_, _>>().into()
        }
        value => value.clone(),
    }
}

/// Whether `answer` says all that `before` said. A later DNA may give a part that 0.1.0 did not, and changes none.
///
/// Who recorded something does not decide any more what a view shows (store#R1204). So a list can also have what somebody
/// recorded whom the view does not include, such as Bob, who says that he is a baker, and that fact can disagree with those
/// that were shown. Nothing else is added, and what was shown still is, in the same order.
fn says_all(answer: &Value, before: &Value, included: &[Value]) -> bool {
    match (answer, before) {
        (Value::Object(answer), Value::Object(before)) => before.iter().all(|(name, value)| {
            let says = |now| says_all(now, value, included) || name == "disagree" && *now == true;
            answer.get(name).is_some_and(says)
        }),
        (Value::Array(answer), Value::Array(before)) => {
            let is_new = |now: &Value| {
                let by = &now["recording"]["by"];
                by.is_string() && !included.contains(by)
            };
            let mut before = before.iter().peekable();
            let is_told = |now: &Value| match before.next_if(|was| says_all(now, was, included)) {
                Some(_) => true,
                None => is_new(now),
            };
            answer.iter().all(is_told) && before.peek().is_none()
        }
        _ => answer == before,
    }
}

fn ask(store: &mut Sqlite, request: &Value) -> Result<Value, api::Failure> {
    let request: api::Request = serde_json::from_value(request.clone()).unwrap();
    api::run(store, &request, NOW)
}

#[test]
fn a_store_that_0_1_0_wrote_answers_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(fixture("by-0.1.0.dna"), &path).unwrap();
    let told: Value = serde_json::from_slice(&fs::read(fixture("by-0.1.0.json")).unwrap()).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    assert!(store.check().unwrap().is_whole());

    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let included = |view: &Value| -> Vec<Value> {
        let all = views["views"].as_array().unwrap();
        let named = all.iter().find(|one| one["name"] == *view);
        named.map_or(vec![], |one| one["includes"].as_array().unwrap().clone())
    };
    for one in told.as_array().unwrap() {
        let asked = renamed(&one["asked"]);
        let answer = ask(&mut store, &asked).unwrap();
        let before = renamed(&one["answer"]);
        assert!(
            says_all(&answer, &before, &included(&asked["asked"]["view"])),
            "{asked}\nbefore: {before}\nnow: {answer}"
        );
    }

    // A word is asked for by its new name only, and the refusal of the old one says it.
    for (old, new) in [
        ("instance", "dna:view"),
        ("voice", "dna:includes"),
        ("name", "dna:name"),
    ] {
        let got = ask(&mut store, &json!({ "do": "get", "ids": [new] })).unwrap();
        assert_eq!(got["datums"][0]["content"], new, "R29");
        let refused = ask(&mut store, &json!({ "do": "get", "ids": [old] })).unwrap_err();
        assert_eq!(refused.cause, "not-an-identity", "R983");
        assert!(refused.message.contains(&format!("{new:?}")), "{}", refused.message);
    }

    // What is recorded now goes with what the old store holds.
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let (chat, me) = (&views["views"][0]["id"], &views["views"][0]["includes"][0]);
    let datums = json!([{ "key": "new", "content": "new" }, { "connects": { "view": chat, "includes": "#new" } }]);
    let added = ask(
        &mut store,
        &json!({ "do": "capture", "by": me, "view": chat, "datums": datums }),
    )
    .unwrap();
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let includes = views["views"][0]["includes"].as_array().unwrap();
    assert!(includes.contains(&added["keys"]["new"]), "{views}");
    assert!(store.check().unwrap().is_whole());
}

/// The file keeps the name that 0.1.0 gave a word, and an alias that is attached now is kept under its name of today.
#[test]
fn a_word_with_a_new_name_can_be_a_handle_in_a_store_that_0_1_0_wrote() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(fixture("by-0.1.0.dna"), &path).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let (chat, me) = (&views["views"][0]["id"], &views["views"][0]["includes"][0]);
    let datums = json!([{ "key": "new", "content": "new" }, { "connects": { "alias": "dna:includes", "of": "#new" } }]);
    let added = ask(
        &mut store,
        &json!({ "do": "capture", "by": me, "view": chat, "datums": datums }),
    )
    .unwrap();
    let asked = json!({ "do": "alias", "alias": "dna:includes", "asked": { "view": chat } });
    let found = ask(&mut store, &asked).unwrap();
    assert_eq!(found["datums"], json!([added["keys"]["new"]]));
    assert!(store.check().unwrap().is_whole());
}

/// Without the view of each recording, which only this DNA tells (capture#R1254).
fn without_views(value: &Value) -> Value {
    match value {
        Value::Array(all) => all.iter().map(without_views).collect(),
        Value::Object(all) => {
            let is_recording = all.contains_key("by") && all.contains_key("from") && all.contains_key("why");
            let parts = all.iter().filter(|(name, value)| {
                let is_the_view = is_recording && *name == "view";
                assert!(!is_the_view || value.is_null(), "R1255: an old recording names no view");
                // What is told of a view since (views#R1310, R1311, R1180).
                let is_new = ["built_in", "included_in"].contains(&name.as_str())
                    || (*name == "kind" && all.contains_key("datum") && all.contains_key("since"));
                !is_the_view && !is_new
            });
            let parts = parts.map(|(name, value)| (name.clone(), without_views(value)));
            parts.collect::<Map<_, _>>().into()
        }
        value => value.clone(),
    }
}

/// `form-6.dna` was written by the last DNA whose recordings named no view, and `form-6.json` holds what it answered.
#[test]
fn a_store_whose_recordings_name_no_view_answers_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(fixture("form-6.dna"), &path).unwrap();
    let told: Value = serde_json::from_slice(&fs::read(fixture("form-6.json")).unwrap()).unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    assert!(store.is_raised);
    assert_eq!(store.check().unwrap().problems, vec![], "R725");
    let ada = &told[17]["asked"]["ids"][0];
    for one in told.as_array().unwrap() {
        let mut answer = without_views(&ask(&mut store, &renamed(&one["asked"])).unwrap());
        let mut before = renamed(&one["answer"]);
        if one["asked"]["do"] == "view" {
            // What a view had by who it included is gone, and it tells more of itself.
            for (told, parts) in [
                (&mut answer, &["excludes", "before"][..]),
                (&mut before, &["excluded", "may_erase"]),
            ] {
                let told = told.as_object_mut().unwrap();
                parts
                    .iter()
                    .for_each(|part| assert!(told.remove(*part).is_some(), "{part}"));
            }
        }
        match one["asked"]["do"].as_str().unwrap() {
            // Bot, whom `main` never included, changed what is said of its things. `main` gives them as they are from now
            // on (store#R1204), which is as `mission` gave them, whose people were both.
            "state" | "members" if one["asked"]["asked"]["view"] == "main" => {
                let mut as_mission = one["asked"].clone();
                as_mission["asked"]["view"] = "mission".into();
                let all = told.as_array().unwrap();
                let other = all.iter().find(|other| other["asked"] == as_mission).unwrap();
                before = renamed(&other["answer"]);
            }
            // Bot ended the fact, and what else it said is in no view that this question names.
            "get" if one["asked"]["view"] == "main" => {
                let (fact, by_bot) = (
                    &told[4]["answer"]["state"][1]["facts"][0]["id"],
                    &one["asked"]["ids"][6],
                );
                before["not_in_view"] = json!([by_bot]);
                let ended = before["datums"]
                    .as_array_mut()
                    .unwrap()
                    .iter_mut()
                    .find(|one| one["id"] == *fact);
                let followed_by = &answer["datums"][5]["followed_by"];
                assert_eq!(followed_by.as_array().unwrap().len(), 1);
                ended.unwrap()["followed_by"] = followed_by.clone();
                before["names"][followed_by[0].as_str().unwrap()] = "doctor".into();
            }
            // What tells of an erasure is seen among the erasures only (store#R1278).
            "connecting" if one["asked"]["connects"][0]["to"] == *ada => {
                let last = before["answers"][0]["datums"].as_array_mut().unwrap().pop().unwrap();
                before["names"]
                    .as_object_mut()
                    .unwrap()
                    .remove(last["id"].as_str().unwrap());
                let erasure = ask(&mut store, &json!({ "do": "get", "ids": last["connects"]["recorded"] })).unwrap();
                assert!(erasure["datums"][0]["connects"].get("erased").is_some(), "{erasure}");
            }
            _ => {}
        }
        for set in answer
            .get_mut("sets")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            assert_eq!(
                set.as_object_mut().unwrap().remove("members_outside"),
                Some(false.into())
            );
        }
        if answer.get("sets").is_some() {
            // An older DNA did not say it.
            assert_eq!(answer.as_object_mut().unwrap().remove("is_list"), Some(true.into()));
        }
        // A match by an alias now says who gave it (ask#R1066). Here the text was recorded together with it.
        for thing in answer
            .pointer_mut("/answers/0/datums")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            for fit in thing
                .get_mut("fits")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                if let Some(by) = fit.as_object_mut().unwrap().remove("alias_recording") {
                    assert_eq!(by, fit["recording"], "ask#R1066");
                }
            }
        }
        assert_eq!(answer, before, "R28, R1255: {}", one["asked"]);
    }

    // What is recorded now names its view, also what takes the place of something old.
    let views = ask(&mut store, &json!({ "do": "views" })).unwrap();
    let (mission, ada) = (&views["views"][1]["id"], &views["views"][0]["includes"][0]);
    let tom = &told[4]["asked"]["thing"];
    let datums = json!([{ "content": "here", "connects": { "subject": tom, "field": "dna:text" } }]);
    let asked = json!({ "do": "capture", "by": ada, "datums": datums, "view": "mission" });
    let made = ask(&mut store, &asked).unwrap();
    let got = ask(&mut store, &json!({ "do": "get", "ids": made["ids"] })).unwrap();
    assert_eq!(&got["datums"][0]["recording"]["view"], mission, "R1250: {got}");
    assert_eq!(store.check().unwrap().problems, vec![], "R725");
}

/// The older forms that a released DNA, or one before the release, wrote.
#[test]
fn a_store_of_each_older_form_is_whole_once_it_is_opened() {
    for name in [
        "before-words.dna",
        "by-0.1.0.dna",
        "form-6.dna",
        "form-7.dna",
        "form-8.dna",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("old.dna");
        fs::copy(fixture(name), &path).unwrap();
        let before = dna::sqlite::form_of(&path).unwrap().unwrap();
        assert!(before < dna::sqlite::FORM, "{name}");
        let store = Sqlite::open(&path).unwrap();
        assert_eq!(store.check().unwrap().problems, vec![], "{name}");
        for change in store.changes(dna::follow::BEGINNING, usize::MAX).unwrap() {
            // From form 7 on, a store kept already in which view something was recorded.
            assert_eq!(change.recording.view.is_some(), before >= 7, "R1255: {name}");
        }
        drop(store);
        assert_eq!(dna::sqlite::form_of(&path), Ok(Some(dna::sqlite::FORM)), "{name}");
    }
}

/// `form-7.dna` was written by a DNA between two releases, which kept already what each entry of a view brings in. In `main`,
/// Bot said that Tom is a chef and made a note, and then `main` excluded Bot. Ada corrected what Kim is, removed one thing and
/// erased another.
#[test]
fn a_store_of_form_7_is_raised_by_what_its_entries_say_now() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    fs::copy(fixture("form-7.dna"), &path).unwrap();
    assert_eq!(dna::sqlite::form_of(&path), Ok(Some(7)));
    let mut store = Sqlite::open(&path).unwrap();
    assert!(store.is_raised);
    let mut names = |request: Value| -> Vec<String> {
        let answer = ask(&mut store, &request).unwrap();
        let datums = answer["datums"].as_array().unwrap();
        let name = |one: &Value| {
            let facts = one["state"][0]["facts"].as_array()?;
            Some(facts.first()?["content"].as_str()?.to_owned())
        };
        datums.iter().filter_map(name).collect()
    };
    let newest = |view: &str| json!({ "do": "newest", "fields": ["dna:name"], "asked": { "view": view } });
    assert_eq!(
        names(newest("main")),
        ["Note of Bot", "Kim", "Tom", "Bot", "Ada"],
        "store#R1204"
    );
    assert_eq!(names(newest("mission")), ["Only in the mission", "Ada"], "store#R1204");
    assert_eq!(store.check().unwrap().problems, vec![], "R725");
}

/// The words of DNA have other names than an older DNA gave them. A raised file has those of a new one (decisions#D237).
#[test]
fn the_words_in_a_raised_file_have_their_names_of_today() {
    let folder = tempfile::tempdir().unwrap();
    let named_in = |path: &Path| -> Vec<(i64, String)> {
        let file = rusqlite::Connection::open(path).unwrap();
        let mut find = file
            .prepare("select id, content from datum where id < 0 order by id")
            .unwrap();
        let found = find.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap();
        found.map(Result::unwrap).collect()
    };
    let words = |path: &Path| {
        drop(Sqlite::open(path).unwrap());
        named_in(path)
    };
    let new = words(&folder.path().join("new.dna"));
    for name in ["dna:name", "dna:read_to", "dna:starts_at"] {
        assert!(new.iter().any(|(_, new)| new == name), "store#K74: {name}");
    }
    assert!(!new.iter().any(|(_, name)| name.contains(' ')), "store#K74");
    for name in ["before-words.dna", "by-0.1.0.dna", "form-6.dna", "form-7.dna"] {
        let path = folder.path().join(name);
        fs::copy(fixture(name), &path).unwrap();
        assert!(named_in(&path).iter().any(|(_, name)| name == "read to"), "{name}");
        assert_eq!(words(&path), new, "store#K74: {name}");
    }
}
