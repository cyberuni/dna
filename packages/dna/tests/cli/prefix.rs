//! The names of DNA begin with `dna:`, nobody else gives such a name, and who types one without its beginning is told
//! (store#R1279, R1280, R1281).

use super::names::Ada;
use serde_json::{json, Value};

/// The commands that an answer offers, without the store, the view and the author.
fn offered(ada: &Ada, typed: &[&str]) -> Vec<String> {
    let told = ada.run(typed);
    ada.follow_all(&told);
    let store = format!(" --store {}", ada.place.store().display());
    let help = told.help().into_iter().map(|one| one.replace(&store, ""));
    help.map(|one| {
        one.split(" --by ")
            .next()
            .unwrap_or_default()
            .replace(" --view chat", "")
    })
    .collect()
}

fn offers(ada: &Ada, typed: &[&str], expected: &str) {
    let all = offered(ada, typed);
    assert!(
        all.iter().any(|one| one == expected),
        "R1281 {typed:?}: {expected} in {all:?}"
    );
}

/// What a command says, done or refused, and whether it was done.
fn said(ada: &Ada, typed: &[&str]) -> (bool, String) {
    let told = ada.run(typed);
    (told.status == 0, told.out)
}

#[test]
fn a_name_in_the_form_of_a_name_of_dna_is_given_to_nothing() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom"]);
    let set = ada.add(&["List"]);
    for name in ["dna:colour", "DNA:Colour", "dna_x:y", "dna_log:more", "dna:name"] {
        ada.refused(&["datum", "add", name], "not-a-name");
        ada.refused(&["list", "add", name], "not-a-name");
        // `--add` reads a word of DNA as that word.
        if name != "dna:name" {
            ada.refused(&["list", "change", &set, "--add", name], "not-a-name");
        }
        ada.refused(&["view", "add", name], "not-a-name");
        ada.refused(&["alias", "add", &tom, name], "not-an-alias");
        ada.refused(&["datum", "add", "Kim", "--alias", name], "not-an-alias");
        ada.refused(&["fact", "change", &tom, &format!("dna:name={name}")], "not-a-name");
        ada.refused(&["fact", "add", &tom, &format!("dna:name={name}")], "not-a-name");
    }
    for name in ["dna:colour", "dna_x:y"] {
        ada.refused(&["fact", "add", &tom, &format!("{name}=red")], "not-a-name");
        ada.refused(&["view", "change", "chat", "--include", name], "not-a-name");
        ada.refused(&["view", "add", "other", "--by", name], "not-a-name");
    }
    // Every other text is free, and what a raw capture holds is not checked.
    for name in ["DNA: The Secret of Life", "dna_notes", "from", "Type", "name"] {
        let id = ada.add(&[name]);
        assert_eq!(ada.json(&["datum", "show", &id])["name"], name, "R1279");
    }
    let raw = ada.content("dna:colour");
    assert!(ada.done(&["datum", "show", &raw]).contains("dna:colour"), "R1279");
}

#[test]
fn who_adds_a_name_without_its_beginning_is_told_of_the_word() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom"]);
    let bo = ada.add(&["Bo"]);
    let out = ada.done(&["fact", "add", &tom, "name=Thomas"]);
    assert!(
        out.contains("dna:name") && out.contains("Tom") && out.contains("field of a person"),
        "R1281: {out}"
    );
    assert_eq!(ada.json(&["datum", "show", &tom])["name"], "Tom", "R1281");
    offers(
        &ada,
        &["fact", "add", &bo, "name=Bob"],
        &format!("dna fact change {bo} dna:name=Bob"),
    );
    // It is said each time, also when the word is no name, and then nothing is said of what the thing is called.
    let out = ada.done(&["fact", "add", &tom, "text=hello"]);
    assert!(out.contains("dna:text") && !out.contains("is called"), "R1281: {out}");
    offers(
        &ada,
        &["fact", "add", &bo, "text=bye"],
        &format!("dna fact add {bo} dna:text=bye"),
    );
    // A field that holds several is shown.
    let kim = ada.add(&["Kim"]);
    ada.done(&["fact", "add", &kim, "dna:name=Kimberly"]);
    offers(
        &ada,
        &["fact", "add", &kim, "name=K"],
        &format!("dna fact show {kim} dna:name"),
    );
    // One read as every value takes one more.
    offers(
        &ada,
        &["fact", "add", &kim, "awaits=Ada"],
        &format!("dna fact add {kim} dna:awaits=Ada"),
    );
}

