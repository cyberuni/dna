//! `dna datum search`, and where a text that names nothing offers it: `.agents/spec/store/reach` R943, R944, R578, R581.

use super::names::Ada;

fn rows(out: &str) -> Vec<&str> {
    let lines = out.lines().skip(1);
    lines.take_while(|line| line.starts_with("  ")).map(str::trim).collect()
}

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
fn search_shows_the_datum_that_says_the_words_and_the_thing() {
    let ada = Ada::new();
    let thing = ada.add(&["--name", "Bread starters"]);
    let note = ada.add(&["Feed the sourdough starter"]);
    let last = ada.last();

    // The words as one text or several.
    for typed in [&["sour", "start"][..], &["start sour"]] {
        let out = ada.done(&[&["datum", "search"], typed].concat());
        assert!(
            out.starts_with("datums[1]{id,text,by,at}:"),
            "R578: a datum that is no fact shows no thing: {out}"
        );
        assert!(
            rows(&out)[0].starts_with(&format!("{note},Feed the sourdough starter,")),
            "{out}"
        );
        assert_eq!(
            bare(&offered(&out)[0]),
            format!("dna datum show {note} --instance chat"),
            "R943"
        );
    }
    let out = ada.done(&["datum", "search", "starter"]);
    assert!(out.starts_with("datums[2]{id,thing,field,text,by,at}:"), "R578: {out}");
    let fact = rows(&out)[1];
    assert!(
        fact.contains(&format!("Bread starters ({thing}),name,Bread starters,Ada (")),
        "R578: {out}"
    );
    assert!(offered(&out)[0].contains(&format!("datum show {note}")), "R943");
    let out = ada.done(&["datum", "search", "bread"]);
    assert!(
        offered(&out)[0].contains(&format!("datum show {thing}")),
        "R943: of the thing: {out}"
    );
    ada.follow(&offered(&out)[0]).done();

    assert_eq!(
        ada.done(&["datum", "search", "zzz"]),
        "datums: 0 datums say zzz\n",
        "E876"
    );
    ada.refused(&["datum", "search", "!?"], "not-understood");
    ada.not_understood(&["datum", "search"]);
    assert_eq!(ada.last(), last, "R943: nothing is recorded");

    // Without an instance, there is nobody's voice to count.
    let mut command = ada.command(&["datum", "search", "bread"]);
    command.env_remove("DNA_INSTANCE");
    let told = command.output().unwrap();
    assert!(String::from_utf8_lossy(&told.stdout).contains("no-instance"), "R943");

    let json = ada.json(&["datum", "search", "bread"]);
    assert_eq!(
        json["answers"][0]["datums"][0]["connects"]["subject"][0],
        thing.as_str(),
        "R576"
    );
    assert!(json.get("help").is_none(), "R576");
    let text = ada.done(&["datum", "search", "bread", "--format", "text"]);
    assert!(text.contains("Bread starters"), "R577: {text}");
}

#[test]
fn search_takes_corrected_too_and_parts_and_shows_thirty() {
    let ada = Ada::new();
    let thing = ada.add(&["--name", "oldword loaf"]);
    ada.done(&[
        "fact",
        "edit",
        &thing,
        "name",
        "newword loaf",
        "--meaning",
        "recorded-wrongly",
    ]);
    assert_eq!(
        ada.done(&["datum", "search", "oldword"]),
        "datums: 0 datums say oldword\n"
    );
    let out = ada.done(&["datum", "search", "oldword", "--corrected-too"]);
    assert!(
        out.contains(",corrected") && out.contains("oldword loaf"),
        "R943: {out}"
    );

    for at in 0..40 {
        ada.done(&["datum", "add", &format!("crumb {at:02}")]);
    }
    let out = ada.done(&["datum", "search", "crumb"]);
    assert!(
        out.starts_with("datums[30]") && out.contains("more: true"),
        "R581: {out}"
    );
    let next = offered(&out).into_iter().find(|line| line.contains("--part")).unwrap();
    let rest = ada.follow(&next).done();
    assert!(rest.starts_with("datums[10]"), "R581: {rest}");
    let said = |out: &str| -> Vec<String> {
        rows(out)
            .iter()
            .map(|row| row.split(',').nth(1).unwrap().to_owned())
            .collect()
    };
    let all = [said(&out), said(&rest)].concat();
    let expected: Vec<String> = (0..40).rev().map(|at| format!("crumb {at:02}")).collect();
    assert_eq!(all, expected, "R581: none left out and none twice");

    assert!(
        ada.done(&["datum", "search", "crumb", "--most", "35"])
            .starts_with("datums[35]"),
        "R943"
    );
    assert!(
        ada.done(&["datum", "search", "crumb", "--full"])
            .starts_with("datums[40]"),
        "R581"
    );
    let oldest = ada.done(&["datum", "search", "crumb", "--part", "last", "--most", "1"]);
    assert!(oldest.contains("crumb 00"), "R943: {oldest}");
    let json = ada.json(&["datum", "search", "crumb"]);
    assert_eq!(json["answers"][0]["datums"].as_array().map(Vec::len), Some(40), "R576");
}

