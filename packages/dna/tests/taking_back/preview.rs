//! What is told before anything is taken back, and what the answers name (capture#R1342), asked as a program asks.

use crate::both::Both;
use serde_json::{json, Value};

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_else(|| panic!("{value}")).to_owned()
}

struct Mission {
    both: Both,
    main: String,
    ada: String,
    bot: String,
}

impl Mission {
    fn new() -> Mission {
        let (mut both, main, _, ada) = Both::two();
        let bot = Mission::captured(&mut both, &ada, json!([{ "content": "Bot" }])).remove(0);
        Mission { both, main, ada, bot }
    }

    fn captured(both: &mut Both, by: &str, datums: Value) -> Vec<String> {
        let told = both.ask(json!({ "do": "capture", "by": by, "view": "mission", "datums": datums }));
        told["ids"].as_array().unwrap().iter().map(text).collect()
    }

    fn by(&mut self, by: &str, datums: Value) -> Vec<String> {
        Mission::captured(&mut self.both, by, datums)
    }

    fn by_bot(&mut self, datums: Value) -> Vec<String> {
        let bot = self.bot.clone();
        self.by(&bot, datums)
    }

    fn by_ada(&mut self, datums: Value) -> Vec<String> {
        let ada = self.ada.clone();
        self.by(&ada, datums)
    }

    fn request(&self, only_tell: bool) -> Value {
        json!({ "do": "remove", "recorded_by": self.bot, "view": "mission", "by": self.ada, "only_tell": only_tell })
    }

    fn told(&mut self) -> Value {
        let before = self.both.last();
        let request = self.request(true);
        let told = self.both.ask(request);
        assert_eq!(self.both.last(), before, "R1342: nothing is recorded");
        told
    }

    fn done(&mut self) -> Value {
        let request = self.request(false);
        self.both.ask(request)
    }

    fn named(&mut self, name: &str) -> [String; 2] {
        named(name, |datums| self.by_bot(datums))
    }
}

fn named(name: &str, by: impl FnOnce(Value) -> Vec<String>) -> [String; 2] {
    let fact = json!({ "content": name, "connects": { "subject": "#x", "field": "dna:name" } });
    let made = by(json!([{ "key": "x" }, fact]));
    [made[0].clone(), made[1].clone()]
}

