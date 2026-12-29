//! The pages of one list, also when others record between two of them (commands#R581).

use super::{captured, names::Ada};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    sync::atomic::{AtomicBool, Ordering},
};

const LISTS: [&[&str]; 6] = [
    &["list", "show", "plans"],
    &["list", "show", "plans", "--without", "hidden"],
    &["alias", "list"],
    &["datum"],
    // These grow with everything that is recorded, so they are not read while others write without end.
    &["log"],
    &["log", "plans"],
];

fn rows(answer: &Value) -> Vec<String> {
    let all = |rows: &Value, columns: &[&str]| {
        let rows = rows.as_array().unwrap().iter();
        rows.map(|row| {
            columns
                .iter()
                .map(|one| row[one].to_string())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
    };
    if answer["sets"].is_array() {
        return all(&answer["sets"][0]["members"], &["id"]);
    }
    for (part, columns) in [("aliases", &["alias", "datum"][..]), ("lists", &["id"])] {
        if answer[part].is_array() {
            return all(&answer[part], columns);
        }
    }
    if answer["steps"].is_array() {
        return all(&answer["steps"], &["did", "about", "field", "value", "was", "datum"]);
    }
    all(&answer["datums"], &["id"])
}

/// What says whether there is more, and where that goes on.
fn end(answer: &Value) -> (bool, Option<String>) {
    let of = match answer["sets"].is_array() {
        true => &answer["sets"][0],
        false => answer,
    };
    (of["more"] == true, of["next"].as_str().map(Into::into))
}

fn plans(ada: &Ada, many: usize) -> Vec<String> {
    ada.captured_alias(&["Hidden"], "field:hidden");
    let list = ada.add(&["Plans", "--alias", "plans"]);
    ada.done(&["list", "add", "Later", "--alias", "later"]);
    let add = |at: usize| {
        let one = ada.add(&[&format!("Item {at}"), "--alias", &format!("item{at:02}")]);
        ada.done(&["list", "change", &list, "--add", &one]);
        one
    };
    (0..many).map(add).collect()
}

/// Every page of a list, with something done before each but the first.
fn read(ada: &Ada, typed: &[&str], mut between: impl FnMut(usize)) -> Vec<Vec<String>> {
    let mut pages = vec![];
    let mut cursor: Option<String> = None;
    loop {
        let on = cursor.as_deref().map(|cursor| ["--cursor", cursor]);
        let typed = [typed, on.as_ref().map_or(&[][..], |on| &on[..])].concat();
        let answer = ada.json(&typed);
        let shown = ada.run(&typed);
        let (more, next) = end(&answer);
        assert_eq!(more, next.is_some(), "R581: {answer}");
        // A page that is cut says so, and offers what follows it.
        assert_eq!(shown.out.contains("\nmore: true\n"), more, "R580: {}", shown.out);
        let offers = shown.help().iter().filter(|one| one.contains("--cursor")).count();
        assert_eq!(offers, usize::from(more), "R581: {}", shown.out);
        pages.push(rows(&answer));
        if next.is_none() {
            return pages;
        }
        assert!(pages.len() < 60, "R581: it never ends");
        cursor = next;
        between(pages.len());
    }
}

#[test]
fn nobody_leaves_a_row_out_of_a_later_page_or_gives_one_twice() {
    for list in LISTS {
        for reverse in [false, true] {
            let ada = Ada::new();
            let items = plans(&ada, 9);
            let send = |datums: Value| {
                let capture = json!({ "by": ada.me, "datums": datums });
                ada.json(&["request", &captured(&capture.to_string())])
            };
            let put = |name: &str| {
                ada.done(&["list", "change", "plans", "--add", name]);
            };
            let typed = [list, if reverse { &["--reverse"][..] } else { &[] }].concat();
            let whole = rows(&ada.json(&[&typed[..], &["--limit", "all"]].concat()));
            assert!(whole.len() >= 9, "{whole:?}");
            let pages = read(&ada, &[&typed[..], &["--limit", "2"]].concat(), |at| match at {
                1 => {
                    // Things at both ends of the list go, and others come at both ends.
                    ada.done(&["list", "move", &items[0], "--from", "plans", "--to", "later"]);
                    ada.done(&["list", "move", &items[8], "--from", "plans", "--to", "later"]);
                    put("aaa");
                    put("zzz");
                }
                2 => {
                    ada.done(&["alias", "change", "item07", "abc"]);
                    ada.done(&["alias", "change", "item01", "xyz"]);
                    ada.done(&["alias", "remove", "item05"]);
                    ada.done(&["fact", "add", &items[4], "hidden=yes"]);
                }
                3 => {
                    let into = send(json!([{ "key": "it", "content": "one" },
                        { "connects": { "duplicate": items[3], "of": "#it" } },
                        { "connects": { "duplicate": items[6], "of": "#it" } }]));
                    assert!(into["keys"]["it"].is_string());
                }
                4 => {
                    ada.done(&["datum", "remove", &items[2]]);
                    ada.done(&["datum", "remove", &items[7]]);
                }
                _ => put(&format!("more{at}")),
            });
            assert!(pages[..pages.len() - 1].iter().all(|page| page.len() == 2), "{pages:?}");
            assert_eq!(pages.concat(), whole, "R581: {typed:?}");
        }
    }
}

#[test]
fn pages_are_whole_while_others_write() {
    let ada = Ada::new();
    let items = plans(&ada, 24);
    // Only every third of them is touched.
    let (touched, kept): (Vec<_>, Vec<_>) = items.iter().enumerate().partition(|(at, _)| at % 3 == 1);
    let is_over = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for writer in 0..3 {
            let (touched, is_over, ada) = (&touched, &is_over, &ada);
            scope.spawn(move || {
                let mut round = 0;
                while !is_over.load(Ordering::Relaxed) {
                    let (at, one) = touched[(round * 3 + writer) % touched.len()];
                    // One that another writer moved in the meantime is refused, which is well.
                    ada.run(&["list", "move", one, "--from", "plans", "--to", "later"]);
                    ada.run(&["alias", "change", &format!("item{at:02}"), &format!("a{at:02}")]);
                    ada.run(&["list", "move", one, "--from", "later", "--to", "plans"]);
                    ada.run(&["alias", "change", &format!("a{at:02}"), &format!("item{at:02}")]);
                    let name = format!("new-{writer}-{round}");
                    ada.run(&["list", "change", "plans", "--add", &name]);
                    round += 1;
                }
            });
        }
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for list in &LISTS[..4] {
                for reverse in [&[][..], &["--reverse"]] {
                    let typed = [list, reverse, &["--limit", "5"]].concat();
                    let all = read(&ada, &typed, |_| {}).concat();
                    let once: HashSet<&String> = all.iter().collect();
                    assert_eq!(once.len(), all.len(), "R581: twice in {typed:?}: {all:?}");
                    for (_, one) in &kept {
                        let is_it = |row: &&String| row.contains(&format!("\"{one}\""));
                        assert_eq!(all.iter().filter(is_it).count(), 1, "R581: {typed:?} without {one}");
                    }
                }
            }
        }));
        is_over.store(true, Ordering::Relaxed);
        if let Err(why) = result {
            std::panic::resume_unwind(why);
        }
    });
}

