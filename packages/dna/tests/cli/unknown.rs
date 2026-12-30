//! DNA knows nothing of the commands and options that it had before. They are refused as any word that it never had
//! (decisions#D305, commands#R583).

use super::{names::Ada, offers, Place};

/// What is typed | the help that is offered. The last rows are of words that DNA never had.
const UNKNOWN: &str = r#"
set | dna --help
set add todo Milk | dna --help
set add todo Milk --alias m1 --view chat --by Ada | dna --help
set remove todo | dna --help
thread post todo hello | dna --help
answer keep txt --from Ben | dna --help
change list --follow | dna --help
instance list | dna --help
instance set-up new --voice Ben | dna --help
inbox --by Ada | dna --help
do {"do":"about"} | dna --help
skill | dna --help
open | dna --help
service status | dna service --help
service restart --now | dna service --help
datum find Ben | dna datum --help
datum get Ben | dna datum --help
datum connections Ben | dna datum --help
datum capture {} | dna datum --help
fact history Ben job | dna fact --help
fact edit Ben job nurse | dna fact --help
fact withdraw Ben job | dna fact --help
fact drop-replaced | dna fact --help
view new crew | dna view --help
view set-up crew | dna view --help
view add-voice Ben | dna view --help
datum add x --name y | dna datum add --help
datum add x --connect member=Ben | dna datum add --help
datum add x --handle y | dna datum add --help
datum show Ben --full | dna datum show --help
datum show Ben --field job | dna datum show --help
datum show Ben --voice every | dna datum show --help
datum show Ben --instance chat | dna datum show --help
datum show Ben -i chat | dna datum show --help
datum search Ben --corrected-too | dna datum search --help
datum --before Ben | dna datum --help
list show todo --most 3 | dna list show --help
list show todo --part last | dna list show --help
list show todo --without-field job | dna list show --help
fact add Ben job=nurse --starts 2026-01-01 | dna fact add --help
fact change Ben job=nurse --start 2026-01-01 | dna fact change --help
fact change nurse --fact Ben | dna fact change --help
fact change Ben job=nurse --meaning happened | dna fact change --help
fact remove --fact Ben | dna fact remove --help
view add crew --voice Ben | dna view add --help
log --most 3 | dna log --help
wibble add todo Milk | dna --help
datum wibble Ben | dna datum --help
datum add x --wibble y | dna datum add --help
"#;

/// The words of those that no help and no page has as a command or an option.
const OPTIONS: [&str; 15] = [
    "--full",
    "--most",
    "--part",
    "--starts",
    "--voice",
    "--instance",
    "--handle",
    "--connect",
    "--corrected-too",
    "--without-field",
    "--meaning",
    "--fact",
    "--before <datum>",
    "DNA_INSTANCE",
    "-i,",
];
const COMMANDS: [&str; 22] = [
    "set",
    "thread",
    "answer",
    "change",
    "instance",
    "inbox",
    "do",
    "skill",
    "open",
    "service status",
    "service restart",
    "datum find",
    "datum get",
    "datum connections",
    "datum capture",
    "fact history",
    "fact edit",
    "fact withdraw",
    "fact drop-replaced",
    "view new",
    "view set-up",
    "view add-voice",
];

fn rows() -> impl Iterator<Item = (Vec<&'static str>, &'static str)> {
    let rows = UNKNOWN.lines().filter_map(|line| line.split_once(" | "));
    rows.map(|(typed, offered)| (typed.split(' ').collect(), offered))
}

#[test]
fn what_dna_had_before_is_refused_as_any_word_that_it_never_had() {
    let ada = Ada::new();
    ada.done(&["datum", "add", "Ben", "job=cook"]);
    ada.done(&["list", "add", "todo"]);
    let last = ada.last();
    for (typed, offered) in rows() {
        let told = ada.run(&typed);
        assert_eq!(told.status, 2, "R583: {typed:?}: {}", told.out);
        assert_eq!(offers(&told), [offered], "R583: {typed:?}: {}", told.out);
        assert!(told.out.contains("cause: not-understood"), "{}", told.out);
        for part in ["is gone", "is now", "any more", "tip:"] {
            assert!(!told.out.contains(part), "D305: {typed:?}: {}", told.out);
        }
    }
    // It answers in JSON, also when it is refused.
    let told = ada.run(&["log", "--follow", "--full"]);
    assert!(
        told.status == 2 && told.err.contains("\"help\":[\"dna log --help\"]"),
        "R583: {}",
        told.err
    );
    assert_eq!(ada.last(), last, "R583: nothing was recorded");
    // A variable that DNA does not know is not read, and nothing is said of it.
    let told = ada
        .place
        .run_with(&[("DNA_INSTANCE", "chat")], &["datum", "show", "Ben"]);
    assert!(
        told.out.contains("cause: no-view") && !told.out.contains("INSTANCE"),
        "D305: {}",
        told.out
    );
}

#[test]
fn no_help_and_no_page_names_what_dna_had_before() {
    let place = Place::new();
    let mut texts = vec![];
    let run = |typed: &[&str]| place.run(typed).done();
    // Each help, found by what the one above it lists.
    let mut paths: Vec<Vec<String>> = vec![vec![]];
    while let Some(path) = paths.pop() {
        let words: Vec<&str> = path.iter().map(String::as_str).chain(["--help"]).collect();
        let help = run(&words);
        let listed = help.lines().skip_while(|line| *line != "Commands:").skip(1);
        let listed = listed.take_while(|line| line.starts_with("  "));
        let listed = listed.filter_map(|line| line.trim_start_matches("  ").split(' ').next());
        for name in listed.filter(|name| !name.is_empty()) {
            paths.push([&path[..], &[name.to_owned()]].concat());
        }
        texts.push((format!("{} --help", path.join(" ")), help));
    }
    assert!(texts.len() > 40, "{}", texts.len());
    let topics = place.json(&["docs"]);
    let topics = topics["topics"].as_array().or(topics["pages"].as_array()).unwrap();
    for topic in topics {
        let topic = topic["topic"].as_str().unwrap();
        texts.push((topic.into(), run(&["docs", topic])));
    }
    for (of, text) in &texts {
        for option in OPTIONS {
            assert!(!text.contains(option), "D305: {of} names {option}");
        }
        for command in COMMANDS {
            let named = format!("dna {command}");
            for (nth, line) in text.lines().enumerate() {
                let mut after = line.split(&named).skip(1);
                let is_named = after.any(|rest| rest.is_empty() || rest.starts_with([' ', '`', ',', '.']));
                assert!(!is_named, "D305: {of}, line {}, names dna {command}: {line}", nth + 1);
            }
        }
    }
}
