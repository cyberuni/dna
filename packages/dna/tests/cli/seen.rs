//! What a command does with something that is not in the view in use, and with what `--only` leaves out.

use super::*;

/// A store with the views `general` and `mission`, where Tom is a nurse in `general`.
fn started() -> Place {
    let place = Place::new();
    place.run(&["init", "--by", "Ada"]).done();
    place.view.set("general").unwrap();
    place.run(&["view", "add", "mission", "--by", "Ada"]).done();
    place.run(&["datum", "add", "Tom", "job=nurse", "--by", "Ada"]).done();
    place
}

fn refused(told: &Told, cause: &str) {
    assert_eq!(told.status, 1, "{}{}", told.out, told.err);
    assert!(told.out.contains(&format!("cause: {cause}\n")), "{}", told.out);
}

/// Everything that was recorded so far, without the point of the question.
fn recorded(place: &Place) -> Value {
    place.json(&["change", "recent", "--full"])["changes"].clone()
}

#[test]
fn what_changes_something_reads_its_name_in_the_view_in_use_only() {
    let place = started();
    let before = recorded(&place);
    let fact = place.json(&["fact", "show", "Tom", "job"])["facts"][0]["fact"].clone();
    for typed in [
        &["fact", "change", "Tom", "job=doctor"][..],
        &["fact", "correct", "Tom", "job=doctor"],
        &["fact", "remove", "Tom", "job"],
        &["datum", "remove", "Tom"],
        &["datum", "erase", "Tom", "--yes"],
    ] {
        for _ in 0..2 {
            let told = place.run_in("mission", &[typed, &["--by", "Ada"]].concat());
            refused(&told, "not-in-view");
            assert!(
                told.out.contains("\"\\\"Tom\\\" does not exist in mission\"") && told.out.contains(",general\n"),
                "R1282: {}",
                told.out
            );
            let help = told.help();
            assert_eq!(help.len(), 1, "R1282: {help:?}");
            assert!(help[0].ends_with("--view general"), "R1282: {help:?}");
            assert!(!help[0].contains("--yes"), "R1282: {help:?}");
        }
    }
    assert_eq!(recorded(&place), before, "R1282: nothing is recorded or erased");
    let fact = fact.as_str().unwrap();
    let typed = ["fact", "change", fact, "doctor", "--by", "Ada"];
    place.run_in("mission", &typed).done();
    let now = place.json(&["fact", "show", "Tom", "job"]);
    assert_eq!(
        now["facts"][0]["value"], "doctor",
        "R1282: an identity is taken in every view"
    );
}

#[test]
fn a_name_of_two_is_never_taken_to_remove_or_erase_one() {
    let place = started();
    let ids: Vec<Value> = (0..2)
        .map(|_| place.json(&["datum", "add", "Eve", "--by", "Ada"])["datum"].clone())
        .collect();
    let ids: Vec<&str> = ids.iter().map(|id| id.as_str().unwrap()).collect();
    // An alias that is exactly the text wins elsewhere, and not here.
    place.run(&["alias", "add", ids[0], "eve", "--by", "Ada"]).done();
    place.run(&["datum", "show", "eve"]).done();
    for typed in [&["datum", "remove", "eve"][..], &["datum", "erase", "eve", "--yes"]] {
        let told = place.run(&[typed, &["--by", "Ada"]].concat());
        refused(&told, "several-named");
        let help = told.help();
        for id in &ids {
            let offered = help.iter().find(|line| line.contains(id)).expect("R1285: one for each");
            assert!(!offered.contains("--yes"), "R1285: {help:?}");
            assert!(offered.contains(typed[1]), "R1285: {help:?}");
        }
    }
    // Two that are one are one to remove, and still two to erase.
    let me = place.json(&["datum", "show", "Ada"])["datum"].clone();
    let merge =
        json!({ "by": me, "view": "general", "datums": [{ "connects": { "duplicate": ids[0], "of": ids[1] } }] });
    place.run(&["do", &captured(&merge.to_string())]).done();
    refused(
        &place.run(&["datum", "erase", "Eve", "--yes", "--by", "Ada"]),
        "several-named",
    );
    place.run(&["datum", "remove", "Eve", "--by", "Ada"]).done();
}

#[test]
fn a_name_of_a_view_and_of_a_thing_leads_to_several() {
    let place = started();
    let thing = place.json(&["datum", "add", "Mission", "--by", "Ada"])["datum"].clone();
    let thing = thing.as_str().unwrap();
    // Here the thing has the text exactly, and the view does not.
    let shown = place.json(&["datum", "show", "Mission"]);
    assert_eq!(shown["datum"], thing, "R1241");
    let before = recorded(&place);
    refused(
        &place.run(&["fact", "add", "mission", "a=1", "--by", "Ada"]),
        "several-named",
    );
    assert_eq!(recorded(&place), before, "R1241: nothing is changed");
    // A removed view leads to nothing by its name, and what was meant for it goes nowhere else.
    place.run(&["view", "remove", "mission", "--by", "Ada"]).done();
    let shown = place.json(&["datum", "show", "mission"]);
    assert_eq!(shown["datum"], thing, "R1242: the other one is taken");
    place.run(&["view", "add", "plans", "--by", "Ada"]).done();
    place.run(&["view", "remove", "plans", "--by", "Ada"]).done();
    for name in ["plans", "Plans"] {
        assert_eq!(place.run(&["datum", "show", name]).status, 1, "R1242");
    }
}

