//! `dna datum search`: `.agents/spec/store/reach` R1075 to R1079, R578, R581, R583.

use super::{names::Ada, Place};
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
        out.starts_with("found[1]{datum,name,field,value,by,recorded_at,fact}:") && out.contains(",alias,ben,"),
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
    assert!(rows(&out, "found")[0].ends_with(",removed"), "R1079: {out}");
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

#[test]
fn a_reason_names_the_thing_whose_fact_changed() {
    let World { ada, cleo, .. } = world();
    ada.add(&["Dan", "job=pilot", "--alias", "dan"]);
    ada.done(&["fact", "add", "dan", "plan=Ask the nurse", "--derived-from", &cleo]);
    ada.done(&["fact", "change", &cleo, "job=doctor"]);
    for typed in [
        &["datum", "show", "dan"][..],
        &["fact", "show", "dan"],
        &["datum", "search", "--stale"],
        &["datum", "search", "ask", "nurse"],
    ] {
        let out = ada.done(typed);
        assert!(out.contains("\"Cleo: job was nurse, now doctor\""), "R1081: {out}");
    }
    let json = ada.json(&["fact", "show", "dan", "plan"]);
    assert_eq!(json["facts"][0]["stale"], "Cleo: job was nurse, now doctor", "R1081");
    // One step further, it is the text of Dan that is stale.
    let plan = json["facts"][0]["fact"].as_str().unwrap().to_owned();
    let note = ada.add(&["Note", "text=As planned", "--derived-from", &plan]);
    let out = ada.done(&["datum", "show", &note]);
    assert!(out.contains("\"Dan: plan is stale itself\""), "R1081: {out}");
    // What changed about the thing of the text itself needs no name, nor does a thing that the words name.
    ada.done(&["fact", "add", "dan", "badge=Pilot Dan", "--derived-from", "dan"]);
    ada.done(&["fact", "change", "dan", "job=cook"]);
    let out = ada.done(&["fact", "show", "dan", "badge"]);
    assert!(
        out.contains(",\"job was pilot, now cook; plan is stale itself\""),
        "R1081: {out}"
    );
    let gone = ada.add(&["Gone"]);
    let about = ada.add(&["About", "text=it", "--derived-from", &gone]);
    ada.done(&["datum", "erase", &gone, "--yes"]);
    let out = ada.done(&["datum", "show", &about]);
    assert!(out.contains(&format!(",{gone} was erased")), "R1081, R1162: {out}");
}

#[test]
fn every_stale_text_of_a_thing_is_shown_or_counted() {
    let World { ada, trip, .. } = world();
    for at in 0..2 {
        ada.done(&[
            "fact",
            "add",
            &trip,
            &format!("advice{at}=Go {at}"),
            "--derived-from",
            &trip,
        ]);
    }
    ada.done(&["fact", "change", &trip, "hotel=Ritz"]);
    let told = ada.run(&["datum", "search", "--stale"]);
    assert_eq!(found(&told.out), [trip.as_str()], "R1076: {}", told.out);
    assert_eq!(rows(&told.out, "also_fits").len(), 1, "R1076: {}", told.out);
    assert!(
        told.out.contains("Go 0") && told.out.contains("Go 1"),
        "R1076: {}",
        told.out
    );
    assert_eq!(told.out.matches("hotel was Hilton, now Ritz").count(), 2, "R1076");
    let show = ada.done(&["datum", "show", &trip]);
    assert!(
        show.contains("\nderived_from_it: 1 thing or note\nstale_from_it: 1 thing or note\n"),
        "R1082: {show}"
    );
    for at in 2..12 {
        ada.done(&[
            "fact",
            "add",
            &trip,
            &format!("advice{at}=Go {at}"),
            "--derived-from",
            &trip,
        ]);
    }
    let told = ada.run(&["datum", "search", "--derived-from", &trip]);
    assert_eq!(rows(&told.out, "also_fits").len(), 9, "R1076: {}", told.out);
    assert!(told.out.contains(",more_fits"), "R1076: {}", told.out);
    assert!(rows(&told.out, "found")[0].ends_with(",2"), "R1076: {}", told.out);
    let json = ada.json(&["datum", "search", "--derived-from", &trip]);
    let one = &json["answers"][0]["datums"][0];
    assert_eq!(
        (one["fits"].as_array().unwrap().len(), &one["more_fits"]),
        (10, &json!(2)),
        "ask#R1066"
    );
}