/// The example of datums#R1343.
#[test]
fn the_example_of_the_spec() {
    let mut m = Mission::new();
    let crew = text(&m.both.ask(json!({ "do": "new-view", "name": "crew", "by": m.ada }))["view"]);
    m.both.ask(
        json!({ "do": "capture", "by": m.ada, "view": "crew", "datums": [{ "content": "Kim" }, { "content": "Lee" }] }),
    );
    let main = m.main.clone();
    let mission = m.both.ask(json!({ "do": "view", "view": "mission" }))["view"].clone();
    m.both
        .ask(json!({ "do": "change-view", "view": main, "include": [mission], "by": m.ada }));
    let ada = m.ada.clone();
    let todo = named("todo", |datums| m.by(&ada, datums));
    let bread = m.by_ada(json!([{ "content": "Bread" }, { "content": "owner" }]));
    let later = m.named("later");
    let milk = m.named("Milk");
    let ben = m.named("Ben");
    let (eggs, more_eggs) = (m.named("Eggs"), m.named("Eggs"));
    let on_later = m
        .by_bot(json!([{ "connects": { "member": milk[0], "set": later[0] } }]))
        .remove(0);
    let edit = json!({ "do": "edit", "fact": todo[1], "content": "tasks", "by": m.bot, "view": "mission", "meaning": "happened" });
    let tasks = text(&m.both.ask(edit)["fact"]);
    let included = m
        .by_bot(json!([{ "connects": { "view": mission, "includes": crew } }]))
        .remove(0);
    m.by_ada(json!([{ "connects": { "member": bread[0], "set": later[0] } }]));
    m.by_ada(json!([{ "connects": { "subject": bread[0], "field": bread[1], "value": ben[0] } }]));
    m.by_ada(json!([{ "connects": { "duplicate": eggs[0], "of": more_eggs[0] } }]));
    m.by_ada(json!([{ "content": "a sum", "connects": { "subject": bread[0], "field": "dna:text", "derived_from": on_later } }]));

    let told = m.told();
    assert_eq!(
        told["counts"],
        json!({ "things": 1, "facts": 2, "places": 1, "others": 1 })
    );
    let goes = |datum: &str, what: &str, says: Value| json!({ "datum": datum, "what": what, "says": says });
    let name = format!("name of tasks ({}) is tasks", todo[0]);
    let expected = json!([
        goes(&included, "other", "crew is included in mission".into()),
        goes(&tasks, "fact", name.into()),
        goes(&on_later, "place", "Milk on later".into()),
        goes(&milk[0], "thing", Value::Null),
    ]);
    assert_eq!((&told["goes"], &told["goes_count"]), (&expected, &json!(4)));
    assert_eq!(told["also_gone_from"], json!([{ "view": m.main, "count": 1 }]));
    let inclusion = json!({
        "kind": "inclusion", "about": mission, "now": [{ "datum": crew }], "then": [], "things": 3, "things_counted_all": true,
    });
    let value = json!({
        "kind": "value", "about": todo[0], "field": "dna:name",
        "now": [{ "said_by": tasks, "content": "tasks" }], "then": [{ "said_by": todo[1], "content": "todo" }],
    });
    assert_eq!(told["changes"], json!([inclusion, value]));
    assert_eq!(told["left_in_doubt"], 1);
    let stay = |datum: &str, why: &str| json!({ "datum": datum, "by": m.ada, "why": why });
    let expected = json!([
        stay(&more_eggs[0], "Ada merged it"),
        stay(&eggs[0], "Ada merged it"),
        stay(&ben[0], "a fact by Ada links to it"),
        stay(&later[0], "Ada put something on it"),
    ]);
    assert_eq!((&told["stays"], &told["stays_count"]), (&expected, &json!(4)));
    let done = m.done();
    for part in ["counts", "goes", "stays", "goes_count", "stays_count", "more"] {
        assert_eq!(done[part], told[part], "what was told is what is done: {part}");
    }
    let undone = m
        .both
        .ask(json!({ "do": "remove", "datum": done["removal"], "by": m.ada, "view": "mission" }));
    assert_eq!(undone["brought_back_count"], 4, "R1132");
    let again = m.told();
    assert_eq!(again["changes"], told["changes"], "all is as before");
}

#[test]
fn each_kind_of_change_is_told() {
    let mut m = Mission::new();
    let made = m.by_ada(json!([
        { "content": "Bread" }, { "content": "Rye" }, { "content": "todo" }, { "content": "job" }, { "content": "a note" },
    ]));
    let [bread, rye, todo, job, note] = [0, 1, 2, 3, 4].map(|at| made[at].clone());
    let placed = m
        .by_ada(json!([{ "content": 1, "connects": { "member": bread, "set": todo } }]))
        .remove(0);
    let called = m
        .by_ada(json!([{ "key": "t", "content": "b" }, { "connects": { "alias": "#t", "of": bread } }]))
        .remove(1);
    m.by_bot(json!([{ "connects": { "removes": placed, "starts_at": "#recording" } }]));
    m.by_bot(json!([{ "connects": { "removes": called, "starts_at": "#recording" } }]));
    m.by_bot(json!([{ "connects": { "duplicate": rye, "of": bread } }]));
    m.by_bot(json!([{ "content": "another note", "connects": { "replaces": note } }]));
    m.by_bot(json!([{ "connects": { "removes": todo, "starts_at": "#recording" } }]));
    let mission = m.both.ask(json!({ "do": "view", "view": "mission" }))["view"].clone();
    m.by_bot(json!([{ "connects": { "view": mission, "reads": job, "by_rule": "dna:every" } }]));
    m.by_bot(json!([{ "connects": { "view": mission, "excludes": rye } }]));
    let told = m.told();
    let kinds: Vec<&str> = told["changes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        ["exclusion", "rule", "thing", "thing", "merge", "alias"],
        "R1342: {told:#}"
    );
    let change = |at: usize| told["changes"][at].clone();
    // Rye is one with Bread, so both were taken out by it.
    assert_eq!(
        (change(0)["now"][0]["datum"].clone(), change(0)["things"].clone()),
        (json!(bread), json!(2))
    );
    assert_eq!(
        (change(1)["now"].clone(), change(1)["then"].clone()),
        (json!([{ "text": "every" }]), json!([]))
    );
    assert_eq!(
        (change(2)["about"].clone(), change(2)["then"].clone()),
        (json!(todo), json!([{ "text": "there" }]))
    );
    assert_eq!(change(3)["about"], json!(note));
    assert_eq!(
        (change(4)["about"].clone(), change(4)["then"].clone()),
        (json!(bread), json!([]))
    );
    assert_eq!(change(5)["then"][0]["text"], "b");
    m.done();
    let on = m
        .both
        .ask(json!({ "do": "members", "set": todo, "asked": { "view": "mission" } }));
    assert!(on.to_string().contains(&format!("\"id\":\"{bread}\"")), "{on}");
}

