//! The tables of options in the pages of the website are made here, from the help of the program. A page holds each table
//! between two comments, and the test fails when one is not what the help says. `pnpm --filter @cyberuni/dna options`
//! writes them anew.
//!
//! `{/* options of dna fact add */}` holds the options of that command. Those that commands share are only named in a line
//! below, because the overview explains them. `{/* options of dna fact show: --at --only */}` holds just the ones it names.

use clap::{Arg, Command, CommandFactory};
use std::{collections::BTreeSet, fs, path::Path};

const FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/web/src/content/docs");
const OVERVIEW: &str = "using/command-line.mdx";
/// The groups that have a page of their own, which has to hold every command of the group.
const GROUPS: [&str; 5] = ["datum", "fact", "field", "alias", "view"];

const START: &str = "{/* options of dna ";
const END: &str = "{/* end of options */}";
/// Every command takes them.
const ALWAYS: [&str; 4] = ["--store", "--format", "--no-truncate", "--help"];
/// They go with the command, and mean the same everywhere.
const SHARED: [&str; 2] = ["--by", "--view"];
/// The settings of a question.
const SETTINGS: [&str; 5] = ["--at", "--recorded-by", "--only", "--all", "--scope"];

fn flag(option: &Arg) -> String {
    format!("--{}", option.get_long().unwrap_or_default())
}

/// The options of a command that its help shows.
fn options(command: &Command) -> Vec<&Arg> {
    let all = command.get_arguments();
    all.filter(|one| one.get_long().is_some() && !one.is_hide_set())
        .collect()
}

fn command(words: &str) -> Command {
    let mut all = super::Typed::command();
    all.build();
    words.split(' ').fold(all, |at, word| {
        let found = at.find_subcommand(word);
        found.unwrap_or_else(|| panic!("no command `dna {words}`")).clone()
    })
}

/// A cell of a table. Within code everything stands for itself, and outside it a page reads `<` and `{` as its own.
fn cell(option: &Arg) -> String {
    let help = option.get_help().map(ToString::to_string).unwrap_or_default();
    let prose: String = help.split('`').step_by(2).collect();
    assert!(
        !help.is_empty() && !prose.contains(['<', '{', '*', '_']),
        "{}: a page cannot show {help:?}",
        flag(option)
    );
    help.replace('|', "\\|")
}

fn table(rows: &[&Arg]) -> String {
    let mut table = String::from("| Option | What it does |\n| --- | --- |\n");
    for option in rows {
        let takes = option.get_action().takes_values();
        let value = option
            .get_value_names()
            .filter(|_| takes)
            .and_then(|names| names.first());
        let value = value.map_or(String::new(), |name| {
            format!(" <{}>", name.to_lowercase().replace('_', "-"))
        });
        table += &format!("| `{}{value}` | {} |\n", flag(option), cell(option));
    }
    table
}

fn listed(flags: &[String]) -> String {
    let code: Vec<_> = flags.iter().map(|one| format!("`{one}`")).collect();
    code.join(" and ")
}

/// What stands between the two comments.
fn made(words: &str, only: &[&str]) -> String {
    let command = command(words);
    let all = options(&command);
    let named = |wanted: &[&str]| -> Vec<&Arg> {
        let found = wanted.iter().map(|flag_| {
            let one = all.iter().find(|one| flag(one) == *flag_);
            *one.unwrap_or_else(|| panic!("`dna {words}` has no {flag_}"))
        });
        found.collect()
    };
    if !only.is_empty() {
        return table(&named(only));
    }
    let is_in = |one: &Arg, set: &[&str]| set.contains(&flag(one).as_str());
    let has_settings = SETTINGS.iter().all(|flag_| all.iter().any(|one| flag(one) == *flag_));
    let own: Vec<_> = all
        .iter()
        .filter(|one| !is_in(one, &ALWAYS) && !is_in(one, &SHARED) && !(has_settings && is_in(one, &SETTINGS)))
        .copied()
        .collect();
    let part = |is_needed: bool| -> Vec<String> {
        let shared = all.iter().filter(|one| is_in(one, &SHARED));
        shared
            .filter(|one| one.is_required_set() == is_needed)
            .map(|one| flag(one))
            .collect()
    };
    let (needed, free) = (part(true), part(false));
    let mut takes = vec![];
    if !needed.is_empty() {
        takes.push(format!("needs {}", listed(&needed)));
    }
    if !free.is_empty() {
        takes.push(format!("takes {}", listed(&free)));
    }
    let mut also = match takes.is_empty() {
        true => String::new(),
        false => format!(
            "It {}, as [other commands](/dna/using/command-line/#say-who-speaks-and-in-which-view) do.",
            takes.join(" and ")
        ),
    };
    if has_settings {
        also += " It also takes the [settings of a question](/dna/using/command-line/#choose-what-is-shown).";
    }
    match (own.is_empty(), also.is_empty()) {
        (true, true) => "It has no options of its own.\n".into(),
        (true, false) => format!("{also}\n"),
        (false, true) => table(&own),
        (false, false) => format!("{}\n{also}\n", table(&own)),
    }
}

/// The page as it should be, and the commands whose options it holds.
fn renewed(file: &str, page: &str) -> (String, BTreeSet<String>) {
    let mut out = String::new();
    let mut held = BTreeSet::new();
    let mut rest = page;
    while let Some(at) = rest.find(START) {
        let line_end = at + rest[at..].find('\n').expect("a line after the comment");
        let line = &rest[at + START.len()..line_end];
        let inside = line.strip_suffix(" */}").unwrap_or_else(|| panic!("{file}: {line}"));
        let (words, only) = inside.split_once(": ").unwrap_or((inside, ""));
        let only: Vec<_> = only.split_whitespace().collect();
        let end = rest[line_end..]
            .find(END)
            .unwrap_or_else(|| panic!("{file}: {words} is not closed"));
        out += &rest[..line_end];
        out += &format!("\n\n{}\n", made(words, &only));
        rest = &rest[line_end + end..];
        if only.is_empty() {
            held.insert(words.to_owned());
        }
    }
    (out + rest, held)
}

#[test]
fn the_options_in_the_pages_are_those_of_the_help() {
    let is_writing = std::env::var_os("DNA_WRITE_OPTIONS").is_some();
    let mut files = vec![OVERVIEW.to_owned()];
    files.extend(GROUPS.map(|group| format!("commands/{group}.mdx")));
    let mut old = vec![];
    for file in &files {
        let path = Path::new(FOLDER).join(file);
        let page = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{file}: {error}"));
        let (new, held) = renewed(file, &page);
        if new != page {
            old.push(file.as_str());
            if is_writing {
                fs::write(&path, new).unwrap();
            }
        }
        for group in GROUPS.iter().filter(|group| *file == format!("commands/{group}.mdx")) {
            let all = command(group);
            let commands = all.get_subcommands().filter(|one| !one.is_hide_set());
            let missing: Vec<_> = commands
                .map(|one| format!("{group} {}", one.get_name()))
                .filter(|one| !held.contains(one))
                .collect();
            assert!(missing.is_empty(), "{file} does not hold the options of {missing:?}");
        }
    }
    assert!(
        old.is_empty() || is_writing,
        "the options in {old:?} are out of date. Write them anew: pnpm --filter @cyberuni/dna options"
    );
}
