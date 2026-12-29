//! The names of fields (store#K75, R1293): what a new one may be, and what is offered for one that may not.

use super::{captured, names::Ada, Place, Told, DNA};
use serde_json::{json, Value};
use std::{path::Path, process::Command};

fn fits(name: &str) -> bool {
    name.starts_with(|one: char| one.is_ascii_alphabetic())
        && name
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || matches!(one, '_' | '-'))
}

/// The words of an offered command, as a shell reads them.
fn words_of(line: &str) -> Vec<String> {
    let (mut words, mut word, mut quoted, mut begun) = (vec![], String::new(), false, false);
    for one in line.chars() {
        match one {
            '\'' => (quoted, begun) = (!quoted, true),
            ' ' if !quoted => {
                if begun {
                    words.push(std::mem::take(&mut word));
                }
                begun = false;
            }
            one => {
                word.push(one);
                begun = true;
            }
        }
    }
    words.extend(begun.then_some(word));
    words
}

/// The commands that an answer or a refusal offers, in either form.
fn offered(told: &Told) -> Vec<String> {
    let of_json = |text: &str| -> Vec<String> {
        let read: Value = serde_json::from_str(text).unwrap_or_default();
        let help = read["help"].as_array().cloned().unwrap_or_default();
        help.iter().filter_map(Value::as_str).map(Into::into).collect()
    };
    [told.help(), of_json(told.err.lines().last().unwrap_or_default())].concat()
}

/// Whether the store that an offer names has a field with this name, such as one from 0.1.0.
fn is_there(words: &[String], field: &str) -> bool {
    let option = |name: &str| {
        let at = words.iter().position(|word| word == name)?;
        words.get(at + 1)
    };
    let (Some(store), Some(view)) = (option("--store"), option("--view")) else {
        return false;
    };
    let mut command = Command::new(DNA);
    Place::set(&mut command, Path::new(store).parent().unwrap());
    command.args([
        "--store",
        store,
        "alias",
        "show",
        &format!("field:{field}"),
        "--view",
        view,
    ]);
    command.output().unwrap().status.success()
}

/// reach#R1031: no offered `fact add` or `datum add` names a field by a text that cannot be the name of a new one. Every
/// answer of these tests is looked at. Only a word of DNA, an identity, and a placeholder are no such names.
pub fn offers_only_names_that_fit(told: &Told) {
    for line in offered(told) {
        let words = words_of(&line);
        let Some(at) = words
            .windows(2)
            .position(|two| two[1] == "add" && ["fact", "datum"].contains(&two[0].as_str()))
        else {
            continue;
        };
        for word in words.iter().skip(at + 3).take_while(|word| !word.starts_with("--")) {
            let Some((field, _)) = word.split_once('=') else {
                continue;
            };
            let is_other = field.starts_with("dna:") || field == "<field>" || field.contains('/');
            assert!(
                is_other || fits(field) || is_there(&words, field),
                "R1031: {field:?} in {line}"
            );
            assert!(!["dna:type", "dna:by"].contains(&field), "R1281: {line}");
        }
    }
}

fn help_of(refused: &Value) -> Vec<String> {
    let help = refused["help"].as_array().cloned().unwrap_or_default();
    help.iter().map(|one| one.as_str().unwrap().to_owned()).collect()
}

/// The offered commands without what each of them has.
fn short(refused: &Value) -> Vec<String> {
    let help = help_of(refused).into_iter();
    help.map(|one| {
        let one = one.split_once(".dna ").unwrap().1;
        one.replace(" --by Ada", "").replace(" --view chat", "")
    })
    .collect()
}

/// R1031, store#R1293
#[test]
fn a_command_makes_no_field_whose_name_does_not_fit() {
    let ada = Ada::new();
    ada.add(&["m1"]);
    for (text, said) in [
        ("due date", "a space"),
        ("2nd", "does not begin with a letter"),
        ("_x", "does not begin with a letter"),
        ("github:state", "':'"),
        ("prio<", "'<'"),
        ("naïve", "'ï'"),
        ("field:x", "':'"),
    ] {
        let pair = format!("{text}=friday");
        for typed in [
            &["fact", "add", "m1", &pair][..],
            &["fact", "change", "m1", &pair],
            &["fact", "correct", "m1", &pair],
            &["datum", "add", "new", &pair],
        ] {
            let refused = ada.refused(typed, "not-a-name");
            let message = refused["message"].as_str().unwrap();
            assert!(message.contains(said) && message.contains(text), "R1031: {refused}");
            let offers = short(&refused);
            match text {
                "due date" if typed[0] == "datum" => assert_eq!(offers, ["datum add new due_date=friday"], "R1031"),
                "due date" => assert_eq!(offers, ["fact add m1 due_date=friday"], "R1031"),
                _ => assert!(offers.is_empty(), "R1031: {offers:?}"),
            }
        }
    }
    ada.refused(&["fact", "add", "m1", "dna:sort=x"], "not-a-name");
    // Spaces at the ends are left out, and a run of them is one `_`.
    let refused = ada.refused(&["fact", "add", "m1", " due   date = friday"], "not-a-name");
    assert_eq!(short(&refused), ["fact add m1 due_date=friday"], "R1031");
    ada.follow_all(&ada.run(&["fact", "add", "m1", "due date=friday"]));
    // Now that the field is there, the offer goes by what it holds.
    let refused = ada.refused(
        &["fact", "correct", "m1", "due date=monday", "a/b=1", "x=2"],
        "not-a-name",
    );
    assert_eq!(
        short(&refused),
        ["fact correct m1 due_date=monday", "fact add m1 x=2"],
        "R890, R1031"
    );
}