#[test]
fn the_first_view_stays_by_its_name_and_by_its_identity() {
    let place = started();
    let view = place.json(&["view", "show", "general"])["view"].clone();
    let before = recorded(&place);
    for named in ["general", view.as_str().unwrap()] {
        for typed in [&["datum", "remove", named][..], &["datum", "erase", named, "--yes"]] {
            let told = place.run_in("mission", &[typed, &["--by", "Ada"]].concat());
            assert_eq!(told.status, 1, "R1244: {typed:?} {}", told.out);
        }
    }
    assert_eq!(recorded(&place), before, "R1244: nothing is recorded or erased");
}

#[test]
fn a_list_whose_members_are_in_another_view_says_so() {
    let place = started();
    place.run(&["datum", "add", "Tasks", "--by", "Ada"]).done();
    let empty = place.run_in("mission", &["set", "show", "Tasks"]).done();
    assert!(!empty.contains("members_outside"), "R1286: {empty}");
    place
        .run(&["set", "add", "Tasks", "--name", "one", "--by", "Ada"])
        .done();
    for typed in [
        &["set", "show", "Tasks"][..],
        &["thread", "read", "Tasks"],
        &["datum", "show", "Tasks"],
    ] {
        let told = place.run_in("mission", typed);
        assert_eq!(told.status, 0);
        assert!(told.out.contains("members_outside: "), "R899: {}", told.out);
        assert!(!told.out.contains("one"), "R899: it does not show them: {}", told.out);
        let there = told.help().into_iter().find(|line| line.ends_with("--view general"));
        let there = place
            .follow_in("mission", &there.expect("R899: the view that has it"), "Ada")
            .done();
        assert!(!there.contains("members_outside"), "R899: {there}");
        let all = place.run_in("mission", &[typed, &["--all"]].concat()).done();
        assert!(!all.contains("members_outside"), "R899: {all}");
    }
}

#[test]
fn only_says_what_it_leaves_out_that_no_longer_holds() {
    let place = started();
    place.run(&["datum", "add", "Hanna", "--by", "Ada"]).done();
    place.run(&["fact", "add", "Tom", "town=Rome", "--by", "Hanna"]).done();
    place
        .run(&["fact", "correct", "Tom", "town=Oslo", "--by", "Ada"])
        .done();
    let told = place.run(&["fact", "show", "Tom", "town", "--only", "Hanna"]);
    assert_eq!(told.status, 0);
    assert!(told.out.contains("0 facts hold in"), "R1291: {}", told.out);
    assert!(told.out.contains("recorded no longer holds"), "R1291: {}", told.out);
    assert!(!told.out.contains("Rome"), "R1291: it does not come back: {}", told.out);
    let help = told.help();
    let past = help
        .iter()
        .find(|line| line.contains("--history"))
        .expect("R1291: it offers the past");
    let past = place.follow(past, "Ada").done();
    assert!(past.contains("Rome") && past.contains("corrected"), "R1291: {past}");
    // What typed the past, or another time, is offered no other past.
    let typed = ["fact", "show", "Tom", "town", "--only", "Hanna", "--at", "2030-01-01"];
    let told = place.run(&typed);
    assert!(
        !told.help().iter().any(|line| line.contains("--history")),
        "R1291: {}",
        told.out
    );
}

#[test]
fn a_thing_keeps_its_name_where_only_what_somebody_recorded_is_shown() {
    let place = started();
    place.run(&["datum", "add", "Hanna", "--by", "Ada"]).done();
    for typed in [
        &["datum", "show", "Tom", "--only", "Hanna"][..],
        &["datum", "show", "Tom", "--only", "Hanna", "--history"],
        &["datum", "show", "Tom", "--only", "Hanna", "--at", "2030-01-01"],
    ] {
        let told = place.run(typed).done();
        assert!(told.contains("\nname: Tom\n"), "ask#R239: {told}");
        assert!(!told.contains("nurse"), "ask#R239: {told}");
        assert_eq!(place.json(typed)["name"], "Tom", "ask#R239");
    }
}

#[test]
fn the_view_of_erasures_offers_nothing_that_records() {
    let place = started();
    place.run(&["datum", "add", "Gone", "--by", "Ada"]).done();
    for _ in 0..2 {
        for typed in [
            &["datum"][..],
            &["thread", "list"],
            &["datum", "show", "Tom"],
            &["datum", "search", "x"],
        ] {
            let told = place.run_in("dna_log:erasures", typed);
            for line in told.help() {
                for verb in [" add ", " change ", " correct ", " remove ", " post "] {
                    assert!(
                        !line.contains(verb) || line.contains("dna view "),
                        "R583: {typed:?}: {line}"
                    );
                }
            }
        }
        place.run(&["datum", "erase", "Gone", "--yes", "--by", "Ada"]);
    }
}
