//! Compares the answers of this code with those of another build of DNA, over random stores. The other build is the
//! program `dna` of a commit whose answers are known to be right, such as the one before a change that only makes DNA
//! faster. It only runs by hand:
//!
//! ```text
//! cargo bench --bench compare -- <the other dna> [seconds] [seed] [part ...]
//! ```
//!
//! Each `part` is one that answers have now and the other build does not give, such as `takes_over`. It is left out.
//! `views.names` leaves out only the `names` of each item of `views`, which a build from before D162 does not give.
//! With `removed` among them, no thing and no note is removed, since the other build does not know what that means.
//! A correction of a removal then has no text and names something, because it would be a note otherwise.
//! Half of the stores are made mostly of edits that meet: plans, corrections and texts that rest on them, some by
//! somebody whom the view does not count. To see that a rule is covered at all, break it here and run this again.

use dna::{api, sqlite::Sqlite};
use serde_json::{json, Map, Value};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::Path,
    process::Command,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant, SystemTime},
};

/// The stores that are compared at the same time.
const WORKERS: u64 = 12;
const DAYS: [&str; 5] = ["2020-01-01", "2021-01-01", "2022-01-01", "2040-01-01", "2041-01-01"];

/// Whether some store made a difference, so that no more are begun.
static DIFFERS: AtomicBool = AtomicBool::new(false);

struct Dice(u64);

impl Dice {
    fn of(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % sides
    }

    fn one_in(&mut self, sides: usize) -> bool {
        self.of(sides) == 0
    }

    fn pick<'a>(&mut self, from: &'a [String]) -> &'a str {
        &from[self.of(from.len())]
    }

    /// Mostly one of the last, so that chains grow long.
    fn late<'a>(&mut self, from: &'a [String]) -> &'a str {
        let last = from.len().min(6);
        match self.one_in(3) {
            true => self.pick(from),
            false => &from[from.len() - 1 - self.of(last)],
        }
    }
}

/// The service of the other build, which is asked over one connection.
struct Other<'a> {
    program: &'a str,
    store: String,
    key: String,
    line: BufReader<TcpStream>,
}

impl<'a> Other<'a> {
    fn of(program: &'a str, store: &Path) -> Self {
        let store = store.to_str().unwrap().to_owned();
        let started = Command::new(program)
            .args(["--store", &store, "request", r#"{"do":"views"}"#])
            .output();
        assert!(started.unwrap().status.success(), "{program} does not start");
        let folder = std::fs::read_dir(Path::new(&store).parent().unwrap()).unwrap();
        let mut files = folder.map(|file| file.unwrap().path());
        let door = files
            .find(|file| file.extension().is_some_and(|end| end == "door"))
            .unwrap();
        let door: Value = serde_json::from_slice(&std::fs::read(door).unwrap()).unwrap();
        let line = TcpStream::connect(("127.0.0.1", door["port"].as_u64().unwrap() as u16)).unwrap();
        line.set_nodelay(true).unwrap();
        Other {
            program,
            store,
            key: door["key"].as_str().unwrap().into(),
            line: BufReader::new(line),
        }
    }

    fn ask(&mut self, request: &Value) -> Value {
        let (body, key) = (request.to_string(), &self.key);
        let port = self.line.get_ref().peer_addr().unwrap().port();
        let sent = format!(
            "POST /do HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: Bearer {key}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        self.line.get_mut().write_all(sent.as_bytes()).unwrap();
        let mut length = 0;
        loop {
            let mut row = String::new();
            self.line.read_line(&mut row).unwrap();
            if let Some(told) = row.to_lowercase().strip_prefix("content-length:") {
                length = told.trim().parse().unwrap();
            }
            if row.trim().is_empty() {
                break;
            }
        }
        let mut told = vec![0; length];
        self.line.read_exact(&mut told).unwrap();
        serde_json::from_slice(&told).unwrap()
    }
}

impl Drop for Other<'_> {
    fn drop(&mut self) {
        let _ = Command::new(self.program)
            .args(["--store", &self.store, "service", "stop"])
            .output();
    }
}

struct Both<'a> {
    new: Sqlite,
    old: Other<'a>,
    /// Which store this is, to make it again.
    seed: u64,
    left_out: &'a [String],
    asked: usize,
    answered: usize,
}

impl Both<'_> {
    /// Asks both, and stops at the first difference.
    fn ask(&mut self, request: Value) -> Value {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_micros() as i64;
        let read = serde_json::from_value(request.clone()).unwrap_or_else(|error| panic!("{error}: {request}"));
        let new = match api::run(&mut self.new, &read, now) {
            Ok(answer) => serde_json::to_value(answer).unwrap(),
            Err(failure) => serde_json::to_value(failure).unwrap(),
        };
        let (mut one, mut other) = (new.clone(), self.old.ask(&request));
        self.asked += 1;
        self.answered += usize::from(one.get("message").is_none());
        // A part that is left out can mention more datums, which then have names.
        if let (Some(names), Some(known)) = (
            one.get_mut("names").and_then(Value::as_object_mut),
            other["names"].as_object(),
        ) {
            names.retain(|id, _| self.left_out.is_empty() || known.contains_key(id));
        }
        even(&mut one, self.left_out);
        even(&mut other, self.left_out);
        if one != other {
            DIFFERS.store(true, Ordering::Relaxed);
            // Not an exit, so that each service is stopped.
            panic!(
                "store {} differs\n  {request}\n  now   {one}\n  other {other}",
                self.seed
            );
        }
        new
    }
}

