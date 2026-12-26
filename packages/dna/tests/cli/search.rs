//! `dna datum search`: `.agents/spec/store/reach` R1075 to R1079, R578, R581, R583.

use super::names::Ada;
use serde_json::{json, Value};

/// The rows of a table.
fn rows<'o>(out: &'o str, table: &str) -> Vec<&'o str> {
    let mut lines = out.lines().skip_while(|line| !line.starts_with(&format!("{table}[")));
    lines.next();
    lines.take_while(|line| line.starts_with("  ")).map(str::trim).collect()
}

/// The things that a search lists, in order.
fn found(out: &str) -> Vec<&str> {
    rows(out, "found")
        .iter()
        .map(|row| row.split(',').next().unwrap())
        .collect()
}

fn offered(ada: &Ada, typed: &[&str]) -> Vec<String> {
    let store = format!(" --store {}", ada.place.store().display());
    let help = ada.run(typed).help();
    help.iter().map(|one| one.replace(&store, "")).collect()
}

/// A few people and a trip.
struct World {
    ada: Ada,
    ben: String,
    cleo: String,
    trip: String,
}

fn world() -> World {
    let ada = Ada::new();
    let ben = ada.add(&["Ben", "job=nurse", "city=Rome", "age=42", "--alias", "ben"]);
    let cleo = ada.add(&["Cleo", "job=nurse", "city=Paris", "note=a=b and c"]);
    let trip = ada.add(&["Trip", "hotel=Hilton", "guide=@ben"]);
    World { ada, ben, cleo, trip }
}

#[test]
fn words_and_facts_find_a_thing_once_and_say_what_fitted() {
    let World { ada, ben, cleo, trip } = world();
    let before = ada.last();
    for (typed, ids) in [
        (&["nurse"][..], &[&cleo, &ben][..]),
        (&["NUR"], &[&cleo, &ben]),
        (&["job=nurse"], &[&cleo, &ben]),
        (&["nurse", "city=Rome"], &[&ben]),
        (&["city=Rome", "job=nurse"], &[&ben]),
        (&["ben", "nurse"], &[&ben]),
        (&["nurse rome"], &[&ben]),
        (&["age=42"], &[&ben]),
        (&["age=\"42\""], &[]),
        (&["guide=@ben"], &[&trip]),
        (&[&format!("guide=@{ben}")], &[&trip]),
        (&["guide=ben"], &[]),
        (&["guide=@@ben"], &[]),
        (&["note=a=b and c"], &[&cleo]),
        (&["--", "a=b"], &[&cleo]),
        (&["cleo", "--", "a=b"], &[&cleo]),
        (&["city=Rome", "city=Paris"], &[]),
        (&["name=Trip"], &[&trip]),
        (&["JOB=nurse"], &[&cleo, &ben]),
    ] {
        let told = ada.run(&[&["datum", "search"], typed].concat());
        assert_eq!(told.status, 0, "{typed:?}: {}", told.out);
        assert_eq!(
            found(&told.out),
            ids.iter().map(|id| id.as_str()).collect::<Vec<_>>(),
            "R1075: {typed:?}"
        );
        ada.follow_all(&told);
    }
    assert_eq!(ada.last(), before, "R1075: nothing is recorded");

    let out = ada.done(&["datum", "search", "nurse", "city=Rome"]);
    assert!(out.starts_with("found[1]{datum,name,field,value}:"), "R1076: {out}");
    assert!(rows(&out, "found")[0].contains(",Ben,city ("), "R1076: {out}");
    assert!(rows(&out, "also_fits")[0].ends_with(",nurse"), "R1076: {out}");
    let out = ada.done(&["datum", "search", "guide=@ben"]);
    assert!(out.starts_with("found[1]{datum,name,field,links_to}:"), "R1076: {out}");
    assert!(out.contains(&format!("Ben ({ben})")), "R1076: {out}");
    let out = ada.done(&["datum", "search", "ben", "--full"]);
    assert!(
        out.starts_with("found[1]{datum,name,field,value,by,at,fact}:") && out.contains(",alias,ben,"),
        "R1076: {out}"
    );
}

