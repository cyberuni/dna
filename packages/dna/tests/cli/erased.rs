//! What `datum erase` takes, and what it names as left (forget#R1160 to R1177, reach#R1174 to R1176).

use super::{
    names::Ada,
    removed::{is_in_the_files, line, text},
    Place,
};
use serde_json::{json, Value};

fn capture(ada: &Ada, by: &str, datums: &Value) -> Value {
    ada.json(&[
        "request",
        &json!({ "do": "capture", "view": "chat", "by": by, "datums": datums }).to_string(),
    ])
}

/// Somebody whom the view includes and who may erase only what they recorded.
fn bot(ada: &Ada) -> String {
    ada.take_in(&["Bot"]);
    let views = ada.json(&["view", "list"]);
    let includes = views["views"][0]["includes"].as_array().unwrap().clone();
    includes.iter().map(text).find(|one| *one != ada.me).unwrap()
}

/// F100, R1160: by its own identity, an alias goes with its text.
#[test]
fn an_alias_is_erased_with_its_text_whichever_part_is_named() {
    for part in [0, 1] {
        let ada = Ada::new();
        let bb = ada.add(&["Bb"]);
        let made = ada.json(&["alias", "add", "Bb", "oopssecret3"]);
        let id = text(&made["ids"][part]);
        let told = ada.run(&["datum", "erase", &id]);
        assert!(told.out.contains("aliases,1"), "R1175: {part}: {}", told.out);
        ada.follow_all(&told);
        assert!(!is_in_the_files(&ada, "oopssecret3"), "R1160: {part}");
        assert!(
            ada.done(&["datum", "search", "oopssecret3", "--history"])
                .contains("0 things or notes fit"),
            "R1160: {part}"
        );
        ada.refused(&["datum", "show", "oopssecret3"], "not-named");
        let newest = ada.json(&["datum"]);
        let ids: Vec<String> = newest["datums"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| text(&one["id"]))
            .collect();
        assert_eq!(ids[..2], [bb.clone(), ada.me.clone()], "R1160: {part}: {newest}");
        assert_eq!(ids.len(), 3, "the view is one too, and nothing else is: {newest}");
        let shown = ada.run(&["datum", "show", &bb]);
        assert!(!shown.out.contains("connected_by"), "R1047: {part}: {}", shown.out);
        ada.follow_all(&shown);
    }
}

/// R1161: of many aliases, each goes with its text.
#[test]
fn all_aliases_of_a_thing_go_with_their_texts() {
    let ada = Ada::new();
    let ids = [ada.add(&["Aa"]), ada.add(&["Bb"])];
    for (at, name) in ["one", "two", "three", "four", "five", "six"].iter().enumerate() {
        ada.done(&["alias", "add", &ids[at % 2], &format!("secret-{name}")]);
    }
    let told = ada.done(&["datum", "erase", &ids[0], &ids[1], "--yes"]);
    assert!(told.contains("aliases,6") && told.contains("left: 0"), "R1161: {told}");
    assert!(!is_in_the_files(&ada, "secret-"), "R1160");
}

/// F100, R1160: a text that may not go is named, still leads nowhere, and is no thing.
#[test]
fn the_text_of_an_alias_that_may_not_go_is_left_and_is_no_thing() {
    let ada = Ada::new();
    let bot = bot(&ada);
    let words = capture(
        &ada,
        &ada.me,
        &json!([
            { "key": "t", "content": "adawords" }, { "connects": { "alias": "#t", "of": ada.me } },
        ]),
    );
    let words = text(&words["ids"][0]);
    let its = capture(
        &ada,
        &bot,
        &json!([
            { "key": "it" }, { "content": "Its", "connects": { "subject": "#it", "field": "dna:name" } },
            { "connects": { "alias": words, "of": "#it" } },
        ]),
    );
    let (its, alias) = (text(&its["ids"][0]), text(&its["ids"][2]));
    for named in [&alias, &its] {
        let told = ada.run(&["datum", "erase", named, "--yes", "--by", "Bot"]);
        assert!(
            told.out
                .contains(&format!("adawords ({words}),the word of an alias of it,Ada"))
                || told.out.contains(&format!("{words},the word of an alias of it")),
            "R432: {}",
            told.out
        );
    }
    let _ = ada.done(&["alias", "remove", "adawords", "--of", &ada.me]);
    assert!(!ada.done(&["datum"]).contains(&words), "R1160");
    ada.refused(&["datum", "show", "adawords"], "not-named");
    assert!(
        ada.done(&["datum", "search", "adawords"])
            .contains("0 things or notes fit"),
        "R1160"
    );
}

