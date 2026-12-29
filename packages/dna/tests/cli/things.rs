//! `datum add`, `datum show`, and `datum` alone: what a person sees of a thing, a note, and a fact.

use super::{
    captured,
    names::{words, Ada},
    Place, Told,
};
use serde_json::{json, Value};

/// The rows of a table in TOON, without its head.
fn table<'a>(out: &'a str, name: &str) -> Vec<&'a str> {
    let mut lines = out.lines().skip_while(|line| !line.starts_with(&format!("{name}[")));
    lines.next();
    lines.take_while(|line| line.starts_with("  ")).map(str::trim).collect()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

/// R885, R1041, R1043
#[test]
fn a_thing_is_added_with_its_name_facts_links_and_alias_at_once() {
    let ada = Ada::new();
    let ben = ada.add(&["Ben", "--alias", "ben"]);
    let typed = [
        "datum",
        "add",
        "Buy milk",
        "friend=@ben",
        "dna:text=a longer text",
        "color=ben",
        "--alias",
        "milk",
    ];
    let told = ada.run(&typed);
    let out = &told.out;
    assert!(out.contains("\nname: Buy milk\naliases: milk\n"), "R885: {out}");
    let facts = table(out, "facts");
    assert!(
        out.contains("facts[3]{field,value,links_to,fact}:"),
        "R885, R1044: {out}"
    );
    assert!(
        facts[0].starts_with(&format!("friend,null,Ben ({ben}),")),
        "R1043: {out}"
    );
    assert!(facts[1].starts_with("\"dna:text\",a longer text,null,"), "R885: {out}");
    let could = table(out, "could_link");
    assert!(
        could.len() == 1 && could[0].starts_with(&format!("color,ben,Ben ({ben}),")),
        "R1043: {out}"
    );
    ada.follow_all(&told);
    let shown = ada.done(&["datum", "show", "milk"]);
    assert!(
        shown.contains(&format!(",null,Ben ({ben}),")) && !shown.contains(",ben,"),
        "R1043: {shown}"
    );
    // All or none: one link that leads nowhere keeps back the thing, the other facts, and the field.
    ada.refused(&["datum", "add", "Tea", "origin=Assam", "friend=@nobody"], "not-named");
    ada.refused(&["datum", "show", "Tea"], "not-named");
    ada.refused(&["alias", "show", "field:origin"], "not-named");
}

/// R885
#[test]
fn a_name_is_needed_and_forgotten_quotes_are_told() {
    let ada = Ada::new();
    ada.not_understood(&["datum", "add"]);
    ada.refused(&["datum", "add", ""], "not-named");
    ada.refused(&["datum", "add", "  "], "not-named");
    let told = ada.run(&["datum", "add", "Buy", "milk", "friend=Ben", "Lee"]);
    assert_eq!(told.status, 2, "R885: {}", told.out);
    assert!(
        told.help()[0].contains("datum add 'Buy milk' 'friend=Ben Lee'"),
        "R885: {}",
        told.out
    );
    ada.follow_all(&told);
}

/// R1045
#[test]
fn a_name_that_others_have_is_kept_and_they_are_listed() {
    let ada = Ada::new();
    let first = ada.add(&["Ann"]);
    let told = ada.run(&["datum", "add", "Ann"]);
    assert!(
        told.out.contains(&format!("name_is_also_of[1]: Ann ({first})")),
        "R1045: {}",
        told.out
    );
    ada.follow_all(&told);
    let third = ada.json(&["datum", "add", "Ann"]);
    assert_eq!(third["name_is_also_of"].as_array().unwrap().len(), 2, "R1045: {third}");
}

/// R1046
#[test]
fn a_thing_is_shown_with_what_links_to_it_and_the_sets_it_is_in() {
    let ada = Ada::new();
    ada.take_in(&["Bo"]);
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    let trip = ada.add(&["Trip", "with=@ann"]);
    ada.done(&["fact", "add", &trip, "leader=@ann", "--by", "Bo"]);
    ada.done(&["list", "change", "Trip", "--add", "ann"]);
    let note = json!({ "by": ada.me, "datums": [{ "content": "Ann likes tea", "connects": { "subject": ann } }] });
    let note = text(&ada.json(&["request", &captured(&note.to_string())])["ids"][0]);

    let told = ada.run(&["datum", "show", "ann"]);
    let out = &told.out;
    assert!(
        out.starts_with(&format!("datum: {ann}\nname: Ann\naliases: ann\nby: Ada (")),
        "R1046: {out}"
    );
    let links = table(out, "linked_by");
    assert!(out.contains("linked_by[2]{from,field,by,fact}:"), "R1046: {out}");
    assert!(
        links[0].starts_with(&format!("Trip ({trip}),leader (")) && links[0].contains(",Bo ("),
        "R1046: {out}"
    );
    assert!(links[1].starts_with(&format!("Trip ({trip}),with (")), "R1046: {out}");
    assert!(
        table(out, "member_of")[0].starts_with(&format!("Trip ({trip}),Ada (")),
        "R1046: {out}"
    );
    assert!(
        table(out, "connected_by")[0].contains(&format!("subject,{note},Ann likes tea,")),
        "R1046: {out}"
    );
    // How DNA holds the alias, the name and the change is in no table.
    assert!(!out.contains("alias,") && !out.contains(",because,"), "R1046: {out}");
    ada.follow_all(&told);

    let set = ada.run(&["datum", "show", "Trip"]);
    assert!(
        set.out.contains("\nmembers: 1\n") && set.help()[0].contains("list show Trip"),
        "R1046: {}",
        set.out
    );
    ada.follow_all(&set);

    let json = ada.json(&["datum", "show", "ann"]);
    assert_eq!(json["linked_by"][0]["from"], *trip, "R1047: {json}");
    assert_eq!(
        [
            &json["linked_by_count"],
            &json["member_of_count"],
            &json["connected_by_count"],
            &json["facts_count"]
        ],
        [&json!(2), &json!(1), &json!(1), &json!(1)],
        "R1047: {json}"
    );
    assert_eq!(json["names"][&trip], "Trip", "R1047: {json}");
}

