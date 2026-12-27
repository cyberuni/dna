//! Whether a view is there, and whom a text names in the views, against a plain version made from the words of the spec
//! (ask#R1147, capture#R1136, R1137, R1141, store#R25, R30, R31).
//!
//! `VIEW_WORLDS=5000` tries more random histories than a test run does.

use dna::{api, memory::Memory, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};
use std::collections::BTreeSet;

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
    /// Whether the view included its author when it was recorded. This is set once, and never changes.
    counts: bool,
}

/// What the words of the spec say of one view.
struct View {
    id: String,
    name: String,
    includes: BTreeSet<String>,
    removals: Vec<Removal>,
    /// Those of the removals that are records of an erasure, which nothing takes back.
    erasures: Vec<String>,
}

impl View {
    /// The removals that somebody can ask to remove.
    fn own_removals(&self) -> Vec<String> {
        let ids = self.removals.iter().map(|one| one.id.clone());
        ids.filter(|id| !self.erasures.contains(id)).collect()
    }

    fn removed_by<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a Removal> + 'a {
        let of_it = self.removals.iter().filter(move |one| one.of == id && one.counts);
        of_it.filter(|one| !self.is_removed(&one.id))
    }

    fn is_removed(&self, id: &str) -> bool {
        self.removed_by(id).next().is_some()
    }

    fn is_there(&self) -> bool {
        !self.is_removed(&self.id)
    }
}

struct World {
    store: Box<dyn Store>,
    now: i64,
    /// The newest recording.
    last: String,
    views: Vec<View>,
    /// Each person with their name.
    people: Vec<(String, String)>,
    /// A text, whom it stands for, and who said so.
    aliases: Vec<(String, String, String)>,
}

const TEXTS: [&str; 6] = ["ada", "bob", "cy", "boss", "Boss", "nurse"];

impl World {
    fn told(&self, request: &Value) -> Value {
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        api::read(&*self.store, &read, self.now).unwrap_or_else(|why| panic!("{request}: {why:?}"))
    }

    fn change(&mut self, request: &Value) -> Result<Value, api::Failure> {
        self.now += 1_000_000;
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        let told = api::run(&mut *self.store, &read, self.now);
        if let Some(point) = told.as_ref().ok().and_then(|told| told["point"].as_str()) {
            self.last = point.into();
        }
        told
    }

    fn done(&mut self, request: &Value) -> Value {
        self.change(request).unwrap_or_else(|why| panic!("{request}: {why:?}"))
    }

    /// A store in which the first view was removed, as an older DNA let it be. The removal is recorded before the datum is
    /// said to be a view, because DNA now refuses it afterwards.
    fn put_removed_view(&mut self, ada: &str) {
        let capture = |world: &mut World, datums: Value| {
            let told = world.done(&json!({ "do": "capture", "by": ada, "datums": datums }));
            text(&told["ids"][0])
        };
        let view = capture(
            self,
            json!([
                { "key": "view", "content": "old" }, { "connects": { "view": "#view", "includes": ada } },
            ]),
        );
        let removal = capture(self, json!([{ "connects": { "removes": view } }]));
        capture(self, json!([{ "connects": { "typed": view, "type": "view" } }]));
        self.views.push(View {
            id: view.clone(),
            name: "old".into(),
            includes: [ada.to_owned()].into(),
            removals: vec![Removal {
                id: removal,
                of: view,
                counts: true,
            }],
            erasures: vec![],
        });
    }

