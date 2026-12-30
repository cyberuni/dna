//! The requests `lists` and `change-list`, as a program writes them (ask#R1360, lists#R1368).

mod both;

use both::Both;
use dna::api;
use serde_json::{json, Value};

struct Lists {
    both: Both,
    view: String,
    ada: String,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_else(|| panic!("no text: {value}")).to_owned()
}

fn ids(rows: &Value, part: &str) -> Vec<String> {
    rows.as_array()
        .into_iter()
        .flatten()
        .map(|row| text(&row[part]))
        .collect()
}

impl Lists {
    fn new() -> Self {
        let mut both = Both::new();
        let view = both.view("main", None);
        let ada = text(&both.last()["by"]);
        Lists { both, view, ada }
    }

    fn whole(&self, mut request: Value) -> Value {
        request["do"] = "change-list".into();
        request["by"] = self.ada.as_str().into();
        if request["view"].is_null() {
            request["view"] = self.view.as_str().into();
        }
        request
    }

    fn change(&mut self, request: Value) -> Value {
        let request = self.whole(request);
        self.both.ask(request)
    }

    /// The cause, and nothing was recorded. The same request that asks only to be told is refused the same.
    fn refused(&mut self, request: Value) -> String {
        let mut request = self.whole(request);
        let cause = self.both.refused(request.clone());
        request["only_tell"] = true.into();
        assert_eq!(self.both.refused(request.clone()), cause, "R1368: {request}");
        cause
    }

    fn list(&mut self, name: &str) -> String {
        text(&self.change(json!({ "name": name }))["list"])
    }

    /// A list with new things of these names on it.
    fn with(&mut self, name: &str, items: &[&str]) -> (String, Vec<String>) {
        let list = self.list(name);
        let add: Vec<Value> = items.iter().map(|one| json!({ "new": one })).collect();
        let added = self.change(json!({ "list": list, "add": add }));
        (list, ids(&added["added"], "item"))
    }

    fn capture(&mut self, datums: Value) -> Vec<String> {
        let request = json!({ "do": "capture", "by": self.ada, "view": self.view, "datums": datums });
        let made = self.both.ask(request);
        made["ids"].as_array().unwrap().iter().map(text).collect()
    }

    /// What is on a list, in order.
    fn on(&mut self, list: &str) -> Vec<String> {
        let asked = json!({ "view": self.view });
        let answer = self.both.ask(json!({ "do": "members", "set": list, "asked": asked }));
        ids(&answer["sets"][0]["members"], "id")
    }

    fn places(&mut self, list: &str) -> Vec<Value> {
        let asked = json!({ "view": self.view });
        let answer = self.both.ask(json!({ "do": "members", "set": list, "asked": asked }));
        let places = ids(&answer["sets"][0]["members"], "membership");
        let got = self.both.ask(json!({ "do": "get", "ids": places }));
        let datums = got["datums"].as_array().unwrap().iter();
        datums.map(|one| one["content"].clone()).collect()
    }

    fn lists(&mut self, part: Value) -> Value {
        let asked = json!({ "view": self.view });
        self.both.ask(json!({ "do": "lists", "asked": asked, "part": part }))
    }
}

/// lists#{R1362, R902, R1363, R1364}, store#K86
#[test]
fn a_list_is_made_and_changed_in_one_capture_each() {
    let mut own = Lists::new();
    let made = own.change(json!({ "name": "groceries", "aliases": ["shop"] }));
    let list = text(&made["list"]);
    assert_eq!(made["name"], "groceries");
    assert_eq!(own.on(&list), [] as [&str; 0]);
    assert_eq!(ids(&own.lists(json!({}))["lists"], "id"), std::slice::from_ref(&list));
    let changed =
        own.change(json!({ "list": list, "add": [{ "new": "Milk" }, { "new": "Bread" }, { "new": "Milk" }] }));
    let added = ids(&changed["added"], "item");
    assert_eq!(added.len(), 2, "R902: {changed}");
    assert_eq!(own.on(&list), added);
    assert_eq!(own.places(&list), [Value::Null, Value::Null], "R902: no position");
    assert!(changed["added"]
        .as_array()
        .unwrap()
        .iter()
        .all(|one| one["new"] == true));

    let before = own.both.last();
    let tea = own.capture(json!([{ "key": "it" }]))[0].clone();
    let changed = own.change(json!({ "list": list, "add": [tea, tea], "remove": [added[0], added[0]] }));
    assert_eq!(changed["added"][0]["new"], false);
    assert_eq!(ids(&changed["removed"], "item"), [added[0].as_str()]);
    assert_eq!(own.on(&list), [added[1].as_str(), &tea]);
    assert_ne!(own.both.last(), before);
    // What was taken off comes back at its old place.
    let undo = json!({ "do": "remove", "datum": changed["removal"], "by": own.ada, "view": own.view });
    own.both.ask(undo);
    assert_eq!(own.on(&list), [added[0].as_str(), &added[1], &tea], "R1364");

    // Only told.
    let tell = own.whole(json!({ "list": list, "add": [{ "new": "Eggs" }], "remove": [tea], "only_tell": true }));
    let last = own.both.last();
    let told = own.both.ask(tell);
    assert_eq!(
        (&told["only_told"], &told["added"][0]["new"]),
        (&json!(true), &json!(true)),
        "{told}"
    );
    assert_eq!(told["removed"], json!([tea]));
    assert_eq!(own.both.last(), last, "R1368");
}