#[test]
fn what_only_others_named_is_found_when_their_datums_are_read() {
    let World { ada, .. } = world();
    ada.done(&["view", "new", "solo", "--by", "Zed", "--include", "Zed"]);
    let zed = |typed: &[&str]| {
        let mut command = ada.command(typed);
        command.env("DNA_VIEW", "solo").env("DNA_BY", "Zed");
        Place::told(command).done()
    };
    zed(&["datum", "add", "Car", "colour=red", "--alias", "car"]);
    zed(&["datum", "add", "Garage", "--alias", "garage"]);
    zed(&["set", "add", "garage", "car"]);
    let view = ada.json(&["view", "list"]);
    let by = view["views"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "solo")
        .unwrap()["includes"][0]
        .as_str()
        .unwrap()
        .to_owned();
    for whose in [&["--include-all"][..], &["--only", &by]] {
        for typed in [
            &["datum", "search", "colour=red"][..],
            &["datum", "show", "car"],
            &["fact", "show", "car", "colour"],
        ] {
            let told = ada.run(&[typed, whose].concat());
            assert!(
                told.status == 0 && told.out.contains("red") && !told.out.contains("nothing fits"),
                "R1085: {typed:?} {}",
                told.out
            );
            ada.follow_all(&told);
        }
        let told = ada.run(&[&["set", "show", "garage"], whose].concat());
        assert!(told.status == 0 && told.out.contains("Car"), "R1085: {}", told.out);
    }
    // Without the option it stays unknown, and the view in use comes first.
    let out = ada.done(&["datum", "search", "colour=red"]);
    assert!(out.contains("no field has the alias or the name"), "R1075: {out}");
    let own = ada.add(&["Our car", "colour=blue", "--alias", "car"]);
    let out = ada.done(&["datum", "show", "car", "--include-all"]);
    assert!(out.contains(&format!("datum: {own}")), "R1085: {out}");
}

#[test]
fn a_number_is_found_as_a_word_and_an_alias_as_a_field() {
    let World { ada, ben, .. } = world();
    let bill = ada.add(&[
        "Water bill",
        "invoice=20117",
        "share=3.14",
        "left=-5",
        "--alias",
        "Bill 7",
    ]);
    for (typed, ids) in [
        (&["20117"][..], &[&bill][..]),
        (&["2011"], &[]),
        (&["water", "20117"], &[&bill]),
        (&["3.14"], &[&bill]),
        (&["3.1"], &[]),
        (&["--", "-5"], &[&bill]),
        (&["5"], &[]),
        (&["42"], &[&ben]),
        (&["42.0"], &[&ben]),
        (&["420"], &[]),
        (&["alias=bill 7"], &[&bill]),
        (&["alias=BEN"], &[&ben]),
        (&["alias=ben", "nurse"], &[&ben]),
        (&["alias=nurse"], &[]),
        (&["alias=7"], &[]),
        (&["alias=water bill"], &[]),
        (&["text=water bill"], &[]),
        (&["name=water bill", "nurse"], &[]),
    ] {
        let told = ada.run(&[&["datum", "search"], typed].concat());
        assert_eq!(
            found(&told.out),
            ids.iter().map(|id| id.as_str()).collect::<Vec<_>>(),
            "ask#R1062: {typed:?}"
        );
        ada.follow_all(&told);
    }
    let told = ada.run(&["datum", "search", "alias=@ben"]);
    assert!(
        told.status == 2 && told.out.contains("written without `@`"),
        "R1075: {}",
        told.out
    );
    assert_eq!(found(&ada.follow(&told.help()[0]).done()), [ben.as_str()], "R1075");
    // The place of a member is no number that is said of it.
    let place = json!({ "do": "capture", "by": ada.me,
        "datums": [{ "content": 77, "connects": { "member": ben, "set": bill } }] });
    ada.done(&["do", &place.to_string()]);
    assert!(found(&ada.done(&["datum", "search", "77"])).is_empty(), "ask#R1062");
    // A fact that names a set as well is a fact, whatever comes first in it.
    let both = json!({ "do": "capture", "by": ada.me, "datums": [{ "content": 78,
        "connects": { "member": ben, "set": bill, "subject": ben, "field": "name" } }] });
    ada.done(&["do", &both.to_string()]);
    assert_eq!(found(&ada.done(&["datum", "search", "78"])).len(), 1, "ask#R1062");
}

