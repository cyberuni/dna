//! One to three examples of each command that help lists, shown by `--help`. A placeholder is in angle brackets.

use clap::Command;

/// The commands by the words that name them, and their examples.
pub const EXAMPLES: &[(&str, &[&str])] = &[
    ("store", &["dna store show", "dna store check"]),
    ("store show", &["dna store show"]),
    ("store check", &["dna store check"]),
    ("store copy", &["dna store copy <file> --by <your-identity>"]),
    ("init", &["dna init --by Ada"]),
    (
        "field",
        &[
            "dna field --view <view>",
            "dna field add due --description 'When it has to be done' --by <you> --view <view>",
        ],
    ),
    ("field list", &["dna field list --view <view>", "dna field list --all"]),
    ("field show", &["dna field show due --view <view>"]),
    (
        "field add",
        &["dna field add due --description 'When it has to be done' --by <you> --view <view>"],
    ),
    (
        "field change",
        &[
            "dna field change due --description 'When it has to be done' --by <you> --view <view>",
            "dna field change due --name due_date --by <you> --view <view>",
        ],
    ),
    ("view", &["dna view list", "dna view add notebook --by <you>"]),
    ("view list", &["dna view list"]),
    (
        "view add",
        &[
            "dna view add notebook --by <you>",
            "dna view add team --include <you> --include <datum> --by <you>",
        ],
    ),
    (
        "view change",
        &[
            "dna view change <view> --include <datum> --by <you>",
            "dna view change <view> --include <datum> --exclude <datum> --by <you>",
        ],
    ),
    ("view remove", &["dna view remove <view> --by <you>"]),
    ("view show", &["dna view show <view>", "dna view show <view> --history"]),
    ("datum", &["dna datum add 'Buy milk' --by <you> --view <view>"]),
    (
        "datum add",
        &[
            "dna datum add 'Buy milk' --by <you> --view <view>",
            "dna datum add Milk dna:text='From the shop near work' buyer=@<datum> --by <you> --view <view>",
            "dna datum add Groceries --alias list:groceries --by <you> --view <view>",
        ],
    ),
    (
        "datum show",
        &[
            "dna datum show <datum> --view <view>",
            "dna datum show <datum> --history --view <view>",
            "dna datum show <datum> --at 2026-01-01 --view <view>",
        ],
    ),
    (
        "datum search",
        &[
            "dna datum search sourdough starter --view <view>",
            "dna datum search nurse city=Rome friend=@<datum> --view <view>",
            "dna datum search --stale --view <view>",
        ],
    ),
    (
        "datum remove",
        &[
            "dna datum remove <datum> --by <you> --view <view>",
            "dna datum remove <removal> --by <you> --view <view>",
        ],
    ),
    (
        "datum erase",
        &[
            "dna datum erase <datum> --by <you> --view <view>",
            "dna datum erase <datum> --field notes --yes --by <you> --view <view>",
        ],
    ),
    ("alias", &["dna alias list --view <view>"]),
    (
        "alias add",
        &["dna alias add <datum> ada-work --by <you> --view <view>"],
    ),
    (
        "alias change",
        &["dna alias change ada-work ada-home --by <you> --view <view>"],
    ),
    ("alias remove", &["dna alias remove ada-work --by <you> --view <view>"]),
    ("alias show", &["dna alias show ada-work --view <view>"]),
    ("alias list", &["dna alias list --view <view>"]),
    ("list", &["dna list --view <view>", "dna list --all"]),
    (
        "list add",
        &[
            "dna list add groceries --by <you> --view <view>",
            "dna list add 'Things to pack' --alias trip:packing --by <you> --view <view>",
        ],
    ),
    (
        "list show",
        &[
            "dna list show groceries --view <view>",
            "dna list show groceries --field state --without state=done --view <view>",
            "dna list show trips --depth 3 --view <view>",
        ],
    ),
    (
        "list change",
        &[
            "dna list change groceries --add Milk --add Bread --by <you> --view <view>",
            "dna list change groceries --remove Milk --add Eggs --first --by <you> --view <view>",
        ],
    ),
    (
        "list move",
        &[
            "dna list move Milk --from todo --to done --by <you> --view <view>",
            "dna list move Milk --in groceries --before Bread --by <you> --view <view>",
        ],
    ),
    ("list remove", &["dna list remove groceries --by <you> --view <view>"]),
    ("fact", &["dna fact add <thing> age=30 --by <you> --view <view>"]),
    (
        "fact add",
        &[
            "dna fact add <thing> job=nurse city=Rome --by <you> --view <view>",
            "dna fact add <thing> friend=@<datum> --since 2025-03-01 --by <you> --view <view>",
            "dna fact add <thing> summary='Fly at 10' --derived-from <fact> --by <you> --view <view>",
        ],
    ),
    (
        "fact change",
        &[
            "dna fact change <thing> job=doctor --by <you> --view <view>",
            "dna fact change <fact> 'allergic to all nuts' --by <you> --view <view>",
        ],
    ),
    (
        "fact correct",
        &[
            "dna fact correct <thing> job=doctor --by <you> --view <view>",
            "dna fact correct <fact> '=a=b' --by <you> --view <view>",
        ],
    ),
    (
        "fact remove",
        &[
            "dna fact remove <thing> job --by <you> --view <view>",
            "dna fact remove <fact> --by <you> --view <view>",
        ],
    ),
    (
        "fact show",
        &[
            "dna fact show <thing> --view <view>",
            "dna fact show <thing> age --history --view <view>",
        ],
    ),
    (
        "log",
        &[
            "dna log --view <view>",
            "dna log <thing> --since 2026-12-01 --view <view>",
            "dna log --follow --view <view>",
        ],
    ),
    (
        "gui",
        &["dna gui", "dna gui <datum> --view <view>", "dna gui --no-browser"],
    ),
    ("request", &[r#"dna request '{"do":"about"}'"#]),
    ("mcp", &["dna mcp --by <your-identity> --view <view>"]),
    ("service", &["dna service"]),
    ("service start", &["dna service start"]),
    ("service stop", &["dna service stop", "dna service stop --now"]),
    ("update", &["dna update"]),
    (
        "docs",
        &["dna docs", "dna docs concepts/datum", "dna docs --find <words>"],
    ),
];

/// The commands with their examples after their help, which is the same whatever the environment holds (teach#R925).
pub fn shown(command: Command) -> Command {
    let mut command = without_environment(command);
    for (path, examples) in EXAMPLES {
        let words: Vec<_> = path.split(' ').collect();
        command = with(command, &words, examples);
    }
    command
}

fn without_environment(command: Command) -> Command {
    command
        .mut_args(|arg| arg.hide_env_values(true))
        .mut_subcommands(without_environment)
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
                    .replace("<view>", "notebook")
                    .replace("<file>", "copy.dna")
                    .replace("<fact>", "abc/2")
                    .replace("<datum>", "abc/3")
                    .replace("<removal>", "abc/9")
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