    fn new(store: Box<dyn Store>, is_older: bool) -> Self {
        let mut world = World {
            store,
            now: START,
            last: String::new(),
            views: vec![],
            people: vec![],
            aliases: vec![],
        };
        let mut by = "ada".to_owned();
        if is_older {
            let told =
                world.done(&json!({ "do": "capture", "by": "#ada", "datums": [{ "key": "ada", "content": "ada" }] }));
            by = text(&told["ids"][0]);
            world.put_removed_view(&by);
        }
        let first = world.done(&json!({ "do": "new-view", "name": "main", "by": by, "include": [by, "bob", "cy"] }));
        let ada = text(&first["by"]);
        let all = world.told(&json!({ "do": "get", "ids": world.included(&first) }));
        for one in all["datums"].as_array().unwrap() {
            world.people.push((text(&one["id"]), text(&one["content"])));
        }
        assert_eq!(world.people.len(), 3, "{all}");
        world.put_view("main", &first);
        for name in ["work", "home"] {
            let include: Vec<String> = match name {
                "work" => world.people.iter().take(2).map(|one| one.0.clone()).collect(),
                _ => vec![ada.clone()],
            };
            let made = world.done(&json!({ "do": "new-view", "name": name, "by": ada, "include": include }));
            world.put_view(name, &made);
        }
        world
    }

    /// What says whom a view includes, and what corrects that, however far.
    fn parts(&self, view: &str) -> Vec<String> {
        let (mark, last) = self.last.split_once('/').unwrap();
        let ids: Vec<String> = (1..=last.parse().unwrap())
            .map(|at: u64| format!("{mark}/{at}"))
            .collect();
        let all = self.told(&json!({ "do": "get", "ids": ids }));
        let mut found: Vec<String> = vec![];
        for one in all["datums"].as_array().unwrap() {
            let connects = &one["connects"];
            let corrects = ["withdraws", "replaces"]
                .into_iter()
                .flat_map(|role| texts(&connects[role]));
            if !connects["includes"].is_null() && texts(&connects["view"]).contains(&view.to_owned())
                || corrects.into_iter().any(|one| found.contains(&one))
            {
                found.push(text(&one["id"]));
            }
        }
        found
    }

    fn included(&self, made: &Value) -> Vec<String> {
        let shown = self.told(&json!({ "do": "view", "view": made["view"] }));
        let rows = shown["includes"].as_array().unwrap();
        rows.iter().map(|one| text(&one["datum"])).collect()
    }

    fn put_view(&mut self, name: &str, made: &Value) {
        self.views.push(View {
            id: text(&made["view"]),
            name: name.into(),
            includes: self.included(made).into_iter().collect(),
            removals: vec![],
            erasures: vec![],
        });
    }

    /// Those whom a text names in some of the views: by a name or an alias of exactly this text, or else in any case.
    fn named(&self, views: &[usize], said: &str, any_case: bool) -> BTreeSet<String> {
        let find = |fits: &dyn Fn(&str) -> bool| -> BTreeSet<String> {
            let mut found = BTreeSet::new();
            for view in views.iter().map(|at| &self.views[*at]) {
                let is_in = |id: &String| view.includes.contains(id);
                let named = self.people.iter().filter(|(id, name)| is_in(id) && fits(name));
                found.extend(named.map(|(id, _)| id.clone()));
                let aliased = self
                    .aliases
                    .iter()
                    .filter(|(alias, of, by)| is_in(of) && is_in(by) && fits(alias));
                found.extend(aliased.map(|(_, of, _)| of.clone()));
            }
            found
        };
        let exact = find(&|name| name == said);
        match exact.is_empty() && any_case {
            true => find(&|name| name.eq_ignore_ascii_case(said)),
            false => exact,
        }
    }

    /// The view that always stays: the first one that is there.
    fn lasting(&self) -> usize {
        self.there()[0]
    }

    /// Whether a view would be gone after one more removal, by somebody whose word counts for it.
    fn would_go(&mut self, view: usize, at: usize, of: &str) -> bool {
        let was_there = self.views[view].is_there();
        self.views[at].removals.push(Removal {
            id: "tried".into(),
            of: of.into(),
            counts: true,
        });
        let is_there = self.views[view].is_there();
        self.views[at].removals.pop();
        was_there && !is_there
    }