#[test]
fn the_page_after_one_tells_what_held_then() {
    let ada = Ada::new();
    let items = plans(&ada, 4);
    let first = ada.run(&["list", "show", "plans", "--limit", "2"]);
    let next = first.help().into_iter().find(|one| one.contains("--cursor")).unwrap();
    assert!(first.out.contains("items_count: 4\n"), "R899: {}", first.out);
    ada.done(&["list", "change", "plans", "--add", "Fifth"]);
    let rest = ada.follow(&next).done();
    assert!(rest.contains(&items[3]) && !rest.contains("Fifth"), "R581: {rest}");
    // Asked anew, it is there.
    assert!(ada.done(&["list", "show", "plans"]).contains("Fifth"));
    // What was asked for as of a point stays so.
    let point = ada.json(&["log", "--limit", "1"])["steps"][0]["point"].clone();
    let then = [
        "list",
        "show",
        "plans",
        "--limit",
        "2",
        "--recorded-by",
        point.as_str().unwrap(),
    ];
    ada.done(&["list", "change", "plans", "--add", "Sixth"]);
    assert_eq!(read(&ada, &then, |_| {}).concat().len(), 5, "R581");
}

/// lists#R1361
#[test]
fn the_pages_of_all_lists_are_of_one_moment() {
    for reverse in [&[][..], &["--reverse"]] {
        let ada = Ada::new();
        let made = ["A", "B", "C", "D", "E"].map(|name| {
            let added = ada.json(&["list", "add", name]);
            added["list"].as_str().unwrap().to_owned()
        });
        let typed = [&["list"], reverse].concat();
        let whole = rows(&ada.json(&typed));
        assert_eq!(whole.len(), 5, "{whole:?}");
        let pages = read(&ada, &[&typed[..], &["--limit", "2"]].concat(), |at| {
            ada.done(&["datum", "remove", &made[at + 1]]);
            ada.done(&["list", "add", &format!("New {at}")]);
        });
        assert_eq!(pages.concat(), whole, "R581: {typed:?}");
    }
}