/// R1031: what is offered for words that are not understood has names that fit too.
#[test]
fn what_is_not_understood_is_offered_with_names_that_fit() {
    let ada = Ada::new();
    ada.add(&["m1", "status=open"]);
    for (typed, offers) in [
        (
            &["fact", "add", "m1", "x", "due date=friday"][..],
            &["fact add m1 x= due_date=friday"][..],
        ),
        (
            &["fact", "edit", "m1", "status", "done"],
            &[
                "fact change m1 status=done --format json",
                "fact correct m1 status=done --format json",
            ],
        ),
        (
            &["fact", "edit", "m1", "due date", "friday"],
            &["fact add m1 due_date=friday --format json"],
        ),
        (
            &["datum", "add", "--name", "n", "--connect", "made of=m1"],
            &["datum add n made_of=@m1"],
        ),
    ] {
        let told = ada.run(&[typed, &["--format", "json"]].concat());
        assert_eq!(told.status, 2, "{typed:?}: {}", told.err);
        let refused: Value = serde_json::from_str(told.err.lines().last().unwrap()).unwrap();
        let found = short(&refused);
        if typed.contains(&"x") {
            assert!(found[0].contains("due_date=friday"), "R1031: {found:?}");
        } else {
            assert_eq!(found, offers, "R890, R1031: {typed:?}");
        }
    }
}

/// store#R1293: a raw capture, and a request.
#[test]
fn a_raw_capture_gives_no_field_a_new_name_that_does_not_fit() {
    let ada = Ada::new();
    let named = |alias: &str| {
        captured(
            &json!({ "by": ada.me, "datums": [
                { "key": "it", "content": "x" }, { "key": "a", "content": alias },
                { "connects": { "alias": "#a", "of": "#it" } },
            ] })
            .to_string(),
        )
    };
    for alias in [
        "field:due date",
        "field:github:state",
        "field:dna:sort",
        "Field:9",
        "field:",
    ] {
        ada.refused(&["request", &named(alias)], "not-a-name");
    }
    for alias in ["field:due_date", "FIELD:Other", "due date", "a field:b c", "fields:x y"] {
        ada.done(&["request", &named(alias)]);
    }
    // A text that the store holds already is looked at as well.
    let text = ada.content("field:a b");
    let of = ada.add(&["thing"]);
    let connects = json!({ "by": ada.me, "datums": [{ "connects": { "alias": text, "of": of } }] });
    ada.refused(&["request", &captured(&connects.to_string())], "not-a-name");
}

/// R986
#[test]
fn an_alias_gives_a_field_only_a_name_that_fits() {
    let ada = Ada::new();
    ada.add(&["m1", "due=friday"]);
    ada.refused(&["alias", "add", "field:due", "field:due date"], "not-an-alias");
    ada.refused(&["alias", "add", "field:due", "FIELD:due date"], "not-an-alias");
    ada.refused(&["alias", "change", "field:due", "field:due date"], "not-an-alias");
    ada.refused(&["alias", "add", "m1", "field:whatever"], "not-an-alias");
    ada.refused(&["datum", "add", "n", "--alias", "field:ok"], "not-an-alias");
    ada.done(&["alias", "add", "field:due", "field:deadline"]);
    // Any other alias is free, and is one way to go on typing a space.
    ada.done(&["alias", "add", "field:due", "due date"]);
    ada.done(&["fact", "change", "m1", "due date=monday"]);
    assert_eq!(
        ada.json(&["fact", "show", "m1", "due"])["facts"][0]["value"],
        "monday",
        "R1011"
    );
}

/// store#R1293, reach#R1011: a name that 0.1.0 gave works as before, and can be given again.
#[test]
fn a_name_from_before_works_as_before() {
    let place = Place::new();
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/words-0.1.0.dna");
    std::fs::copy(fixture, place.store()).unwrap();
    let me = place.json(&["view", "list"])["views"][0]["includes"][0].clone();
    let me = me.as_str().unwrap();
    let run = |typed: &[&str]| place.run(&[typed, &["--view", "chat", "--by", me]].concat());
    let text = "recorded in view";
    run(&["fact", "add", "tom", "recorded in view=Paris"]).done();
    run(&["datum", "add", "New", "Recorded In View=Bonn"]).done();
    let alias = format!("field:{text}");
    let field = place.json(&["alias", "show", &alias, "--view", "chat"])["datum"].clone();
    let field = field.as_str().unwrap();
    run(&["alias", "change", &alias, "field:Recorded in View"]).done();
    run(&["alias", "remove", "field:Recorded in View"]).done();
    run(&["alias", "add", field, &alias]).done();
    let told = run(&["alias", "add", field, "field:recorded in views"]);
    assert_eq!(told.status, 1, "R1293: {}", told.out);
    // Another field never had that name.
    run(&["alias", "remove", &alias]).done();
    let told = run(&["alias", "add", "field:recorded in", &alias]);
    assert_eq!(told.status, 1, "R1293: {}", told.out);
}