/// R1046: a note of one text, as DNA 0.1.0 made it, and a message.
#[test]
fn a_note_and_a_message_are_shown_with_what_they_say() {
    let ada = Ada::new();
    let note = ada.content("Feed the starter");
    let told = ada.run(&["datum", "show", &note]);
    assert!(
        told.out.contains("\ncontent: Feed the starter\n"),
        "R1046: {}",
        told.out
    );
    assert!(told.out.contains("0 facts hold about"), "R1046, R580: {}", told.out);
    ada.follow_all(&told);
    let thread = ada.add(&["Plans"]);
    let message = ada.post(&thread, "Shall we?", json!({ "awaits": [ada.me] }));
    let told = ada.run(&["datum", "show", &message]);
    assert!(
        table(&told.out, "facts")[0].starts_with("\"dna:text\",Shall we?,"),
        "R1046: {}",
        told.out
    );
    assert!(
        table(&told.out, "member_of")[0].starts_with(&format!("Plans ({thread})")),
        "R1046: {}",
        told.out
    );
    // The wait is a fact here, so it can be dealt with.
    let wait = table(&told.out, "facts")
        .into_iter()
        .find(|row| row.starts_with("\"dna:awaits\","))
        .unwrap();
    let wait = wait.rsplit(',').next().unwrap();
    ada.done(&["fact", "add", wait, "dna:dealt_with=true"]);
    // A note that was replaced, and one that was withdrawn, say so.
    let newer = json!({ "by": ada.me, "datums": [{ "content": "Feed it daily", "connects": { "replaces": note } }] });
    let newer = text(&ada.json(&["request", &captured(&newer.to_string())])["ids"][0]);
    let told = ada.run(&["datum", "show", &note]);
    assert!(
        told.out.contains("became: corrected") && told.out.contains(&format!("into: {newer}")),
        "R1046: {}",
        told.out
    );
    ada.follow_all(&told);
    let gone = json!({ "by": ada.me, "datums": [{ "connects": { "withdraws": newer } }] });
    ada.done(&["request", &captured(&gone.to_string())]);
    let told = ada.run(&["datum", "show", &newer]);
    assert!(told.out.contains("became: "), "R1046: {}", told.out);
    ada.follow_all(&told);
}

/// Facts in each state that #110 makes, and what `datum show` says of the thing and of each fact.
struct States {
    ada: Ada,
    thing: String,
    ben: String,
    cy: String,
    /// The state, and the fact.
    facts: Vec<(&'static str, String)>,
}

impl States {
    fn new() -> Self {
        let ada = Ada::new();
        let ben = ada.add(&["Ben", "--alias", "ben"]);
        let cy = ada.add(&["Cy", "--alias", "cy"]);
        let made = ada.json(&[
            "datum", "add", "Trip", "a=@ben", "b=@ben", "c=@ben", "d=@ben", "e=@ben", "--alias", "trip",
        ]);
        let thing = text(&made["datum"]);
        let fact = |at: usize| text(&made["facts"][at]["fact"]);
        ada.done(&["fact", "change", "trip", "a=@cy"]);
        ada.done(&["fact", "correct", "trip", "b=@cy"]);
        ada.done(&["fact", "remove", "trip", "c"]);
        ada.done(&["datum", "erase", &fact(3), "--yes"]);
        let planned = ada.json(&["fact", "add", "trip", "f=@ben", "--since", "2999-01-01"]);
        let facts = vec![
            ("changed", fact(0)),
            ("corrected", fact(1)),
            ("removed", fact(2)),
            ("erased", fact(3)),
            ("holds", fact(4)),
            ("not-yet", text(&planned["keys"]["fact"])),
        ];
        States {
            ada,
            thing,
            ben,
            cy,
            facts,
        }
    }
}

/// R1046, R1047
#[test]
fn what_links_follows_each_change_correction_removal_plan_and_erasure() {
    let states = States::new();
    let (ada, ben, cy) = (&states.ada, &states.ben, &states.cy);
    for (state, fact) in &states.facts {
        for more in [&[][..], &["--history"]] {
            let told = ada.run(&[&["datum", "show", fact], more].concat());
            let out = &told.out;
            assert_eq!(told.status, 0, "R1046: {state}: {out}");
            assert!(
                out.contains(&format!("about: Trip ({})", states.thing)),
                "R1046: {state}: {out}"
            );
            let says = match *state {
                "erased" => "marks: erased".to_owned(),
                "holds" => format!("links_to: Ben ({ben})"),
                state => format!("became: {state}"),
            };
            assert!(out.contains(&says), "R1046: {state}: {out}");
            assert!(*state != "holds" || !out.contains("\nbecame:"), "R1046: {out}");
            ada.follow_all(&told);
            // The first step brought it back.
            if *state == "removed" {
                ada.done(&["fact", "remove", fact]);
            }
        }
    }
    let linking = |to: &str, more: &[&str]| -> Vec<String> {
        let shown = ada.json(&[&["datum", "show", to], more].concat());
        let rows = shown["linked_by"].as_array().unwrap();
        let mut fields: Vec<String> = rows
            .iter()
            .map(|row| text(&shown["names"][row["field"].as_str().unwrap()]))
            .collect();
        assert_eq!(shown["linked_by_count"], fields.len(), "R1047: {shown}");
        fields.sort();
        fields
    };
    // What is erased links no more: the link is what the fact said (R1160). A plan does not hold yet.
    let now = linking("ben", &[]);
    assert!(
        now.contains(&"e".to_owned()) && !now.iter().any(|one| "abcd".contains(one)),
        "R1046: {now:?}"
    );
    assert_eq!(linking("cy", &[]), ["a", "b"], "R1046: {cy}");
    assert!(
        linking("ben", &["--at", "2999-06-01"]).contains(&"f".to_owned()),
        "R1047"
    );
    let before = &states.facts[4].1;
    assert_eq!(
        linking("ben", &["--recorded-by", before]),
        ["a", "b", "c", "e"],
        "R1047, R1160"
    );

    let shown = ada.done(&["datum", "show", "trip"]);
    assert!(
        !shown.contains("corrected") && !shown.contains("removed"),
        "R1046: {shown}"
    );
    let told = ada.run(&["datum", "show", "trip", "--history"]);
    for state in ["changed", "corrected", "removed", "not-yet", "holds"] {
        assert!(told.out.contains(&format!(",{state},")), "R1047: {state}: {}", told.out);
    }
    ada.follow_all(&told);
    ada.follow_all(&ada.run(&["datum", "show", "trip"]));
}

/// R1047
#[test]
fn a_long_table_stops_at_thirty_and_tells_the_total() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    ada.done(&["datum", "add", "first", "friend=@ann"]);
    let field = text(&ada.json(&["alias", "show", "field:friend"])["datum"]);
    let links: Vec<_> = (0..1100)
        .map(|at| json!({ "connects": { "subject": format!("#{at}"), "field": field, "value": ann } }))
        .collect();
    let things: Vec<_> = (0..1100).map(|at| json!({ "key": at.to_string() })).collect();
    let datums = [things, links].concat();
    let all = json!({ "by": ada.me, "datums": datums });
    ada.done(&["request", &captured(&all.to_string())]);
    let told = ada.run(&["datum", "show", "ann"]);
    assert!(
        told.out.contains("linked_by[30]{") && told.out.contains("linked_by_count: 1101"),
        "R1047: {}",
        told.out
    );
    assert!(
        told.help().iter().any(|one| one.contains("--limit all")),
        "R1047: {}",
        told.out
    );
    ada.follow_all(&told);
    let json = ada.json(&["datum", "show", "ann"]);
    assert_eq!(json["linked_by"].as_array().unwrap().len(), 100, "R1047");
    assert_eq!(json["linked_by_count"], 1101, "R1047");
}