/// Takes out what differs for no reason: when something was recorded, and the order of the removals of one datum.
fn even(value: &mut Value, left_out: &[String]) {
    match value {
        Value::Object(parts) => {
            parts.retain(|part, _| !left_out.contains(part));
            for (part, value) in parts {
                let inside = left_out.iter().filter_map(|out| out.strip_prefix(&format!("{part}.")));
                let inside: Vec<&str> = inside.collect();
                let items = value.as_array_mut().into_iter().flatten();
                for item in items.filter_map(Value::as_object_mut) {
                    item.retain(|name, _| !inside.contains(&name.as_str()));
                }
                if let ("removed_by", Some(removals)) = (part.as_str(), value.as_array_mut()) {
                    removals.sort_by_key(Value::to_string);
                }
                even(value, left_out);
            }
        }
        Value::Array(all) => all.iter_mut().for_each(|one| even(one, left_out)),
        Value::String(text) if text.len() == 27 && text.ends_with('Z') => *text = "a time".into(),
        _ => {}
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).filter(|arg| arg != "--bench").collect();
    let program = args.first().expect("the program to compare with");
    let number = |at: usize, or: u64| args.get(at).map_or(or, |arg| arg.parse().expect("a number"));
    let (seconds, first) = (number(1, 60), number(2, 1));
    let left_out = args.get(3..).unwrap_or_default();
    let until = Instant::now() + Duration::from_secs(seconds);
    let counts = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..WORKERS)
            .map(|worker| {
                scope.spawn(move || {
                    let mut counts = [0; 3];
                    for seed in (first + worker..).step_by(WORKERS as usize) {
                        let (asked, answered) = compare(program, seed, left_out);
                        counts = [counts[0] + 1, counts[1] + asked, counts[2] + answered];
                        if Instant::now() > until || DIFFERS.load(Ordering::Relaxed) {
                            break;
                        }
                    }
                    counts
                })
            })
            .collect();
        let all = workers.into_iter().map(|worker| worker.join().unwrap());
        all.fold([0; 3], |sum, one| [0, 1, 2].map(|at| sum[at] + one[at]))
    });
    let [stores, asked, answered] = counts;
    println!("no difference in {stores} stores: {asked} requests, of which {answered} were not refused");
}

fn compare(program: &str, seed: u64, left_out: &[String]) -> (usize, usize) {
    let folder = tempfile::tempdir().unwrap();
    let (here, there) = (folder.path().join("new.dna"), folder.path().join("old.dna"));
    let mut new = Sqlite::open(&here).unwrap();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_micros() as i64;
    let begin = json!({ "do": "new-view", "name": "one", "by": "me", "include": ["me"] });
    let begun = api::run(&mut new, &serde_json::from_value(begin).unwrap(), now).unwrap();
    let me = begun["by"].as_str().unwrap();
    // Both then give the same identities.
    drop(new);
    std::fs::copy(&here, &there).unwrap();
    let mut both = Both {
        new: Sqlite::open(&here).unwrap(),
        old: Other::of(program, &there),
        seed,
        left_out,
        asked: 0,
        answered: 0,
    };
    let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    dice.of(2);
    let mut cast = Cast::of(&mut both, me);
    match seed % 2 {
        0 => cast.edits_that_meet(&mut both, &mut dice),
        _ => cast.anything(&mut both, &mut dice),
    }
    for round in 0..3 {
        cast.ask(&mut both, &mut dice, round);
    }
    for _ in 0..12 {
        cast.edit(&mut both, &mut dice);
    }
    cast.ask(&mut both, &mut dice, 0);
    (both.asked, both.answered)
}

