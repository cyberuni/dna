//! What an erasure takes, keeps and names (forget#R1160 to R1177), in random stores against a plain version that is made
//! from the words of the spec.
//!
//! `ERASED_WORLDS=2000` tries more random stores than a test run does, and `ERASED_FROM=1192` begins at that one.

use dna::{api, memory::Memory, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// A small generator, so that a failure can be repeated by its seed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }
}

/// A datum as the test recorded it. The numbers are places in the list of all.
#[derive(Clone, Debug, Default)]
struct Plain {
    id: String,
    by: usize,
    text: Option<String>,
    links: Vec<(&'static str, usize)>,
    /// The field of a fact.
    field: Option<&'static str>,
    why: Option<usize>,
    is_erased: bool,
    /// It is a thing or a note, and was erased as a whole.
    is_no_more: bool,
}

impl Plain {
    fn to(&self, role: &str) -> impl Iterator<Item = usize> + '_ {
        let role = role.to_owned();
        self.links
            .iter()
            .filter(move |(one, _)| *one == role)
            .map(|(_, to)| *to)
    }

    fn has(&self, role: &str) -> bool {
        self.to(role).next().is_some()
    }

    fn is_fact(&self) -> bool {
        self.field.is_some()
    }

    fn is_alias(&self) -> bool {
        self.has("alias")
    }

    /// What it tells of, when it says nothing by itself.
    fn told(&self) -> Vec<usize> {
        let role = match () {
            () if self.is_fact() => "subject",
            () if self.is_alias() => "of",
            () if self.has("set") => "member",
            () => return vec![],
        };
        self.to(role).collect()
    }
}