/// F102, R1161
#[test]
fn a_fact_about_two_things_stays_for_the_other_one() {
    let ada = Ada::new();
    let (a, b) = (ada.add(&["Aa", "job=nurse"]), ada.add(&["Bb"]));
    let fact = capture(
        &ada,
        &ada.me,
        &json!([
            { "content": "married in 1990", "connects": { "subject": [a, b], "field": "dna:text" } },
        ]),
    );
    let fact = text(&fact["ids"][0]);
    capture(
        &ada,
        &ada.me,
        &json!([{ "content": "a remark", "connects": { "subject": fact, "field": "dna:text" } }]),
    );
    // The remark about it stays with it.
    let whole = (&["datum", "erase", &a][..], 2);
    for (typed, count) in [whole, (&["datum", "erase", &a, "--field", "dna:text"], 1)] {
        let told = ada.run(typed);
        assert!(
            told.out
                .contains(&format!("left[{count}]{{datum,what,field,by,also_about}}:")),
            "R1175: {}",
            told.out
        );
        assert!(
            told.out
                .contains(&format!(",a fact about it,\"dna:text\",Ada ({}),Bb ({b})", ada.me)),
            "R1175: {}",
            told.out
        );
    }
    let done = ada.json(&["datum", "erase", &a, "--yes"]);
    assert_eq!(done["left"][0]["also_about"], json!([b]), "R1175: {done}");
    let shown = ada.done(&["datum", "show", &b]);
    assert!(shown.contains("married in 1990"), "R1161: {shown}");
    assert!(is_in_the_files(&ada, "a remark"), "R1161");
    // By its identity it goes, and each thing that it is about is named first.
    let told = ada.run(&["datum", "erase", &fact]);
    let about = line(&told.out, "about[2]");
    assert!(
        about.contains(&a) && about.contains(&format!("Bb ({b})")),
        "R1174: {}",
        told.out
    );
    ada.follow_all(&told);
    assert!(
        !is_in_the_files(&ada, "married in 1990") && !is_in_the_files(&ada, "a remark"),
        "R1161"
    );
    // Of two that are erased at once, what is about both goes.
    let both = [ada.add(&["Cc"]), ada.add(&["Dd"])];
    capture(
        &ada,
        &ada.me,
        &json!([
            { "content": "of both", "connects": { "subject": both, "field": "dna:text" } },
            { "key": "t", "content": "cd" }, { "connects": { "alias": "#t", "of": both } },
        ]),
    );
    ada.done(&["datum", "erase", &both[0], &both[1], "--yes"]);
    assert!(!is_in_the_files(&ada, "of both"), "R1161");
    ada.refused(&["datum", "show", "cd"], "not-named");
}

/// F103, R1165
#[test]
fn a_reason_is_named_also_when_its_words_are_in_facts() {
    let ada = Ada::new();
    let why = ada.add(&["She asked for it"]);
    let made = ada.json(&["request", &json!({
        "do": "capture", "view": "chat", "by": ada.me, "why": why, "datums": [{ "key": "it" }, { "content": "Eve", "connects": { "subject": "#it", "field": "dna:name" } }],
    }).to_string()]);
    let told = ada.done(&["datum", "erase", &text(&made["ids"][0])]);
    assert!(
        told.contains(&format!("She asked for it ({why}),a reason for it")),
        "R1165: {told}"
    );
}

/// F103, R432: a message that answers has its words in a fact, and so has whatever else connects it by a role.
#[test]
fn what_is_attached_is_named_also_when_its_words_are_in_facts() {
    let ada = Ada::new();
    let eve = ada.add(&["Eve"]);
    let made = capture(
        &ada,
        &ada.me,
        &json!([
            { "key": "m", "connects": { "answers": eve } }, { "content": "Eve said so", "connects": { "subject": "#m", "field": "dna:text" } },
        ]),
    );
    let told = ada.done(&["datum", "erase", &eve]);
    assert!(
        told.contains(&format!("{},links to it as answers", text(&made["ids"][0]))),
        "R432: {told}"
    );
}

