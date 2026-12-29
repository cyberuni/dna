//! The request `log`: what was done, step by step (follow#R1375 to R1378).

mod both;

use both::Both;
use serde_json::{json, Value};

struct World {
    both: Both,
    view: String,
    ada: String,
    /// Each thing under the word that the test calls it by.
    called: Vec<(String, String)>,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_else(|| panic!("no text: {value}")).to_owned()
}

fn merged(mut one: Value, other: &Value) -> Value {
    for (key, value) in other.as_object().unwrap() {
        one[key] = value.clone();
    }
    one
}

impl World {
    fn new() -> Self {
        let mut both = Both::new();
        let view = both.view("main", None);
        let ada = text(&both.last()["by"]);
        let called = vec![(view.clone(), "main".into()), (ada.clone(), "Ada".into())];
        World {
            both,
            view,
            ada,
            called,
        }
    }

    /// A continuation is of one store, so only one is asked.
    fn in_one(mut self, store: usize) -> World {
        self.both.stores = vec![self.both.stores.remove(store)];
        self
    }

    fn ask(&mut self, request: Value) -> Value {
        self.both.ask(request)
    }

    /// Records it as Ada in the view, unless the request says who and where.
    fn does(&mut self, request: Value) -> Value {
        let who = json!({ "by": self.ada, "view": self.view });
        self.ask(merged(who, &request))
    }

    fn capture(&mut self, datums: Value) -> Vec<String> {
        let made = self.does(json!({ "do": "capture", "datums": datums }));
        made["ids"].as_array().unwrap().iter().map(text).collect()
    }

    fn call(&mut self, id: &str, word: &str) -> String {
        self.called.push((id.into(), word.into()));
        id.into()
    }

    /// A thing with a name, and what else is captured with it, which names it `#thing`.
    fn thing(&mut self, name: &str, also: &[Value]) -> String {
        let mut datums = vec![
            json!({ "key": "thing" }),
            json!({ "content": name, "connects": { "subject": "#thing", "field": "dna:name" } }),
        ];
        datums.extend(also.iter().cloned());
        let id = self.capture(datums.into())[0].clone();
        self.call(&id, name)
    }

    /// The first fact about something in a new field. Gives the fact and the field.
    fn fact(&mut self, thing: &str, field: &str, value: &str) -> (String, String) {
        let made = self.capture(json!([
            { "key": "field", "content": field },
            { "key": "text", "content": format!("field:{field}") },
            { "connects": { "alias": "#text", "of": "#field" } },
            { "content": value, "connects": { "subject": thing, "field": "#field" } },
        ]));
        let field = self.call(&made[0], field);
        (made[3].clone(), field)
    }

    fn say(&mut self, thing: &str, field: &str, value: &str) -> String {
        let fact = json!([{ "content": value, "connects": { "subject": thing, "field": field } }]);
        self.capture(fact)[0].clone()
    }

    fn remove(&mut self, datum: &str) -> String {
        text(&self.does(json!({ "do": "remove", "datum": datum }))["removal"])
    }

    fn log(&mut self, asked: &Value) -> Value {
        let base = json!({ "do": "log", "asked": { "view": self.view } });
        self.ask(merged(base, asked))
    }

    fn told(&self, id: &Value) -> String {
        let id = text(id);
        let word = self.called.iter().rev().find(|(known, _)| *known == id);
        word.map_or(id, |(_, word)| word.clone())
    }

    fn said(&self, value: &Value) -> String {
        match (&value["id"], &value["content"]) {
            (Value::Null, Value::Null) => "nothing".into(),
            (Value::Null, content) => content.to_string(),
            (id, _) => self.told(id),
        }
    }

    /// Each step as a line, such as `changed Ann city "Rome" was "Oslo"`.
    fn lines(&self, answer: &Value) -> Vec<String> {
        let line = |step: &Value| {
            let mut line = format!("{} {}", text(&step["did"]), self.told(&step["about"]));
            if !step["field"].is_null() {
                line += &format!(" {}", self.told(&step["field"]));
            }
            if !step["value"].is_null() {
                line += &format!(" {}", self.said(&step["value"]));
            }
            if !step["was"].is_null() {
                line += &format!(" was {}", self.said(&step["was"]));
            }
            line
        };
        answer["steps"].as_array().unwrap().iter().map(line).collect()
    }

    fn all(&mut self, asked: &Value) -> Vec<String> {
        let answer = self.log(asked);
        self.lines(&answer)
    }