    fn there(&self) -> Vec<usize> {
        (0..self.views.len()).filter(|at| self.views[*at].is_there()).collect()
    }

    /// Something at random, and what it was.
    fn step(&mut self, dice: &mut Dice) -> String {
        let at = dice.roll(self.views.len());
        let by = dice.roll(self.people.len());
        let by = self.people[by].0.clone();
        let view = self.views[at].id.clone();
        let is_in = self.views[at].includes.contains(&by);
        match dice.roll(14) {
            // Through the request that removes, which refuses.
            0..=3 => {
                let mut of = vec![view.clone()];
                of.extend(self.views[at].own_removals());
                let of = dice.one(&of);
                // A program can ask in any view by its identity, also in one that was removed.
                let used = dice.roll(self.views.len());
                let ask = json!({ "do": "remove", "datum": of, "by": by, "view": self.views[used].id });
                let was_removed = self.views[at].is_removed(&of);
                let lasting = self.lasting();
                let stays = self.would_go(lasting, at, &of);
                let leaves = self.would_go(used, at, &of);
                let told = self.change(&ask);
                let context = format!("{ask}: {told:?}");
                assert_eq!(
                    stays,
                    told.as_ref().is_err_and(|why| why.cause == "view-stays"),
                    "R1141: {context}"
                );
                match told {
                    Ok(told) => {
                        assert!(is_in && !leaves, "R1137: {context}");
                        assert!(!was_removed, "R1135: {context}");
                        self.views[at].removals.push(Removal {
                            id: text(&told["removal"]),
                            of,
                            counts: true,
                        });
                        assert!(self.views[lasting].is_there(), "R1141: {context}");
                    }
                    Err(why) => {
                        let is_said = match why.cause {
                            "view-stays" => stays,
                            "not-allowed" => !is_in,
                            "already-removed" => was_removed,
                            "erased" => of == view && !self.views[at].erasures.is_empty(),
                            "view-in-use" => leaves || of == self.views[used].id,
                            _ => false,
                        };
                        assert!(is_said, "R1137: {context}");
                    }
                }
                context
            }
            // A removal that a program captured itself counts for a view that includes its author at that point.
            4 => {
                let Some(last) = self.views[at].own_removals().pop() else {
                    return String::new();
                };
                let of = dice.one(&[view, last]);
                let lasting = self.lasting();
                let stays = self.would_go(lasting, at, &of);
                let ask = json!({ "do": "capture", "by": by, "datums": [{ "connects": { "removes": of } }] });
                let told = self.change(&ask);
                let is_refused = told.as_ref().is_err_and(|why| why.cause == "view-stays");
                assert_eq!(stays, is_refused, "R1141: {ask}: {told:?}");
                if let Ok(told) = &told {
                    self.views[at].removals.push(Removal {
                        id: text(&told["ids"][0]),
                        of,
                        counts: is_in,
                    });
                }
                format!("{ask}: {told:?}")
            }
            // An erasure of the whole view, by who runs the store. It removes the view for good, whoever is included.
            5 if dice.roll(4) == 0 => {
                let ada = self.people[0].0.clone();
                let what = dice.one(&[json!("whole"), Value::Null]);
                let ask = json!({ "do": "erase", "by": ada, "datums": [view], "what": what });
                let stays = self.lasting() == at;
                let told = self.change(&ask);
                let is_refused = told.as_ref().is_err_and(|why| why.cause == "view-stays");
                assert_eq!(stays, is_refused, "R1166: {ask}: {told:?}");
                if let (Ok(told), true) = (&told, what == json!("whole")) {
                    // The record of it removes the view. One that was erased before has it already.
                    if let Some(record) = told["record"].as_str() {
                        self.views[at].erasures.push(record.into());
                        self.views[at].removals.push(Removal {
                            id: record.into(),
                            of: view,
                            counts: true,
                        });
                    }
                }
                format!("{ask}: {told:?}")
            }
            // A program corrects by itself what says whom the view includes. Nobody may be left out so that none remains.
            12 | 13 => {
                let mut parts = self.parts(&view);
                match dice.roll(3) {
                    0 => parts.retain(|_| dice.roll(3) > 0),
                    // Often only the newest, which corrects others.
                    1 => parts = parts.pop().into_iter().collect(),
                    _ if !parts.is_empty() => parts = vec![dice.one(&parts)],
                    _ => {}
                }
                let role = dice.one(&["withdraws", "replaces", "removes"]);
                let mut connects = json!({ role: parts });
                if dice.roll(2) == 0 {
                    // It is a fact as well.
                    connects["subject"] = json!(self.people[0].0);
                    connects["field"] = json!("text");
                }
                let mut datums = vec![json!({ "content": "x", "connects": connects })];
                if dice.roll(4) == 0 {
                    datums.push(json!({ "connects": { "view": view, "includes": by } }));
                }
                if parts.is_empty() {
                    return String::new();
                }
                let ask = json!({ "do": "capture", "by": by, "datums": datums });
                let told = self.change(&ask);
                let context = format!("{ask}: {told:?}");
                let now: BTreeSet<String> = self.included(&json!({ "view": view })).into_iter().collect();
                assert!(!now.is_empty(), "R1142: {context}");
                match told {
                    Ok(_) if !is_in || role == "removes" && datums.len() == 1 => {
                        assert_eq!(now, self.views[at].includes, "{context}");
                    }
                    Ok(_) => self.views[at].includes = now,
                    Err(why) if why.cause == "replaces-another-fact" => {
                        assert_eq!(now, self.views[at].includes, "{context}");
                    }
                    Err(why) => {
                        assert_eq!(why.cause, "nothing-included", "{context}");
                        assert!(is_in && role != "removes" && datums.len() == 1, "{context}");
                    }
                }
                context
            }
            5 | 6 => {
                let who = dice.roll(self.people.len());
                let who = self.people[who].0.clone();
                let ask = json!({ "do": "change-view", "view": view, "by": by, "exclude": [who] });
                let told = self.change(&ask);
                if told.is_ok() {
                    assert!(is_in, "R25: {ask}: {told:?}");
                    self.views[at].includes.remove(&who);
                }
                format!("{ask}: {told:?}")
            }
            7 | 8 => {
                let said = dice.one(&TEXTS);
                let any_case = dice.roll(2) == 0;
                let ask =
                    json!({ "do": "change-view", "view": view, "by": by, "include": [said], "any_case": any_case });
                let all: Vec<usize> = (0..self.views.len()).collect();
                let named = self.named(&all, said, any_case);
                let told = self.change(&ask);
                let context = format!("{ask}: {told:?}, {named:?}");
                match told {
                    Ok(told) => {
                        assert!(is_in && named.len() < 2, "R31: {context}");
                        let new = texts(&told["new"]);
                        assert_eq!(new.len(), 1 - named.len(), "R31: {context}");
                        self.people.extend(new.iter().map(|id| (id.clone(), said.to_owned())));
                        self.views[at].includes.extend(new.into_iter().chain(named));
                    }
                    Err(why) => {
                        let is_there_already = named.iter().any(|one| self.views[at].includes.contains(one));
                        assert!(!is_in || named.len() > 1 || is_there_already, "R31: {context}: {why:?}");
                        if is_in && named.len() > 1 {
                            assert_eq!(why.cause, "several-named", "{context}");
                            let why = serde_json::to_value(&why).unwrap();
                            assert_eq!(
                                texts(&why["found"]).into_iter().collect::<BTreeSet<_>>(),
                                named,
                                "{context}"
                            );
                        }
                    }
                }
                context
            }
            _ => {
                let of = dice.roll(self.people.len());
                let of = self.people[of].0.clone();
                let said = dice.one(&TEXTS);
                let ask = json!({ "do": "capture", "by": by, "datums": [
                    { "key": "t", "content": said }, { "connects": { "alias": "#t", "of": of } },
                ] });
                self.done(&ask);
                self.aliases.push((said.into(), of, by));
                ask.to_string()
            }
        }
    }

