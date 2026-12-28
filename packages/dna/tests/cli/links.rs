//! What each value that a person can type after `field=` means, and each way to name a datum. The expected answer is
//! worked out here from the rules alone (R1041 to R1043), and is held against what DNA recorded.

use super::{
    names::{words, Ada},
    Told,
};
use serde_json::{json, Value};
use std::collections::HashSet;

/// A store in which a text can lead to one datum, to several, or to none, in each way that there is.
struct Town {
    ada: Ada,
    /// Has an alias and a name.
    ann: String,
    /// Two that have one name.
    twins: [String; 2],
    /// Is named with a dash, a `=`, a quote and an `@`, one datum each.
    odd: Vec<(&'static str, String)>,
}

const ODD: [&str; 6] = ["-x", "a=b", "say \"hi\"", "@home", "two\nlines", "it's"];

/// What a text leads to.
#[derive(Clone, Debug, PartialEq)]
enum Leads {
    Nowhere,
    To(String),
    ToSeveral,
}

/// What a value holds.
#[derive(Clone, Debug, PartialEq)]
enum Holds {
    Content(Value),
    Link(String),
    Refused,
}

impl Town {
    fn new() -> Self {
        let ada = Ada::new();
        let ann = ada.add(&["Ann Lee", "--alias", "ann"]);
        let twins = [ada.add(&["Gus"]), ada.add(&["Gus"])];
        let odd = ODD.map(|name| (name, ada.add(&["--", name]))).to_vec();
        Town { ada, ann, twins, odd }
    }

    /// Each text that names something here, or nothing.
    fn bodies(&self) -> Vec<String> {
        let store = self.ann.split_once('/').unwrap().0;
        let mut all: Vec<String> = [
            "", " ", "ann", "ANN", "Ann Lee", "ann lee", "Gus", "gus", "nobody", "dna:name", "name", "12", "-1.5",
            "1.10", "true", "\"ann\"", "\"12\"", "\"", "a@b", "ann@", "=ann", "--", "--by", "null",
        ]
        .map(Into::into)
        .to_vec();
        all.extend([self.ann.clone(), format!("{store}/999999"), "zzzzzzzz/1".into()]);
        all.extend(ODD.map(Into::into));
        all
    }

    /// The rules for names: an identity, a word of DNA, an alias, a name, and then the same in any letter case.
    fn leads(&self, text: &str) -> Leads {
        match text {
            _ if text == self.ann => Leads::To(self.ann.clone()),
            "dna:name" => Leads::To("dna:name".into()),
            _ if text.to_lowercase() == "ann" || text.to_lowercase() == "ann lee" => Leads::To(self.ann.clone()),
            _ if text.to_lowercase() == "gus" => Leads::ToSeveral,
            _ => match self.odd.iter().find(|(name, _)| *name == text) {
                Some((_, id)) => Leads::To(id.clone()),
                None => Leads::Nowhere,
            },
        }
    }

    /// What a value is, as the rules say it.
    fn holds(&self, typed: &str) -> Holds {
        if let Some(text) = typed.strip_prefix("@@") {
            return Holds::Content(format!("@{text}").into());
        }
        if let Some(named) = typed.strip_prefix('@') {
            return match self.leads(named) {
                Leads::To(id) => Holds::Link(id),
                _ => Holds::Refused,
            };
        }
        let read = serde_json::from_str::<Value>(typed).ok();
        Holds::Content(match read {
            Some(Value::String(text)) => text.into(),
            Some(value @ (Value::Bool(_) | Value::Number(_))) if serde_json::to_string(&value).unwrap() == typed => {
                value
            }
            _ => typed.into(),
        })
    }

    /// The datums that a plain word could have meant.
    fn could_be(&self, typed: &str) -> usize {
        let is_word = !typed.starts_with('@') && !typed.contains('\n') && typed != "dna:name";
        if !is_word || self.holds(typed) != Holds::Content(typed.into()) {
            return 0;
        }
        match self.leads(typed) {
            Leads::Nowhere => 0,
            Leads::To(_) => 1,
            Leads::ToSeveral => self.twins.len(),
        }
    }