    /// The steps of the last change.
    fn last(&mut self) -> Vec<String> {
        let point = self.both.last()["id"].clone();
        // The whole store, read by the rules of the view.
        let asked = json!({ "all": true, "view": self.view });
        let mut lines = self.all(&json!({ "about": point, "asked": asked }));
        lines.reverse();
        lines
    }

    fn list(&mut self, name: &str, items: &[&str]) -> (String, Vec<String>) {
        let list = text(&self.does(json!({ "do": "change-list", "name": name }))["list"]);
        self.call(&list, name);
        if items.is_empty() {
            return (list, vec![]);
        }
        let add: Vec<Value> = items.iter().map(|one| json!({ "new": one })).collect();
        let made = self.does(json!({ "do": "change-list", "list": list, "add": add }));
        let added = made["added"].as_array().unwrap().iter();
        let ids: Vec<String> = added.map(|one| text(&one["item"])).collect();
        for (id, name) in ids.iter().zip(items) {
            self.call(id, name);
        }
        (list, ids)
    }

    fn change_list(&mut self, list: &str, asked: &Value) {
        self.does(merged(json!({ "do": "change-list", "list": list }), asked));
    }

    /// Something of everything that can be done.
    fn full() -> World {
        let mut world = World::new();
        let ann = world.thing(
            "Ann",
            &[json!({ "content": "a remark", "connects": { "subject": "#thing" } })],
        );
        let (city, field) = world.fact(&ann, "city", "Rome");
        world.does(json!({ "do": "edit", "fact": city, "content": "Oslo", "meaning": "happened" }));
        let other = world.say(&ann, &field, "Bonn");
        let removal = world.remove(&other);
        world.remove(&removal);
        let (list, items) = world.list("groceries", &["Milk", "Bread", "Tea"]);
        world.change_list(&list, &json!({ "move": [items[2]], "place": "first" }));
        world.change_list(&list, &json!({ "remove": [items[0], items[1]] }));
        let twin = world.thing("Twin", &[]);
        world.capture(json!([{ "connects": { "duplicate": twin, "of": ann } }]));
        let removal = world.remove(&ann);
        world.remove(&removal);
        world.does(json!({ "do": "erase", "datums": [other], "what": "whole" }));
        world
    }
}

/// follow#R1376
#[test]
fn a_thing_and_its_facts() {
    let mut world = World::new();
    let ann = world.thing("Ann", &[]);
    assert_eq!(world.last(), ["added Ann"], "the name goes with the thing");
    let (city, field) = world.fact(&ann, "city", "Rome");
    assert_eq!(world.last(), ["added Ann city \"Rome\""], "a new field is a part");
    world.does(json!({ "do": "edit", "fact": city, "content": "Oslo", "meaning": "recorded_wrongly" }));
    assert_eq!(world.last(), ["corrected Ann city \"Oslo\" was \"Rome\""]);
    let bonn = world.say(&ann, &field, "Bonn");
    assert_eq!(world.last(), ["changed Ann city \"Bonn\" was \"Oslo\""], "simply added");
    let edit = json!({ "do": "edit", "fact": bonn, "content": "Kyiv", "meaning": "happened", "starts": "2100-01-01" });
    world.does(edit);
    assert_eq!(
        world.last(),
        ["changed Ann city \"Kyiv\" was \"Bonn\""],
        "it starts later"
    );
    world.does(json!({ "do": "remove", "datum": bonn }));
    assert_eq!(world.last(), ["removed Ann city was \"Bonn\""]);
    world.capture(json!([
        { "key": "text", "content": "annie" },
        { "connects": { "alias": "#text", "of": ann } },
    ]));
    assert_eq!(world.last(), ["added Ann dna:alias \"annie\""]);
    world.say(&ann, "dna:name", "Anna");
    assert_eq!(world.last(), ["changed Ann dna:name \"Anna\" was \"Ann\""]);
}

/// follow#R1376: a field of which the view reads every value ends none of them.
#[test]
fn the_view_says_how_a_field_is_read() {
    let mut world = World::new();
    let ann = world.thing("Ann", &[]);
    let (_, field) = world.fact(&ann, "likes", "tea");
    world.capture(json!([{ "connects": { "view": world.view, "reads": field, "by_rule": "dna:every" } }]));
    assert_eq!(world.last(), ["recorded main likes dna:every"]);
    world.say(&ann, &field, "milk");
    assert_eq!(world.last(), ["added Ann likes \"milk\""]);
}

