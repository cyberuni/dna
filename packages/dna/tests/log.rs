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
    world.change_list(&list, &json!({ "move": [milk], "place": "first" }));
    assert_eq!(
        world.last(),
        ["placed groceries Milk"],
        "and is there again, with its number"
    );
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
    let told = world.capture(json!([{ "connects": { "view": side, "includes": ada } }]))[0].clone();
    assert_eq!(world.last(), ["included side Ada"]);
    world.capture(json!([{ "connects": { "withdraws": told } }]));
    assert_eq!(world.last(), ["excluded side Ada"], "taken back");
    let merge = world.capture(json!([{ "connects": { "duplicate": tom, "of": ann } }]))[0].clone();
    assert_eq!(world.last(), ["merged Ann Tom"]);
    let parting = world.capture(json!([{ "connects": { "withdraws": merge } }]))[0].clone();
    assert_eq!(world.last(), ["parted Ann Tom"]);
    world.capture(json!([{ "connects": { "withdraws": parting } }]));
    assert_eq!(world.last(), ["brought-back Ann Tom"]);
    let line = world.thing("line", &[]);
    world.capture(json!([{ "connects": { "subject": ann, "timeline": line } }]));
    assert_eq!(world.last(), ["recorded Ann line"]);
    let typed = world.capture(json!([{ "connects": { "typed": ann, "type": "dna:set" } }]));
    assert_eq!(
        world.last(),
        ["recorded Ann dna:set"],
        "every change is a step: {typed:?}"
    );
    world.capture(json!([{ "connects": { "withdraws": typed[0] } }]));
    assert_eq!(world.last(), ["removed Ann was dna:set"], "it is no list any more");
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
    // As a question for what had been recorded by a later time is.
    let later = json!({ "do": "log", "since": "2200-01-01", "asked": { "view": world.view } });
    assert_eq!(world.both.refused(later), "later-than-now", "E937");
}

/// follow#R1375: from a date on is with what was recorded at just that time, and `since` holds for one datum too.
#[test]
fn since_is_from_that_time_on() {
    let mut world = World::new();
    let ann = world.thing("Ann", &[]);
    world.say(&ann, "dna:text", "one");
    let two = world.both.last();
    world.say(&ann, "dna:text", "two");
    let at = world.both.last()["at"].clone();
    world.thing("Tom", &[]);
    let changed = "changed Ann dna:text \"two\" was \"one\"";
    assert_eq!(world.all(&json!({ "since": at })), ["added Tom", changed]);
    assert_eq!(world.all(&json!({ "since": at, "about": ann })), [changed]);
    assert_eq!(world.all(&json!({ "since": two["id"], "about": ann })), [changed]);
}

/// follow#R1376: which step is the last of its change, among those that fit, so that nobody goes on too early.
#[test]
fn the_last_step_of_a_change_says_so() {
    let mut world = World::new().in_one(1);
    world.capture(json!([{ "content": "a" }, { "content": "b" }, { "content": "c" }]));
    world.capture(json!([{ "content": "d" }]));
    for oldest_first in [true, false] {
        for most in 1..=5 {
            let base = json!({ "oldest_first": oldest_first, "since": "beginning" });
            let mut asked = merged(base, &json!({ "part": { "most": most } }));
            let mut all = vec![];
            loop {
                let answer = world.log(&asked);
                all.extend(answer["steps"].as_array().unwrap().iter().cloned());
                match answer["next"].as_str() {
                    Some(next) => asked["part"]["from"] = next.into(),
                    None => break,
                }
            }
            for (at, step) in all.iter().enumerate() {
                let is_last = all.get(at + 1).is_none_or(|next| next["point"] != step["point"]);
                assert_eq!(step["ends_change"], is_last, "{oldest_first} {most} {at}: {step}");
            }
        }
    }
}