#[test]
fn a_cursor_goes_on_only_with_its_own_question() {
    let ada = Ada::new();
    let items = plans(&ada, 5);
    let first = ada.json(&["list", "show", "plans", "--limit", "2"]);
    let next = end(&first).1.unwrap();
    for typed in [
        &["list", "show", "later"][..],
        &["list", "show", "plans", "--without", "hidden"],
        &["list", "show", "plans", "--only", "Ada"],
        &["list", "show", "plans", "--reverse"],
        &["alias", "list"],
    ] {
        let told = ada.refused(&[typed, &["--cursor", &next]].concat(), "another-question");
        let offered = told["help"][0].as_str().unwrap().to_owned();
        assert!(!offered.contains("--cursor"), "R583: {offered}");
        ada.follow(&offered).done();
    }
    ada.refused(&["list", "show", "plans", "--cursor", "nonsense"], "another-question");
    // Nor is how the answer is written.
    for how in [&["--no-truncate"][..], &["--format", "text"], &["--format", "toon"]] {
        let told = ada.done(&[&["list", "show", "plans", "--cursor", &next], how].concat());
        let (third, first) = (items[2].as_str(), items[0].as_str());
        assert!(told.contains(third) && !told.contains(first), "R581: {how:?}: {told}");
    }
    // How many are on a page is no part of the question, and the direction comes with the cursor.
    assert_eq!(
        rows(&ada.json(&["list", "show", "plans", "--limit", "all", "--cursor", &next])).len(),
        3
    );
    let last = ada.json(&["list", "show", "plans", "--limit", "2", "--reverse"]);
    let rest = ada.json(&["list", "show", "plans", "--cursor", &end(&last).1.unwrap()]);
    assert_eq!(
        rows(&rest),
        [2, 1, 0].map(|at: usize| format!("\"{}\"", items[at])),
        "R581"
    );
    // `datum` goes on from any datum of the store, also by an alias that looks like a cursor.
    ada.done(&["alias", "add", &items[2], "a_1_b"]);
    assert_eq!(
        rows(&ada.json(&["datum", "--cursor", "a_1_b"]))[0],
        format!("\"{}\"", items[1]),
        "R1049"
    );
    let older = ada.json(&["datum", "--cursor", "item02"]);
    assert_eq!(rows(&older)[0], format!("\"{}\"", items[1]), "R1049");
    let newer = ada.json(&["datum", "--cursor", "item02", "--reverse"]);
    assert_eq!(
        rows(&newer),
        [3, 4].map(|at: usize| format!("\"{}\"", items[at])),
        "R1049"
    );
}