/// follow#R1376: what a removal is called goes by what it does.
#[test]
fn what_is_removed_and_brought_back_and_removed_again() {
    let mut world = World::new();
    let ann = world.thing("Ann", &[]);
    let (fact, _) = world.fact(&ann, "city", "Rome");
    let first = world.remove(&ann);
    assert_eq!(world.last(), ["removed Ann"]);
    let second = world.remove(&first);
    assert_eq!(world.last(), ["brought-back Ann"]);
    world.remove(&second);
    assert_eq!(world.last(), ["removed Ann"], "what had brought it back was removed");
    let one = world.capture(json!([{ "connects": { "removes": fact } }]))[0].clone();
    let other = world.capture(json!([{ "connects": { "removes": fact } }]))[0].clone();
    let one = world.call(&one, "one");
    world.capture(json!([{ "connects": { "withdraws": one } }]));
    assert_eq!(world.last(), ["removed one"], "the other removal still holds");
    world.capture(json!([{ "connects": { "withdraws": other } }]));
    assert_eq!(world.last(), ["brought-back Ann city \"Rome\""]);
    let tom = world.thing("Tom", &[]);
    world.capture(json!([{ "connects": { "removes": [tom, fact] } }]));
    assert_eq!(world.last(), ["removed Tom", "removed Ann city was \"Rome\""]);
    assert_eq!(
        world.all(&json!({ "about": tom })),
        ["removed Tom", "added Tom"],
        "R1377"
    );
}

/// follow#R1376, lists#R1365
#[test]
fn what_is_done_with_a_list() {
    let mut world = World::new();
    let (list, items) = world.list("groceries", &["Milk", "Bread", "Tea"]);
    let added = ["added Milk", "added groceries Milk"];
    assert_eq!(world.last()[..2], added);
    let first = world.all(&json!({ "about": list }));
    assert_eq!(first.last().unwrap(), "added groceries", "that it is a list is no step");
    assert_eq!(first.len(), 4);
    let [milk, bread, tea] = &items[..] else { panic!() };
    world.change_list(&list, &json!({ "move": [tea], "place": { "before": bread } }));
    assert_eq!(world.last(), ["placed groceries Tea"], "the others only got numbers");
    world.change_list(&list, &json!({ "move": [bread], "place": "last" }));
    assert_eq!(world.last(), ["placed groceries Bread"]);
    world.change_list(&list, &json!({ "move": [milk], "place": "first" }));
    assert_eq!(world.last(), ["placed groceries Milk"], "it was first");
    world.change_list(
        &list,
        &json!({ "add": [{ "new": "Salt" }], "place": { "after": milk } }),
    );
    let salt = world.last();
    assert_eq!(salt.len(), 2, "{salt:?}");
    world.change_list(&list, &json!({ "remove": [milk] }));
    assert_eq!(world.last(), ["removed groceries Milk"]);
    let (other, _) = world.list("other", &[]);
    world.change_list(&other, &json!({ "add": [tea], "from": list }));
    assert_eq!(world.last(), ["removed groceries Tea", "added other Tea"]);
    // One membership that lists several.
    world.capture(json!([{ "connects": { "member": [milk, tea], "set": list } }]));
    assert_eq!(world.last(), ["added groceries Milk", "added groceries Tea"]);
    world.change_list(&list, &json!({ "remove": [milk] }));
    assert_eq!(world.last(), ["removed groceries Milk"]);
    let note = world.capture(json!([{ "content": "a note" }]))[0].clone();
    world.call(&note, "note");
    world.capture(json!([{ "connects": { "member": milk, "set": note } }]));
    assert_eq!(world.last(), ["added note Milk"]);
}

/// follow#R1376
#[test]
fn views_merges_erasures_and_what_only_a_program_records() {
    let mut world = World::new();
    let (ann, tom) = (world.thing("Ann", &[]), world.thing("Tom", &[]));
    let ada = world.ada.clone();
    let made = world.ask(json!({ "do": "new-view", "name": "side", "by": ada, "include": [ann] }));
    let side = world.call(&text(&made["view"]), "side");
    assert_eq!(world.last(), ["added side", "included side Ann"]);
    world.ask(json!({ "do": "change-view", "view": side, "by": ada, "include": [tom], "exclude": [ann] }));
    assert_eq!(world.last(), ["included side Tom", "excluded side Ann"]);
    world.capture(json!([{ "connects": { "duplicate": tom, "of": ann } }]));
    assert_eq!(world.last(), ["merged Ann Tom"]);
    let line = world.thing("line", &[]);
    world.capture(json!([{ "connects": { "subject": ann, "timeline": line } }]));
    assert_eq!(world.last(), ["recorded Ann line"]);
    let typed = world.capture(json!([{ "connects": { "typed": ann, "type": "dna:set" } }]));
    assert_eq!(
        world.last(),
        ["recorded Ann dna:set"],
        "every change is a step: {typed:?}"
    );
    let note = world.capture(json!([{ "content": "secret" }]))[0].clone();
    world.call(&note, "note");
    world.does(json!({ "do": "erase", "datums": [note], "what": "whole" }));
    assert_eq!(world.last(), ["erased note"]);
}