#[test]
fn an_erased_source_is_left_out_when_the_text_is_said_again() {
    let World { ada, trip, .. } = world();
    let gone = ada.add(&["Gone"]);
    let both = ada.add(&[
        "Report",
        "text=of both",
        "--derived-from",
        &gone,
        "--derived-from",
        &trip,
    ]);
    let one = ada.add(&["Leaflet", "text=of one", "--derived-from", &gone]);
    ada.done(&["datum", "erase", &gone, "--yes"]);
    for id in [&both, &one] {
        let out = ada.done(&["fact", "change", id, "text=said again"]);
        assert!(
            out.contains(&format!("sources_left_out[1]{{datum,why}}:\n  {gone},erased\n")),
            "R1080: {out}"
        );
    }
    let out = ada.done(&["datum", "search", "--stale"]);
    assert!(found(&out).is_empty(), "capture#R1074: {out}");
    assert_eq!(
        found(&ada.done(&["datum", "search", "--derived-from", &trip])),
        [both.as_str()],
        "capture#R1074"
    );
    let out = ada.done(&["fact", "change", &both, "text=and again"]);
    assert!(!out.contains("sources_left_out"), "R1080: {out}");
    ada.done(&["fact", "change", &trip, "hotel=Ritz"]);
    let out = ada.done(&["datum", "search", "--stale"]);
    assert_eq!(found(&out), [both.as_str()], "capture#R1074: {out}");
}

#[test]
fn a_merge_that_does_not_count_joins_nothing_that_was_worked_out() {
    let World { ada, ben, trip, .. } = world();
    let note = ada.add(&["Summary", "text=Two nights", "--derived-from", &trip]);
    let eve = ada.add(&["Eve"]);
    let merge = |by: &str| {
        let merge = json!({ "do": "capture", "by": by, "datums": [{ "connects": { "duplicate": trip, "of": ben } }] });
        ada.done(&["do", &merge.to_string()]);
    };
    merge(&eve);
    let out = ada.done(&["datum", "search", "--derived-from", &ben]);
    assert!(found(&out).is_empty(), "derive#R1073: {out}");
    merge(&ada.me);
    let out = ada.done(&["datum", "search", "--derived-from", &ben]);
    assert_eq!(found(&out), [note.as_str()], "derive#R1073: {out}");
}