#[test]
fn a_name_comes_first_and_then_the_newest() {
    let ada = Ada::new();
    let named = ada.add(&["Harbour"]);
    let note = ada.content("The harbour was closed");
    let of = ada.add(&["Boat", "place=harbour"]);
    let out = ada.done(&["datum", "search", "harbour"]);
    assert_eq!(found(&out), [&note, &named, &of].map(String::as_str), "R1065: {out}");
    // The note says it itself, so nothing is in the columns beside its name.
    let row = rows(&out, "found")[0];
    assert_eq!(row, format!("{note},The harbour was closed,\"\",\"\""), "R1076: {out}");
}

#[test]
fn thirty_are_shown_and_the_number_is_said() {
    let ada = Ada::new();
    for at in 0..34 {
        ada.content(format!("crumb {at:02}"));
    }
    let told = ada.run(&["datum", "search", "crumb"]);
    assert_eq!(found(&told.out).len(), 30, "R1077");
    assert!(
        told.out.starts_with("found_count: 34\n") && told.out.contains("\nmore: true\n"),
        "R1077: {}",
        told.out
    );
    let next = told.help().into_iter().find(|one| one.contains("--full")).unwrap();
    let full = ada.follow(&next).done();
    assert_eq!(found(&full).len(), 34, "R1077");
    assert!(!full.contains("more: true"), "{full}");
    let json = ada.json(&["datum", "search", "crumb"]);
    assert_eq!(json["answers"][0]["count"], 34, "R1078");
    assert_eq!(json["answers"][0]["datums"].as_array().unwrap().len(), 34, "R1078");
    assert_eq!(json["answers"][0]["counted_all"], true, "R1078");
}

#[test]
fn nothing_found_says_what_was_typed_and_offers_what_may_find_it() {
    let World { ada, .. } = world();
    let out = ada.done(&["datum", "search", "nurse", "city=Oslo"]);
    assert!(
        out.starts_with("found: \"0 things or notes fit: nurse city=Oslo\"\n"),
        "R1077: {out}"
    );
    let view = "--view chat";
    assert_eq!(
        offered(&ada, &["datum", "search", "nurse", "city=Oslo"]),
        [
            format!("dna datum search nurse city=Oslo --history {view}"),
            format!("dna datum search nurse {view}"),
            format!("dna datum search city=Oslo {view}"),
        ],
        "R1077"
    );
    // A value that could link is offered with an `@`, and that finds it.
    let next = offered(&ada, &["datum", "search", "guide=Ben", "--include-all"]);
    assert!(
        next.contains(&format!("dna datum search guide=@Ben --include-all {view}")),
        "R1077: {next:?}"
    );
    // Not again what was typed.
    let next = offered(&ada, &["datum", "search", "nosuch", "--history"]);
    assert!(next.is_empty(), "R1077: {next:?}");
    // A word that needs `--` keeps it.
    let next = offered(&ada, &["datum", "search", "job=nurse", "--", "x=y", "-z"]);
    assert_eq!(
        next[0],
        format!("dna datum search job=nurse --history {view} -- x=y -z"),
        "R1077"
    );
    assert_eq!(next[2], format!("dna datum search {view} -- x=y"), "R1077");

    let out = ada.done(&["datum", "search", "colour=red"]);
    assert!(
        out.contains("note: ") && out.contains("no field has the alias or the name"),
        "R1075: {out}"
    );
    let json = ada.json(&["datum", "search", "colour=red"]);
    assert_eq!(json["answers"][0]["datums"], json!([]), "R1075");
    assert!(json["note"].as_str().unwrap().contains("colour"), "R1078: {json}");
}

