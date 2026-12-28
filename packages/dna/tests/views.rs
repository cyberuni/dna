//! Whether a view is there, what it includes by its last word, and whom a text names, against a plain version made from
//! the words of the spec (ask#R1147, capture#R1136, R1141, store#R25, R30, R31, R1198, forget#R1162).
//!
//! `VIEW_WORLDS=5000` tries more random histories than a test run does.

use dna::{api, memory::Memory, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const START: i64 = 1_800_000_000_000_000;

/// A small generator, so that a failure can be repeated by its seed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }

    fn one<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.roll(of.len())].clone()
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn texts(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(text).collect()
}

struct Removal {
    id: String,
    /// The view, or another removal.
    of: String,
}

/// What the words of the spec say of one view.
struct View {
    id: String,
    name: String,
    /// The last word on each datum: included, or taken out.
    words: BTreeMap<String, bool>,
    /// Whom something that was recorded in the view is about.
    said_of: BTreeSet<String>,
    removals: Vec<Removal>,
    /// Those of the removals that are records of an erasure, which nothing takes back.
    erasures: Vec<String>,
}

impl View {
    fn new(name: &str, id: &Value) -> Self {
        View {
            id: text(id),
            name: name.into(),
            words: BTreeMap::new(),
            said_of: BTreeSet::new(),
            removals: vec![],
            erasures: vec![],
        }
    }

    fn told(&self, includes: bool) -> BTreeSet<String> {
        let of = self.words.iter().filter(|(_, word)| **word == includes);
        of.map(|(id, _)| id.clone()).collect()
    }

    /// Who is in it: whoever it includes, and whom something in it is about unless it took them out.
    fn has(&self, id: &str) -> bool {
        self.words.get(id).copied().unwrap_or(self.said_of.contains(id))
    }

    /// The removals that somebody can ask to remove.
    fn own_removals(&self) -> Vec<String> {
        let ids = self.removals.iter().map(|one| one.id.clone());
        ids.filter(|id| !self.erasures.contains(id)).collect()
    }

    fn removed_by<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Removal> + 'a {
        let of_it = self.removals.iter().filter(move |one| one.of == id);
        of_it.filter(|one| !self.is_removed(&one.id))
    }

    fn is_removed(&self, id: &str) -> bool {
        self.removed_by(id).next().is_some()
    }

    fn is_there(&self) -> bool {
        !self.is_removed(&self.id)
    }

    fn remove(&mut self, id: &Value, of: String) {
        self.removals.push(Removal { id: text(id), of });
    }
}

struct World {
    store: Box<dyn Store>,
    now: i64,
    views: Vec<View>,
    /// Each person with their name.
    people: Vec<(String, String)>,
    /// A text, and whom it stands for.
    aliases: Vec<(String, String)>,
}

const TEXTS: [&str; 6] = ["ada", "bob", "cy", "boss", "Boss", "nurse"];

impl World {
    /// The view that always stays: the first one that is there (capture#R1141).
    fn lasting(&self) -> usize {
        self.views.iter().position(View::is_there).expect("one always stays")
    }

    /// Whether the view that always stays would be gone after one more removal.
    fn would_go(&mut self, at: usize, of: &str) -> bool {
        let lasting = self.lasting();
        self.views[at].remove(&json!("tried"), of.into());
        let is_there = self.views[lasting].is_there();
        self.views[at].removals.pop();
        !is_there
    }

    fn told(&self, request: &Value) -> Value {
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        api::read(&*self.store, &read, self.now).unwrap_or_else(|why| panic!("{request}: {why:?}"))
    }

    fn change(&mut self, request: &Value) -> Result<Value, api::Failure> {
        self.now += 1_000_000;
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        api::run(&mut *self.store, &read, self.now)
    }

    fn done(&mut self, request: &Value) -> Value {
        self.change(request).unwrap_or_else(|why| panic!("{request}: {why:?}"))
    }

