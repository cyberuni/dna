//! Which fields there are and what each is for (store#K85, ask#R1331 to R1333), and who recorded something, which is the
//! field `dna:by` (ask#R1330). A store in memory and one in a file say the same.

mod both;

use both::{Both, NOW};
use dna::{api, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};

/// A view `main`, a view `mission` in which nothing of `main` is, and Ada in both.
struct World {
    both: Both,
    main: String,
    mission: String,
    ada: String,
}

impl World {
    fn new() -> Self {
        let mut both = Both::new();
        let main = both.view("main", None);
        let ada = both.last()["by"].as_str().unwrap().to_owned();
        let made = both.ask(json!({ "do": "new-view", "name": "mission", "by": ada, "include": [ada] }));
        let mission = made["view"].as_str().unwrap().to_owned();
        World {
            both,
            main,
            mission,
            ada,
        }
    }

    fn put(&mut self, view: &str, datums: Value) -> Value {
        let made = self
            .both
            .ask(json!({ "do": "capture", "by": self.ada, "view": view, "datums": datums }));
        made["ids"].clone()
    }

    /// Makes a thing that is called so.
    fn thing(&mut self, view: &str, name: &str) -> Value {
        let named = json!({ "content": name, "connects": { "subject": "#it", "field": "dna:name" } });
        self.put(view, json!([{ "key": "it" }, named]))[0].clone()
    }

    /// Makes a field with an alias, as a command does.
    fn field(&mut self, view: &str, name: &str) -> Value {
        let datums = json!([
            { "key": "field", "content": name },
            { "key": "alias", "content": format!("field:{name}") },
            { "connects": { "alias": "#alias", "of": "#field" } },
        ]);
        self.put(view, datums)[0].clone()
    }

    fn say(&mut self, view: &str, thing: &Value, field: &Value, value: impl Into<Value>) -> Value {
        let connects = json!({ "subject": thing, "field": field, "added_beside": field });
        self.put(view, json!([{ "content": value.into(), "connects": connects }]))[0].clone()
    }

    fn fields(&mut self, asked: Value) -> Value {
        self.both.ask(json!({ "do": "fields", "asked": asked }))
    }

    fn names(&mut self, asked: Value) -> Vec<String> {
        names(&self.fields(asked)["fields"])
    }

    fn one(&mut self, view: &str, field: &Value) -> Value {
        let answer = self
            .both
            .ask(json!({ "do": "fields", "field": field, "asked": { "view": view } }));
        answer["field"].clone()
    }
}

fn names(all: &Value) -> Vec<String> {
    let all = all.as_array().unwrap().iter();
    all.map(|one| one["name"].as_str().unwrap_or("-").to_owned()).collect()
}

/// store#K85, ask#R1331
#[test]
fn a_field_is_what_has_an_alias_of_a_field_or_what_a_datum_names_as_one() {
    let mut world = World::new();
    let main = world.main.clone();
    let tom = world.thing(&main, "Tom");
    world.field(&main, "unused");
    // Only a fact in a scope names this one, and it has no alias.
    let story = world.thing(&main, "Story");
    let bare = world.put(&main, json!([{ "content": "bare" }]))[0].clone();
    let connects = json!({ "subject": tom, "field": bare, "claimed_in": story });
    world.put(&main, json!([{ "content": "x", "connects": connects }]));
    // Only a rule of the view names this one.
    let read = world.put(&main, json!([{ "content": "Read" }]))[0].clone();
    let rule = json!({ "reads": read, "by_rule": "dna:sum", "view": main });
    world.put(&main, json!([{ "connects": rule }]));
    // A plain alias makes nothing a field.
    let datums =
        json!([{ "key": "a", "content": "fielder" }, { "key": "b" }, { "connects": { "alias": "#a", "of": "#b" } }]);
    world.put(&main, datums);
    let told = world.fields(json!({ "view": main }));
    assert_eq!(names(&told["fields"]), ["bare", "Read", "unused"], "K85, R1331");
    assert_eq!(told["count"], 3, "R1331");
    assert_eq!(told["fields"][0]["used"], 1, "R1332: in whatever scope");
    let one = world.one(&main, &read);
    assert_eq!((&one["rule"], &one["rule_set"]), (&json!("sum"), &json!(true)), "R1333");
    let refused = world
        .both
        .refused(json!({ "do": "fields", "field": tom, "asked": { "view": main } }));
    assert_eq!(refused, "not-named", "K85");
}

