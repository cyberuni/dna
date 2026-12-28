//! What a removal does to every answer (ask#R1140 to R1151), against a plain version made from the words of the spec.
//!
//! The plain version takes the answer from before the removal and leaves out what is removed and what only tells of it.
//! `REMOVED_WORLDS=2000` tries more random stores than a test run does.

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

    fn one<'a>(&mut self, of: &'a [String]) -> &'a str {
        &of[self.roll(of.len())]
    }
}

struct World {
    store: Box<dyn Store>,
    now: i64,
    /// What ann records is in the second view, which the first one includes. What bob and eve record is in the first.
    views: [String; 2],
    people: Vec<String>,
    things: Vec<String>,
    lists: Vec<String>,
    facts: Vec<String>,
    story: String,
    /// A field and a role that is no word of DNA.
    about: String,
    points: Vec<String>,
    removals: Vec<String>,
}

const WORDS: [&str; 4] = ["red", "blue", "green", "old"];

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

impl World {
    fn ask(&self, request: &Value) -> Result<Value, api::Failure> {
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        api::read(&*self.store, &read, self.now)
    }

    fn told(&self, request: &Value) -> Value {
        self.ask(request).unwrap_or_else(|why| panic!("{request}: {why:?}"))
    }

    fn change(&mut self, request: &Value) -> Result<Value, api::Failure> {
        self.now += 1_000_000;
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        api::run(&mut *self.store, &read, self.now)
    }

    fn capture(&mut self, by: usize, datums: Value) -> Vec<String> {
        let view = match (by, self.views[1].is_empty()) {
            (0, false) => self.views[1].clone(),
            _ => self.views[0].clone(),
        };
        let by = self.people[by].clone();
        let request = json!({ "do": "capture", "by": by, "datums": datums, "view": view });
        let told = self.change(&request).unwrap_or_else(|why| panic!("{request}: {why:?}"));
        told["ids"].as_array().unwrap().iter().map(text).collect()
    }

    fn new(store: Box<dyn Store>) -> Self {
        let mut world = World {
            store,
            now: START,
            views: Default::default(),
            people: vec![],
            things: vec![],
            lists: vec![],
            facts: vec![],
            story: String::new(),
            about: String::new(),
            points: vec![],
            removals: vec![],
        };
        let made = world.change(&json!({ "do": "new-view", "name": "both", "by": "ann", "include": ["ann"] }));
        let made = made.unwrap();
        world.people.push(text(&made["by"]));
        world.views[0] = text(&made["view"]);
        let others = world.capture(0, json!([{ "content": "bob" }, { "content": "eve" }]));
        world.people.extend(others);
        let ann = world.people[0].clone();
        let made = json!({ "do": "new-view", "name": "own", "by": ann, "include": [ann], "part_of": world.views[0] });
        let made = world.change(&made);
        world.views[1] = text(&made.unwrap()["view"]);
        world.about = world.capture(0, json!([{ "content": "about" }])).remove(0);
        let story = world.capture(
            0,
            json!([
                { "content": "story" }, { "content": "line" }, { "content": "dawn" }, { "content": "dusk" },
                { "key": "a", "content": 1, "connects": { "member": "#d", "set": "#l" } },
                { "key": "b", "content": 2, "connects": { "member": "#e", "set": "#l" } },
                { "connects": { "subject": "#s", "field": "dna:name", "timeline": "#l" } },
                { "key": "s", "content": "saga" }, { "key": "l", "content": "points" },
                { "key": "d", "content": "noon" }, { "key": "e", "content": "night" },
            ]),
        );
        world.story = story[7].clone();
        world.points = vec![story[9].clone(), story[10].clone()];
        world
    }

