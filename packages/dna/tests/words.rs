//! Finding datums by the words in them: `.agents/spec/store/ask` R935 to R942, K55, and what `forget` and `copy` say of
//! what is kept to find them. Everything is asked as a program asks it, of both stores where both can answer.

use dna::{api, memory::Memory, sqlite::Sqlite, store::Store};
use serde_json::{json, Value};
use std::{fs, path::Path};

const NOW: i64 = 1_800_000_000_000_000;

struct World<S: Store> {
    store: S,
    me: String,
    now: i64,
}

impl<S: Store> World<S> {
    fn new(store: S) -> Self {
        let mut world = World {
            store,
            me: String::new(),
            now: NOW,
        };
        let new_view = world.run(json!({ "do": "new-view", "name": "nb", "by": "me", "include": ["me"] }));
        world.me = text(&new_view["by"]);
        world
    }

    fn try_run(&mut self, mut request: Value) -> Result<Value, &'static str> {
        self.now += 1_000_000;
        let needs = ["capture", "edit", "remove"].iter().any(|one| request["do"] == *one);
        if needs && request["view"].is_null() {
            request["view"] = "nb".into();
        }
        let request = serde_json::from_value(request).unwrap();
        api::run(&mut self.store, &request, self.now).map_err(|failure| failure.cause)
    }

    fn run(&mut self, request: Value) -> Value {
        let asked = request.to_string();
        self.try_run(request).unwrap_or_else(|cause| panic!("{asked}: {cause}"))
    }

    fn capture(&mut self, datums: Value) -> Value {
        let by = self.me.clone();
        self.run(json!({ "do": "capture", "by": by, "datums": datums }))
    }

    /// Captures in another view, which the one that is asked does not have.
    fn capture_elsewhere(&mut self, datums: Value) {
        let by = self.me.clone();
        let _ = self.try_run(json!({ "do": "new-view", "name": "elsewhere", "by": by }));
        self.run(json!({ "do": "capture", "by": by, "datums": datums, "view": "elsewhere" }));
    }

    /// Captures one datum, and gives its identity.
    fn add(&mut self, datum: Value) -> String {
        text(&self.capture(json!([datum]))["ids"][0])
    }

    fn say(&mut self, said: &str) -> String {
        self.add(json!({ "content": said }))
    }

    /// A question for words, with whatever else is given.
    fn words(&mut self, words: &str, more: Value) -> Value {
        let mut request = json!({ "do": "words", "words": words, "asked": { "view": "nb" } });
        for (name, value) in more.as_object().into_iter().flatten() {
            match name.as_str() {
                "asked" => {
                    for (name, value) in value.as_object().unwrap() {
                        request["asked"][name] = value.clone();
                    }
                }
                _ => request[name] = value.clone(),
            }
        }
        self.run(request)
    }

    /// The texts that match in the first scope that is asked about.
    fn found(&mut self, words: &str) -> Vec<String> {
        contents(&self.words(words, json!({})))
    }

    fn point(&mut self) -> String {
        text(&self.run(json!({ "do": "about" }))["last"]["id"])
    }
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_else(|| panic!("{value}")).to_owned()
}

fn contents(answer: &Value) -> Vec<String> {
    let datums = answer["answers"][0]["datums"].as_array().unwrap();
    datums.iter().map(|datum| text(&datum["content"])).collect()
}

fn next(answer: &Value) -> Option<String> {
    answer["answers"][0]["next"].as_str().map(Into::into)
}

/// Runs a test against each of the two stores.
macro_rules! both {
    ($($name:ident),*) => {
        mod in_memory {
            $(#[test] fn $name() { super::$name(super::World::new(dna::memory::Memory::default())) })*
        }
        mod in_sqlite {
            $(#[test] fn $name() {
                let folder = tempfile::tempdir().unwrap();
                let store = dna::sqlite::Sqlite::open(&folder.path().join("a.dna")).unwrap();
                super::$name(super::World::new(store));
                // What is kept to find them still fits the datums.
                let store = dna::sqlite::Sqlite::open(&folder.path().join("a.dna")).unwrap();
                let checked = dna::store::Store::check(&store).unwrap();
                assert!(checked.is_whole(), "R946: {checked:?}");
            })*
        }
    };
}

both!(
    a_word_is_found_as_k55_says,
    a_match_is_the_datum_that_says_the_words,
    what_is_corrected_is_not_found_by_its_old_words,
    what_is_erased_is_no_match_at_any_point,
    a_question_for_words_keeps_to_its_scope_and_world_time,
    matches_come_in_parts_the_newest_first,
    a_part_ends_after_ten_thousand_that_are_no_match,
    a_dropped_fact_that_could_have_matched_is_told,
    a_part_says_no_more_when_nothing_is_left
);