    fn new(store: Box<dyn Store>) -> Self {
        let mut world = World {
            store,
            now: START,
            views: vec![],
            people: vec![],
            aliases: vec![],
        };
        let mut by = json!("ada");
        for name in ["main", "work", "home"] {
            let include = match world.people.is_empty() {
                true => json!(["ada"]),
                false => json!([by]),
            };
            let made = world.done(&json!({ "do": "new-view", "name": name, "by": by, "include": include }));
            if world.people.is_empty() {
                let two = json!([{ "content": "bob" }, { "content": "cy" }]);
                let two = world.done(&json!({ "do": "capture", "by": made["by"], "view": name, "datums": two }))["ids"]
                    .clone();
                world.done(&json!({ "do": "change-view", "view": name, "by": made["by"], "include": two }));
            }
            let mut view = View::new(name, &made["view"]);
            let shown = world.told(&json!({ "do": "view", "view": view.id }));
            for one in shown["includes"].as_array().unwrap() {
                view.words.insert(text(&one["datum"]), true);
            }
            if world.people.is_empty() {
                let all: Vec<&String> = view.words.keys().collect();
                let all = world.told(&json!({ "do": "get", "ids": all }));
                for one in all["datums"].as_array().unwrap() {
                    world.people.push((text(&one["id"]), text(&one["content"])));
                    view.said_of.insert(text(&one["id"]));
                }
                assert_eq!(world.people.len(), 3, "{all}");
                by = made["by"].clone();
                assert_eq!(world.people[0].0, by, "the author is the one included by the same name");
            }
            world.views.push(view);
        }
        world
    }

    /// Those whom a text names (store#R31): in the view first, then in the whole store, and only when nothing has the
    /// text exactly so in any case.
    fn named(&self, view: Option<&View>, said: &str, any_case: bool) -> BTreeSet<String> {
        let find = |fits: &dyn Fn(&str) -> bool| -> BTreeSet<String> {
            let named = self.people.iter().filter(|(_, name)| fits(name)).map(|(id, _)| id);
            let aliased = self.aliases.iter().filter(|(alias, _)| fits(alias)).map(|(_, of)| of);
            let all: BTreeSet<String> = named.chain(aliased).cloned().collect();
            let inside: BTreeSet<String> = all
                .iter()
                .filter(|id| view.is_some_and(|view| view.has(id)))
                .cloned()
                .collect();
            if inside.is_empty() {
                all
            } else {
                inside
            }
        };
        let exact = find(&|name| name == said);
        match exact.is_empty() && any_case {
            true => find(&|name| name.eq_ignore_ascii_case(said)),
            false => exact,
        }
    }