    /// Records something at random. Nothing here removes.
    fn grow(&mut self, dice: &mut Dice) {
        let by = dice.roll(3);
        let word = WORDS[dice.roll(4)];
        let kind = if self.things.len() < 4 { 0 } else { dice.roll(13) };
        let all: Vec<String> = self.things.iter().chain(&self.lists).cloned().collect();
        let thing = if all.is_empty() {
            String::new()
        } else {
            dice.one(&all).to_owned()
        };
        let other = if all.is_empty() {
            String::new()
        } else {
            dice.one(&all).to_owned()
        };
        let made = match kind {
            0 | 1 => {
                let made = self.capture(
                    by,
                    json!([
                        { "key": "x" }, { "content": word, "connects": { "subject": "#x", "field": "dna:name" } },
                    ]),
                );
                self.things.push(made[0].clone());
                vec![made[1].clone()]
            }
            2 => {
                let made = self.capture(by, json!([{ "content": format!("{word} list") }]));
                self.lists.push(made[0].clone());
                vec![]
            }
            3 => self.capture(
                by,
                json!([{ "content": word, "connects": { "subject": thing, "field": "dna:text" } }]),
            ),
            4 => self.capture(
                by,
                json!([{ "connects": { "subject": thing, "field": self.about, "value": other } }]),
            ),
            5 => self.capture(
                by,
                json!([
                    { "key": "t", "content": word }, { "connects": { "alias": "#t", "of": thing } },
                ]),
            )[..0]
                .to_vec(),
            6 | 7 if !self.lists.is_empty() => {
                let set = dice.one(&self.lists).to_owned();
                let at = dice.roll(5);
                self.capture(
                    by,
                    json!([{ "content": at, "connects": { "member": thing, "set": set } }]),
                );
                vec![]
            }
            8 => {
                let made = self.capture(
                    by,
                    json!([{ "content": format!("a {word} note"), "connects": { &self.about: thing } }]),
                );
                self.things.push(made[0].clone());
                vec![]
            }
            9 if thing != other && dice.roll(2) == 0 => {
                self.capture(by, json!([{ "connects": { "duplicate": thing, "of": other } }]));
                vec![]
            }
            10 if !self.facts.is_empty() => {
                let fact = dice.one(&self.facts).to_owned();
                match dice.roll(4) {
                    0 => self.capture(
                        by,
                        json!([{ "content": word, "connects": { "subject": fact, "field": "dna:text" } }]),
                    ),
                    1 => self.capture(by, json!([{ "connects": { "withdraws": fact } }]))[..0].to_vec(),
                    _ => {
                        let view = self.views[0].clone();
                        let by = self.people[by].clone();
                        let meaning = ["happened", "recorded wrongly"][dice.roll(2)];
                        let edit = json!({
                            "do": "edit", "fact": fact, "content": word, "by": by, "view": view, "meaning": meaning,
                        });
                        self.change(&edit)
                            .map(|told| vec![text(&told["fact"])])
                            .unwrap_or_default()
                    }
                }
            }
            11 => {
                let source = if self.facts.is_empty() || dice.roll(2) == 0 {
                    thing.clone()
                } else {
                    dice.one(&self.facts).to_owned()
                };
                let connects = json!({ "subject": other, "field": "dna:text", "derived from": source });
                self.capture(
                    by,
                    json!([{ "content": format!("{word} summary"), "connects": connects }]),
                )
            }
            12 => {
                let mut connects = json!({ "subject": thing, "field": "dna:text", "claimed in": self.story });
                if dice.roll(2) == 0 {
                    connects["starts at"] = self.points[dice.roll(2)].clone().into();
                }
                self.capture(by, json!([{ "content": word, "connects": connects }]))
            }
            _ => self.capture(
                by,
                json!([
                    { "key": "m", "connects": { "answers": thing } },
                    { "content": word, "connects": { "subject": "#m", "field": "dna:text" } },
                    { "connects": { "subject": "#m", "field": "dna:awaits", "value": self.people[1] } },
                ]),
            )[1..]
                .to_vec(),
        };
        self.facts.extend(made);
    }