#[test]
fn a_text_that_names_nothing_offers_a_search_for_it() {
    let ada = Ada::new();
    let thing = ada.add(&["--name", "Bread starters"]);

    let refused = ada.run(&["datum", "show", "Bread starters"]);
    assert_eq!(refused.status, 1, "R944: the command stays refused");
    let search = "dna datum search 'Bread starters' --instance chat";
    let next = offered(&refused.out);
    assert_eq!(bare(&next[0]), search, "R944, E855");
    let found = ada.follow(&next[0]).done();
    assert!(found.contains(&thing), "R944: {found}");
    let json = ada.refused(&["datum", "show", "Bread starters"], "not-named");
    assert_eq!(bare(json["help"][0].as_str().unwrap()), search, "R944");
    // A field, and a datum a fact is about.
    for typed in [
        &["datum", "show", &thing, "--field", "no such field"][..],
        &["datum", "connections", "no such thing"],
    ] {
        let refused = ada.run(typed);
        assert!(
            bare(&offered(&refused.out)[0]).starts_with("dna datum search 'no such"),
            "R944: {}",
            refused.out
        );
    }

    let out = ada.done(&["datum", "find", "Bread starters"]);
    assert_eq!(bare(&offered(&out)[0]), search, "R944, E554");
    ada.follow(&offered(&out)[0]).done();
    let out = ada.done(&["datum", "find", "--", "-starters"]);
    let next = &offered(&out)[0];
    assert!(next.ends_with("-- -starters"), "{next}");
    assert!(ada.follow(next).done().contains(&thing));

    // No word, so nothing to search for.
    for typed in [["datum", "find", "🎉"], ["datum", "show", "!?"]] {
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
    let request = r#"{"do":"words","words":"DNA","asked":{"instance":"nb","voices":"every"}}"#;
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

/// What follows `--` is no flag, so the next part is asked for before it.
#[test]
fn the_next_part_of_a_text_that_begins_like_a_flag_goes_on_with_it() {
    let ada = Ada::new();
    for at in 0..3 {
        ada.done(&["datum", "add", "--", &format!("-foo {at}")]);
    }
    let out = ada.done(&["datum", "find", "--", "-foo"]);
    let first = ada.follow(&offered(&out)[0]).done();
    assert!(first.starts_with("datums[3]"), "R944: {first}");
    for typed in [
        &["datum", "search", "--most", "1", "--", "-foo"][..],
        &["datum", "search", "--full", "--most=1", "--", "-foo"],
    ] {
        let out = ada.done(typed);
        let next = offered(&out).into_iter().find(|line| line.contains("--part")).unwrap();
        assert!(next.ends_with(" -- -foo"), "R583: {next}");
        let rest = ada.follow(&next).done();
        assert!(rest.contains("-foo 1") && !rest.contains("-foo 2"), "R581: {rest}");
    }
}

#[test]
fn an_offered_line_takes_no_word_for_a_placeholder_and_stays_one_line() {
    let ada = Ada::new();
    let out = ada.run(&["datum", "show", "<text>"]);
    assert_eq!(
        bare(&offered(&out.out)[0]),
        "dna datum search '<text>' --instance chat",
        "R583"
    );
    ada.follow(&offered(&out.out)[0]).done();

    let out = ada.run(&["datum", "show", "bread\nstarters"]);
    let next = offered(&out.out);
    assert_eq!(
        bare(&next[0]),
        "dna datum search 'bread starters' --instance chat",
        "R583"
    );

    // A word with a line break that is typed again comes back as it was.
    for at in 0..2 {
        ada.done(&["datum", "add", &format!("sour {at}")]);
    }
    let out = ada.done(&["datum", "search", "--most", "1", "sour\nsour"]);
    let next = offered(&out).into_iter().find(|line| line.contains("--part")).unwrap();
    assert!(next.contains("$(printf %b 'sour\\nsour')"), "R583: {next}");
    assert!(ada.follow(&next).done().starts_with("datums[1]"), "R583");
}