fn a_word_is_found_as_k55_says<S: Store>(mut w: World<S>) {
    let texts = [
        "東京DNA会議",
        "ΟΔΟΣ Αθηνών",
        "οδος",
        "STRASSE",
        "die straße",
        "हिन्दी",
        "Two starters 🎉",
        "sourdough",
        "東京で会議室を予約した",
        "会議、室",
        "cyberuni/dna#12",
        "Café ＤＮＡ",
    ];
    for said in texts {
        w.say(said);
    }
    assert_eq!(w.found("DNA"), ["Café ＤＮＡ", "cyberuni/dna#12", "東京DNA会議"]);
    assert_eq!(w.found("οδος"), ["οδος", "ΟΔΟΣ Αθηνών"]);
    assert_eq!(w.found("ΟΔΟΣ"), ["οδος", "ΟΔΟΣ Αθηνών"]);
    assert_eq!(w.found("straße"), ["die straße", "STRASSE"]);
    assert_eq!(w.found("STRASSE"), ["die straße", "STRASSE"]);
    assert_eq!(w.found("हि"), ["हिन्दी"]);
    assert_eq!(w.found("दी"), [""; 0]);
    assert_eq!(w.found("start"), ["Two starters 🎉"]);
    assert_eq!(w.found("dough"), [""; 0]);
    assert_eq!(w.found("starters two"), ["Two starters 🎉"]);
    assert_eq!(w.found("会議"), ["会議、室", "東京で会議室を予約した", "東京DNA会議"]);
    assert_eq!(w.found("会議室"), ["東京で会議室を予約した"]);
    assert_eq!(w.found("室"), ["会議、室", "東京で会議室を予約した"]);
    assert_eq!(w.found("予約した"), ["東京で会議室を予約した"]);
    assert_eq!(w.found("cafe 12"), [""; 0]);
    assert_eq!(w.found("cafe"), ["Café ＤＮＡ"]);
    assert_eq!(w.found("dna 12"), ["cyberuni/dna#12"]);
    // A word can be longer than any index keeps, and a question can have more words than one asks an index for.
    let long = format!("{}end", "a".repeat(40_000));
    let many: String = (0..400).map(|at| format!("w{at} ")).collect();
    w.say(&long);
    w.say(&many);
    assert_eq!(w.found(&long), [long.as_str()]);
    assert_eq!(w.found(&format!("{long}x")), [""; 0]);
    assert_eq!(w.found(&many), [many.as_str()]);
    assert_eq!(w.found(&format!("{many} w400")), [""; 0]);
    for none in ["", "!?", "🎉", "❤\u{fe0f}", "_ - \""] {
        let refused = w.try_run(json!({ "do": "words", "words": none, "asked": { "view": "nb" } }));
        assert_eq!(refused, Err("not-understood"), "R939: {none:?}");
    }
    // Nothing that means something to an index does so here.
    for odd in [
        "\"starters\" OR dough",
        "starters*",
        "NOT starters",
        "a:b",
        "( )starters",
    ] {
        w.words(odd, json!({}));
    }
}

fn a_match_is_the_datum_that_says_the_words<S: Store>(mut w: World<S>) {
    let made = w.capture(json!([
        { "key": "thing" },
        { "content": "Bread notes", "connects": { "subject": "#thing", "field": "dna:name" } },
        { "content": "feed the bread", "connects": { "subject": "#thing", "field": "dna:text" } },
        { "key": "alias", "content": "list:bread" },
        { "connects": { "alias": "#alias", "of": "#thing" } },
        { "content": 30, "connects": { "subject": "#thing", "field": "dna:name", "because": "#why" } },
        { "key": "why", "content": "bread is slow" },
        { "content": "kept: bread rises", "connects": { "derived_from": "#thing" } },
    ]));
    let (thing, me) = (text(&made["keys"]["thing"]), w.me.clone());
    let answer = w.words("bread", json!({}));
    assert_eq!(
        contents(&answer),
        [
            "kept: bread rises",
            "bread is slow",
            "list:bread",
            "feed the bread",
            "Bread notes"
        ],
        "R935, R936"
    );
    let fact = &answer["answers"][0]["datums"][3];
    assert_eq!(fact["connects"]["subject"][0], thing.as_str(), "R936");
    assert_eq!(fact["recording"]["by"], me.as_str(), "R936");
    assert_eq!((&fact["corrected"], &fact["corrected_by"]), (&json!(false), &json!([])));
    assert_eq!(answer["answers"][0]["history_dropped"], false);
    assert_eq!(answer["answers"][0]["more"], false, "R938");
    // A recording says its time, and a word of the vocabulary its name. Neither has a recording.
    assert_eq!(w.found("2027"), [""; 0], "R935");
    assert_eq!(w.found("subject"), [""; 0], "R935");
    assert_eq!(w.found("zzz"), [""; 0], "R938");
    assert_eq!(next(&w.words("zzz", json!({}))), None, "R938");
    // What another view has, until the whole store is asked.
    w.capture_elsewhere(json!([{ "content": "bread is bad" }]));
    assert_eq!(w.found("bad"), [""; 0], "R935");
    let every = json!({ "asked": { "only": "every" } });
    assert_eq!(contents(&w.words("bad", every)), ["bread is bad"], "R935");
}

fn what_is_corrected_is_not_found_by_its_old_words<S: Store>(mut w: World<S>) {
    let note = w.say("thing");
    let fact = w.add(json!({ "content": "the oldword", "connects": { "subject": note, "field": "dna:text" } }));
    let before = w.point();
    let by = w.me.clone();
    w.run(
        json!({ "do": "edit", "fact": fact, "content": "the newword", "meaning": "recorded_wrongly", "by": by,
                  "view": "nb" }),
    );
    assert_eq!(w.found("oldword"), [""; 0], "R935");
    assert_eq!(w.found("newword"), ["the newword"], "R935");
    let too = w.words("the", json!({ "corrected_too": true }));
    assert_eq!(contents(&too), ["the newword", "the oldword"], "R935");
    assert_eq!(too["answers"][0]["datums"][1]["corrected"], true);
    assert_eq!(
        too["answers"][0]["datums"][1]["corrected_by"].as_array().unwrap().len(),
        1
    );
    // At an earlier point it held, and the later words were not there.
    let then = json!({ "asked": { "recorded_by": before } });
    assert_eq!(contents(&w.words("oldword", then.clone())), ["the oldword"], "R935");
    assert_eq!(contents(&w.words("newword", then)), [""; 0], "R935");
    // A withdrawal is taken back.
    let said = w.say("a passing remark");
    let withdrawn = w.add(json!({ "connects": { "withdraws": said } }));
    assert_eq!(w.found("passing"), [""; 0]);
    w.add(json!({ "connects": { "withdraws": withdrawn } }));
    assert_eq!(w.found("passing"), ["a passing remark"]);
}

