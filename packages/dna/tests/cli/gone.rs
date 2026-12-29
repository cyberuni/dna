//! What DNA has no more: each command says what takes its place, and offers it (commands#R1369).

use super::{names::Ada, Told};

fn said(told: &Told) -> &str {
    told.out.lines().next().unwrap()
}

/// The offers, each without the store and the view that it names.
fn offers(told: &Told) -> Vec<String> {
    let short = |line: String| {
        let after = line
            .split_once(".dna")
            .map_or(line.clone(), |(_, after)| after.to_owned());
        after.trim_start_matches('\'').trim().replace(" --view chat", "")
    };
    told.help().into_iter().map(short).collect()
}

#[test]
fn each_command_that_is_gone_offers_what_takes_its_place() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    ada.done(&["datum", "add", "Ann-Lee"]);
    let last = ada.last();
    for (typed, offered) in [
        (&["do", r#"{"do":"about"}"#][..], &[r#"request '{"do":"about"}'"#][..]),
        (&["do", "-"], &["request"]),
        (&["do"], &["request --help"]),
        (&["open"], &["gui"]),
        (&["open", "--no-browser"], &["gui --no-browser"]),
        (&["open", "#/changes?at=2026"], &["gui '#/changes?at=2026'"]),
        (&["service", "status"], &["service"]),
        (&["service", "restart"], &["service stop"]),
        (&["service", "restart", "--now"], &["service stop --now"]),
        (&["inbox", "--by", "Ben"], &["datum search dna:awaits=@Ben", "gui"]),
        (
            &["inbox", "--by", "Nob"],
            &["datum search 'dna:awaits=@<datum>'", "gui"],
        ),
        (&["inbox"], &["datum search dna:awaits=@Ada", "gui"]),
        (&["datum", "get", "Ben"], &["datum show Ben"]),
        (&["datum", "find", "Ben"], &["datum search Ben"]),
        (
            &["fact", "history", "Ben", "dna:name"],
            &["fact show Ben dna:name --history"],
        ),
        // Whatever follows, and whatever was asked of it.
        (&["inbox", "--nope"], &["datum search dna:awaits=@Ada", "gui"]),
        (&["service", "status", "--help"], &["service"]),
        (&["open", "a", "b"], &["gui"]),
    ] {
        let told = ada.place.run_with(&[("DNA_VIEW", "chat"), ("DNA_BY", "Ada")], typed);
        assert_eq!(told.status, 2, "R1369: {typed:?}: {}", told.out);
        assert_eq!(offers(&told), offered, "R1369: {typed:?}");
    }
    assert_eq!(ada.last(), last, "R1369: nothing was recorded");
}

/// The options for any command stay.
#[test]
fn an_offer_in_place_of_a_command_keeps_its_form() {
    let ada = Ada::new();
    let told = ada.run(&["do", r#"{"do":"about"}"#, "--format", "json"]);
    let refused: serde_json::Value = serde_json::from_str(&told.err).unwrap();
    let offer = refused["help"][0].as_str().unwrap();
    assert!(offer.ends_with("--format json"), "R1369: {offer}");
    assert_eq!(refused["cause"], "not-understood");
    let told = ada.run(&["do", "{"]);
    assert!(
        said(&told).contains("`request`") && said(&told).contains("line 1"),
        "R1318: {}",
        told.out
    );
    assert_eq!(offers(&told), ["dna request --help"], "R1369");
}

/// Only the path of commands leads to one that is gone, never a word that is a value.
#[test]
fn a_value_is_never_taken_for_a_command_that_is_gone() {
    let ada = Ada::new();
    let get = ada.add(&["get"]);
    assert_eq!(ada.json(&["datum", "show", "get"])["datum"], *get);
    ada.done(&["view", "add", "open", "--include", "get"]);
    for typed in [
        &["datum", "--view", "open"][..],
        &["datum", "--view=open", "show", "get"],
        &["datum", "show", "--view", "open", "get"],
        &["datum", "--before", "get"],
        &["datum", "search", "find"],
        &["datum", "add", "inbox", "status=open"],
        &["datum", "add", "do"],
        &["fact", "show", "get"],
        &["datum", "search", "--", "do"],
    ] {
        let told = ada.run(typed);
        assert!(
            !told.out.contains("is gone") && !told.out.contains("is now"),
            "{typed:?}: {}",
            told.out
        );
    }
    // The option of a group before the command leads to it all the same.
    let told = ada.run(&["--format", "toon", "service", "status"]);
    assert_eq!(offers(&told), ["service --format toon"], "{}", told.out);
}

#[test]
fn no_help_names_what_is_gone() {
    let ada = Ada::new();
    for typed in [
        &["--help"][..],
        &["datum", "--help"],
        &["fact", "--help"],
        &["service", "--help"],
    ] {
        let help = ada.run(typed);
        assert_eq!(help.status, 0);
        for gone in [
            "open", "do", "inbox", "status", "restart", "thread", "answer", "get", "find", "edit", "withdraw",
        ] {
            let is_listed = help
                .out
                .lines()
                .any(|line| line.trim_start().split(' ').next() == Some(gone));
            assert!(!is_listed, "R1369: {typed:?} lists {gone}");
        }
    }
    let told = ada.run(&["thread", "--help"]);
    assert_eq!(told.status, 2, "R1369: {}", told.out);
}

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
        assert!(!is_json(&form("", typed)), "R575: an empty text says nothing");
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