/// More than 10,000 datums may fit each of both parts, and the one thing that fits both is older than all of them.
#[test]
fn nothing_found_among_very_many_is_not_said_to_be_nothing() {
    use dna::{capture::*, datum::vocabulary as v, sqlite::Sqlite, store::Store};
    let place = Place::new();
    let mut store = Sqlite::open(&place.store()).unwrap();
    let view = NewView {
        name: "main".into(),
        by: Some(Who::Named("Ada".into())),
        include: vec![Who::Named("Ada".into())],
        ..Default::default()
    };
    let by = store.capture(&view.capture(&store).unwrap(), 1).unwrap().recording.by;
    let put = |store: &mut Sqlite, datums: Vec<NewDatum>| {
        let capture = Capture {
            datums,
            by: Some(by.into()),
            ..Default::default()
        };
        store.capture(&capture, 1).unwrap().ids()
    };
    let alias = NewDatum::new().link(v::ALIAS, Ref::New(1)).link(v::OF, Ref::New(0));
    let field = put(
        &mut store,
        vec![NewDatum::saying("state"), NewDatum::saying("field:state"), alias],
    )[0];
    let thing = |at: usize, name: &str, state: &str| {
        let about = Ref::New(at * 3);
        [
            NewDatum::new(),
            NewDatum::fact(about, v::NAME).with(name),
            NewDatum::fact(about, field).with(state),
        ]
    };
    put(&mut store, thing(0, "Old ward plan", "open").into());
    for (name, state) in [("ward", "closed"), ("item", "open")] {
        put(&mut store, (0..10_100).flat_map(|at| thing(at, name, state)).collect());
    }
    drop(store);
    let told = place.run(&["datum", "search", "ward", "state=open"]);
    assert!(
        told.out
            .starts_with("found: \"nothing found among the newest that DNA looked at: ward state=open\"\n")
            && told
                .out
                .contains("note: DNA did not look at everything. One more word or fact helps")
            && !told.out.contains("0 things")
            && !told.out.contains("at least 0"),
        "R1077: {}",
        told.out
    );
    let json = place.json(&["datum", "search", "ward", "state=open"]);
    assert_eq!(json["answers"][0]["counted_all"], false, "R1078");
    assert!(json["note"].as_str().unwrap().contains("did not look"), "R1078");
    let out = place.run(&["datum", "search", "ward", "state=open", "plan"]).done();
    assert_eq!(found(&out).len(), 1, "R1077: {out}");
}

/// The one fact in a field of a thing.
fn fact_of(ada: &Ada, thing: &str, field: &str) -> String {
    let shown = ada.json(&["fact", "show", thing, field]);
    shown["facts"][0]["fact"].as_str().unwrap().to_owned()
}

#[test]
fn a_text_that_is_said_again_rests_on_what_holds_now() {
    let World { ada, ben, cleo, .. } = world();
    let stale = || found(&ada.done(&["datum", "search", "--stale"])).join(" ");
    let nurse = fact_of(&ada, &cleo, "job");
    ada.done(&["fact", "add", &ben, "plan=Ask the nurse", "--derived-from", &nurse]);
    assert_eq!(
        ada.done(&["datum", "search", "--stale"]),
        "found: nothing is stale\n",
        "R1077"
    );
    ada.done(&["fact", "change", &cleo, "job=doctor"]);
    assert_eq!(stale(), ben, "R1080");
    let doctor = fact_of(&ada, &cleo, "job");
    let out = ada.done(&["fact", "change", &ben, "plan=Ask the doctor"]);
    let moved = format!("sources_moved[1]{{datum,now}}:\n  {nurse},{doctor}\n");
    assert!(out.contains(&moved), "R1080: {out}");
    assert_eq!(stale(), "", "capture#R1074");
    ada.done(&["fact", "change", &cleo, "job=vet"]);
    assert_eq!(stale(), ben, "capture#R1074: told again");
    // Another wording does not hide that.
    ada.done(&["fact", "correct", &ben, "plan=Ask the doctor!"]);
    assert_eq!(stale(), ben, "capture#R1074");
    // Nothing holds in its place.
    ada.done(&["fact", "remove", &cleo, "job"]);
    let out = ada.done(&["fact", "change", &ben, "plan=Ask nobody"]);
    let left = format!("sources_left_out[1]{{datum,why}}:\n  {doctor},removed\n");
    assert!(out.contains(&left), "R1080: {out}");
    assert_eq!(stale(), "", "capture#R1074");
}