/// lists#{R902, R903, R905, R1362, R1365}
#[test]
fn a_change_that_cannot_be_made_is_refused_whole() {
    let mut own = Lists::new();
    let (list, on) = own.with("groceries", &["Milk", "Bread"]);
    let other = own.list("later");
    let ada = own.ada.clone();
    let foreign = "nothing/1";
    for (request, cause) in [
        (json!({}), "not-understood"),
        (json!({ "list": list }), "not-understood"),
        (json!({ "list": list, "name": "x" }), "not-understood"),
        (json!({ "name": "x", "add": [ada] }), "not-understood"),
        (
            json!({ "list": list, "aliases": ["x"], "add": [ada] }),
            "not-understood",
        ),
        (json!({ "list": list, "move": [on[0]] }), "not-understood"),
        (
            json!({ "list": list, "move": [on[0]], "add": [ada], "place": "first" }),
            "not-understood",
        ),
        (
            json!({ "list": list, "remove": [on[0]], "place": "first" }),
            "not-understood",
        ),
        (
            json!({ "list": list, "add": [on[0]], "remove": [on[0]] }),
            "not-understood",
        ),
        (
            json!({ "list": list, "add": [ada], "place": { "before": ada } }),
            "not-understood",
        ),
        (
            json!({ "list": list, "move": [on[0]], "place": { "after": on[0] } }),
            "not-understood",
        ),
        (
            json!({ "list": list, "add": [ada], "remove": [on[0]], "place": { "before": on[0] } }),
            "not-understood",
        ),
        (
            json!({ "list": other, "from": list, "add": [{ "new": "x" }] }),
            "not-understood",
        ),
        (
            json!({ "list": other, "from": list, "add": [on[0]], "remove": [ada] }),
            "not-understood",
        ),
        (json!({ "list": list, "add": [on[0], ada] }), "already-there"),
        (json!({ "list": list, "add": [{ "new": "milk" }] }), "already-there"),
        (json!({ "name": "Groceries" }), "already-there"),
        (json!({ "list": list, "remove": [on[0], ada] }), "not-a-member"),
        (
            json!({ "list": list, "add": [ada], "place": { "after": other } }),
            "not-a-member",
        ),
        (json!({ "list": other, "from": list, "add": [ada] }), "not-a-member"),
        (json!({ "list": list, "add": [{ "new": " " }] }), "not-named"),
        (json!({ "list": list, "add": [{ "new": "dna:x" }] }), "not-a-name"),
        (json!({ "list": "dna:name", "add": [ada] }), "not-a-list"),
        (json!({ "list": foreign, "add": [ada] }), "another-store"),
        (json!({ "list": list, "add": [foreign] }), "another-store"),
    ] {
        assert_eq!(own.refused(request.clone()), cause, "{request}");
    }
    assert_eq!(own.on(&list), on);
}

/// lists#R1365
#[test]
fn items_go_where_they_are_asked_to_be() {
    let mut own = Lists::new();
    let (list, on) = own.with("abc", &["a", "b", "c"]);
    let [a, b, c] = [0, 1, 2].map(|at| on[at].clone());
    let [x, y] = ["x", "y"].map(|_| own.capture(json!([{ "key": "it" }]))[0].clone());
    own.change(json!({ "list": list, "add": [x, y], "place": "first" }));
    assert_eq!(own.on(&list), [&x, &y, &a, &b, &c].map(Clone::clone));
    assert_eq!(
        own.places(&list)[2..],
        [Value::Null, Value::Null, Value::Null],
        "R1365: --first gives none to others"
    );
    own.change(json!({ "list": list, "move": [c, x], "place": { "before": b } }));
    assert_eq!(own.on(&list), [&y, &a, &c, &x, &b].map(Clone::clone));
    own.change(json!({ "list": list, "move": [y], "place": { "after": c } }));
    assert_eq!(own.on(&list), [&a, &c, &y, &x, &b].map(Clone::clone));
    own.change(json!({ "list": list, "move": [a], "place": "last" }));
    assert_eq!(own.on(&list), [&c, &y, &x, &b, &a].map(Clone::clone));
    own.change(json!({ "list": list, "move": [a], "place": { "after": c } }));
    // As often as one likes between the same two, until no number is left there.
    for round in 0..70 {
        let (one, beside) = if round % 2 == 0 { (&b, &c) } else { (&a, &c) };
        own.change(json!({ "list": list, "move": [one], "place": { "after": beside } }));
        let order = own.on(&list);
        assert_eq!((&order[0], &order[1]), (&c, one), "round {round}");
        assert_eq!(order[3..], [y.clone(), x.clone()], "round {round}");
    }
}

/// lists#R1365: numbers so large that one more is the same number.
#[test]
fn a_place_is_found_beside_very_large_numbers() {
    let mut own = Lists::new();
    let list = own.list("old");
    let far = 1_800_000_000_000_000_000_i64;
    let made = own.capture(json!([
        { "key": "a" }, { "key": "b" }, { "key": "c" },
        { "content": far, "connects": { "member": "#a", "set": list } },
        { "content": far, "connects": { "member": "#b", "set": list } },
        { "content": far + 1, "connects": { "member": "#c", "set": list } },
    ]));
    let [a, b, c] = [0, 1, 2].map(|at| made[at].clone());
    let x = own.ada.clone();
    own.change(json!({ "list": list, "add": [x], "place": { "after": a } }));
    assert_eq!(own.on(&list), [&a, &x, &b, &c].map(Clone::clone));
    own.change(json!({ "list": list, "move": [c], "place": "first" }));
    assert_eq!(own.on(&list), [&c, &a, &x, &b].map(Clone::clone));
}

