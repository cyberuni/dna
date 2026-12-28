//! The names of fields (store#K75, R1293): what a new one may be, and what is offered for one that may not.

use super::{captured, names::Ada, Place, Told};
use serde_json::{json, Value};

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
            assert!(is_other || fits(field), "R1031: {field:?} in {line}");
            assert_ne!(field, "dna:type", "R1281: {line}");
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
            &["fact change m1 status=done", "fact correct m1 status=done"],
        ),
        (
            &["fact", "edit", "m1", "due date", "friday"],
            &["fact add m1 due_date=friday"],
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
        ada.refused(&["do", &named(alias)], "not-a-name");
    }
    for alias in ["field:due_date", "FIELD:Other", "due date", "a field:b c", "fields:x y"] {
        ada.done(&["do", &named(alias)]);
    }
    // A text that the store holds already is looked at as well.
    let text = ada.content("field:a b");
    let of = ada.add(&["thing"]);
    let connects = json!({ "by": ada.me, "datums": [{ "connects": { "alias": text, "of": of } }] });
    ada.refused(&["do", &captured(&connects.to_string())], "not-a-name");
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