    /// Something at random, and what it was.
    fn step(&mut self, dice: &mut Dice) -> String {
        let at = dice.roll(self.views.len());
        let by = dice.roll(self.people.len());
        let by = self.people[by].0.clone();
        let view = self.views[at].id.clone();
        match dice.roll(12) {
            // Through the request that removes, which refuses.
            0..=3 => {
                let mut of = vec![view.clone()];
                of.extend(self.views[at].own_removals());
                let of = dice.one(&of);
                let ask = json!({ "do": "remove", "datum": of, "by": by });
                let was_removed = self.views[at].is_removed(&of);
                let stays = self.would_go(at, &of);
                let is_erased = !self.views[at].erasures.is_empty();
                let told = self.change(&ask);
                let context = format!("{ask}: {told:?}");
                let is_refused = told.as_ref().is_err_and(|why| why.cause == "view-stays");
                assert_eq!(stays, is_refused, "R1141: {context}");
                match told {
                    Ok(told) => {
                        assert!(!was_removed, "R1136: {context}");
                        self.views[at].remove(&told["removal"], of);
                    }
                    Err(why) => {
                        let is_said = match why.cause {
                            "view-stays" => stays,
                            "already-removed" => was_removed,
                            "erased" => is_erased,
                            _ => false,
                        };
                        assert!(is_said, "R1136: {context}");
                    }
                }
                context
            }
            // A removal that a program captured itself, in whichever view.
            4 => {
                let Some(last) = self.views[at].own_removals().pop() else {
                    return String::new();
                };
                let of = dice.one(&[view, last]);
                let used = dice.roll(self.views.len());
                let ask = json!({ "do": "capture", "by": by, "view": self.views[used].id,
                    "datums": [{ "connects": { "removes": of } }] });
                let stays = self.would_go(at, &of);
                let told = self.change(&ask);
                let is_refused = told.as_ref().is_err_and(|why| why.cause == "view-stays");
                assert_eq!(stays, is_refused, "R1141: {ask}: {told:?}");
                if let Ok(told) = &told {
                    self.views[at].remove(&told["ids"][0], of);
                }
                format!("{ask}: {told:?}")
            }
            // An erasure of the whole view removes it for good, whoever asks.
            5 if dice.roll(4) == 0 => {
                let ask = json!({ "do": "erase", "by": by, "datums": [view], "what": "whole" });
                let stays = self.lasting() == at;
                let told = self.change(&ask);
                let is_refused = told.as_ref().is_err_and(|why| why.cause == "view-stays");
                assert_eq!(stays, is_refused, "forget#R1166: {ask}: {told:?}");
                // One that was erased before has the record already.
                if let Some(record) = told.as_ref().ok().and_then(|told| told["record"].as_str()) {
                    self.views[at].erasures.push(record.into());
                    self.views[at].remove(&json!(record), view);
                }
                format!("{ask}: {told:?}")
            }
            5 | 6 => {
                let who = dice.roll(self.people.len());
                let who = self.people[who].0.clone();
                let ask = json!({ "do": "change-view", "view": view, "by": by, "exclude": [who] });
                let told = self.change(&ask);
                if told.is_ok() {
                    self.views[at].words.insert(who, false);
                }
                format!("{ask}: {told:?}")
            }
            7 | 8 => {
                let said = dice.one(&TEXTS);
                let any_case = dice.roll(2) == 0;
                let ask =
                    json!({ "do": "change-view", "view": view, "by": by, "include": [said], "any_case": any_case });
                let named = self.named(Some(&self.views[at]), said, any_case);
                let told = self.change(&ask);
                let context = format!("{ask}: {told:?}, {named:?}");
                match told {
                    Ok(told) => {
                        assert_eq!(named.len(), 1, "R31, reach#R1316: {context}");
                        assert_eq!(texts(&told["included"]), Vec::from_iter(named.clone()), "{context}");
                        self.views[at].words.extend(named.into_iter().map(|id| (id, true)));
                    }
                    // No name makes a datum here, so one is recorded for the later turns.
                    Err(why) if named.is_empty() => {
                        assert_eq!(why.cause, "not-found", "reach#R1316: {context}");
                        assert_eq!(
                            serde_json::to_value(&why).unwrap()["missing"],
                            json!([said]),
                            "{context}"
                        );
                        let new = json!({ "do": "capture", "by": by, "view": view, "datums": [{ "content": said }] });
                        let new = text(&self.done(&new)["ids"][0]);
                        self.people.push((new.clone(), said.to_owned()));
                        self.views[at].said_of.insert(new);
                    }
                    Err(why) => {
                        let is_there_already = named.iter().any(|one| self.views[at].words.get(one) == Some(&true));
                        assert!(named.len() > 1 || is_there_already, "R31: {context}: {why:?}");
                        if named.len() > 1 {
                            assert_eq!(why.cause, "several-named", "{context}");
                            let why = serde_json::to_value(&why).unwrap();
                            let found: BTreeSet<_> = texts(&why["found"]).into_iter().collect();
                            assert_eq!(found, named, "{context}");
                        }
                    }
                }
                context
            }
            _ => {
                let of = dice.roll(self.people.len());
                let of = self.people[of].0.clone();
                let said = dice.one(&TEXTS);
                let ask = json!({ "do": "capture", "by": by, "view": view, "datums": [
                    { "key": "t", "content": said }, { "connects": { "alias": "#t", "of": of } },
                ] });
                self.done(&ask);
                self.views[at].said_of.insert(of.clone());
                self.aliases.push((said.into(), of));
                ask.to_string()
            }
        }
    }