/// lists#{R1364, R904}: what else a membership lists stays where it was.
#[test]
fn a_membership_that_lists_others_too_is_replaced() {
    let mut own = Lists::new();
    let (one, other) = (own.list("one"), own.list("other"));
    let made = own.capture(json!([
        { "key": "a" }, { "key": "b" },
        { "content": 7, "connects": { "member": ["#a", "#b"], "set": [one, other] } },
    ]));
    let (a, b) = (made[0].clone(), made[1].clone());
    let changed = own.change(json!({ "list": one, "remove": [a] }));
    assert!(changed["removal"].is_null(), "R1364: {changed}");
    assert_eq!(own.on(&one), std::slice::from_ref(&b));
    assert_eq!(own.on(&other), [a.clone(), b.clone()]);
    assert_eq!(own.places(&one), [json!(7)], "R904");
    let third = own.list("third");
    own.change(json!({ "list": third, "from": other, "add": [b] }));
    assert_eq!(own.on(&other), std::slice::from_ref(&a));
    assert_eq!((own.on(&third), own.on(&one)), (vec![b.clone()], vec![b]));
}

/// lists#{R1364, R1365}: the same request takes off what is at the place where another goes.
#[test]
fn what_is_taken_off_gets_no_new_place() {
    let mut own = Lists::new();
    let (list, on) = own.with("abc", &["a", "b", "c"]);
    let x = own.ada.clone();
    own.change(json!({ "list": list, "add": [x], "remove": [on[0]], "place": { "before": on[2] } }));
    assert_eq!(own.on(&list), [&on[1], &x, &on[2]].map(Clone::clone));

    // One membership lists both the one that goes and one that gets a number.
    let both = own.list("both");
    let made = own.capture(json!([
        { "key": "a" }, { "key": "b" }, { "connects": { "member": ["#a", "#b"], "set": both } },
    ]));
    let changed = own.change(json!({ "list": both, "add": [x], "remove": [made[0]], "place": { "after": made[1] } }));
    assert_eq!(own.on(&both), [&made[1], &x].map(Clone::clone));
    assert!(
        changed["removal"].is_null(),
        "R1364: a removal would not bring it back: {changed}"
    );
}

/// lists#{R903, R905}, store#R12
#[test]
fn what_the_view_does_not_show_is_on_the_list_all_the_same() {
    let mut own = Lists::new();
    let (list, on) = own.with("groceries", &["Milk"]);
    let main = std::mem::take(&mut own.view);
    let made = own
        .both
        .ask(json!({ "do": "new-view", "name": "bare", "by": own.ada, "include": [own.ada, list] }));
    own.view = text(&made["view"]);
    assert_eq!(
        own.refused(json!({ "list": list, "add": [on[0]] })),
        "already-there",
        "R903"
    );
    let changed = own.change(json!({ "list": list, "remove": [on[0]] }));
    assert!(changed["removal"].is_string(), "{changed}");
    own.view = main;
    assert_eq!(
        own.on(&list),
        [] as [&str; 0],
        "store#R12: it holds in whichever view it was recorded"
    );
}

/// lists#R902, store#K30: things that were merged are one item.
#[test]
fn of_merged_things_one_is_on_the_list() {
    let mut own = Lists::new();
    let (list, on) = own.with("groceries", &["Milk", "Bread"]);
    let cream = own.capture(json!([{ "key": "it" }]))[0].clone();
    own.capture(json!([{ "connects": { "duplicate": on[0], "of": cream } }]));
    assert_eq!(own.refused(json!({ "list": list, "add": [cream] })), "already-there");
    assert_eq!(
        own.refused(json!({ "list": list, "add": [cream], "remove": [on[0]] })),
        "not-understood"
    );
    let later = own.list("later");
    let moved = own.change(json!({ "list": later, "from": list, "add": [cream, on[0]] }));
    assert_eq!(moved["moved"].as_array().unwrap().len(), 1, "{moved}");
    assert_eq!(own.on(&list), [on[1].as_str()]);
    assert_eq!(own.on(&later), std::slice::from_ref(&cream));
    own.change(json!({ "list": later, "remove": [on[0]] }));
    assert_eq!(own.on(&later), [] as [&str; 0]);
}

/// store#K86, ask#R1360: a list of an older DNA stays one when the last item leaves it.
#[test]
fn a_list_that_nobody_said_to_be_one_stays_one_when_it_is_empty() {
    let mut own = Lists::new();
    let made = own.capture(json!([
        { "key": "one" }, { "key": "two" }, { "key": "a" }, { "key": "b" },
        { "connects": { "member": "#a", "set": "#one" } }, { "connects": { "member": "#b", "set": "#two" } },
    ]));
    let new = own.list("new");
    own.change(json!({ "list": new, "from": made[0], "add": [made[2]] }));
    own.change(json!({ "list": made[1], "remove": [made[3]] }));
    assert_eq!(
        ids(&own.lists(json!({}))["lists"], "id"),
        [&new, &made[1], &made[0]].map(Clone::clone),
        "the one recorded last first"
    );
}