/// What a store has so far, by kind.
#[derive(Default)]
struct Cast {
    /// The view counts the first two of three.
    people: Vec<String>,
    view: String,
    things: Vec<String>,
    fields: Vec<String>,
    days: Vec<String>,
    all: Vec<String>,
    /// Those of `all` that only say something of others.
    telling: Vec<String>,
    /// Whether no thing and no note is removed, because the other build does not know that.
    spares_things: bool,
    facts: Vec<String>,
    removals: Vec<String>,
    answers: Vec<String>,
    /// The subject and the field of each fact.
    about: Map<String, Value>,
}

impl Cast {
    fn of(both: &mut Both<'_>, me: &str) -> Self {
        let mut cast = Cast {
            spares_things: both.left_out.iter().any(|part| part == "removed"),
            ..Cast::default()
        };
        let mut say = |by: &str, texts: &[&str]| {
            let datums: Vec<Value> = texts.iter().map(|text| json!({ "content": text })).collect();
            both.ask(json!({ "do": "capture", "by": by, "datums": datums }))
        };
        let people = say(me, &["ann", "bob"]);
        cast.people = [me].into_iter().chain(ids(&people)).map(Into::into).collect();
        let things = say(me, &["thing t0", "thing t1", "thing t2", "thing t3", "thing t4"]);
        cast.things = ids(&things).map(Into::into).collect();
        let fields = say(me, &["current", "every", "sum"]);
        cast.fields = ids(&fields).chain(["name"]).map(Into::into).collect();
        cast.days = ids(&say(me, &DAYS)).map(Into::into).collect();
        let include = &cast.people[..2];
        let reads = json!({ &cast.fields[1]: "every", &cast.fields[2]: "sum" });
        let view = both.ask(json!({ "do": "new-view", "name": "two", "by": me, "include": include, "reads": reads }));
        cast.view = view["view"].as_str().unwrap().into();
        cast.all.extend(cast.things.clone());
        cast
    }

    fn removable(&self) -> &[String] {
        match self.spares_things {
            true => &self.telling,
            false => &self.all,
        }
    }

    fn capture(&mut self, both: &mut Both<'_>, by: usize, datums: &[Value]) {
        let answer = both.ask(json!({ "do": "capture", "by": self.people[by], "datums": datums }));
        self.keep(both, &answer);
    }

    /// Takes in what a capture or an edit made.
    fn keep(&mut self, both: &mut Both<'_>, answer: &Value) {
        if answer.get("message").is_some() {
            return;
        }
        let recent = both.ask(json!({ "do": "recent", "most": 1 }));
        for one in recent["changes"][0]["datums"].as_array().into_iter().flatten() {
            let id = one["id"].as_str().unwrap().to_owned();
            let connects = &one["connects"];
            let any = |role: &str, of: &[String]| {
                let to = connects[role].as_array().into_iter().flatten();
                to.filter_map(Value::as_str).any(|to| of.iter().any(|one| one == to))
            };
            if connects.get("field").is_some() {
                self.about
                    .insert(id.clone(), json!([connects["subject"][0], connects["field"][0]]));
                self.facts.push(id.clone());
            }
            if connects.get("removes").is_some() || any("replaces", &self.removals) {
                self.removals.push(id.clone());
            }
            if connects.get("derived_from").is_some() || any("replaces", &self.answers) {
                self.answers.push(id.clone());
            }
            let telling = [
                "field",
                "set",
                "removes",
                "withdraws",
                "duplicate",
                "includes",
                "timeline",
            ];
            if telling.iter().any(|role| connects.get(role).is_some()) || self.removals.last() == Some(&id) {
                self.telling.push(id.clone());
            }
            self.all.push(id);
        }
    }

    fn fact(&self, dice: &mut Dice) -> Value {
        // Most is about one field of one thing.
        let thing = if dice.one_in(3) {
            dice.pick(&self.things)
        } else {
            &self.things[0]
        };
        let field = if dice.one_in(3) {
            dice.pick(&self.fields)
        } else {
            &self.fields[0]
        };
        let mut connects = json!({ "subject": thing, "field": field });
        if dice.one_in(3) {
            connects["starts_at"] = dice.pick(&self.days).into();
        }
        if dice.one_in(9) {
            connects["ends_at"] = dice.pick(&self.days).into();
        }
        if dice.one_in(8) {
            connects["claimed_in"] = self.things[4].as_str().into();
        }
        if dice.one_in(6) {
            connects["added_beside"] = field.into();
        }
        if dice.one_in(6) && !self.facts.is_empty() {
            connects["because"] = dice.late(&self.facts).into();
        }
        json!({ "content": dice.of(9), "connects": connects })
    }

