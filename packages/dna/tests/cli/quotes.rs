//! A text stays what it was recorded as, whoever uses it as an alias: `.agents/spec/store/ask` R1005, R1064, R1141.

use super::Place;
use serde_json::{json, Value};

const SENTENCE: &str = "make the debugger before the program";

/// Me said a sentence in the view `talk`. Homer is a person in the view `quotes`, where Sam records too.
struct World {
    place: Place,
    sentence: String,
    homer: String,
    sam: String,
}

fn id(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

impl World {
    fn new() -> World {
        let place = Place::new();
        place.json(&["view", "add", "talk", "--by", "Me"]);
        place.json(&["view", "add", "quotes", "--by", "Sam"]);
        let shown = place.json_in("talk", &["datum", "add", "Sam", "--by", "Me"]);
        let homer = place.json_in("quotes", &["datum", "add", "Homer", "--by", "Sam"]);
        let mut world = World {
            place,
            sentence: String::new(),
            homer: id(&homer["ids"][0]),
            sam: id(&shown["ids"][0]),
        };
        world.sentence = world.captured("Me", "talk", json!([{ "content": SENTENCE }]));
        world
    }

    /// The first datum of a capture.
    fn captured(&self, by: &str, view: &str, datums: Value) -> String {
        let by = self.place.json_in(view, &["datum", "show", by]);
        let request = json!({ "do": "capture", "by": by["datum"], "view": view, "datums": datums });
        id(&self.place.json(&["request", &request.to_string()])["ids"][0])
    }

    /// Sam makes the sentence an alias of Homer.
    fn quotes(&self, view: &str) -> String {
        let alias = json!([{ "connects": { "alias": self.sentence, "of": self.homer } }]);
        let request = json!({ "do": "capture", "by": self.sam, "view": view, "datums": alias });
        id(&self.place.json(&["request", &request.to_string()])["ids"][0])
    }

    /// What a search gives, by identity, with the aliases that fit.
    fn found(&self, words: &str, view: &str) -> Vec<(String, Value)> {
        let found = self.place.json_in(view, &["datum", "search", words]);
        let of = |one: &Value| (id(&one["id"]), one["fits"][0]["alias"].clone());
        found["answers"][0]["datums"]
            .as_array()
            .unwrap()
            .iter()
            .map(of)
            .collect()
    }

    fn things(&self, words: &str, view: &str) -> Vec<String> {
        self.found(words, view).into_iter().map(|(thing, _)| thing).collect()
    }

    /// Whether the list of the aliases of a view has this one of that datum.
    fn is_listed(&self, alias: &str, of: &str, view: &str) -> bool {
        let all = self.place.json_in(view, &["alias", "list"]);
        let all = all["aliases"].as_array().unwrap();
        all.iter().any(|one| one["alias"] == alias && one["datum"] == of)
    }
}

/// R1064: the alias of the sentence was given in another view.
#[test]
fn an_alias_is_found_in_each_view_that_lists_it() {
    let world = World::new();
    let given = [
        "alias",
        "add",
        &world.sentence,
        "homers-quote",
        "--by",
        &world.sam,
        "--view",
        "quotes",
    ];
    world.place.run(&given).done();
    for view in ["talk", "quotes"] {
        assert!(world.is_listed("homers-quote", &world.sentence, view), "{view}");
        assert_eq!(world.things("homers-quote", view), [&*world.sentence], "{view}");
    }
}

/// R1005: Sam says in the same view that Homer is called so.
#[test]
fn a_sentence_is_found_as_itself_beside_whom_it_is_an_alias_of() {
    let world = World::new();
    world.quotes("talk");
    let mut both = [world.homer.clone(), world.sentence.clone()];
    both.sort();
    let mut found = world.things("debugger", "talk");
    found.sort();
    assert_eq!(found, both);
    for (thing, alias) in world.found("debugger", "talk") {
        assert_eq!(!alias.is_null(), thing == world.homer, "R1066: {alias}");
    }
    assert!(world.is_listed(SENTENCE, &world.homer, "talk"));

    // R1141: what Sam removes takes nothing of Me along.
    let removed = ["datum", "remove", &world.homer, "--by", &world.sam, "--view", "talk"];
    world.place.run(&removed).done();
    assert_eq!(world.things("debugger", "talk"), [&*world.sentence], "R1141");
}

/// R1005: also after the alias was removed.
#[test]
fn a_sentence_is_found_as_itself_after_its_alias_is_gone() {
    let world = World::new();
    world.quotes("talk");
    let removed = ["alias", "remove", SENTENCE, "--by", &world.sam, "--view", "talk"];
    world.place.run(&removed).done();
    assert_eq!(world.things("debugger", "talk"), [&*world.sentence]);
    assert!(!world.is_listed(SENTENCE, &world.homer, "talk"));
}

/// R1005, R1064: Sam says so in another view.
#[test]
fn a_sentence_is_found_as_itself_when_another_view_makes_it_an_alias() {
    let world = World::new();
    world.quotes("quotes");
    assert_eq!(world.things("debugger", "talk"), [&*world.sentence]);
    assert!(world.is_listed(SENTENCE, &world.homer, "quotes"));
    let found = world.found("debugger", "quotes");
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].0 == world.homer && !found[0].1.is_null(), "{found:?}");
}

