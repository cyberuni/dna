//! What DNA has no more: each command says what takes its place, and offers it (commands#R1369).

use super::{names::Ada, Told};

pub fn said(told: &Told) -> &str {
    told.out.lines().next().unwrap()
}

/// The offers, each without the store and the view that it names.
pub fn offers(told: &Told) -> Vec<String> {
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
        (&["skill"], &["--help", "docs"]),
        (&["skill", "--view", "general"], &["--help", "docs"]),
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

/// What the command never took is left out, and nothing else. So no offer is about another person or another view than
/// was typed, also when the environment names one.
#[test]
fn an_offer_keeps_every_option_that_has_a_place() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    ada.done(&["list", "add", "todo"]);
    ada.done(&["view", "add", "other"]);
    let odd = ada.json(&["datum", "add", "@odd"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let waits = "datum search dna:awaits=@Ben";
    let open = "datum search 'dna:awaits=@<datum>'";
    for (typed, offered) in [
        (&["inbox", "--by", "Ben", "--nope"][..], vec![waits.to_owned()]),
        (&["inbox", "--nope", "x", "--by=Ben"], vec![waits.into()]),
        (&["inbox", "--by", "Ben", "more"], vec![waits.into()]),
        (
            &["inbox", "-i", "other", "--by", "Ben"],
            vec![format!("{waits} --view other")],
        ),
        (
            &["inbox", "-iother", "--by", "Ben"],
            vec![format!("{waits} --view other")],
        ),
        (
            &["inbox", "--instance=other", "--by", "Ben"],
            vec![format!("{waits} --view other")],
        ),
        // What was typed for it cannot be told, so nobody else is named.
        (&["inbox", "--by"], vec![open.into()]),
        (&["inbox", "--by", "Ben", "--by", "Ada"], vec![open.into()]),
        (&["inbox", "--by", "Ben", "-i"], vec![format!("{waits} --view <view>")]),
        // Two `@` begin a text.
        (
            &["inbox", "--by", "@odd"],
            vec![format!("datum search dna:awaits=@{odd}")],
        ),
        (
            &["thread", "read", "-i", "other", "todo"],
            vec!["list show todo --view other".into()],
        ),
        (
            &["thread", "read", "todo", "--most", "many", "--voice", "Ben"],
            vec!["list show todo --only Ben".into()],
        ),
        (
            &["thread", "read", "--nope", "x", "todo"],
            vec!["list show --help".into()],
        ),
        (
            &["thread", "post", "todo", "hi", "--by", "Ben", "-i", "other"],
            vec![
                "datum add <name> dna:text=hi --by Ben --view other".into(),
                "list change todo --add <datum> --by Ben --view other".into(),
            ],
        ),
        (
            &["answer", "list", "-i", "other"],
            vec!["datum search --stale --view other".into()],
        ),
        (
            &["answer", "check", "todo", "-i", "other"],
            vec!["datum show todo --view other".into()],
        ),
        (
            &["datum", "connections", "todo", "--voice", "Ben"],
            vec!["datum show todo --only Ben".into()],
        ),
        (
            &["datum", "connections", "todo", "--voice", "every"],
            vec!["datum show todo --all".into()],
        ),
        (
            &["open", "#/x", "--no-browser", "--nope"],
            vec!["gui '#/x' --no-browser".into()],
        ),
        (&["service", "restart", "--now", "x"], vec!["service stop --now".into()]),
        (
            &["service", "restart", "-i", "other", "--now"],
            vec!["service stop --now".into()],
        ),
    ] {
        let told = ada.run(typed);
        assert_eq!(told.status, 2, "R1369: {typed:?}: {}", told.out);
        let mut all = offers(&told);
        all.retain(|one| one != "gui");
        assert_eq!(all, offered, "R1369: {typed:?}");
    }
}

/// Each command of `set`, with what is offered in its place. Each offer that names all is done as it stands.
#[test]
fn each_command_of_set_offers_the_one_of_list() {
    for (typed, offered) in [
        (&["set"][..], &["list"][..]),
        (&["set", "show"], &["list show --help"]),
        (&["set", "show", "todo"], &["list show todo"]),
        (
            &["set", "show", "todo", "--field", "size", "--most", "1"],
            &["list show todo --field size --limit 1"],
        ),
        (
            &[
                "set",
                "show",
                "todo",
                "--without",
                "done=true",
                "--without-field",
                "size",
            ],
            &["list show todo --without done=true --without size"],
        ),
        (
            &["set", "show", "todo", "--after", "Milk"],
            &["list show todo --after Milk"],
        ),
        (&["set", "show", "todo", "--history"], &["list show todo --history"]),
        (
            &["set", "show", "todo", "--part", "last"],
            &["list show todo --reverse"],
        ),
        (&["set", "show", "todo", "--depth", "2"], &["list show todo --depth 2"]),
        (&["set", "show", "nolist"], &["list show <list>"]),
        (
            &["set", "add", "todo", "Eggs", "--by", "Ada"],
            &["list change todo --add Eggs --by Ada"],
        ),
        (
            &["set", "add", "todo", "--name", "Eggs", "--by", "Ada"],
            &["list change todo --add Eggs --by Ada"],
        ),
        (
            &["set", "add", "todo", "Eggs", "--alias", "egg", "--by", "Ada"],
            &[
                "datum add Eggs --alias egg --by Ada",
                "list change todo --add egg --by Ada",
            ],
        ),
        (
            &["set", "add", "todo", "Eggs", "--by", "Nob"],
            &["list change todo --add Eggs --by <your-identity>"],
        ),
        (&["set", "add"], &["list change --help"]),
        (
            &["set", "move", "Milk", "--from", "todo", "--to", "later", "--by", "Ada"],
            &["list move Milk --from todo --to later --by Ada"],
        ),
        (
            &["set", "remove", "todo", "Milk", "--by", "Ada"],
            &["list change todo --remove Milk --by Ada"],
        ),
        // What takes something away is offered only for what was typed.
        (
            &["set", "remove", "todo", "--by", "Ada"],
            &["list change todo --remove <item> --by Ada"],
        ),
    ] {
        let ada = Ada::new();
        ada.done(&["list", "add", "later"]);
        ada.done(&["list", "add", "todo"]);
        ada.done(&["list", "change", "todo", "--add", "Milk", "--add", "Bread"]);
        ada.done(&["fact", "add", "Milk", "size=big", "done=true"]);
        let last = ada.last();
        let told = ada.run(typed);
        assert_eq!(told.status, 2, "R1369: {typed:?}: {}", told.out);
        assert!(said(&told).contains("`set` is now `list`"), "R1369: {}", told.out);
        assert_eq!(ada.last(), last, "R1369: nothing was recorded");
        assert_eq!(offers(&told), offered, "R1369: {typed:?}");
        // Nothing that is on the list stands for the placeholder.
        if !offered[0].contains("--remove <item>") {
            ada.follow_all(&told);
        }
    }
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
        &["datum", "--cursor", "get"],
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

/// `change` showed the whole store, whatever the view, and went on from the beginning.
#[test]
fn change_offers_the_log_that_shows_the_same() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    let point = ada.last();
    let point = point.as_str().unwrap();
    for (typed, offered) in [
        (&["change"][..], "log"),
        (&["change", "recent"], "log"),
        (&["change", "recent", "--most", "2"], "log --limit 2"),
        (&["change", "recent", "--limit", "many"], "log"),
        (
            &["change", "recent", "--before", point],
            &format!("log --cursor {point}"),
        ),
        (&["change", "list"], "log --reverse"),
        (
            &["change", "list", "--after", point],
            &format!("log --reverse --since {point}"),
        ),
        (&["change", "list", "--follow"], "log --follow --since beginning"),
        (&["change", "list", "--follow", "--after", "now"], "log --follow"),
        (
            &["change", "list", "--follow", "--most", "3", "--after", point],
            &format!("log --follow --since {point}"),
        ),
        (&["change", "list", "--after", "Ben"], "log --reverse --since '<point>'"),
        (&["change", "list", "--after", "now"], "log --limit 1"),
    ] {
        for (view, kept) in [
            (None, " --all"),
            (Some("chat"), " --view chat"),
            (Some("nowhere"), " --view <view>"),
            (Some(""), " --view <view>"),
        ] {
            let named = view.map(|view| ["--view", view]);
            let typed = [typed, named.as_ref().map_or(&[][..], |named| &named[..])].concat();
            // With a view in the environment, as `ada` has, it showed the whole store too.
            let told = match view {
                None => ada.run(&typed),
                Some(_) => ada.place.run(&typed),
            };
            assert_eq!(told.status, 2, "R1369: {typed:?}: {}", told.out);
            let why = match view {
                Some("nowhere") => "error: \"`change` is now `log`. Besides, \\\"nowhere\\\" does not exist\"",
                _ => "error: `change` is now `log`",
            };
            assert_eq!(said(&told), why, "R1369");
            let help = told.help();
            let (_, after) = help[0].split_once(".dna ").unwrap();
            assert_eq!(
                after.replace("'<point>'", "<point>").replace("'<view>'", "<view>"),
                format!("{offered}{kept}").replace("'<point>'", "<point>")
            );
            assert_eq!(help.len(), 1, "R1369: {help:?}");
            if !offered.contains("--follow") && !format!("{offered}{kept}").contains('<') {
                ada.follow(&help[0]).done();
            }
        }
    }
}

/// The words of 0.1.0 for a view and for who is read, in a command that is gone and in one that is there.
#[test]
fn an_instance_is_a_view_and_a_voice_is_a_person() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    ada.done(&["list", "add", "todo"]);
    for (typed, offered) in [
        (&["instance"][..], "view list"),
        (&["instance", "list"], "view list"),
        (
            &["instance", "set-up", "side", "--voice", "Ben"],
            "view add side --include Ben --by Ada",
        ),
        (&["instance", "set-up"], "view add <name> --by Ada"),
        (
            &["instance", "add-voice", "Ben"],
            "view change chat --include Ben --by Ada",
        ),
        (
            &["instance", "add-voice", "Nob", "-i", "nowhere"],
            "view change <view> --include <datum> --by Ada",
        ),
        (&["datum", "show", "Ben", "--instance", "chat"], "datum show Ben"),
        (&["datum", "show", "Ben", "-ichat"], "datum show Ben"),
        (
            &["datum", "search", "Ben", "--voice", "Ben"],
            "datum search Ben --only Ben",
        ),
        (&["log", "--voice=every"], "log --all"),
        (
            &["instance", "set-up", "side", "--voice", "every"],
            "view add side --include <datum> --by Ada",
        ),
        (
            &["datum", "show", "Ben", "--instance", "nowhere"],
            "datum show Ben --view <view>",
        ),
        (
            &["fact", "add", "Ben", "size=big", "--by", "Ada", "--instance=nowhere"],
            "fact add Ben size=big --by Ada --view <view>",
        ),
        (
            &["datum", "show", "Ben", "--instance", "chat", "--view", "nowhere"],
            "datum show Ben --view <view>",
        ),
        (
            &["datum", "show", "Ben", "--view", "chat", "--instance", "chat"],
            "datum show Ben",
        ),
        (
            &["datum", "show", "Ben", "--instance", "chat", "--view=nowhere"],
            "datum show Ben --view <view>",
        ),
        (
            &["datum", "show", "Ben", "--view=chat", "--instance", "chat"],
            "datum show Ben",
        ),
        (&["log", "--voice", "nobody"], "log --only <datum>"),
        (
            &["log", "--limit=3", "--voice", "Ben", "--voice", "nobody"],
            "log --limit=3 --only Ben --only <datum>",
        ),
        (
            &["view", "add", "side", "--voice", "nobody"],
            "view add side --include <datum>",
        ),
        (
            &["fact", "add", "Ben", "size=big", "--by", "Ada", "-i=chat"],
            "fact add Ben size=big --by Ada",
        ),
        (&["set", "create", "groceries"], "list add groceries --by Ada"),
        (&["set", "create"], "list add <name> --by Ada"),
    ] {
        let last = ada.last();
        let told = ada.run(typed);
        assert_eq!(told.status, 2, "R1369: {typed:?}: {}", told.out);
        assert_eq!(offers(&told), [offered], "R1369: {typed:?}");
        assert_eq!(ada.last(), last, "R1369: {typed:?} records nothing");
        if !offered.contains('<') {
            ada.follow_all(&told);
        }
    }
}

/// commands#R1369: why a placeholder stands for the value of an option.
#[test]
fn an_option_that_led_to_nothing_says_why() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    let told = ada.run(&["datum", "show", "Ben", "--instance", "nowhere", "--voice", "nobody"]);
    let why = said(&told);
    for part in [
        "now `--view`",
        "now `--only`",
        "nowhere\\\" does not exist",
        "nobody\\\" does not exist",
    ] {
        assert!(why.contains(part), "R1369: {part}: {why}");
    }
    assert_eq!(offers(&told), ["datum show Ben --view <view> --only <datum>"]);
    // A command that is gone says it too, but only of what it does not offer.
    ada.done(&["list", "add", "todo"]);
    for (typed, whys) in [
        (
            &["set", "add", "todo", "Ben", "--view", "nowhere"][..],
            &["\"nowhere\" does not exist"][..],
        ),
        (&["set", "remove", "todo", "Nob"], &["\"Nob\" does not exist"]),
        (&["set", "add", "todo", "Eggs"], &[]),
        // The message is offered with the same text.
        (&["thread", "post", "Nolist", "Nolist"], &["\"Nolist\" does not exist"]),
        (&["instance", "set-up", "w", "--voice", "every"], &[]),
    ] {
        let told = ada.run(typed);
        let said: serde_json::Value =
            serde_json::from_str(&ada.run(&[typed, &["--format", "json"]].concat()).err).unwrap();
        let said = said["message"].as_str().unwrap();
        assert_eq!(
            said.matches("does not exist").count(),
            whys.len(),
            "R1369: {typed:?}: {said}"
        );
        assert!(whys.iter().all(|why| said.contains(why)), "R1369: {typed:?}: {said}");
        assert_eq!(told.status, 2);
    }
    // What nobody typed is not told of.
    let told = ada.run(&["datum", "show", "Ben", "--instance"]);
    assert!(!told.out.contains("does not exist"), "R1369: {}", told.out);
    assert_eq!(offers(&told), ["datum show Ben --view <view>"]);
}