/// The `next` of `datum` is only a datum for the service, so its cursor says itself of which question it is.
#[test]
fn a_cursor_of_the_newest_goes_on_only_with_its_own_question() {
    let ada = Ada::new();
    ada.done(&["view", "add", "other"]);
    let items = plans(&ada, 5);
    let whole = rows(&ada.json(&["datum", "--limit", "all", "--reverse"]));
    let quoted = |all: &[usize]| all.iter().map(|at| format!("\"{}\"", items[*at])).collect::<Vec<_>>();
    let newest = ada.json(&["datum", "--limit", "2"]);
    assert_eq!(rows(&newest), quoted(&[4, 3]));
    let newest = end(&newest).1.unwrap();
    let oldest = end(&ada.json(&["datum", "--limit", "5", "--reverse"])).1.unwrap();
    let list = end(&ada.json(&["list", "show", "plans", "--limit", "2"])).1.unwrap();
    let aliases = end(&ada.json(&["alias", "list", "--limit", "2"])).1.unwrap();
    let served = json!({ "do": "aliases", "asked": { "view": "chat" }, "part": { "most": 2 } });
    let served = ada.json(&["request", &served.to_string()])["next"]
        .as_str()
        .unwrap()
        .to_owned();
    for typed in [
        &["datum", "--reverse", "--cursor", &newest][..],
        &["datum", "--view", "other", "--cursor", &newest],
        &["datum", "--view", "other", "--cursor", &oldest],
        &["datum", "--cursor", &aliases],
        &["datum", "--cursor", &aliases, "--reverse"],
        &["datum", "--cursor", &list],
        &["datum", "--cursor", &served],
        &["alias", "list", "--cursor", &newest],
        &["list", "show", "plans", "--cursor", &newest],
    ] {
        let told = ada.refused(typed, "another-question");
        let offered = told["help"][0].as_str().unwrap().to_owned();
        assert!(!offered.contains("--cursor"), "R581: {typed:?}: {offered}");
        ada.follow(&offered).done();
    }
    // Without a view it is another question too.
    let told = ada.place.run(&["datum", "--cursor", &newest]);
    assert!(told.out.contains("cause: another-question"), "R581: {}", told.out);
    // The direction comes with the cursor.
    let rest = rows(&ada.json(&["datum", "--limit", "3", "--cursor", &newest]));
    assert_eq!(rest, quoted(&[2, 1, 0]), "R581");
    let on = rows(&ada.json(&["datum", "--cursor", &oldest]));
    let again = rows(&ada.json(&["datum", "--cursor", &oldest, "--reverse"]));
    assert_eq!(on, again, "R581");
    assert_eq!(on, whole[5..], "R581: it goes on from the oldest");
    // From any datum, and then on page by page.
    for (reverse, whole) in [(&[][..], [3, 2, 1, 0]), (&["--reverse"], [1, 2, 3, 4])] {
        let from = if reverse.is_empty() { &items[4] } else { &items[0] };
        let first = ada.json(&[&["datum", "--limit", "2", "--cursor", from], reverse].concat());
        assert_eq!(rows(&first), quoted(&whole[..2]), "R1049");
        ada.add(&["Late"]);
        let next = end(&first).1.unwrap();
        let second = ada.json(&["datum", "--limit", "2", "--cursor", &next]);
        assert_eq!(rows(&second), quoted(&whole[2..]), "R1049");
        ada.done(&["datum", "remove", "Late"]);
    }
    // What is no cursor is read as a datum, as anywhere else.
    ada.refused(&["datum", "--cursor", "nonsense"], "not-named");
}