    /// Every question about what holds, in a view and at a moment.
    fn questions(&self, asked: &Value) -> Vec<Value> {
        let mut all = vec![
            json!({ "do": "newest", "fields": ["dna:name", "dna:text"], "asked": asked }),
            json!({ "do": "threads", "asked": asked }),
            json!({ "do": "aliases", "asked": asked }),
        ];
        let mut untimed = asked.clone();
        untimed.as_object_mut().unwrap().remove("at");
        all.push(json!({ "do": "derived", "asked": untimed }));
        for word in WORDS {
            all.push(json!({ "do": "words", "words": word, "asked": asked }));
            all.push(json!({ "do": "words", "words": word, "corrected_too": true, "asked": asked }));
            all.push(json!({ "do": "search", "words": word, "asked": asked }));
            all.push(json!({ "do": "search", "words": word, "history_too": true, "asked": asked }));
            all.push(json!({ "do": "search", "facts": [{ "field": "dna:text", "content": word }], "asked": asked }));
            all.push(json!({ "do": "alias", "alias": word, "asked": asked }));
            all.push(json!({ "do": "named", "name": word, "asked": asked }));
        }
        for thing in self.things.iter().chain(&self.lists).chain(&self.people) {
            all.push(json!({ "do": "state", "thing": thing, "asked": asked }));
            all.push(json!({ "do": "connecting", "connects": [{ "to": thing }], "asked": asked }));
            all.push(json!({
                "do": "connecting", "connects": [{ "role": "value", "to": thing }], "part": {}, "count_to": 1000, "asked": asked,
            }));
            all.push(json!({
                "do": "steps", "from": thing, "asked": asked,
                "ways": [{ "field": self.about }, { "role": self.about }, { "pair": ["member", "set"] }],
            }));
            all.push(json!({ "do": "aliases", "of": thing, "asked": asked }));
        }
        // Who awaits: the inbox asks so.
        all.push(json!({
            "do": "connecting", "asked": asked,
            "connects": [{ "role": "field", "to": "dna:awaits" }, { "role": "value", "to": self.people[1] }],
        }));
        for set in &self.lists {
            all.push(json!({ "do": "members", "set": set, "fields": ["dna:name"], "asked": asked }));
            all.push(json!({ "do": "members", "set": set, "part": { "from": "last", "most": 2 }, "asked": asked }));
            all.push(json!({
                "do": "connecting", "connects": [{ "role": "set", "to": set }], "part": {}, "count_to": 1000, "asked": asked,
            }));
        }
        all
    }

    fn settings(&self, view: usize) -> Vec<Value> {
        let view = &self.views[view];
        vec![
            json!({ "view": view }),
            json!({ "view": view, "scopes": [null, self.story] }),
            json!({ "view": view, "scopes": [self.story], "at": self.points[1] }),
        ]
    }

    /// Every answer, by its question. The order in which a store finds things does not matter where none is promised.
    fn answers(&self, view: usize) -> BTreeMap<String, Value> {
        let mut all = BTreeMap::new();
        for asked in self.settings(view) {
            for question in self.questions(&asked) {
                let mut told = self
                    .ask(&question)
                    .unwrap_or_else(|why| json!({ "refused": why.cause }));
                // Who recorded something, and that something was removed, is asked by nobody here.
                if question["do"] == "connecting" {
                    leave_out_removals(&mut told);
                    // It has the names of the recordings too.
                    if let (true, Some(told)) = (question["connects"][0].get("role").is_none(), told.as_object_mut()) {
                        told.remove("names");
                    }
                }
                all.insert(question.to_string(), told);
            }
        }
        all
    }

    fn links(&self, id: &str) -> Value {
        self.told(&json!({ "do": "get", "ids": [id] }))["datums"][0]["connects"].clone()
    }

    /// Those that were merged with one another, as the view sees it.
    fn merged(&self, id: &str, view: usize) -> BTreeSet<String> {
        let told = self.told(&json!({ "do": "get", "ids": [id], "view": self.views[view] }));
        let others = told["datums"][0]["merged_with"].as_array().cloned().unwrap_or_default();
        others.iter().map(text).chain([id.to_owned()]).collect()
    }

    /// Whether a datum is removed, or says something only of what is. This is ask#R1141, word for word.
    fn goes(&self, id: &str, view: usize, gone: &BTreeMap<String, BTreeSet<String>>, named: &[String]) -> bool {
        if named.iter().any(|one| one == id) {
            return false;
        }
        if gone.contains_key(id) {
            return true;
        }
        let links = self.links(id);
        let of = |role: &str| -> Vec<String> {
            match &links[role] {
                Value::Array(all) => all.iter().map(text).collect(),
                Value::String(one) => vec![one.clone()],
                _ => vec![],
            }
        };
        let all_go = |ids: Vec<String>| {
            !ids.is_empty()
                && ids.iter().all(|one| match gone.get(one) {
                    Some(merged) => !named.iter().any(|one| merged.contains(one)),
                    None => self.goes(one, view, gone, named),
                })
        };
        if !of("subject").is_empty() && !of("field").is_empty() {
            all_go(of("subject"))
        } else if !of("member").is_empty() && !of("set").is_empty() {
            all_go(of("member")) || all_go(of("set"))
        } else if !of("alias").is_empty() || !of("typed").is_empty() {
            all_go([of("of"), of("typed")].concat())
        } else if links.as_object().is_some_and(|links| links.is_empty()) {
            // The text of an alias goes with it, unless it is something else too.
            let ask = |role: &str| {
                let mut request = json!({
                    "do": "connecting", "connects": [{ "to": id }], "corrected_too": true,
                    "asked": { "view": self.views[view] },
                });
                if !role.is_empty() {
                    request["connects"][0]["role"] = role.into();
                }
                let mut told = self.told(&request);
                leave_out_removals(&mut told);
                let all = told["answers"][0]["datums"].as_array().cloned().unwrap();
                all.into_iter()
                    .filter(|one| one["corrected"] == false)
                    .collect::<Vec<_>>()
            };
            let aliases = ask("alias");
            aliases.len() == ask("").len()
                && all_go(
                    aliases
                        .iter()
                        .flat_map(|one| one["connects"]["of"].as_array().unwrap())
                        .map(text)
                        .collect(),
                )
        } else {
            false
        }
    }
}