    fn check(&self, context: &str) {
        let there = self.there();
        let listed = self.told(&json!({ "do": "views" }));
        let ids = |of: &Value| -> BTreeSet<String> {
            of["views"]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| text(&one["id"]))
                .collect()
        };
        let expected: BTreeSet<String> = there.iter().map(|at| self.views[*at].id.clone()).collect();
        assert_eq!(ids(&listed), expected, "R1147: {context}");
        for view in &self.views {
            let shown = self.told(&json!({ "do": "view", "view": view.id }));
            let includes: BTreeSet<String> = self.included(&shown).into_iter().collect();
            assert_eq!(includes, view.includes, "R25: {} {context}", view.name);
            let by: BTreeSet<String> = texts(&shown["removed_by"]).into_iter().collect();
            let expected: BTreeSet<String> = view.removed_by(&view.id).map(|one| one.id.clone()).collect();
            assert_eq!(by, expected, "R1147: {} {context}", view.name);
            // Every view tells the same of it.
            for other in there.iter().map(|at| &self.views[*at].id) {
                let state = self.told(&json!({ "do": "get", "ids": [view.id], "view": other }));
                let by: BTreeSet<String> = texts(&state["removed"][&view.id]).into_iter().collect();
                assert_eq!(by, expected, "R1147: {} in {other}: {state} {context}", view.name);
            }
        }
        for said in TEXTS {
            let told = self.told(&json!({ "do": "views", "including": said }));
            let named = self.named(&there, said, true);
            let mut found: BTreeSet<String> = texts(&told["several"]).into_iter().collect();
            found.extend(told["including"].as_str().map(Into::into));
            assert_eq!(found, named, "R31: {said} {context}");
            if !named.is_empty() {
                let having = there.iter().map(|at| &self.views[*at]);
                let having = having.filter(|view| !view.includes.is_disjoint(&named));
                let having: BTreeSet<String> = having.map(|view| view.id.clone()).collect();
                assert_eq!(ids(&told), having, "R31: {said} {context}");
            }
        }
    }
}