/// What a text is as a cursor, for every list and every kind of text: a cursor of this very question goes on, one of
/// anything else is refused with the command offered without it, and `datum` reads all else as a datum.
#[test]
fn every_list_tells_what_a_cursor_is() {
    const VIEW: [&str; 2] = ["--view", "chat"];
    const OTHER: [&str; 2] = ["--view", "other"];
    let lists: [Vec<&str>; 16] = [
        vec!["datum"],
        [&["datum"], &VIEW[..]].concat(),
        [&["datum"], &OTHER[..]].concat(),
        vec!["datum", "--view", "dna_log:erasures"],
        [&["alias", "list"], &VIEW[..]].concat(),
        [&["alias", "list"], &OTHER[..]].concat(),
        [&["list", "show", "plans"], &VIEW[..]].concat(),
        [&["list", "show", "later"], &VIEW[..]].concat(),
        [&["list", "show", "plans", "--without", "hidden"], &VIEW[..]].concat(),
        [&["list", "show", "plans", "--only", "Ada"], &VIEW[..]].concat(),
        [&["list"], &VIEW[..]].concat(),
        [&["list"], &OTHER[..]].concat(),
        [&["log"], &VIEW[..]].concat(),
        vec!["log", "--all"],
        [&["log", "item01"], &VIEW[..]].concat(),
        [&["log", "--since", "beginning"], &VIEW[..]].concat(),
    ];
    let made = || {
        let ada = Ada::new();
        ada.done(&["view", "add", "other", "--include", "chat"]);
        let items = plans(&ada, 4);
        for one in &items[..3] {
            ada.done(&["list", "change", "later", "--add", one]);
        }
        for name in ["Gone", "Away", "Lost"] {
            let gone = ada.add(&[name]);
            ada.done(&["datum", "erase", &gone, "--yes"]);
        }
        (ada, items)
    };
    let ask = |ada: &Ada, typed: &[&str]| -> Result<Value, Value> {
        let told = ada.place.run(&[&["--format", "json"], typed].concat());
        match told.status {
            0 => Ok(serde_json::from_str(&told.out).unwrap()),
            _ => Err(serde_json::from_str(&told.err).unwrap()),
        }
    };
    let ((here, items), (there, foreign)) = (made(), made());
    // Each cursor with the list and the direction that it is of. Those of the other store are of none.
    let mut texts: Vec<(String, Option<(usize, bool)>)> = vec![];
    for (ada, is_here) in [(&here, true), (&there, false)] {
        for (at, list) in lists.iter().enumerate() {
            for (is_reversed, reverse) in [(false, &[][..]), (true, &["--reverse"])] {
                let first = ask(ada, &[&list[..], &["--limit", "1"], reverse].concat()).unwrap();
                let next = end(&first).1.unwrap_or_else(|| panic!("{list:?}: {first}"));
                texts.push((next, is_here.then_some((at, is_reversed))));
            }
        }
        let served =
            json!({ "do": "aliases", "without_fields": true, "asked": { "view": "chat" }, "part": { "most": 1 } });
        let served = ask(ada, &["request", &served.to_string()]).unwrap();
        texts.push((served["next"].as_str().unwrap().into(), is_here.then_some((4, false))));
    }
    let of_alias = texts[8].0.clone();
    let (point, _) = of_alias.split_once('_').unwrap();
    // In the form of a cursor, and of no question that was ever asked.
    texts.push((format!("{}0", of_alias), None));
    texts.push((format!("__{}", of_alias.rsplit('_').next().unwrap()), None));
    // The same question as the request before, which said no point.
    let served = texts.iter().find(|(text, _)| !text.contains('_')).unwrap().0.clone();
    texts.push((format!("__{served}"), Some((4, false))));
    texts.push((format!("{point}_1_newest.{point}.{point}"), None));
    let cursors = texts.len();
    // A point is no cursor, but `log` goes on from one that this store gave.
    texts.push((point.to_owned(), None));
    let others = [
        "",
        "nonsense",
        "e.foo",
        "s.",
        "e.1.2.3.4",
        "e.1.2.3.4.5.6",
        "e.1.2.3.4.xyz",
        "a_1_b",
        "_",
        "__e.foo",
        "first",
        "last",
        "item02",
        &items[2],
        &foreign[2],
        &format!("newest..{}", items[2]),
        &format!("{point}_1_newest.chat.{}", items[2]),
        &format!("{point}_99999999999999999999_newest..{}", items[2]),
    ];
    texts.extend(others.map(|text| (text.to_owned(), None)));
    for (at, list) in lists.iter().enumerate() {
        for reverse in [&[][..], &["--reverse"]] {
            let without = [&list[..], reverse].concat();
            ask(&here, &without).unwrap();
            for (nth, (text, of)) in texts.iter().enumerate() {
                // Each cursor is tried on each list once. The other direction is about those of the same list, and a few of the
                // rest: every command makes connections, and the system can hold only so many.
                if !reverse.is_empty() && nth < cursors && of.is_none_or(|(of, _)| of != at) && nth % 7 != at % 7 {
                    continue;
                }
                let told = ask(&here, &[&without[..], &["--cursor", text]].concat());
                let goes_on = of.is_some_and(|(of, is_reversed)| of == at && (reverse.is_empty() || is_reversed));
                let case = format!("R581: {without:?} --cursor {text:?} of {of:?}");
                if nth >= cursors && list[0] == "datum" {
                    // It is a datum, or what the same text is anywhere else.
                    let shown = ask(&here, &[&["datum", "show", text], &list[1..]].concat());
                    let cause = |told: Result<Value, Value>| told.err().map(|why| why["cause"].clone());
                    assert_eq!(cause(told), cause(shown), "R1049: {case}");
                    continue;
                }
                let goes_on = goes_on || nth == cursors && list[0] == "log";
                match told {
                    Ok(_) => assert!(goes_on, "{case}"),
                    Err(why) => {
                        assert!(!goes_on, "{case}: {why}");
                        assert_eq!(why["cause"], "another-question", "{case}: {why}");
                        let offered = why["help"][0].as_str().unwrap_or_else(|| panic!("{case}: {why}"));
                        let (_, offered) = offered.split_once("a.dna ").unwrap();
                        let words = offered.replace(" --format json", "").replace("--format json ", "");
                        let mut words: Vec<&str> = words.split(' ').collect();
                        let mut typed = without.clone();
                        words.sort_unstable();
                        typed.sort_unstable();
                        assert_eq!(words, typed, "{case}");
                    }
                }
            }
        }
    }
}