fn what_is_erased_is_no_match_at_any_point<S: Store>(mut w: World<S>) {
    let gone = w.say("quokka secret");
    w.say("quokka stays");
    let before = w.point();
    let by = w.me.clone();
    w.run(json!({ "do": "erase", "datums": [gone], "by": by }));
    let asked = [
        json!({}),
        json!({ "corrected_too": true }),
        json!({ "asked": { "recorded_by": before } }),
    ];
    for more in asked {
        let answer = w.words("quokka", more);
        assert_eq!(contents(&answer), ["quokka stays"], "R935, E878");
        assert_eq!(
            answer["answers"][0]["history_dropped"], false,
            "R940: erased is not dropped"
        );
    }
}

fn a_question_for_words_keeps_to_its_scope_and_world_time<S: Store>(mut w: World<S>) {
    let story = w.say("the long road");
    let date = w.say("2026-03-01");
    w.say("a dragon in the world");
    w.add(json!({ "content": "a dragon in the story", "connects": { "claimed_in": story } }));
    let thing = w.say("thing");
    w.add(json!({ "content": "a dragon from march",
                  "connects": { "subject": thing, "field": "dna:text", "starts_at": date } }));
    assert_eq!(
        w.found("dragon"),
        ["a dragon from march", "a dragon in the world"],
        "R935"
    );
    let scoped = json!({ "asked": { "scopes": [story] } });
    assert_eq!(contents(&w.words("dragon", scoped)), ["a dragon in the story"], "R935");
    let both = w.words("dragon", json!({ "asked": { "scopes": [null, story] } }));
    assert_eq!(both["answers"].as_array().unwrap().len(), 2);
    assert_eq!(both["answers"][1]["scope"], story.as_str());
    assert_eq!(both["answers"][1]["datums"][0]["content"], "a dragon in the story");
    let early = json!({ "asked": { "at": "2026-01-01" } });
    assert_eq!(
        contents(&w.words("dragon", early)),
        ["a dragon in the world"],
        "R935, R258"
    );
}

/// Reads every part from one end, and gives the texts in the order they came.
fn read_all<S: Store>(
    w: &mut World<S>,
    words: &str,
    from: &str,
    most: usize,
    mut between: impl FnMut(&mut World<S>),
) -> Vec<String> {
    let mut all = vec![];
    let mut from = from.to_owned();
    loop {
        let answer = w.words(words, json!({ "part": { "from": from, "most": most } }));
        all.extend(contents(&answer));
        assert_eq!(answer["answers"][0]["more"], next(&answer).is_some(), "R271");
        match next(&answer) {
            Some(next) => from = next,
            None => return all,
        }
        between(w);
    }
}

fn matches_come_in_parts_the_newest_first<S: Store>(mut w: World<S>) {
    let datums: Vec<Value> = (0..250).map(|at| json!({ "content": format!("loaf n{at}") })).collect();
    w.capture(datums.into());
    let newest_first: Vec<String> = (0..250).rev().map(|at| format!("loaf n{at}")).collect();
    let oldest_first: Vec<String> = newest_first.iter().rev().cloned().collect();

    let first = w.words("loaf", json!({}));
    assert_eq!(contents(&first), newest_first[..100], "R936");
    let second = w.words("loaf", json!({ "part": { "from": next(&first) } }));
    assert_eq!(contents(&second), newest_first[100..200], "R936");
    let third = w.words("loaf", json!({ "part": { "from": next(&second), "most": 50 } }));
    assert_eq!(contents(&third), newest_first[200..]);
    assert_eq!(next(&third), None, "R271: a part that is full and last says so");
    let last = w.words("loaf", json!({ "part": { "from": "last", "most": 3 } }));
    assert_eq!(contents(&last), oldest_first[..3], "R936");

    // Another number is the same question, and so are the same words written another way.
    let from = next(&first).unwrap();
    let again = w.words("LOAF loaf", json!({ "part": { "from": from, "most": 2 } }));
    assert_eq!(contents(&again), newest_first[100..102], "R274");
    for (words, more) in [
        ("loa", json!({})),
        ("loaf n1", json!({})),
        ("loaf", json!({ "corrected_too": true })),
        ("loaf", json!({ "asked": { "only": "every" } })),
    ] {
        let mut request = json!({ "do": "words", "words": words, "asked": { "view": "nb" }, "part": { "from": from } });
        for (name, value) in more.as_object().unwrap() {
            match name.as_str() {
                "asked" => request["asked"]["only"] = value["only"].clone(),
                _ => request[name] = value.clone(),
            }
        }
        assert_eq!(
            w.try_run(request),
            Err("another-question"),
            "R936, E234: {words} {more}"
        );
    }
    let made_up = json!({ "do": "words", "words": "loaf", "asked": { "view": "nb" }, "part": { "from": "e...1.1.0" } });
    assert_eq!(w.try_run(made_up), Err("another-question"), "E234");

    // Others capture while the parts are read. None is given twice or left out.
    let mut added = 0;
    let mut capture = |w: &mut World<S>| {
        w.say(&format!("loaf late{added}"));
        added += 1;
    };
    assert_eq!(
        read_all(&mut w, "loaf", "first", 40, &mut capture),
        newest_first,
        "R272, R273"
    );
    // From the other end, what is new is still ahead.
    let now: Vec<String> = read_all(&mut w, "loaf", "last", 1000, |_| {});
    let from_last = read_all(&mut w, "loaf", "last", 100, |w| {
        if added < 10 {
            w.say(&format!("loaf late{added}"));
            added += 1;
        }
    });
    assert_eq!(from_last[..now.len()], now[..], "R273");
    assert_eq!(from_last.len(), 250 + added, "R273");
}

