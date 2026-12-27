//! Whether a view is there, and whom a text names in the views, against a plain version made from the words of the spec
//! (ask#R1147, capture#R1136, R1137, store#R25, R30, R31).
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
}

impl View {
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
        let first =
            world.done(&json!({ "do": "new-view", "name": "main", "by": "ada", "include": ["ada", "bob", "cy"] }));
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
        match dice.roll(10) {
            // Through the request that removes, which refuses.
            0..=3 => {
                let mut of = vec![view.clone()];
                of.extend(self.views[at].removals.iter().map(|one| one.id.clone()));
                let of = dice.one(&of);
                let there = self.there();
                let used = dice.one(&there);
                let ask = json!({ "do": "remove", "datum": of, "by": by, "view": self.views[used].id });
                let was_removed = self.views[at].is_removed(&of);
                let told = self.change(&ask);
                let context = format!("{ask}: {told:?}");
                match told {
                    Ok(told) => {
                        assert!(is_in, "R1137: {context}");
                        assert!(!was_removed, "R1135: {context}");
                        self.views[at].removals.push(Removal {
                            id: text(&told["removal"]),
                            of,
                            counts: true,
                        });
                        assert!(
                            !self.there().is_empty() && self.views[used].is_there(),
                            "R1137: {context}"
                        );
                    }
                    Err(why) if !is_in || was_removed => {
                        let is_said = match why.cause {
                            "not-allowed" => !is_in,
                            "already-removed" => was_removed,
                            other => other == "view-in-use",
                        };
                        assert!(is_said, "{context}");
                    }
                    Err(why) => {
                        // It is refused only when it would take away the view in use, or the last one.
                        assert_eq!(why.cause, "view-in-use", "{context}");
                        self.views[at].removals.push(Removal {
                            id: "tried".into(),
                            of,
                            counts: true,
                        });
                        assert!(
                            !self.views[used].is_there() || self.there().is_empty(),
                            "R1137: {context}"
                        );
                        self.views[at].removals.pop();
                    }
                }
                context
            }
            // A removal that a program captured itself counts for a view that includes its author at that point.
            4 => {
                let Some(last) = self.views[at].removals.last().map(|one| one.id.clone()) else {
                    return String::new();
                };
                let of = dice.one(&[view, last]);
                self.views[at].removals.push(Removal {
                    id: "tried".into(),
                    of: of.clone(),
                    counts: is_in,
                });
                let is_none_left = self.there().is_empty();
                self.views[at].removals.pop();
                if is_none_left {
                    return String::new();
                }
                let ask = json!({ "do": "capture", "by": by, "datums": [{ "connects": { "removes": of } }] });
                let told = self.change(&ask);
                if let Ok(told) = &told {
                    self.views[at].removals.push(Removal {
                        id: text(&told["ids"][0]),
                        of,
                        counts: is_in,
                    });
                }
                format!("{ask}: {told:?}")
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
    let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut world = World::new(store);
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