/// F104, R1175
#[test]
fn it_says_that_not_everything_was_looked_at() {
    let ada = Ada::new();
    let list = ada.add(&["Many"]);
    for _ in 0..3 {
        let datums: Vec<Value> = (0..3500)
            .map(|at| json!({ "content": at, "connects": { "member": ada.me, "set": list } }))
            .collect();
        capture_long(
            &ada,
            &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": datums }),
        );
    }
    let told = ada.done(&["datum", "erase", &list]);
    assert!(
        !told.contains("at least 0") && !told.contains("0 datums that link"),
        "R1175: {told}"
    );
    assert!(told.contains("did not look at"), "R1175: {told}");
}

fn capture_long(ada: &Ada, request: &Value) {
    let file = ada.place.store().with_extension("json");
    std::fs::write(&file, request.to_string()).unwrap();
    let mut command = ada.command(&["request", "-"]);
    command.stdin(std::fs::File::open(file).unwrap());
    Place::told(command).done();
}

/// F105, R1165
#[test]
fn a_field_that_a_merged_thing_still_has_is_named() {
    let ada = Ada::new();
    let (a, b, c) = (
        ada.add(&["Aa", "job=spy"]),
        ada.add(&["Bb", "job=nurse"]),
        ada.add(&["Cc", "job=vet"]),
    );
    let d = ada.add(&["Dd"]);
    capture(
        &ada,
        &ada.me,
        &json!([
            { "connects": { "duplicate": a, "of": b } }, { "connects": { "duplicate": c, "of": b } }, { "connects": { "duplicate": d, "of": c } },
        ]),
    );
    let told = ada.done(&["datum", "erase", &a, "--field", "job"]);
    assert!(told.contains(&format!("({b}),merged with it,job")), "R1165: {told}");
    assert!(
        told.contains(&format!("({c}),merged with it,job")),
        "R1165: also through another one: {told}"
    );
    assert!(!told.contains(&d), "R1165: it has no job: {told}");
}

/// F107, R1172
#[test]
fn a_removed_person_is_marked_in_the_view() {
    let ada = Ada::new();
    ada.take_in(&["Zed"]);
    ada.done(&["datum", "remove", "Zed"]);
    let out = ada.done(&["view", "show", "chat"]);
    assert!(out.contains("Zed (removed) ("), "R1172: {out}");
}

/// F108, R1176
#[test]
fn what_was_erased_along_with_another_datum_has_no_row() {
    let ada = Ada::new();
    let (a, b) = (ada.add(&["Aa", "job=nurse"]), ada.add(&["Bb"]));
    let merge = json!([
        { "connects": { "duplicate": a, "of": b } },
        { "content": "x", "connects": { "subject": a, "field": "dna:text", "because": b } },
    ]);
    capture(&ada, &ada.me, &merge);
    ada.done(&["datum", "erase", &a, "--yes"]);
    for more in [&[][..], &["--history"]] {
        let shown = ada.run(&[&["datum", "show", &b][..], more].concat());
        assert!(!shown.out.contains("connected_by"), "R1176: {}", shown.out);
        assert!(!shown.out.contains(",erased"), "R1176: {}", shown.out);
        ada.follow_all(&shown);
    }
    // One that was erased by itself is told, because Bb is still there.
    let done = ada.json(&["fact", "add", &b, "dna:text=secret"]);
    let fact = text(&done["ids"][0]);
    ada.done(&["datum", "erase", &fact, "--yes"]);
    let shown = ada.done(&["datum", "show", &b]);
    assert!(shown.contains(&format!("{fact},erased")), "R1056: {shown}");
    // So is one about two things, also when the other one is erased later.
    let c = ada.add(&["Cc"]);
    let both = json!([{ "content": "of both", "connects": { "subject": [b, c], "field": "dna:text" } }]);
    let both = text(&capture(&ada, &ada.me, &both)["ids"][0]);
    ada.done(&["datum", "erase", &both, "--yes"]);
    ada.done(&["datum", "erase", &c, "--yes"]);
    let shown = ada.done(&["datum", "show", &b]);
    assert!(shown.contains(&both), "R1176: {shown}");
}