/// follow#{R1375, R1377, R1378}: DNA looks at so many changes for one part, and says so.
#[test]
fn a_part_ends_where_dna_stops_looking() {
    let mut world = World::new().in_one(0);
    let ann = world.thing("Ann", &[]);
    let ada = world.ada.clone();
    let made = world.ask(json!({ "do": "new-view", "name": "side", "by": ada, "include": [ann] }));
    let side = text(&made["view"]);
    let changes = 10_005;
    // Without a check of the whole store after each of them.
    let request = json!({ "do": "capture", "by": ada, "view": world.view, "datums": [{ "content": "x" }] });
    let mark = world.both.stores[0].marks().unwrap()[0].1.clone();
    let request = request.to_string().replace("~/", &format!("{mark}/"));
    let request: dna::api::Request = serde_json::from_str(&request).unwrap();
    for _ in 0..changes {
        dna::api::run(&mut *world.both.stores[0], &request, both::NOW).unwrap();
    }
    let here = json!({ "asked": { "view": side } });
    let first = world.log(&here);
    assert_eq!(first["steps"], json!([]), "R1375");
    assert_eq!(
        (&first["more"], &first["looked_at"]),
        (&json!(true), &json!(10_000)),
        "R1375"
    );
    assert_eq!(first["not_in_view"], 10_000, "R1378");
    let next = world.log(&merged(here, &json!({ "part": { "from": first["next"] } })));
    assert_eq!(world.lines(&next).last().unwrap(), "added Ann", "R1375");
    assert!(next["looked_at"].is_null() && next["next"].is_null(), "R1375: {next}");
    assert_eq!(
        next["not_in_view"],
        5 + 3,
        "R1378: with Ada, the view `main`, and that it includes Ada"
    );
}

