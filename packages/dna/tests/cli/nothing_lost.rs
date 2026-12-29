//! Nothing that a person recorded is missing from every answer (ask#R1055, reach#R1056). What is a thing, a note, a fact
//! and a membership is worked out here from the statement alone.

use super::{captured, names::Ada, Place};
use serde_json::{json, Value};
use std::{
    cell::RefCell,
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
    "starts_at",
    "ends_at",
    "follows",
    "timeline",
    "replaces",
    "withdraws",
    "confirms",
    "removes",
    "member",
    "set",
    "claimed_in",
    "alias",
    "duplicate",
    "of",
    "reads",
    "view",
    "observed",
    "derived_from",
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
    let of_a_view = ["includes", "reads", "field", "may_drop", "may_erase"]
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
    let parts = ["alias", "field", "starts_at", "ends_at", "reads", "view"];
    let is_part = beside
        .iter()
        .any(|one| parts.iter().any(|role| connects(one, role, id)));
    let is_kept = beside
        .iter()
        .any(|one| connects(one, "member", id) || connects(one, "subject", id) && connects(one, "field", "dna:name"));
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

/// The roles that name what a datum is about (capture#K62).
const KEYS: [&str; 8] = ["subject", "field", "set", "member", "typed", "view", "of", "duplicate"];

/// The roles in which what DNA holds itself is in no table (reach#R1046).
const HELD_BY: [&str; 24] = [
    "alias",
    "by",
    "by_rule",
    "copied",
    "dropped",
    "duplicate",
    "edits_as",
    "ends_at",
    "erased",
    "field",
    "from",
    "includes",
    "may_drop",
    "may_erase",
    "of",
    "reads",
    "recorded",
    "removes",
    "starts_at",
    "timeline",
    "type",
    "typed",
    "view",
    "withdraws",
];

/// The table that the statement puts a datum in for connecting another in this role.
fn table_of(role: &str, connector: Option<&Value>) -> Option<&'static str> {
    let Some(connector) = connector else {
        // A recording is held.
        return (!HELD_BY.contains(&role)).then_some("connected_by");
    };
    match role {
        "subject" if is_fact(connector) => Some("facts"),
        "value" if is_fact(connector) => Some("linked_by"),
        "member" if is_membership(connector) => Some("member_of"),
        "set" if is_membership(connector) => Some("members"),
        role if HELD_BY.contains(&role) && is_held(connector) => None,
        _ => Some("connected_by"),
    }
}

/// Asks one store the plainest question there is, one datum in one role, and keeps the answers.
struct Plain<'p> {
    place: &'p Place,
    view: &'p str,
    /// Each role in which anything at all connects a datum.
    roles: BTreeMap<String, BTreeSet<String>>,
    told: RefCell<BTreeMap<(String, String), Vec<String>>>,
}

impl Plain<'_> {
    /// What connects it, counts and holds, without regard to what it was merged with.
    fn connecting(&self, id: &str, role: &str) -> Vec<String> {
        if !self.roles.get(id).is_some_and(|roles| roles.contains(role)) {
            return vec![];
        }
        let key = (id.to_owned(), role.to_owned());
        if let Some(told) = self.told.borrow().get(&key) {
            return told.clone();
        }
        let request = json!({
            "do": "connecting", "connects": [{ "role": role, "to": id }], "asked": { "view": self.view },
        });
        let answer = self.place.json(&["request", &request.to_string()]);
        let datums = answer["answers"][0]["datums"].as_array().unwrap().iter();
        let told: Vec<String> = datums.map(|one| one["id"].as_str().unwrap().to_owned()).collect();
        self.told.borrow_mut().insert(key, told.clone());
        told
    }

    /// The datum and all that it was merged with, however many merges lie between.
    fn merged(&self, id: &str, every: &BTreeMap<String, Value>) -> Vec<String> {
        let mut all = vec![id.to_owned()];
        let mut next = 0;
        while next < all.len() {
            for (role, other) in [("duplicate", "of"), ("of", "duplicate")] {
                for merge in self.connecting(&all[next].clone(), role) {
                    let merge = &every[&merge]["connects"];
                    for one in merge[other].as_array().into_iter().flatten() {
                        let one = one.as_str().unwrap().to_owned();
                        if !all.contains(&one) {
                            all.push(one);
                        }
                    }
                }
            }
            next += 1;
        }
        all
    }
}