/// ask#R1360
#[test]
fn the_lists_are_given_in_parts() {
    let mut own = Lists::new();
    let mut all: Vec<String> = (0..5).map(|at| own.list(&format!("l{at}"))).collect();
    let on = json!([{ "new": "x" }, { "new": "y" }]);
    own.change(json!({ "list": all[1], "add": on }));
    all.reverse();
    let whole = own.lists(json!({}));
    assert_eq!(ids(&whole["lists"], "id"), all);
    assert_eq!(
        (&whole["lists"][3]["items"], &whole["lists"][3]["counted_all"]),
        (&json!(2), &json!(true))
    );
    // The place where a part ended is a text of each store, so each is asked alone.
    for store in &mut own.both.stores {
        let mark = store.marks().unwrap()[0].1.clone();
        for from_the_end in [false, true] {
            let mut from = if from_the_end { json!("last") } else { Value::Null };
            let mut found = vec![];
            for left in [3, 1, 0] {
                let asked = json!({ "view": own.view.replace('~', &mark) });
                let ask = json!({ "do": "lists", "asked": asked, "part": { "most": 2, "from": from } });
                let part = api::run(&mut **store, &serde_json::from_value(ask).unwrap(), both::NOW).unwrap();
                found.extend(ids(&part["lists"], "id"));
                assert_eq!(part["more"], left > 0, "{part}");
                from = part["next"].clone();
                assert_eq!(from.is_string(), left > 0, "{part}");
            }
            let mut wanted: Vec<String> = all.iter().map(|one| one.replace('~', &mark)).collect();
            if from_the_end {
                wanted.reverse();
            }
            assert_eq!(found, wanted, "{from_the_end}");
        }
    }
    // A typing can name several, and one that is taken back makes no list.
    let made = own
        .capture(json!([{ "key": "a" }, { "key": "b" }, { "connects": { "typed": ["#a", "#b"], "type": "dna:set" } }]));
    let both = [made[1].clone(), made[0].clone()];
    assert_eq!(ids(&own.lists(json!({}))["lists"], "id")[..2], both);
    own.capture(json!([{ "connects": { "withdraws": made[2] } }]));
    assert_eq!(ids(&own.lists(json!({}))["lists"], "id"), all);
}

impl Lists {
    /// A second view, in which these are included, and which the requests name from now on. Gives the first one.
    fn second_view(&mut self, name: &str, include: &[&String]) -> String {
        let made = self
            .both
            .ask(json!({ "do": "new-view", "name": name, "by": self.ada, "include": include }));
        std::mem::replace(&mut self.view, text(&made["view"]))
    }

    /// The datum that puts an item on a list, as the view shows it.
    fn place_of(&mut self, list: &str, item: &str) -> Value {
        let asked = json!({ "view": self.view });
        let answer = self.both.ask(json!({ "do": "members", "set": list, "asked": asked }));
        let members = answer["sets"][0]["members"].as_array().unwrap();
        let place = &members.iter().find(|one| one["id"] == *item).unwrap()["membership"];
        self.both.ask(json!({ "do": "get", "ids": [place] }))["datums"][0].clone()
    }
}

/// lists#R1365: a place beside what the view does not show is refused, and brings nothing into the view.
#[test]
fn nothing_goes_beside_what_the_view_does_not_show() {
    let mut own = Lists::new();
    let (list, on) = own.with("shared", &["a", "b"]);
    let main = own.second_view("other", &[&list]);
    let made = own.change(json!({ "list": list, "add": [{ "new": "hidden" }] }));
    let hidden = ids(&made["added"], "item").remove(0);
    own.view = main;
    let ada = own.ada.clone();
    for beside in ["before", "after"] {
        for what in [json!({ "add": [ada] }), json!({ "move": [on[0]] })] {
            let mut request = json!({ "list": list, "place": { beside: hidden } });
            for (name, value) in what.as_object().unwrap() {
                request[name] = value.clone();
            }
            assert_eq!(own.refused(request.clone()), "not-a-member", "R1365: {request}");
        }
    }
    let got = own.both.ask(json!({ "do": "get", "ids": [hidden], "view": own.view }));
    assert_eq!(got["not_in_view"], json!([hidden]));
}

/// lists#R904: what is listed again is in the view in use then, and the answer says so.
#[test]
fn what_comes_into_the_view_by_being_listed_again_is_told() {
    let mut own = Lists::new();
    let one = own.list("one");
    let a = own.capture(json!([{ "key": "a" }]))[0].clone();
    let main = own.second_view("other", &[]);
    let made = own.capture(json!([
        { "key": "two" }, { "key": "secret" },
        { "connects": { "member": [a, "#secret"], "set": [one, "#two"] } },
    ]));
    own.view = main;
    let [two, secret] = [0, 1].map(|at| made[at].clone());
    // The view has not the other list, so it does not see that the item is on this one, which it is all the same (R905).
    assert_eq!(own.on(&one), [] as [&str; 0]);
    let changed = own.change(json!({ "list": one, "remove": [a] }));
    assert_eq!(changed["now_in_view"], json!([two, secret]), "R904: {changed}");
    assert_eq!(own.on(&one), std::slice::from_ref(&secret));
    let again = own.change(json!({ "list": one, "remove": [secret] }));
    assert!(again["now_in_view"].is_null(), "{again}");
}

/// lists#R1364
#[test]
fn it_is_told_when_the_undo_puts_something_elsewhere() {
    let mut own = Lists::new();
    let (list, on) = own.with("abc", &["a", "b", "c", "d"]);
    let ada = own.ada.clone();
    let changed = own.change(json!({ "list": list, "add": [ada], "remove": [on[0]], "place": { "after": on[2] } }));
    assert_eq!(changed["comes_back_elsewhere"], true, "{changed}");
    own.both
        .ask(json!({ "do": "remove", "datum": changed["removal"], "by": ada, "view": own.view }));
    let order = [&on[1], &on[2], &ada, &on[0], &on[3]].map(Clone::clone);
    assert_eq!(own.on(&list), order);
    let changed = own.change(json!({ "list": list, "remove": [on[3]] }));
    assert!(changed["comes_back_elsewhere"].is_null(), "{changed}");
}

