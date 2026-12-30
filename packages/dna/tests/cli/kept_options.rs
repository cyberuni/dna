//! Every command that records, typed with each of its options and something wrong: what is offered keeps each option, or
//! the message says that it does not (commands#R583). A new command that records, or a new option of one, gets a row here.

use super::{names::Ada, offers, Told};
use std::collections::BTreeSet;

/// The commands that record.
const RECORD: [&str; 20] = [
    "datum add",
    "datum remove",
    "datum erase",
    "fact add",
    "fact change",
    "fact correct",
    "fact remove",
    "alias add",
    "alias change",
    "alias remove",
    "field add",
    "field change",
    "list add",
    "list change",
    "list move",
    "list remove",
    "view add",
    "view change",
    "view remove",
    "init",
];

/// Options that say how a command is read or answers, or who says it and where, which others look at.
const SETTINGS: [&str; 7] = [
    "--store",
    "--format",
    "--no-truncate",
    "--limit",
    "--by",
    "--view",
    "--help",
];

/// Options that take no value.
const SWITCHES: [&str; 4] = ["--first", "--last", "--another", "--yes"];

/// What is typed, with `~` for a space in a word | the offers that do something by itself before the typed command is run again, parted by `;`. They have
/// none of its options.
const ROWS: &str = "
datum add x job --alias a1 --derived-from Cid
datum add x job=@nobody --alias a1 --derived-from Cid | datum add nobody
datum add x job=@twin --alias a1 --alias a2 --derived-from Cid
datum add x dna:by=y --alias a1 --derived-from Cid
datum add x1 friend=Cid name=Tom --alias a3 --derived-from Dee
datum erase twin --field job --field odd
datum erase Ben --field name --field odd --yes
datum remove --recorded-by Ada
fact add Ben job cook --since 2026-01-01 --because Cid --derived-from Dee
fact add Ben job=a b --since 2026-01-01 --because Cid --derived-from Dee
fact add Ben new job=x --since 2026-01-01 --because Cid --derived-from Dee
fact add Ben --since 2026-01-01 --because Cid --derived-from Dee
fact add Ben job=@nobody --since 2026-01-01 --because Cid --derived-from Dee | datum add nobody
fact add Ben job=@twin --since 2026-01-01 --because Cid --derived-from Dee
fact add Ben dna:by=x --since 2026-01-01 --because Cid --derived-from Dee
fact add Eve friend=Cid --since 2026-01-01 --because Cid --derived-from Dee
fact add Eve name=Tom --since 2026-01-01 --because Cid --derived-from Dee
fact add Eve friend=Ben name=Tim --because Cid
fact change Ben job new --since 2026-01-01 --derived-from Dee
fact change Ben odd=5 --since 2026-01-01 --derived-from Dee
fact change Ben friend=x job=y --since 2026-01-01 --derived-from Dee
fact change Ben job=@nobody --since 2026-01-01 --derived-from Dee | datum add nobody
fact change Ben job=@twin --since 2026-01-01 --derived-from Dee
fact change Gil job=Cid --since 2026-01-01 --derived-from Dee
fact correct Ben job new --since 2026-01-01 --derived-from Dee
fact correct Ben odd=5 --since 2026-01-01 --derived-from Dee
fact correct Ben job=@twin --since 2026-01-01 --derived-from Dee
fact correct Gil job=Dee --since 2026-01-01 --derived-from Ben
field add a~b --description d --another
field add new2 --description @nobody --another
field add job --description d
field add far --description d
field change odd --name n2 --description d
field change friend --name n2 --description @nobody
field change job --name friend --description d
list add x y --alias a1 --alias a2
list add x z=1 --alias a1
list add todo y --alias a1
list add todo --alias a1
list change todo --add Milk --last
list change todo --add Milk --remove Ben --last
list change todo --add Milk --add Eve --remove Ben --first
list change todo --add Milk --add Eve --before Ben
list change todo --add Eve --remove Ben --after Dee
list change todo --add Milk --add Eve --after Ben
view add v1 --include nobody --include Ben
view add v1 --include twin --include Ben
view change chat --include nobody --include Cid --exclude Ben | datum add nobody
view change chat --include twin --include Cid --exclude Ben
view change chat --include Cid --exclude twin
";