#[test]
fn a_source_that_has_ended_is_refused_with_the_one_that_holds_now() {
    let World { ada, ben, cleo, .. } = world();
    let nurse = fact_of(&ada, &cleo, "job");
    ada.done(&["fact", "add", &ben, "plan=Ask"]);
    ada.done(&["fact", "change", &cleo, "job=doctor"]);
    let doctor = fact_of(&ada, &cleo, "job");
    for typed in [
        &["fact", "add", &ben, "tip=Ask her"][..],
        &["fact", "change", &ben, "plan=Ask her"],
        &["fact", "correct", &ben, "plan=Ask her!"],
        &["datum", "add", "A tip"],
        &["datum", "add", "Another", "text=a tip"],
    ] {
        let told = ada.run(&[typed, &["--derived-from", &nurse]].concat());
        assert_eq!(told.status, 1, "R1080: {}", told.out);
        let says = format!("{nurse} does not hold any more. {doctor} holds in its place");
        assert!(told.out.contains(&says), "R1080: {}", told.out);
        assert!(told.out.contains("cause: source-ended"), "R1080: {}", told.out);
        assert!(told.help()[0].contains(&format!("--derived-from {doctor}")), "R1080");
        ada.follow(&told.help()[0]).done();
    }
    let plan = fact_of(&ada, &ben, "plan");
    let told = ada.run(&["fact", "change", &ben, "plan=Ask", "--derived-from", &plan]);
    assert!(
        told.status == 1 && told.out.contains("cause: source-ended"),
        "R1080: {}",
        told.out
    );
    ada.follow(&told.help()[0]).done();
    ada.done(&["fact", "remove", &cleo, "job"]);
    let told = ada.run(&["datum", "add", "No tip", "--derived-from", &doctor]);
    assert!(
        told.status == 1 && told.out.contains("was removed, and nothing holds in its place"),
        "R1080: {}",
        told.out
    );
    assert!(!told.help()[0].contains("--derived-from"), "R1080");
    // A plan that is still to come can be named, and who rests on it learns that it was cancelled.
    ada.done(&["fact", "add", &cleo, "trip=Rome", "--since", "2090-01-01"]);
    let shown = ada.json(&["fact", "show", &cleo, "trip", "--history"]);
    let rows = shown["facts"].as_array().unwrap().iter();
    let plan = rows.clone().find(|row| row["value"] == "Rome").unwrap();
    let plan = plan["fact"].as_str().unwrap().to_owned();
    ada.done(&["fact", "add", &ben, "packs=a map", "--derived-from", &plan]);
    let packs = |ada: &Ada| ada.json(&["fact", "show", &ben, "packs"])["facts"][0]["stale"].clone();
    assert_eq!(packs(&ada), Value::Null, "derive#R1089");
    ada.done(&["fact", "remove", &plan]);
    assert_eq!(packs(&ada), "Cleo: trip was to be Rome, now nothing", "derive#R1089");
}