    /// A fact of the same thing and field as another one, in a role to it.
    fn after(&self, dice: &mut Dice, role: &str) -> Value {
        let old = dice.late(&self.facts);
        let about = &self.about[old];
        let mut fact = json!({ "content": format!("thing {}", dice.of(9)), "connects": { "subject": about[0], "field": about[1] } });
        let mut to = vec![old];
        while dice.one_in(4) {
            to.push(dice.late(&self.facts));
        }
        to.dedup();
        fact["connects"][role] = to.into();
        if role == "follows" {
            fact["connects"]["starts_at"] = if dice.one_in(3) {
                dice.pick(&self.days)
            } else {
                "#recording"
            }
            .into();
            if dice.one_in(4) {
                fact["connects"]["added_beside"] = dice.pick(&self.facts).into();
            }
        }
        fact
    }

    /// Datums of every kind that DNA gives a meaning, also such that no command makes.
    fn anything(&mut self, both: &mut Both<'_>, dice: &mut Dice) {
        let steps = 10 + dice.of(60);
        // What a store is mostly about.
        let taste: Vec<usize> = (0..4).map(|_| dice.of(14)).collect();
        for _ in 0..steps {
            let mut datums = vec![];
            for _ in 0..if dice.one_in(5) { 3 } else { 1 } {
                let what = if dice.one_in(2) { taste[dice.of(4)] } else { dice.of(14) };
                let (has_facts, has_removals) = (!self.facts.is_empty(), !self.removals.is_empty());
                let mut datum = match what {
                    0 | 1 if has_facts => self.after(dice, "replaces"),
                    2 | 3 if has_facts => self.after(dice, "follows"),
                    4 if !self.removable().is_empty() => {
                        json!({ "connects": { "removes": dice.late(self.removable()) } })
                    }
                    5 if has_removals => {
                        let mut removal =
                            json!({ "content": "why", "connects": { "replaces": [dice.late(&self.removals)] } });
                        if dice.one_in(2) {
                            removal["connects"]["replaces"] =
                                json!([dice.late(&self.removals), dice.pick(&self.removals)]);
                        }
                        // One that has a text, or that names nothing, is a note too, and can be gone as one.
                        if self.spares_things {
                            removal["content"] = Value::Null;
                        }
                        let names = dice.one_in(2) || self.spares_things;
                        if names && !self.removable().is_empty() {
                            removal["connects"]["removes"] = dice.late(self.removable()).into();
                        }
                        removal
                    }
                    6 if has_removals => json!({ "connects": { "removes": dice.late(&self.removals) } }),
                    7 => json!({ "connects": { "duplicate": dice.pick(&self.things), "of": dice.pick(&self.things) } }),
                    8 => json!({ "connects": { "view": self.view, "includes": dice.pick(&self.people) } }),
                    9 => {
                        json!({ "content": "a text", "connects": { "derived_from": [dice.late(&self.all), dice.pick(&self.all)] } })
                    }
                    10 if has_facts => json!({ "connects": { "confirms": dice.late(&self.facts) } }),
                    11 => json!({ "connects": { "withdraws": dice.late(&self.all) } }),
                    12 => json!({ "connects": { "member": dice.pick(&self.things), "set": dice.pick(&self.things) } }),
                    13 if dice.one_in(4) => {
                        json!({ "connects": { "subject": self.things[4], "timeline": self.things[3] } })
                    }
                    _ => self.fact(dice),
                };
                if dice.one_in(8) && ![7, 8, 12, 13].contains(&what) {
                    datum["connects"]["starts_at"] = dice.pick(&self.days).into();
                }
                datums.push(datum);
            }
            let by = if dice.one_in(3) { dice.of(3) } else { 0 };
            self.capture(both, by, &datums);
        }
    }