    /// What a fact holds.
    fn held(&self, fact: &str) -> Holds {
        let got = self.ada.got(fact);
        match got["connects"]["value"][0].as_str() {
            Some(id) => {
                assert!(got["content"].is_null(), "R1041: {got}");
                Holds::Link(id.into())
            }
            None => Holds::Content(got["content"].clone()),
        }
    }

    /// Runs each command that an answer offers, as it is printed. Of several that change something only one can be
    /// done, so each is tried after a new answer.
    fn follow(&self, told: Told, again: impl Fn() -> Told) {
        let mut told = Some(told);
        let others = |told: &Told| -> Vec<String> {
            let all = offered(told).into_iter();
            all.filter(|one| !makes_first(one)).collect()
        };
        let count = others(told.as_ref().unwrap()).len();
        for at in 0..count {
            let answer = told.take().unwrap_or_else(&again);
            let one = others(&answer).remove(at);
            let next = self.ada.place.follow(&one, &self.ada.me);
            let done = next.status == 0 || next.out.contains("is an alias of");
            assert!(
                done,
                "R583: {one}: {}{}\noffered by {}{}",
                next.out, next.err, answer.out, answer.err
            );
        }
    }

    /// Where a link leads nowhere, the first offer makes the datum (R1042). Then the same command links to it. The name is
    /// taken away again, because the next value finds the town as it was.
    fn add_first(&self, value: &str, first: &str, again: impl Fn() -> Told) {
        let made = self.ada.place.follow(first, &self.ada.me).done();
        let id = made.lines().find_map(|line| line.strip_prefix("datum: "));
        let id = id
            .unwrap_or_else(|| panic!("R1042: {value:?}: {first}: {made}"))
            .to_owned();
        let next = again();
        assert_eq!(next.status, 0, "R1042: {value:?}: {}{}", next.out, next.err);
        assert_eq!(self.last_value(), Holds::Link(id.clone()), "R1042: {value:?}");
        self.ada.done(&["fact", "remove", &id, "dna:name"]);
    }

    /// Runs a command with one value, and holds what was recorded against the rules. The words are made anew each time,
    /// with what they change.
    fn check(&self, words: impl Fn() -> Vec<String>, value: &str) {
        let expected = self.holds(value);
        let typed = words();
        let before = self.ada.last();
        let run = |typed: &[String]| {
            let typed: Vec<&str> = typed.iter().map(String::as_str).collect();
            self.ada.run(&[&["--format", "json"], &typed[..]].concat())
        };
        let told = run(&typed);
        let context = format!("{typed:?} as {value:?}: {}{}", told.out, told.err);
        if expected == Holds::Refused {
            assert_eq!(told.status, 1, "R1042: {context}");
            assert_eq!(self.ada.last(), before, "R1042: nothing is kept: {context}");
            let refused: Value = serde_json::from_str(told.err.lines().last().unwrap()).unwrap();
            let message = refused["message"].as_str().unwrap();
            let as_text = format!("@{value}");
            assert!(message.contains("does not link"), "R1042: {context}");
            assert!(message.contains(&as_text), "R1042: it shows the text: {context}");
            let help = offered(&told);
            assert!(!help.is_empty(), "R1042: {context}");
            // One of the offers keeps the value as a text, exactly as it was typed.
            let kept = help.iter().filter(|one| one.contains("@@")).map(|one| {
                let next = self.ada.place.follow(one, &self.ada.me);
                assert_eq!(next.status, 0, "R583: {one}: {}{}", next.out, next.err);
                self.last_value()
            });
            let kept: Vec<Holds> = kept.collect();
            assert_eq!(kept, [Holds::Content(value.into())], "R1042: {context}");
            if self.leads(&value[1..]) == Leads::ToSeveral {
                let linked = help
                    .iter()
                    .filter(|one| self.twins.iter().any(|id| one.contains(&format!("@{id}"))));
                assert_eq!(linked.count(), 2, "R1042: {context}");
            }
            self.follow(run(&words()), || run(&words()));
            // A text that cannot be a name, and the form of an identity, lead to no datum that could be made.
            let named = &value[1..];
            let is_identity = named
                .split_once('/')
                .is_some_and(|(_, number)| number.parse::<u64>().is_ok());
            let can_be_made = self.leads(named) == Leads::Nowhere && !named.trim().is_empty() && !is_identity;
            assert_eq!(makes_first(&help[0]), can_be_made, "R1042: {context}");
            if can_be_made {
                assert!(message.contains("add that datum first"), "R1042: {context}");
                self.add_first(value, &help[0], || run(&words()));
            }
            return;
        }
        assert_eq!(told.status, 0, "R1041: {context}");
        assert_eq!(self.last_value(), expected, "R1041: {context}");
        let answer: Value = serde_json::from_str(&told.out).unwrap();
        let could = answer["could_link"].as_array().map_or(0, Vec::len);
        assert_eq!(could, self.could_be(value), "R1043: {context}");
        if let Holds::Link(id) = &expected {
            let rows = answer["links"].as_array().or(answer["facts"].as_array());
            let tells = rows.is_some_and(|rows| rows.iter().any(|row| row["links_to"] == **id));
            assert!(tells, "R1043: {context}");
        }
    }