fn worlds(of: u64) -> std::ops::Range<u64> {
    let most = std::env::var("VIEW_WORLDS").ok().and_then(|most| most.parse().ok());
    1..most.unwrap_or(of) + 1
}

fn check_world(seed: u64, store: Box<dyn Store>) {
    // Every third store is older.
    let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut world = World::new(store, seed.is_multiple_of(3));
    let mut steps = vec![];
    for _ in 0..24 {
        steps.push(world.step(&mut dice));
        world.check(&format!("seed {seed}\n{}", steps.join("\n")));
    }
}

#[test]
fn a_view_is_there_whomever_it_includes_and_a_text_names_the_same_person() {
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
fn check_the_first_view_stays(store: Box<dyn Store>, is_older: bool) {
    let mut world = World::new(store, is_older);
    let lasting = world.lasting();
    let (main, ada) = (world.views[lasting].id.clone(), world.people[0].0.clone());
    let (work, cy) = (world.views[lasting + 1].id.clone(), world.people[2].0.clone());
    let refused = |world: &mut World, ask: Value| {
        let before = world.told(&json!({ "do": "recent" }));
        let why = world.change(&ask).expect_err("R1141: refused");
        assert_eq!(why.cause, "view-stays", "{ask}: {why:?}");
        let said = match is_older {
            true => format!("main ({main}) is the oldest view that is left"),
            false => format!("main ({main}) is the first view"),
        };
        assert!(why.message.starts_with(&said), "{}", why.message);
        assert_eq!(world.told(&json!({ "do": "recent" })), before, "nothing is recorded");
    };
    let other = world.done(&json!({ "do": "capture", "by": ada, "datums": [{ "content": "other" }] }));
    let other = text(&other["ids"][0]);
    for by in [&ada, &cy] {
        for view in [&main, &work] {
            refused(
                &mut world,
                json!({ "do": "remove", "datum": main, "by": by, "view": view }),
            );
        }
        for removes in [json!(main), json!([other, main])] {
            let datums = json!([{ "connects": { "removes": removes } }]);
            refused(&mut world, json!({ "do": "capture", "by": by, "datums": datums }));
        }
    }
    for what in [json!("whole"), Value::Null] {
        for view in [Value::Null, json!(main), json!(work)] {
            let ask = json!({ "do": "erase", "datums": [work, main], "by": ada, "what": what, "view": view });
            refused(&mut world, ask);
        }
    }
    // The others can go, and then it is there alone.
    let others: Vec<String> = world.views[lasting + 1..].iter().map(|one| one.id.clone()).collect();
    for view in others {
        world.done(&json!({ "do": "remove", "datum": view, "by": ada, "view": main }));
    }
    let there = world.told(&json!({ "do": "views" }));
    assert_eq!(there["views"].as_array().unwrap().len(), 1, "{there}");
    assert_eq!(there["views"][0]["id"], main.as_str());
}

#[test]
fn the_first_view_stays() {
    for is_older in [false, true] {
        check_the_first_view_stays(Box::new(Memory::default()), is_older);
        let folder = tempfile::tempdir().unwrap();
        let file = Sqlite::open(&folder.path().join("a.dna")).unwrap();
        check_the_first_view_stays(Box::new(file), is_older);
    }
}

/// capture#R1141: a first view that an older DNA removed and that was brought back does not go again by what is done to
/// the removal that brought it back.
fn check_a_view_that_is_back(store: Box<dyn Store>) {
    let mut world = World::new(store, true);
    let (old, main) = (world.views[0].id.clone(), world.views[1].id.clone());
    let (removal, ada) = (world.views[0].removals[0].id.clone(), world.people[0].0.clone());
    let back = world.done(&json!({ "do": "remove", "datum": removal, "by": ada, "view": main }));
    let back = text(&back["removal"]);
    let other = world.done(&json!({ "do": "capture", "by": ada, "datums": [{ "content": "other" }] }));
    let other = text(&other["ids"][0]);
    let raw = |connects: Value| json!({ "do": "capture", "by": ada, "datums": [{ "connects": connects }] });
    for ask in [
        json!({ "do": "remove", "datum": back, "by": ada, "view": main }),
        raw(json!({ "removes": back })),
        raw(json!({ "withdraws": back })),
        raw(json!({ "replaces": back, "removes": other })),
        raw(json!({ "replaces": back, "removes": removal, "ends at": "#recording" })),
    ] {
        let why = world.change(&ask).expect_err("R1141: refused");
        assert_eq!(why.cause, "view-stays", "{ask}: {why:?}");
        let said = format!("old ({old}) is the first view");
        assert!(why.message.starts_with(&said), "{}", why.message);
    }
    // The other one is no longer the oldest that is there.
    world.done(&json!({ "do": "remove", "datum": main, "by": ada, "view": old }));
}

#[test]
fn a_first_view_that_is_back_stays() {
    check_a_view_that_is_back(Box::new(Memory::default()));
    let folder = tempfile::tempdir().unwrap();
    check_a_view_that_is_back(Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()));
}