/// ask#R1331
#[test]
fn a_list_of_fields_is_of_the_view_and_says_how_many_are_not_in_it() {
    let mut world = World::new();
    let (main, mission) = (world.main.clone(), world.mission.clone());
    for name in ["job", "Due", "city"] {
        world.field(&main, name);
    }
    world.field(&mission, "job");
    let told = world.fields(json!({ "view": mission }));
    assert_eq!(
        (names(&told["fields"]), &told["not_in_view"]),
        (vec!["job".into()], &json!(3))
    );
    assert_eq!(
        world.names(json!({ "view": main })),
        ["city", "Due", "job"],
        "without letter case"
    );
    let all = world.fields(json!({ "all": true }));
    assert_eq!(names(&all["fields"]), ["city", "Due", "job", "job"], "R1331");
    assert_eq!(all["not_in_view"], Value::Null, "R1331");

    let part = |after: Value| json!({ "do": "fields", "most": 2, "after": after, "asked": { "all": true } });
    let first = world.both.ask(part(Value::Null));
    assert_eq!(
        (names(&first["fields"]).len(), &first["count"]),
        (2, &json!(4)),
        "R1331"
    );
    let second = world.both.ask(part(first["next"].clone()));
    assert_eq!(
        (names(&second["fields"]), &second["next"]),
        (vec!["job".into(), "job".into()], &Value::Null)
    );
    assert_eq!(
        second["fields"][1], all["fields"][3],
        "R1331: those of one name in recorded order"
    );
}

/// ask#R1331
#[test]
fn a_field_that_is_removed_or_erased_is_none_and_merged_ones_are_one() {
    let mut world = World::new();
    let main = world.main.clone();
    let tom = world.thing(&main, "Tom");
    let [removed, erased, first, second] =
        ["removed", "erased", "first", "second"].map(|name| world.field(&main, name));
    world.say(&main, &tom, &first, 1);
    world.say(&main, &tom, &second, 2);
    let ada = world.ada.clone();
    world
        .both
        .ask(json!({ "do": "remove", "datum": removed, "by": ada, "view": main }));
    world
        .both
        .ask(json!({ "do": "erase", "datums": [erased], "what": "whole", "by": ada }));
    world.put(&main, json!([{ "connects": { "duplicate": second, "of": first } }]));
    for asked in [json!({ "view": main }), json!({ "all": true })] {
        let told = world.fields(asked);
        assert_eq!(
            (&told["count"], told["fields"].as_array().unwrap().len()),
            (&json!(1), 1),
            "R1331: {told}"
        );
        assert_eq!(
            (&told["fields"][0]["id"], &told["fields"][0]["used"]),
            (&first, &json!(2)),
            "R1331, R1332"
        );
    }
}

/// ask#R1332, ask#R1333
#[test]
fn a_field_tells_what_it_is_for_and_which_facts_hold_in_it() {
    let mut world = World::new();
    let (main, mission) = (world.main.clone(), world.mission.clone());
    let job = world.field(&main, "job");
    world.say(&main, &job, &json!("dna:description"), "What someone does for a living");
    let things: Vec<Value> = (0..7).map(|at| world.thing(&main, &format!("t{at}"))).collect();
    let facts: Vec<Value> = things.iter().map(|one| world.say(&main, one, &job, "x")).collect();
    let ada = world.ada.clone();
    world
        .both
        .ask(json!({ "do": "remove", "datum": facts[6], "by": ada, "view": main }));
    world
        .both
        .ask(json!({ "do": "remove", "datum": things[5], "by": ada, "view": main }));
    let told = world.one(&main, &job);
    assert_eq!(told["name"], "job");
    assert_eq!(told["description"], "What someone does for a living", "R1332");
    assert_eq!(
        (&told["used"], &told["counted_all"]),
        (&json!(5), &json!(true)),
        "R1332"
    );
    let newest: Vec<&Value> = told["newest"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| &one["id"])
        .collect();
    assert_eq!(newest, facts[..5].iter().rev().collect::<Vec<_>>(), "R1333");
    assert_eq!(
        (&told["rule"], &told["rule_set"]),
        (&json!("current"), &json!(false)),
        "R1333"
    );
    assert_eq!(told["aliases"], json!(["field:job"]), "R1333");
    assert_eq!(told["recording"]["by"], json!(ada), "R1333");
    assert_eq!(
        (&told["in_view"], &told["built_in"]),
        (&json!(true), &json!(false)),
        "R1333"
    );

    // What another view does not have is given and said.
    let there = world.one(&mission, &job);
    assert_eq!(
        (&there["in_view"], &there["used"]),
        (&json!(false), &json!(0)),
        "R1333, R1332"
    );
    assert_eq!(there["description"], "What someone does for a living");
}