/// F106, R1160: an older DNA left the link of an erased fact. It is told before it goes.
#[test]
fn the_link_that_an_older_dna_left_is_told_and_goes() {
    let ada = Ada::new();
    let (eve, bob) = (ada.add(&["Eve"]), ada.add(&["Bob"]));
    let fact = capture(
        &ada,
        &ada.me,
        &json!([
            { "connects": { "subject": eve, "field": "dna:text", "value": bob } },
        ]),
    );
    let fact = text(&fact["ids"][0]);
    ada.run(&["service", "stop"]);
    // As it was erased by DNA 0.2.0, which kept what a fact connects.
    let file = rusqlite::Connection::open(ada.place.store()).unwrap();
    let kept: Vec<(i64, Vec<u8>)> = file
        .prepare("select id, links from datum")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let attached: Vec<(i64, i64, i64, i64)> = file
        .prepare("select target, role, field, datum from attached")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    drop(file);
    ada.done(&["datum", "erase", &fact, "--yes"]);
    ada.run(&["service", "stop"]);
    let file = rusqlite::Connection::open(ada.place.store()).unwrap();
    for (id, links) in kept {
        file.execute("update datum set links = ? where id = ?", (links, id))
            .unwrap();
    }
    for one in attached {
        file.execute("insert or ignore into attached values (?, ?, ?, ?)", one)
            .unwrap();
    }
    drop(file);
    let told = ada.run(&["datum", "erase", &fact]);
    assert!(
        told.out.starts_with("would_erase[1]: the link of "),
        "R1175: {}",
        told.out
    );
    assert!(told.out.contains("links of erased facts,1"), "R1175: {}", told.out);
    ada.follow_all(&told);
    let told = ada.done(&["datum", "erase", &fact]);
    assert!(told.contains("nothing, it is erased already"), "R1175: {told}");
}

/// R1165: what an erased fact was said because of.
#[test]
fn what_an_erased_fact_names_as_its_reason_is_left() {
    let ada = Ada::new();
    let why = ada.add(&["Fired for whysecret"]);
    let gil = ada.add(&["Gil"]);
    ada.done(&["fact", "add", &gil, "job=none", "--because", &why]);
    for typed in [
        &["datum", "erase", &gil][..],
        &["datum", "erase", &gil, "--field", "job"],
    ] {
        let told = ada.done(typed);
        let row = format!("Fired for whysecret ({why}),a reason for it,Ada ({})", ada.me);
        assert!(told.contains(&row), "R1165: {told}");
    }
}

/// R1161
#[test]
fn a_thing_that_was_erased_as_a_whole_holds_nothing_back() {
    let ada = Ada::new();
    let (a, b) = (ada.add(&["Aa"]), ada.add(&["Bb"]));
    let datums = json!([
        { "key": "f", "content": "fact-of-both", "connects": { "subject": [a, b], "field": "dna:text" } },
        { "content": "remark-on-it", "connects": { "subject": "#f", "field": "dna:text" } },
        { "key": "t", "content": "alias-of-both" }, { "connects": { "alias": "#t", "of": [a, b] } },
        { "content": "note-of-both", "connects": { "subject": [a, b], "field": "note" } },
    ]);
    // `note` is no word of DNA.
    ada.done(&["fact", "add", &a, "note=x"]);
    let shown = ada.json(&["datum", "show", &a]);
    let shown = shown["facts"].as_array().unwrap().iter();
    let note = shown.clone().find(|one| one["value"] == "x").unwrap()["fact"].clone();
    let field = text(&ada.got(&text(&note))["connects"]["field"][0]);
    let datums: Value = serde_json::from_str(&datums.to_string().replace("\"note\"", &format!("\"{field}\""))).unwrap();
    capture(&ada, &ada.me, &datums);
    ada.done(&["datum", "erase", &a, "--yes"]);
    assert!(is_in_the_files(&ada, "fact-of-both"), "R1161: Bb is still there");
    ada.done(&["datum", "erase", &b, "--field", "note", "--yes"]);
    assert!(!is_in_the_files(&ada, "note-of-both"), "R431");
    let told = ada.done(&["datum", "erase", &b, "--yes"]);
    assert!(told.contains("left: 0 datums"), "R1161: {told}");
    for words in ["fact-of-both", "remark-on-it", "alias-of-both"] {
        assert!(!is_in_the_files(&ada, words), "R1161: {words}");
    }
}

