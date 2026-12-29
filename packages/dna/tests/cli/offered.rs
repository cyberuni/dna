//! What is refused in which words, and that each step that is offered can be run as it stands.

use super::{names::Ada, Place, Told};
use serde_json::{json, Value};

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

/// The message of a refusal.
fn message(told: &Told) -> String {
    assert_ne!(told.status, 0, "{}", told.out);
    let line = told.out.lines().next().unwrap().strip_prefix("error: ").unwrap();
    match line.starts_with('"') {
        true => serde_json::from_str(line).unwrap(),
        false => line.into(),
    }
}

/// commands#R881
#[test]
fn what_does_not_exist_is_told_in_the_same_words() {
    let ada = Ada::new();
    ada.done(&["view", "add", "mission"]);
    ada.done(&["datum", "add", "Tom", "job=nurse"]);
    ada.done(&["alias", "add", "Tom", "tommy"]);
    let mark = ada.me.split_once('/').unwrap().0;
    let far = format!("{mark}/999");
    for (typed, text) in [
        (&["datum", "show", "nope"][..], "nope"),
        (&["datum", "show", "nope", "--all"], "nope"),
        (&["datum", "add", "x", "--by", "nope"], "nope"),
        (&["view", "show", "nope"], "nope"),
        (&["view", "remove", "nope"], "nope"),
        (&["view", "change", "chat", "--exclude", "nope"], "nope"),
        (&["datum", "--view", "nope"], "nope"),
        (&["fact", "show", "Tom", "nope"], "nope"),
        (&["fact", "show", "Tom", "--at", "nope"], "nope"),
        (&["alias", "show", "nope"], "nope"),
        (&["alias", "remove", "nope"], "nope"),
        (&["log", "--since", "nope"], "nope"),
        (&["log", "nope"], "nope"),
        (&["list", "show", "nope"], "nope"),
        (&["datum", "show", &far], &far),
        (&["view", "show", &far], &far),
    ] {
        assert_eq!(
            message(&ada.run(typed)),
            format!("{text:?} does not exist"),
            "{typed:?}"
        );
    }
    for (typed, says) in [
        (&["view", "show", "Tom"][..], r#""Tom" is no view"#),
        (&["view", "show", "tommy"], r#""tommy" is no view"#),
        (&["view", "show", &ada.me], &format!("{:?} is no view", ada.me)),
        (&["fact", "show", "Tom", "tommy"], r#""tommy" is no field"#),
        (&["alias", "remove", "Tom"], r#""Tom" is no alias"#),
        (&["log", "--since", "Tom"], r#""Tom" is no point"#),
        (
            &["datum", "remove", "Tom", "--view", "mission"],
            r#""Tom" does not exist in mission"#,
        ),
        (
            &["alias", "remove", "tommy", "--view", "mission"],
            r#""tommy" does not exist in mission"#,
        ),
        (
            &["view", "change", "mission", "--exclude", "Tom"],
            r#""Tom" does not exist in mission"#,
        ),
    ] {
        assert_eq!(message(&ada.run(typed)), says, "{typed:?}");
    }
    let told = ada.run(&["datum", "show", "nope"]);
    assert!(told.out.contains("cause: not-named"), "{}", told.out);
    assert!(
        told.help()[0].ends_with("datum search nope --view chat"),
        "R944: {}",
        told.out
    );
    assert!(
        ada.run(&["view", "show", "nope"]).help()[0].ends_with("view list"),
        "R583"
    );
}

/// commands#R883: a removed view in `DNA_VIEW` is as wrong as one that never was.
#[test]
fn a_removed_view_of_the_environment_is_refused_or_told() {
    let ada = Ada::new();
    let side = text(&ada.json(&["view", "add", "side"])["view"]);
    let removal = text(&ada.json(&["view", "remove", "side"])["removal"]);
    for named in ["side", &side] {
        let told = ada.place.run_in(named, &["datum"]);
        let says = format!("the view {named:?} was removed, and DNA_VIEW names it as the view to use");
        assert_eq!(message(&told), says);
        assert_eq!(told.help()[0], "unset DNA_VIEW");
        assert!(
            told.help()[1].contains(&format!("datum remove {removal}")),
            "{}",
            told.out
        );
        let told = ada.place.json_in(named, &["view", "list"]);
        assert_eq!(
            told["note"],
            format!("DNA_VIEW names {named:?}, a view that was removed"),
            "R576"
        );
    }
    // Once it is back, nothing is wrong with it.
    let told = ada.place.run_in(&side, &["datum", "remove", &removal, "--by", &ada.me]);
    assert!(told.status == 0 && !told.out.contains("DNA_VIEW"), "{}", told.out);
    // A view that a command names itself is used, whatever is set.
    let told = ada.place.run_in("nothing", &["datum", "--view", "chat"]);
    assert!(told.status == 0 && !told.out.contains("note:"), "{}", told.out);
    assert_eq!(told.help()[0], "unset DNA_VIEW", "R583");
}

/// commands#R883, commands#R1184
#[test]
fn a_new_store_offers_init_whatever_the_environment_names() {
    let place = Place::new();
    for typed in [&["datum"][..], &["fact"], &["alias"], &["list"]] {
        let told = place.run_in("nothing", typed);
        assert_eq!(told.status, 1, "{typed:?}: {}", told.out);
        assert_eq!(told.help().len(), 2, "{}", told.out);
        assert_eq!(told.help()[0], "unset DNA_VIEW");
        assert!(told.help()[1].ends_with("init --by <you>"), "{}", told.out);
    }
    for typed in [&[][..], &["view"], &["view", "list"]] {
        let told = place.run_in("nothing", typed);
        assert_eq!(told.status, 0, "{typed:?}: {}", told.out);
        assert!(told.out.contains("which is no view of this store") && told.out.contains("init --by <you>"));
    }
    // The view that it names is made, so nothing is wrong with it then.
    let told = place.run_in("general", &["init", "--by", "Ada"]).done();
    assert!(!told.contains("note:") && !told.contains("unset"), "{told}");
}

/// commands#R1314
#[test]
fn what_was_removed_is_offered_back() {
    let ada = Ada::new();
    let side = text(&ada.json(&["view", "add", "side"])["view"]);
    let team = ada.add(&["Team"]);
    let tom = ada.add(&["Tom"]);
    ada.done(&["list", "change", "Team", "--add", "Tom"]);
    ada.done(&["view", "change", "chat", "--include", &team, "--include", &tom]);
    let of_view = text(&ada.json(&["view", "remove", "side"])["removal"]);
    let of_list = text(&ada.json(&["datum", "remove", "Team"])["removal"]);
    let of_tom = text(&ada.json(&["datum", "remove", "Tom"])["removal"]);
    let offers = |typed: &[&str], one: &str| ada.run(typed).help().iter().any(|line| line.contains(one));
    let back = |of: &str| format!("datum remove {of} --by <your-identity>");
    for typed in [&["view", "show", "chat"][..], &["view", "show", "chat", "--history"]] {
        assert!(offers(typed, &back(&of_view)) && offers(typed, &format!("datum --view {side}")));
        assert!(offers(typed, &back(&of_list)) && offers(typed, &format!("list show {team}")));
        assert!(!offers(typed, &back(&of_tom)), "it is no view and no list");
    }
    assert!(offers(&["view", "show", "side"], &format!("datum --view {side}")));
    assert!(offers(&["datum", "show", &team], &format!("list show {team}")));
    assert!(offers(&["list", "show", &team], &back(&of_list)));
    assert!(offers(
        &["datum", "search", "Team", "--history"],
        &format!("list show {team}")
    ));
    // Nothing brings back what was erased as a whole.
    ada.done(&["datum", "erase", &side, "--yes"]);
    assert!(!offers(&["view", "show", &side], "datum"));
    // What somebody wrote is not taken for it.
    let name = format!("x (removed) ({tom})");
    ada.done(&["datum", "add", &name]);
    assert!(!offers(&["datum"], &back(&of_tom)));
}

/// The offered commands, without the store that each names.
fn offers(told: &Told) -> Vec<String> {
    let help = told.help();
    help.iter()
        .map(|one| {
            let words = one.split_once("a.dna ").map_or(one.as_str(), |(_, words)| words);
            format!("dna {words}")
        })
        .collect()
}

/// views#R1316, commands#R881, R1002
#[test]
fn a_view_never_includes_what_does_not_exist() {
    let ada = Ada::new();
    ada.done(&["view", "add", "mission"]);
    ada.add(&["Ben", "--view", "mission"]);
    let refused = |typed: &[&str], told: &str| {
        let (last, views) = (ada.last(), ada.json(&["view", "list"])["views"].clone());
        let it = ada.run(typed);
        assert_eq!(message(&it), told, "{typed:?}");
        assert!(it.out.contains("cause: not-named"), "{}", it.out);
        assert_eq!(ada.last(), last, "{typed:?} recorded something");
        assert_eq!(ada.json(&["view", "list"])["views"], views, "{typed:?}");
        offers(&it)
    };
    let tomm = "\"Tomm\" does not exist";
    assert_eq!(
        refused(
            &["view", "change", "mission", "--include", "Tomm", "--include", "Ben"],
            tomm
        ),
        [
            "dna view change mission --include Ben --by Ada",
            "dna datum add Tomm --by Ada --view mission",
            "dna datum search Tomm --all",
        ]
    );
    // Nothing is left of the command.
    assert_eq!(
        refused(&["view", "change", "mission", "--include", "Tomm"], tomm),
        [
            "dna datum add Tomm --by Ada --view mission",
            "dna datum search Tomm --all"
        ]
    );
    // What is taken out is never made. Each is told once, as typed and in that order.
    assert_eq!(
        refused(
            &[
                "view",
                "change",
                "mission",
                "--exclude",
                "Benn",
                "--include",
                "Tomm",
                "--include=Kim",
                "--include",
                "Tomm",
            ],
            "\"Benn\", \"Tomm\" and \"Kim\" do not exist"
        ),
        [
            "dna datum add Tomm --by Ada --view mission",
            "dna datum add Kim --by Ada --view mission",
            "dna datum search Benn --all",
            "dna datum search Tomm --all",
            "dna datum search Kim --all",
        ]
    );
    // An identity that the store does not hold is no name, and nothing has a word in `...`.
    let far = format!("{}/999", ada.me.split_once('/').unwrap().0);
    let told = refused(
        &["view", "change", "mission", "--include", &far, "--include", "Ben"],
        &format!("{far:?} does not exist"),
    );
    assert_eq!(told[0], "dna view change mission --include Ben --by Ada");
    assert!(!told.iter().any(|one| one.contains("datum add")), "{told:?}");
    // Five of each at most.
    let many = ["A1", "A2", "A3", "A4", "A5", "A6", "A7"];
    let typed: Vec<&str> = many.iter().flat_map(|one| ["--include", one]).collect();
    let told = ada.run(&[&["view", "change", "mission"], &typed[..]].concat());
    let count = |what: &str| offers(&told).iter().filter(|one| one.contains(what)).count();
    assert_eq!((count("datum add"), count("datum search")), (5, 5), "{}", told.out);

    // A new view is not made either.
    assert_eq!(
        refused(&["view", "add", "crew", "--include", "Tomm", "--include", "Ben"], tomm),
        [
            "dna view add crew --include Ben --by Ada --view chat",
            "dna datum search Tomm --all"
        ]
    );
    assert_eq!(
        refused(&["view", "add", "crew", "--by", "Kim", "--include", "Tomm"], tomm)[0],
        "dna view add crew --by Kim --view chat"
    );
    // Only the author can be new, and `--include` of the same text, in any case, is that one.
    let made = ada.json(&[
        "view",
        "add",
        "crew",
        "--by",
        "Kim",
        "--include",
        "kim",
        "--include",
        "Kim",
    ]);
    assert_eq!(made["new"], json!([made["by"]]), "{made}");
    assert_eq!(made["includes"], json!([made["by"]]), "{made}");
    // Once it is there, it can be included.
    ada.add(&["Tomm", "--view", "mission"]);
    ada.done(&["view", "change", "mission", "--include", "Tomm", "--include", "Ben"]);

    // A removed view keeps its name, and is told of as one (commands#R1242).
    ada.done(&["view", "add", "old"]);
    ada.done(&["view", "remove", "old"]);
    for way in ["--include", "--exclude"] {
        let told = ada.run(&["view", "change", "mission", way, "old"]);
        assert!(told.out.contains("cause: removed-view"), "{way}: {}", told.out);
    }
}

/// views#R1316, store#R25: the requests follow the same rule.
#[test]
fn a_request_never_has_a_view_include_what_does_not_exist() {
    let ada = Ada::new();
    let ask = |request: Value| ada.run(&["request", &request.to_string(), "--format", "json"]);
    let last = ada.last();
    for request in [
        json!({ "do": "change-view", "view": "chat", "by": ada.me, "include": ["Tomm"], "exclude": ["Kim"] }),
        json!({ "do": "new-view", "name": "crew", "by": ada.me, "include": ["Tomm", ada.me, "Kim", "Tomm"] }),
        // Without `any_case`, `kim` is not the author.
        json!({ "do": "new-view", "name": "crew", "by": "tomm", "include": ["Tomm", "Kim"] }),
    ] {
        let told = ask(request);
        assert_eq!(told.status, 1, "{}", told.out);
        let refused: Value = serde_json::from_str(told.err.lines().last().unwrap()).unwrap();
        assert_eq!(refused["cause"], "not-found", "{refused}");
        assert_eq!(refused["missing"], json!(["Tomm", "Kim"]), "{refused}");
        assert_eq!(refused["message"], "\"Tomm\" and \"Kim\" do not exist", "{refused}");
        assert_eq!(ada.last(), last);
    }
}

/// commands#R583: each step that these offer is run, in the environment of the command, on a copy of the store.
#[test]
fn each_offered_step_can_be_run() {
    let ada = Ada::new();
    ada.done(&["view", "add", "side", "--view", "chat"]);
    ada.done(&["view", "add", "gone", "--view", "side"]);
    ada.done(&["datum", "add", "Tom", "job=nurse", "size=5"]);
    ada.done(&["datum", "add", "--", "-odd = name"]);
    ada.done(&["alias", "add", "Tom", "tommy"]);
    ada.done(&["datum", "add", "Team"]);
    ada.done(&["list", "change", "Team", "--add", "Tom"]);
    ada.done(&["list", "change", "Team", "--add", "Eve"]);
    ada.done(&["fact", "change", "Tom", "job=doctor"]);
    ada.done(&["datum", "add", "Old", "--view", "side"]);
    ada.done(&["view", "change", "side", "--include", "Tom", "--include", "Team"]);
    ada.done(&["view", "change", "side", "--exclude", "Team"]);
    ada.done(&["datum", "remove", "Eve"]);
    ada.done(&["view", "remove", "gone"]);
    let all: &[&[&str]] = &[
        &[],
        &["view"],
        &["datum"],
        &["fact"],
        &["list"],
        &["alias"],
        &["change"],
        &["store"],
        &["store", "show"],
        &["view", "list"],
        &["view", "show", "chat"],
        &["view", "show", "side"],
        &["view", "show", "side", "--history"],
        &["view", "show", "gone"],
        &["view", "show", "nope"],
        &["view", "show", "dna_log:erasures"],
        &["view", "add", "more", "--view", "side", "--by", "Ada"],
        &["view", "add", "gone", "--by", "Ada"],
        &["view", "change", "side", "--exclude", "Tom", "--by", "Ada"],
        &["view", "remove", "side", "--by", "Ada"],
        &[
            "view",
            "change",
            "side",
            "--include",
            "Zed",
            "--include",
            "Eli",
            "--exclude",
            "Tom",
            "--by",
            "Ada",
        ],
        &[
            "view",
            "change",
            "side",
            "--include",
            "Zed",
            "--exclude",
            "a = b",
            "--by",
            "Ada",
        ],
        &[
            "view",
            "change",
            "side",
            "--include",
            "-odd",
            "--include",
            "...",
            "--by",
            "Ada",
        ],
        &[
            "view",
            "change",
            "side",
            "--include",
            "nobody",
            "--exclude",
            "Eve",
            "--by",
            "Ada",
        ],
        &[
            "view",
            "add",
            "more",
            "--include",
            "Zed",
            "--include",
            "Tom",
            "--by",
            "Ada",
        ],
        &["view", "add", "gone", "--include", "Zed", "--by", "Ada"],
        &["init", "--by", "Ada"],
        &["datum", "show", "Tom"],
        &["datum", "show", "Tom", "--history"],
        &["datum", "show", "Tom", "--all"],
        &["datum", "show", "Team", "--view", "side"],
        &["datum", "show", "nope"],
        &["datum", "show", "nope", "--all"],
        &["datum", "search", "Tom"],
        &["datum", "search", "Eve", "--history"],
        &["datum", "search", "zzz"],
        &["datum", "add", "New", "job=cook", "--by", "Ada"],
        &["datum", "remove", "Tom", "--by", "Ada"],
        &["datum", "remove", "Old", "--by", "Ada"],
        &["datum", "erase", "Tom", "--by", "Ada"],
        &["fact", "show", "Tom"],
        &["fact", "show", "Tom", "job", "--history"],
        &["fact", "add", "Tom", "town=Bern", "--by", "Ada"],
        &["fact", "change", "Tom", "job=cook", "--by", "Ada"],
        &["fact", "remove", "Tom", "job", "--by", "Ada"],
        &["fact", "change", "Old", "job=cook", "--by", "Ada"],
        &["alias", "list"],
        &["alias", "show", "tommy"],
        &["alias", "remove", "tommy", "--by", "Ada"],
        &["list", "show", "Team"],
        &["list", "show", "Team", "--depth", "2"],
        &["list", "change", "Team", "--add", "Old", "--by", "Ada"],
        &["list", "show", "Team", "--history"],
        &["list", "show", "Team", "--without", "job=nurse", "--without", "size"],
        &["list", "show", "Team", "--without-field", "size"],
        &["list", "show", "Team", "--without", "nope"],
        &["thread"],
        &["thread", "list", "--most", "3"],
        &["thread", "read", "Team", "--most", "3"],
        &["thread", "post", "Team", "Hi = there", "--awaits", "Tom", "--by", "Ada"],
        &[
            "thread",
            "post",
            "Team",
            "Hi",
            "--answers",
            "Tom",
            "--direction",
            "--by",
            "Ada",
        ],
        &["log"],
        &["log", "Tom", "--limit", "1"],
        &["change", "recent"],
        &["change", "list"],
    ];
    ada.done(&["service", "stop"]);
    let file = ada.place.store();
    let copied = || {
        let place = Place::new();
        std::fs::copy(&file, place.store()).unwrap();
        place
    };
    let next = std::sync::atomic::AtomicUsize::new(0);
    let views = ["chat", "side", "", "nothing"];
    let failed = std::sync::Mutex::new(vec![]);
    let one = || loop {
        let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(typed) = all.get(at / views.len()) else { break };
        let used = views[at % views.len()];
        let place = copied();
        let told = place.run_in(used, typed);
        place.run(&["service", "stop"]).done();
        let done = std::fs::read(place.store()).unwrap();
        let mut used = used;
        // The command that was typed is offered in the view that is there, and can be refused there for another reason
        // (R1183).
        let names_no_view = told.out.contains("cause: no-view");
        for step in told.help() {
            // Each is run on the store as the command left it.
            place.run(&["service", "stop"]).done();
            std::fs::write(place.store(), &done).unwrap();
            let run = place.follow_in(used, &step, &ada.me);
            if step == "unset DNA_VIEW" {
                used = "";
            }
            let is_ok = run.status == 0 || (names_no_view && run.status == 1);
            if !is_ok {
                failed.lock().unwrap().push(format!(
                    "{typed:?} in {used:?} offers {step}\n{}{}\nof: {}",
                    run.out, run.err, told.out
                ));
            }
        }
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..8).map(|_| scope.spawn(one)).collect();
        threads.into_iter().for_each(|thread| thread.join().unwrap());
    });
    let failed = failed.into_inner().unwrap();
    assert!(failed.is_empty(), "R583: {}: {}", failed.len(), failed.join("\n---\n"));
}

/// commands#R583: with a name of several, only those are offered for which the command would be done.
#[test]
fn one_of_several_is_offered_only_where_it_can_be() {
    let ada = Ada::new();
    ada.done(&["view", "add", "mission"]);
    let there = ada.add(&["Kim", "--view", "mission"]);
    let included = ada.add(&["Kim"]);
    let other = text(&ada.json(&["datum", "add", "Kim"])["datum"]);
    ada.done(&["view", "change", "mission", "--include", &included]);
    let offered = |way: &str| offers(&ada.run(&["view", "change", "mission", way, "Kim"]));
    let of = |way: &str, id: &str| format!("dna view change mission {way} {id} --by Ada");
    // In the view, a name leads first to what is there.
    assert_eq!(
        offered("--exclude"),
        [of("--exclude", &there), of("--exclude", &included)]
    );
    assert_eq!(offered("--include"), [of("--include", &there)]);
    ada.done(&["view", "change", "mission", "--exclude", &there, "--exclude", &included]);
    assert!(offered("--exclude").is_empty(), "none of them is in it");
    let offered = offered("--include");
    assert_eq!(offered.len(), 3, "{offered:?}");
    assert!(offered.contains(&of("--include", &other)), "{offered:?}");
}

/// commands#R1282, R583: what is offered in another view can be done there.
#[test]
fn what_is_offered_in_another_view_fits_what_holds_there() {
    let ada = Ada::new();
    ada.done(&["view", "add", "mission"]);
    let tom = ada.add(&["Tom", "age=3"]);
    let mut all = vec![];
    for (typed, offer) in [
        (
            &["fact", "change", "Tom", "job=x"][..],
            "dna fact add Tom job=x --by Ada --view chat",
        ),
        (
            &["fact", "correct", "Tom", "job=x", "age=4"],
            "dna fact add Tom job=x --by Ada --view chat",
        ),
        (
            &["fact", "change", "Tom", "age=4"],
            "dna fact change Tom age=4 --by Ada --view chat",
        ),
        (
            &["fact", "remove", "Tom", "age"],
            "dna fact remove Tom age --by Ada --view chat",
        ),
        (&["fact", "remove", "Tom", "job"], "dna datum show Tom --view chat"),
    ] {
        let typed = [typed, &["--view", "mission"]].concat();
        ada.refused(&typed, "not-in-view");
        let told = ada.run(&typed);
        assert_eq!(offers(&told)[0], offer, "{typed:?}");
        all.push(told);
    }
    for told in &all {
        ada.follow_all(told);
    }
    // In no view, its identity is what is taken.
    ada.done(&["view", "change", "chat", "--exclude", &tom]);
    let told = ada.run(&["fact", "change", "Tom", "town=x", "--view", "mission"]);
    assert_eq!(
        offers(&told),
        [format!("dna fact add {tom} town=x --by Ada --view mission")]
    );
    ada.follow_all(&told);
}

/// commands#R1314: for 5 of them at most, and what is no view and no list counts for none.
#[test]
fn only_the_first_few_that_were_removed_are_offered() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom"]);
    ada.done(&["view", "change", "chat", "--include", &tom]);
    ada.done(&["datum", "remove", "Tom"]);
    let views: Vec<String> = (0..6)
        .map(|at| text(&ada.json(&["view", "add", &format!("v{at}")])["view"]))
        .collect();
    for at in 0..6 {
        ada.done(&["view", "remove", &format!("v{at}")]);
    }
    let told = ada.run(&["view", "show", "chat"]);
    let shows: Vec<String> = offers(&told)
        .into_iter()
        .filter(|one| {
            one.contains("datum --view v") || views.iter().any(|id| one.ends_with(&format!("datum --view {id}")))
        })
        .collect();
    let first: Vec<String> = views[..5].iter().map(|id| format!("dna datum --view {id}")).collect();
    assert_eq!(shows, first, "{}", told.out);
}

/// commands#R1314: a change offers back only what it changed.
#[test]
fn a_change_offers_back_only_what_it_is_about() {
    let ada = Ada::new();
    ada.add(&["Kim"]);
    let side = text(&ada.json(&["view", "add", "side"])["view"]);
    ada.done(&["view", "remove", "side"]);
    let told = ada.run(&["view", "change", "chat", "--include", "Kim"]);
    assert!(told.out.contains("side (removed)"), "{}", told.out);
    assert_eq!(offers(&told), ["dna view show chat"]);
    // It names the view that it knows.
    let team = ada.add(&["Team"]);
    ada.done(&["list", "change", "Team", "--add", "Kim"]);
    ada.done(&["view", "change", "chat", "--include", &team]);
    ada.done(&["datum", "remove", "Team"]);
    let told = ada
        .place
        .run_in("", &["view", "change", "chat", "--exclude", &team, "--by", "Ada"]);
    assert!(
        !told.out.contains("<view>") && !offers(&told).concat().contains(&side),
        "{}",
        told.out
    );
    assert!(
        offers(&told).contains(&format!("dna list show {team} --view chat")),
        "{}",
        told.out
    );
    ada.follow_all(&told);
}

/// store#R32, commands#R1242: what was removed can still be taken out, a removed view is not included, and no view
/// includes itself.
#[test]
fn a_view_and_what_was_removed() {
    let ada = Ada::new();
    let chat = text(&ada.json(&["view", "show", "chat"])["view"]);
    let side = text(&ada.json(&["view", "add", "side"])["view"]);
    let tom = ada.add(&["Tom"]);
    ada.done(&["view", "change", "chat", "--include", &tom]);
    ada.done(&["view", "remove", "side"]);
    ada.done(&["datum", "remove", "Tom"]);
    let includes = || {
        ada.json(&["view", "show", "chat"])["includes"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!(includes(), 2);
    for typed in [
        &["view", "change", "chat", "--include", &side][..],
        &["view", "change", "chat", "--include", "side"],
        &["view", "add", "new", "--include", &side],
    ] {
        let refused = ada.refused(typed, "removed-view");
        assert!(
            refused["message"]
                .as_str()
                .unwrap()
                .contains("the view \"side\" was removed"),
            "{refused}"
        );
    }
    // Nothing is offered to be recorded in a view that was removed.
    let told = ada.run(&["datum", "--view", &side]);
    assert!(told.status == 0 && !told.out.contains("datum add"), "{}", told.out);
    let told = ada.run(&["view", "change", "chat", "--exclude", &side, "--exclude", &tom]);
    assert!(told.status == 0 && includes() == 0, "{}{}", told.out, told.err);
    ada.refused(&["view", "change", "chat", "--exclude", &side], "not-in-view");

    for this in ["chat", &chat] {
        let refused = ada.refused(&["view", "change", "chat", "--include", this], "not-understood");
        assert!(
            refused["message"].as_str().unwrap().contains("does not include itself"),
            "{refused}"
        );
    }
}

/// store#{R32, K60}: a view that was merged with one that is there is not removed as a whole.
#[test]
fn one_of_two_merged_views_that_was_removed_can_be_included() {
    let ada = Ada::new();
    let [old, new] = ["old", "new"].map(|name| text(&ada.json(&["view", "add", name])["view"]));
    ada.done(&["view", "change", "chat", "--exclude", &old, "--exclude", &new]);
    let capture = |connects: Value| {
        let datums = json!([{ "connects": connects }]);
        let ask = json!({ "do": "capture", "by": ada.me, "view": "chat", "datums": datums });
        ada.done(&["request", &ask.to_string()]);
    };
    capture(json!({ "duplicate": old, "of": new }));
    // `datum remove` takes away both at once.
    capture(json!({ "removes": old }));
    ada.done(&["view", "change", "chat", "--include", &old]);
    ada.done(&["view", "add", "more", "--include", &old]);
    ada.done(&["view", "change", "chat", "--exclude", &old]);
    capture(json!({ "removes": new }));
    for typed in [
        &["view", "change", "chat", "--include", &old][..],
        &["view", "change", "chat", "--include", &new],
        &["view", "add", "other", "--include", &old],
    ] {
        ada.refused(typed, "removed-view");
    }
}

/// store#R27
#[test]
fn a_word_of_dna_is_no_thing_for_a_view() {
    let ada = Ada::new();
    let refused = ada.refused(&["view", "change", "chat", "--include", "dna:name"], "not-a-person");
    let message = refused["message"].as_str().unwrap();
    assert!(
        message.starts_with("dna:name is a word of DNA itself. ") && !message.contains("person"),
        "{message}"
    );
}

/// commands#R583: what settles only a part of what is wrong is not offered as if it would do.
#[test]
fn an_offer_that_would_be_refused_is_not_made() {
    let ada = Ada::new();
    for name in ["dup", "dup", "kim", "kim", "tom"] {
        ada.done(&["datum", "add", name]);
    }
    ada.done(&["view", "add", "m"]);
    ada.done(&["view", "add", "inner"]);
    ada.done(&["view", "change", "m", "--include", "inner"]);
    ada.done(&["view", "add", "old"]);
    ada.done(&["view", "remove", "old", "--view", "chat"]);
    let change = |more: &[&str]| ada.run(&[&["view", "change", "m"][..], more].concat());
    assert_eq!(change(&["--include", "dup"]).help().len(), 2);
    assert_eq!(change(&["--include", "dup", "--include", "tom"]).help().len(), 2);
    for more in [
        &["--include", "dup", "--include", "Nob"][..],
        &["--include", "dup", "--include", "inner"],
        &["--include", "dup", "--include", "kim"],
        &["--include", "dup", "--exclude", "DUP"],
        &["--include", "dup", "--exclude", "dup"],
        &["--include", "old", "--include", "Nob"],
    ] {
        let told = change(more);
        assert_eq!(told.status, 1, "{more:?}: {}", told.out);
        let offers = told.help();
        assert!(
            !offers.iter().any(|one| one.contains("view change")),
            "{more:?}: {}",
            told.out
        );
    }
    // What else is wrong is told, once (R1318).
    for (more, why) in [
        (&["--include", "dup", "--include", "Nob"][..], "\"Nob\" does not exist"),
        (
            &["--include", "dup", "--include", "inner"],
            ". Besides, the view includes \"inner\" already",
        ),
        (&["--include", "dup", "--include", "kim"], "\"kim\" stands for 2"),
        (
            &["--include", "dup", "--exclude", "dup"],
            "\"dup\" is named both to include and to exclude",
        ),
        (&["--exclude", "dup"], "\"dup\" does not exist in m"),
        (
            &["--include", "Nob", "--include", "inner"],
            ". Besides, the view includes \"inner\" already",
        ),
        (&["--include", "Nob", "--include", "dup"], "\"Nob\" does not exist"),
    ] {
        let said = message(&change(more));
        assert_eq!(said.matches(why).count(), 1, "{more:?}: {said}");
    }
    let said = message(&change(&["--include", "dup"]));
    assert!(!said.contains("Besides") && !said.contains("exist"), "{said}");
    // A reason that begins with an identity or a word of DNA keeps each letter of it.
    let view = text(&ada.json(&["view", "show", "m"])["view"]);
    let said = message(&change(&["--include", "dup", "--include", "m"]));
    assert!(said.contains(&format!(". Besides, {view} is the view")), "{said}");
    let said = message(&change(&["--include", "dup", "--include", "dna:name"]));
    assert!(said.contains(". Besides, dna:name is a word of DNA"), "{said}");
    ada.done(&["list", "change", "tom", "--add", "tea"]);
    ada.done(&["fact", "add", "tea", "state=done"]);
    for typed in [
        &["list", "show", "tom", "--without", "nam=x", "--without", "name"][..],
        &["list", "move", "tea", "--from", "tom", "--to", "nowhere", "--view", "m"],
        &["datum", "erase", "tea", "--field", "job", "--view", "m"],
    ] {
        let told = ada.run(typed);
        assert_ne!(told.status, 0, "{typed:?}");
        ada.follow_all(&told);
    }
}

/// commands#R583: what is only tried records nothing and says nothing.
#[test]
fn what_is_offered_was_tried_and_changed_nothing() {
    let ada = Ada::new();
    for name in ["dup", "dup"] {
        ada.done(&["datum", "add", name]);
    }
    for typed in [
        &["view", "change", "chat", "--include", "dup"][..],
        &["datum", "remove", "dup"],
        &["fact", "change", "dup", "a=b"],
        &["view", "add", "new", "--include", "dup"],
    ] {
        let refused = ada.refused(typed, "several-named");
        assert!(!refused["help"].as_array().unwrap().is_empty(), "{refused}");
    }
}

/// views#R1317
#[test]
fn a_request_for_a_view_can_only_tell() {
    let ada = Ada::new();
    let tom = ada.add(&["Tom"]);
    ada.done(&["view", "add", "m"]);
    let change = |more: &Value| {
        let mut ask = json!({ "do": "change-view", "view": "m", "by": ada.me, "only_tell": true });
        ask.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        ask.to_string()
    };
    let new = |include: &str| {
        json!({ "do": "new-view", "name": "n", "by": ada.me, "include": [include], "only_tell": true }).to_string()
    };
    let before = ada.last();
    let told = ada.json(&["request", &change(&json!({ "include": ["Tom"] }))]);
    assert_eq!(told["included"], json!([tom]), "{told}");
    assert_eq!(
        (&told["excluded"], &told["only_told"]),
        (&json!([]), &json!(true)),
        "{told}"
    );
    assert_eq!(ada.json(&["request", &new("Tom")])["only_told"], true);
    assert_eq!(ada.last(), before, "nothing was recorded");
    ada.refused(&["request", &change(&json!({ "include": ["Nob"] }))], "not-found");
    ada.refused(&["request", &new("Nob")], "not-found");
    ada.refused(&["view", "show", "n"], "not-a-view");
}

/// commands#R583: a step that does something by itself is offered whatever else is wrong.
#[test]
fn a_new_datum_is_offered_beside_one_that_is_included_already() {
    let ada = Ada::new();
    ada.done(&["view", "add", "mission"]);
    ada.done(&["datum", "add", "Ben"]);
    ada.done(&["view", "change", "mission", "--include", "Ben"]);
    let told = ada.run(&["view", "change", "mission", "--include", "Tomm", "--include", "Ben"]);
    let said = message(&told);
    assert!(
        said.contains("\"Tomm\" does not exist") && said.contains("\"Ben\" already"),
        "{said}"
    );
    let add = told
        .help()
        .into_iter()
        .find(|one| one.contains("datum add Tomm"))
        .unwrap();
    assert!(add.contains("--view mission"), "{add}");
    assert!(!told.out.contains("view change"), "{}", told.out);
    ada.follow(&add).done();
}

/// commands#R1318: a command whose name is gone tells what is wrong with the one in its place.
#[test]
fn a_command_that_is_gone_tells_why_the_one_in_its_place_would_be_refused() {
    let ada = Ada::new();
    ada.done(&["view", "add", "m"]);
    ada.done(&["datum", "add", "Pool"]);
    let told = ada.run(&["fact", "edit", "Pool", "tag", "1", "--view", "m"]);
    assert_eq!(told.status, 2, "{}", told.out);
    assert!(message(&told).ends_with("\"Pool\" does not exist in m"), "{}", told.out);
    assert_eq!(told.help().len(), 1, "{}", told.out);
    assert!(told.help()[0].ends_with("fact change --help"), "{}", told.out);
}

/// commands#R1318: a command that is offered in another view, and would be refused there, tells nothing of it.
#[test]
fn what_is_wrong_in_another_view_only_is_not_told() {
    let ada = Ada::new();
    ada.done(&["view", "add", "m"]);
    ada.done(&["datum", "add", "Pool", "tag=1"]);
    ada.done(&["fact", "add", "Pool", "tag=2"]);
    for typed in [
        &["fact", "remove", "Pool", "tag"][..],
        &["fact", "change", "Pool", "tag=3"],
        &["fact", "correct", "Pool", "tag=3"],
        &["fact", "add", "Pool", "with=@Nob"],
        &["datum", "erase", "Pool", "--field", "tag", "--yes"],
        &["datum", "erase", "Pool", "--field", "nofield", "--yes"],
        &["datum", "remove", "Pool"],
        &["fact", "edit", "Pool", "tag", "3"],
        &["fact", "withdraw", "Pool", "tag"],
    ] {
        let named = ada.run(&[typed, &["--view", "m"]].concat());
        let set = ada.place.run_in("m", &[typed, &["--by", &ada.me]].concat());
        for told in [named, set] {
            let said = message(&told);
            assert!(!said.contains("facts hold"), "{typed:?}: {said}");
            assert!(
                !said.contains("Besides, ") || said.ends_with("in m"),
                "{typed:?}: {said}"
            );
        }
    }
    // The same view by its identity is no other one.
    let m = text(&ada.json(&["view", "show", "m"])["view"]);
    let told = ada
        .place
        .run_in(&m, &["fact", "edit", "Pool", "tag", "1", "--by", &ada.me]);
    assert!(
        message(&told).contains("Besides, \"Pool\" does not exist in m"),
        "{}",
        told.out
    );
}

/// reach#R1031: what is left out of the offers is said only when something is offered.
#[test]
fn nothing_is_left_out_of_offers_that_are_none() {
    let ada = Ada::new();
    ada.done(&["view", "add", "m"]);
    ada.done(&["datum", "add", "Pool", "tag=2"]);
    ada.done(&["fact", "add", "Pool", "tag=3"]);
    let told = ada.run(&["fact", "edit", "Pool", "tag", "1", "--view", "m"]);
    assert!(!told.out.contains("left out"), "{}", told.out);
    // Here something is offered.
    let told = ada.run(&["fact", "edit", "Pool", "tag", "1"]);
    assert!(
        told.help()[0].contains("fact show") && told.out.contains("left out"),
        "{}",
        told.out
    );
}

/// commands#R583: a wrong `DNA_VIEW` is set aside first, also after a request, which does not look at it.
#[test]
fn a_refused_request_sets_a_wrong_view_aside() {
    let ada = Ada::new();
    let ask = json!({ "do": "capture", "by": "zzz/9", "view": "chat", "datums": [{ "content": "x" }] }).to_string();
    let told = ada.place.run_in("nope", &["request", &ask]);
    assert_eq!(told.status, 1, "{}", told.out);
    assert_eq!(told.help()[0], "unset DNA_VIEW", "{}", told.out);
    assert!(told.help()[1].contains(" log --all"), "{}", told.out);
    let told = ada.run(&["request", &ask]);
    assert!(!told.out.contains("unset"), "{}", told.out);
}

/// commands#R583: a request that is offered and only asks is tried, and its answer is not shown.
#[test]
fn a_tried_request_prints_nothing() {
    let ada = Ada::new();
    for typed in [&["thread", "zork"][..], &["thread", "list"]] {
        let told = ada.run(typed);
        assert!(told.help()[0].contains("\"do\":\"threads\""), "{}", told.out);
        assert!(told.out.starts_with("error: "), "{typed:?}: {}", told.out);
        let told = ada.run(&[typed, &["--format", "json"]].concat());
        assert_eq!(told.out, "", "{typed:?}");
        serde_json::from_str::<Value>(told.err.trim()).unwrap();
    }
}