/// R1048
#[test]
fn the_only_view_needs_no_name_and_with_several_a_datum_is_shown_as_captured() {
    let place = Place::new();
    let me = text(&place.json(&["view", "add", "chat", "--by", "Ada"])["by"]);
    let follow = |told: &Told| {
        for one in told.help() {
            assert_eq!(place.follow(&one, &me).status, 0, "R583: {one}");
        }
    };
    let told = place.run(&["datum", "add", "Ann", "age=30", "--by", "Ada"]);
    follow(&told);
    let ann = text(&place.json(&["datum", "show", "Ann", "--all"])["datum"]);
    place.run(&["view", "add", "other", "--by", &me]).done();
    let told = place.run(&["datum", "show", &ann]);
    assert!(told.out.contains("no view is named"), "R1048: {}", told.out);
    assert!(
        told.help().len() == 2 && told.out.contains("--view other"),
        "R1048: {}",
        told.out
    );
    follow(&told);
    let marks = || place.json(&["datum", "show", &ann])["marks"].clone();
    assert_eq!(marks(), json!([]), "R1048");
    place.run(&["datum", "erase", &ann, "--yes", "--by", &me]).done();
    assert_eq!(marks(), json!(["erased"]), "R1048");
    let told = place.run(&["datum", "show", &ann]).done();
    assert!(told.contains("\nmarks: erased\n"), "R1048: {told}");
    let told = place.run(&["datum", "show", "Ann"]);
    assert!(
        told.status == 1 && told.out.contains("cause: no-view"),
        "R1048: {}",
        told.out
    );
    follow(&place.run(&["datum"]));
}

/// R1049
#[test]
fn datum_alone_shows_the_newest_things_and_notes() {
    let empty = Place::new();
    let told = empty.run(&["datum"]);
    assert!(told.out.starts_with("datums: 0 "), "R1049, R580: {}", told.out);
    let ada = Ada::new();
    ada.done(&[
        "datum",
        "add",
        "Buy milk",
        "dna:text=two litres",
        "for=@Ada",
        "--alias",
        "milk",
    ]);
    let note = ada.content("a loose note");
    let told = ada.run(&["datum"]);
    let rows = table(&told.out, "datums");
    assert!(
        told.out.starts_with("datums[4]{datum,name,says,by,recorded_at}:"),
        "R1049: {}",
        told.out
    );
    assert!(
        rows[0].starts_with(&format!("{note},null,a loose note,Ada (")),
        "R1049: {}",
        told.out
    );
    assert!(rows[1].contains(",Buy milk,two litres,Ada ("), "R1049: {}", told.out);
    assert!(rows[2].contains(&format!("{},Ada,", ada.me)), "R1049: {}", told.out);
    ada.follow_all(&told);
    for at in 0..40 {
        ada.content(format!("note {at}"));
    }
    let told = ada.run(&["datum"]);
    assert!(told.out.starts_with("datums[30]"), "R1049: {}", told.out);
    let next = told.help().into_iter().find(|one| one.contains("--cursor")).unwrap();
    let rest = ada.follow(&next);
    assert_eq!(table(&rest.out, "datums").len(), 15, "R1049: {}", rest.out);
    ada.follow_all(&told);
    ada.follow_all(&rest);
}

/// R1050: each old form tells the new one, records nothing, and what it offers works.
#[test]
fn a_form_that_went_is_refused_with_the_one_of_today() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    let capture = json!({ "by": ada.me, "view": "chat", "datums": [{ "content": "x" }] }).to_string();
    for (typed, offered) in [
        (&["datum", "get", "ann"][..], "datum show ann "),
        (&["datum", "get", &ann, "ann"], "datum show"),
        (&["datum", "connections", "ann"], "datum show ann "),
        (
            &["datum", "connections", &ann, "--role", "subject"],
            "\"role\":\"subject\"",
        ),
        (
            &["datum", "connections", &ann, "--without", "answers", "--most", "3"],
            "\"without\"",
        ),
        (&["datum", "capture", &capture], "request '{\"do\":\"capture\""),
        (&["datum", "add", "--name", "Bo"], "datum add Bo "),
        (
            &["datum", "add", "some text", "--name", "Bo"],
            "datum add Bo 'dna:text=some text'",
        ),
        (
            &["datum", "add", "Bo", "--connect", "derived from=ann"],
            "datum add Bo dna:derived_from=@ann",
        ),
        (
            &["datum", "add", "a note", "--connect", "subject=ann"],
            "datum add 'a note' about=@ann",
        ),
        (&["datum", "add", "--alias", "bo"], "datum add <name> --alias bo"),
    ] {
        let before = ada.last();
        let told = ada.run(typed);
        assert_eq!(told.status, 2, "R1050: {typed:?}: {}", told.out);
        assert_eq!(ada.last(), before, "R1050: {typed:?}");
        let help = told.help();
        assert!(
            help.iter().any(|one| one.contains(offered)),
            "R1050: {typed:?}: {}",
            told.out
        );
        for one in help {
            let next = ada.place.follow_in("chat", &one, &ada.me);
            assert_eq!(next.status, 0, "R1050: {typed:?}: {one}: {}", next.out);
        }
    }
    let help = ada.done(&["datum", "--help"]);
    for gone in ["capture", "connections", "\n  get"] {
        assert!(!help.contains(gone), "R1050: {gone}: {help}");
    }
    let help = ada.done(&["datum", "add", "--help"]);
    assert!(
        !help.contains("--name") && !help.contains("--connect") && help.contains('@'),
        "R1050: {help}"
    );
}