/// A question that says its own point or time is another one than the same without it, also when both come to the same.
#[test]
fn a_cursor_is_not_of_a_question_that_says_its_point() {
    let ada = Ada::new();
    plans(&ada, 4);
    let show = ["list", "show", "plans", "--limit", "1"];
    let next = end(&ada.json(&show)).1.unwrap();
    let point = next.split('_').next().unwrap();
    for said in [["--recorded-by", point], ["--at", "2030-01-01"]] {
        let typed = [&show[..], &said].concat();
        ada.refused(&[&typed[..], &["--cursor", &next]].concat(), "another-question");
        let of_it = end(&ada.json(&typed)).1.unwrap();
        assert_eq!(
            rows(&ada.json(&[&typed[..], &["--cursor", &of_it]].concat())).len(),
            1,
            "R581"
        );
        ada.refused(&[&show[..], &["--cursor", &of_it]].concat(), "another-question");
    }
}

/// Without a view the whole store is listed, and its pages are of one moment too.
#[test]
fn the_newest_of_the_whole_store_are_of_one_moment() {
    let ada = Ada::new();
    plans(&ada, 5);
    let json = |typed: &[&str]| -> Value {
        serde_json::from_str(&ada.place.run(&[&["--format", "json"], typed].concat()).done()).unwrap()
    };
    for reverse in [&[][..], &["--reverse"]] {
        let whole = rows(&json(&[&["datum", "--limit", "all"], reverse].concat()));
        let first = json(&[&["datum", "--limit", "2"], reverse].concat());
        let (mut all, mut next) = (rows(&first), end(&first).1);
        while let Some(cursor) = next {
            ada.add(&[&format!("Late {}", all.len())]);
            let page = json(&["datum", "--limit", "2", "--cursor", &cursor]);
            all.extend(rows(&page));
            next = end(&page).1;
            assert!(all.len() < 40, "R581: it never ends");
        }
        assert_eq!(all, whole, "R581: {reverse:?}");
    }
}

#[test]
fn a_limit_is_a_whole_number_or_all() {
    let ada = Ada::new();
    let items = plans(&ada, 4);
    for list in [
        &["list", "show", "plans"][..],
        &["alias", "list"],
        &["list"],
        &["datum"],
        &["datum", "show", "plans"],
        &["datum", "search", "item"],
        &["fact", "show", "plans"],
        &["view", "show", "chat"],
        &["view", "list"],
        &["log"],
    ] {
        for wrong in ["0", "-1", "x", "1.5", "", "ALL"] {
            let wrong = format!("--limit={wrong}");
            let typed = [list, &[&wrong]].concat();
            ada.not_understood(&typed);
            let told = ada.run(&typed);
            assert!(told.out.contains("whole number above 0"), "R581: {}", told.out);
        }
        for right in ["1", "all", "99999999999"] {
            ada.done(&[list, &["--limit", right]].concat());
        }
    }
    // A program is told that there is more, too.
    ada.done(&["fact", "add", &items[0], "a=1", "b=2", "c=3"]);
    for (typed, count, table) in [
        (&["fact", "show", &items[0]][..], "facts_count", "facts"),
        (&["fact", "show", &items[0], "--history"], "facts_count", "facts"),
        (&["datum", "show", &items[0]], "facts_count", "facts"),
        (&["list", "show", "plans", "--depth", "1"], "members_count", "members"),
    ] {
        let told = ada.json(&[typed, &["--limit", "2"]].concat());
        assert_eq!(told[table].as_array().unwrap().len(), 2, "R582: {typed:?}: {told}");
        assert_eq!(told[count], 4, "R582: {typed:?}: {told}");
        let shown = ada.run(&[typed, &["--limit", "2"]].concat());
        assert!(shown.out.contains("more: true"), "R580: {}", shown.out);
        let next = shown
            .help()
            .into_iter()
            .find(|one| one.contains("--limit all"))
            .unwrap();
        assert!(!ada.follow(&next).done().contains("more: true"), "R581: {next}");
    }
    ada.done(&[
        "view",
        "add",
        "both",
        "--include",
        "chat",
        "--include",
        &items[0],
        "--include",
        &items[1],
    ]);
    let told = ada.json(&["view", "show", "both", "--limit", "1"]);
    assert_eq!(
        (&told["includes_count"], &told["more"]),
        (&json!(3), &json!(true)),
        "{told}"
    );
    let shown = ada.run(&["view", "show", "both", "--limit", "1"]);
    assert!(
        shown.out.contains("includes_count: 3\nincludes[1]"),
        "R580: {}",
        shown.out
    );
    let next = shown
        .help()
        .into_iter()
        .find(|one| one.contains("--limit all"))
        .unwrap();
    assert!(ada.follow(&next).done().contains("includes[3]"), "R581");
}