    fn check(&self, context: &str) {
        let ids = |of: &Value| -> BTreeSet<String> {
            let views = of["views"].as_array().unwrap().iter();
            views.map(|one| text(&one["id"])).collect()
        };
        let there: Vec<&View> = self.views.iter().filter(|view| view.is_there()).collect();
        let expected: BTreeSet<String> = there.iter().map(|view| view.id.clone()).collect();
        assert_eq!(ids(&self.told(&json!({ "do": "views" }))), expected, "R1147: {context}");
        for view in &self.views {
            let shown = self.told(&json!({ "do": "view", "view": view.id }));
            for (part, includes) in [("includes", true), ("excludes", false)] {
                let rows = shown[part].as_array().into_iter().flatten();
                let told: BTreeSet<String> = rows.map(|one| text(&one["datum"])).collect();
                assert_eq!(told, view.told(includes), "R30: {part} of {} {context}", view.name);
            }
            let by: BTreeSet<String> = texts(&shown["removed_by"]).into_iter().collect();
            let expected: BTreeSet<String> = view.removed_by(&view.id).map(|one| one.id.clone()).collect();
            assert_eq!(by, expected, "R1147: {} {context}", view.name);
            // Every view tells the same of it.
            for other in &there {
                let state = self.told(&json!({ "do": "get", "ids": [view.id], "view": other.id }));
                let by: BTreeSet<String> = texts(&state["removed"][&view.id]).into_iter().collect();
                assert_eq!(
                    by, expected,
                    "R1147: {} in {}: {state} {context}",
                    view.name, other.name
                );
            }
        }
    }
}

fn worlds(of: u64) -> std::ops::Range<u64> {
    let most = std::env::var("VIEW_WORLDS").ok().and_then(|most| most.parse().ok());
    1..most.unwrap_or(of) + 1
}

fn check_world(seed: u64, store: Box<dyn Store>) {
    let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut world = World::new(store);
    let mut steps = vec![];
    for _ in 0..24 {
        steps.push(world.step(&mut dice));
        world.check(&format!("seed {seed}\n{}", steps.join("\n")));
    }
}

#[test]
fn a_view_is_there_whoever_removes_it_and_a_text_names_the_same_person() {
    for seed in worlds(150) {
        check_world(seed, Box::new(Memory::default()));
    }
}

#[test]
fn it_is_so_in_a_file_too() {
    for seed in worlds(150).take(10) {
        let folder = tempfile::tempdir().unwrap();
        check_world(seed, Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()));
    }
}

/// capture#R1141, forget#R1166: the first view stays, whoever asks and in whatever way.
fn check_the_first_view_stays(store: Box<dyn Store>) {
    let mut world = World::new(store);
    let (main, work, home) = (
        world.views[0].id.clone(),
        world.views[1].id.clone(),
        world.views[2].id.clone(),
    );
    let (ada, cy) = (world.people[0].0.clone(), world.people[2].0.clone());
    let refused = |world: &mut World, ask: Value| {
        let before = world.told(&json!({ "do": "recent" }));
        let why = world.change(&ask).expect_err("R1141: refused");
        assert_eq!(why.cause, "view-stays", "{ask}: {why:?}");
        let asked = if ask["do"] == "erase" { "erased" } else { "removed" };
        let said = format!("main ({main}) is a built-in view and cannot be {asked}");
        assert_eq!(why.message, said, "R1141");
        assert_eq!(world.told(&json!({ "do": "recent" })), before, "nothing is recorded");
    };
    let raw = |by: &str, view: &str, connects: Value| json!({ "do": "capture", "by": by, "view": view, "datums": [{ "connects": connects }] });
    let other = world.done(&raw(&ada, &work, json!({ "part": ada })));
    let other = text(&other["ids"][0]);
    for by in [&ada, &cy] {
        for view in [Value::Null, json!(main), json!(work)] {
            refused(
                &mut world,
                json!({ "do": "remove", "datum": main, "by": by, "view": view }),
            );
        }
        for removes in [json!(main), json!([other, main])] {
            refused(&mut world, raw(by, &work, json!({ "removes": removes })));
        }
    }
    for what in [json!("whole"), Value::Null] {
        for view in [Value::Null, json!(main), json!(work)] {
            let ask = json!({ "do": "erase", "datums": [home, main], "by": ada, "what": what, "view": view });
            refused(&mut world, ask);
        }
    }
    // The others can go, and then it is there alone.
    for view in [work, home] {
        world.done(&json!({ "do": "remove", "datum": view, "by": ada }));
    }
    let there = world.told(&json!({ "do": "views" }));
    assert_eq!(there["views"].as_array().unwrap().len(), 1, "{there}");
    assert_eq!(there["views"][0]["id"], main.as_str());
}

