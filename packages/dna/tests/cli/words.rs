//! Where a text that names nothing offers a search for it: `.agents/spec/store/reach` R944, R583.

use super::{captured, names::Ada};
use serde_json::{json, Value};

fn offered(out: &str) -> Vec<String> {
    let lines = out.lines().skip_while(|line| !line.starts_with("help["));
    lines.skip(1).map(|line| line.trim().to_owned()).collect()
}

/// A command without the store that it names, which every command of these tests does.
fn bare(offered: &str) -> String {
    let (before, after) = offered.split_once(" --store ").unwrap();
    format!("{before} {}", after.split_once(' ').unwrap().1)
}

#[test]
fn a_text_that_names_nothing_offers_a_search_for_it() {
    let ada = Ada::new();
    // What a note says does not stand for it, as its name would.
    let note = json!({ "by": ada.me, "datums": [{ "content": "Bread starters", "connects": { "answers": ada.me } }] });
    let thing = ada.json(&["do", &captured(&note.to_string())])["ids"][0]
        .as_str()
        .unwrap()
        .to_owned();

    let refused = ada.run(&["datum", "show", "Bread starters"]);
    assert_eq!(refused.status, 1, "R944: the command stays refused");
    let search = "dna datum search 'Bread starters' --view chat";
    let next = offered(&refused.out);
    assert_eq!(bare(&next[0]), search, "R944, E855");
    let found = ada.follow(&next[0]).done();
    assert!(found.contains(&thing), "R944: {found}");
    let json = ada.refused(&["datum", "show", "Bread starters"], "not-named");
    assert_eq!(bare(json["help"][0].as_str().unwrap()), search, "R944");
    // A field, and a datum a fact is about.
    for typed in [
        &["fact", "show", &thing, "no such field"][..],
        &["datum", "erase", "no such thing"],
    ] {
        let refused = ada.run(typed);
        assert!(
            bare(&offered(&refused.out)[0]).starts_with("dna datum search 'no such"),
            "R944: {}",
            refused.out
        );
    }

    let refused = ada.run(&["datum", "show", "--", "-starters"]);
    let next = &offered(&refused.out)[0];
    assert!(next.ends_with("-- -starters"), "{next}");
    assert!(ada.follow(next).done().contains(&thing));

    // No word, so nothing to search for.
    for typed in [["datum", "show", "🎉"], ["datum", "show", "!?"]] {
        let told = ada.run(&typed);
        assert!(!told.out.contains("datum search"), "R944: {}", told.out);
    }
}

