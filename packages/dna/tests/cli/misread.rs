//! What a command that was not understood offers, where a name in it leads to nothing, to two, or to one, or is an identity
//! that the store does not hold, and where an alias cannot be given (commands#R583).

use super::{names::Ada, offers, said, Told};

/// What is typed, with `X` for the name | what is offered when `X` leads to nothing or to two | a name that leads to one |
/// what is offered for that one.
const LED: &str = r##"
fact add X job new | dna fact add --help | Dee | fact add X job=new --by Ada
fact add Ben friend @X | fact add Ben 'friend=@<datum>' --by Ada | Dee | fact add Ben friend=@X --by Ada
fact add Ben member @X | fact add Ben 'dna:member=@<datum>' --by Ada | Dee | fact add Ben dna:member=@X --by Ada
fact add Ben job new --view X | fact add Ben job=new --by Ada --view <view> | side | fact add Ben job=new --by Ada --view X
fact add Ben job new --because X | dna fact add --help | Dee | fact add Ben job=new --because X --by Ada
fact add Ben job new --derived-from X | dna fact add --help | Dee | fact add Ben job=new --derived-from X --by Ada
fact add Ben job new --by X | dna fact add --help | Dee | fact add Ben job=new --by X
datum add x y member=@X | datum add 'x y' 'dna:member=@<datum>' --by Ada | Dee | datum add 'x y' dna:member=@X --by Ada
datum add x y friend=@X | datum add 'x y' 'friend=@<datum>' --by Ada | Dee | datum add 'x y' friend=@X --by Ada
"##;

/// A command that takes an alias, with `A` for one that cannot be given | the offers when another thing has it. When it is
/// no alias at all, only the first two offer something, their help.
const ALIASES: &str = "
datum add x job --alias A | dna datum add --help
list add x y --alias A | dna list add --help
datum add x --alias A | datum show OLD ; alias remove ee --by Ada
list add x --alias A | datum show OLD ; alias remove ee --by Ada
alias add Ben A | datum show OLD ; alias remove ee --by Ada
alias change b1 A | datum show OLD ; alias remove ee --by Ada
";

fn rows(table: &str) -> impl Iterator<Item = Vec<&str>> {
    let rows = table.lines().filter(|line| !line.is_empty());
    rows.map(|line| line.split(" | ").collect())
}

/// Runs a command with this name in the place of a letter.
fn run(ada: &Ada, typed: &str, letter: char, name: &str) -> Told {
    let words: Vec<String> = typed.split(' ').map(|word| word.replace(letter, name)).collect();
    ada.run(&words.iter().map(String::as_str).collect::<Vec<_>>())
}

/// What a refusal says, letter by letter.
fn message(told: &Told) -> &str {
    said(told).trim_start_matches("error: ").trim_matches('"')
}

#[test]
fn a_name_that_leads_to_nothing_is_told_and_never_offered_as_a_text() {
    let ada = Ada::new();
    let ben = ada.add(&["Ben", "job=cook"]);
    for typed in [
        &["datum", "add", "Dup"][..],
        &["datum", "add", "Dup"],
        &["datum", "add", "Dee"],
        &["field", "add", "friend"],
        &["view", "add", "side"],
    ] {
        ada.done(typed);
    }
    let (store, _) = ada.me.split_once('/').unwrap();
    let unheld = format!("{store}/999999");
    let last = ada.last();
    let mut wrong = vec![];
    let mut good = vec![];
    for row in rows(LED) {
        let [typed, open, one, offered] = row[..] else {
            panic!("{row:?}")
        };
        for name in ["nope", "Dup", &unheld, "zzzzzzzz/5", one] {
            let leads = name == one;
            let wanted = if leads {
                offered.replace('X', one)
            } else {
                open.to_owned()
            };
            let told = run(&ada, typed, 'X', name);
            let got = offers(&told).join(" ; ").replace(&ben, "Ben");
            if told.status != 2 || got != wanted {
                wrong.push(format!("{typed}: {name}: {}: {got}, not {wanted}", told.status));
            }
            let is_why = ["does not exist", "leads to 2 ", "is no"]
                .iter()
                .any(|why| said(&told).contains(&format!("\\\"{name}\\\" {why}")));
            if is_why == leads {
                wrong.push(format!("{typed}: {name}: {}", said(&told)));
            }
            if leads {
                good.push(told);
            }
        }
    }
    assert!(wrong.is_empty(), "R583:\n{}", wrong.join("\n"));
    let told = ada.run(&["datum", "add", "--alias", "bo"]);
    assert_eq!(offers(&told), ["datum add <name> --alias bo --by Ada"], "{}", told.out);
    good.push(told);
    assert_eq!(ada.last(), last, "R583: nothing was recorded");
    good.iter().for_each(|told| ada.follow_all(told));
}