/// R1175: of an alias that stays, the word is told.
#[test]
fn an_alias_that_stays_is_told_by_its_word() {
    let ada = Ada::new();
    let bot = bot(&ada);
    let its = capture(&ada, &bot, &json!([{ "content": "Its" }]));
    let its = text(&its["ids"][0]);
    // It leads to another too, so it does not go with this one (forget#R1161).
    let other = ada.add(&["Other"]);
    let alias = json!([{ "key": "a", "content": "adaword" }, { "connects": { "alias": "#a", "of": [its, other] } }]);
    let made = capture(&ada, &ada.me, &alias);
    let told = ada.done(&["datum", "erase", &its, "--by", "Bot"]);
    let row = format!("adaword ({}),an alias of it,", text(&made["ids"][1]));
    assert!(told.contains("left[1]{datum,what,"), "R1175: {told}");
    assert!(told.contains(&row), "R1175: {told}");
    let told = ada.json(&["datum", "erase", &its, "--by", "Bot"]);
    assert_eq!(told["left"][0]["alias"], "adaword", "R1175: {told}");
    assert_eq!(told["left"][0]["what"], "alias", "R1175: {told}");
    // Without its text it says nothing.
    let word = text(&made["ids"][0]);
    let request = json!({ "do": "erase", "datums": [word], "by": ada.me, "view": "chat" });
    ada.done(&["request", &request.to_string()]);
    let told = ada.done(&["datum", "erase", &its, "--by", "Bot"]);
    assert!(told.contains("left: 0 datums"), "R1165: {told}");
}

/// R1175: each row says in plain words how the datum has to do with what goes.
#[test]
fn what_is_left_is_told_in_plain_words() {
    let ada = Ada::new();
    let bot = bot(&ada);
    let its = capture(&ada, &bot, &json!([{ "content": "Its" }]));
    let its = text(&its["ids"][0]);
    let other = ada.add(&["Other"]);
    capture(
        &ada,
        &ada.me,
        &json!([
            { "content": "of both", "connects": { "subject": [its, other], "field": "dna:text" } },
            { "connects": { "subject": other, "field": "dna:text", "value": its } },
            { "content": "a summary", "connects": { "derived_from": its } },
            { "content": "an answer", "connects": { "answers": its } },
            { "connects": { "duplicate": its, "of": other } },
        ]),
    );
    let told = ada.done(&["datum", "erase", &its, "--by", "Bot"]);
    for what in [
        "a fact about it",
        "a fact that links to it",
        "links to it as derived_from",
        "links to it as answers",
        "merged with it",
    ] {
        assert!(
            told.contains(&format!("),{what},")) || told.contains(&format!(",{what},")),
            "R1175: {what}: {told}"
        );
    }
}

/// R1160: a fact that goes needs no text.
#[test]
fn the_first_command_takes_all_that_the_second_would() {
    let ada = Ada::new();
    let bb = ada.add(&["Bb"]);
    let made = ada.json(&["alias", "add", &bb, "aliassecret"]);
    let word = text(&made["ids"][0]);
    capture(
        &ada,
        &ada.me,
        &json!([{ "connects": { "subject": bb, "field": "dna:text", "value": word } }]),
    );
    let told = ada.done(&["datum", "erase", &bb, "--yes"]);
    assert!(told.contains("left: 0 datums"), "R1160: {told}");
    assert!(!is_in_the_files(&ada, "aliassecret"), "R1160");
    let again = ada.done(&["datum", "erase", &bb, "--yes"]);
    assert!(again.starts_with("erased: \"nothing"), "R413: {again}");
}

/// R432: what goes is not counted among what DNA looks at.
#[test]
fn many_facts_that_go_do_not_hide_what_stays() {
    let ada = Ada::new();
    let many = ada.add(&["Many"]);
    for _ in 0..3 {
        let facts: Vec<Value> = (0..3500)
            .map(|at| json!({ "content": at, "connects": { "subject": many, "field": "dna:text" } }))
            .collect();
        capture_long(
            &ada,
            &json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": facts }),
        );
    }
    let note = capture(
        &ada,
        &ada.me,
        &json!([{ "content": "a late note", "connects": { "derived_from": many } }]),
    );
    let told = ada.json(&["datum", "erase", &many]);
    assert_eq!(told["more_left"], false, "R432: {}", told["left"]);
    assert_eq!(
        told["left"][0]["id"].as_str().or(told["left"][0]["datum"].as_str()),
        note["ids"][0].as_str(),
        "R432"
    );
}