#[test]
fn what_dna_is_unsure_of_is_in_a_table_beside_what_is_stale() {
    let World { ada, ben, cleo, trip } = world();
    let nurse = fact_of(&ada, &cleo, "job");
    ada.done(&["fact", "add", &trip, "tip=Pack light", "--derived-from", &nurse]);
    ada.done(&["fact", "change", &cleo, "job=doctor"]);
    ada.done(&["fact", "change", &trip, "tip=Pack"]);
    // As a program can record it, and as DNA did before.
    let old = |of: &str, field: &str, says: &str, from: &str| {
        let old = json!({ "do": "capture", "by": ada.me, "datums": [{ "key": "it", "content": says,
            "connects": { "subject": of, "field": field, "derived from": from } }] });
        let kept = ada.json(&["do", &old.to_string()]);
        kept["keys"]["it"].as_str().unwrap().to_owned()
    };
    let asks = old(&ben, "text", "Ask the nurse", &nurse);
    let stale = &["datum", "search", "--stale"][..];
    let out = ada.done(stale);
    let row = format!("{ben},Ben,text,Ask the nurse,job nurse of Cleo had ended before this was said");
    let table = |rows: &str| format!("unsure[1]{{datum,name,field,value,why}}:\n  {rows}\n");
    assert!(
        out.starts_with(&format!("found: nothing is known to be stale\n{}help", table(&row))),
        "R1077, R1081: {out}"
    );
    assert_eq!(
        offered(&ada, stale),
        [format!("dna datum show {ben} --view chat")],
        "R1077"
    );
    // Words, facts and `--derived-from` narrow it as they do what is stale.
    let from_cleo = ada.done(&[stale, &["--derived-from", &cleo]].concat());
    let none = format!("found: nothing that was derived from {cleo} is known to be stale\n");
    assert!(
        from_cleo.starts_with(&none) && from_cleo.contains(&row),
        "R1077: {from_cleo}"
    );
    let words = ada.done(&["datum", "search", "ben", "ask", "--stale"]);
    assert!(
        words.starts_with("found: \"nothing is known to be stale of what fits: ben ask\"\nunsure[1]"),
        "R1077: {words}"
    );
    for other in [&["zebra"][..], &["city=Paris"], &["--derived-from", &trip]] {
        let out = ada.done(&[stale, other].concat());
        assert!(!out.contains("unsure"), "ask#R1088: {out}");
    }
    // Both tables are there when both have rows.
    ada.done(&["fact", "change", &cleo, "job=vet"]);
    let out = ada.done(stale);
    assert_eq!(found(&out), [trip.as_str()], "R1076: {out}");
    assert_eq!(rows(&out, "unsure"), [row.as_str()], "R1076: {out}");
    // A thing with a text of each kind is in both.
    ada.done(&[
        "fact",
        "add",
        &ben,
        "plan=Go",
        "--derived-from",
        &fact_of(&ada, &cleo, "job"),
    ]);
    ada.done(&["fact", "change", &cleo, "job=cook"]);
    let out = ada.done(stale);
    assert!(found(&out).contains(&ben.as_str()), "ask#R1088: {out}");
    assert_eq!(rows(&out, "unsure"), [row.as_str()], "ask#R1088: {out}");
    // What rests on such a text is unsure itself.
    let next = old(&cleo, "text", "Call Ben", &asks);
    let out = ada.done(stale);
    let row = format!("{cleo},Cleo,text,Call Ben,\"Ben: text is unsure itself\"");
    assert_eq!(rows(&out, "unsure")[0], row, "R1081: {out}");
    // The same word stands wherever a person reads it.
    let shown = ada.done(&["fact", "show", &ben, "text"]);
    assert!(
        shown.contains(",unsure}:") && !shown.contains("stale"),
        "R1081: {shown}"
    );
    let shown = ada.done(&["datum", "show", &next]);
    assert!(
        shown.contains("unsure: \"Ben: text is unsure itself\""),
        "R1081: {shown}"
    );
    let json = ada.json(stale);
    let unsure = &json["answers"][0]["unsure"];
    assert_eq!(
        (&unsure["count"], &unsure["counted_all"]),
        (&json!(2), &json!(true)),
        "R1078"
    );
    let fit = &unsure["datums"][1]["fits"][0];
    let why = "job nurse of Cleo had ended before this was said";
    assert_eq!(
        (&fit["state"], &fit["stale"], &fit["unsure"]),
        (&json!("unsure"), &Value::Null, &json!(why)),
        "R1081"
    );
    assert!(
        ada.json(&["datum", "search", "ben"])["answers"][0]
            .get("unsure")
            .is_none(),
        "R1078"
    );
    // The option that listed them was never released.
    assert_eq!(ada.run(&["datum", "search", "--cannot-tell"]).status, 2, "R1075");
    // A correction of such a text is based on what holds now, since DNA could never tell of it.
    let out = ada.done(&["fact", "correct", &ben, "text=Ask the cook"]);
    assert!(out.contains("sources_moved[1]"), "R1080: {out}");
    assert!(!ada.done(stale).contains(",text,Ask the cook"), "capture#R1074");
}

