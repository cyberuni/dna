//! `datum remove`, how it is brought back, and `datum erase` (reach#R1170 to R1176).

use super::{names::Ada, Place, Told};
use serde_json::{json, Value};
use std::fs;

pub fn text(value: &Value) -> String {
    value.as_str().unwrap_or_else(|| panic!("{value}")).to_owned()
}

/// Ann is called Ben's friend, both are in a list, and a note was derived from Ben.
struct World {
    ada: Ada,
    ben: String,
    ann: String,
    team: String,
    note: String,
}

impl World {
    fn new() -> Self {
        let ada = Ada::new();
        let ben = ada.add(&["Ben", "job=nurse", "city=Rome", "--alias", "ben", "--alias", "benny"]);
        let ann = ada.add(&["Ann", "friend=@ben", "--alias", "ann"]);
        let team = ada.add(&["Team", "--alias", "team"]);
        ada.done(&["set", "add", "team", "ben"]);
        ada.done(&["set", "add", "team", "ann"]);
        ada.done(&["fact", "change", "ben", "job=doctor"]);
        let note = ada.add(&["Summary", "text=heals people", "--derived-from", "ben"]);
        World {
            ada,
            ben,
            ann,
            team,
            note,
        }
    }

    /// What the commands answer about what holds.
    fn answers(&self) -> Vec<(String, Value)> {
        let typed: [&[&str]; 13] = [
            &["datum"],
            &["datum", "show", &self.ben],
            &["datum", "show", &self.ann],
            &["datum", "show", &self.team],
            &["datum", "search", "ben"],
            &["datum", "search", "doctor"],
            &["datum", "search", "friend=@ann"],
            &["datum", "search", "--stale"],
            &["datum", "search", "--history", "nurse"],
            &["alias", "list"],
            &["set", "show", "team"],
            &["fact", "show", &self.ben, "--history"],
            &["fact", "show", &self.ann],
        ];
        typed
            .iter()
            .map(|typed| (typed.join(" "), self.ada.json(typed)))
            .collect()
    }

    fn remove(&self, what: &str) -> (Told, String) {
        let told = self.ada.run(&["datum", "remove", what]);
        assert_eq!(told.status, 0, "R1170: {what}: {}{}", told.out, told.err);
        let removal = line(&told.out, "removal");
        (told, removal)
    }
}

/// What a line of the answer says.
pub fn line(out: &str, name: &str) -> String {
    let start = format!("{name}: ");
    let line = out.lines().find_map(|line| line.strip_prefix(&start));
    line.unwrap_or_else(|| panic!("no {name}: {out}"))
        .trim_matches('"')
        .to_owned()
}