/// follow#R1375
#[test]
fn every_step_is_given_once_part_by_part_from_either_end() {
    for store in [0, 1] {
        goes_through_all(World::full().in_one(store));
    }
}

fn goes_through_all(mut world: World) {
    for asked in [json!({ "view": world.view }), json!({ "all": true })] {
        let whole = world.log(&json!({ "asked": asked }));
        assert_eq!((&whole["more"], &whole["next"]), (&false.into(), &Value::Null));
        let mut newest = world.lines(&whole);
        assert!(newest.len() > 15, "{newest:?}");
        for from in ["first", "last"] {
            for most in [1, 2, 3, 7] {
                let (mut lines, mut passed, mut next) = (vec![], 0, json!(from));
                while !next.is_null() {
                    let part = world.log(&json!({ "asked": asked, "part": { "from": next, "most": most } }));
                    assert_eq!(part["more"], !part["next"].is_null());
                    passed += part["not_in_view"].as_u64().unwrap();
                    lines.extend(world.lines(&part));
                    next = part["next"].clone();
                }
                assert_eq!(lines, newest, "{from} {most}");
                assert_eq!(passed, whole["not_in_view"].as_u64().unwrap(), "R1378: {from} {most}");
            }
            newest.reverse();
        }
    }
}

/// follow#R1375
#[test]
fn a_point_stands_for_a_continuation_and_for_one_change() {
    for store in [0, 1] {
        goes_on_from_points(World::full().in_one(store));
    }
}

fn goes_on_from_points(mut world: World) {
    let steps = world.log(&json!({ "asked": { "all": true } }))["steps"].clone();
    let steps = steps.as_array().unwrap();
    let points: Vec<String> = steps.iter().map(|step| text(&step["point"])).collect();
    let mut each = points.clone();
    each.dedup();
    let of = |answer: &Value| -> Vec<String> {
        let steps = answer["steps"].as_array().unwrap().iter();
        steps.map(|step| text(&step["point"])).collect()
    };
    for (at, point) in each.iter().enumerate() {
        let all = json!({ "all": true });
        let only = of(&world.log(&json!({ "about": point, "asked": all })));
        assert!(!only.is_empty() && only.iter().all(|one| one == point), "{point}");
        let part = json!({ "from": point });
        let mut before = of(&world.log(&json!({ "part": part, "asked": all })));
        before.dedup();
        assert_eq!(before, each[at + 1..], "without the change itself");
        let mut later: Vec<String> = each[..at].to_vec();
        for asked in [
            json!({ "since": point, "asked": all }),
            json!({ "part": part, "oldest_first": true, "asked": all }),
        ] {
            let mut found = of(&world.log(&asked));
            found.dedup();
            assert_eq!(found, later, "{asked}");
            later.reverse();
        }
        // The next page goes on the same way.
        let first = json!({ "part": { "from": point, "most": 1 }, "oldest_first": true, "asked": all });
        let answer = world.log(&first);
        if let Some(next) = answer["next"].as_str() {
            let next = world.log(&json!({ "part": { "from": next }, "asked": all }));
            let mut found = [of(&answer), of(&next)].concat();
            found.dedup();
            let mut later = each[..at].to_vec();
            later.reverse();
            assert_eq!(found, later);
        }
    }
    let own = [json!({ "about": points[0] }), json!({ "since": points[0] })];
    for asked in own {
        let next = world.log(&json!({ "part": { "most": 1 } }))["next"].clone();
        let request = merged(
            json!({ "do": "log", "part": { "from": next }, "asked": { "view": world.view } }),
            &asked,
        );
        assert_eq!(world.both.refused(request), "another-question", "E937");
    }
    let thing = world.called[2].0.clone();
    for asked in [
        json!({ "since": thing }),
        json!({ "part": { "from": thing } }),
        json!({ "since": "~/9999" }),
    ] {
        let request = merged(json!({ "do": "log", "asked": { "view": world.view } }), &asked);
        assert_eq!(world.both.refused(request), "not-held", "E937: {asked}");
    }
}