/// capture#R1142: no capture leaves a view that includes nobody, or nothing could be said in it any more.
fn check_somebody_stays_included(store: Box<dyn Store>) {
    let mut world = World::new(store, false);
    let (ada, bob) = (world.people[0].0.clone(), world.people[1].0.clone());
    for view in [world.views[0].id.clone(), world.views[1].id.clone()] {
        let parts = world.parts(&view);
        let each: Vec<Value> = parts
            .iter()
            .map(|one| json!({ "connects": { "withdraws": one } }))
            .collect();
        let raw = |datums: Value| json!({ "do": "capture", "by": ada, "datums": datums });
        for ask in [
            raw(json!([{ "connects": { "withdraws": parts } }])),
            raw(json!([{ "connects": { "replaces": parts } }])),
            raw(json!([{ "content": "a note", "connects": { "withdraws": parts } }])),
            raw(json!(each)),
        ] {
            let why = world.change(&ask).expect_err("R1142: refused");
            assert_eq!(why.cause, "nothing-included", "{ask}: {why:?}");
        }
        // One that includes somebody and is a fact too is corrected like any other.
        let mut both = json!({ "subject": ada, "field": "name", "view": view, "includes": ada, "replaces": parts });
        let first = text(&world.done(&raw(json!([{ "content": "Ada", "connects": both }])))["ids"][0]);
        let connects = both.as_object_mut().unwrap();
        for role in ["view", "includes"] {
            connects.remove(role);
        }
        connects.insert("replaces".into(), json!(first));
        let ask = raw(json!([{ "content": "Ada", "connects": both }]));
        let why = world.change(&ask).expect_err("R1142: refused");
        assert_eq!(why.cause, "nothing-included", "{ask}: {why:?}");
        let parts = world.parts(&view);
        // What does nothing to the view is recorded, and so is what leaves somebody.
        world.done(&raw(json!([{ "connects": { "removes": parts } }])));
        world.done(&raw(json!([
            { "connects": { "withdraws": parts } }, { "connects": { "view": view, "includes": bob } },
        ])));
        assert_eq!(world.included(&json!({ "view": view })), std::slice::from_ref(&bob));
        world.done(&raw(json!([{ "connects": { "withdraws": world.parts(&view) } }])));
        assert_eq!(world.included(&json!({ "view": view })), std::slice::from_ref(&bob));
        world.done(&json!({ "do": "change-view", "view": view, "by": bob, "include": [ada] }));
    }
}