#[test]
fn it_is_refused_when_it_cannot_be_understood() {
    let mut m = Mission::new();
    let (bot, ada) = (m.bot.clone(), m.ada.clone());
    for (request, cause) in [
        (
            json!({ "do": "remove", "by": ada, "view": "mission" }),
            "not-understood",
        ),
        (
            json!({ "do": "remove", "datum": bot, "recorded_by": bot, "by": ada, "view": "mission" }),
            "not-understood",
        ),
        (json!({ "do": "remove", "recorded_by": bot, "by": ada }), "no-view"),
        (
            json!({ "do": "remove", "recorded_by": bot, "view": "mission" }),
            "no-author",
        ),
        (
            json!({ "do": "remove", "recorded_by": "dna:name", "view": "mission", "by": ada }),
            "not-a-person",
        ),
        (
            json!({ "do": "remove", "recorded_by": "~/999", "view": "mission", "by": ada }),
            "not-held",
        ),
    ] {
        assert_eq!(m.both.refused(request.clone()), cause, "{request}");
    }
    let nothing = m.done();
    assert_eq!((&nothing["removal"], &nothing["goes_count"]), (&Value::Null, &json!(0)));
}

#[test]
fn an_answer_names_a_hundred_at_most_and_the_number_of_all() {
    let mut m = Mission::new();
    let things: Vec<Value> = (0..150).map(|at| json!({ "content": format!("thing {at}") })).collect();
    let made = m.by_bot(json!(things));
    let told = m.told();
    assert_eq!(
        (told["goes"].as_array().unwrap().len(), &told["goes_count"]),
        (100, &json!(150))
    );
    assert_eq!(told["goes"][0]["datum"], json!(made[149]), "R1342: those recorded last");
    let done = m.done();
    let removed = m.both.ask(json!({ "do": "removed", "asked": { "view": "mission" } }));
    let one = &removed["removals"][0];
    assert_eq!(
        (one["removes"].as_array().unwrap().len(), &one["removes_count"]),
        (100, &json!(150))
    );
    let undo = json!({ "do": "remove", "datum": done["removal"], "by": m.ada, "view": "mission" });
    let undone = m.both.ask(undo);
    assert_eq!(
        (
            undone["brought_back"].as_array().unwrap().len(),
            &undone["brought_back_count"]
        ),
        (100, &json!(150))
    );
    assert_eq!(undone["brought_back"][99], json!(made[149]));
    let again = m
        .both
        .ask(json!({ "do": "remove", "datum": undone["removal"], "by": m.ada, "view": "mission" }));
    assert_eq!(
        (
            again["taken_away"].as_array().unwrap().len(),
            &again["taken_away_count"]
        ),
        (100, &json!(150))
    );
}
