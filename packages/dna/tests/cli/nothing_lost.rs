//! Nothing that a person recorded is missing from every answer (ask#R1055, reach#R1056). What is a thing, a note, a fact
//! and a membership is worked out here from the statement alone.

use super::{captured, names::Ada, Place};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// Every role that a capture can connect in.
const ROLES: [&str; 28] = [
    "subject",
    "field",
    "value",
    "because",
    "by",
    "from",
    "why",
    "starts at",
    "ends at",
    "follows",
    "timeline",
    "replaces",
    "withdraws",
    "confirms",
    "removes",
    "member",
    "set",
    "claimed in",
    "alias",
    "duplicate",
    "of",
    "reads",
    "view",
    "observed",
    "derived from",
    "answers",
    "typed",
    "type",
];

fn has(datum: &Value, role: &str) -> bool {
    datum["connects"][role].is_array()
}

fn is_word(id: &Value) -> bool {
    !id.as_str().unwrap().contains('/')
}

/// What DNA holds itself: aliases, merges, views, removals, and types.
fn is_held(datum: &Value) -> bool {
    let has = |role| has(datum, role);
    let of_a_view = ["includes", "reads", "field", "may drop", "may erase"]
        .into_iter()
        .any(has);
    let types = datum["connects"]["type"].as_array().into_iter().flatten().any(is_word);
    (has("alias") || has("duplicate")) && has("of")
        || has("typed") && types
        || datum["content"].is_null() && (has("view") && of_a_view || has("withdraws") || has("removes") || has("of"))
        || has("erased")
        || has("dropped")
        || has("copied")
}

fn is_fact(datum: &Value) -> bool {
    has(datum, "subject") && has(datum, "field")
}

fn is_membership(datum: &Value) -> bool {
    has(datum, "member") && has(datum, "set")
}

fn connects(datum: &Value, role: &str, to: &str) -> bool {
    let all = datum["connects"][role].as_array();
    all.is_some_and(|all| all.iter().any(|one| one == to))
}

/// Whether the statement says that a datum is a thing or a note.
fn is_listed(datum: &Value, change: &Value) -> bool {
    let id = datum["id"].as_str().unwrap();
    let is_empty = datum["connects"].as_object().is_none_or(|all| all.is_empty());
    let is_note = !is_held(datum)
        && !is_fact(datum)
        && !is_membership(datum)
        && (datum["content"].is_string() || has(datum, "answers"));
    let beside: Vec<&Value> = change["datums"].as_array().unwrap().iter().collect();
    let parts = ["alias", "field", "starts at", "ends at", "reads", "view"];
    let is_part = beside
        .iter()
        .any(|one| parts.iter().any(|role| connects(one, role, id)));
    let is_kept = beside
        .iter()
        .any(|one| connects(one, "member", id) || connects(one, "subject", id) && connects(one, "field", "name"));
    (is_empty || is_note) && !(is_part && !is_kept) && change["recording"]["why"] != id
}

/// Every identity in a value, outside the names of what it tells.
fn told(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::String(one) => {
            found.insert(one.clone());
        }
        Value::Array(all) => all.iter().for_each(|one| told(one, found)),
        Value::Object(all) => all
            .iter()
            .filter(|(name, _)| *name != "names")
            .for_each(|(_, one)| told(one, found)),
        _ => {}
    }
}