/// A store of the form before is prepared by its service, and answers right from the first question.
#[test]
fn a_store_from_before_words_were_kept_is_searched_at_once_and_prepared_by_its_service() {
    let ada = Ada::new();
    ada.done(&["service", "stop"]);
    let store = ada.place.store();
    std::fs::remove_file(&store).unwrap();
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/before-words.dna");
    std::fs::copy(fixture, &store).unwrap();
    let request = r#"{"do":"words","words":"DNA","asked":{"view":"nb","only":"every"}}"#;
    let found = ada.json(&["do", request]);
    assert_eq!(found["answers"][0]["datums"][0]["content"], "東京DNA会議", "R941, E880");
    let left = || {
        let file = rusqlite::Connection::open(&store).unwrap();
        file.query_row("select upto from prepared", [], |row| row.get::<_, i64>(0))
            .unwrap()
    };
    for _ in 0..500 {
        if left() == 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(left(), 0, "R941: it is prepared while the store is used");
    assert_eq!(ada.json(&["do", request]), found, "R941");
    assert_eq!(ada.json(&["store", "check"])["whole"], true);
}

/// What follows `--` is no flag, and stays behind it.
#[test]
fn a_text_that_begins_like_a_flag_or_has_an_equals_sign_is_searched_as_words() {
    let ada = Ada::new();
    for at in 0..31 {
        ada.done(&["datum", "add", "--", &format!("-foo {at}")]);
    }
    let milk = ada.content("milk=oat");
    let out = ada.run(&["datum", "show", "--", "-foo"]).out;
    let first = ada.run(&["datum", "search", "--", "-foo"]);
    let rows = |out: &str| out.lines().take(32).collect::<Vec<_>>().join("\n");
    assert_eq!(rows(&ada.follow(&offered(&out)[0]).done()), rows(&first.out), "R944");
    let next = first.help().into_iter().find(|line| line.contains("--full")).unwrap();
    assert!(next.ends_with(" --full --view chat -- -foo"), "R583: {next}");
    assert!(ada.follow(&next).done().starts_with("found[31]"), "R583");
    let out = ada.run(&["datum", "show", "milk=oa"]).out;
    assert_eq!(
        bare(&offered(&out)[0]),
        "dna datum search --view chat -- milk=oa",
        "R944"
    );
    assert!(ada.follow(&offered(&out)[0]).done().contains(&milk), "R944");
}

#[test]
fn an_offered_line_takes_no_word_for_a_placeholder_and_stays_one_line() {
    let ada = Ada::new();
    let out = ada.run(&["datum", "show", "<text>"]);
    assert_eq!(
        bare(&offered(&out.out)[0]),
        "dna datum search --view chat -- '<text>'",
        "R583"
    );
    ada.follow(&offered(&out.out)[0]).done();

    let out = ada.run(&["datum", "show", "bread\nstarters"]);
    let next = offered(&out.out);
    assert_eq!(bare(&next[0]), "dna datum search 'bread starters' --view chat", "R583");

    // A word with a line break that is typed again comes back as it was.
    for at in 0..31 {
        ada.content(format!("sour {at}"));
    }
    let out = ada.done(&["datum", "search", "sour\nsour"]);
    let next = offered(&out).into_iter().find(|line| line.contains("--full")).unwrap();
    assert!(next.contains("$(printf %b 'sour\\nsour')"), "R583: {next}");
    assert!(ada.follow(&next).done().starts_with("found[31]"), "R583");
}

/// The parts of an answer with this name, but for what a user named so.
fn has_part(answer: &Value, name: &str) -> bool {
    match answer {
        Value::Array(all) => all.iter().any(|one| has_part(one, name)),
        Value::Object(parts) => parts.iter().any(|(part, value)| {
            part == name || !["connects", "keys", "names"].contains(&part.as_str()) && has_part(value, name)
        }),
        _ => false,
    }
}

/// R1178: when something was recorded has one word wherever a person or an agent reads it.
#[test]
fn the_time_of_a_recording_is_called_recorded_at() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann", "--alias", "ann", "job=nurse", "dna:text=hello"]);
    let set = ada.add(&["Things"]);
    ada.done(&["set", "add", "Things", &ann]);
    let thread = ada.json(&["datum", "add", "Talk", "type=thread"])["datum"].clone();
    let thread = thread.as_str().unwrap();
    ada.done(&["thread", "post", thread, "May I?", "--awaits", "Ada"]);
    let request = json!({ "do": "recent", "most": 5 }).to_string();
    let copy = ada.place.folder.path().join("copy.dna");
    ada.done(&["store", "copy", copy.to_str().unwrap()]);
    let typed: [&[&str]; 24] = [
        &[],
        &["store"],
        &["store", "show"],
        &["datum"],
        &["datum", "show", "ann"],
        &["datum", "search", "ann"],
        &["fact"],
        &["fact", "show", "ann"],
        &["fact", "show", "ann", "--history"],
        &["alias"],
        &["alias", "show", "ann"],
        &["alias", "list"],
        &["set"],
        &["set", "show", "Things"],
        &["set", "show", "Things", "--depth", "2"],
        &["thread"],
        &["thread", "list"],
        &["thread", "read", thread],
        &["change", "recent"],
        &["change", "list"],
        &["inbox"],
        &["fact", "add", "ann", "note=x"],
        &["datum", "erase", "ann"],
        &["view", "list"],
    ];
    let mut told_in = 0;
    for typed in typed {
        for full in [&[][..], &["--full"]] {
            let typed = [typed, full].concat();
            let out = ada.done(&typed);
            let is_old = |line: &str| {
                let line = line.trim_start().trim_start_matches("- ");
                let columns = line.split_once('{').and_then(|(_, rest)| rest.split_once("}:"));
                line.starts_with("at: ") || columns.is_some_and(|(names, _)| names.split(',').any(|name| name == "at"))
            };
            assert!(!out.lines().any(is_old), "R1178: {typed:?}: {out}");
            told_in += usize::from(out.contains("recorded_at"));
            assert!(!has_part(&ada.json(&typed), "at"), "R1178: {typed:?}");
        }
    }
    assert!(told_in > 20, "R1178: {told_in}");
    // A removal, and a datum that is shown without a view.
    let extra = ada.add(&["Extra", "note=x"]);
    for typed in [&["fact", "remove", &extra, "note"][..], &["datum", "remove", &extra]] {
        let out = ada.done(typed);
        assert!(
            out.contains("\nrecorded_at: ") && !out.contains("\nat: "),
            "R1178: {typed:?}: {out}"
        );
    }
    ada.done(&["view", "add", "second", "--by", &ada.me]);
    let mut command = std::process::Command::new(super::DNA);
    super::Place::set(&mut command, ada.place.folder.path());
    let bare = command
        .arg("--store")
        .arg(ada.place.store())
        .args(["datum", "show", &ann])
        .output()
        .unwrap();
    let out = String::from_utf8(bare.stdout).unwrap();
    assert!(
        out.contains("\nrecorded_at: ") && !out.contains("\nat: "),
        "R1178, R1048: {out}"
    );
    // What a program sends for itself is answered as the service answers it.
    let sent = ada.json(&["do", &request]);
    assert!(
        has_part(&sent, "at") && !has_part(&sent, "recorded_at"),
        "R1178: {sent}"
    );
    assert!(ada.done(&["do", &request, "--full"]).contains("recorded_at: "), "R1178");
    // A field of a user keeps its name.
    ada.done(&["fact", "add", "ann", "at=noon"]);
    let shown = ada.done(&["set", "show", &set, "--field", "at"]);
    assert!(shown.contains(",at}:") && shown.contains("noon"), "R1178: {shown}");
}