fn a_part_ends_after_ten_thousand_that_are_no_match<S: Store>(mut w: World<S>) {
    w.say("grain oldest");
    let many = |w: &mut World<S>, count: usize| {
        let datums: Vec<Value> = (0..count).map(|_| json!({ "content": "grain elsewhere" })).collect();
        w.capture_elsewhere(datums.into());
    };
    many(&mut w, 10_000);
    w.say("grain newest");

    let first = w.words("grain", json!({}));
    assert_eq!(contents(&first), ["grain newest"], "R937");
    assert_eq!(first["answers"][0]["more"], true, "R937");
    let second = w.words("grain", json!({ "part": { "from": next(&first) } }));
    assert_eq!(contents(&second), ["grain oldest"], "R937");
    assert_eq!(next(&second), None, "R938");
    let oldest = w.words("grain", json!({ "part": { "from": "last" } }));
    assert_eq!(contents(&oldest), ["grain oldest"], "R937");
    let rest = w.words("grain", json!({ "part": { "from": next(&oldest) } }));
    assert_eq!(contents(&rest), ["grain newest"], "R937");

    // A part can give none, and still go on.
    many(&mut w, 10_001);
    let empty = w.words("grain", json!({ "part": { "most": 1 } }));
    assert_eq!(contents(&empty), [""; 0], "R937");
    assert_eq!(empty["answers"][0]["more"], true, "R937");
    assert_eq!(
        read_all(&mut w, "grain", "first", 1, |_| {}),
        ["grain newest", "grain oldest"],
        "R937: each match that is left, once"
    );
    // Nothing is left after the ten thousandth.
    many(&mut w, 10_000);
    let nothing = w.words("elsewhere", json!({}));
    assert_eq!(nothing["answers"][0]["more"], true);
    let all = read_all(&mut w, "elsewhere", "first", 100, |_| {});
    assert_eq!(all, [""; 0], "R937, R938");
}

fn a_dropped_fact_that_could_have_matched_is_told<S: Store>(mut w: World<S>) {
    let note = w.say("note");
    let me = w.me.clone();
    // Only who set up the first view may drop, and only where a schema allows it.
    w.run(json!({ "do": "new-view", "name": "may", "by": me, "include": ["nb"], "may_drop": [note] }));
    let thing = w.say("thing");
    let story = w.say("the long road");
    w.say("unrelated words");
    let early = w.point();
    let fact = w.add(json!({ "content": "zebra draft", "connects": { "subject": thing, "field": note } }));
    let before = w.point();
    w.run(
        json!({ "do": "edit", "fact": fact, "content": "final note", "meaning": "recorded_wrongly", "by": me,
                  "view": "nb" }),
    );
    let told = |w: &mut World<S>, words: &str, more: Value| {
        w.words(words, more)["answers"][0]["history_dropped"].as_bool().unwrap()
    };
    let too = json!({ "corrected_too": true });
    assert!(!told(&mut w, "zebra", too.clone()), "R940: nothing is dropped yet");
    let dropped = w.run(json!({ "do": "drop", "by": me, "view": "may" }));
    assert_eq!(dropped["dropped"], json!([fact]));
    assert_eq!(w.found("zebra"), [""; 0], "R935");
    // Corrected, so no match of a plain question, whatever it said.
    assert!(!told(&mut w, "zebra", json!({})), "R940");
    assert_eq!(contents(&w.words("zebra", too.clone())), [""; 0], "R935");
    for words in ["zebra", "unrelated", "nothing"] {
        assert!(told(&mut w, words, too.clone()), "R940, E879: {words}");
    }
    let part = w.words("n", json!({ "corrected_too": true, "part": { "most": 1 } }));
    let on = json!({ "corrected_too": true, "part": { "from": next(&part), "most": 1 } });
    assert!(told(&mut w, "n", on), "R940: in every part");
    let then = json!({ "asked": { "recorded_by": before } });
    assert!(told(&mut w, "zebra", then), "R940: it held then, and was not corrected");
    let earlier = json!({ "corrected_too": true, "asked": { "recorded_by": early } });
    assert!(!told(&mut w, "zebra", earlier), "R940: it was not recorded yet");
    let scoped = json!({ "corrected_too": true, "asked": { "scopes": [story] } });
    assert!(!told(&mut w, "zebra", scoped), "R940: in a scope");
}

/// A store that the program from before words were kept wrote.
fn old_store(folder: &Path, name: &str) -> std::path::PathBuf {
    let place = folder.join(name);
    fs::copy(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/before-words.dna"),
        &place,
    )
    .unwrap();
    place
}

/// Opens a copy of the old store as the one who runs it.
fn old_world(folder: &Path, name: &str) -> World<Sqlite> {
    let store = Sqlite::open(&old_store(folder, name)).unwrap();
    let mut w = World {
        store,
        me: String::new(),
        now: NOW * 2,
    };
    w.me = text(&w.run(json!({ "do": "about" }))["last"]["by"]);
    w
}