/// R1044: a fact that a program made with a value and a link, or with two links, hides neither.
#[test]
fn a_fact_with_a_value_and_links_shows_all_of_them() {
    let ada = Ada::new();
    let [ann, ben, cy] = ["Ann", "Ben", "Cy"].map(|name| ada.add(&[name]));
    ada.done(&["fact", "add", &ann, "friend=x"]);
    let field = text(&ada.json(&["alias", "show", "field:friend"])["datum"]);
    let datums = json!([
        { "content": "best", "connects": { "subject": ann, "field": field, "value": ben, "added_beside": field } },
        { "connects": { "subject": ann, "field": field, "value": [ben, cy], "added_beside": field } },
    ]);
    ada.done(&[
        "request",
        &captured(&json!({ "by": ada.me, "datums": datums }).to_string()),
    ]);
    for typed in [&["fact", "show", &ann, "friend"][..], &["datum", "show", &ann]] {
        let out = ada.done(typed);
        assert!(out.contains(&format!("best,Ben ({ben}),")), "R1044: {out}");
        assert!(out.contains(&format!("null,Ben ({ben}) / Cy ({cy}),")), "R1044: {out}");
        let json = ada.json(typed);
        let facts = json["facts"].as_array().unwrap();
        assert!(
            facts.iter().any(|row| row["links_to"] == json!([ben, cy])),
            "R1044: {json}"
        );
    }
}

/// R1039: a reason that was recorded with what it explains is no note. A note that is named as a reason stays one.
#[test]
fn a_reason_is_no_note() {
    let ada = Ada::new();
    let note = ada.content("the old key leaked");
    let with_reason = |why: &str, datums: Value| {
        ada.done(&[
            "request",
            &captured(&json!({ "by": ada.me, "why": why, "datums": datums }).to_string()),
        ]);
    };
    with_reason(
        "#r",
        json!([{ "content": "one" }, { "key": "r", "content": "only a reason" }]),
    );
    with_reason(&note, json!([{ "content": "two" }]));
    let told = ada.done(&["datum"]);
    assert!(!told.contains("only a reason"), "R1039: {told}");
    for text in ["one", "two", "the old key leaked"] {
        assert!(told.contains(text), "R1039: {text}: {told}");
    }
}

/// R1045, R1046: a name that nobody looked for, and an answer that was kept.
#[test]
fn what_dna_did_not_look_at_is_said_or_offered() {
    let ada = Ada::new();
    ada.add(&["Ann"]);
    let kept = ada.add(&["Ann is well", "--derived-from", "Ann"]);
    let told = ada.run(&["datum", "show", "Ann"]);
    assert!(
        told.out.contains("derived_from_it: 1 thing or note"),
        "R1082: {}",
        told.out
    );
    ada.follow_all(&told);
    ada.follow_all(&ada.run(&["datum", "show", &kept]));
    assert!(ada.done(&["datum"]).contains("Ann is well"), "R1039");
}

/// R1044: a link has a column of its own, wherever a value is shown.
#[test]
fn a_link_and_a_word_are_in_columns_of_their_own() {
    let ada = Ada::new();
    let ben = ada.add(&["Ben", "--alias", "ben"]);
    let thing = ada.add(&["Trip", "with=@ben", "to=Rome"]);
    for typed in [
        words(&["fact", "show", &thing]),
        words(&["fact", "show", &thing, "with", "--history"]),
        words(&["datum", "show", &thing]),
    ] {
        let typed: Vec<&str> = typed.iter().map(String::as_str).collect();
        let out = ada.done(&typed);
        assert!(
            out.contains("links_to") && out.contains(&format!("Ben ({ben})")),
            "R1044: {out}"
        );
        let json = ada.json(&typed);
        let row = json["facts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["links_to"].is_string())
            .unwrap();
        assert!(row["value"].is_null() && row["links_to"] == *ben, "R1044: {row}");
    }
    let only = ada.done(&["fact", "show", &thing, "with"]);
    assert!(only.starts_with("facts[1]{links_to,by,fact}:"), "R1044: {only}");
    let none = ada.done(&["fact", "show", &thing, "to"]);
    assert!(none.starts_with("facts[1]{value,by,fact}:"), "R1044: {none}");
    let set = ada.add(&["Trips"]);
    ada.done(&["list", "change", &set, "--add", &thing]);
    let out = ada.done(&["list", "show", &set, "--field", "with"]);
    assert!(out.contains(&format!("Ben ({ben})")), "R1044: {out}");
}

/// Everything that `datum show` tells, however it is written.
fn shown(ada: &Ada, typed: &[&str]) -> Value {
    ada.json(&[&["datum", "show"], typed].concat())
}

/// R1039, R1055: what others say of a thing later does not take it out of the list.
#[test]
fn a_thing_that_others_use_later_stays_listed() {
    let ada = Ada::new();
    let chapter = ada.add(&["Chapter 1"]);
    let bare = ada.content("a chapter without a name");
    let zoe = text(&ada.json(&["view", "add", "other", "--by", "Zoe", "--include", "Zoe"])["by"]);
    for id in [&chapter, &bare] {
        let uses = json!({ "by": zoe, "datums": [
            { "content": 300, "connects": { "subject": zoe, "field": id } },
            { "content": "x", "connects": { "subject": zoe, "field": "dna:text", "starts_at": id } },
        ]});
        ada.done(&["request", &captured(&uses.to_string())]);
    }
    // One that is named in the same capture as what starts there is a thing too, and a bare date is none.
    let story = json!({ "by": ada.me, "datums": [
        { "key": "two", "connects": {} }, { "content": "Chapter 2", "connects": { "subject": "#two", "field": "dna:name" } },
        { "key": "date", "content": "2026-05-01" },
        { "content": "tired", "connects": { "subject": chapter, "field": "dna:text", "starts_at": "#two" } },
        { "content": "awake", "connects": { "subject": chapter, "field": "dna:text", "starts_at": "#date" } },
    ]});
    ada.done(&["request", &captured(&story.to_string())]);
    let out = ada.done(&["datum"]);
    for name in ["Chapter 1", "a chapter without a name", "Chapter 2"] {
        assert!(out.contains(name), "R1055: {name}: {out}");
    }
    assert!(!out.contains("2026-05-01\""), "R1039: {out}");
    let shown = shown(&ada, &[&chapter]);
    assert_eq!(shown["became"], Value::Null, "R1046: {shown}");
}

/// R1039, R1054
#[test]
fn what_links_to_one_of_those_that_were_merged_links_to_all() {
    let ada = Ada::new();
    let annie = ada.add(&["Annie", "--alias", "annie"]);
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    let trip = ada.add(&["Trip", "with=@annie", "leader=@ann"]);
    ada.done(&["list", "change", "Trip", "--add", "annie"]);
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": annie, "of": ann } }] });
    ada.done(&["request", &captured(&merge.to_string())]);
    for (name, line) in [("annie", "merged_into"), ("ann", "merged_from")] {
        let told = ada.run(&["datum", "show", name]);
        assert_eq!(table(&told.out, "linked_by").len(), 2, "R1054: {}", told.out);
        assert_eq!(table(&told.out, "member_of").len(), 1, "R1054: {}", told.out);
        assert!(told.out.contains(&format!("\n{line}")), "R1046: {}", told.out);
        ada.follow_all(&told);
        let json = shown(&ada, &[name]);
        assert_eq!(json["linked_by_count"], 2, "R1054: {json}");
    }
    let listed = ada.json(&["datum"]);
    let ids: Vec<&Value> = listed["datums"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["id"])
        .collect();
    assert!(
        ids.contains(&&json!(ann)) && !ids.contains(&&json!(annie)),
        "R1039: {listed}"
    );
    assert!(ids.contains(&&json!(trip)), "R1039: {listed}");
}

/// R1055, R1056: `datum add <text> --connect <role>=<datum>` of 0.1.0 made such notes.
#[test]
fn a_note_that_connects_in_one_role_is_listed_and_shown_with_its_text() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let roles = [
        "value", "from", "of", "by", "type", "set", "member", "timeline", "field", "subject", "alias", "view",
    ];
    for role in roles {
        let note =
            json!({ "by": ada.me, "datums": [{ "content": format!("a note by {role}"), "connects": { role: ann } }] });
        ada.done(&["request", &captured(&note.to_string())]);
    }
    let listed = ada.done(&["datum"]);
    let shown = ada.done(&["datum", "show", &ann]);
    for role in roles {
        let said = format!("a note by {role}");
        assert!(listed.contains(&said), "R1055: {said}: {listed}");
        let rows = table(&shown, "connected_by");
        let row = rows.iter().find(|row| row.contains(&said));
        assert!(row.is_some_and(|row| row.contains(role)), "R1056: {said}: {shown}");
    }
    assert!(shown.contains("linked_by: \"0 facts link to"), "R1046: {shown}");
}