/// The datums that an answer lists, in the order that it gives.
fn listed(question: &Value, answer: &Value) -> Vec<String> {
    let each = |value: &Value, part: &str| value[part].as_array().cloned().unwrap_or_default();
    let ids = |all: Vec<Value>, part: &str| all.iter().map(|one| text(&one[part])).collect::<Vec<_>>();
    let nested = |outer: &str, inner: &str, id: &str| {
        let all = each(answer, outer);
        all.iter().flat_map(|one| ids(each(one, inner), id)).collect::<Vec<_>>()
    };
    match question["do"].as_str().unwrap() {
        "newest" => ids(each(answer, "datums"), "id"),
        "threads" => nested("answers", "threads", "id"),
        "words" | "connecting" | "search" => nested("answers", "datums", "id"),
        "alias" | "named" => each(answer, "datums").iter().map(text).collect(),
        "aliases" => ids(each(answer, "aliases"), "of"),
        "members" => nested("sets", "members", "id"),
        "steps" => nested("answers", "reached", "datum"),
        "derived" => ids(each(answer, "answers"), "id"),
        "state" => vec![],
        other => panic!("{other}"),
    }
}

/// What the question names by its identity.
fn named(question: &Value) -> Vec<String> {
    let mut all: Vec<String> = ["thing", "set", "from", "of"]
        .iter()
        .map(|part| text(&question[part]))
        .collect();
    all.extend(
        question["connects"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|one| text(&one["to"])),
    );
    all.retain(|one| !one.is_empty());
    all
}

fn without_marks(mut answer: Value) -> Value {
    if let Some(all) = answer.as_object_mut() {
        all.remove("removed");
        all.remove("names");
    }
    answer
}

fn seeds(of: u64) -> std::ops::Range<u64> {
    let most = std::env::var("REMOVED_WORLDS").ok().and_then(|most| most.parse().ok());
    1..most.unwrap_or(of) + 1
}

fn random_world(seed: u64, store: Box<dyn Store>, steps: usize) -> (World, Dice) {
    let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut world = World::new(store);
    for _ in 0..steps {
        world.grow(&mut dice);
    }
    (world, dice)
}