/// lists#{R904, R1365}: whatever a place says stays, for what is listed again, gets a number, or goes to another place.
#[test]
fn a_place_keeps_all_that_it_says() {
    let mut own = Lists::new();
    let list = own.list("list");
    let made = own.capture(json!([
        { "key": "why" }, { "key": "a" }, { "key": "b" }, { "key": "c" },
        { "key": "far", "content": "2200-01-01" },
        { "content": 3, "connects": {
            "member": ["#a", "#b"], "set": list, "starts_at": "#recording", "ends_at": "#far", "derived_from": "#why",
        } },
        { "connects": { "member": "#c", "set": list, "starts_at": "#recording", "derived_from": "#why" } },
    ]));
    let [why, a, b, c, far] = [0, 1, 2, 3, 4].map(|at| made[at].clone());
    let start = own.place_of(&list, &c)["connects"]["starts_at"].clone();
    own.change(json!({ "list": list, "remove": [a] }));
    let place = own.place_of(&list, &b);
    assert_eq!(place["content"], 3, "R904: {place}");
    for (role, held) in [
        ("starts_at", start.clone()),
        ("ends_at", json!([far])),
        ("derived_from", json!([why])),
        ("member", json!([b])),
        ("set", json!([list])),
    ] {
        assert_eq!(place["connects"][role], held, "R904: {role} of {place}");
    }
    // One that gets a number, so that another can go behind it.
    let ada = own.ada.clone();
    own.change(json!({ "list": list, "add": [ada], "place": { "after": c } }));
    let place = own.place_of(&list, &c);
    assert!(place["content"].is_number(), "R1365: {place}");
    assert_eq!(place["connects"]["starts_at"], start, "R1365: {place}");
    assert_eq!(place["connects"]["derived_from"], json!([why]), "R1365: {place}");

    // Of two places of one item, the one that is shown is the one that moves.
    let made = own.capture(json!([
        { "key": "x" }, { "key": "other" },
        { "connects": { "member": "#x", "set": list, "derived_from": "#other" } },
        { "content": 1, "connects": { "member": "#x", "set": list, "derived_from": why } },
    ]));
    own.change(json!({ "list": list, "move": [made[0]], "place": "last" }));
    let place = own.place_of(&list, &made[0]);
    assert_eq!(place["connects"]["derived_from"], json!([why]), "R1365: {place}");
}

/// lists#R1365, ask#R1360
#[test]
fn a_very_long_list_is_counted_and_numbered_only_so_far() {
    let mut own = Lists::new();
    own.both.stores.truncate(1);
    let list = own.list("long");
    let mut datums: Vec<Value> = (0..1001).map(|at| json!({ "key": format!("k{at}") })).collect();
    let all: Vec<String> = (0..1001).map(|at| format!("#k{at}")).collect();
    datums.push(json!({ "connects": { "member": all, "set": list } }));
    let made = own.capture(datums.into());
    let ada = own.ada.clone();
    let after = |at: usize| json!({ "list": list, "add": [ada], "place": { "after": made[at] } });
    let row = own.lists(json!({}))["lists"][0].clone();
    assert_eq!(
        (&row["items"], &row["counted_all"]),
        (&json!(1000), &json!(false)),
        "R1360: {row}"
    );
    let asked = json!({ "view": own.view });
    let part = json!({ "do": "members", "set": list, "asked": asked, "part": { "most": 2 }, "count": true });
    assert_eq!(own.both.ask(part)["sets"][0]["count"], 1001, "R1360: of one membership");
    assert_eq!(own.refused(after(999)), "too-many-to-number", "R1365");
    let tell = own.whole(json!({ "list": list, "add": [ada], "place": { "after": made[998] }, "only_tell": true }));
    assert_eq!(own.both.ask(tell)["only_told"], true, "R1365: 1,000 are given");

    // A number that is as large as there can be has none after it.
    let list = own.list("far");
    let made =
        own.capture(json!([{ "key": "a" }, { "content": f64::MAX, "connects": { "member": "#a", "set": list } }]));
    let request = json!({ "list": list, "add": [own.ada], "place": { "after": made[0] } });
    assert_eq!(own.refused(request), "too-many-to-number", "R1365");
}

/// ask#R1360
#[test]
fn a_list_that_is_corrected_or_merged_into_another_is_not_given() {
    let mut own = Lists::new();
    let [one, two, three] = ["one", "two", "three"].map(|name| own.list(name));
    own.capture(json!([{ "connects": { "withdraws": one } }]));
    assert_eq!(ids(&own.lists(json!({}))["lists"], "id"), [three.as_str(), &two]);
    own.capture(json!([{ "connects": { "duplicate": three, "of": two } }]));
    assert_eq!(ids(&own.lists(json!({}))["lists"], "id"), [two]);
}

/// store#K86: that something is a list is said once, whichever view a change is made in.
#[test]
fn that_it_is_a_list_is_said_once() {
    let mut own = Lists::new();
    let list = own.list("list");
    own.second_view("other", &[]);
    let changed = own.change(json!({ "list": list, "add": [own.ada] }));
    assert_eq!(changed["ids"].as_array().unwrap().len(), 1, "{changed}");
}