/// R1057: what holds in a story only is no lost fact, and DNA says where it holds.
#[test]
fn a_fact_of_a_story_holds_there_and_the_answer_says_so() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    let story = ada.add(&["Mist", "--alias", "mist"]);
    let fact = json!({ "by": ada.me, "datums": [
        { "content": "a fear of water", "connects": { "subject": ann, "field": "dna:text", "claimed_in": story } },
    ]});
    let fact = text(&ada.json(&["request", &captured(&fact.to_string())])["ids"][0]);
    for command in ["datum", "fact"] {
        let told = ada.run(&[command, "show", &fact]);
        assert!(
            !told.out.contains("gone") && told.out.contains("a fear of water") && told.out.contains(&story),
            "R1057: {}",
            told.out
        );
        ada.follow_all(&told);
    }
    let typed: [&[&str]; 4] = [
        &["datum", "show", "ann"],
        &["fact", "show", "ann"],
        &["fact", "show", "ann", "dna:text"],
        &["fact", "show", "ann", "--history"],
    ];
    for typed in typed {
        let told = ada.run(typed);
        assert!(!told.out.contains("a fear of water"), "R1057: {}", told.out);
        assert!(
            told.out.contains(&format!("also_holds_in[1]: Mist ({story})")),
            "R1057: {typed:?}: {}",
            told.out
        );
        let offered = told.help().into_iter().find(|one| one.contains("--scope"));
        let there = ada.follow(&offered.unwrap());
        assert!(there.out.contains("a fear of water"), "R1057: {}", there.out);
        ada.follow_all(&told);
        assert_eq!(ada.json(typed)["also_holds_in"], json!([story]), "R1057");
    }
    // The rows of JSON say in which scope a fact holds.
    let there = shown(&ada, &["ann", "--scope", "mist"]);
    let rows = there["facts"].as_array().unwrap();
    let row = rows.iter().find(|row| row["value"] == "a fear of water").unwrap();
    assert_eq!(row["scope"], *story, "R1047: {there}");
    assert_eq!(there["also_holds_in"], json!([]), "R1057: {there}");
}

/// R1047: what a datum connects is a table as the others are.
#[test]
fn a_long_table_of_what_a_datum_connects_stops_at_thirty_too() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let things: Vec<_> = (0..150).map(|at| json!({ "key": at.to_string() })).collect();
    let all: Vec<_> = (0..150).map(|at| format!("#{at}")).collect();
    let note = json!({ "key": "note", "content": "about many", "connects": { "because": all } });
    let datums = [things, vec![note]].concat();
    let capture = json!({ "by": ada.me, "datums": datums });
    let note = text(&ada.json(&["request", &captured(&capture.to_string())])["keys"]["note"]);
    let told = ada.run(&["datum", "show", &note]);
    assert!(
        told.out.contains("connects[30]{") && told.out.contains("connects_count: 150"),
        "R1047: {}",
        told.out
    );
    ada.follow_all(&told);
    let json = shown(&ada, &[&note]);
    assert_eq!(json["connects"].as_array().unwrap().len(), 100, "R1047");
    assert_eq!(json["connects_count"], 150, "R1047");
    // Without a view it is the same.
    ada.done(&["view", "add", "other", "--by", &ada.me]);
    let told = ada.place.run(&["datum", "show", &note]).done();
    assert!(
        told.contains("connects[30]{") && told.contains("connects_count: 150"),
        "R1047: {told}"
    );
    assert!(!told.contains(&ann), "R1048");
}