fn check_world(seed: u64, store: Box<dyn Store>) {
    let (mut world, mut dice) = random_world(seed, store, 22);
    for round in 0..3 {
        let all: Vec<String> = world.things.iter().chain(&world.lists).cloned().collect();
        let target = dice.one(&all).to_owned();
        let by = dice.roll(3);
        let before = [world.answers(0), world.answers(1)];
        let view = world.views[0].clone();
        let remove = json!({ "do": "remove", "datum": target, "by": world.people[by], "view": view });
        let context = format!("seed {seed}, round {round}, {remove}");
        // A removal holds in every view, whoever recorded it and in whichever view (store#R12).
        let gone_in = |world: &World, view: usize, removes: &[String]| -> BTreeMap<String, BTreeSet<String>> {
            let mut gone = BTreeMap::new();
            for one in removes {
                let merged = world.merged(one, view);
                if merged.iter().all(|one| removes.contains(one)) {
                    gone.extend(merged.iter().map(|one| (one.clone(), merged.clone())));
                }
            }
            gone
        };
        let told = match world.change(&remove) {
            Ok(told) => told,
            Err(why) => {
                assert!(
                    ["corrected", "already-removed", "field-in-use"].contains(&why.cause),
                    "{context}: {why:?}"
                );
                continue;
            }
        };
        let removes: Vec<String> = told["removes"].as_array().unwrap().iter().map(text).collect();
        for (view, before) in before.iter().enumerate() {
            let gone = gone_in(&world, view, &removes);
            let is_partly = removes.iter().any(|one| !gone.contains_key(one));
            for (question, now) in world.answers(view) {
                let was = &before[&question];
                let asked: Value = serde_json::from_str(&question).unwrap();
                let context = format!("{context}\nview {view}: {question}{}", short(was, &now));
                if gone.is_empty() && !is_partly {
                    assert_eq!(was, &now, "R1133: {context}");
                    continue;
                }
                if is_partly || was.get("refused").is_some() {
                    continue;
                }
                let is_history = asked["corrected_too"] == true || asked["history_too"] == true;
                let names = named(&asked);
                let mut expected = listed(&asked, was);
                if !is_history {
                    // The aliases of a datum are those of all that it was merged with.
                    let is_asked = |one: &String| {
                        asked["do"] == "aliases"
                            && gone
                                .get(one)
                                .is_some_and(|merged| names.iter().any(|one| merged.contains(one)))
                    };
                    expected.retain(|one| is_asked(one) || !world.goes(one, view, &gone, &names));
                }
                let mut found = listed(&asked, &now);
                match asked["do"].as_str().unwrap() {
                    // A page is filled with what comes next, and a match of words can go to another datum.
                    "members" if asked.get("part").is_some() => {
                        for one in &found {
                            assert!(names.contains(one) || !gone.contains_key(one), "R1140: {context}");
                        }
                        continue;
                    }
                    "threads" => {
                        expected.sort();
                        found.sort();
                        let lost: Vec<_> = expected.iter().filter(|one| !found.contains(one)).collect();
                        // A thread of which every message is removed is none (K30).
                        for set in lost {
                            let members = json!({ "do": "members", "set": set, "asked": asked["asked"] });
                            let sets = world.told(&members)["sets"].clone();
                            let texts = sets
                                .as_array()
                                .unwrap()
                                .iter()
                                .flat_map(|set| listed(&members, &json!({ "sets": [set] })));
                            for member in texts {
                                let says = json!({ "do": "state", "thing": member, "field": "dna:text", "asked": asked["asked"] });
                                // A thread is one in the scope in which it is listed.
                                let answers = was["answers"].as_array().unwrap().iter();
                                let had = answers.filter(|one| {
                                    one["threads"].as_array().unwrap().iter().any(|one| one["id"] == *set)
                                });
                                let scopes: Vec<&Value> = had.map(|one| &one["scope"]).collect();
                                let state = world.told(&says)["state"].clone();
                                for state in state.as_array().unwrap() {
                                    // What is said of another one that it was merged with makes it no message.
                                    let is_said = scopes.contains(&&state["scope"])
                                        && state["facts"].as_array().into_iter().flatten().any(|fact| {
                                            fact["connects"]["subject"]
                                                .as_array()
                                                .unwrap()
                                                .contains(&member.as_str().into())
                                        });
                                    assert!(!is_said, "R1140: {member} {state} {context}");
                                }
                            }
                        }
                        assert!(found.iter().all(|one| expected.contains(one)), "R1140: {context}");
                        continue;
                    }
                    // What was reached only through something removed is reached no more.
                    "steps" => {
                        assert!(found.iter().all(|one| expected.contains(one)), "R1140: {context}");
                        continue;
                    }
                    "search" if is_history => {
                        // Of those that were merged and are all removed, the first recorded is given (R1064).
                        let number = |id: &String| id.rsplit('/').next().and_then(|one| one.parse::<u64>().ok());
                        for one in expected.iter_mut().chain(&mut found) {
                            if let Some(first) = gone
                                .get(one)
                                .and_then(|merged| merged.iter().min_by_key(|id| number(id)))
                            {
                                *one = first.clone();
                            }
                        }
                        expected.sort();
                        found.sort();
                    }
                    "state" => {
                        assert_eq!(
                            without_marks(was.clone()),
                            without_marks(now.clone()),
                            "R1142, R1144: {context}"
                        );
                    }
                    _ => {}
                }
                assert_eq!(expected, found, "R1140, R1141: {context}");
                // Whatever is still mentioned says that it is removed.
                for one in gone.keys() {
                    if now["names"].get(one).is_some() {
                        assert!(now["removed"].get(one).is_some(), "R1145: {one} {context}");
                    }
                }
            }
        }
        // Brought back, sometimes over a longer way: a removal of the removal that is removed too, and so on.
        let mut last = text(&told["removal"]);
        for _ in 0..[1, 3][dice.roll(2)] {
            let undo = json!({ "do": "remove", "datum": last, "by": world.people[by], "view": view });
            let told = world
                .change(&undo)
                .unwrap_or_else(|why| panic!("{context}: {undo} {why:?}"));
            last = text(&told["removal"]);
        }
        for (view, before) in before.iter().enumerate() {
            for (question, now) in world.answers(view) {
                let was = before[&question].clone();
                assert!(
                    was == now,
                    "R1149: {context}\nview {view}: {question}{}",
                    short(&was, &now)
                );
            }
        }
        // Sometimes it stays removed for the next round.
        if dice.roll(2) == 0 {
            let _ = world.change(&remove);
        }
        world.grow(&mut dice);
        world.removals.push(last);
    }
}