/// Every answer that the old store is asked for, part by part where there are parts.
fn answers(w: &mut World<Sqlite>) -> Vec<Value> {
    let story = text(&w.words("dragon", json!({ "asked": { "scopes": ["dna:subject"] } }))["answers"][0]["scope"]);
    assert_eq!(story, "dna:subject");
    let mut all = vec![];
    for words in [
        "starter",
        "DNA",
        "οδος",
        "straße",
        "दी",
        "हि",
        "会議",
        "会議室",
        "oldword",
        "newword",
        "zebra",
        "final",
        "quokka",
        "marmalade",
        "the long",
        "s",
        "nothing",
        "captured",
    ] {
        for corrected_too in [false, true] {
            for from in ["first", "last"] {
                let mut from = from.to_owned();
                loop {
                    let more = json!({ "corrected_too": corrected_too, "part": { "from": from, "most": 2 },
                                       "asked": { "only": "every" } });
                    let answer = w.words(words, more);
                    all.push(answer["answers"].clone());
                    match next(&answer) {
                        Some(next) => from = next,
                        None => break,
                    }
                }
            }
        }
    }
    let name = "dna:name".to_owned();
    for asked in [
        json!({ "words": "s" }),
        json!({ "words": "dna" }),
        json!({ "words": "newword" }),
        json!({ "words": "oldword", "history_too": true }),
        json!({ "words": "οδος" }),
        json!({ "facts": [{ "field": name, "content": "ADA" }] }),
        json!({ "words": "nothing" }),
    ] {
        let mut request = asked;
        request["do"] = "search".into();
        request["asked"] = json!({ "view": "nb", "only": "every" });
        all.push(w.run(request)["answers"].clone());
    }
    all
}

#[test]
fn a_store_from_before_words_were_kept_answers_the_same_while_it_is_prepared() {
    let folder = tempfile::tempdir().unwrap();
    let mut done = old_world(folder.path(), "done.dna");
    assert!(done.store.is_raised);
    while done.store.prepare_words(1000).unwrap() {}
    assert!(!done.store.prepare_words(1000).unwrap());
    let expected = answers(&mut done);
    assert_eq!(contents(&done.words("DNA", json!({}))), ["東京DNA会議"]);
    assert!(expected.iter().any(|answer| answer[0]["history_dropped"] == true));
    let searches: Vec<_> = expected[expected.len() - 7..]
        .iter()
        .map(|all| all[0]["count"].as_u64())
        .collect();
    assert!(
        searches[..5].iter().all(|count| *count > Some(0)),
        "R1071: {searches:?}"
    );
    assert_eq!(searches[6], Some(0), "R1070");

    let mut slow = old_world(folder.path(), "slow.dna");
    let mut steps = 0;
    loop {
        assert_eq!(answers(&mut slow), expected, "R941, E880: after {steps} steps");
        let checked = slow.store.check().unwrap();
        assert!(checked.is_whole(), "R946: {checked:?}");
        steps += 1;
        if !slow.store.prepare_words(3).unwrap() {
            break;
        }
    }
    assert!(steps > 5);
    assert_eq!(answers(&mut slow), expected, "R941");
    assert!(slow.store.check().unwrap().is_whole());
}

/// What is done to a store while it is prepared has the same outcome as on one that is prepared.
/// F7 of the review: that there may be more is said only when something is left to look at.
fn a_part_says_no_more_when_nothing_is_left<S: Store>(mut w: World<S>) {
    for count in [9_999, 1] {
        let datums: Vec<Value> = (0..count).map(|_| json!({ "content": "grain elsewhere" })).collect();
        w.capture_elsewhere(datums.into());
    }
    for part in [json!({}), json!({ "most": 1 }), json!({ "from": "last" })] {
        let told = w.words("grain", json!({ "part": part }));
        assert_eq!(contents(&told), [""; 0], "R938");
        assert_eq!(told["answers"][0]["more"], false, "R937, R938: {part}");
        assert_eq!(next(&told), None, "R938: {part}");
    }
    w.say("flour");
    let full = w.words("flour", json!({ "part": { "most": 1 } }));
    assert_eq!(contents(&full), ["flour"]);
    assert_eq!(full["answers"][0]["more"], false, "R936");
}

/// A step ends after about 1 MB of text, so that no request waits long for it, and a longer text goes alone.
#[test]
fn a_step_of_preparing_is_bounded_by_the_size_of_the_texts() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let mut w = World::new(Sqlite::open(&place).unwrap());
    w.say("needle oldest");
    w.say(&"hay ".repeat(600_000));
    for _ in 0..4 {
        w.say(&format!("needle {}", "straw ".repeat(100_000)));
    }
    w.say("needle newest");
    drop(w.store);
    let file = rusqlite::Connection::open(&place).unwrap();
    file.execute("update prepared set rule = 'another'", []).unwrap();
    let left = || {
        file.query_row("select upto from prepared", [], |row| row.get::<_, i64>(0))
            .unwrap()
    };
    let mut store = Sqlite::open(&place).unwrap();
    let mut before = left();
    let mut steps = vec![];
    while {
        let more = store.prepare_words(1000).unwrap();
        steps.push(before - left());
        before = left();
        more
    } {}
    assert_eq!(left(), 0);
    // The newest short text with one long one, each further long one alone, the longest alone, and then all the rest.
    assert_eq!(steps.len(), 6, "{steps:?}");
    assert!(steps[..5].iter().all(|taken| *taken <= 4), "{steps:?}");
    w.store = store;
    assert_eq!(
        w.words("needle", json!({}))["answers"][0]["datums"]
            .as_array()
            .unwrap()
            .len(),
        6
    );
    assert!(w.store.check().unwrap().is_whole(), "R946");
}