/// R1045, R998: an alias is read before a name, so it takes the name of another over.
#[test]
fn an_alias_of_a_new_datum_that_is_the_name_of_another_is_told() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let told = ada.run(&["datum", "add", "Bob", "--alias", "ann", "--alias", "bob"]);
    assert!(
        told.out.contains(&format!("also_name_of[1]: Ann ({ann})")),
        "R1045: {}",
        told.out
    );
    ada.follow_all(&told);
    let json = ada.json(&["datum", "add", "Eve", "--alias", "Ann Lee", "--alias", "eve"]);
    assert_eq!(json["also_name_of"], Value::Null, "R1045: {json}");
}

/// R582, R1049: with `--no-truncate` it is the same table, with each text whole.
#[test]
fn the_newest_with_whole_texts_are_the_same_table_with_nothing_cut() {
    let ada = Ada::new();
    let long = "a long word ".repeat(60);
    ada.done(&["datum", "add", "Ann", &format!("dna:text={long}")]);
    ada.content(long.clone());
    let short = ada.done(&["datum"]);
    let full = ada.done(&["datum", "--no-truncate"]);
    let head = |out: &str| out.lines().next().unwrap().to_owned();
    assert_eq!(head(&full), head(&short), "R1049: {full}");
    assert!(
        !short.contains(&long) && full.matches(long.trim()).count() == 2,
        "R1049: {full}"
    );
    assert!(!full.contains("names:") && !full.contains("recording"), "R1049: {full}");
}

/// R1046, R1056, R1057: what one fact connects is told, also an end that has not come, and at another moment its scope.
#[test]
fn one_fact_tells_its_end_its_scope_and_what_stands_to_it() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let story = ada.add(&["Mist"]);
    let capture = json!({ "by": ada.me, "datums": [
        { "key": "end", "content": "2999-01-01" },
        { "key": "fact", "content": "a lease", "connects": { "subject": ann, "field": "dna:text", "ends_at": "#end" } },
        { "key": "told", "content": "a fear", "connects": { "subject": ann, "field": "dna:text", "claimed_in": story } },
    ]});
    let made = ada.json(&["request", &captured(&capture.to_string())]);
    let (lease, fear) = (text(&made["keys"]["fact"]), text(&made["keys"]["told"]));
    let out = shown(&ada, &[&lease]);
    assert_eq!(out["connects"][0]["role"], "ends_at", "R1046: {out}");
    assert_eq!(out["connects"][0]["links_to"], made["keys"]["end"], "R1046: {out}");
    let then = shown(&ada, &[&fear, "--recorded-by", made["point"].as_str().unwrap()]);
    assert_eq!(then["scope"], *story, "R1057: {then}");
    assert_eq!(then["became"], Value::Null, "R1047: {then}");
    let beside = json!({ "by": ada.me, "datums": [
        { "content": "a car", "connects": { "subject": ann, "field": "dna:text", "added_beside": lease } },
    ]});
    let beside = text(&ada.json(&["request", &captured(&beside.to_string())])["ids"][0]);
    let out = shown(&ada, &[&lease]);
    assert_eq!(out["connected_by"][0]["datum"], *beside, "R1056: {out}");
}

/// R1049: JSON gives a hundred, and `--limit all` gives all.
#[test]
fn json_gives_a_hundred_of_the_newest() {
    let ada = Ada::new();
    let many: Vec<_> = (0..120).map(|at| json!({ "content": format!("note {at}") })).collect();
    let capture = json!({ "by": ada.me, "datums": many });
    ada.done(&["request", &captured(&capture.to_string())]);
    let json = ada.json(&["datum"]);
    assert_eq!(json["datums"].as_array().unwrap().len(), 100, "R1049");
    assert_eq!(json["more"], true, "R1049");
    let told = ada.run(&["datum", "--limit", "all"]);
    // With the person who is there.
    assert!(
        told.out.starts_with("datums[12") && !told.out.contains("more: true"),
        "R581: {}",
        told.out
    );
    let all = ada.json(&["datum", "--limit", "all"]);
    assert!(
        all["datums"].as_array().unwrap().len() > 120 && all["more"] == false,
        "R581"
    );
    ada.follow_all(&told);
}

/// R1046, R1057: what became of one of those that were merged is not what became of the other, and a fact of two
/// stories is told in the one that is asked about.
#[test]
fn what_became_is_told_of_the_datum_and_the_scope_that_were_named() {
    let ada = Ada::new();
    let [one, two] = [
        ada.add(&["Ann", "--alias", "ann"]),
        ada.add(&["Annie", "--alias", "annie"]),
    ];
    let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": two, "of": one } }] });
    ada.done(&["request", &captured(&merge.to_string())]);
    let removal = json!({ "by": ada.me, "datums": [{ "connects": { "removes": two } }] });
    ada.done(&["request", &captured(&removal.to_string())]);
    assert_eq!(shown(&ada, &[&one])["became"], Value::Null, "R1046");
    assert_eq!(shown(&ada, &[&two])["became"], "removed", "R1046");
    let [mist, dawn] = [ada.add(&["Mist"]), ada.add(&["Dawn"])];
    let fact = json!({ "by": ada.me, "datums": [
        { "content": "a fear", "connects": { "subject": one, "field": "dna:text", "claimed_in": [mist, dawn] } },
    ]});
    let fact = text(&ada.json(&["request", &captured(&fact.to_string())])["ids"][0]);
    for (scope, told) in [(None, &mist), (Some(&mist), &mist), (Some(&dawn), &dawn)] {
        let options: Vec<&str> = scope.into_iter().flat_map(|scope| ["--scope", scope]).collect();
        let datum = shown(&ada, &[&[fact.as_str()], &options[..]].concat());
        assert_eq!(datum["scope"], **told, "R1057: {datum}");
        assert_eq!(datum["became"], Value::Null, "R1057: {datum}");
        let row = ada.json(&[&["fact", "show", &fact], &options[..]].concat());
        assert_eq!(row["facts"][0]["scope"], **told, "R1057: {row}");
    }
}