/// commands#R1369: what was typed more than once, and what was typed as a placeholder, which nothing looks up.
#[test]
fn a_view_or_a_person_typed_twice_is_one_or_a_placeholder() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben"]);
    ada.done(&["list", "add", "todo"]);
    ada.done(&["view", "add", "side"]);
    for _ in 0..2 {
        ada.done(&["datum", "add", "Dup"]);
    }
    let named = |name: &'static str| Some(format!("{name:?} does not exist"));
    let add = "list change todo --add Eve";
    for (typed, offered, why) in [
        (
            &["set", "--instance", "chat", "--instance", "chat"][..],
            "list --view chat".to_owned(),
            None,
        ),
        (
            &["set", "--instance", "chat", "--view=chat"],
            "list --view chat".into(),
            None,
        ),
        (&["set", "--view", "chat", "-iside"], "list --view <view>".into(), None),
        (
            &["set", "--instance", "nowhere", "--instance", "chat"],
            "list --view <view>".into(),
            named("nowhere"),
        ),
        (&["set", "--view", "<view>"], "list --view <view>".into(), None),
        (
            &["datum", "show", "Ben", "--instance", "<view>"],
            "datum show Ben --view <view>".into(),
            None,
        ),
        (
            &[
                "set", "add", "todo", "Eve", "--by", "Ben", "--by", "Ben", "--view", "chat",
            ],
            format!("{add} --by Ben --view chat"),
            None,
        ),
        (
            &[
                "set", "add", "todo", "Eve", "--by", "Nob", "--by", "Ben", "--view", "chat",
            ],
            format!("{add} --by <your-identity> --view chat"),
            named("Nob"),
        ),
        (
            &["set", "add", "todo", "Dup", "--by", "Ben", "--view", "chat"],
            "list change todo --add <item> --by Ben --view chat".into(),
            Some("\"Dup\" leads to 2 datums".into()),
        ),
        (
            &["set", "remove", "todo", "<item>", "--by", "Ben", "--view", "chat"],
            "list change todo --remove <item> --by Ben --view chat".into(),
            None,
        ),
        (
            &["set", "move", "todo", "Nob", "--first", "--by", "Ben", "--view", "chat"],
            "list move todo --from <list> --to <list> --by Ben --view chat".into(),
            named("Nob"),
        ),
        (
            &["set", "show", "todo", "--field", "none", "--view", "chat"],
            "list show todo --field <field> --view chat".into(),
            named("none"),
        ),
        (
            &["inbox", "--voice", "nobody", "--by", "Ben", "--view", "chat"],
            "datum search dna:awaits=@Ben --view chat".into(),
            named("nobody"),
        ),
    ] {
        let told = ada.place.run(typed);
        let first = told.help().remove(0).replace('\'', "");
        assert!(first.ends_with(&format!(".dna {offered}")), "R1369: {typed:?}: {first}");
        let said: serde_json::Value =
            serde_json::from_str(&ada.place.run(&[typed, &["--format", "json"]].concat()).err).unwrap();
        let said = said["message"].as_str().unwrap();
        match why {
            Some(why) => assert!(said.contains(&format!(". Besides, {why}")), "R1369: {typed:?}: {said}"),
            None => assert!(!said.contains("Besides"), "R1369: {typed:?}: {said}"),
        }
    }
}