/// What is typed without a view in use, where the whole command is offered for a view.
const WITHOUT_A_VIEW: &str = "
datum add x --alias a1 --derived-from Cid
datum remove --recorded-by Ada
datum erase Ben --field job
fact add Ben job=x --since 2026-01-01 --because Cid --derived-from Dee
fact change Ben job=x --since 2026-01-01 --derived-from Dee
fact correct Ben job=x --since 2026-01-01 --derived-from Dee
alias change b1 b2 --of Ben
alias remove b1 --of Ben
field add new --description d --another
field change job --name n2 --description d
list add x --alias a1
list change todo --add Eve --remove Ben --first
list change todo --add Eve --last
list change todo --add Eve --before Ben
list change todo --add Eve --after Ben
list move Milk --from todo --to other --first
list move Milk --from todo --to other --before Ben
list move Milk --in todo --last
list move Milk --in todo --after Ben
";

/// An option that an offer does not have, and says nothing of: the option | the command that is offered | why.
const DECIDED: [(&str, &str, &str); 6] = [
    ("--alias", "fact correct", "the datum was made, and has it"),
    ("--alias", "fact change", "the datum was made, and has it"),
    ("--description", "fact change", "it is the value of the fact"),
    (
        "--yes",
        "datum erase",
        "whoever erases is shown first what goes (datums#R1285)",
    ),
    ("--another", "field change", "no second field is made (fields#R1336)"),
    (
        "--name",
        "field change",
        "the name is that of the field that is offered (fields#R1337)",
    ),
];

fn is_of(line: &str, command: &str) -> bool {
    line == command || line.starts_with(&format!("{command} "))
}

fn spaced(typed: &str) -> Vec<String> {
    typed.split(' ').map(|word| word.replace('~', " ")).collect()
}

/// The options that were typed, each with its value.
fn options_of(typed: &str) -> Vec<(&str, String)> {
    let words: Vec<&str> = typed.split(' ').collect();
    let flags = words.iter().enumerate().filter(|(_, word)| word.starts_with("--"));
    flags
        .map(|(at, flag)| match SWITCHES.contains(flag) {
            true => (*flag, (*flag).to_owned()),
            false => (*flag, format!("{flag} {}", words[at + 1])),
        })
        .collect()
}

/// Whether an offer has the option as it was typed, or with an identity or a text in the place of a value that was wrong.
fn has(offer: &str, option: &str) -> bool {
    let is_wrong = |value: &str| ["twin", "@nobody", "nobody", "name"].contains(&value);
    match option.split_once(' ') {
        Some((flag, value)) if is_wrong(value) => offer.contains(&format!(" {flag} ")),
        _ => format!("{offer} ").contains(&format!(" {option} ")),
    }
}

/// What is wrong with the offers of one command. `seen` gets each option of it that an offer was looked at for.
fn lost(typed: &str, alone: &[&str], told: &Told, seen: &mut BTreeSet<(String, String)>) -> Vec<String> {
    let command = RECORD.iter().find(|command| is_of(typed, command)).unwrap();
    let all = offers(told);
    for one in alone {
        assert!(
            all.iter().any(|offer| is_of(offer, one)),
            "{typed}: no `{one}` in {all:?}"
        );
    }
    let made: Vec<&String> = all
        .iter()
        .filter(|offer| !offer.contains("--help") && !alone.iter().any(|one| is_of(offer, one)))
        .filter(|offer| RECORD.iter().any(|command| is_of(offer, command)))
        .collect();
    let mut wrong = vec![];
    if made.is_empty() {
        wrong.push(format!("{typed}: nothing that records is offered: {}", told.out));
    }
    let what = |flag: &str| {
        [format!("takes no `{flag}`"), format!("`{flag}` is left out")]
            .iter()
            .any(|words| told.out.contains(words))
    };
    // A value that leads to nothing is left out, and the message tells of it.
    let leads_nowhere =
        |option: &str| option.ends_with(" nobody") && told.out.contains("\\\"nobody\\\" does not exist");
    for offer in made {
        if !format!("{offer} ").contains(" --by Ada ") && !offer.ends_with("--view <view>") {
            wrong.push(format!("{typed}: no author in `{offer}`"));
        }
        for (flag, option) in options_of(typed) {
            seen.insert(((*command).to_owned(), flag.to_owned()));
            let is_decided = DECIDED.iter().any(|(one, of, _)| *one == flag && is_of(offer, of));
            // Of an item that is on the list already, `--add` is not kept: the message says that it is.
            let is_there = option == "--add Milk" && told.out.contains("Milk is on todo already");
            // What an item goes beside is what is wrong here, and both other places are offered.
            let is_beside = option == "--after Dee" && told.out.contains("Dee is not on todo");
            if !(has(offer, &option) || what(flag) || is_decided || is_there || is_beside || leads_nowhere(&option)) {
                wrong.push(format!("{typed}: `{option}` is not in `{offer}`"));
            }
        }
    }
    wrong
}