/// An erasure of many writes the index anew, with a setting of the index changed meanwhile. What stops it half way takes
/// that back.
#[test]
fn an_erasure_of_many_that_is_stopped_leaves_the_index_as_it_was() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let mut w = World::new(Sqlite::open(&place).unwrap());
    let datums: Vec<Value> = (0..600).map(|at| json!({ "content": secret(at) })).collect();
    let ids = w.capture(datums.into())["ids"].clone();
    let file = rusqlite::Connection::open(&place).unwrap();
    let secure = || {
        let asked = "select v from words_config where k = 'secure-delete'";
        file.query_row(asked, [], |row| row.get::<_, i64>(0)).unwrap()
    };
    file.execute_batch(
        "create trigger stop before insert on erasing when (select count(*) from erasing) > 500
         begin select raise(abort, 'stopped'); end",
    )
    .unwrap();
    let by = w.me.clone();
    assert!(w.try_run(json!({ "do": "erase", "datums": ids, "by": by })).is_err());
    assert_eq!(secure(), 1, "R400");
    assert!(w.store.check().unwrap().is_whole());
    file.execute_batch("drop trigger stop").unwrap();

    // The connection that was stopped takes words out as before.
    w.run(json!({ "do": "erase", "datums": [ids[0]], "by": by }));
    assert_eq!(places(folder.path(), secret(0).as_bytes()), 0, "R400");
    w.run(json!({ "do": "erase", "datums": ids.as_array().unwrap()[1..500], "by": by }));
    assert_eq!(secure(), 1, "R400");
    for at in 0..500 {
        assert_eq!(places(folder.path(), &secret(at).as_bytes()[..8]), 0, "R400: {at}");
    }
    assert!(w.store.check().unwrap().is_whole());
}

#[test]
fn a_store_that_is_being_prepared_takes_captures_erasures_and_drops() {
    let folder = tempfile::tempdir().unwrap();
    let change = |w: &mut World<Sqlite>, step: &mut dyn FnMut(&mut World<Sqlite>)| {
        let by = w.me.clone();
        let newest = text(&w.words("marmalade", json!({}))["answers"][0]["datums"][0]["id"]);
        let oldest = text(&w.words("sourdough", json!({}))["answers"][0]["datums"][0]["id"]);
        step(w);
        w.say("a later starter");
        step(w);
        w.run(json!({ "do": "erase", "datums": [newest], "by": by }));
        step(w);
        w.run(json!({ "do": "erase", "datums": [oldest], "by": by }));
        step(w);
        let edited = text(&w.words("newword", json!({}))["answers"][0]["datums"][0]["id"]);
        w.run(
            json!({ "do": "edit", "fact": edited, "content": "the lastword starter", "meaning": "recorded_wrongly",
                      "by": by, "view": "nb" }),
        );
        step(w);
        let note = text(&w.words("final", json!({}))["answers"][0]["datums"][0]["id"]);
        w.run(
            json!({ "do": "edit", "fact": note, "content": "very final note", "meaning": "recorded_wrongly",
                      "by": by, "view": "nb" }),
        );
        let dropped = w.run(json!({ "do": "drop", "by": by, "view": "nb" }));
        assert_eq!(dropped["dropped"], json!([note]));
        step(w);
    };
    let mut done = old_world(folder.path(), "done.dna");
    while done.store.prepare_words(1000).unwrap() {}
    change(&mut done, &mut |_| {});
    let expected = answers(&mut done);

    for size in [1, 4, 9] {
        let mut slow = old_world(folder.path(), &format!("slow-{size}.dna"));
        change(&mut slow, &mut |w| {
            w.store.prepare_words(size).unwrap();
            assert!(w.store.check().unwrap().is_whole(), "R946");
        });
        assert_eq!(answers(&mut slow), expected, "R941: {size}");
        while slow.store.prepare_words(size).unwrap() {
            assert!(slow.store.check().unwrap().is_whole(), "R946");
        }
        assert_eq!(answers(&mut slow), expected, "R941: {size}");
        assert!(slow.store.check().unwrap().is_whole(), "R946");
    }
}

/// How often some bytes are in any file of a folder.
fn places(folder: &Path, part: &[u8]) -> usize {
    let entries = fs::read_dir(folder).unwrap();
    entries
        .map(|entry| {
            let bytes = fs::read(entry.unwrap().path()).unwrap();
            bytes.windows(part.len()).filter(|one| *one == part).count()
        })
        .sum()
}

/// 14 letters that no other text has.
fn secret(of: usize) -> String {
    let mut state = (of as u64 + 7).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    (0..14)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            char::from(b'a' + (state % 26) as u8)
        })
        .collect()
}

/// SQLite keeps a list of the pages of the index, with the beginning of the first word of each, which the bytes of a
/// random word do not always show. These are those that no word that stays begins with.
fn unfounded(store: &Path) -> Vec<String> {
    let file = rusqlite::Connection::open(store).unwrap();
    file.execute_batch("create virtual table temp.stays using fts5vocab(main, words, row)")
        .unwrap();
    let mut listed = file.prepare("select term from words_idx").unwrap();
    let listed = listed.query_map([], |row| Ok(row.get_ref(0)?.as_bytes()?.to_vec()));
    let listed: Vec<Vec<u8>> = listed.unwrap().map(Result::unwrap).collect();
    let mut words = file.prepare("select cast(term as blob) from temp.stays").unwrap();
    let words = words.query_map([], |row| row.get::<_, Vec<u8>>(0)).unwrap();
    let words: Vec<Vec<u8>> = words.map(Result::unwrap).collect();
    let stays = |beginning: &[u8]| {
        let at = words.partition_point(|word| word.as_slice() < beginning);
        words.get(at).is_some_and(|word| word.starts_with(beginning))
    };
    listed
        .iter()
        .filter_map(|term| term.get(1..))
        .filter(|beginning| !beginning.is_empty() && !stays(beginning))
        .map(|beginning| String::from_utf8_lossy(beginning).into_owned())
        .collect()
}