/// ask#R1331, ask#R1332
#[test]
fn the_words_of_dna_that_are_used_come_apart_and_dna_describes_them() {
    let mut world = World::new();
    let made = world
        .both
        .ask(json!({ "do": "new-view", "name": "empty", "by": world.ada }));
    let empty = world.fields(json!({ "view": made["view"] }));
    assert_eq!(empty["fields"], json!([]));
    assert!(names(&empty["built_in"]).contains(&"dna:by".into()), "R1331: {empty}");
    let main = world.main.clone();
    let tom = world.thing(&main, "Tom");
    let told = world.fields(json!({ "view": main }));
    assert_eq!(names(&told["built_in"]), ["dna:by", "dna:name"], "R1331");
    let (by, name) = (&told["built_in"][0], &told["built_in"][1]);
    assert_eq!(by["description"], "Who recorded it. DNA fills it in", "R1332");
    assert_eq!(
        (&by["used"], &name["description"]),
        (&Value::Null, &json!("What a thing is called")),
        "R1332"
    );
    // Somebody's own description of a word changes nothing.
    world.say(&main, &json!("dna:name"), &json!("dna:description"), "mine");
    let one = world.one(&main, &json!("dna:name"));
    assert_eq!(
        (&one["description"], &one["built_in"]),
        (&json!("What a thing is called"), &json!(true)),
        "R1332"
    );
    world.say(&main, &tom, &json!("dna:text"), "hi");
    let told = world.fields(json!({ "view": main }));
    assert_eq!(
        names(&told["built_in"]),
        ["dna:by", "dna:description", "dna:name", "dna:text"]
    );
}

/// ask#R1332
#[test]
fn of_a_field_with_more_facts_the_newest_1000_are_counted() {
    let mut world = World::new();
    let main = world.main.clone();
    let (tom, tag) = (world.thing(&main, "Tom"), world.field(&main, "tag"));
    let connects = json!({ "subject": tom, "field": tag, "added_beside": tag });
    let facts = |many: usize| -> Value {
        (0..many)
            .map(|at| json!({ "content": at, "connects": connects }))
            .collect()
    };
    world.put(&main, facts(1000));
    let all = world.one(&main, &tag);
    assert_eq!(
        (&all["used"], &all["counted_all"]),
        (&json!(1000), &json!(true)),
        "R1332"
    );
    world.put(&main, facts(1));
    let some = world.one(&main, &tag);
    assert_eq!(
        (&some["used"], &some["counted_all"]),
        (&json!(1000), &json!(false)),
        "R1332"
    );
}

fn held(answer: &Value) -> Vec<Value> {
    let facts = answer["state"][0]["facts"].as_array().cloned().unwrap_or_default();
    facts.iter().map(|one| one["connects"]["value"][0].clone()).collect()
}