/// What the store holds is taken by its identity as every command takes it, also when it is removed, erased, or only in
/// another view, and nothing is said of that.
#[test]
fn what_is_held_is_offered_by_its_identity() {
    let ada = Ada::new();
    for typed in [
        &["datum", "add", "Ben"][..],
        &["view", "add", "side"],
        &["field", "add", "friend"],
    ] {
        ada.done(typed);
    }
    let [removed, erased] = ["Gone", "Lost"].map(|name| ada.add(&[name]));
    ada.done(&["datum", "remove", &removed]);
    ada.done(&["datum", "erase", &erased, "--yes"]);
    let elsewhere = ada.json(&["datum", "add", "Far", "--view", "side"])["datum"]
        .as_str()
        .unwrap()
        .to_owned();
    for id in [removed, erased, elsewhere] {
        for (typed, offered) in [
            ("datum add x y friend=@X", "datum add 'x y' friend=@X --by Ada"),
            ("fact add Ben friend @X", "fact add Ben friend=@X --by Ada"),
        ] {
            let told = run(&ada, typed, 'X', &id);
            assert_eq!(offers(&told), [offered.replace('X', &id)], "R583: {}", told.out);
            for part in ["Besides", "side", "Gone", "Lost", "Far"] {
                assert!(!said(&told).contains(part), "R583: {part}: {}", told.out);
            }
        }
    }
}

#[test]
fn an_alias_that_cannot_be_given_is_told_and_never_offered() {
    let ada = Ada::new();
    let old = ada.add(&["Old", "--alias", "ee"]);
    ada.done(&["datum", "add", "Ben", "--alias", "b1"]);
    let last = ada.last();
    let mut wrong = vec![];
    for (nth, row) in rows(ALIASES).enumerate() {
        for alias in ["ee", "EE", &old, "zzzzzzzz/5", "dna:x", "dna:text", "field:x"] {
            let told = run(&ada, row[0], 'A', alias);
            let wanted = match alias.eq_ignore_ascii_case("ee") || nth < 2 {
                true => row[1].replace("OLD", &old),
                false => String::new(),
            };
            let got = offers(&told).join(" ; ");
            if got != wanted {
                wrong.push(format!("{}: {alias}: {got}, not {wanted}", row[0]));
            }
            // As the plain command says it, and no more.
            let plain = ada.run(&["datum", "add", "x", "--alias", alias]);
            let (said, why) = (message(&told), message(&plain));
            if said != why && !said.ends_with(&format!("Besides, {why}")) {
                wrong.push(format!("{}: {alias}: {said}, not {why}", row[0]));
            }
        }
    }
    assert!(wrong.is_empty(), "R583:\n{}", wrong.join("\n"));
    assert_eq!(ada.last(), last, "R583: nothing was recorded");
    // In a view that does not have the thing with the alias, nothing is said of it.
    ada.done(&["view", "add", "side"]);
    ada.done(&["datum", "add", "Far", "--alias", "ff", "--view", "side"]);
    ada.done(&["view", "change", "chat", "--exclude", "side"]);
    let told = ada.run(&["datum", "add", "Eve", "job", "--alias", "ff"]);
    assert!(
        !told.out.contains("Far") && !told.out.contains("already"),
        "R583: {}",
        told.out
    );
}