#[test]
fn no_word_of_an_erased_or_a_dropped_datum_is_in_any_file() {
    let folder = tempfile::tempdir().unwrap();
    let store = Sqlite::open(&folder.path().join("a.dna")).unwrap();
    let mut w = World::new(store);
    let note = w.say("note");
    let me = w.me.clone();
    w.run(json!({ "do": "new-view", "name": "may", "by": me, "include": ["nb"], "may_drop": [note] }));
    let thing = w.say("thing");
    // Enough of them that the index has many pages, and words on them that are next to each other.
    let mut erased = vec![];
    let mut secrets = vec![];
    for chunk in 0..10 {
        let datums: Vec<Value> = (0..600)
            .map(|at| {
                let word = secret(chunk * 600 + at);
                json!({ "content": format!("{word} filler{at} 秘{word}密") })
            })
            .collect();
        let ids = w.capture(datums.into())["ids"].clone();
        for (at, id) in ids.as_array().unwrap().iter().enumerate().step_by(2) {
            erased.push(id.clone());
            secrets.push(secret(chunk * 600 + at));
        }
    }
    let fact = w.add(json!({ "content": "okapidraftwording", "connects": { "subject": thing, "field": note } }));
    w.run(
        json!({ "do": "edit", "fact": fact, "content": "final", "meaning": "recorded_wrongly", "by": me,
                  "view": "nb" }),
    );
    let some: Vec<&[u8]> = secrets
        .iter()
        .step_by(97)
        .map(|secret| &secret.as_bytes()[..6])
        .collect();
    assert!(some.iter().all(|part| places(folder.path(), part) > 0));
    assert!(places(folder.path(), b"okapidraft") > 0);

    // Many at once, and few, which take words out of the index in two ways.
    let (many, few) = erased.split_at(erased.len() / 2);
    for part in many.chunks(500).chain(few.chunks(150)) {
        let told = w.run(json!({ "do": "erase", "datums": part, "by": me }));
        assert_eq!(told["pending"], false);
    }
    let dropped = w.run(json!({ "do": "drop", "by": me, "view": "may" }));
    assert_eq!(dropped["dropped"], json!([fact]));

    // The store is still open, so its log is among the files.
    assert!(folder.path().join("a.dna-wal").exists());
    let heads: std::collections::HashSet<&[u8]> = secrets.iter().map(|secret| &secret.as_bytes()[..6]).collect();
    for entry in fs::read_dir(folder.path()).unwrap() {
        let path = entry.unwrap().path();
        let bytes = fs::read(&path).unwrap();
        let left = bytes.windows(6).filter(|part| heads.contains(part)).count();
        assert_eq!(left, 0, "R400: {path:?}");
    }
    assert_eq!(places(folder.path(), b"okapidraft"), 0, "R423");
    assert_eq!(
        unfounded(&folder.path().join("a.dna")),
        [""; 0],
        "R400: no beginning of a word that went"
    );
    assert!(
        places(folder.path(), secret(1).as_bytes()) > 0,
        "R400: what stays is there"
    );
    assert!(w.store.check().unwrap().is_whole());
}

/// The index of an old store is empty of what is erased, however far it was prepared.
#[test]
fn what_is_erased_while_a_store_is_prepared_is_in_no_file() {
    for steps in [0, 2, 100] {
        let folder = tempfile::tempdir().unwrap();
        let mut w = old_world(folder.path(), "a.dna");
        for _ in 0..steps {
            w.store.prepare_words(3).unwrap();
        }
        let secret = w.words("marmalade", json!({}))["answers"][0]["datums"][0]["id"].clone();
        let by = w.me.clone();
        w.run(json!({ "do": "erase", "datums": [secret], "by": by }));
        while w.store.prepare_words(3).unwrap() {}
        for word in ["marmalade", "passphrase", "marma", "passp"] {
            assert_eq!(places(folder.path(), word.as_bytes()), 0, "R400: {steps}: {word}");
        }
        assert!(w.store.check().unwrap().is_whole());
    }
}

#[test]
fn a_check_says_when_what_finds_words_does_not_fit_the_datums() {
    for damage in [
        // A word that no longer leads to its datum.
        "insert into words (words, rowid, said) values ('delete', :id, 'loaf')",
        // A word that leads to a datum whose text does not hold it.
        "insert into words (rowid, said) values (:id, 'stray')",
        // A word that leads to an erased datum, and to none at all.
        "insert into words (rowid, said) values (:gone, 'stray')",
        "insert into words (rowid, said) values (99999, 'stray')",
        "insert into dropped values (:id)",
    ] {
        let folder = tempfile::tempdir().unwrap();
        let place = folder.path().join("a.dna");
        let mut w = World::new(Sqlite::open(&place).unwrap());
        let id = w.say("loaf");
        let gone = w.say("secret");
        let by = w.me.clone();
        w.run(json!({ "do": "erase", "datums": [gone], "by": by }));
        assert_eq!(w.run(json!({ "do": "check" }))["whole"], true);
        let number = |id: &str| id.split_once('/').unwrap().1.to_owned();
        let file = rusqlite::Connection::open(&place).unwrap();
        file.execute_batch(&damage.replace(":id", &number(&id)).replace(":gone", &number(&gone)))
            .unwrap();
        let told = w.run(json!({ "do": "check" }));
        assert_eq!(told["whole"], false, "R946, E714: {damage}: {told}");
    }
}