#[test]
fn each_table_of_what_is_stale_stops_by_itself() {
    let World { ada, cleo, .. } = world();
    let nurse = fact_of(&ada, &cleo, "job");
    ada.done(&["fact", "change", &cleo, "job=doctor"]);
    let texts = (0..35).map(|at| json!({ "content": format!("Tip {at}"), "connects": { "derived from": nurse } }));
    let all = json!({ "do": "capture", "by": ada.me, "datums": texts.collect::<Vec<_>>() });
    ada.done(&["do", &all.to_string()]);
    let told = ada.run(&["datum", "search", "--stale"]);
    assert!(
        told.out.contains("\nunsure_count: 35\nunsure[30]{"),
        "R1077: {}",
        told.out
    );
    assert!(
        !told.out.contains("found_count") && told.out.contains("more: true"),
        "R1077"
    );
    let full = ada.done(&["datum", "search", "--stale", "--full"]);
    assert!(
        full.contains("\nunsure[35]{") && !full.contains("unsure_count"),
        "R1077: {full}"
    );
}

#[test]
fn a_text_on_a_plan_that_was_called_off_before_is_never_fresh() {
    let World { ada, ben, cleo, .. } = world();
    ada.done(&["fact", "add", &cleo, "trip=Rome", "--since", "2090-01-01"]);
    let shown = ada.json(&["fact", "show", &cleo, "trip", "--history"]);
    let plan = shown["facts"][0]["fact"].as_str().unwrap().to_owned();
    ada.done(&["fact", "remove", &plan]);
    let raw = json!({ "do": "capture", "by": ada.me, "datums": [{ "content": "Pack for Rome",
        "connects": { "subject": ben, "field": "text", "derived from": plan } }] });
    ada.done(&["do", &raw.to_string()]);
    let out = ada.done(&["datum", "search", "--stale"]);
    let row = format!("{ben},Ben,text,Pack for Rome,trip Rome of Cleo had ended before this was said");
    assert_eq!(rows(&out, "unsure"), [row.as_str()], "derive#R820: {out}");
}

#[test]
fn a_source_that_the_view_does_not_count_is_not_lost() {
    let World { ada, ben, cleo, .. } = world();
    let eve = ada.add(&["Eve"]);
    ada.done(&[
        "view",
        "new",
        "both",
        "--by",
        &ada.me,
        "--include",
        &ada.me,
        "--include",
        &eve,
    ]);
    ada.done(&["fact", "add", &cleo, "mood=low", "--by", &eve]);
    let mood = |view: &str| {
        let shown = ada.json(&["fact", "show", &cleo, "mood", "--view", view]);
        shown["facts"][0]["fact"].as_str().unwrap().to_owned()
    };
    let low = mood("both");
    ada.done(&[
        "fact",
        "add",
        &ben,
        "plan=Call Cleo",
        "--derived-from",
        &low,
        "--view",
        "both",
    ]);
    // The view of the world here leaves Eve out.
    let out = ada.done(&["fact", "change", &ben, "plan=Call Cleo soon"]);
    assert!(!out.contains("sources_"), "capture#R1074: {out}");
    let stale = |view: &str| ada.done(&["datum", "search", "--stale", "--view", view]);
    let out = stale("chat");
    let why = "the view does not include who recorded mood low of Cleo";
    assert!(rows(&out, "unsure")[0].ends_with(why), "capture#R1074: {out}");
    assert_eq!(stale("both"), "found: nothing is stale\n", "capture#R1074");
    ada.done(&["fact", "change", &cleo, "mood=high", "--by", &eve, "--view", "both"]);
    assert_eq!(found(&stale("both")), [ben.as_str()], "capture#R1074");
}