/// ask#R1360: what is on a list that was merged with another is told beside it, and never shown as on it.
#[test]
fn what_is_on_a_merged_list_is_told_beside_the_other() {
    let mut own = Lists::new();
    let ((one, on), (two, others)) = (own.with("one", &["a", "b"]), own.with("two", &["c", "d", "e"]));
    own.change(json!({ "list": two, "add": [on[0]] }));
    let of = |own: &mut Lists, list: &str| {
        let asked = json!({ "view": own.view });
        own.both.ask(json!({ "do": "members", "set": list, "asked": asked }))["merged"].clone()
    };
    assert!(of(&mut own, &one).is_null());
    own.capture(json!([{ "connects": { "duplicate": two, "of": one } }]));
    assert_eq!(of(&mut own, &one), json!([{ "id": two, "items": 3 }]));
    assert_eq!(of(&mut own, &two), json!([{ "id": one, "items": 1 }]));
    let row = own.lists(json!({}))["lists"][0].clone();
    assert_eq!((&row["id"], &row["items"]), (&json!(one), &json!(2)));
    assert_eq!(row["merged"], json!([{ "id": two, "items": 3 }]));
    // Only what the view shows is counted.
    let main = own.second_view("side", &[&one]);
    own.change(json!({ "list": two, "add": [{ "new": "hidden" }] }));
    own.view = main;
    assert_eq!(of(&mut own, &one)[0]["items"], 3);
    own.change(json!({ "list": two, "remove": others }));
    assert!(of(&mut own, &one).is_null(), "nothing is there that is not on this one");
}

impl Lists {
    fn is_seen(&mut self, id: &str) -> bool {
        let view = self.view.clone();
        self.both.ask(json!({ "do": "get", "ids": [id], "view": view }))["not_in_view"].is_null()
    }

    fn remove(&mut self, datum: &Value) {
        let request = json!({ "do": "remove", "datum": datum, "by": self.ada, "view": self.view });
        self.both.ask(request);
    }
}

/// lists#R1365: also when the request names something that was removed, which asks for what the view had once.
#[test]
fn naming_what_was_removed_shows_nothing_that_the_view_does_not() {
    for adds_it in [false, true] {
        let mut own = Lists::new();
        let ((list, on), other) = (own.with("L", &["u1"]), own.list("K"));
        let main = own.second_view("w2", &[&list]);
        let made = own.change(json!({ "list": list, "add": [{ "new": "hid" }] }));
        let hidden = ids(&made["added"], "item").remove(0);
        own.view = main;
        let on_too = ids(
            &own.change(json!({ "list": list, "add": [{ "new": "u2" }, { "new": "old" }] }))["added"],
            "item",
        );
        // The view had it once, and has it no more.
        let put = own.change(json!({ "list": other, "add": [hidden] }));
        own.remove(&put["added"][0]["membership"]);
        assert!(!own.is_seen(&hidden));
        let gone = &on_too[1];
        if adds_it {
            own.change(json!({ "list": list, "remove": [gone] }));
        }
        own.remove(&json!(gone));
        let change = |place: Value| match adds_it {
            true => json!({ "list": list, "add": [gone], "place": place }),
            false => json!({ "list": list, "add": [{ "new": "n" }], "remove": [gone], "place": place }),
        };
        assert_eq!(own.refused(change(json!({ "after": hidden }))), "not-a-member", "R1365");
        let changed = own.change(change(json!({ "before": on_too[0] })));
        assert!(changed["now_in_view"].is_null(), "R1365: {changed}");
        assert!(!own.is_seen(&hidden), "R1365: {changed}");
        let shown = own.on(&list);
        assert_eq!((&shown[0], shown.last().unwrap()), (&on[0], &on_too[0]), "{shown:?}");
    }
}

/// lists#R904: also what the view had once, when the request names something that was removed.
#[test]
fn what_the_view_had_once_is_told_when_it_comes_back() {
    let mut own = Lists::new();
    let (list, other) = (own.list("L"), own.list("K"));
    let a = own.capture(json!([{ "key": "a" }]))[0].clone();
    let main = own.second_view("side", &[&list, &a]);
    let made = own.capture(json!([{ "key": "hid" }, { "connects": { "member": [a, "#hid"], "set": list } }]));
    let hidden = made[0].clone();
    own.view = main;
    let put = own.change(json!({ "list": other, "add": [hidden] }));
    own.remove(&put["added"][0]["membership"]);
    own.remove(&json!(a));
    assert!(!own.is_seen(&hidden));
    let changed = own.change(json!({ "list": list, "remove": [a] }));
    assert_eq!(changed["now_in_view"], json!([hidden]), "R904: {changed}");
    assert!(own.is_seen(&hidden));
}

/// lists#R1365: also when the list itself was removed.
#[test]
fn a_removed_list_shows_nothing_that_the_view_does_not() {
    let mut own = Lists::new();
    let ((list, on), other) = (own.with("L", &["u1"]), own.list("K"));
    let main = own.second_view("w2", &[&list]);
    let made = own.change(json!({ "list": list, "add": [{ "new": "hid" }] }));
    let hidden = ids(&made["added"], "item").remove(0);
    own.view = main;
    let added = own.change(json!({ "list": list, "add": [{ "new": "u2" }] }));
    let last = ids(&added["added"], "item").remove(0);
    let put = own.change(json!({ "list": other, "add": [hidden] }));
    own.remove(&put["added"][0]["membership"]);
    own.remove(&json!(list));
    let change = |place: Value| json!({ "list": list, "add": [{ "new": "n" }], "place": place });
    assert_eq!(own.refused(change(json!({ "after": hidden }))), "not-a-member", "R1365");
    let changed = own.change(change(json!({ "before": last })));
    assert!(!own.is_seen(&hidden), "R1365: {changed}");
    let both = [own.place_of(&list, &on[0]), own.place_of(&list, &last)];
    assert!(both.iter().all(|place| place["content"].is_number()), "R1365: {both:?}");
}