#[test]
fn somebody_stays_included() {
    check_somebody_stays_included(Box::new(Memory::default()));
    let folder = tempfile::tempdir().unwrap();
    check_somebody_stays_included(Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()));
}

/// capture#R1142: a fact can withdraw what includes somebody too. When it was withdrawn itself, and is then edited like
/// any fact, it does so again.
fn check_an_edited_fact_leaves_somebody(store: Box<dyn Store>) {
    let mut world = World::new(store, false);
    let (ada, view) = (world.people[0].0.clone(), world.views[2].id.clone());
    let parts = world.parts(&view);
    let raw = |by: &str, connects: Value| json!({ "do": "capture", "by": by, "datums": [{ "content": "x", "connects": connects }] });
    let made = world.done(&json!({ "do": "change-view", "view": view, "by": ada, "include": ["bob"] }));
    let bob = texts(&made["included"]).remove(0);
    let fact = json!({ "subject": ada, "field": "text", "withdraws": parts });
    let fact = text(&world.done(&raw(&ada, fact))["ids"][0]);
    assert_eq!(world.included(&json!({ "view": view })), std::slice::from_ref(&bob));
    world.done(&raw(&bob, json!({ "withdraws": fact })));
    world.done(&json!({ "do": "change-view", "view": view, "by": ada, "exclude": [bob] }));
    let ask = raw(&ada, json!({ "subject": ada, "field": "text", "replaces": fact }));
    let why = world.change(&ask).expect_err("R1142: refused");
    assert_eq!(why.cause, "nothing-included", "{ask}: {why:?}");
}

#[test]
fn an_edited_fact_leaves_somebody() {
    check_an_edited_fact_leaves_somebody(Box::new(Memory::default()));
    let folder = tempfile::tempdir().unwrap();
    check_an_edited_fact_leaves_somebody(Box::new(Sqlite::open(&folder.path().join("a.dna")).unwrap()));
}