/// Whether a datum has a text, what it connects, and its field.
type Said = (bool, Vec<(&'static str, usize)>, Option<&'static str>);

struct World {
    store: Box<dyn Store>,
    now: i64,
    view: String,
    /// A part of the view, where some of the datums are recorded.
    inner: String,
    people: Vec<String>,
    all: Vec<Plain>,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn texts(value: &Value) -> BTreeSet<String> {
    value.as_array().into_iter().flatten().map(text).collect()
}

impl World {
    fn new(store: Box<dyn Store>) -> Self {
        let now = 1_800_000_000_000_000;
        let mut world = World {
            store,
            now,
            view: String::new(),
            inner: String::new(),
            people: vec![],
            all: vec![],
        };
        let made = world.change(&json!({ "do": "new-view", "name": "all", "by": "ann", "include": ["ann"] }));
        (world.people, world.view) = (vec![text(&made["by"])], text(&made["view"]));
        let inner = json!({ "do": "new-view", "name": "inner", "by": world.people[0], "view": world.view });
        world.inner = text(&world.change(&inner)["view"]);
        for name in ["bob", "eve"] {
            let made = world.change(&json!({
                "do": "capture", "by": world.people[0], "view": world.view, "datums": [{ "content": name }],
            }));
            world.people.push(text(&made["ids"][0]));
        }
        world
    }

    fn change(&mut self, request: &Value) -> Value {
        self.now += 1_000_000;
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        api::run(&mut *self.store, &read, self.now).unwrap_or_else(|why| panic!("{request}: {why:?}"))
    }

    fn told(&self, request: &Value) -> Value {
        let read: api::Request = serde_json::from_value(request.clone()).expect("a request");
        api::read(&*self.store, &read, self.now).unwrap_or_else(|why| panic!("{request}: {why:?}"))
    }

    /// Records one datum, and gives its place.
    fn add(
        &mut self,
        by: usize,
        why: Option<usize>,
        has_text: bool,
        links: Vec<(&'static str, usize)>,
        field: Option<&'static str>,
    ) -> usize {
        self.add_all(by, why, vec![(has_text, links, field)])
    }

    /// Records some datums at once, which can connect each other, and gives the place of the first.
    fn add_all(&mut self, by: usize, why: Option<usize>, all: Vec<Said>) -> usize {
        let first = self.all.len();
        let mut datums = vec![];
        for (has_text, links, field) in all {
            // Each has a word of its own, so that it is seen where the word is.
            let at = self.all.len();
            let text = has_text.then(|| format!("words{at}only"));
            let mut connects = serde_json::Map::new();
            for (role, to) in &links {
                let id = match *to < first {
                    true => self.all[*to].id.clone(),
                    false => format!("#k{to}"),
                };
                let to = connects.entry(*role).or_insert_with(|| json!([]));
                to.as_array_mut().unwrap().push(id.into());
            }
            if let Some(field) = field {
                connects.insert("field".into(), field.into());
            }
            let mut datum = json!({ "key": format!("k{at}"), "connects": connects });
            if let Some(text) = &text {
                datum["content"] = text.clone().into();
            }
            datums.push(datum);
            self.all.push(Plain {
                id: String::new(),
                by,
                text,
                links,
                field,
                why,
                is_erased: false,
                is_no_more: false,
            });
        }
        let mut request = json!({ "do": "capture", "by": self.people[by], "datums": datums });
        let view = if first.is_multiple_of(3) {
            &self.inner
        } else {
            &self.view
        };
        request["view"] = view.clone().into();
        if let Some(why) = why {
            request["why"] = self.all[why].id.clone().into();
        }
        let ids = self.change(&request)["ids"].clone();
        for (at, id) in ids.as_array().unwrap().iter().enumerate() {
            self.all[first + at].id = self::text(id);
        }
        first
    }

    fn some(&self, dice: &mut Dice, fits: impl Fn(&Plain) -> bool) -> Option<usize> {
        let all: Vec<usize> = (0..self.all.len()).filter(|at| fits(&self.all[*at])).collect();
        (!all.is_empty()).then(|| all[dice.roll(all.len())])
    }

    fn grow(&mut self, dice: &mut Dice) {
        let by = dice.roll(3);
        let is_thing = |one: &Plain| one.links.is_empty();
        let why = match dice.roll(8) {
            0 => self.some(dice, |one| one.links.is_empty() || one.has("answers")),
            _ => None,
        };
        let field = ["text", "name"][dice.roll(2)];
        let thing = match self.all.len() {
            0..4 => None,
            _ => self.some(dice, is_thing),
        };
        let Some(thing) = thing else {
            self.add(by, None, true, vec![], None);
            return;
        };
        let other = self.some(dice, is_thing).filter(|other| *other != thing);
        match dice.roll(19) {
            0 => {
                self.add(by, why, true, vec![], None);
            }
            1 | 2 => {
                self.add(by, why, true, vec![("subject", thing)], Some(field));
            }
            3 | 4 if other.is_some() => {
                let links = vec![("subject", thing), ("subject", other.unwrap())];
                self.add(by, why, true, links, Some(field));
            }
            // A remark about whatever there is.
            5 | 6 => {
                if let Some(of) = self.some(dice, |one| !one.links.is_empty()) {
                    self.add(by, why, true, vec![("subject", of)], Some("text"));
                }
            }
            7 | 8 => {
                let text = self.all.len();
                let mut links = vec![("alias", text), ("of", thing)];
                if let Some(other) = other.filter(|_| dice.roll(3) == 0) {
                    links.push(("of", other));
                }
                self.add_all(by, why, vec![(true, vec![], None), (false, links, None)]);
            }
            9 => {
                let used: BTreeSet<usize> = self
                    .all
                    .iter()
                    .flat_map(|one| one.to("alias").collect::<Vec<_>>())
                    .collect();
                let used: Vec<usize> = used.into_iter().collect();
                if !used.is_empty() {
                    let text = used[dice.roll(used.len())];
                    if text != thing {
                        self.add(by, why, false, vec![("alias", text), ("of", thing)], None);
                    }
                }
            }
            10 if other.is_some() => {
                self.add(by, why, false, vec![("duplicate", thing), ("of", other.unwrap())], None);
            }
            11 if other.is_some() => {
                let has_text = dice.roll(4) == 0;
                self.add(
                    by,
                    why,
                    has_text,
                    vec![("member", thing), ("set", other.unwrap())],
                    None,
                );
            }
            12 | 13 => {
                if let Some(old) = self.some(dice, |one| one.is_alias() || one.is_fact()) {
                    let role = ["withdraws", "removes"][dice.roll(2)];
                    self.add(by, why, false, vec![(role, old)], None);
                }
            }
            14 => {
                let words = vec![("subject", self.all.len())];
                let message = (false, vec![("answers", thing)], None);
                self.add_all(by, why, vec![message, (true, words, Some("text"))]);
            }
            // A fact that links to whatever there is, such as the text of an alias.
            15 => {
                if let Some(to) = self.some(dice, |one| !one.is_erased) {
                    self.add(by, why, false, vec![("subject", thing), ("value", to)], Some(field));
                }
            }
            16 | 17 => {
                if let Some(reason) = self.some(dice, |_| true) {
                    self.add(
                        by,
                        why,
                        true,
                        vec![("subject", thing), ("because", reason)],
                        Some(field),
                    );
                }
            }
            _ => {
                self.add(by, why, true, vec![("derived from", thing)], None);
            }
        }
    }

    fn at(&self, id: &str) -> Option<usize> {
        self.all.iter().position(|one| one.id == id)
    }

    /// Who connects a datum in a role.
    fn connecting<'a>(&'a self, to: usize, role: &'a str) -> impl Iterator<Item = usize> + 'a {
        (0..self.all.len()).filter(move |at| self.all[*at].to(role).any(|one| one == to))
    }

    /// Whether everything that a datum tells of in the end is one of these, or was erased as a whole before.
    fn is_only_of(&self, at: usize, named: &BTreeSet<usize>) -> bool {
        named.contains(&at) || self.all[at].is_no_more || {
            let told = self.all[at].told();
            !told.is_empty() && told.iter().all(|one| self.is_only_of(*one, named))
        }
    }

    /// Whether something that a datum tells of, through any number of steps, is one of these.
    fn is_also_of(&self, at: usize, named: &BTreeSet<usize>) -> bool {
        named.contains(&at) || self.all[at].told().iter().any(|one| self.is_also_of(*one, named))
    }

    /// Everything that a request names in the end, by the words of R1160, R1161, R1163 and R431.
    fn takes(&self, named: &BTreeSet<usize>, what: &str) -> BTreeSet<usize> {
        let mut takes: BTreeSet<usize> = match what {
            "whole" => (0..self.all.len())
                .filter(|at| !self.all[*at].has("set") && self.is_only_of(*at, named) && self.is_also_of(*at, named))
                .collect(),
            _ => (0..self.all.len())
                .filter(|at| {
                    let one = &self.all[*at];
                    one.field == Some("text")
                        && one.to("subject").any(|thing| named.contains(&thing))
                        && one
                            .to("subject")
                            .all(|thing| named.contains(&thing) || self.all[thing].is_no_more)
                })
                .collect(),
        };
        if what != "whole" && what != "only-fields" {
            takes.clear();
        }
        if what != "only-fields" {
            takes.extend(named);
        }
        let texts: BTreeSet<usize> = takes
            .iter()
            .flat_map(|at| self.all[*at].to("alias").collect::<Vec<_>>())
            .collect();
        for text in texts {
            let others = self.connecting(text, "alias");
            let is_free = others
                .into_iter()
                .all(|one| takes.contains(&one) || self.all[one].is_erased);
            let needs = [
                "subject",
                "member",
                "set",
                "of",
                "duplicate",
                "answers",
                "derived from",
                "because",
            ];
            // An erased fact links to nothing.
            let is_value = |one: usize| !takes.contains(&one) && !self.all[one].is_erased;
            let is_needed = needs.iter().any(|role| self.connecting(text, role).next().is_some())
                || self.connecting(text, "value").any(is_value)
                || self.all.iter().any(|one| one.why == Some(text))
                || !self.all[text].links.is_empty();
            if is_free && !is_needed {
                takes.insert(text);
            }
        }
        takes
    }

    /// Whether a person can still read words of it: its own, or those of a fact about it.
    fn has_words(&self, at: usize) -> bool {
        let one = &self.all[at];
        let says = |one: &Plain| !one.is_erased && (one.text.is_some() || one.has("value"));
        says(one)
            || !one.is_erased
                && one.told().is_empty()
                && self.connecting(at, "subject").any(|fact| says(&self.all[fact]))
    }

    /// Checks one erasure, and gives what was told.
    fn erase(&mut self, dice: &mut Dice) -> Value {
        let what = ["whole", "whole", "whole", "only-fields", "content"][dice.roll(5)];
        let first = dice.roll(self.all.len());
        // Anybody may erase whatever anybody recorded (R409).
        let by = dice.roll(3);
        let mut named = BTreeSet::from([first]);
        if dice.roll(3) == 0 {
            named.extend(self.some(dice, |_| true));
        }
        let ids: Vec<&String> = named.iter().map(|at| &self.all[*at].id).collect();
        let mut request = json!({ "do": "erase", "datums": ids, "by": self.people[by], "view": self.view });
        match what {
            "whole" => request["what"] = what.into(),
            "only-fields" => {
                request["what"] = what.into();
                request["fields"] = json!(["text"]);
            }
            _ => {}
        }
        let seen = format!("{what} by {by} of {named:?}");
        let before = self.newest();
        let mut first = request.clone();
        first["only_tell"] = true.into();
        let mut first = self.change(&first);
        let told = self.change(&request);
        let mut same = told.clone();
        for part in ["record", "pending", "only_told", "names", "removed"] {
            for one in [&mut first, &mut same] {
                one.as_object_mut().unwrap().remove(part);
            }
        }
        assert_eq!(first, same, "R1164: {seen}");

        let takes = self.takes(&named, what);
        let new: BTreeSet<String> = takes
            .iter()
            .filter(|at| !self.all[**at].is_erased)
            .map(|at| self.all[*at].id.clone())
            .collect();
        let erased = texts(&told["erased"]);
        assert!(
            erased == new,
            "R1161: {seen}: {}",
            self.around(erased.symmetric_difference(&new))
        );
        for at in &takes {
            self.all[*at].is_erased = true;
        }
        for at in named.iter().filter(|_| what == "whole") {
            let one = &mut self.all[*at];
            one.is_no_more = !["alias", "set", "duplicate", "withdraws", "removes"]
                .iter()
                .any(|role| one.has(role))
                && !one.is_fact();
        }
        self.is_whole(&seen);

        // Whatever was a thing is one still, and nothing else became one.
        let gone = |id: &String| self.at(id).is_some_and(|at| self.all[at].is_erased);
        let expected: BTreeSet<String> = before.into_iter().filter(|id| !gone(id)).collect();
        let now = self.newest();
        assert!(
            expected.is_subset(&now),
            "R1162: {seen}: {}",
            self.around(expected.difference(&now))
        );
        // One that was merged with what is gone now stands for itself (ask#R1140).
        let is_merged = |at: usize| {
            self.all
                .iter()
                .any(|one| one.has("duplicate") && one.links.iter().any(|(_, to)| *to == at))
        };
        let new: Vec<&String> = now
            .difference(&expected)
            .filter(|id| !self.at(id).is_some_and(is_merged))
            .collect();
        assert!(new.is_empty(), "R1160: {seen}: {}", self.around(new.into_iter()));

        self.is_named(&told, &named, &takes, what, &seen);
        let again = self.change(&request);
        assert_eq!(texts(&again["erased"]), BTreeSet::new(), "R413: {seen}");
        told
    }

    /// Some datums with whatever connects them, to see what went wrong.
    fn around<'a>(&self, ids: impl Iterator<Item = &'a String>) -> String {
        let mut told = String::new();
        for at in ids.filter_map(|id| self.at(id)) {
            let by = self
                .all
                .iter()
                .enumerate()
                .filter(|(_, one)| one.links.iter().any(|(_, to)| *to == at));
            told.push_str(&format!(
                "\n{at}: {:?}\nconnected by {:#?}",
                self.all[at],
                by.collect::<Vec<_>>()
            ));
        }
        told
    }

    fn newest(&self) -> BTreeSet<String> {
        let told = self.told(&json!({ "do": "newest", "most": 1000, "asked": { "view": self.view } }));
        let all = told["datums"].as_array().unwrap().iter().map(|one| text(&one["id"]));
        all.filter(|id| self.at(id).is_some()).collect()
    }

    /// Every datum says what it said, and one that was erased says nothing, wherever it is looked for.
    fn is_whole(&self, seen: &str) {
        let asked = json!({ "view": self.view });
        for (at, one) in self.all.iter().enumerate() {
            let held = self.told(&json!({ "do": "get", "ids": [one.id] }))["datums"][0].clone();
            assert_eq!(held["gone"] == "erased", one.is_erased, "R403: {seen}: {at} {one:?}");
            let mut links: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for (role, to) in one.links.iter().filter(|(role, _)| !one.is_erased || *role != "value") {
                links
                    .entry((*role).into())
                    .or_default()
                    .insert(self.all[*to].id.clone());
            }
            for (role, to) in links {
                assert_eq!(texts(&held["connects"][&role]), to, "R400: {seen}: {at} {one:?}");
            }
            let Some(word) = &one.text else { continue };
            if !one.is_erased {
                assert_eq!(held["content"], **word, "R400: {seen}: {at} {one:?}");
            }
            if !one.is_erased {
                continue;
            }
            for history in [false, true] {
                let found =
                    self.told(&json!({ "do": "search", "words": word, "history_too": history, "asked": asked }));
                assert_eq!(found["answers"][0]["count"], 0, "R1160: {seen}: {at} {one:?}: {found}");
            }
            assert!(!self.leads(word), "R1160: {seen}: {at} {one:?}");
        }
        // An alias leads only by what is still there.
        for (at, one) in self.all.iter().enumerate().filter(|(_, one)| !one.is_erased) {
            let connected: Vec<usize> = self.connecting(at, "alias").collect();
            if !connected.is_empty() && connected.iter().all(|by| self.all[*by].is_erased) {
                assert!(!self.leads(one.text.as_ref().unwrap()), "R1160: {seen}: {at} {one:?}");
            }
        }
    }

    fn leads(&self, word: &str) -> bool {
        let told = self.told(&json!({ "do": "alias", "alias": word, "asked": { "view": self.view } }));
        !told["datums"].as_array().unwrap().is_empty()
    }

    /// Whatever tells of what was named, or connects what was erased, and can still be read, is named as left.
    fn is_named(&self, told: &Value, named: &BTreeSet<usize>, takes: &BTreeSet<usize>, what: &str, seen: &str) {
        let left = texts(
            &told["left"]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| one["id"].clone())
                .collect(),
        );
        let mut expected = BTreeSet::new();
        for at in 0..self.all.len() {
            let one = &self.all[at];
            if one.is_erased || named.contains(&at) || !self.has_words(at) {
                continue;
            }
            let is_place = one.has("set") && one.text.is_none();
            let links = one.links.iter().any(|(_, to)| takes.contains(to));
            let is_because = takes
                .iter()
                .any(|taken| self.all[*taken].to("because").any(|reason| reason == at));
            let tells = what == "whole" && self.is_also_of(at, named) && !one.told().is_empty();
            let is_text = takes
                .iter()
                .any(|taken| self.all[*taken].to("alias").any(|text| text == at));
            let is_reason = what == "whole" && takes.iter().any(|taken| self.all[*taken].why == Some(at));
            if !is_place && (links || tells || is_text || is_reason || is_because) {
                expected.insert(one.id.clone());
            }
        }
        if told["more_left"] == false {
            let missing: Vec<_> = expected
                .difference(&left)
                .map(|id| (self.at(id), &self.all[self.at(id).unwrap()]))
                .collect();
            assert!(missing.is_empty(), "R432: {seen}: {missing:?}\n{told}");
        }
        for id in &left {
            let Some(at) = self.at(id) else {
                panic!("R432: {seen}: {id}: {told}")
            };
            let one = &self.all[at];
            assert!(!one.is_erased, "R432: {seen}: {one:?}");
        }
    }
}

/// The answer of a store, without the mark that its identities begin with.
fn plain(told: &Value) -> String {
    let words: Vec<String> = told
        .to_string()
        .split('"')
        .map(|one| match one.split_once('/') {
            Some((_, number)) if number.bytes().all(|one| one.is_ascii_digit()) => number.to_owned(),
            _ => one.to_owned(),
        })
        .collect();
    words.join("\"")
}

fn goes_well(seed: u64) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("a.dna");
    let stores: [Box<dyn Store>; 2] = [Box::new(Memory::default()), Box::new(Sqlite::open(&file).unwrap())];
    let mut worlds = stores.map(World::new);
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..4 {
        for _ in 0..5 + dice.roll(20) {
            let at = dice.0;
            for world in &mut worlds {
                dice.0 = at;
                world.grow(&mut dice);
            }
        }
        let at = dice.0;
        let told = worlds.each_mut().map(|world| {
            dice.0 = at;
            plain(&world.erase(&mut dice))
        });
        assert_eq!(told[0], told[1], "seed {seed}");
    }
    let all = worlds[1].all.clone();
    drop(worlds);
    let mut held = vec![];
    for one in std::fs::read_dir(folder.path()).unwrap() {
        held.extend(std::fs::read(one.unwrap().path()).unwrap());
    }
    let held = String::from_utf8_lossy(&held);
    for one in &all {
        let Some(word) = &one.text else { continue };
        assert_eq!(
            held.contains(word.as_str()),
            !one.is_erased,
            "R1160: seed {seed}: {one:?}"
        );
    }
}

#[test]
fn an_erasure_takes_what_it_says_and_nothing_that_another_datum_needs() {
    let number = |name: &str| std::env::var(name).ok().and_then(|all| all.parse().ok());
    let first = number("ERASED_FROM").unwrap_or(1);
    let worlds = number("ERASED_WORLDS").unwrap_or(40);
    for seed in first..first + worlds {
        if let Err(why) = std::panic::catch_unwind(|| goes_well(seed)) {
            eprintln!("seed {seed}");
            std::panic::resume_unwind(why);
        }
    }
}