/// R1170, R1171, R1172, R1173, ask#R1140 to R1149
#[test]
fn a_thing_is_taken_away_and_brought_back_as_it_was() {
    let world = World::new();
    let ada = &world.ada;
    let before = world.answers();
    let (told, removal) = world.remove("ben");
    assert_eq!(line(&told.out, "removed"), format!("Ben ({})", world.ben), "R1170");
    assert_eq!(line(&told.out, "linked_by_count"), "1", "R1170: {}", told.out);
    assert_eq!(told.help().len(), 2, "R1170: {}", told.out);
    assert!(
        told.help()[0].contains(&format!("datum remove {removal}")),
        "R1170: {}",
        told.out
    );

    for typed in [
        &["datum"][..],
        &["datum", "search", "doctor"],
        &["alias", "list"],
        &["set", "show", "team"],
    ] {
        let out = ada.done(typed);
        assert!(
            !out.contains("Ben") && !out.contains(&world.ben),
            "R1140: {typed:?}: {out}"
        );
    }
    let linked = format!("Ben (removed) ({})", world.ben);
    for typed in [&["datum", "show", "ann"][..], &["fact", "show", "ann", "friend"]] {
        let out = ada.done(typed);
        assert!(out.contains(&linked), "R1172: {typed:?}: {out}");
    }
    let whole = ada.json(&["datum", "show", "ann"]);
    assert_eq!(whole["names"][&world.ben], "Ben", "R1172: {whole}");
    assert_eq!(
        whole["removed"],
        json!({ &world.ben: [removal] }),
        "R1145, R1172: {whole}"
    );

    // Neither the name nor an alias leads to it, and the command that finds it is offered.
    for typed in ["ben", "Ben", "benny"] {
        let refused = ada.run(&["datum", "show", typed]);
        assert_eq!(refused.status, 1, "R1143: {}", refused.out);
        assert!(refused.help()[0].contains("--history"), "R1173: {}", refused.out);
        let found = ada.follow(&refused.help()[0]).done();
        assert!(
            found.contains(&world.ben) && found.contains("removed"),
            "R1151, R1173: {found}"
        );
        ada.follow_all(&refused);
    }
    // Its identity still does.
    let shown = ada.run(&["datum", "show", &world.ben]);
    let out = &shown.out;
    assert_eq!(line(out, "became"), "removed", "R1173");
    assert_eq!(line(out, "removed_by"), format!("Ada ({})", ada.me), "R1173");
    assert_eq!(line(out, "removal"), removal, "R1173");
    assert!(line(out, "removed_at").starts_with("20"), "R1173: {out}");
    for held in ["name,Ben", "doctor", "Rome", "aliases: ben, benny"] {
        assert!(out.contains(held), "R1142: {held}: {out}");
    }
    let whole = ada.json(&["datum", "show", &world.ben]);
    assert_eq!(whole["removal"], removal, "R1173: {whole}");
    // Asked about the time before, it is there.
    let then = ada.done(&["datum", "show", &world.ben, "--recorded-by", &world.note]);
    assert!(!then.contains("became"), "R1140: {then}");

    let back = ada.run(&["datum", "remove", &removal]);
    assert_eq!(line(&back.out, "brought_back"), format!("Ben ({})", world.ben), "R1171");
    for ((typed, was), (_, now)) in before.iter().zip(world.answers()) {
        assert_eq!(*was, now, "R1149: {typed}");
    }
    ada.follow_all(&back);
    // What the first answer offered was done, so it is refused now, and says what can be done.
    let again = ada.run(&["datum", "remove", &removal]);
    assert!(again.out.contains("already-removed"), "R1136: {}", again.out);
    assert_eq!(again.help().len(), 1, "R1136: {}", again.out);
    ada.follow_all(&again);
    assert_eq!(ada.json(&["datum", "show", &world.ben])["became"], "removed", "R1132");
}

/// R1171, ask#R1143
#[test]
fn an_alias_that_was_taken_meanwhile_leads_to_both_and_the_answer_says_so() {
    let world = World::new();
    let ada = &world.ada;
    let (_, removal) = world.remove("ben");
    let bert = ada.add(&["Bert", "--alias", "ben"]);
    assert_eq!(text(&ada.json(&["datum", "show", "ben"])["datum"]), bert, "R1143");
    let told = ada.run(&["datum", "remove", &removal]);
    assert!(
        told.out
            .contains(&format!("also_leads_to[1]{{alias,datum}}:\n  ben,Bert ({bert})")),
        "R1171: {}",
        told.out
    );
    ada.refused(&["datum", "show", "ben"], "several-named");
    assert!(
        told.help()[0].contains(&format!("alias remove ben --of {}", world.ben)),
        "R1171: {}",
        told.out
    );
    ada.follow_all(&told);
    assert_eq!(text(&ada.json(&["datum", "show", "ben"])["datum"]), bert, "R1171");
    let whole = ada.json(&["datum", "show", &world.ben]);
    assert_eq!(whole["aliases"], json!(["benny"]), "R1171: {whole}");
}

/// capture#R1131, R1132, R1171: of two that were merged, the erased one stays away, and nothing impossible is offered.
#[test]
fn what_was_erased_since_does_not_come_back_with_the_rest() {
    let ada = Ada::new();
    let bea = ada.add(&["Bea", "job=nurse"]);
    let beate = ada.add(&["Beate", "city=Rome"]);
    let merge = json!([{ "connects": { "duplicate": beate, "of": bea } }]);
    ada.done(&[
        "do",
        &json!({ "do": "capture", "by": ada.me, "datums": merge }).to_string(),
    ]);
    let removal = line(&ada.done(&["datum", "remove", &bea]), "removal");
    assert!(!ada.done(&["datum"]).contains("Bea"), "R1131");
    ada.done(&["datum", "erase", &beate, "--yes"]);
    let back = ada.run(&["datum", "remove", &removal]);
    assert_eq!(back.status, 0, "R1132: {}", back.out);
    assert!(
        back.out.contains("brought_back: ") && back.out.contains(&bea),
        "R1132: {}",
        back.out
    );
    ada.follow_all(&back);
    let out = ada.done(&["datum"]);
    assert!(out.contains(&bea) && !out.contains(&beate), "R1132: {out}");
    let told = ada.run(&["datum", "erase", &bea, &beate]);
    assert!(
        told.out.contains(&format!("already_erased[1]: {beate} (removed)")),
        "R1175: {}",
        told.out
    );
    ada.follow_all(&told);
}