#[test]
fn who_changes_or_removes_by_a_name_without_its_beginning_is_told_of_the_word() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom"]);
    for verb in ["change", "correct"] {
        let refused = ada.refused(&["fact", verb, &tom, "name=Thomas"], "no-fact");
        assert!(
            refused["message"].as_str().unwrap().contains("dna:name"),
            "R1281: {refused}"
        );
        // What is offered puts the value where it was meant, and nothing offers to add it to a field of the person.
        let typed = ["fact", verb, &tom, "name=Thomas"];
        let told = ada
            .place
            .run(&[&typed[..], &["--by", "Ada", "--view", "chat"]].concat())
            .help();
        assert_eq!(told.len(), 1, "R1281: {told:?}");
        assert!(
            told[0].contains(&format!("fact {verb} {tom} dna:name=Thomas")),
            "R1281: {told:?}"
        );
    }
    let refused = ada.refused(&["fact", "remove", &tom, "name"], "not-named");
    assert!(
        refused["message"].as_str().unwrap().contains("dna:name"),
        "R1281: {refused}"
    );
    let shows = format!("dna fact show {tom} dna:name");
    assert_eq!(
        offered(&ada, &["fact", "remove", &tom, "name"]),
        [shows.as_str()],
        "R1281"
    );

    ada.done(&["fact", "add", &tom, "name=Thomas"]);
    // The field of the person held a value, so it is one like any other.
    let out = ada.done(&["fact", "correct", &tom, "name=Tommy"]);
    assert!(!out.contains("dna:name"), "R1281: {out}");
    let told = ada.run(&["fact", "remove", &tom, "name"]);
    assert_eq!(told.status, 0, "{}", told.out);
    assert!(!told.out.contains("dna:name"), "R1281: {}", told.out);
    // With nothing left there, it is refused and still says it.
    ada.refused(&["fact", "remove", &tom, "name"], "no-fact");
    let all = offered(&ada, &["fact", "remove", &tom, "name"]);
    assert!(all.contains(&shows), "R1281: {all:?}");
    assert!(!all.iter().any(|one| one.contains("fact remove")), "R1281: {all:?}");
    assert_eq!(ada.json(&["datum", "show", &tom])["name"], "Tom", "R1281");
}

#[test]
fn who_adds_a_thing_as_name_equals_is_told_of_the_word() {
    let ada = Ada::new();
    let out = ada.done(&["datum", "add", "name=Tom"]);
    let id = out.lines().next().unwrap().strip_prefix("datum: ").unwrap().to_owned();
    assert!(
        out.contains(&format!("dna fact change {id} dna:name=Tom")) && out.contains("dna:name"),
        "R1281, R1045: {out}"
    );
    let out = ada.done(&["datum", "add", "Kim", "name=Kimberly"]);
    let id = out.lines().next().unwrap().strip_prefix("datum: ").unwrap().to_owned();
    assert!(
        out.contains(&format!("dna fact change {id} dna:name=Kimberly")),
        "R1281: {out}"
    );
}