/// R432: a thing that was erased as a whole is no reason why a fact stays, so it is not named as one.
#[test]
fn what_a_fact_is_also_about_leaves_out_what_was_erased() {
    let ada = Ada::new();
    let bot = bot(&ada);
    let gone = ada.add(&["Gone"]);
    let its = capture(&ada, &bot, &json!([{ "content": "Its" }]));
    let its = text(&its["ids"][0]);
    let about = json!([{ "content": "of both", "connects": { "subject": [gone, its], "field": "dna:text" } }]);
    capture(&ada, &ada.me, &about);
    let also = |by: &str| ada.json(&["datum", "erase", &its, "--by", by])["left"][0]["also_about"].clone();
    assert_eq!(also("Bot"), json!([gone]), "R432");
    ada.done(&["datum", "erase", &gone, "--yes"]);
    // Now the fact is about nothing but this one, so it goes with it (forget#R1161).
    assert_eq!(also("Bot"), Value::Null, "R432");
}

/// R1164, R1165: an alias whose word goes in the same erasure is not named, before it as after it.
#[test]
fn an_alias_whose_word_goes_too_is_not_left() {
    let ada = Ada::new();
    let (a, b) = (ada.add(&["Aa"]), ada.add(&["Bb"]));
    let datums = json!([{ "key": "t", "content": "ofboth" }, { "connects": { "alias": "#t", "of": [a, b] } }]);
    let made = capture(&ada, &ada.me, &datums);
    let word = text(&made["ids"][0]);
    let before = ada.json(&["datum", "erase", &a, &word]);
    let after = ada.json(&["datum", "erase", &a, &word, "--yes"]);
    assert_eq!(before["left"], json!([]), "R1165");
    assert_eq!(after["left"], json!([]), "R1165");
}

/// datums#R1175: whichever way the field of a person was named, what stays in the field of DNA is told.
#[test]
fn what_stays_in_the_field_of_dna_is_told_however_the_field_was_named() {
    let ada = Ada::new();
    let note = ada.add(&["Note", "text=mine", "dna:text=of dna"]);
    let plain = ada.add(&["Plain", "text=mine"]);
    let field = text(&ada.json(&["alias", "show", "field:text"])["datum"]);
    for named in ["text", "TEXT", "field:text", &field] {
        let told = ada.run(&["datum", "erase", &note, "--field", named]).done();
        assert!(told.contains("What is in \\\"dna:text\\\" stays"), "{named}: {told}");
        assert!(
            told.contains(&format!("datum erase {note} --field dna:text ")),
            "{named}: {told}"
        );
        let told = ada.run(&["datum", "erase", &plain, "--field", named]).done();
        assert!(!told.contains("dna:text"), "{named}: {told}");
    }
}

/// datums#R1175: of merged things, the one that holds the value is named.
#[test]
fn what_stays_is_offered_of_the_merged_thing_that_holds_it() {
    let ada = Ada::new();
    let (note, nota) = (ada.add(&["Note", "text=mine"]), ada.add(&["Nota", "dna:text=of dna"]));
    capture(
        &ada,
        &ada.me,
        &json!([{ "connects": { "duplicate": note, "of": nota } }]),
    );
    let erase = format!(" datum erase {nota} --field dna:text ");
    let told = ada.run(&["datum", "erase", &note, "--field", "text"]);
    let offered = told.help().into_iter().find(|one| one.contains(&erase));
    let offered = offered.unwrap_or_else(|| panic!("{}", told.out));
    assert!(ada.follow(&offered).done().contains("current facts,1"));
    // The same where the field that was typed holds nothing.
    ada.done(&["datum", "erase", &note, "--field", "text", "--yes"]);
    let other = ada.add(&["Other"]);
    capture(
        &ada,
        &ada.me,
        &json!([{ "connects": { "duplicate": other, "of": nota } }]),
    );
    let told = ada.run(&["datum", "erase", &other, "--field", "text"]);
    assert!(told.help().iter().any(|one| one.contains(&erase)), "{}", told.out);
}