/// lists#{R904, R1365}: whatever a change names, nothing comes into the view untold.
#[test]
fn nothing_comes_into_the_view_untold_whatever_is_named() {
    for start in 1..=15u64 {
        let mut state = start.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut below = |most: usize| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            usize::try_from(state % most as u64).unwrap()
        };
        let mut own = Lists::new();
        let (list, mut all) = own.with("L", &["a", "b", "c"]);
        let other = own.list("K");
        let main = own.view.clone();
        own.second_view("side", &[&list, &other]);
        let side = own.view.clone();
        for step in 0..14 {
            own.view = if below(3) == 0 { side.clone() } else { main.clone() };
            let on = if below(3) == 0 { &other } else { &list };
            let one = all[below(all.len())].clone();
            let anchor = all[below(all.len())].clone();
            let place = [
                json!("first"),
                json!({ "before": anchor }),
                json!({ "after": anchor }),
                Value::Null,
            ][below(4)]
            .clone();
            let new = json!({ "new": format!("n{step}") });
            let request = match below(7) {
                0 => json!({ "list": on, "remove": [one] }),
                1 => json!({ "list": on, "add": [one], "place": place }),
                2 => json!({ "list": on, "add": [new], "remove": [one], "place": place }),
                3 => json!({ "list": on, "move": [one], "place": place }),
                4 => {
                    // One membership of several, which a change takes apart.
                    let place =
                        json!({ "content": below(4), "connects": { "member": [one, anchor], "set": [list, other] } });
                    own.capture(json!([place]));
                    continue;
                }
                5 => {
                    // It can be removed already.
                    let gone = if below(4) == 0 { on } else { &one };
                    let request = json!({ "do": "remove", "datum": gone, "by": own.ada, "view": own.view });
                    let _ = own.both.try_ask(&request);
                    continue;
                }
                _ => json!({ "list": on, "add": [new], "place": place }),
            };
            let unseen: Vec<String> = all.iter().filter(|id| !own.is_seen(id)).cloned().collect();
            let whole = own.whole(request.clone());
            let Ok(changed) = own.both.try_ask(&whole) else {
                continue;
            };
            for id in &unseen {
                let is_named = ["add", "remove", "move"]
                    .map(|part| &request[part])
                    .contains(&&json!([id]));
                let told = changed["now_in_view"].as_array();
                let is_told = is_named || told.is_some_and(|told| told.contains(&json!(id)));
                assert!(
                    is_told || !own.is_seen(id),
                    "{start}, {step}: {id}: {request}: {changed}"
                );
            }
            all.extend(ids(&changed["added"], "item"));
            all.sort();
            all.dedup();
        }
    }
}

/// lists#R1364: also where what is taken off has the same number as the others.
#[test]
fn it_is_told_when_equal_numbers_bring_it_back_elsewhere() {
    let mut own = Lists::new();
    let list = own.list("N");
    let datums = json!([
        { "key": "p" }, { "key": "r" }, { "key": "s" },
        { "content": 5, "connects": { "member": "#p", "set": list } },
        { "content": 5, "connects": { "member": "#r", "set": list } },
        { "content": 5, "connects": { "member": "#s", "set": list } },
    ]);
    let made = own.capture(datums);
    let ada = own.ada.clone();
    let place = json!({ "after": made[0] });
    let changed = own.change(json!({ "list": list, "remove": [made[2]], "add": [ada], "place": place }));
    assert_eq!(changed["comes_back_elsewhere"], true, "R1364: {changed}");
    own.remove(&changed["removal"]);
    assert_eq!(own.on(&list), [&made[0], &made[2], &ada, &made[1]].map(Clone::clone));
    // Another one gets the number that it had, and is recorded later.
    let list = own.list("M");
    let datums = json!([
        { "key": "p" }, { "key": "r" }, { "key": "s" },
        { "content": 5, "connects": { "member": "#p", "set": list } },
        { "content": 5, "connects": { "member": "#r", "set": list } },
        { "content": 7, "connects": { "member": "#s", "set": list } },
    ]);
    let made = own.capture(datums);
    let place = json!({ "after": made[0] });
    let changed = own.change(json!({ "list": list, "remove": [made[2]], "add": [ada], "place": place }));
    assert_eq!(own.places(&list), [5, 6, 7].map(|one| json!(one)));
    assert_eq!(changed["comes_back_elsewhere"], true, "R1364: {changed}");
    own.remove(&changed["removal"]);
    assert_eq!(own.on(&list), [&made[0], &ada, &made[2], &made[1]].map(Clone::clone));
    // What was behind all that get a number comes back behind them.
    let (list, on) = own.with("abc", &["a", "b", "c", "d"]);
    let place = json!({ "after": on[1] });
    let changed = own.change(json!({ "list": list, "remove": [on[3]], "add": [ada], "place": place }));
    assert!(changed["comes_back_elsewhere"].is_null(), "R1364: {changed}");
    own.remove(&changed["removal"]);
    assert_eq!(own.on(&list), [&on[0], &on[1], &ada, &on[2], &on[3]].map(Clone::clone));
}