#[test]
fn what_cannot_be_searched_for_is_refused_with_what_to_type() {
    let World { ada, .. } = world();
    for typed in [
        &[][..],
        &["!?"],
        &[""],
        &["  "],
        &["--", "="],
        &["="],
        &["job=nurse", "?"],
    ] {
        let typed = [&["datum", "search"], typed].concat();
        ada.not_understood(&typed);
        let help = ada.run(&typed).help();
        assert_eq!(help.len(), 4, "R1075: {typed:?}");
        for one in help {
            let one = one.replace("<words>", "nurse");
            assert_eq!(ada.follow(&one).status, 0, "R1075: {one}");
        }
    }
    ada.refused(&["datum", "search", " =x"], "not-named");
    // A link that leads nowhere, or to two.
    ada.refused(&["datum", "search", "guide=@nobody"], "not-named");
    let told = ada.run(&["datum", "search", "guide=@nobody"]);
    assert!(told.out.contains("To find it as a text"), "R1075: {}", told.out);
    assert!(!told.out.contains("datum add"), "R1075: {}", told.out);
    ada.follow_all(&told);
    let twins = [ada.add(&["Twin"]), ada.add(&["Twin"])];
    let told = ada.run(&["datum", "search", "nurse", "guide=@Twin", "--history"]);
    for twin in twins {
        let line = format!("datum search nurse guide=@{twin} --history --view chat");
        assert!(told.out.contains(&line), "R1075: {}", told.out);
    }
    ada.follow_all(&told);
    ada.refused(&["datum", "search", "--derived-from", "nobody"], "not-named");
    ada.refused(&["datum", "search", "--derived-from", "Twin"], "several-named");
}

#[test]
fn odd_input_is_found_as_it_was_written() {
    let ada = Ada::new();
    let odd = [
        "it's \"quoted\"",
        "two\nlines",
        "-dash first",
        "Žluťoučký kůň",
        "@handle",
        "x",
        "a=b",
        "=lead",
        "日本語",
    ];
    let ids: Vec<String> = odd.iter().map(|text| ada.content(*text)).collect();
    for (text, id) in odd.iter().zip(&ids) {
        let told = ada.run(&["datum", "search", "--", text]);
        assert!(found(&told.out).contains(&id.as_str()), "R1075: {text:?}: {}", told.out);
        ada.follow_all(&told);
        // The same in a field, as a fact.
        let thing = ada.add(&[
            "Thing",
            &format!("said={}{text}", if text.starts_with('@') { "@" } else { "" }),
        ]);
        let value = format!("said={}{text}", if text.starts_with('@') { "@" } else { "" });
        let told = ada.run(&["datum", "search", &value]);
        assert_eq!(found(&told.out), [thing.as_str()], "R1075: {value:?}: {}", told.out);
        // With another part it finds nothing, and what is offered then is done.
        let told = ada.run(&["datum", "search", &value, "nosuchword"]);
        assert!(found(&told.out).is_empty() && told.help().len() >= 3, "{}", told.out);
        ada.follow_all(&told);
    }
    for either in ["ŽLUŤOUČKÝ", "žluťoučký"] {
        assert!(
            ada.done(&["datum", "search", either]).contains(&ids[3]),
            "R1075: {either}"
        );
    }
}

#[test]
fn history_finds_what_no_longer_holds_and_says_what_became_of_it() {
    let World { ada, ben, cleo, trip } = world();
    ada.done(&["fact", "change", &ben, "job=doctor"]);
    ada.done(&["fact", "correct", &cleo, "job=baker"]);
    ada.done(&["fact", "remove", &trip, "hotel"]);
    ada.done(&["fact", "add", &trip, "hotel=Later", "--since", "2199-01-01"]);
    assert!(found(&ada.done(&["datum", "search", "nurse"])).is_empty(), "R1079");
    for (word, all) in [
        ("nurse", &[(&cleo, "corrected"), (&ben, "changed")][..]),
        ("Hilton", &[(&trip, "removed")]),
        ("Later", &[(&trip, "not-yet")]),
    ] {
        let told = ada.run(&["datum", "search", word, "--history"]);
        let rows = rows(&told.out, "found");
        assert_eq!(rows.len(), all.len(), "R1079: {}", told.out);
        assert!(told.out.contains(",became}:"), "R1079: {}", told.out);
        for (row, (id, became)) in rows.iter().zip(all) {
            assert!(
                row.starts_with(id.as_str()) && row.ends_with(&format!(",{became}")),
                "R1079: {row}"
            );
            // As `fact show` says it.
            let shown = ada.json(&["fact", "show", id, "--history"]);
            let of_it = shown["facts"].as_array().unwrap().iter();
            let words: Vec<&Value> = of_it
                .filter(|one| one["value"] == word)
                .map(|one| &one["became"])
                .collect();
            assert!(words.contains(&&json!(became)), "R1079: {shown}");
        }
        ada.follow_all(&told);
    }
    let out = ada.done(&["datum", "search", "doctor", "--history"]);
    assert!(!out.contains("became"), "R1079: {out}");
    // A note that was removed, and an alias that was.
    let note = ada.content("a quokka");
    let removal = json!({ "do": "capture", "by": ada.me, "datums": [{ "connects": { "withdraws": note } }] });
    ada.done(&["do", &removal.to_string()]);
    let out = ada.done(&["datum", "search", "quokka", "--history"]);
    assert!(rows(&out, "found")[0].contains(",removed,removed"), "R1079: {out}");
    ada.done(&["alias", "remove", "ben"]);
    let out = ada.done(&["datum", "search", "ben", "--history"]);
    assert!(
        out.contains("alias,ben,removed") || out.contains(",name,"),
        "R1079: {out}"
    );

    for typed in [&["--at", "2030-01-01"][..], &["--recorded-by", &before(&ada)]] {
        let typed = [&["datum", "search", "nurse", "--history"], typed].concat();
        ada.not_understood(&typed);
        ada.follow_all(&ada.run(&typed));
    }
}