/// `typed-0.1.0.dna` was written by the program of the release 0.1.0, for which `type` and `read to` were its own words.
/// Tom is a person, has read to Ben, and has a value in the fields `due date` and `prio<`. Ben is a dog.
struct Typed {
    place: Place,
    me: String,
}

impl Typed {
    fn new() -> Self {
        Self::of("typed-0.1.0.dna")
    }

    fn of(fixture: &str) -> Self {
        let place = Place::new();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture);
        std::fs::copy(fixture, place.store()).unwrap();
        let me = place.json(&["view", "list"])["views"][0]["includes"][0].clone();
        let me = me.as_str().unwrap().to_owned();
        Typed { place, me }
    }

    fn run(&self, typed: &[&str]) -> Told {
        self.place.run_in("chat", typed)
    }

    /// The offers of a command that is refused, or that is done.
    fn offers(&self, typed: &[&str], status: i32) -> (String, Vec<String>) {
        let told = self.run(typed);
        assert_eq!(told.status, status, "{typed:?}: {}{}", told.out, told.err);
        let offers = told.help().into_iter().map(|one| {
            let one = one.split_once(".dna ").unwrap().1.to_owned();
            one.replace(&format!(" --by {}", self.me), "")
                .replace(" --view chat", "")
        });
        (told.out.clone(), offers.collect())
    }

    fn by(&self, typed: &[&str], status: i32) -> (String, Vec<String>) {
        self.offers(&[typed, &["--by", &self.me]].concat(), status)
    }
}

/// store#R1294, reach#R1281
#[test]
fn nobody_records_a_new_fact_in_the_type_of_dna() {
    let ada = Ada::new();
    ada.add(&["m1", "--alias", "m1"]);
    let refused = ada.refused(&["fact", "add", "m1", "dna:type=person", "x=1"], "takes-no-fact");
    assert_eq!(short(&refused), ["fact add m1 type=person x=1"], "R1281, R890");
    let refused = ada.refused(&["fact", "change", "m1", "dna:type=person"], "takes-no-fact");
    assert_eq!(short(&refused), ["fact add m1 type=person"], "R1281, R890");
    let refused = ada.refused(&["datum", "add", "n", "dna:type=person"], "takes-no-fact");
    assert_eq!(short(&refused), ["datum add n type=person"], "R1281");
    // `type` is a field as any other, and nothing is said of the word.
    for typed in [
        &["fact", "add", "m1", "type=person"][..],
        &["fact", "change", "m1", "type=dog"],
        &["fact", "show", "m1", "type"],
        &["datum", "search", "type=none"],
    ] {
        let told = ada.run(typed);
        assert_eq!(told.status, 0, "{}", told.out);
        assert!(!told.out.contains("dna:type"), "R1281: {typed:?}: {}", told.out);
    }
    let refused = ada.refused(&["fact", "change", "m1", "dna:type=person"], "takes-no-fact");
    assert_eq!(short(&refused), ["fact change m1 type=person"], "R890");
    let raw = |connects: Value| {
        captured(&json!({ "by": ada.me, "datums": [{ "content": "x", "connects": connects }] }).to_string())
    };
    ada.refused(
        &["request", &raw(json!({ "subject": ada.me, "field": "dna:type" }))],
        "takes-no-fact",
    );
    // A typing is no fact.
    ada.done(&["request", &raw(json!({ "typed": ada.me, "type": ada.me }))]);
}