#[test]
fn an_index_that_another_rule_made_is_made_anew() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let mut w = World::new(Sqlite::open(&place).unwrap());
    w.say("sourdough loaf");
    let file = rusqlite::Connection::open(&place).unwrap();
    file.execute_batch("update prepared set rule = 'an older one'").unwrap();
    drop(file);
    w.store = Sqlite::open(&place).unwrap();
    assert_eq!(w.found("loaf"), ["sourdough loaf"]);
    assert!(w.store.prepare_words(2).unwrap(), "it has all of them to prepare");
    while w.store.prepare_words(2).unwrap() {}
    assert_eq!(w.found("loaf"), ["sourdough loaf"]);
    assert!(w.store.check().unwrap().is_whole());
}

/// The index proposes, and a look at every text proposes. Both must lead to the same answers.
#[test]
fn both_stores_give_the_same_matches_for_many_questions() {
    let pieces = [
        "sour",
        "dough",
        "sourdough",
        "Start",
        "ΟΔΟΣ",
        "straße",
        "हिन्दी",
        "東京",
        "会議室",
        "DNA",
        "3",
        "カフェ",
        "ー",
        "한국어",
        "é",
        "🎉",
        "-",
        " ",
        " ",
    ];
    let mut state = 11_u64;
    let mut roll = move |sides: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % sides as u64) as usize
    };
    let folder = tempfile::tempdir().unwrap();
    let mut memory = World::new(Memory::default());
    let mut sqlite = World::new(Sqlite::open(&folder.path().join("a.dna")).unwrap());
    let texts: Vec<String> = (0..300)
        .map(|_| (0..1 + roll(6)).map(|_| pieces[roll(pieces.len())]).collect())
        .collect();
    for said in &texts {
        memory.say(said);
        sqlite.say(said);
    }
    let mut some = 0;
    for _ in 0..600 {
        let whole: Vec<char> = texts[roll(texts.len())].chars().collect();
        let from = roll(whole.len());
        let mut asked: String = whole[from..(from + 1 + roll(5)).min(whole.len())].iter().collect();
        if roll(3) == 0 {
            asked = format!("{asked} {}", pieces[roll(pieces.len())]);
        }
        if dna::ask::Words::of(&asked).is_none() {
            continue;
        }
        let from = if roll(2) == 0 { "first" } else { "last" };
        let found = read_all(&mut sqlite, &asked, from, 7, |_| {});
        assert_eq!(found, read_all(&mut memory, &asked, from, 7, |_| {}), "{asked:?}");
        some += usize::from(!found.is_empty());
    }
    assert!(some > 200, "{some}");
}

/// The index is asked for a whole word when no longer one begins with it, and that can change with each capture.
#[test]
fn a_word_finds_a_longer_one_from_when_that_is_there() {
    for (word, longer) in [
        ("sour", "sourdough"),
        ("straße", "straßenbahn"),
        ("οδοσ", "οδοστρωμα"),
        ("2026", "20261"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let mut w = World::new(Sqlite::open(&folder.path().join("a.dna")).unwrap());
        w.say(word);
        assert_eq!(read_all(&mut w, word, "first", 7, |_| {}), [word], "{word}");
        let long = w.say(longer);
        assert_eq!(read_all(&mut w, word, "first", 7, |_| {}), [longer, word], "{word}");
        let by = w.me.clone();
        w.run(json!({ "do": "erase", "datums": [long], "by": by }));
        assert_eq!(read_all(&mut w, word, "first", 7, |_| {}), [word], "{word}");
    }
}

/// Few letters and long words, so that many words head a page of the index with a long beginning of their own.
#[test]
fn the_list_of_the_pages_of_the_index_keeps_no_beginning_of_a_word_that_went() {
    // Up to 400 go one by one, and more write the index anew.
    for at_once in [200, 5000] {
        erase_half_of_very_many(at_once);
    }
}

fn erase_half_of_very_many(at_once: usize) {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let mut w = World::new(Sqlite::open(&place).unwrap());
    let word = |of: usize| -> String { secret(of).bytes().map(|byte| char::from(b'a' + byte % 4)).collect() };
    let mut erased = vec![];
    // So many that SQLite has merged parts of the index, and pages are left that begin with a word that goes.
    for chunk in 0..60 {
        let datums: Vec<Value> = (0..1000)
            .map(|at| json!({ "content": word(chunk * 1000 + at) }))
            .collect();
        let ids = w.capture(datums.into())["ids"].clone();
        erased.extend(ids.as_array().unwrap().iter().step_by(2).cloned());
    }
    let by = w.me.clone();
    for part in erased.chunks(at_once) {
        w.run(json!({ "do": "erase", "datums": part, "by": by }));
    }
    assert_eq!(unfounded(&place), [""; 0], "R400: {at_once}");
    assert!(w.store.check().unwrap().is_whole());
}

/// A check reads the index as it is now, also by a reader that looked before others wrote.
#[test]
fn a_check_after_others_wrote_finds_nothing_wrong() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("a.dna");
    let mut w = World::new(Sqlite::open(&place).unwrap());
    let reader = Sqlite::open(&place).unwrap();
    for at in 0..40 {
        let checked = reader.at_one_moment(|store| store.check()).unwrap().unwrap();
        assert!(checked.is_whole(), "R727, R946: {at}: {checked:?}");
        w.say(&format!("loaf {at}"));
    }
}