/// `--full` is told of also beside a command that is gone, and where nothing takes its place.
#[test]
fn full_names_the_form_that_has_every_field() {
    let ada = Ada::new();
    ada.done(&["list", "add", "todo"]);
    for typed in [
        &["change", "recent", "--full"][..],
        &["set", "show", "todo", "--full"],
        &["datum", "show", "todo", "--full"],
    ] {
        let told = ada.run(typed);
        assert!(
            said(&told).contains("`--format json` has every field"),
            "R1369: {}",
            told.out
        );
        ada.follow_all(&told);
    }
    for (typed, word) in [
        (&["--full"][..], "`--full` is gone"),
        (&["--most", "3"], "`--most` is gone"),
        (&["--part=x"], "`--part` is gone"),
    ] {
        let told = ada.run(&[&["log", "--follow"], typed].concat());
        assert_eq!((told.status, told.out.as_str()), (2, ""), "R1371: {typed:?}");
        let refused: serde_json::Value = serde_json::from_str(&told.err).unwrap();
        assert_eq!(refused["cause"], "not-understood", "R1371");
        assert!(refused["message"].as_str().unwrap().contains(word), "R1369: {refused}");
    }
}

/// A part of an answer has another name, and the search has no parts.
#[test]
fn a_part_is_a_cursor_where_there_is_one() {
    let ada = Ada::new();
    ada.done(&["list", "add", "todo"]);
    for (typed, offered) in [
        (&["list", "show", "todo", "--part", "first"][..], "list show todo"),
        (&["list", "show", "todo", "--part", "last"], "list show todo --reverse"),
        (
            &["datum", "search", "todo", "--part", "first"],
            "datum search todo --limit all",
        ),
        (
            &["datum", "search", "todo", "--part", "last"],
            "datum search todo --limit all",
        ),
    ] {
        let told = ada.run(typed);
        assert_eq!(offers(&told), [offered], "R1369: {typed:?}");
        ada.follow_all(&told);
    }
    // A request takes no name, so it is only offered for an identity.
    let id = ada.json(&["datum", "show", "todo"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    let told = ada.run(&["datum", "connections", "todo", "--role", "subject"]);
    assert_eq!(offers(&told), ["datum show todo"], "R1369");
    let told = ada.run(&["datum", "connections", &id, "--role", "subject"]);
    assert_eq!(offers(&told).len(), 2, "R1369: {}", told.out);
}