/// datums#R1076, ask#{R1066, R1390}: Sam said that Homer is called so, and nothing tells who recorded the sentence elsewhere.
#[test]
fn what_fitted_by_an_alias_names_who_connected_it() {
    let world = World::new();
    world.quotes("quotes");
    let found = world.place.json_in("quotes", &["datum", "search", "debugger"]);
    let fit = &found["answers"][0]["datums"][0]["fits"][0];
    assert_eq!(fit["alias_recording"]["by"], world.sam.as_str(), "{found}");
    assert_eq!(fit["only_as_alias"], true, "{found}");
    assert!(fit["recording"].is_null(), "{found}");
    assert!(!found.to_string().contains("\"Me\""), "{found}");
}

/// R1005: a text that was recorded together with its alias is a label, also once that is removed.
#[test]
fn the_text_of_an_alias_is_no_thing_after_the_alias_is_removed() {
    let world = World::new();
    let typed = |more: &[&str]| {
        let typed = [more, &["--by", &world.sam, "--view", "quotes"]].concat();
        world.place.run(&typed).done()
    };
    typed(&["alias", "add", &world.homer, "blind-poet"]);
    assert_eq!(world.things("poet", "quotes"), [&*world.homer]);
    typed(&["alias", "remove", "blind-poet"]);
    assert!(world.things("poet", "quotes").is_empty());
    assert!(
        !world.place.run_in("quotes", &["datum"]).done().contains("blind-poet"),
        "R1039"
    );
}

/// forget#R1160: an erasure of Homer takes the text of an alias that was recorded for it, and not the sentence of Me.
#[test]
fn an_erasure_leaves_a_sentence_that_somebody_recorded_for_itself() {
    let world = World::new();
    world.quotes("quotes");
    let sam = ["--by", &world.sam, "--view", "quotes"];
    let label = [&["alias", "add", &world.homer, "blind-poet"][..], &sam].concat();
    world.place.run(&label).done();
    let erased = [&["datum", "erase", &world.homer, "--yes"][..], &sam].concat();
    let told = world.place.run(&erased);
    assert!(told.out.contains(&world.sentence), "R432: {}", told.out);
    assert!(!told.out.contains("blind-poet"), "R1160: {}", told.out);
    assert_eq!(world.things("debugger", "talk"), [&*world.sentence], "R1160");
}

/// capture#R1342: what Bot said for itself is told as a thing, also when it was made an alias since.
#[test]
fn a_sentence_that_is_an_alias_is_told_among_what_goes_and_what_stays() {
    let world = World::new();
    let preview = |world: &World| {
        let typed = [
            "datum",
            "remove",
            "--recorded-by",
            "Me",
            "--view",
            "talk",
            "--by",
            &world.sam,
        ];
        world.place.run(&typed).out
    };
    assert!(preview(&world).contains(SENTENCE), "{}", preview(&world));
    world.quotes("quotes");
    // Sam names it, so it stays, and is told with why.
    let told = preview(&world);
    assert!(told.contains("stays") && told.contains(SENTENCE), "R1342: {told}");
}