#[test]
fn a_command_that_records_is_not_offered_again_to_see_a_whole_text() {
    let ada = Ada::new();
    let long = "x".repeat(600);
    ada.add(&["Ann", "--alias", "ann", &format!("note={long}")]);
    let told = ada.run(&["fact", "change", "ann", "note=short"]);
    assert!(told.out.contains("(600 characters)"), "R582: {}", told.out);
    assert!(!told.out.contains("--no-truncate"), "R582: {}", told.out);
    ada.done(&["fact", "add", "ann", &format!("more={long}")]);
    for typed in [
        &["fact", "show", "ann"][..],
        &["datum", "show", "ann"],
        &["datum", "search", "xxxx"],
        &["log"],
    ] {
        let told = ada.run(typed);
        let next = told.help().into_iter().find(|one| one.contains("--no-truncate"));
        let next = next.unwrap_or_else(|| panic!("R582: {typed:?}: {}", told.out));
        assert!(ada.follow(&next).done().contains(&long), "R582: {next}");
    }
}

#[test]
fn the_options_that_are_gone_tell_what_took_their_place() {
    let ada = Ada::new();
    plans(&ada, 3);
    for (typed, message, offered) in [
        (
            &["datum", "show", "plans", "--full"][..],
            "--format json",
            "datum show plans --limit all --no-truncate",
        ),
        (
            &["--full", "list", "show", "plans"],
            "--full",
            "list show plans --limit all --no-truncate",
        ),
        (
            &["list", "show", "plans", "--full", "--most", "2"],
            "--limit",
            "list show plans --limit 2 --no-truncate",
        ),
        (&["store", "--full"], "--full", "store --no-truncate"),
        (
            &["list", "show", "plans", "--part", "last"],
            "--reverse",
            "list show plans --reverse",
        ),
        (
            &["list", "show", "plans", "--part=first"],
            "begins there",
            "list show plans",
        ),
        (&["alias", "list", "--most=2"], "--limit", "alias list --limit 2"),
        (&["datum", "--before", "item01"], "--cursor", "datum --cursor item01"),
        (&["log", "--most", "2"], "--limit", "log --limit 2"),
        (&["list", "show", "plans", "--most", "0"], "--limit", "list show plans"),
    ] {
        ada.not_understood(typed);
        let told = ada.run(typed);
        assert!(told.out.contains(message), "R1369: {}", told.out);
        // The test names the store before what is typed.
        let help = told.help()[0].clone();
        let (_, after) = help.split_once("--store ").unwrap();
        assert_eq!(after.split_once(' ').unwrap().1, offered, "{typed:?}");
        ada.follow(&told.help()[0]).done();
    }
    // A cursor of another DNA is refused by the list that it is not of.
    let told = ada.run(&["list", "show", "plans", "--part", "e.x"]);
    assert!(
        told.status == 2 && told.out.contains("`--part` is now `--cursor`"),
        "{}",
        told.out
    );
    // Never a word that is a value.
    ada.done(&["datum", "search", "--", "--full"]);
    ada.done(&["datum", "add", "--", "--most"]);
    let told = ada.run(&["list", "show", "plans", "--field", "--full"]);
    assert!(told.status != 0, "{}", told.out);
}

#[test]
fn no_help_names_an_option_that_is_gone() {
    let ada = Ada::new();
    for typed in [
        &[][..],
        &["datum"],
        &["datum", "show"],
        &["datum", "search"],
        &["list", "show"],
        &["alias", "list"],
        &["view", "list"],
        &["log"],
    ] {
        let told = ada.done(&[typed, &["--help"]].concat());
        for old in ["--full", "--most", "--part"] {
            assert!(!told.contains(old), "R1369: {typed:?}: {old}");
        }
    }
    assert!(!ada.done(&["datum", "--help"]).contains("--before"));
}

