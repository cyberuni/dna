//! The forms in which an answer is written, and where the GUI opens.

use super::{names::Ada, Told};

/// commands#R575
#[test]
fn a_variable_says_how_answers_are_written() {
    let ada = Ada::new();
    let form = |set: &str, typed: &[&str]| ada.place.run_with(&[("DNA_FORMAT", set), ("DNA_VIEW", "chat")], typed);
    let is_json = |told: &Told| {
        serde_json::from_str::<serde_json::Value>(if told.out.is_empty() { &told.err } else { &told.out }).is_ok()
    };
    for typed in [&["service"][..], &["store"], &["datum"], &["gui", "--no-browser"]] {
        assert!(is_json(&form("json", typed)), "R575: {typed:?}");
        assert!(
            !is_json(&form("json", &[typed, &["--format", "toon"]].concat())),
            "R575: {typed:?}"
        );
        let empty = form("", typed);
        assert_eq!(empty.status, 0, "R575: an empty text says nothing: {}", empty.out);
        assert!(!is_json(&empty), "R575: an empty text says nothing");
        let refused = form("yaml", typed);
        assert_eq!(refused.status, 2, "R575: {typed:?}: {}", refused.out);
        assert_eq!(refused.help(), ["unset DNA_FORMAT"], "R575: {typed:?}");
    }
    assert!(
        is_json(&form("json", &["datum", "show", "nothing"])),
        "R575: a refusal too"
    );
    assert!(
        !is_json(&form("json", &["datum", "--format", "yaml"])),
        "R575: a form that is none is refused in TOON"
    );
    // What programs run keeps its form, and does not look at it.
    for set in ["text", "yaml"] {
        assert!(is_json(&form(set, &["speaks"])), "R573: {set}");
        assert!(is_json(&form(set, &["door"])), "R573: {set}");
    }
    assert_eq!(form("yaml", &["--help"]).status, 0);
}

/// commands#R577
#[test]
fn text_shows_a_time_as_the_clock_here_has_it() {
    let ada = Ada::new();
    let written = "2026-12-28T10:00:00Z";
    ada.done(&["datum", "add", "Pool", &format!("opened={written}")]);
    let shown = |zone: &str, form: &str| {
        let set = [("TZ", zone), ("DNA_VIEW", "chat")];
        ada.place
            .run_with(&set, &["datum", "show", "Pool", "--format", form])
            .done()
    };
    let of = |out: &str| {
        let line = out.lines().find(|line| line.starts_with("recorded_at: ")).unwrap();
        line.trim_start_matches("recorded_at: ").trim_matches('"').to_owned()
    };
    let [utc, tokyo] = ["UTC", "Asia/Tokyo"].map(|zone| of(&shown(zone, "text")));
    assert!(
        utc.len() == "2026-12-28 12:39".len() && tokyo.len() == utc.len(),
        "R577: {utc}, {tokyo}"
    );
    assert_ne!(utc, tokyo, "R577");
    let exact = of(&shown("Asia/Tokyo", "toon"));
    assert_eq!(exact[..16].replace('T', " "), utc, "R577: TOON has it in full: {exact}");
    assert!(
        shown("Asia/Tokyo", "text").contains(written),
        "R577: what somebody wrote stays"
    );
}

/// A field can be called like a time that DNA tells, and its value stays as somebody wrote it. commands#R577
#[test]
fn text_never_changes_the_value_of_a_field() {
    let ada = Ada::new();
    let written = "2026-10-25T00:30:00Z";
    let names = ["at", "since", "until", "recorded_at", "removed_at", "excluded_at"];
    let facts: Vec<String> = names.iter().map(|name| format!("{name}={written}")).collect();
    let facts: Vec<&str> = facts.iter().map(String::as_str).collect();
    ada.done(&[&["datum", "add", "Pool"], &facts[..]].concat());
    ada.done(&["datum", "add", "L"]);
    ada.done(&["list", "change", "L", "--add", "Pool"]);
    let fields: Vec<&str> = names.iter().flat_map(|name| ["--field", name]).collect();
    let set = [("TZ", "Asia/Tokyo"), ("DNA_VIEW", "chat")];
    for typed in [
        [&["list", "show", "L"], &fields[..]].concat(),
        [&["list", "show", "L", "--depth", "2"], &fields[..]].concat(),
        vec!["datum", "show", "Pool"],
        vec!["fact", "show", "Pool"],
    ] {
        let shown = ada
            .place
            .run_with(&set, &[&typed[..], &["--format", "text"]].concat())
            .done();
        assert_eq!(shown.matches(written).count(), names.len(), "R577: {typed:?}: {shown}");
    }
}

/// commands#R1372
#[test]
fn the_gui_opens_at_a_datum() {
    let ada = Ada::new();
    let pool = ada.add(&["Pool"]);
    let view = ada.json(&["view", "show", "chat"])["view"]
        .as_str()
        .unwrap()
        .replace('/', "%2F");
    let address = |typed: &[&str]| {
        let told = ada.json(&[&["gui", "--no-browser"], typed].concat());
        told["address"].as_str().unwrap().to_owned()
    };
    assert!(
        address(&["Pool"]).ends_with(&format!("#/datum/{pool}?view={view}")),
        "R1372"
    );
    assert!(
        address(&["http://127.0.0.1:1/#/threads"]).ends_with("#/threads"),
        "R1372"
    );
    ada.refused(&["gui", "Nob", "--no-browser"], "not-named");
    let told = ada.place.run(&["gui", "Pool", "--no-browser"]);
    assert!(told.out.contains("cause: no-view"), "R1372: {}", told.out);
    assert_eq!(
        ada.place.run(&["gui", "--no-browser"]).status,
        0,
        "R1372: it needs no view"
    );
    let told = ada.run(&["gui", "--view", "chat", "--no-browser"]);
    assert_eq!(told.status, 2, "{}", told.out);
}
