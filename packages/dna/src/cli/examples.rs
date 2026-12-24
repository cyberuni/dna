//! One to three examples of each command that help lists, shown by `--help`. A placeholder is in angle brackets.

use clap::Command;

/// The commands by the words that name them, and their examples.
pub const EXAMPLES: &[(&str, &[&str])] = &[
    ("store", &["dna store show", "dna store check"]),
    ("store show", &["dna store show"]),
    ("store check", &["dna store check"]),
    ("store copy", &["dna store copy <file> --by <your-identity>"]),
    (
        "instance",
        &["dna instance list", "dna instance set-up notebook --by <you>"],
    ),
    ("instance list", &["dna instance list"]),
    (
        "instance set-up",
        &[
            "dna instance set-up notebook --by <you>",
            "dna instance set-up team --by <you> --voice <you> --voice helper",
        ],
    ),
    (
        "instance add-voice",
        &["dna instance add-voice helper --by <you> --instance <instance>"],
    ),
    ("datum", &["dna datum add 'Buy milk' --by <you> --instance <instance>"]),
    (
        "datum add",
        &[
            "dna datum add 'Buy milk' --by <you> --instance <instance>",
            "dna datum add --name Groceries --handle list:groceries --by <you> --instance <instance>",
        ],
    ),
    (
        "datum capture",
        &[r#"dna datum capture '{"by":"<your-identity>","datums":[{"content":"Ann"}]}'"#],
    ),
    ("datum get", &["dna datum get <datum> --instance <instance>"]),
    (
        "datum show",
        &[
            "dna datum show <datum> --instance <instance>",
            "dna datum show <datum> --field name --instance <instance>",
        ],
    ),
    ("datum find", &["dna datum find acme/shop#12 --instance <instance>"]),
    (
        "datum search",
        &[
            "dna datum search sourdough starter --instance <instance>",
            "dna datum search 'buy milk' --corrected-too --most 10 --instance <instance>",
        ],
    ),
    (
        "datum connections",
        &["dna datum connections <datum> --role value --instance <instance>"],
    ),
    (
        "datum erase",
        &["dna datum erase <datum> --field text --by <you> --instance <instance>"],
    ),
    ("set", &["dna set show list:groceries --instance <instance>"]),
    (
        "set show",
        &[
            "dna set show list:groceries --instance <instance>",
            "dna set show list:groceries --without-field done --instance <instance>",
            "dna set show <set> --depth 3 --instance <instance>",
        ],
    ),
    (
        "set add",
        &[
            "dna set add list:groceries --name Milk --by <you> --instance <instance>",
            "dna set add <set> <datum> --by <you> --instance <instance>",
        ],
    ),
    (
        "set move",
        &["dna set move <datum> --from todo --to done --by <you> --instance <instance>"],
    ),
    (
        "fact",
        &["dna fact add <thing> age 30 --by <you> --instance <instance>"],
    ),
    (
        "fact add",
        &[
            "dna fact add <thing> age 30 --by <you> --instance <instance>",
            "dna fact add <thing> job nurse --starts 2025-03-01 --by <you> --instance <instance>",
        ],
    ),
    (
        "fact edit",
        &[
            "dna fact edit <thing> age 31 --meaning happened --by <you> --instance <instance>",
            "dna fact edit --fact <fact> 31 --meaning recorded-wrongly --by <you> --instance <instance>",
        ],
    ),
    (
        "fact withdraw",
        &[
            "dna fact withdraw <thing> done --by <you> --instance <instance>",
            "dna fact withdraw --fact <fact> --by <you>",
        ],
    ),
    ("fact history", &["dna fact history <thing> age --instance <instance>"]),
    (
        "fact drop-replaced",
        &["dna fact drop-replaced --by <you> --instance <instance>"],
    ),
    ("answer", &["dna answer --instance <instance>"]),
    (
        "answer keep",
        &["dna answer keep 'Ann is a nurse' --from <datum> --by <you> --instance <instance>"],
    ),
    (
        "answer list",
        &[
            "dna answer list --state stale --instance <instance>",
            "dna answer list <datum> --instance <instance>",
        ],
    ),
    ("answer check", &["dna answer check <datum> --instance <instance>"]),
    ("inbox", &["dna inbox --by <you> --instance <instance>"]),
    ("thread", &["dna thread --instance <instance>"]),
    ("thread list", &["dna thread list --instance <instance>"]),
    (
        "thread read",
        &["dna thread read <thread> --part last --most 20 --instance <instance>"],
    ),
    (
        "thread post",
        &[
            "dna thread post <thread> 'Shall we ship?' --awaits <person> --by <you> --instance <instance>",
            "dna thread post <thread> 'Yes' --answers <message> --by <you> --instance <instance>",
        ],
    ),
    ("change", &["dna change recent"]),
    (
        "change list",
        &["dna change list --after <point>", "dna change list --follow"],
    ),
    ("change recent", &["dna change recent --most 20"]),
    ("open", &["dna open", "dna open --no-browser"]),
    ("do", &[r#"dna do '{"do":"about"}'"#]),
    ("mcp", &["dna mcp --by <your-identity> --instance <instance>"]),
    ("service", &["dna service status"]),
    ("service status", &["dna service status"]),
    ("service start", &["dna service start"]),
    ("service stop", &["dna service stop"]),
    ("service restart", &["dna service restart", "dna service restart --now"]),
    ("update", &["dna update"]),
    (
        "docs",
        &["dna docs", "dna docs concepts/datum", "dna docs --find <words>"],
    ),
    ("skill", &["dna skill"]),
];

/// The commands with their examples after their help.
pub fn shown(mut command: Command) -> Command {
    for (path, examples) in EXAMPLES {
        let words: Vec<_> = path.split(' ').collect();
        command = with(command, &words, examples);
    }
    command
}

fn with(command: Command, words: &[&str], examples: &[&str]) -> Command {
    let Some((word, rest)) = words.split_first() else {
        return command.after_help(format!("Examples:\n  {}", examples.join("\n  ")));
    };
    command.mut_subcommand(*word, |one| with(one, rest, examples))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{run::is_understood, Typed};
    use clap::CommandFactory;

    fn listed(command: &Command, path: &str, found: &mut Vec<String>) {
        for one in command.get_subcommands().filter(|one| !one.is_hide_set()) {
            let path = format!("{path} {}", one.get_name()).trim().to_owned();
            listed(one, &path, found);
            found.push(path);
        }
    }

    /// Words as a shell reads them: single quotes keep what is between them.
    fn words(line: &str) -> Vec<String> {
        let mut words = vec![String::new()];
        let mut quoted = false;
        for one in line.chars() {
            match one {
                '\'' => quoted = !quoted,
                ' ' if !quoted => words.push(String::new()),
                one => words.last_mut().unwrap().push(one),
            }
        }
        words
    }

    #[test]
    fn every_command_that_help_lists_has_examples_that_are_understood() {
        let mut found = vec![];
        listed(&Typed::command(), "", &mut found);
        let mut named: Vec<_> = EXAMPLES.iter().map(|(path, _)| (*path).to_owned()).collect();
        found.sort();
        named.sort();
        assert_eq!(found, named, "R898");
        for (path, examples) in EXAMPLES {
            assert!((1..=3).contains(&examples.len()), "R898: {path}");
            for example in *examples {
                let typed = example
                    .replace("<your-identity>", "abc/1")
                    .replace("<you>", "Ann")
                    .replace("<instance>", "notebook")
                    .replace("<file>", "copy.dna")
                    .replace("<fact>", "abc/2")
                    .replace("<datum>", "abc/3")
                    .replace("<thing>", "abc/4")
                    .replace("<set>", "abc/5")
                    .replace("<thread>", "abc/6")
                    .replace("<message>", "abc/7")
                    .replace("<person>", "Ben")
                    .replace("<point>", "abc/8")
                    .replace("<words>", "datum");
                assert!(!typed.contains('<') || typed.contains("\"<"), "R898: {typed}");
                assert!(
                    typed.starts_with(&format!("dna {path}")) || !path.contains(' '),
                    "{typed}"
                );
                assert!(is_understood(&words(&typed)), "R898: {example}");
            }
        }
    }
}