/// lists#{R904, R1365}: first is before what the same change brings into the view.
#[test]
fn first_is_before_what_comes_in_with_the_same_change() {
    for has_others in [false, true] {
        let mut own = Lists::new();
        let list = own.list("L");
        let names: &[&str] = if has_others { &["u"] } else { &[] };
        let add: Vec<Value> = names.iter().map(|one| json!({ "new": one })).collect();
        if has_others {
            own.change(json!({ "list": list, "add": add }));
        }
        let a = own.capture(json!([{ "key": "a" }]))[0].clone();
        let main = own.second_view("side", &[&list, &a]);
        let made = own.capture(json!([
            { "key": "hidden" }, { "content": -3, "connects": { "member": [a, "#hidden"], "set": list } },
        ]));
        own.view = main;
        let changed = own.change(json!({ "list": list, "remove": [a], "add": [{ "new": "n" }], "place": "first" }));
        assert_eq!(changed["now_in_view"], json!([made[0]]), "R904: {changed}");
        let on = own.on(&list);
        assert_eq!(
            on[..2],
            [text(&changed["added"][0]["item"]), made[0].clone()],
            "R1365: {on:?}"
        );
    }
}

/// lists#{R904, R1365}: what comes in can have a lower place of its own on the list, also when it leaves another one.
#[test]
fn first_is_before_each_place_of_what_comes_in() {
    for is_moved in [false, true] {
        let mut own = Lists::new();
        let ((list, _), other) = (own.with("L", &["u"]), own.list("K"));
        let a = own.capture(json!([{ "key": "a" }]))[0].clone();
        let main = own.second_view("side", &[&list, &other, &a]);
        let made = own.change(json!({ "list": list, "add": [{ "new": "hid" }], "place": "first" }));
        let hidden = ids(&made["added"], "item").remove(0);
        let source = if is_moved { &other } else { &list };
        own.capture(json!([{ "connects": { "member": [a, hidden], "set": source } }]));
        own.view = main;
        let changed = own.change(match is_moved {
            true => json!({ "list": list, "from": other, "add": [a], "place": "first" }),
            false => json!({ "list": list, "remove": [a], "add": [{ "new": "n" }], "place": "first" }),
        });
        assert_eq!(changed["now_in_view"], json!([hidden]), "R904: {changed}");
        let first = match is_moved {
            true => a.clone(),
            false => text(&changed["added"][0]["item"]),
        };
        assert_eq!(own.on(&list)[..2], [first, hidden], "R1365: moved {is_moved}");
    }
}

/// lists#R1365: of an item that the view does not show, the first of its places says what the new one keeps.
#[test]
fn an_item_that_is_not_shown_moves_by_the_first_of_its_places() {
    let mut own = Lists::new();
    let list = own.list("L");
    let [why, other] = ["why", "other"].map(|_| own.capture(json!([{ "key": "it" }]))[0].clone());
    let main = own.second_view("side", &[&list, &why, &other]);
    let made = own.capture(json!([
        { "key": "x" },
        { "content": 9, "connects": { "member": "#x", "set": list, "derived_from": other } },
        { "content": 1, "connects": { "member": "#x", "set": list, "derived_from": why } },
    ]));
    own.view = main;
    assert_eq!(own.on(&list), [] as [&str; 0]);
    own.change(json!({ "list": list, "move": [made[0]], "place": "last" }));
    let place = own.place_of(&list, &made[0]);
    assert_eq!(place["connects"]["derived_from"], json!([why]), "R1365: {place}");
}

/// ask#{R1360, R1286}: the number of all counts what an answer gives, and not what is hidden, removed, or left out.
#[test]
fn the_number_of_all_is_of_what_is_given() {
    let mut own = Lists::new();
    let (list, on) = own.with("L", &["a", "b", "gone", "done", "c"]);
    let field = own.capture(json!([{ "key": "state", "content": "state" }]))[0].clone();
    own.capture(json!([{ "content": "over", "connects": { "subject": on[3], "field": field } }]));
    own.remove(&json!(on[2]));
    let main = own.second_view("side", &[&list]);
    own.change(json!({ "list": list, "add": [{ "new": "hidden" }] }));
    let side = std::mem::replace(&mut own.view, main);
    let without = json!([{ "role": "subject", "connects": [{ "role": "field", "to": field }] }]);
    let main = own.view.clone();
    // A `next` has the mark of its store in it, so one of them is asked.
    own.both.stores.truncate(1);
    let mut told = vec![];
    for (view, without) in [
        (&main, &json!([])),
        (&main, &without),
        (&side, &json!([])),
        (&side, &without),
    ] {
        // The fields of what is shown change nothing of the number.
        for (most, fields) in [(1, json!([])), (9, json!([])), (1, json!([field])), (9, json!([field]))] {
            let request = json!({
                "do": "members", "set": list, "count": true, "without": without, "part": { "most": most },
                "fields": fields, "asked": { "view": view },
            });
            let answer = own.both.ask(request)["sets"][0].clone();
            let count = answer["count"].as_u64().unwrap();
            assert_eq!(
                answer["members"].as_array().unwrap().len() as u64,
                count.min(most),
                "{answer}"
            );
            told.push((count, answer["members_outside"] == true));
        }
    }
    let expected = [(4, true), (3, true), (5, false), (4, false)];
    assert_eq!(told, expected.map(|one| [one; 4]).concat());
}