/// R1046, R1047: a note that was followed says so for good, in its own scope, and a line that names one hides no other.
#[test]
fn a_note_that_was_followed_twice_still_says_so() {
    let ada = Ada::new();
    let story = ada.add(&["Mist"]);
    let ann = ada.add(&["Ann"]);
    for scope in [None, Some(&story)] {
        let note = |says: &str, follows: Option<&str>| {
            let mut connects = json!({ "because": ann });
            if let Some(follows) = follows {
                connects["follows"] = follows.into();
            }
            if let Some(scope) = scope {
                connects["claimed_in"] = scope.as_str().into();
            }
            let capture = json!({ "by": ada.me, "datums": [{ "content": says, "connects": connects }] });
            text(&ada.json(&["request", &captured(&capture.to_string())])["ids"][0])
        };
        let first = note("one", None);
        let second = note("two", Some(&first));
        let third = note("three", Some(&second));
        for (id, into) in [(&first, &second), (&second, &third)] {
            let out = shown(&ada, &[id]);
            assert_eq!(out["became"], "changed", "R1046: {out}");
            assert!(out["into"].as_array().unwrap().contains(&json!(into)), "R1046: {out}");
        }
        let removal =
            json!({ "by": ada.me, "datums": [{ "connects": { "removes": third, "starts_at": "#recording" } }] });
        ada.done(&["request", &captured(&removal.to_string())]);
        assert_eq!(shown(&ada, &[&second])["became"], "changed", "R1046");
        assert_eq!(shown(&ada, &[&third])["became"], "removed", "R1046");
        assert_eq!(
            shown(&ada, &[&third, "--at", "2020-01-01"])["became"],
            Value::Null,
            "R1047"
        );
    }
    let both = json!({ "by": ada.me, "datums": [
        { "key": "start", "content": "2020-01-01" },
        { "key": "fact", "content": "friends", "connects": { "subject": [ann, story], "field": "dna:text", "starts_at": "#start" } },
    ]});
    let both = text(&ada.json(&["request", &captured(&both.to_string())])["keys"]["fact"]);
    for options in [&[][..], &["--at", "2021-01-01"]] {
        let out = shown(&ada, &[&[both.as_str()], options].concat());
        assert_eq!(out["about"], *ann, "R1046: {out}");
        assert_eq!(
            out["connects"],
            json!([{ "role": "subject", "links_to": story }]),
            "R1046: {out}"
        );
        assert_eq!(out["since"], "2020-01-01", "R1047: {out}");
    }
}

/// R1057: the offer asks about the same moment, and with the same options.
#[test]
fn the_offer_of_a_scope_asks_the_same_question() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let story = ada.add(&["Mist"]);
    let fact = json!({ "by": ada.me, "datums": [
        { "key": "start", "content": "2020-01-01" },
        { "key": "end", "content": "2022-01-01" },
        { "key": "fact", "content": "a captain", "connects": {
            "subject": ann, "field": "dna:text", "claimed_in": story, "starts_at": "#start", "ends_at": "#end" } },
    ]});
    let made = ada.json(&["request", &captured(&fact.to_string())]);
    for command in ["datum", "fact"] {
        let told = ada.run(&[command, "show", &ann, "--at", "2021-01-01"]);
        assert!(told.out.contains("also_holds_in[1]"), "R1057: {}", told.out);
        let there = told.help().into_iter().find(|one| one.contains("--scope")).unwrap();
        assert!(ada.follow(&there).out.contains("a captain"), "R1057: {there}");
    }
    let now = json!({ "by": ada.me, "datums": [
        { "content": "a pilot", "connects": { "subject": ann, "field": "dna:name", "claimed_in": story } },
    ]});
    ada.done(&["request", &captured(&now.to_string())]);
    let told = ada.run(&["datum", "show", &ann, "--history"]);
    let there = told.help().into_iter().find(|one| one.contains("--scope")).unwrap();
    assert!(there.contains("--history"), "R1057: {there}");
    // The scope has a line, so the table does not say it again.
    let shown = shown(&ada, &[made["keys"]["fact"].as_str().unwrap()]);
    let roles: Vec<&Value> = shown["connects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| &row["role"])
        .collect();
    assert!(
        !roles.contains(&&json!("claimed_in")) && shown["scope"] == *story,
        "R1046: {shown}"
    );
}

/// R1039, R1046: two people can merge one thing into two that nobody merged, and each of the three leads to one row.
#[test]
fn a_thing_that_was_merged_into_two_others_is_listed_once() {
    let ada = Ada::new();
    let [ann, annie, anna] = ["Ann", "Annie", "Anna"].map(|name| ada.add(&[name]));
    for into in [&annie, &anna] {
        let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": ann, "of": into } }] });
        ada.done(&["request", &captured(&merge.to_string())]);
    }
    let listed = ada.json(&["datum"]);
    let listed: Vec<&Value> = listed["datums"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["id"])
        .collect();
    let of_the_three = [&ann, &annie, &anna].map(|one| listed.contains(&&json!(one)));
    assert_eq!(of_the_three, [false, true, false], "R1039");
    assert_eq!(
        shown(&ada, &[&anna])["merged_from"].as_array().unwrap().len(),
        2,
        "R1046"
    );
}

/// R1046: what replaced a kept answer is one too, also when it does not say what it was made from.
#[test]
fn a_new_wording_of_a_kept_answer_is_told_as_one() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let kept = json!({ "by": ada.me, "datums": [{ "content": "Ann is well", "connects": { "derived_from": ann } }] });
    let kept = text(&ada.json(&["request", &captured(&kept.to_string())])["ids"][0]);
    let new = json!({ "by": ada.me, "datums": [{ "content": "Ann is fine", "connects": { "replaces": kept } }] });
    let new = text(&ada.json(&["request", &captured(&new.to_string())])["ids"][0]);
    assert_eq!(ada.json(&["datum", "show", &new])["state"], "fresh", "R1081");
    ada.done(&["fact", "add", "Ann", "mood=low"]);
    let told = ada.run(&["datum", "show", &new]);
    assert!(
        told.out.contains("\nstale: \"Ann: mood was nothing, now low\"\n"),
        "R1081: {}",
        told.out
    );
    ada.follow_all(&told);
}

/// R1057: a fact of no scope is not gone because a scope was named.
#[test]
fn a_fact_of_no_scope_is_told_as_it_is_there() {
    let ada = Ada::new();
    let story = ada.add(&["Mist"]);
    let ann = ada.add(&["Ann", "job=nurse"]);
    let fact = text(&shown(&ada, &[&ann, "--scope", "none"])["facts"][1]["fact"]);
    let datum = shown(&ada, &[&fact, "--scope", &story]);
    assert_eq!(datum["became"], Value::Null, "R1057: {datum}");
    let row = ada.json(&["fact", "show", &fact, "--scope", &story]);
    assert_eq!(row["facts"][0]["became"], "holds", "R1057: {row}");
}