#[test]
fn a_question_that_finds_nothing_offers_itself_with_the_word() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom"]);
    let set = ada.add(&["List"]);
    ada.done(&["list", "change", &set, "--add", &tom]);
    for is_there in [false, true] {
        if is_there {
            let kim = ada.add(&["Kim"]);
            ada.done(&["fact", "add", &kim, "name=Kimberly"]);
        }
        offers(&ada, &["datum", "search", "name=Tom"], "dna datum search dna:name=Tom");
        offers(
            &ada,
            &["fact", "show", &tom, "name"],
            &format!("dna fact show {tom} dna:name"),
        );
        for typed in [
            &["datum", "search", "name=Tom"][..],
            &["fact", "show", &tom, "name"],
            &["list", "show", &set, "--field", "name"],
        ] {
            let (_, out) = said(&ada, typed);
            assert!(out.contains("dna:name"), "R1281 {typed:?}: {out}");
        }
    }
    let other = Ada::new();
    let set = other.json(&["list", "add", "List"])["list"]
        .as_str()
        .unwrap()
        .to_owned();
    offers(
        &other,
        &["list", "show", &set, "--field", "name"],
        &format!("dna list show {set} --field dna:name"),
    );
    // Once the thing holds a value there, it is a field like any other.
    ada.done(&["fact", "add", &tom, "name=Thomas"]);
    let (_, out) = said(&ada, &["fact", "show", &tom, "name"]);
    assert!(out.contains("Thomas") && !out.contains("dna:name"), "R1281: {out}");
    let answer = ada.json(&["fact", "show", &tom, "name"]);
    assert!(answer["note"].is_null(), "R1281: {answer}");
}

/// A thing can have a field of a person and the word of DNA beside it, and neither contradicts the other (R1280).
#[test]
fn a_field_of_a_person_and_the_word_of_dna_are_two_fields() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom", "from=Oslo"]);
    let datums = json!([{ "content": "Ada", "connects": { "subject": tom, "field": "dna:from" } }]);
    let capture = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": datums });
    ada.json(&["request", &capture.to_string()]);
    let shown = ada.json(&["fact", "show", &tom]);
    let fields: Vec<&Value> = shown["facts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["value"])
        .collect();
    assert!(
        fields.contains(&&json!("Oslo")) && fields.contains(&&json!("Ada")),
        "R1280: {shown}"
    );
}

/// F18 of the review of the switch: a secret in `dna:text` is not told to be gone when a person typed `text`.
#[test]
fn an_erase_of_a_field_with_the_plain_name_of_a_word_never_says_that_the_word_is_gone() {
    let ada = Ada::new();
    let note = ada.add(&["Note", "dna:text=my secret is 1234"]);
    let other = ada.add(&["Other"]);
    let there = |ada: &Ada| ada.done(&["datum", "search", "secret"]).contains("Note");
    let expected = "dna datum erase Note --field dna:text";
    let refuses = |ada: &Ada, field: &str, more_offered: &[&str]| {
        for more in [&[][..], &["--yes"]] {
            let typed = [&["datum", "erase", "Note", "--field", field], more].concat();
            ada.refused(&typed, "no-fact");
            let (_, told) = said(ada, &typed);
            assert!(told.contains("Nothing was erased"), "R1281: {told}");
            assert!(told.contains("dna:text") && told.contains("stays"), "R1281: {told}");
            assert_eq!(offered(ada, &typed), [&[expected], more_offered].concat(), "R1281");
        }
        assert!(there(ada));
    };
    // There is no field `text` of a person yet, then one that only something else has.
    refuses(&ada, "text", &["dna fact show Note"]);
    ada.done(&["fact", "add", &other, "text=mine"]);
    refuses(&ada, "text", &[]);
    refuses(&ada, "Text", &[]);
    let two = ["datum", "erase", "Other", "Note", "--field", "text", "--yes"];
    ada.refused(&two, "no-fact");
    assert!(
        ada.done(&["fact", "show", "Other", "text"]).contains("mine"),
        "none of two is erased"
    );

    // What is in the field of the person goes, and the answer says what stays.
    ada.done(&["fact", "add", &note, "text=also mine"]);
    for more in [&[][..], &["--yes"]] {
        let typed = [&["datum", "erase", "Note", "--field", "text"], more].concat();
        let told = ada.run(&typed);
        assert_eq!(told.status, 0, "{}", told.out);
        assert!(
            told.out.contains("What is in \\\"dna:text\\\" stays"),
            "R1175: {}",
            told.out
        );
        let offer = told.help().into_iter().find(|one| one.contains("--field dna:text"));
        assert!(!offer.expect("R1175: it offers the word").contains("--yes"));
    }
    assert!(there(&ada));
    assert!(!ada
        .run(&["fact", "show", "Note", "text", "--history"])
        .out
        .contains("also mine"));
    // An old fact there still holds the secret. With both fields named, nothing stays.
    ada.done(&["fact", "remove", &note, "dna:text"]);
    ada.done(&["fact", "add", &note, "text=more"]);
    let told = ada.done(&["datum", "erase", "Note", "--field", "text"]);
    assert!(told.contains("What is in \\\"dna:text\\\" stays"), "R1175: {told}");
    let both = [
        "datum", "erase", "Note", "--field", "text", "--field", "dna:text", "--yes",
    ];
    let told = ada.done(&both);
    assert!(!told.contains("stays"), "R1175: {told}");
    assert!(!there(&ada));
    // Nothing is left there, so nothing is said of it.
    ada.done(&["fact", "add", &note, "text=last"]);
    let told = ada.done(&["datum", "erase", "Note", "--field", "text", "--yes"]);
    assert!(!told.contains("dna:text"), "R1175: {told}");
}