/// follow#R1377: all steps of a thing, also when more is about it than DNA gathers.
#[test]
fn a_thing_with_very_much_about_it_has_all_its_steps() {
    let mut world = World::new().in_one(0);
    let ann = world.thing("Ann", &[]);
    world.say(&ann, "dna:text", "first");
    let many = |many: usize| -> Value {
        let note = |at: usize| json!({ "content": at, "connects": { "subject": ann } });
        (0..many).map(note).collect::<Vec<_>>().into()
    };
    world.capture(many(10_001));
    let asked = json!({ "about": ann, "oldest_first": true, "part": { "most": 3 } });
    let found = world.all(&asked);
    assert_eq!(found[..2], ["added Ann", "added Ann dna:text \"first\""]);
    let last = world.log(&json!({ "about": ann, "part": { "most": 20_000 } }));
    assert_eq!(last["steps"].as_array().unwrap().len(), 10_003, "R1377");
    assert_eq!(last["more"], false);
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
    let last = world.both.last()["id"].clone();
    let none = world.log(&json!({ "since": last }));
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

/// Two views: `main`, where all is recorded, and `side`, which includes only Plan.
struct Two {
    world: World,
    side: String,
    plan: String,
    hidden: String,
}

impl Two {
    fn new() -> Two {
        let mut world = World::new();
        let (plan, hidden) = (world.thing("Plan", &[]), world.thing("Hidden", &[]));
        let ada = world.ada.clone();
        let made = world.ask(json!({ "do": "new-view", "name": "side", "by": ada, "include": [plan] }));
        let side = world.call(&text(&made["view"]), "side");
        Two {
            world,
            side,
            plan,
            hidden,
        }
    }

    /// What the last change did as `side` shows it, and how many of its steps it says that it passed over.
    fn last(&mut self) -> (Vec<String>, u64) {
        let point = self.world.both.last()["id"].clone();
        let answer = self
            .world
            .log(&json!({ "about": point, "asked": { "view": self.side } }));
        let mut lines = self.world.lines(&answer);
        lines.reverse();
        (lines, answer["not_in_view"].as_u64().unwrap())
    }

    fn remove(&mut self, all: &[&str]) -> String {
        let datums = json!([{ "connects": { "removes": all } }]);
        self.world.capture(datums)[0].clone()
    }
}

/// follow#R1378, store#K66: one datum that names several is several steps, and a view shows only those of what is seen there.
#[test]
fn a_view_shows_no_step_of_what_only_another_view_has() {
    let mut two = Two::new();
    let (plan, hidden) = (two.plan.clone(), two.hidden.clone());
    let said = two.world.say(&plan, "dna:text", "the plan");
    let secret = two.world.say(&hidden, "dna:text", "my secret");
    assert_eq!(two.last(), (vec![], 1), "a fact");

    let removal = two.remove(&[&said, &hidden, &secret]);
    assert_eq!(
        two.last(),
        (vec!["removed Plan dna:text was \"the plan\"".into()], 2),
        "a removal"
    );
    two.world.remove(&removal);
    let back = vec!["brought-back Plan dna:text \"the plan\"".to_owned()];
    assert_eq!(two.last(), (back, 2), "what is there again");

    let ada = two.world.ada.clone();
    let (list, items) = two.world.list("groceries", &["Milk", "Salt"]);
    let side = two.side.clone();
    for part in [json!({ "include": [list] }), json!({ "exclude": [items[1]] })] {
        let change = json!({ "do": "change-view", "view": side, "by": ada });
        two.world.ask(merged(change, &part));
    }
    let [milk, salt] = &items[..] else { panic!() };
    let on = two
        .world
        .capture(json!([{ "connects": { "member": [milk, salt], "set": list } }]))[0]
        .clone();
    assert_eq!(
        two.last(),
        (vec!["added groceries Milk".into()], 1),
        "a membership of several"
    );
    let other = two.world.list("elsewhere", &[]).0;
    two.world
        .capture(json!([{ "connects": { "member": milk, "set": [list, other] } }]));
    assert_eq!(
        two.last().0,
        Vec::<String>::new(),
        "on two lists, of which one is not seen"
    );
    two.remove(&[&on]);
    assert_eq!(
        two.last(),
        (vec!["removed groceries Milk".into()], 1),
        "taken off, of several"
    );

    two.world
        .capture(json!([{ "content": "so it is", "connects": { "confirms": [said, secret] } }]));
    let (lines, _) = two.last();
    assert!(!format!("{lines:?}").contains(&secret), "{lines:?}");

    // What was said of one thing can be said of another in its place.
    let fact = json!([{ "content": "now of the plan", "connects": { "subject": plan, "field": "dna:text", "follows": secret } }]);
    two.world.capture(fact);
    let (lines, _) = two.last();
    assert!(
        !format!("{lines:?}").contains("my secret") && format!("{lines:?}").contains("now of the plan"),
        "{lines:?}"
    );
    // A value is shown wherever the fact is.
    two.world
        .capture(json!([{ "connects": { "subject": plan, "field": "dna:text", "value": hidden } }]));
    assert_eq!(two.last().0.len(), 1);
}

/// Numbers that look like chance and are the same each time.
struct Chance(u64);

impl Chance {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 33).unwrap() % most
    }

    fn some<'a>(&mut self, of: &'a [String], many: usize) -> Vec<&'a String> {
        let mut found: Vec<&String> = (0..many).map(|_| &of[self.below(of.len())]).collect();
        found.sort_unstable();
        found.dedup();
        found
    }
}

/// Every text and identity in an answer.
fn strings(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) => found.push(text.clone()),
        Value::Array(all) => all.iter().for_each(|one| strings(one, found)),
        Value::Object(all) => all.values().for_each(|one| strings(one, found)),
        _ => {}
    }
}