/// ask#R1330
#[test]
fn who_recorded_a_datum_is_a_fact_that_dna_fills_in() {
    let mut world = World::new();
    let main = world.main.clone();
    let ada = json!(world.ada);
    let made = world.both.ask(json!({
        "do": "capture", "by": ada, "view": main, "datums": [
            { "key": "milk" }, { "content": "Milk", "connects": { "subject": "#milk", "field": "dna:name" } },
            { "key": "bot" }, { "content": "Bot", "connects": { "subject": "#bot", "field": "dna:name" } },
        ],
    }));
    let (milk, bot) = (made["keys"]["milk"].clone(), made["keys"]["bot"].clone());
    // Bot only recorded a fact about Milk.
    let fact = json!([{ "content": 2, "connects": { "subject": milk, "field": "dna:text" } }, { "content": "note" }]);
    let by_bot = world
        .both
        .ask(json!({ "do": "capture", "by": bot, "view": main, "datums": fact }));
    let state = |asked: Value| json!({ "do": "state", "thing": milk, "field": "dna:by", "asked": asked });
    let told = world.both.ask(state(json!({ "view": main })));
    assert_eq!(held(&told), std::slice::from_ref(&ada), "R1330: {told}");
    assert_eq!(
        told["state"][0]["facts"][0]["id"], made["point"],
        "R1330: it is the recording"
    );
    assert_eq!(
        told["state"][0]["facts"][0]["connects"]["starts_at"],
        Value::Null,
        "R1330"
    );
    let in_scope = world.both.ask(state(json!({ "view": main, "scopes": [bot] })));
    assert_eq!(
        held(&in_scope),
        std::slice::from_ref(&ada),
        "R1330: it counts in every scope"
    );
    let of_all = world
        .both
        .ask(json!({ "do": "state", "thing": milk, "asked": { "view": main } }));
    assert!(!of_all["state"].to_string().contains("dna:by"), "R1330: {of_all}");

    let mut search = |who: Value| {
        let facts = json!([{ "field": "dna:by", "value": who }]);
        let found = world
            .both
            .ask(json!({ "do": "search", "facts": facts, "asked": { "view": main } }));
        let all = found["answers"][0]["datums"].as_array().unwrap().iter();
        all.map(|one| one["id"].clone()).collect::<Vec<_>>()
    };
    let (of_ada, of_bot) = (search(ada.clone()), search(bot.clone()));
    assert!(of_ada.contains(&milk) && of_ada.contains(&bot), "R1330: {of_ada:?}");
    assert_eq!(
        of_bot,
        [by_bot["ids"][1].clone()],
        "R1330: not Milk, about which Bot recorded a fact"
    );
    let facts = json!([{ "field": "dna:by", "content": "Ada" }]);
    let by_text = world
        .both
        .ask(json!({ "do": "search", "facts": facts, "asked": { "view": main } }));
    assert_eq!(by_text["answers"][0]["datums"], json!([]), "R1330: a text fits no link");

    // Nothing acts on it.
    for request in [
        json!({ "do": "edit", "fact": made["point"], "value": bot, "meaning": "happened", "by": ada, "view": main }),
        json!({ "do": "capture", "by": ada, "view": main,
            "datums": [{ "connects": { "subject": milk, "field": "dna:by", "value": bot } }] }),
    ] {
        world.both.refused(request);
    }

    // Of merged ones each has its own.
    let other = world
        .both
        .ask(json!({ "do": "capture", "by": bot, "view": main, "datums": [{ "content": "milk" }] }));
    world.put(
        &main,
        json!([{ "connects": { "duplicate": other["ids"][0], "of": milk } }]),
    );
    let mut both = held(&world.both.ask(state(json!({ "view": main }))));
    both.sort_by_key(Value::to_string);
    let mut each = vec![ada, bot];
    each.sort_by_key(Value::to_string);
    assert_eq!(both, each, "R1330");
}

/// store#R1294
#[test]
fn no_way_records_a_fact_in_a_word_that_takes_none() {
    let mut world = World::new();
    let main = world.main.clone();
    let tom = world.thing(&main, "Tom");
    for word in ["dna:type", "dna:by"] {
        let datums = json!([{ "content": "x", "connects": { "subject": tom, "field": word } }]);
        let request = json!({ "do": "capture", "by": world.ada, "view": main, "datums": datums });
        assert_eq!(world.both.refused(request), "takes-no-fact", "R1294: {word}");
    }
}