fn leave_out_removals(answer: &mut Value) {
    if let Some(answers) = answer["answers"].as_array_mut() {
        for one in answers {
            if let Some(datums) = one["datums"].as_array_mut() {
                datums.retain(|one| {
                    ["removes", "recorded"]
                        .iter()
                        .all(|role| one["connects"].get(role).is_none())
                });
            }
        }
    }
}

/// The first of two answers and the place where they part, for a message.
fn short(was: &Value, now: &Value) -> String {
    let (was, now) = (was.to_string(), now.to_string());
    let at = was
        .bytes()
        .zip(now.bytes())
        .take_while(|(one, other)| one == other)
        .count();
    let part = |text: &str| {
        String::from_utf8_lossy(&text.as_bytes()[at.saturating_sub(300)..text.len().min(at + 300)]).into_owned()
    };
    format!("\nwas {}\nnow {}", part(&was), part(&now))
}

#[test]
fn a_removed_thing_is_in_no_answer_about_what_holds_and_comes_back_whole() {
    for seed in seeds(12) {
        check_world(seed, Box::<Memory>::default());
    }
}

#[test]
fn it_is_so_in_a_file_too() {
    let folder = std::env::temp_dir().join(format!("dna-removed-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    for seed in 1000..1008 {
        let store = Sqlite::open(&folder.join(format!("{seed}.dna"))).unwrap();
        check_world(seed, Box::new(store));
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Every history of up to four removals of two things and of earlier removals, by two authors, as two views see them.
#[test]
fn every_short_history_of_removals_ends_as_the_words_say() {
    // Each step names a target, 0 or 1 for a thing and more for an earlier step, and who does it.
    fn plain(steps: &[(usize, usize)], target: usize) -> bool {
        steps
            .iter()
            .enumerate()
            .any(|(at, (of, _))| *of == target && !plain(steps, at + 2))
    }
    fn go(steps: &mut Vec<(usize, usize)>, count: &mut usize) {
        if !steps.is_empty() {
            *count += 1;
            let mut world = World::new(Box::<Memory>::default());
            let things = world.capture(0, json!([{ "content": "red" }, { "content": "blue" }]));
            let mut made = things.clone();
            for (of, by) in steps.iter() {
                let removal = json!([{ "connects": { "removes": made[*of], "starts at": "#recording" } }]);
                made.extend(world.capture(*by, removal));
            }
            for view in 0..2 {
                let newest = json!({ "do": "newest", "asked": { "view": world.views[view] } });
                let newest = listed(&newest, &world.told(&newest));
                for (at, thing) in things.iter().enumerate() {
                    let is_gone = plain(steps, at);
                    assert_eq!(!is_gone, newest.contains(thing), "K60: {steps:?} {at}");
                }
                let removed = world.told(&json!({ "do": "removed", "asked": { "view": world.views[view] } }));
                let removed: BTreeSet<String> = removed["removals"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .flat_map(|one| one["removes"].as_array().unwrap().iter().map(text))
                    .collect();
                let expected: BTreeSet<String> = (0..2)
                    .filter(|at| plain(steps, *at))
                    .map(|at| things[at].clone())
                    .collect();
                assert_eq!(removed, expected, "R1150: {steps:?}");
            }
        }
        if steps.len() == 4 {
            return;
        }
        for of in 0..steps.len() + 2 {
            for by in 0..2 {
                steps.push((of, by));
                go(steps, count);
                steps.pop();
            }
        }
    }
    let mut count = 0;
    go(&mut vec![], &mut count);
    assert!(count > 1000, "{count}");
}