/// R1170, ask#R1148
#[test]
fn a_list_a_view_a_note_and_a_fact_are_removed_too() {
    let world = World::new();
    let ada = &world.ada;
    let (_, list) = world.remove("team");
    let shown = ada.done(&["datum", "show", "ann"]);
    assert!(!shown.contains("member_of"), "R1148: {shown}");
    let members = ada.done(&["set", "show", &world.team]);
    assert!(
        members.contains("Ann") && members.contains("Ben"),
        "R1142, R1148: {members}"
    );
    ada.done(&["datum", "remove", &list]);
    assert!(ada.done(&["datum", "show", "ann"]).contains("Team"), "R1149");

    ada.done(&["view", "new", "side"]);
    let (told, view) = world.remove("side");
    ada.follow_all(&ada.run(&["view", "list"]));
    assert!(!ada.done(&["view", "list"]).contains("side"), "R1147");
    let refused = ada.run(&["--view", "side", "datum"]);
    assert!(
        refused.status != 0 || !refused.out.contains("Ben"),
        "R1147: {}",
        refused.out
    );
    let id = text(
        &ada.json(&["do", &json!({ "do": "get", "ids": [view] }).to_string()])["datums"][0]["connects"]["removes"][0],
    );
    let named = ada.run(&["datum", "--view", "side"]);
    assert!(
        named.status == 1 && named.out.contains("removed-view") && named.out.contains(&id),
        "R1147: {}",
        named.out
    );
    assert_eq!(ada.run(&["datum", "--view", &id]).status, 0, "R1147");
    ada.follow_all(&told);
    assert!(
        ada.done(&["view", "list"]).contains("side"),
        "R1147: it was brought back by what the answer offered"
    );
    ada.refused(&["datum", "remove", "chat"], "view-in-use");

    let (_, _) = world.remove("Summary");
    assert!(ada.done(&["datum", "search", "heals"]).contains("0 things"), "R1140");

    let fact = text(&ada.json(&["fact", "show", "ben", "city"])["facts"][0]["fact"]);
    let told = ada.run(&["datum", "remove", &fact]);
    assert!(told.out.contains(&format!("{fact},Rome")), "R1170: {}", told.out);
    assert!(!ada.done(&["datum", "show", "ben"]).contains("Rome"), "R1016, R1170");
    let removal = line(&told.out, "removal");
    let shown = ada.run(&["datum", "show", &fact]);
    assert_eq!(line(&shown.out, "removal"), removal, "R1173: {}", shown.out);
    ada.follow_all(&told);
    assert!(ada.done(&["datum", "show", "ben"]).contains("Rome"), "R1171");
}