/// Holds one store against the statement, as one view sees it.
fn nothing_is_lost(place: &Place, view: &str) {
    let ask = |request: Value| place.json(&["request", &request.to_string()]);
    let changes = ask(json!({ "do": "changes", "most": 1000, "within": 1000 }));
    let views = place.json(&["view", "list"]);
    let mut views = views["views"].as_array().unwrap().iter();
    let of_view = views.find(|one| one["id"] == view || one["names"][0] == view || one["name"] == view);
    let of_view = of_view.unwrap();
    // What brings in the things of this view (capture#K64). A store of 0.1.0 named no view, and had who was included.
    let included = of_view["includes"].as_array().unwrap().clone();
    let is_entry = |recording: &Value| match &recording["view"] {
        Value::Null => included.contains(&recording["by"]),
        of => *of == of_view["id"],
    };
    let mut brought: Vec<String> = included
        .iter()
        .chain([&of_view["id"]])
        .map(|one| one.as_str().unwrap().into())
        .collect();
    let (mut every, mut listable): (BTreeMap<String, Value>, Vec<String>) = Default::default();
    let mut roles: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut connected = |to: &Value, role: &str| {
        let to = to.as_str().unwrap().to_owned();
        roles.entry(to).or_default().insert(role.to_owned());
    };
    for change in changes["changes"].as_array().unwrap() {
        for role in ["by", "from", "why"] {
            let to = &change["recording"][role];
            if to.is_string() {
                connected(to, role);
            }
        }
        for datum in change["datums"].as_array().into_iter().flatten() {
            let id = datum["id"].as_str().unwrap().to_owned();
            if is_listed(datum, change) {
                listable.push(id.clone());
            }
            if is_entry(&change["recording"]) {
                brought.push(id.clone());
            }
            for (role, all) in datum["connects"].as_object().into_iter().flatten() {
                all.as_array().unwrap().iter().for_each(|to| connected(to, role));
            }
            every.insert(id, datum.clone());
        }
    }
    let mut in_view: BTreeSet<String> = BTreeSet::new();
    while let Some(id) = brought.pop() {
        let keys = every
            .get(&id)
            .into_iter()
            .flat_map(|one| one["connects"].as_object().into_iter().flatten());
        let keys = keys.filter(|(role, _)| KEYS.contains(&role.as_str()));
        let keys = keys
            .flat_map(|(_, all)| all.as_array().unwrap())
            .map(|one| one.as_str().unwrap().to_owned());
        let keys: Vec<String> = keys.collect();
        if in_view.insert(id) {
            brought.extend(keys);
        }
    }
    let wanted: Vec<String> = listable.into_iter().filter(|one| in_view.contains(one)).collect();
    let plain = Plain {
        place,
        view,
        roles,
        told: RefCell::default(),
    };
    let mut listed: Vec<String> = vec![];
    loop {
        let mut typed = vec!["datum", "--view", view];
        let last = listed.last().cloned();
        typed.extend(last.iter().flat_map(|last| ["--cursor", last.as_str()]));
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
        let merged = plain.merged(id, &every);
        let of_those = merged.iter().filter(|one| known.contains(one)).count();
        // One that was corrected or removed is left out, and says so. Another of those that were merged can still be there.
        // What says something of a removed datum is only as much in the view as that is (capture#K64), and it says so.
        let stands = wanted.contains(id) && shown["became"].is_null() && shown["not_in_view"].is_null();
        assert!(
            of_those == 1 || of_those == 0 && !stands,
            "R1055: of {merged:?} there are {of_those} in the list: {}\n{listed:?}\n{every:#?}",
            context()
        );
        let mut found = BTreeSet::new();
        told(&shown, &mut found);
        // A datum is counted once for each role in which it connects any of those that were merged.
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for role in ROLES {
            let connecting: BTreeSet<String> = merged.iter().flat_map(|one| plain.connecting(one, role)).collect();
            for other in connecting {
                let Some(table) = table_of(role, every.get(&other)) else {
                    continue;
                };
                *counts.entry(table).or_default() += 1;
                // `list show` lists the members, and here they are only counted.
                assert!(
                    found.contains(&other) || table == "members",
                    "R1056: {role} of {other} {:?}\nis missing: {}",
                    every.get(&other),
                    context()
                );
            }
        }
        for table in ["linked_by", "member_of", "connected_by", "members"] {
            let count = counts.get(table).copied().unwrap_or(0);
            assert_eq!(shown[format!("{table}_count")], count, "R1047: {table}: {}", context());
            if table != "members" {
                let rows = shown[table].as_array().unwrap();
                let id = match table {
                    "linked_by" => "fact",
                    "member_of" => "membership",
                    _ => "datum",
                };
                let rows: BTreeSet<String> = rows.iter().map(|row| format!("{} {}", row[id], row["role"])).collect();
                assert_eq!(rows.len(), count.min(100), "R1047: {table}: {}", context());
            }
        }
        for table in ["connects", "facts"] {
            let rows = shown[table].as_array().unwrap().len();
            assert_eq!(shown[format!("{table}_count")], rows, "R1047: {table}: {}", context());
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
                    (_, "type") => "dna:timeline".into(),
                    (0, "field") => "dna:name".into(),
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
        ada.done(&["request", &captured(&merge.to_string())]);
        let mut dice = Dice(seed);
        let mut kept = 0;
        for _ in 0..60 {
            let by = [&ada.me, &bo, &zoe][dice.below(3)].clone();
            let capture = any_capture(&mut dice, &by, &there);
            // Some are refused, such as a start that is no moment.
            let answer = ada.run(&["request", &captured(&capture.to_string()), "--format", "json"]);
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