/// R1047, R1056: where more link to a datum than DNA looks at, it says so, also when few of those it looked at count.
#[test]
fn more_than_dna_looks_at_is_never_left_unsaid() {
    let ada = Ada::new();
    let doing = ada.add(&["Doing"]);
    // What links to it from something that is only in another view is not seen here.
    ada.place.run(&["view", "add", "other", "--by", "Ada"]).done();
    let other = ada.add(&["Zoe", "--view", "other"]);
    let link = |of: &str, many: usize| {
        let one = json!({ "connects": { "subject": of, "field": "dna:text", "value": doing } });
        let all = json!({ "by": ada.me, "view": "other", "datums": vec![one; many] });
        ada.done(&["request", &captured(&all.to_string())]);
    };
    // One argument of a command holds no more of them.
    for _ in 0..101 {
        link(&other, 1_000);
    }
    link(&ada.me, 40);
    let told = ada.done(&["datum", "show", &doing]);
    assert!(told.contains("linked_by_count: at least "), "R1047: {told}");
    assert!(told.contains("more: true"), "R1047: {told}");
    assert_eq!(table(&told, "linked_by").len(), 30, "R1047: {told}");
    let json = shown(&ada, &[&doing]);
    assert_eq!(json["linked_by_counted_all"], false, "R1047");
    assert_eq!(json["linked_by_count"], 40, "R1047");
    // Where none of those that it looked at is in the scope asked about, it does not say that there is none.
    let story = ada.add(&["Mist"]);
    let there = ada.done(&["datum", "show", "dna:text", "--scope", &story]);
    assert!(there.contains("connected_by_count: at least 0"), "R1047: {there}");
    assert!(
        there.contains("more: true") && !there.contains("connected_by["),
        "R1047: {there}"
    );
}

/// Captures more datums than one would type.
fn capture_all(ada: &Ada, datums: Vec<Value>) -> Vec<String> {
    let mut ids = vec![];
    for part in datums.chunks(400) {
        let told = ada.json(&[
            "request",
            &captured(&json!({ "by": ada.me, "datums": part }).to_string()),
        ]);
        ids.extend(told["ids"].as_array().unwrap().iter().map(text));
    }
    ids
}

#[test]
fn a_thing_with_very_many_facts_shows_the_first_and_counts_to_a_thousand() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let fields = (0..1100).map(|n| json!({ "content": format!("field {n}") }));
    let fields = capture_all(&ada, fields.collect());
    let fact = |field: &String| json!({ "content": "x", "connects": { "subject": ann, "field": field } });
    capture_all(&ada, fields[..500].iter().map(fact).collect());
    let some = ada.done(&["datum", "show", &ann]);
    // Its name is a fact too.
    assert!(
        some.contains("facts_count: 501") && some.contains("facts[30]{"),
        "R1047: {some}"
    );
    capture_all(&ada, fields[500..].iter().map(fact).collect());
    let many = ada.done(&["datum", "show", &ann]);
    assert!(many.contains("facts_count: at least 1000"), "R1047: {many}");
    assert!(
        many.contains("name: Ann") && many.contains("facts[30]{"),
        "R1047: {many}"
    );
    assert!(many.contains("--limit all"), "R1047: {many}");
    let full = ada.done(&["datum", "show", &ann, "--limit", "all"]);
    assert!(
        full.contains("facts[1101]{") && !full.contains("at least"),
        "R1047: {full}"
    );
    assert_eq!(ada.json(&["datum", "show", &ann])["facts_count"], 1101, "R1047");
    let shown = ada.done(&["fact", "show", &ann]);
    assert!(
        shown.starts_with("facts[30]{") && shown.contains("more: true"),
        "R1047: {shown}"
    );
}

#[test]
fn a_thing_that_very_many_were_merged_into_names_the_first_of_them() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann"]);
    let others = capture_all(&ada, (0..40).map(|n| json!({ "content": n })).collect());
    let merge = |one: &String| json!({ "connects": { "duplicate": one, "of": ann } });
    capture_all(&ada, others.iter().map(merge).collect());
    let shown = ada.done(&["datum", "show", &ann]);
    let line = shown.lines().find(|line| line.starts_with("merged_from: ")).unwrap();
    assert_eq!(line.matches(" / ").count(), 29, "R1047: {shown}");
    assert!(
        line.contains(&others[0]) && shown.contains("merged_from_count: 40"),
        "R1047: {shown}"
    );
    let full = ada.done(&["datum", "show", &ann, "--limit", "all"]);
    let line = full.lines().find(|line| line.starts_with("merged_from: ")).unwrap();
    assert_eq!(line.matches(" / ").count(), 39, "R1047: {full}");
    assert_eq!(
        ada.json(&["datum", "show", &ann])["merged_from"]
            .as_array()
            .unwrap()
            .len(),
        40,
        "R1047"
    );
    assert!(
        ada.done(&["datum", "show", &others[3]])
            .contains(&format!("merged_into: Ann ({ann})")),
        "R1046"
    );
}

/// ask#R1064: a name is no alias, also when a program connects the fact that gives it in the role `alias`. The value of a fact
/// is one, as the list of aliases has it, once it is connected as an alias of something.
#[test]
fn a_search_by_alias_finds_no_thing_by_its_name() {
    let ada = Ada::new();
    let datums = serde_json::json!([
        { "key": "it" },
        { "key": "name", "content": "Bert", "connects": { "subject": "#it", "field": "dna:name" } },
        { "connects": { "alias": "#name" } },
        { "key": "other" },
        { "key": "led", "content": "Carl", "connects": { "subject": "#other", "field": "dna:text" } },
        { "connects": { "alias": "#led", "of": "#it" } },
    ]);
    let capture = serde_json::json!({ "do": "capture", "view": "chat", "by": ada.me, "datums": datums });
    ada.done(&["request", &capture.to_string()]);
    let search = |alias: &str| {
        let facts = serde_json::json!([{ "field": "dna:alias", "content": alias }]);
        let asked = serde_json::json!({ "do": "search", "facts": facts, "asked": { "view": "chat" } });
        ada.json(&["request", &asked.to_string()])["answers"][0].clone()
    };
    let listed = ada.done(&["alias", "list"]);
    for (text, count) in [("Bert", 0), ("Carl", 1)] {
        assert_eq!(search(text)["count"], count, "R1064: {text}");
        assert_eq!(listed.contains(&format!("\n  {text},")), count == 1, "R1001: {listed}");
    }
}