/// Holds one store against the statement, as one view sees it.
fn nothing_is_lost(place: &Place, view: &str) {
    let ask = |request: Value| place.json(&["do", &request.to_string()]);
    let changes = ask(json!({ "do": "changes", "most": 1000, "within": 1000 }));
    let views = place.json(&["view", "list"]);
    let mut views = views["views"].as_array().unwrap().iter();
    let of_view = views.find(|one| one["id"] == view || one["names"][0] == view || one["name"] == view);
    let included = of_view.unwrap()["includes"].as_array().unwrap().clone();
    let (mut every, mut wanted): (BTreeMap<String, Value>, Vec<String>) = Default::default();
    for change in changes["changes"].as_array().unwrap() {
        for datum in change["datums"].as_array().into_iter().flatten() {
            let id = datum["id"].as_str().unwrap().to_owned();
            if is_listed(datum, change) && included.contains(&change["recording"]["by"]) {
                wanted.push(id.clone());
            }
            every.insert(id, datum.clone());
        }
    }
    let mut listed: Vec<String> = vec![];
    loop {
        let mut typed = vec!["datum", "--view", view];
        let last = listed.last().cloned();
        typed.extend(last.iter().flat_map(|last| ["--before", last.as_str()]));
        let part = place.json(&typed);
        let ids = part["datums"].as_array().unwrap().iter();
        listed.extend(ids.map(|one| one["id"].as_str().unwrap().to_owned()));
        if part["more"] != true {
            break;
        }
    }
    let known: BTreeSet<&String> = listed.iter().collect();
    assert_eq!(known.len(), listed.len(), "R1055: each is there once");
    assert!(
        listed.iter().all(|one| wanted.contains(one)),
        "R1055: {listed:?} of {wanted:?}"
    );
    for (id, datum) in &every {
        let shown = place.json(&["datum", "show", id, "--view", view, "--history"]);
        let context = || format!("{datum}\nis shown as {shown}");
        if wanted.contains(id) && !known.contains(id) {
            let is_told = ["became", "merged_into", "merged_from"]
                .iter()
                .any(|line| !shown[*line].is_null());
            assert!(
                is_told,
                "R1055: it is not listed: {}\n{listed:?}\n{every:#?}",
                context()
            );
        }
        let mut found = BTreeSet::new();
        told(&shown, &mut found);
        for (other, connector) in &every {
            for role in ROLES.iter().filter(|role| connects(connector, role, id)) {
                // What does not count, or was corrected, is no answer of this view, and DNA says so itself.
                let asked =
                    json!({ "do": "connecting", "connects": [{ "role": role, "to": id }], "asked": { "view": view } });
                let counts = ask(asked)["answers"][0]["datums"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|one| one["id"] == **other);
                if !counts || is_held(connector) {
                    continue;
                }
                // `set show` lists the members, and here they are only counted.
                let is_counted = *role == "set" && is_membership(connector) && shown["members_count"] != 0;
                assert!(
                    found.contains(other) || is_counted,
                    "R1056: {role} of {connector}\nis missing: {}",
                    context()
                );
            }
        }
        for table in ["connects", "facts", "linked_by", "member_of", "connected_by"] {
            let rows = shown[table].as_array().unwrap().len();
            assert!(
                shown[format!("{table}_count")].as_u64().unwrap() as usize >= rows.min(1),
                "R1047: {}",
                context()
            );
        }
    }
}

/// Repeats exactly, so that a failure is found again.
struct Dice(u64);

impl Dice {
    fn below(&mut self, count: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % count
    }
}

/// One capture of one to three datums, that connect what is there and each other in any roles.
fn any_capture(dice: &mut Dice, by: &str, there: &[String]) -> Value {
    let count = 1 + dice.below(3);
    let datums: Vec<Value> = (0..count)
        .map(|at| {
            let mut one = json!({ "key": at.to_string() });
            if dice.below(4) > 0 {
                one["content"] = format!("text {}", dice.below(1000)).into();
            }
            let mut links = json!({});
            for _ in 0..dice.below(4) {
                let role = ROLES[dice.below(ROLES.len())];
                links[role] = match (dice.below(3), role) {
                    (_, "type") => "timeline".into(),
                    (0, "field") => "name".into(),
                    (1, _) if at > 0 => format!("#{}", dice.below(at)).into(),
                    _ => there[dice.below(there.len())].clone().into(),
                };
            }
            one["connects"] = links;
            one
        })
        .collect();
    let mut capture = json!({ "by": by, "datums": datums });
    if dice.below(6) == 0 {
        capture["why"] = "#0".into();
    }
    capture
}

/// R1055, R1056: over stores of captures that a person or a program can make.
#[test]
fn nothing_that_was_recorded_is_missing_from_every_answer() {
    for seed in 0..6 {
        let ada = Ada::new();
        let bo = ada.add(&["Bo"]);
        let zoe = ada.add(&["Zoe"]);
        ada.done(&["view", "change", "chat", "--include", &bo]);
        let mut there = vec![
            ada.me.clone(),
            bo.clone(),
            zoe.clone(),
            ada.add(&["Trip"]),
            ada.add(&["Ann"]),
        ];
        let merge = json!({ "by": ada.me, "datums": [{ "connects": { "duplicate": there[4], "of": there[3] } }] });
        ada.done(&["do", &captured(&merge.to_string())]);
        let mut dice = Dice(seed);
        let mut kept = 0;
        for _ in 0..60 {
            let by = [&ada.me, &bo, &zoe][dice.below(3)].clone();
            let capture = any_capture(&mut dice, &by, &there);
            // Some are refused, such as a start that is no moment.
            let answer = ada.run(&["do", &captured(&capture.to_string()), "--format", "json"]);
            if answer.status == 0 {
                let answer: Value = serde_json::from_str(&answer.out).unwrap();
                there.push(answer["ids"][0].as_str().unwrap().to_owned());
                kept += 1;
            }
        }
        assert!(kept > 15, "seed {seed} kept {kept}");
        nothing_is_lost(&ada.place, "chat");
    }
}

/// R1055, R1056: over the stores that the release 0.1.0 made.
#[test]
fn nothing_that_0_1_0_recorded_is_missing_from_every_answer() {
    for name in ["by-0.1.0.dna", "changed-0.1.0.dna"] {
        let place = Place::new();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
        fs::copy(fixture, place.store()).unwrap();
        let views = place.json(&["view", "list"]);
        for view in views["views"].as_array().unwrap() {
            nothing_is_lost(&place, view["id"].as_str().unwrap());
        }
    }
}