    /// Few facts, on which plans, corrections and changes meet, with texts that rest on them.
    fn edits_that_meet(&mut self, both: &mut Both<'_>, dice: &mut Dice) {
        for at in 0..3 + dice.of(4) {
            let mut fact = json!({ "content": at, "connects": { "subject": self.things[0], "field": self.fields[3 * dice.of(2)] } });
            if dice.one_in(3) {
                fact["connects"]["starts_at"] = dice.pick(&self.days).into();
            }
            if !self.facts.is_empty() && dice.one_in(2) {
                fact["connects"]["derived_from"] = dice.late(&self.facts).into();
            }
            if !self.facts.is_empty() && dice.one_in(4) {
                fact["connects"]["added_beside"] = dice.late(&self.facts).into();
            }
            let by = if dice.one_in(3) { 2 } else { 0 };
            self.capture(both, by, &[fact]);
        }
        for _ in 0..3 + dice.of(14) {
            self.edit(both, dice);
        }
    }

    fn edit(&mut self, both: &mut Both<'_>, dice: &mut Dice) {
        let one = |dice: &mut Dice| match dice.one_in(3) && !self.answers.is_empty() {
            true => dice.late(&self.answers).to_owned(),
            false => dice.late(&self.facts).to_owned(),
        };
        if self.facts.is_empty() {
            return;
        }
        let first = one(dice);
        let mut edit =
            json!({ "do": "edit", "fact": first, "content": format!("e{}", dice.of(99)), "view": self.view });
        edit["by"] = self.people[if dice.one_in(6) { 2 } else { dice.of(2) }].as_str().into();
        match dice.of(5) {
            0 | 1 => edit["meaning"] = "recorded_wrongly".into(),
            2 | 3 => edit["meaning"] = "happened".into(),
            _ => {}
        }
        if dice.one_in(2) {
            edit["starts"] = dice.pick(&self.days).into();
        }
        if dice.one_in(2) {
            let also = one(dice);
            if also != first {
                edit["also"] = json!([{ "fact": also, "content": "also" }]);
            }
        }
        if dice.one_in(6) {
            edit["derived_from"] = json!([one(dice)]);
        }
        let answer = both.ask(edit);
        self.keep(both, &answer);
    }

    fn ask(&self, both: &mut Both<'_>, dice: &mut Dice, round: usize) {
        let mut asked = json!({ "view": self.view });
        let mut later = asked.clone();
        if round > 0 {
            if dice.one_in(2) {
                asked["recorded_by"] = dice.late(&self.all).into();
            }
            if dice.one_in(3) {
                asked["scopes"] = json!([null, self.things[4]]);
            }
            if dice.one_in(4) {
                asked["only"] = if dice.one_in(2) {
                    "every".into()
                } else {
                    json!([dice.pick(&self.people)])
                };
            }
            later = asked.clone();
            later["at"] = ["2020-06-01", "2021-06-01", "2040-06-01", "2050-01-01"][dice.of(4)].into();
        }
        for thing in &self.things {
            both.ask(json!({ "do": "state", "thing": thing, "others_too": true, "scopes_too": true, "asked": later }));
            both.ask(json!({ "do": "state", "thing": thing, "asked": asked }));
            both.ask(json!({ "do": "members", "set": thing, "fields": self.fields, "asked": later }));
            for role in ["subject", "member", "set", "of"] {
                let connects = json!([{ "role": role, "to": thing }]);
                both.ask(json!({ "do": "connecting", "connects": connects, "asked": later }));
                let part = json!({ "from": "last", "most": 3 });
                both.ask(json!({ "do": "connecting", "connects": connects, "merged_too": true, "part": part, "asked": later }));
            }
        }
        for words in ["thing", "why", "a text"] {
            both.ask(json!({ "do": "words", "words": words, "corrected_too": dice.one_in(2), "asked": later }));
            both.ask(
                json!({ "do": "search", "words": words, "history_too": dice.one_in(2), "most": 5, "asked": later }),
            );
        }
        for id in &self.all {
            both.ask(json!({ "do": "holding", "datums": [id], "asked": asked }));
        }
        for _ in 0..4 {
            both.ask(json!({ "do": "derived", "from": [dice.pick(&self.all)], "asked": asked }));
        }
        both.ask(json!({ "do": "newest", "most": 9, "fields": self.fields, "asked": later }));
        both.ask(json!({ "do": "derived", "asked": asked }));
        both.ask(json!({ "do": "fresh", "answers": self.answers, "asked": asked }));
        both.ask(json!({ "do": "get", "ids": self.all, "view": self.view }));
        both.ask(json!({ "do": "views" }));
    }
}

/// The identities that a capture gave.
fn ids(answer: &Value) -> impl Iterator<Item = &str> {
    answer["ids"].as_array().into_iter().flatten().filter_map(Value::as_str)
}