fn before(ada: &Ada) -> String {
    ada.last().as_str().unwrap().to_owned()
}

#[test]
fn the_old_options_tell_the_new_ones() {
    let World { ada, .. } = world();
    for (typed, new) in [
        (
            &["nurse", "--corrected-too"][..],
            "datum search nurse --history --view chat",
        ),
        (&["nurse", "--most", "5"], "datum search nurse --full --view chat"),
        (&["nurse", "--part", "last"], "datum search nurse --full --view chat"),
        (
            &["nurse", "--corrected-too", "--most=5", "--", "a=b"],
            "datum search nurse --history --full --view chat -- a=b",
        ),
    ] {
        let typed = [&["datum", "search"], typed].concat();
        ada.not_understood(&typed);
        let told = ada.run(&typed);
        assert!(told.help()[0].ends_with(new), "R1079: {}", told.out);
        ada.follow_all(&told);
    }
}

#[test]
fn scopes_and_who_counts_are_kept_and_another_scope_is_offered() {
    let World { ada, ben, trip, .. } = world();
    let tale = ada.add(&["Tale", "--alias", "tale"]);
    let fact = json!({ "do": "capture", "by": ada.me, "datums": [{ "content": "dragon",
        "connects": { "subject": trip, "field": "name", "claimed in": tale } }] });
    ada.done(&["do", &fact.to_string()]);
    let told = ada.run(&["datum", "search", "dragon"]);
    assert!(told.out.contains("also_in[1]"), "R1077: {}", told.out);
    let next = told.help()[0].clone();
    assert!(next.contains(&format!("--scope {tale}")), "R1077: {next}");
    assert_eq!(found(&ada.follow(&next).done()), [trip.as_str()], "R1077");
    let out = ada.done(&["datum", "search", "trip", "--scope", "none", "--scope", "tale"]);
    assert!(
        out.contains(",scope}:") && out.contains(&format!("Tale ({tale})")),
        "R1076: {out}"
    );
    // Somebody the view does not include.
    let eve = ada.add(&["Eve"]);
    ada.done(&["fact", "add", &ben, "job=spy", "--by", &eve]);
    let told = ada.run(&["datum", "search", "job=spy"]);
    assert!(found(&told.out).is_empty(), "R1075: {}", told.out);
    let told = ada.run(&["datum", "search", "job=spy", "--only", &eve]);
    assert_eq!(found(&told.out), [ben.as_str()], "R1075");
    assert!(
        told.help()[0].contains(&format!("datum show {ben} --only {eve}")),
        "R1077"
    );
    ada.follow_all(&told);
}

#[test]
fn the_only_view_needs_no_name_and_two_do() {
    let World { ada, ben, .. } = world();
    let told = ada.place.run(&["datum", "search", "ben"]);
    assert_eq!(found(&told.out), [ben.as_str()], "R1075: {}", told.out);
    ada.follow_all(&told);
    ada.done(&["view", "new", "second"]);
    let told = ada.place.run(&["datum", "search", "ben"]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R1075: {}",
        told.out
    );
}