/// store#R1294, reach#R1281
#[test]
fn an_old_fact_in_the_type_of_dna_is_shown_and_removed_and_not_changed() {
    let old = Typed::new();
    let (shown, _) = old.offers(&["fact", "show", "tom", "dna:type"], 0);
    assert!(shown.contains("person"), "R1294: {shown}");
    let (found, _) = old.offers(&["datum", "search", "dna:type=person"], 0);
    assert!(found.contains("Tom"), "R1294: {found}");
    let (_, offers) = old.offers(&["datum", "search", "type=person"], 0);
    assert!(
        offers.contains(&"datum search dna:type=person".into()),
        "R1281: {offers:?}"
    );
    let (_, offers) = old.offers(&["datum", "search", "type=cat"], 0);
    assert!(!offers.concat().contains("dna:type"), "R1281: {offers:?}");
    let (_, offers) = old.offers(&["fact", "show", "tom", "type"], 1);
    assert_eq!(offers[0].split(' ').next_back(), Some("dna:type"), "R1281: {offers:?}");

    let facts = old.place.json_in("chat", &["fact", "show", "tom", "dna:type"]);
    let fact = facts["state"][0]["facts"][0]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{facts}"))
        .to_owned();
    let tom = old.place.json_in("chat", &["alias", "show", "tom"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let (_, offers) = old.by(&["fact", "correct", &fact, "pirate"], 1);
    assert_eq!(offers, [format!("fact add {tom} type=pirate")], "R1294, R1281");
    let edit =
        json!({ "do": "edit", "fact": fact, "content": "pirate", "meaning": "happened", "by": old.me, "view": "chat" });
    let told = old.run(&["request", &edit.to_string()]);
    assert!(
        told.status == 1 && told.out.contains("takes-no-fact"),
        "R1294: {}{}",
        told.out,
        told.err
    );

    let (said, offers) = old.by(&["fact", "add", "tom", "type=pilot"], 0);
    assert!(said.contains("from an older DNA"), "R1281: {said}");
    assert!(
        offers.contains(&format!("fact show {tom} dna:type")),
        "R1281: {offers:?}"
    );
    // With a value in both, the field of the person is the one that is meant.
    for (verb, more, status) in [("change", None, 0), ("change", Some("due=1"), 1)] {
        let typed: Vec<&str> = ["fact", verb, "tom", "type=pirate"].into_iter().chain(more).collect();
        let (said, offers) = old.by(&typed, status);
        assert!(!(said + &offers.concat()).contains("dna:type"), "R1281: {typed:?}");
    }
    old.by(&["fact", "remove", "tom", "dna:type"], 0);
    let (said, _) = old.by(&["fact", "change", "tom", "type=pirate"], 0);
    assert!(!said.contains("dna:type"), "R1281: {said}");
    // To erase what is there records no fact in it, so it is offered.
    for (who, status) in [("ben", 1), (&tom, 0)] {
        let (_, offers) = old.by(&["datum", "erase", who, "--field", "type"], status);
        let erase = format!("datum erase {who} --field dna:type");
        assert!(offers.contains(&erase), "R1281, datums#R1175: {offers:?}");
    }
    old.by(&["datum", "erase", "ben", "--field", "dna:type", "--yes"], 0);
}

/// reach#R1011, R1031, R1281: what 0.1.0 wrote is used as it was, and what 0.1.0 called a word is told by its name of
/// today.
#[test]
fn a_store_of_0_1_0_keeps_its_fields_and_tells_the_words_of_today() {
    let old = Typed::new();
    old.by(&["fact", "change", "tom", "due date=monday"], 0);
    old.by(&["datum", "add", "Task", "Due Date=friday"], 0);
    let (_, offers) = old.by(&["fact", "edit", "tom", "due date", "sunday"], 2);
    assert_eq!(offers[0], "fact change tom 'due date=sunday'", "R890");
    let (shown, _) = old.offers(&["fact", "show", "tom", "dna:read_to"], 0);
    assert!(shown.contains("ben"), "K74: {shown}");
    let tom = old.place.json_in("chat", &["alias", "show", "tom"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let (said, offers) = old.by(&["fact", "change", "tom", "read to=x", "due date=never"], 1);
    assert!(said.contains("dna:read_to"), "R1281: {said}");
    assert_eq!(
        offers,
        [format!("fact change {tom} dna:read_to=x 'due date=never'")],
        "R1281, R890"
    );
    let (said, offers) = old.offers(&["fact", "show", "tom", "read to"], 1);
    assert!(
        said.contains("dna:read_to") && offers[0].ends_with("dna:read_to"),
        "R1281: {said}"
    );
    let (said, offers) = old.by(&["fact", "remove", "tom", "read to"], 1);
    assert!(said.contains("dna:read_to"), "R1281: {said}");
    assert_eq!(offers, [format!("fact show {tom} dna:read_to")], "R1281");
    let (_, offers) = old.offers(&["datum", "search", "read to=ben"], 0);
    assert!(
        offers.contains(&"datum search dna:read_to=ben".into()),
        "R1281: {offers:?}"
    );
}

/// reach#R1281: each `field=value` by its own rule.
#[test]
fn a_value_for_a_word_of_dna_is_offered_by_what_that_field_holds() {
    let ada = Ada::new();
    ada.add(&["Ben"]);
    let m1 = ada.add(&["m1", "status=open"]);
    let refused = ada.refused(&["fact", "change", "m1", "mentions=@Ben", "status=done"], "no-fact");
    assert_eq!(
        short(&refused),
        [
            format!("fact add {m1} dna:mentions=@Ben"),
            "fact change m1 status=done".into()
        ],
        "R1281"
    );
    ada.follow_all(&ada.run(&["fact", "change", "m1", "mentions=@Ben", "status=done"]));
    let refused = ada.refused(&["fact", "correct", "m1", "name=M"], "no-fact");
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("this thing is called \"m1\""),
        "R1281: {refused}"
    );
    assert_eq!(short(&refused), [format!("fact correct {m1} dna:name=M")], "R1281");
    let refused = ada.refused(&["datum", "add", "m2", "name=Tom", "due date=friday"], "not-a-name");
    assert_eq!(
        short(&refused),
        ["datum add m2 dna:name=Tom due_date=friday"],
        "R1281, R1031"
    );
    // Also when something else was wrong with the command.
    let refused = ada.refused(&["fact", "add", "m1", "name=M", "with=@nobody"], "not-named");
    let last = short(&refused).pop().unwrap();
    assert_eq!(last, "fact add m1 with=@@nobody", "R1281, R1042: {refused}");
    assert!(
        short(&refused).contains(&format!("fact change {m1} dna:name=M")),
        "R1281: {refused}"
    );
}

/// reach#R1042: a name that only DNA may have is not offered to be added.
#[test]
fn a_link_to_a_name_of_dna_offers_no_new_datum() {
    let ada = Ada::new();
    ada.add(&["m1"]);
    let refused = ada.refused(&["fact", "add", "m1", "about=@dna:date"], "not-named");
    assert_eq!(short(&refused), ["fact add m1 about=@@dna:date"], "R1042");
    let refused = ada.refused(&["fact", "add", "m1", "about=@date"], "not-named");
    assert_eq!(short(&refused), ["datum add date", "fact add m1 about=@@date"], "R1042");
}

/// reach#R1075
#[test]
fn a_search_keeps_comparisons_and_ranges_for_later() {
    let ada = Ada::new();
    ada.add(&["m1", "due=..2026", "note=<todo>", "path=../src", "--alias", "a..b"]);
    let kept = |typed: &[&str], offers: &[&str]| {
        let all = [&["datum", "search"][..], typed].concat();
        ada.not_understood(&all);
        let told = ada.run(&all);
        let found: Vec<String> = told
            .help()
            .iter()
            .map(|one| one.split_once(".dna ").unwrap().1.replace(" --view chat", ""))
            .collect();
        assert_eq!(found, offers, "R1075: {typed:?}: {}", told.out);
        ada.follow_all(&told);
    };
    kept(&["1 < prio < 3"], &["datum search -- '1 < prio < 3'"]);
    kept(&["prio<=3"], &["datum search -- 'prio<=3'"]);
    kept(&["m1", "prio>3"], &["datum search m1 -- 'prio>3'"]);
    kept(
        &["due=..2026"],
        &["datum search -- due=..2026", "datum search 'due=\"..2026\"'"],
    );
    kept(
        &["due=2026..2027", "m1"],
        &[
            "datum search m1 -- due=2026..2027",
            "datum search 'due=\"2026..2027\"' m1",
        ],
    );
    kept(
        &["due=2026.."],
        &["datum search -- due=2026..", "datum search 'due=\"2026..\"'"],
    );
    kept(
        &["a<b", "path=../src"],
        &[
            "datum search -- 'a<b' path=../src",
            "datum search 'path=\"../src\"' -- 'a<b'",
        ],
    );
    for (typed, finds) in [
        (&["due=\"..2026\""][..], true),
        (&["path=\"../src\""], true),
        (&["note=<todo>"], true),
        (&["dna:alias=a..b"], true),
        (&["note=Wait..."], false),
        (&["--", "prio<=3"], false),
    ] {
        let told = ada.done(&[&["datum", "search"][..], typed].concat());
        assert_eq!(told.contains("m1"), finds, "R1075: {typed:?}: {told}");
    }
    // What names nothing is offered as words after `--`.
    let told = ada.run(&["datum", "show", "a < b"]);
    assert!(
        told.out.contains("datum search --view chat -- 'a < b'"),
        "R1075: {}",
        told.out
    );

    let old = Typed::new();
    let field = old.place.json_in("chat", &["alias", "show", "field:prio<"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let (_, offers) = old.offers(&["datum", "search", "prio<=3"], 2);
    assert_eq!(
        offers,
        [
            "datum search -- 'prio<=3'".to_owned(),
            format!("datum search {field}=3")
        ],
        "R1075"
    );
    let (found, _) = old.offers(&["datum", "search", &format!("{field}=3")], 0);
    assert!(found.contains("Tom"), "R1075: {found}");
}

/// reach#R1031, R890: a space beside the `=` does not hide a field that is there.
#[test]
fn a_space_around_a_field_that_is_there_offers_that_field() {
    let old = Typed::new();
    let field = old.place.json_in("chat", &["alias", "show", "field:due date"])["datum"].clone();
    let by_identity = format!("{} = x", field.as_str().unwrap());
    for (typed, offer) in [
        (
            &["fact", "change", "tom", "due date = monday"][..],
            "fact change tom 'due date=monday'".to_owned(),
        ),
        (
            &["fact", "correct", "tom", "Due Date =monday"],
            "fact correct tom 'Due Date=monday'".into(),
        ),
        (
            &["fact", "add", "tom", " due date=monday"],
            "fact add tom 'due date=monday'".into(),
        ),
        (
            &["datum", "add", "Task", "due date = monday"],
            "datum add Task 'due date=monday'".into(),
        ),
        (
            &["fact", "add", "tom", "dna:name = Bob"],
            "fact add tom dna:name=Bob".into(),
        ),
        (
            &["fact", "change", "tom", &by_identity],
            format!("fact change tom {}", by_identity.replace(' ', "")),
        ),
    ] {
        let (_, offers) = old.by(typed, 1);
        assert_eq!(offers, [offer], "R1031: {typed:?}");
    }
    old.by(&["fact", "change", "tom", "due date=monday"], 0);
}

/// reach#R1031, R1042: what is in no offer is said, and a link that is offered as a text.
#[test]
fn a_refusal_says_what_its_offers_leave_out() {
    let ada = Ada::new();
    ada.add(&["m1", "status=open", "due=1"]);
    ada.done(&["fact", "add", "m1", "status=late"]);
    let says = |typed: &[&str], cause: &str, offers: &[&str], said: &str| {
        let refused = ada.refused(typed, cause);
        assert_eq!(short(&refused), offers, "R1031: {typed:?}");
        let message = refused["message"].as_str().unwrap();
        assert!(message.ends_with(said), "R1031: {message}");
    };
    says(
        &["fact", "add", "m1", "é=-3", "dna:type=x"],
        "not-a-name",
        &["fact add m1 type=x"],
        ". \"é=-3\" is left out of what is offered",
    );
    let thing = ada.json(&["alias", "show", "m1"])["datum"].clone();
    says(
        &["fact", "correct", "m1", "status=5", "a/b=1", "due date=3"],
        "not-a-name",
        &[
            "fact add m1 due_date=3",
            &format!("fact show {} status", thing.as_str().unwrap()),
        ],
        ". \"a/b=1\" and \"status=5\" are left out of what is offered",
    );
    says(
        &["fact", "add", "m1", "a b=@nobody"],
        "not-a-name",
        &["fact add m1 a_b=@@nobody"],
        ". \"@nobody\" does not link, so it is offered as a text, \"@@nobody\"",
    );
    // Without an offer nothing is left out of one, and a link that is refused is told already.
    for (typed, cause) in [("é=3", "not-a-name"), ("with=@nobody", "not-named")] {
        let refused = ada.refused(&["fact", "add", "m1", typed], cause);
        let message = refused["message"].as_str().unwrap();
        assert!(!message.contains("offered"), "R1031: {message}");
    }
}

/// reach#R890, R1281: only `fact add` takes a cause, and one command changes a field once.
#[test]
fn an_offered_change_has_no_cause_and_changes_a_field_once() {
    let ada = Ada::new();
    let ben = ada.add(&["Ben"]);
    let m1 = ada.add(&["m1"]);
    let typed = ["fact", "add", "m1", "name=A", "Name=B", "due date=3", "--because", &ben];
    let refused = ada.refused(&typed, "not-a-name");
    assert_eq!(
        short(&refused),
        [
            format!("fact change {m1} dna:name=A"),
            format!("fact change {m1} dna:name=B"),
            format!("fact add m1 due_date=3 --because {ben}"),
        ],
        "R1281"
    );
    assert!(
        refused["message"].as_str().unwrap().contains("takes no `--because`"),
        "R1281: {refused}"
    );
    // Also after a command that was done.
    let told = ada.run(&["fact", "add", "m1", "name=X", "mentions=@Ben", "--because", &ben]);
    let changes: Vec<String> = told.help().into_iter().filter(|one| one.contains("dna:")).collect();
    assert_eq!(changes.len(), 2, "R1281: {}", told.out);
    assert!(
        changes
            .iter()
            .all(|one| one.contains(" fact add ") == one.contains("--because")),
        "R1281: {changes:?}"
    );
    ada.follow_all(&told);
}

/// store#R1293, reach#R1281: a refusal tells the rule once, and calls nothing a field that is none.
#[test]
fn a_refused_name_is_told_once_and_is_no_field() {
    let ada = Ada::new();
    ada.add(&["m1"]);
    let refused = ada.refused(&["fact", "add", "m1", "read to=ben", "a b=1", "name=M"], "not-a-name");
    let message = refused["message"].as_str().unwrap();
    assert_eq!(message.matches("A name has").count(), 1, "R1293: {message}");
    assert!(message.contains("\"a b\" cannot be"), "R1293: {message}");
    assert!(!message.contains("is a field of a person"), "R1281: {message}");
    assert!(
        message.contains("DNA has a word of its own for \"read to\", \"dna:read_to\""),
        "R1281: {message}"
    );
    let said = ada.done(&["fact", "add", "m1", "name=M"]);
    assert!(said.contains("is a field of a person"), "R1281: {said}");
}

/// reach#R1281: an older name of a word, such as `voice`, is told only where a fact is in the field of the word.
#[test]
fn an_older_name_of_a_word_is_told_only_where_a_fact_is_there() {
    let ada = Ada::new();
    ada.add(&["m1", "x=1"]);
    let words = [
        ("voice", "dna:includes"),
        ("Instance", "dna:view"),
        ("recorded in view", "dna:recorded_in"),
        ("type", "dna:type"),
    ];
    for (text, word) in words {
        let pair = format!("{text}=alto");
        for typed in [
            &["fact", "show", "m1", text][..],
            &["fact", "remove", "m1", text],
            &["fact", "change", "m1", &pair],
            &["datum", "search", &pair],
            &["datum", "erase", "m1", "--field", text],
            &["fact", "add", "m1", &pair],
            &["datum", "add", "new", &pair],
        ] {
            let told = ada.run(typed);
            let said = format!("{}{}", told.out, told.err);
            assert!(!said.contains(word), "R1281: {typed:?}: {said}");
        }
    }

    let m2 = ada.add(&["m2", "dna:includes=mezzo"]);
    let refused = ada.refused(&["fact", "change", "m2", "voice=bass"], "no-fact");
    assert_eq!(
        short(&refused),
        [format!("fact change {m2} dna:includes=bass")],
        "R1281"
    );
    assert!(
        refused["message"].as_str().unwrap().contains("dna:includes"),
        "R1281: {refused}"
    );
    let has = |typed: &[&str], offer: &str| {
        let told = ada.run(typed);
        let said = format!("{}{}", told.out, told.err);
        assert!(said.contains(offer), "R1281: {typed:?}: {said}");
    };
    has(&["fact", "show", "m2", "voice"], "fact show m2 dna:includes");
    has(
        &["fact", "remove", "m2", "Voice"],
        &format!("fact show {m2} dna:includes"),
    );
    has(&["datum", "search", "voice=mezzo"], "datum search dna:includes=mezzo");
    has(&["datum", "erase", "m2", "--field", "voice"], "Nothing was erased");
    has(&["fact", "add", "m2", "voice=low"], "DNA has a word of its own, ");
    let told = ada.run(&["datum", "search", "voice=tenor"]);
    assert!(!told.out.contains("dna:includes"), "R1281: {}", told.out);
}

/// reach#R983: in a request too, a name that a word had is refused with the name of today.
#[test]
fn a_request_with_an_older_name_is_told_the_name_of_today() {
    let ada = Ada::new();
    let m1 = ada.add(&["m1"]);
    for (connects, now) in [
        (json!({ "subject": m1, "field": "read to" }), "dna:read_to"),
        (json!({ "subject": m1, "field": "voice" }), "dna:includes"),
        (
            json!({ "subject": m1, "field": "dna:text", "starts at": m1 }),
            "starts_at",
        ),
    ] {
        let raw = json!({ "by": ada.me, "datums": [{ "content": "x", "connects": connects }] });
        let refused = ada.refused(&["request", &captured(&raw.to_string())], "not-an-identity");
        let message = refused["message"].as_str().unwrap();
        assert!(message.contains(&format!("the word is now {now:?}")), "R983: {message}");
    }
}

/// reach#R890: a fact that is about another thing too is not offered to be changed.
#[test]
fn a_fact_about_two_things_is_only_shown() {
    let ada = Ada::new();
    let m1 = ada.add(&["m1", "status=open"]);
    let m2 = ada.add(&["m2"]);
    let field = ada.json(&["alias", "show", "field:status"])["datum"].clone();
    ada.done(&["fact", "remove", "m1", "status"]);
    let raw = json!({ "by": ada.me, "datums": [
        { "content": "late", "connects": { "subject": [m1, m2], "field": field } },
    ] });
    ada.done(&["request", &captured(&raw.to_string())]);
    let refused = ada.refused(&["fact", "change", "m1", "status=done", "a b=1"], "not-a-name");
    assert_eq!(
        short(&refused),
        ["fact add m1 a_b=1".to_owned(), format!("fact show {m1} status")],
        "R890"
    );
}

/// reach#R1075: a link in a search stays a link where it is offered.
#[test]
fn a_search_with_dots_in_a_link_offers_the_link() {
    let ada = Ada::new();
    let ann = ada.add(&["Ann", "--alias", "a..b"]);
    ada.add(&["m1", "due=@a..b"]);
    let told = ada.run(&["datum", "search", "due=@a..b"]);
    assert_eq!(told.status, 2, "R1075: {}", told.out);
    let link = format!("datum search due=@{ann}");
    assert!(told.help().iter().any(|one| one.contains(&link)), "R1075: {}", told.out);
    assert!(ada.done(&["datum", "search", &format!("due=@{ann}")]).contains("m1"));
}

/// reach#R1281, R983, R1031: where no fact is in the field of the word, a command treats an older name as any other text.
#[test]
fn an_older_name_of_a_word_is_else_any_other_text() {
    let ada = Ada::new();
    ada.add(&["Tom"]);
    let told = |typed: &[&str], cause: &str, text: &str| {
        let refused = ada.refused(typed, cause).to_string();
        refused.replace(text, "TEXT").replace(&text.replace(' ', "_"), "TEXT")
    };
    for text in ["voice", "instance", "type"] {
        for verb in ["show", "remove"] {
            assert_eq!(
                told(&["fact", verb, "Tom", text], "not-named", text),
                told(&["fact", verb, "Tom", "colour"], "not-named", "colour"),
                "R1281, R983: {verb} {text}"
            );
        }
    }
    let text = "recorded in view";
    for verb in ["add", "change", "correct"] {
        let typed = ["fact", verb, "Tom", "recorded in view=x"];
        let refused = ada.refused(&typed, "not-a-name");
        assert_eq!(short(&refused), ["fact add Tom recorded_in_view=x"], "R1031");
        assert_eq!(
            told(&typed, "not-a-name", text),
            told(&["fact", verb, "Tom", "made of wood=x"], "not-a-name", "made of wood"),
            "R1281, R1031: {verb}"
        );
    }
}

/// reach#R1281: where the thing holds a value in the field of the person, nothing is said of the word of DNA.
#[test]
fn a_field_of_the_person_that_holds_a_value_is_one_like_any_other() {
    let ada = Ada::new();
    let m1 = ada.add(&["m1"]);
    let speaks = |typed: &[&str]| {
        let told = ada.run(typed);
        assert_eq!(told.status, 0, "{typed:?}: {}", told.out);
        told.out.contains("dna:name")
    };
    // Nothing is in the field yet.
    let told = ada.run(&["fact", "add", "m1", "name=own"]);
    assert!(told.done().contains(&format!("fact change {m1} dna:name=own")), "R1281");
    for typed in [
        &["fact", "change", "m1", "name=other"][..],
        &["fact", "correct", "m1", "name=own"],
        &["fact", "show", "m1", "name"],
        &["fact", "add", "m1", "name=two"],
        &["fact", "remove", "m1", "name=own"],
    ] {
        if typed[1] == "remove" {
            // It takes no value, and which of the two is meant is not told.
            let refused = ada.refused(&["fact", "remove", "m1", "name"], "several-facts");
            assert!(!refused.to_string().contains("dna:name"), "R1281: {refused}");
            continue;
        }
        assert!(!speaks(typed), "R1281: {typed:?}");
    }
    let m2 = ada.add(&["m2", "name=one"]);
    for (typed, cause, expected) in [
        (
            ["change", "m2", "name=new", "due=1"],
            "no-fact",
            ["fact change m2 name=new", "fact add m2 due=1"],
        ),
        (
            ["correct", "m2", "name=new", "a b=1"],
            "not-a-name",
            ["fact correct m2 name=new", "fact add m2 a_b=1"],
        ),
    ] {
        let refused = ada.refused(&[&["fact"], &typed[..]].concat(), cause);
        assert_eq!(short(&refused), expected, "R1281");
        assert!(!refused.to_string().contains("dna:name"), "R1281: {refused}");
    }
    ada.follow_all(&ada.run(&["fact", "change", "m2", "name=new", "due=1"]));
    assert!(!speaks(&["fact", "remove", "m2", "name"]), "R1281: it held one");
    // What was removed is no longer held, so it is as if the field were new.
    let told = ada.done(&["fact", "add", "m2", "name=again"]);
    assert!(
        told.contains(&format!("fact change {m2} dna:name=again")),
        "R1281: {told}"
    );
}

/// facts#R1031: `spaced-0.1.0.dna` is `typed-0.1.0.dna`, where 0.1.0 gave Tom also the fields `x `, `x`, and ` name`.
#[test]
fn a_field_with_a_space_at_its_end_is_told_from_the_one_without() {
    let old = Typed::of("spaced-0.1.0.dna");
    for (pair, offer) in [
        ("x =1", "fact change tom 'x =1'"),
        ("x=1", "fact change tom x=1"),
        ("  x =1", "fact change tom x=1"),
        // DNA has a word `dna:name`, and this field is there and holds a value.
        (" name=1", "fact change tom ' name=1'"),
    ] {
        let (_, offers) = old.by(&["fact", "change", "tom", pair, "a b=2"], 1);
        assert_eq!(offers, [offer, "fact add tom a_b=2"], "R1031: {pair:?}");
    }
}

/// facts#R1031: what is left out is told as it was typed, and why nothing is offered.
#[test]
fn what_is_left_out_is_told_as_it_was_typed() {
    let ada = Ada::new();
    ada.add(&["tom"]);
    let told = |typed: &[&str]| {
        let told = ada.run(&[typed, &["--by", "Ada"]].concat());
        assert_ne!(told.status, 0, "{typed:?}");
        told.out
    };
    let out = told(&["fact", "change", "tom", "x", "due date=2", "é=3"]);
    assert!(!out.contains("<field>=x"), "{out}");
    assert!(out.contains("\\\"x\\\" and \\\"é=3\\\" are left out"), "{out}");
    let out = told(&["datum", "add", "N", "é=@nobody", "a b=@who"]);
    assert!(out.contains("\\\"é=@nobody\\\" is left out"), "{out}");
    let out = told(&["fact", "add", "tom", "a b=@nobody", "note=write @@nobody"]);
    assert!(out.contains("\\\"@nobody\\\" does not link"), "{out}");
    let out = told(&["fact", "edit", "tom", "é", "3"]);
    assert!(
        out.contains("cannot be the name of a new field") && out.contains("begins with a letter"),
        "{out}"
    );
}

/// datums#R1075: the space before a value is no part of it.
#[test]
fn an_offered_search_for_a_text_with_two_dots_has_no_space_before_it() {
    let old = Typed::of("typed-0.1.0.dna");
    let (_, offers) = old.offers(&["datum", "search", "due date = a..b"], 2);
    assert!(
        offers.contains(&"datum search 'due date=\"a..b\"'".into()),
        "R1075: {offers:?}"
    );
}
