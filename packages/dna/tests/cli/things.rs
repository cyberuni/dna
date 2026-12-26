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
        "text=a longer text",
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
    assert!(facts[1].starts_with("text,a longer text,null,"), "R885: {out}");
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
    ada.done(&["view", "change", "chat", "--include", "Bo"]);
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    let trip = ada.add(&["Trip", "with=@ann"]);
    ada.done(&["fact", "add", &trip, "leader=@ann", "--by", "Bo"]);
    ada.done(&["set", "add", "Trip", "ann"]);
    let note = json!({ "by": ada.me, "datums": [{ "content": "Ann likes tea", "connects": { "subject": ann } }] });
    let note = text(&ada.json(&["do", &captured(&note.to_string())])["ids"][0]);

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
        set.out.contains("\nmembers: 1\n") && set.help()[0].contains("set show Trip"),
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
    let message = text(&ada.json(&["thread", "post", &thread, "Shall we?", "--awaits", "Ada"])["message"]);
    let told = ada.run(&["datum", "show", &message]);
    assert!(
        table(&told.out, "facts")[0].starts_with("text,Shall we?,"),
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
        .find(|row| row.starts_with("awaits,"))
        .unwrap();
    let wait = wait.rsplit(',').next().unwrap();
    ada.done(&["fact", "add", wait, "dealt with=true"]);
    assert!(ada.done(&["inbox"]).contains("0 messages"), "R1046");
    // A note that was replaced, and one that was withdrawn, say so.
    let newer = json!({ "by": ada.me, "datums": [{ "content": "Feed it daily", "connects": { "replaces": note } }] });
    let newer = text(&ada.json(&["do", &captured(&newer.to_string())])["ids"][0]);
    let told = ada.run(&["datum", "show", &note]);
    assert!(
        told.out.contains("became: corrected") && told.out.contains(&format!("into: {newer}")),
        "R1046: {}",
        told.out
    );
    ada.follow_all(&told);
    let gone = json!({ "by": ada.me, "datums": [{ "connects": { "withdraws": newer } }] });
    ada.done(&["do", &captured(&gone.to_string())]);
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
        ada.done(&["datum", "erase", &fact(3)]);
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
    // What is erased still links: an erasure takes the content, and a link is none. A plan does not hold yet.
    let now = linking("ben", &[]);
    assert!(
        now.contains(&"e".to_owned()) && !now.iter().any(|one| "abc".contains(one)),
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
        ["a", "b", "c", "d", "e"],
        "R1047"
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
    ada.done(&["do", &captured(&all.to_string())]);
    let told = ada.run(&["datum", "show", "ann"]);
    assert!(
        told.out.contains("linked_by[30]{") && told.out.contains("linked_by_count: 1101"),
        "R1047: {}",
        told.out
    );
    assert!(
        told.help().iter().any(|one| one.contains("--full")),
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
    let me = text(&place.json(&["view", "new", "chat", "--by", "Ada"])["by"]);
    let follow = |told: &Told| {
        for one in told.help() {
            assert_eq!(place.follow(&one, &me).status, 0, "R583: {one}");
        }
    };
    let told = place.run(&["datum", "add", "Ann", "age=30", "--by", "Ada"]);
    follow(&told);
    let ann = text(&place.json(&["datum", "show", "Ann"])["datum"]);
    place.run(&["view", "new", "other", "--by", &me]).done();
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
    place.run(&["datum", "erase", &ann, "--by", &me]).done();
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
        "text=two litres",
        "for=@Ada",
        "--alias",
        "milk",
    ]);
    let note = ada.content("a loose note");
    let told = ada.run(&["datum"]);
    let rows = table(&told.out, "datums");
    assert!(
        told.out.starts_with("datums[3]{datum,name,says,by,at}:"),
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
    let next = told.help().into_iter().find(|one| one.contains("--before")).unwrap();
    let rest = ada.follow(&next);
    assert_eq!(table(&rest.out, "datums").len(), 14, "R1049: {}", rest.out);
    ada.follow_all(&told);
    ada.follow_all(&rest);
}

/// R1050: each old form tells the new one, records nothing, and what it offers works.
#[test]
fn a_form_that_went_is_refused_with_the_one_of_today() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann", "--alias", "ann"]);
    let capture = json!({ "by": ada.me, "datums": [{ "content": "x" }] }).to_string();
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
        (&["datum", "capture", &capture], "do '{\"do\":\"capture\""),
        (&["datum", "add", "--name", "Bo"], "datum add Bo "),
        (
            &["datum", "add", "some text", "--name", "Bo"],
            "datum add Bo 'text=some text'",
        ),
        (
            &["datum", "add", "Bo", "--connect", "derived from=ann"],
            "datum add Bo 'derived from=@ann'",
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
            let next = ada.place.follow(&one, &ada.me);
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
        { "content": "best", "connects": { "subject": ann, "field": field, "value": ben, "added beside": field } },
        { "connects": { "subject": ann, "field": field, "value": [ben, cy], "added beside": field } },
    ]);
    ada.done(&["do", &captured(&json!({ "by": ada.me, "datums": datums }).to_string())]);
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
            "do",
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
    let kept = text(&ada.json(&["answer", "keep", "Ann is well", "--from", "Ann"])["ids"][0]);
    let told = ada.run(&["datum", "show", &kept]);
    assert!(
        told.help().iter().any(|one| one.contains("answer check")),
        "R1046: {}",
        told.out
    );
    ada.follow_all(&told);
    assert!(ada.done(&["datum"]).contains("Ann is well"), "R1039");
    ada.done(&["view", "new", "second", "--by", &ada.me]);
    let told = ada.place.run(&["datum", "add", "Ann", "--by", &ada.me]).done();
    assert!(told.contains("did not look for others"), "R1045: {told}");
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
    ada.done(&["set", "add", &set, &thing]);
    let out = ada.done(&["set", "show", &set, "--field", "with"]);
    assert!(out.contains(&format!("Ben ({ben})")), "R1044: {out}");
}