    /// What the fact holds that was recorded last.
    fn last_value(&self) -> Holds {
        let last = self.ada.last();
        let (store, number) = last.as_str().unwrap().split_once('/').unwrap();
        // The recording comes after it, and with a new moment, that too.
        (1..=3)
            .map(|back| format!("{store}/{}", number.parse::<u64>().unwrap() - back))
            .find(|id| self.ada.got(id)["connects"]["field"].is_array())
            .map(|id| self.held(&id))
            .unwrap()
    }

    fn values(&self) -> Vec<String> {
        let bodies = self.bodies();
        let with = |before: &'static str| bodies.iter().map(move |body| format!("{before}{body}"));
        let mut all: Vec<String> = ["", "@", "@@", "="].into_iter().flat_map(with).collect();
        all.extend(
            [
                "@@@ann", " @ann", "\"@ann\"", "\"@", "@ ann", "@@ann@", "-@ann", "@@@", "\n@ann",
            ]
            .map(Into::into),
        );
        let mut seen = HashSet::new();
        all.retain(|one| seen.insert(one.clone()));
        all
    }
}

/// Whether an offer makes the datum that a link names. The commands here say something in the field `likes`.
fn makes_first(offer: &str) -> bool {
    offer.contains(" datum add ") && !offer.contains("likes=")
}

/// The commands that an answer offers.
fn offered(told: &Told) -> Vec<String> {
    match told.err.lines().last() {
        Some(line) if line.starts_with('{') => {
            let refused: Value = serde_json::from_str(line).unwrap();
            let help = refused["help"].as_array().cloned().unwrap_or_default();
            help.iter().map(|one| one.as_str().unwrap().to_owned()).collect()
        }
        _ => told
            .help()
            .iter()
            .map(|one| serde_json::from_str(one).unwrap_or_else(|_| one.clone()))
            .collect(),
    }
}

/// R1041, R1042, R1043, R885
#[test]
fn every_value_of_a_new_datum_is_a_link_or_a_text_by_one_rule() {
    let town = Town::new();
    for value in town.values() {
        let pair = format!("likes={value}");
        town.check(|| words(&["datum", "add", "thing", &pair]), &value);
    }
}

/// R1041, R1042, R1043, R887
#[test]
fn every_value_of_a_new_fact_is_a_link_or_a_text_by_one_rule() {
    let town = Town::new();
    let thing = town.ada.add(&["a thing"]);
    for value in town.values() {
        let pair = format!("likes={value}");
        town.check(|| words(&["fact", "add", &thing, &pair]), &value);
    }
}

/// R1041, R1042, R1043: the value of a thing and a field.
#[test]
fn every_value_in_the_place_of_another_is_a_link_or_a_text_by_one_rule() {
    let town = Town::new();
    for (at, value) in town.values().iter().enumerate() {
        let verb = ["change", "correct"][at % 2];
        let pair = format!("likes={value}");
        let typed = || {
            let made = town.ada.json(&["datum", "add", "a thing", "likes=tea"]);
            words(&["fact", verb, made["datum"].as_str().unwrap(), &pair])
        };
        town.check(typed, value);
    }
}

/// R1041, R1042, R1043, R1012: the value of one fact that is named, which a `=` before it escapes.
#[test]
fn every_new_value_of_one_fact_is_a_link_or_a_text_by_one_rule() {
    let town = Town::new();
    for (at, value) in town.values().iter().enumerate() {
        let verb = ["correct", "change"][at % 2];
        let mut forms = vec![format!("={value}")];
        if !value.is_empty() && !value.contains('=') {
            forms.push(value.clone());
        }
        for form in forms {
            let typed = || {
                let made = town.ada.json(&["datum", "add", "a thing", "likes=tea"]);
                words(&["fact", verb, made["facts"][0]["fact"].as_str().unwrap(), "--", &form])
            };
            town.check(typed, value);
        }
    }
}

/// R583, R1043: what is offered beside an answer in TOON is done as it is printed, for each value.
#[test]
fn every_command_that_an_answer_about_a_value_offers_is_done() {
    let town = Town::new();
    for value in town.values() {
        let pair = format!("likes={value}");
        let run = || town.ada.run(&["datum", "add", "thing", &pair]);
        town.follow(run(), run);
        if town.could_be(&value) == 1 {
            let told = run();
            let offer = offered(&told)
                .into_iter()
                .find(|one| one.contains("fact correct"))
                .unwrap();
            town.ada.place.follow(&offer, &town.ada.me).done();
            let Leads::To(id) = town.leads(&value) else {
                panic!("{value}")
            };
            assert_eq!(town.last_value(), Holds::Link(id), "R1043: {value:?}: {}", told.out);
        }
    }
}

/// R880, R1042, R1046: the same texts, where a command takes a datum.
#[test]
fn every_way_to_name_a_datum_leads_to_it_in_each_command() {
    let town = Town::new();
    for text in town.bodies() {
        let shown = town.ada.run(&["datum", "show", "--format", "json", "--", &text]);
        let context = format!("{text:?}: {}{}", shown.out, shown.err);
        match town.leads(&text) {
            Leads::To(id) => {
                let shown: Value = serde_json::from_str(&shown.out).unwrap();
                assert_eq!(shown["datum"], *id, "R880: {context}");
            }
            _ => assert_eq!(shown.status, 1, "R880: {context}"),
        }
        for typed in [
            &["datum", "show", "--", &text][..],
            &["datum", "show", "--history", "--", &text],
        ] {
            let run = || town.ada.run(typed);
            town.follow(run(), run);
        }
        if text != "dna:name" {
            let told = town.ada.run(&["fact", "add", "--", &text, "seen=true"]);
            let expected = i32::from(!matches!(town.leads(&text), Leads::To(_)));
            assert_eq!(told.status, expected, "R880: {text:?}: {}", told.out);
        }
    }
}

/// R885, R1045: each text is kept as the name, exactly, and what is offered then leads to the new datum.
#[test]
fn every_text_can_be_the_name_of_a_new_datum() {
    let town = Town::new();
    for text in town.values() {
        let typed = ["datum", "add", "--", text.as_str()];
        let told = town.ada.run(&typed);
        if text.trim().is_empty() {
            assert_eq!(told.status, 1, "R885: {text:?}: {}", told.out);
            continue;
        }
        if text == "dna:name" {
            assert!(
                told.status == 1 && told.out.contains("not-a-name"),
                "store#R1279: {}",
                told.out
            );
            continue;
        }
        assert_eq!(told.status, 0, "R885: {text:?}: {}", told.out);
        let id = told
            .out
            .lines()
            .next()
            .unwrap()
            .strip_prefix("datum: ")
            .unwrap()
            .to_owned();
        let shown = town.ada.json(&["datum", "show", &id]);
        assert_eq!(shown["name"], *text, "R885: {shown}");
        let next = offered(&told);
        let next = next.iter().find(|one| one.contains("datum show")).unwrap();
        let next = town.ada.place.follow(next, &town.ada.me).done();
        assert!(next.starts_with(&format!("datum: {id}\n")), "R583: {text:?}: {next}");
        let others = match text.as_str() {
            "Gus" => json!(town.twins),
            "Ann Lee" => json!([town.ann]),
            _ => town
                .odd
                .iter()
                .find(|(name, _)| *name == text)
                .map_or(Value::Null, |(_, id)| json!([id])),
        };
        let again = town.ada.json(&["datum", "add", "--", &text]);
        let mut found: Vec<Value> = again["name_is_also_of"].as_array().cloned().unwrap_or_default();
        found.retain(|one| *one != *id);
        assert_eq!(
            json!(found),
            if others.is_null() { json!([]) } else { others },
            "R1045: {text:?}: {again}"
        );
    }
}