/// An edit can bring further datums with it, and all are kept or none.
#[test]
fn an_edit_brings_further_datums_or_records_nothing() {
    let mut world = World::new();
    let main = world.main.clone();
    let (tom, job) = (world.thing(&main, "Tom"), world.field(&main, "job"));
    let fact = world.say(&main, &tom, &job, "cook");
    let ada = world.ada.clone();
    let edit = |alias: &str| {
        json!({
            "do": "edit", "fact": fact, "content": "nurse", "meaning": "happened", "by": ada, "view": main,
            "datums": [{ "key": "a", "content": alias }, { "connects": { "alias": "#a", "of": job } }],
            "unless": [{ "do": "alias", "alias": alias, "asked": { "view": main } }],
        })
    };
    assert_eq!(world.both.refused(edit("field:job")), "already-there");
    world.both.ask(edit("field:work"));
    assert_eq!(world.one(&main, &job)["aliases"], json!(["field:job", "field:work"]));
    let state = json!({ "do": "state", "thing": tom, "field": job, "asked": { "view": main } });
    assert_eq!(world.both.ask(state)["state"][0]["facts"][0]["content"], "nurse");
}

/// ask#R1331, in a file that an older DNA wrote, which has no table of the fields yet.
#[test]
fn a_raised_store_has_its_fields() {
    for (name, known) in [
        ("by-0.1.0.dna", 1),
        ("typed-0.1.0.dna", 0),
        ("spaced-0.1.0.dna", 1),
        ("form-6.dna", 1),
        ("form-7.dna", 0),
        ("form-8.dna", 4),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("old.dna");
        std::fs::copy(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR")), &path).unwrap();
        let mut store = Sqlite::open(&path).unwrap();
        assert!(store.is_raised, "{name}");
        assert_eq!(store.check().unwrap().problems, vec![], "copy#R725: {name}");
        let request: api::Request =
            serde_json::from_value(json!({ "do": "fields", "asked": { "all": true } })).unwrap();
        let told = api::run(&mut store, &request, NOW).unwrap();
        // The same as what a look at every datum gives.
        let every = store.changes(dna::follow::BEGINNING, usize::MAX).unwrap();
        let every: std::collections::BTreeSet<_> = every
            .iter()
            .flat_map(|change| change.datums.iter())
            .flat_map(|datum| {
                let links = datum.links.iter();
                links.filter(|link| link.role == dna::datum::vocabulary::FIELD && !link.to.is_vocabulary())
            })
            .map(|link| link.to)
            .collect();
        let count = told["count"].as_u64().unwrap() as usize;
        assert!(count >= known, "R1331: {name}: {told}");
        assert!(count <= every.len() + 1, "R1331: {name}: {told}");
    }
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("old.dna");
    std::fs::copy(
        format!("{}/tests/fixtures/form-8.dna", env!("CARGO_MANIFEST_DIR")),
        &path,
    )
    .unwrap();
    let mut store = Sqlite::open(&path).unwrap();
    let mut of = |asked: Value| {
        let request: api::Request = serde_json::from_value(json!({ "do": "fields", "asked": asked })).unwrap();
        names(&api::run(&mut store, &request, NOW).unwrap()["fields"])
    };
    // Kim, of whom `old` was said, is removed, and the field stays.
    assert_eq!(
        of(json!({ "all": true })),
        ["bare", "city", "job", "old", "planned"],
        "R1331"
    );
    assert_eq!(of(json!({ "view": "mission" })), ["city"], "R1331");
}

/// ask#R1039
#[test]
fn a_field_that_is_made_before_it_is_used_is_no_thing() {
    let mut world = World::new();
    let main = world.main.clone();
    let tom = world.thing(&main, "Tom");
    world.field(&main, "job");
    // One with a name of its own is a thing, whatever its alias is.
    let named = world.put(
        &main,
        json!([
            { "key": "it" }, { "key": "alias", "content": "field:kind" },
            { "connects": { "alias": "#alias", "of": "#it" } },
            { "content": "Kind", "connects": { "subject": "#it", "field": "dna:name" } },
        ]),
    )[0]
    .clone();
    // What others say of it later changes nothing.
    let later = json!([{ "key": "a", "content": "field:tom" }, { "connects": { "alias": "#a", "of": tom } }]);
    world.put(&main, later);
    let newest = json!({ "do": "newest", "asked": { "view": main } });
    let newest = world.both.ask(newest);
    let all = newest["datums"].as_array().unwrap().iter();
    let found: Vec<Value> = all.map(|one| one["id"].clone()).collect();
    assert_eq!(found[..2], [named, tom], "R1039: {found:?}");
}