/// follow#R1377
#[test]
fn what_is_about_a_datum() {
    let mut world = World::new();
    let (ann, tom) = (world.thing("Ann", &[]), world.thing("Tom", &[]));
    let (fact, field) = world.fact(&ann, "friend", "Kim");
    world.capture(json!([{ "connects": { "subject": tom, "field": field, "value": ann } }]));
    let remark = world.capture(json!([{ "content": "is it so?", "connects": { "subject": fact } }]))[0].clone();
    world.call(&remark, "remark");
    let (list, _) = world.list("people", &[]);
    world.change_list(&list, &json!({ "add": [tom, ann] }));
    let removal = world.remove(&ann);
    world.remove(&removal);
    let twin = world.thing("Twin", &[]);
    let about_ann = [
        "brought-back Ann",
        "removed Ann",
        "added people Ann",
        "added remark",
        "added Ann friend \"Kim\"",
        "added Ann",
    ];
    assert_eq!(world.all(&json!({ "about": ann })), about_ann);
    assert_eq!(
        world.all(&json!({ "about": list })),
        ["added people Ann", "added people Tom", "added people"]
    );
    world.capture(json!([{ "connects": { "duplicate": twin, "of": ann } }]));
    let both = [&["merged Ann Twin", "added Twin"][..], &about_ann].concat();
    assert_eq!(world.all(&json!({ "about": ann })), both, "merged ones are one");
    assert_eq!(world.all(&json!({ "about": twin })), both);
}

/// follow#R1378
#[test]
fn a_view_shows_its_own_and_says_how_many_it_passed_over() {
    let mut world = World::new();
    let ann = world.thing("Ann", &[]);
    let ada = world.ada.clone();
    let made = world.ask(json!({ "do": "new-view", "name": "side", "by": ada, "include": [ann] }));
    let side = world.call(&text(&made["view"]), "side");
    let tom = world.capture(json!([{ "content": "Tom" }]))[0].clone();
    let tom = world.call(&tom, "Tom");
    let fact = world.say(&ann, "dna:text", "Rome");
    world.remove(&fact);
    let here = json!({ "asked": { "view": side } });
    let answer = world.log(&here);
    let shown = [
        "removed Ann dna:text was \"Rome\"",
        "added Ann dna:text \"Rome\"",
        "included side Ann",
        "added side",
        "added Ann",
    ];
    assert_eq!(world.lines(&answer), shown, "also what was removed since");
    let all = world.log(&json!({ "asked": { "all": true } }));
    let every = all["steps"].as_array().unwrap().len();
    assert_eq!(answer["not_in_view"], every - shown.len());
    assert_eq!(all["not_in_view"], 0);
    // What was erased since is shown in no view, but for the record of it in the one of erasures.
    world.does(json!({ "do": "erase", "datums": [fact], "what": "whole" }));
    let answer = world.log(&here);
    assert_eq!(world.lines(&answer), shown[2..]);
    assert_eq!(answer["not_in_view"], every - shown.len() + 3);
    let erasures = world.log(&json!({ "asked": { "view": "dna_log:erasures" } }));
    assert_eq!(
        erasures["steps"].as_array().unwrap().len(),
        1,
        "store#R1278: {erasures}"
    );
    let all = world.log(&json!({ "asked": { "all": true } }));
    let lines = world.lines(&all);
    assert!(
        lines.contains(&"added Ann dna:text".to_owned()),
        "without what it said: {lines:?}"
    );
    // Whose steps, which is not told as passed over.
    let kim = world.thing("Kim", &[]);
    world.does(
        json!({ "do": "capture", "by": kim, "datums": [{ "content": "by Kim", "connects": { "subject": tom } }] }),
    );
    for from in ["first", "last"] {
        let asked = json!({ "part": { "from": from }, "asked": { "view": world.view, "only": [kim] } });
        let answer = world.log(&asked);
        assert_eq!(answer["steps"].as_array().unwrap().len(), 1);
        assert_eq!(answer["not_in_view"], 0);
    }
    let none = world.log(&json!({ "since": "2200-01-01" }));
    assert_eq!((&none["steps"], &none["not_in_view"]), (&json!([]), &json!(0)), "E936");
}

/// follow#R1375: as of a point, so that a page does not move under who reads it.
#[test]
fn it_is_read_as_of_a_point() {
    let mut world = World::full();
    let before = world.all(&json!({}));
    let point = world.both.last()["id"].clone();
    world.thing("Later", &[]);
    let asked = json!({ "asked": { "view": world.view, "recorded_by": point } });
    assert_eq!(world.all(&asked), before);
}