/// capture#R1134 to R1137
#[test]
fn what_cannot_be_removed_is_refused_with_the_reason() {
    let world = World::new();
    let ada = &world.ada;
    let city = text(&ada.json(&["do", r#"{"do":"alias","alias":"field:city","asked":{"view":"chat"}}"#])["datums"][0]);
    for (typed, cause) in [
        ("name", "of-dna"),
        (city.as_str(), "field-in-use"),
        ("chat", "view-in-use"),
    ] {
        ada.refused(&["datum", "remove", typed], cause);
        let told = ada.run(&["datum", "remove", typed]);
        ada.follow_all(&told);
    }
    ada.refused(&["datum", "remove", "nobody"], "not-named");
    ada.not_understood(&["datum", "remove"]);
    // With no fact left in it, a field can go.
    ada.done(&["fact", "remove", "ben", "city"]);
    world.remove(&city);
}

/// capture#R1133
#[test]
fn a_removal_by_one_whom_the_view_does_not_include_changes_nothing_there() {
    let world = World::new();
    let ada = &world.ada;
    ada.done(&["view", "new", "wide", "--include", "Zed"]);
    let views = ada.json(&["view", "list"]);
    let wide = views["views"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == "wide");
    let zed = text(&wide.unwrap()["includes"][0]);
    let before = world.answers();
    let told = ada.run(&[
        "do",
        &json!({ "do": "remove", "datum": world.ben, "by": zed, "view": "chat" }).to_string(),
    ]);
    assert_eq!(told.status, 0, "R1133: {}{}", told.out, told.err);
    for ((typed, was), (_, now)) in before.iter().zip(world.answers()) {
        assert_eq!(*was, now, "R1133: {typed}");
    }
    let request = json!({ "do": "remove", "datum": world.ann, "by": zed, "view": "chat" });
    assert_eq!(ada.json(&["do", &request.to_string()])["counts_here"], false, "R1133");
}

/// derive#R1152
#[test]
fn what_was_derived_from_it_is_stale_and_says_why() {
    let world = World::new();
    let ada = &world.ada;
    assert!(
        ada.done(&["datum", "search", "--stale"]).contains("nothing is stale"),
        "R1152"
    );
    let (_, removal) = world.remove("ben");
    let told = ada.run(&["datum", "search", "--stale"]);
    assert!(told.out.contains("Ben was removed"), "R1152: {}", told.out);
    ada.follow_all(&told);
    // A note that nobody needs any more goes the same way.
    ada.done(&["datum", "remove", &removal]);
    assert!(
        ada.done(&["datum", "search", "--stale"]).contains("nothing is stale"),
        "R1152"
    );
    world.remove("ben");
    world.remove(&world.note);
    assert!(
        ada.done(&["datum", "search", "--stale"]).contains("nothing is stale"),
        "R1153"
    );
}

/// Whether a text is anywhere in the files of the store.
pub fn is_in_the_files(ada: &Ada, said: &str) -> bool {
    let folder = ada.place.store().parent().unwrap().to_owned();
    let files = fs::read_dir(folder)
        .unwrap()
        .flatten()
        .filter(|one| one.path().is_file());
    let said = said.as_bytes();
    files
        .filter_map(|one| fs::read(one.path()).ok())
        .any(|bytes| bytes.windows(said.len()).any(|part| part == said))
}

/// R1174, R1175, R1176, forget#R1161, R1162, R1164
#[test]
fn an_erasure_says_first_what_goes_and_then_leaves_only_the_identity() {
    let ada = Ada::new();
    let words = ["Xanthippe", "xan-alias", "locksmith-old", "pilot-new", "a secret note"];
    let typed = [
        "Xanthippe",
        "job=locksmith-old",
        "text=a secret note",
        "--alias",
        "xan-alias",
    ];
    let xan = ada.add(&typed);
    let ann = ada.add(&["Ann", "friend=@xan-alias", "--alias", "ann"]);
    ada.done(&["fact", "add", &xan, "likes=@ann"]);
    ada.done(&["fact", "change", &xan, "job=pilot-new"]);
    assert!(
        words.iter().all(|word| is_in_the_files(&ada, word)),
        "the bytes are looked at"
    );
    let before = ada.last();
    let told = ada.run(&["datum", "erase", "xan-alias"]);
    let out = &told.out;
    assert!(
        out.contains(&format!("would_erase[1]: Xanthippe ({xan})")),
        "R1174: {out}"
    );
    let parts = "parts[4]{what,count}:\n  names,1\n  aliases,1\n  current facts,3\n  old facts,1\n";
    assert!(out.contains(parts), "R1175: {out}");
    assert!(
        out.contains("left[1]{datum,what,field,by}:") && out.contains(",a fact that links to it,friend,Ada"),
        "R1175: {out}"
    );
    assert_eq!(ada.last(), before, "R1164: nothing changed");
    assert_eq!(text(&ada.json(&["datum", "show", "xan-alias"])["datum"]), xan, "R1164");
    assert_eq!(told.help().len(), 1, "R1174: {out}");

    let done = ada.follow(&told.help()[0]);
    assert!(
        done.out.contains(&format!("erased[1]: Xanthippe ({xan})")),
        "R1175: {}",
        done.out
    );
    assert!(done.out.contains(parts), "R1175: {}", done.out);
    ada.follow_all(&done);
    // The service still runs.
    for word in words {
        assert!(!is_in_the_files(&ada, word), "R400: {word}");
    }
    let shown = ada.json(&["datum", "show", &xan]);
    assert_eq!(
        (&shown["marks"], &shown["facts"], &shown["aliases"]),
        (&json!(["erased"]), &json!([]), &json!([])),
        "R1176"
    );
    let ann = ada.json(&["datum", "show", &ann]);
    assert_eq!(ann["linked_by_count"], 0, "R1160: the link went with the fact: {ann}");
    assert_eq!(ann["facts_count"], 2, "R1144, R404: {ann}");
    for typed in [
        &["datum"][..],
        &["datum", "search", "pilot"],
        &["datum", "search", "pilot", "--history"],
        &["alias", "list"],
    ] {
        assert!(!ada.done(typed).contains(&xan), "R1162: {typed:?}");
    }
    ada.refused(&["datum", "show", "xan-alias"], "not-named");
    let removal = text(
        &ada.json(&["do", &json!({ "do": "get", "ids": [xan], "view": "chat" }).to_string()])["datums"][0]
            ["removed_by"][0],
    );
    ada.refused(&["datum", "remove", &removal], "erased");
    let again = ada.run(&["datum", "erase", &xan, "--yes"]);
    assert!(again.out.contains("it is erased already"), "R413: {}", again.out);
    ada.follow_all(&again);
}

/// R1174, forget#R1160, R1163
#[test]
fn an_erasure_of_one_field_or_of_one_fact_takes_only_that() {
    let world = World::new();
    let ada = &world.ada;
    let told = ada.run(&["datum", "erase", "ben", "--field", "job"]);
    assert!(told.out.contains("would_erase[1]: job of Ben"), "R1174: {}", told.out);
    assert!(
        told.out.contains("current facts,1\n  old facts,1"),
        "R1175: {}",
        told.out
    );
    let done = ada.follow(&told.help()[0]);
    assert!(
        done.out.contains("erased[1]: job of Ben"),
        "R1174: {}{}",
        done.out,
        done.err
    );
    assert!(
        !is_in_the_files(ada, "nurse") && !is_in_the_files(ada, "doctor"),
        "R400"
    );
    let shown = ada.done(&["datum", "show", "ben"]);
    assert!(shown.contains("Rome") && !shown.contains("became"), "R1163: {shown}");

    let friend = text(&ada.json(&["fact", "show", "ann", "friend"])["facts"][0]["fact"]);
    let told = ada.run(&["datum", "erase", &friend]);
    ada.follow_all(&told);
    let (ben, ann) = (ada.json(&["datum", "show", "ben"]), ada.json(&["datum", "show", "ann"]));
    assert_eq!(ben["linked_by_count"], 0, "R1160: {ben}");
    let row = ann["facts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["fact"] == friend)
        .unwrap();
    assert!(row["links_to"].is_null(), "R1160: {ann}");
    assert_eq!(ada.got(&friend)["connects"].get("value"), None, "R1160");
}

/// F29: in a store that 0.1.0 wrote.
#[test]
fn a_store_of_0_1_0_is_changed_the_same_way() {
    let place = Place::new();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/by-0.1.0.dna");
    fs::copy(fixture, place.store()).unwrap();
    let run = |typed: &[&str]| {
        let told = place.run(&[typed, &["--view", "chat"]].concat());
        assert_eq!(told.status, 0, "{typed:?}: {}{}", told.out, told.err);
        told
    };
    let json = |typed: &[&str]| -> Value { place.json(&[typed, &["--view", "chat"]].concat()) };
    let views = place.json(&["view", "list"]);
    let me = text(
        &views["views"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["name"] == "chat")
            .unwrap()["includes"][0],
    );
    let things = json(&["datum"])["datums"].as_array().unwrap().clone();
    assert!(things.len() > 2, "{things:?}");
    for thing in things
        .iter()
        .map(|thing| text(&thing["id"]))
        .filter(|thing| *thing != me)
    {
        let before = (
            json(&["datum"]),
            json(&["datum", "show", &thing]),
            json(&["alias", "list"]),
        );
        let told = place.run(&["datum", "remove", &thing, "--by", &me, "--view", "chat"]);
        if told.out.contains("field-in-use") {
            continue;
        }
        assert_eq!(told.status, 0, "{}", told.out);
        assert!(!run(&["datum", "--full"]).out.contains(&thing), "R1140");
        run(&["datum", "remove", &line(&told.out, "removal"), "--by", &me]);
        let after = (
            json(&["datum"]),
            json(&["datum", "show", &thing]),
            json(&["alias", "list"]),
        );
        assert_eq!(before, after, "R1149");
    }
    for stale in json(&["datum", "search", "--stale"])["answers"][0]["datums"]
        .as_array()
        .into_iter()
        .flatten()
    {
        run(&["datum", "remove", &text(&stale["id"]), "--by", &me]);
    }
    assert!(
        run(&["datum", "search", "--stale"]).out.contains("nothing is stale"),
        "F29"
    );
    let last = text(&json(&["datum"])["datums"][0]["id"]);
    run(&["datum", "erase", &last, "--by", &me]);
}