#[test]
fn each_option_that_was_typed_is_in_what_is_offered() {
    let ada = Ada::new();
    for typed in [
        "datum add Ben --alias b1 job=clerk",
        "datum add Gil job=clerk",
        "datum add Cid",
        "datum add Dee",
        "datum add Eve",
        "datum add twin",
        "datum add twin",
        "field add odd --description one",
        "fact add odd dna:description=two",
        "fact add Ben odd=1",
        "fact add Ben odd=2",
        "field add friend",
        "list add todo",
        "list add other",
        "list change todo --add Milk --add Ben",
        "view add side",
        "field add far --view side",
    ] {
        ada.done(&typed.split(' ').collect::<Vec<_>>());
    }
    let mut seen = BTreeSet::new();
    let mut wrong = vec![];
    // First what changes nothing, as each of these is refused.
    for typed in WITHOUT_A_VIEW.lines().filter(|line| !line.is_empty()) {
        let words: Vec<&str> = typed.split(' ').collect();
        let told = ada.place.run_with(&[("DNA_BY", "Ada")], &words);
        wrong.extend(lost(typed, &[], &told, &mut seen));
    }
    for row in ROWS.lines().filter(|line| !line.is_empty()) {
        let (typed, alone) = row.split_once(" | ").unwrap_or((row, ""));
        let alone: Vec<&str> = alone.split(" ; ").filter(|one| !one.is_empty()).collect();
        let told = ada.run(&spaced(typed).iter().map(String::as_str).collect::<Vec<_>>());
        wrong.extend(lost(typed, &alone, &told, &mut seen));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // Each option of each command that records has a row.
    for command in RECORD {
        let help = ada.done(&[&command.split(' ').collect::<Vec<_>>()[..], &["--help"]].concat());
        let flags = help.lines().filter_map(|line| line.trim_start().strip_prefix("--"));
        for flag in flags.filter_map(|rest| rest.split([' ', ',']).next()) {
            let flag = format!("--{flag}");
            let is_seen = seen.contains(&(command.to_owned(), flag.clone()));
            assert!(
                is_seen || SETTINGS.contains(&flag.as_str()) || flag == "--yes",
                "no row has `{flag}` of `{command}`"
            );
        }
    }
}

#[test]
fn an_offer_that_cannot_keep_what_was_typed_says_so() {
    let ada = Ada::new();
    for typed in [
        &["datum", "add", "Ben", "job=cook"][..],
        &["datum", "add", "Dee"],
        &["fact", "add", "Ben", "odd=1"],
        &["fact", "add", "Ben", "odd=2"],
        &["list", "add", "todo"],
        &["list", "change", "todo", "--add", "Ben", "--add", "Milk"],
        &["field", "add", "due", "--description", "one"],
        &["fact", "add", "due", "dna:description=two"],
        &["datum", "add", "Cid", "--alias", "cc"],
    ] {
        ada.done(typed);
    }
    for (typed, said) in [
        ("list add todo Eve --alias a1", "takes no `--alias`"),
        ("list add todo --alias a1", "takes no `--alias`"),
        (
            "list change todo --add Milk --remove Ben --last",
            "`--last` is left out",
        ),
        (
            "fact change Ben odd=5 job=boss",
            "\\\"job=boss\\\" is left out of what is offered",
        ),
        ("field change due --name d2 --description new", "takes no `--name`"),
        ("fact add Ben friend=Dee --because Cid", "takes no `--because`"),
    ] {
        let told = ada.run(&typed.split(' ').collect::<Vec<_>>());
        assert!(told.out.contains(said), "{typed}: {}", told.out);
    }
    // The answer to what was done offers nothing as JSON, so nothing is said of it.
    let answer = ada.json(&["fact", "add", "Ben", "friend=Dee", "--because", "Cid"]);
    assert!(answer["note"].is_null(), "{answer}");
    // What would be refused for the alias is not offered (commands#R583).
    for typed in [
        &["list", "add", "x", "y", "--alias", "cc"][..],
        &["datum", "add", "x", "y", "--alias", "CC"],
    ] {
        let told = ada.run(typed);
        assert_eq!(offers(&told), [format!("dna {} add --help", typed[0])], "{}", told.out);
        assert!(told.out.contains("alias \\\"cc\\\""), "{}", told.out);
        assert!(told.out.contains("leads to Cid ("), "{}", told.out);
    }
}