#[test]
fn the_first_view_stays() {
    check_the_first_view_stays(Box::new(Memory::default()));
    let folder = tempfile::tempdir().unwrap();
    let file = Sqlite::open(&folder.path().join("a.dna")).unwrap();
    check_the_first_view_stays(Box::new(file));
}

/// store#R30: a view can take out all that it includes, and then it includes nothing.
#[test]
fn a_view_can_include_nothing() {
    let mut world = World::new(Box::new(Memory::default()));
    let (ada, home) = (world.people[0].0.clone(), world.views[2].id.clone());
    world.done(&json!({ "do": "change-view", "view": home, "by": ada, "exclude": [ada] }));
    let shown = world.told(&json!({ "do": "view", "view": home }));
    assert_eq!(shown["includes"], json!([]), "{shown}");
    // It still records.
    world.done(&json!({ "do": "capture", "by": ada, "view": home, "datums": [{ "content": "a note" }] }));
}

/// store#R33: what has an end tells until when, and what ran out by it was ended by nobody.
#[test]
fn what_a_view_includes_for_a_time_ends_by_itself() {
    const DAY: i64 = 86_400_000_000;
    let day = |at: i64| dna::ask::moment::format(START + at * DAY);
    let mut store = Memory::default();
    let mut ask = |request: Value, at: i64| {
        let request: api::Request = serde_json::from_value(request).unwrap();
        api::run(&mut store, &request, START + at * DAY).unwrap()
    };
    let main = ask(json!({ "do": "new-view", "name": "main", "by": "Ada" }), 0);
    let (view, ada) = (&main["view"], &main["by"]);
    let tom = ask(
        json!({ "do": "capture", "by": ada, "view": "main", "datums": [{ "content": "Tom" }] }),
        1,
    );
    let tom = &tom["ids"][0];
    let includes = json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "key": "from", "content": day(3) }, { "key": "to", "content": day(5) },
        { "connects": { "view": view, "includes": tom, "starts_at": "#from", "ends_at": "#to" } },
    ] });
    ask(includes, 2);
    let mut shown = |at: i64| ask(json!({ "do": "view", "view": "main" }), at);
    assert_eq!(shown(2)["includes"], json!([]), "it did not start yet");
    let row = shown(4)["includes"][0].clone();
    let is = json!({ "datum": tom, "kind": "thing", "since": day(3), "by": ada, "until": day(5) });
    assert_eq!(row, is);
    let after = shown(6);
    assert_eq!(after["includes"], json!([]));
    let is = json!([{
        "datum": tom, "kind": "thing", "since": day(3), "by": ada, "until": day(5), "was": "included",
    }]);
    assert_eq!(after["before"], is, "nobody ended it");
    // What was taken out before it, is out again after it.
    let exclude = json!({ "do": "change-view", "view": "main", "exclude": [tom], "by": ada });
    ask(exclude, 7);
    let again = json!({ "do": "capture", "by": ada, "view": "main", "datums": [
        { "key": "to", "content": day(9) },
        { "connects": { "view": view, "includes": tom, "ends_at": "#to" } },
    ] });
    ask(again, 8);
    let mut shown = |at: i64| ask(json!({ "do": "view", "view": "main" }), at);
    assert_eq!(shown(8)["includes"][0]["until"], json!(day(9)));
    let after = shown(10);
    assert_eq!(
        (&after["excludes"][0]["since"], &after["excludes"][0]["by"]),
        (&json!(day(9)), ada)
    );
    assert!(after["before"][2]["ended_by"].is_null(), "{after}");
}