/// F30 of the review of the switch: a fact that is about something else too is in the field, stays, and is named.
#[test]
fn an_erase_of_a_field_names_the_fact_there_that_is_also_about_something_else() {
    let ada = Ada::new();
    let note = ada.add(&["Note"]);
    let other = ada.add(&["Other", "text=mine"]);
    let field = ada.json(&["fact", "show", &other, "text"])["facts"][0]["field"].clone();
    let datums = json!([{ "content": "shared", "connects": { "subject": [note, other], "field": field } }]);
    let capture = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": datums });
    let fact = ada.json(&["request", &capture.to_string()])["ids"][0].clone();
    for more in [&[][..], &["--yes"]] {
        let typed = [&["datum", "erase", "Note", "--field", "text"], more].concat();
        let answer = ada.json(&typed);
        let left = &answer["left"];
        assert_eq!(left.as_array().map(Vec::len), Some(1), "forget#R431: {answer}");
        assert_eq!(left[0]["datum"], fact, "forget#R432: {answer}");
        assert_eq!(left[0]["also_about"], json!([other]), "forget#R432: {answer}");
        let (_, told) = said(&ada, &typed);
        assert!(
            told.contains("nothing") && told.contains("Other"),
            "forget#R432: {told}"
        );
        assert!(!told.contains("has nothing in the field"), "forget#R431: {told}");
        assert!(!told.contains("dna:text"), "R1281: {told}");
    }
    assert!(ada.done(&["fact", "show", "Note", "text"]).contains("shared"));
}

/// F32 of the review of the switch: a program made the field, and gave it no alias.
#[test]
fn an_erase_of_a_field_that_has_no_alias_does_not_say_that_the_field_is_empty() {
    let ada = Ada::new();
    let note = ada.add(&["Note"]);
    let datums = json!([
        { "key": "text", "content": "text" },
        { "content": "a secret", "connects": { "subject": note, "field": "#text" } },
    ]);
    let capture = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": datums });
    let field = ada.json(&["request", &capture.to_string()])["keys"]["text"].clone();
    let field = field.as_str().unwrap();
    let typed = ["datum", "erase", "Note", "--field", "text", "--yes"];
    ada.refused(&typed, "no-fact");
    let (_, told) = said(&ada, &typed);
    assert!(!told.contains("has nothing in the field"), "R1281: {told}");
    assert!(told.contains("No field has the alias"), "R1281: {told}");
    let show = "dna fact show Note";
    assert_eq!(
        offered(&ada, &typed),
        ["dna datum erase Note --field dna:text", show],
        "R1281"
    );

    // What is offered names the field in a way that the command takes.
    assert!(ada.done(&["fact", "show", "Note"]).contains(field));
    ada.done(&["datum", "erase", "Note", "--field", field, "--yes"]);
    assert!(!ada.done(&["fact", "show", "Note", "--history"]).contains("a secret"));
}