/// follow#R1378: whatever was done, `log` in a view names nothing and says nothing that the view does not have.
#[test]
fn a_view_tells_nothing_of_another_in_any_step() {
    let most: u64 = std::env::var("LOG_CASES").map_or(12, |cases| cases.parse().unwrap());
    let mut hidden_steps = 0;
    for seed in 0..most {
        let mut chance = Chance(seed);
        let mut two = Two::new();
        two.world.both.stores.truncate(1);
        let ada = two.world.ada.clone();
        let side = two.side.clone();
        let mut things = vec![two.plan.clone(), two.hidden.clone()];
        let mut said: Vec<String> = vec![things[0].clone()];
        for step in 0..45 {
            let word = format!("word{step}");
            let datums = match chance.below(11) {
                0 | 1 => {
                    things.push(two.world.thing(&word, &[]));
                    continue;
                }
                2 => {
                    json!([{ "content": word, "connects": { "subject": chance.some(&things, 1), "field": "dna:text" } }])
                }
                3 => json!([{ "connects": {
                    "subject": chance.some(&things, 1), "field": "dna:text", "value": chance.some(&things, 1),
                } }]),
                4 => json!([{ "connects": { "removes": chance.some(&said, 3) } }]),
                5 | 6 => {
                    json!([{ "connects": { "member": chance.some(&things, 3), "set": chance.some(&things, 2) } }])
                }
                7 => json!([{ "key": "text", "content": word },
                    { "connects": { "alias": "#text", "of": chance.some(&things, 1) } }]),
                8 => json!([{ "content": word, "connects": {
                    "subject": chance.some(&things, 1), "field": "dna:text", "replaces": chance.some(&said, 1),
                } }]),
                9 => json!([{ "connects": { "duplicate": chance.some(&things, 1), "of": chance.some(&things, 1) } }]),
                _ => {
                    let part = ["include", "exclude"][chance.below(2)];
                    let change = json!({ "do": "change-view", "view": side, "by": ada, part: chance.some(&things, 2) });
                    let _ = two.world.both.try_ask(&change);
                    continue;
                }
            };
            let made = json!({ "do": "capture", "by": ada, "view": two.world.view, "datums": datums });
            // Some of these are refused, such as what replaces a thing by a fact.
            if let Ok(made) = two.world.both.try_ask(&made) {
                said.extend(made["ids"].as_array().unwrap().iter().map(text));
            }
        }
        let here = json!({ "do": "log", "asked": { "view": side }, "part": { "most": 1000 } });
        let answer = two.world.ask(here);
        hidden_steps += answer["not_in_view"].as_u64().unwrap();
        let all = two.world.ask(json!({ "do": "recent", "most": 1000 }));
        let mut datums: Vec<Value> = vec![];
        for change in all["changes"].as_array().unwrap() {
            datums.extend(change["datums"].as_array().unwrap().iter().cloned());
        }
        let ids: Vec<&Value> = datums.iter().map(|one| &one["id"]).collect();
        let asked = two.world.ask(json!({ "do": "get", "ids": ids, "view": side }));
        let outside = &asked["not_in_view"];
        let is_out = |id: &Value| outside.as_array().is_some_and(|all| all.contains(id));
        // What the view has, what a saying there names in a role that is no key, and who recorded it (store#K66).
        let (mut may, mut may_not) = (vec![ada.clone(), side.clone()], vec![]);
        for datum in &datums {
            match is_out(&datum["id"]) {
                true => strings(&json!([datum["id"], datum["content"]]), &mut may_not),
                false => {
                    let open = json!([
                        datum["id"],
                        datum["content"],
                        datum["connects"]["value"],
                        datum["connects"]["includes"],
                        datum["connects"]["excludes"],
                        datum["connects"]["alias"]
                    ]);
                    strings(&open, &mut may);
                }
            }
        }
        // The texts of what may be named: its name.
        let named: Vec<Value> = datums
            .iter()
            .filter(|one| one["connects"]["field"][0] == "dna:name" || one["content"].is_string())
            .filter(|one| {
                let of = &one["connects"]["subject"][0];
                may.iter().any(|id| *of == **id || one["id"] == **id)
            })
            .map(|one| one["content"].clone())
            .collect();
        named.iter().for_each(|one| strings(one, &mut may));
        assert!(ids.len() > 30, "{}", ids.len());
        for step in answer["steps"].as_array().unwrap() {
            let mut told = vec![];
            strings(
                &json!([step["about"], step["field"], step["value"], step["was"]]),
                &mut told,
            );
            for one in told {
                assert!(
                    may.contains(&one) || !may_not.contains(&one),
                    "seed {seed}: {one} in {step}"
                );
            }
        }
        for (id, name) in answer["names"].as_object().unwrap() {
            assert!(may.contains(id) || !may_not.contains(id), "seed {seed}: {id} is {name}");
        }
    }
    assert!(hidden_steps > most * 10, "{hidden_steps}");
}