/// commands#R581, ask#{R229, R236}: a story with a timeline of its own has no date, and its list goes page by page too.
#[test]
fn a_list_in_a_story_with_a_timeline_of_its_own_goes_page_by_page() {
    let ada = Ada::new();
    let list = ada.add(&["Plans", "--alias", "plans"]);
    ada.done(&["list", "change", "plans", "--add", "Real", "--add", "True"]);
    let mut datums = vec![
        json!({ "key": "story", "content": "story" }),
        json!({ "key": "nine", "content": "chapter 9" }),
        json!({ "key": "ten", "content": "chapter 10" }),
        json!({ "key": "line", "content": "line" }),
        json!({ "connects": { "member": "#nine", "set": "#line" } }),
        json!({ "connects": { "member": "#ten", "set": "#line" } }),
        json!({ "connects": { "subject": "#story", "timeline": "#line" } }),
        json!({ "key": "over", "content": "over" }),
        json!({ "connects": { "member": "#over", "set": list, "claimed_in": "#story", "starts_at": "#nine", "ends_at": "#ten" } }),
    ];
    for at in 0..5 {
        let key = format!("told{at}");
        datums.push(json!({ "key": key, "content": format!("Told {at}") }));
        let place = json!({ "member": format!("#{key}"), "set": list, "claimed_in": "#story", "starts_at": "#ten" });
        datums.push(json!({ "connects": place }));
    }
    let story = json!({ "by": ada.me, "datums": datums }).to_string();
    let made = ada.json(&["request", &captured(&story)]);
    let story = made["keys"]["story"].as_str().unwrap();
    let told: Vec<String> = (0..5).map(|at| made["keys"][format!("told{at}")].to_string()).collect();
    for limit in ["2", "all"] {
        let typed = ["list", "show", "plans", "--scope", story, "--limit", limit];
        let pages = read(&ada, &typed, |at| {
            ada.done(&["list", "add", &format!("New {at}")]);
        });
        assert_eq!(pages.concat(), told, "R581: {limit}");
        // The number of all is of the same moment.
        let shown = ada.done(&typed);
        assert_eq!(shown.contains("items_count: 5"), limit == "2", "R899: {shown}");
    }
    // Each scope goes on by itself.
    let both = [
        "list", "show", "plans", "--scope", story, "--scope", "none", "--limit", "1",
    ];
    let first = ada.json(&both);
    assert_eq!(first["sets"].as_array().unwrap().len(), 2, "{first}");
    for (at, second) in [(0, "Told 1"), (1, "True")] {
        let next = first["sets"][at]["next"].as_str().unwrap();
        let page = ada.done(&[&both[..], &["--cursor", next]].concat());
        assert!(page.contains(second), "R581: {second}: {page}");
    }
    // A date is refused there as before when somebody asks for it.
    ada.refused(
        &["list", "show", "plans", "--scope", story, "--at", "2026-01-01"],
        "not-on-timeline",
    );
    for typed in [
        &["list", "show", "plans", "--history"][..],
        &["list", "show", "plans", "--depth", "2"],
        &["datum", "show", "plans"],
        &["datum", "search", "Told"],
        &["fact", "show", "plans", "dna:name"],
        &["fact", "show", "plans", "dna:name", "--history"],
    ] {
        ada.done(&[typed, &["--scope", story, "--limit", "2"]].concat());
    }
}

/// commands#R581: the last recording can have a time after now, such as from another machine. What it says holds on each page.
#[test]
fn pages_hold_what_was_recorded_later_than_the_clock_says() {
    let place = super::Place::new();
    let mut store = dna::sqlite::Sqlite::open(&place.store()).unwrap();
    let mut ask = |request: Value| {
        let since = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        let later = i64::try_from(since.as_micros()).unwrap() + 3_600_000_000;
        let request: dna::api::Request = serde_json::from_value(request).unwrap();
        dna::api::run(&mut store, &request, later).unwrap()
    };
    let made = ask(json!({ "do": "new-view", "name": "v", "by": "Ada", "include": ["Ada"] }));
    let by = made["recording"]["by"]
        .as_str()
        .or(made["by"].as_str())
        .unwrap()
        .to_owned();
    let list = ask(json!({ "do": "change-list", "name": "plans", "by": by, "view": made["view"] }))["list"].clone();
    let add = json!([{ "new": "a" }, { "new": "b" }, { "new": "c" }, { "new": "d" }]);
    let added = ask(json!({ "do": "change-list", "list": list, "add": add, "by": by, "view": made["view"] }));
    // It is taken off from that time on, which the clock here has not reached.
    let off = &added["added"][3]["item"];
    ask(json!({ "do": "change-list", "list": list, "remove": [off], "by": by, "view": made["view"] }));
    drop(store);
    let typed = ["list", "show", "plans", "--limit", "2"];
    let first = place.json_in("v", &typed);
    assert_eq!(
        (rows(&first).len(), &first["sets"][0]["count"]),
        (2, &json!(3)),
        "{first}"
    );
    let next = end(&first).1.unwrap();
    let second = place.json_in("v", &[&typed[..], &["--cursor", &next]].concat());
    assert_eq!((rows(&second).len(), end(&second).0), (1, false), "{second}");
}
