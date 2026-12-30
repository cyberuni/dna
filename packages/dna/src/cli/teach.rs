//! `dna docs`: how to use this version, answered from the program itself.

use super::{
    run::{Out, Stop, Told},
    steps::{self, Steps, TOPIC, WORDS},
};
use crate::teach::{self, Page};
use serde_json::{json, Value};

/// The words that `--find` was given, as one text or as several.
pub fn words(given: &[String]) -> Vec<&str> {
    given.iter().flat_map(|text| text.split_whitespace()).collect()
}

pub fn docs(topic: Option<&str>, find: &[String], out: &Out<'_>) -> Result<(), Stop> {
    // A next step of `docs` names no store.
    let mut steps = Steps::new(steps::Typed {
        words: &[],
        store: None,
        sent: None,
    });
    let words = words(find);
    let pages = match topic {
        Some(topic) => return page(topic, out),
        None if words.is_empty() => {
            steps.offer(&["docs", TOPIC], None);
            steps.offer(&["docs", "--find", WORDS], None);
            teach::PAGES.iter().collect()
        }
        None => {
            let found = teach::find(&words);
            match found.first() {
                Some(first) => steps.offer(&["docs", first.topic], None),
                None => steps.offer(&["docs"], None),
            }
            found
        }
    };
    let rows: Vec<Value> = pages.iter().map(|page| row(page)).collect();
    if out.is_json() {
        out.json(&json!({ "pages": rows }));
    } else if rows.is_empty() {
        let none = format!("0 pages hold the words {}", words.join(" "));
        out.print(&json!({ "pages": none }), steps.all());
    } else {
        out.print(&json!({ "pages": rows }), steps.all());
    }
    Ok(())
}

fn row(page: &Page) -> Value {
    json!({ "topic": page.topic, "title": page.title, "description": page.description })
}

fn page(topic: &str, out: &Out<'_>) -> Result<(), Stop> {
    let Some(page) = teach::page(topic) else {
        let refused = json!({ "cause": "no-page", "message": format!("no page has the topic {topic:?}") });
        return Err(Stop::offered(refused, Told::Pages(teach::near(topic))));
    };
    if out.is_json() {
        let mut all = row(page);
        all["text"] = page.text.into();
        out.json(&all);
    } else {
        out.text(&format!("# {}\n\n{}\n\n{}", page.title, page.description, page.text));
    }
    Ok(())
}

/// How the build reads the commands of a page, which the test below reads the same way.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../build/pages.rs"]
mod pages;

#[cfg(test)]
mod tests {
    use super::pages;
    use crate::{
        cli::{examples, run::is_understood, Typed},
        teach,
    };
    use clap::{Command, CommandFactory};

    /// Words as a shell reads them. A placeholder is one word, with whatever it holds.
    fn words(line: &str) -> Vec<String> {
        let mut words = vec![];
        let mut word: Option<String> = None;
        let mut quote = None;
        let mut here = 0;
        while here < line.len() {
            let one = line[here..].chars().next().unwrap();
            if let Some(end) = pages::placeholder_end(line, here) {
                word.get_or_insert_default().push_str(&line[here..end]);
                here = end;
                continue;
            }
            here += one.len_utf8();
            match quote {
                Some(open) if one == open => quote = None,
                Some(_) => word.get_or_insert_default().push(one),
                None if one == ' ' => words.extend(word.take()),
                None if matches!(one, '\'' | '"') => {
                    quote = Some(one);
                    word.get_or_insert_default();
                }
                None => word.get_or_insert_default().push(one),
            }
        }
        words.extend(word);
        words
    }

    /// A value of the kind that the placeholder or variable names.
    fn value(word: &str) -> String {
        // A list of them takes one as well.
        let one = word
            .strip_prefix('[')
            .and_then(|one| one.strip_suffix(']'))
            .unwrap_or(word);
        let one = one.strip_suffix("...").unwrap_or(one);
        let Some(start) = one.find('<').filter(|_| one.ends_with('>') || one.contains(">=")) else {
            return match one.starts_with('$') {
                true => "abc/1".into(),
                false => one.into(),
            };
        };
        let kind = &one[start..];
        let value = match kind {
            "<json>" => "{}",
            "<date>" => "2026-01-01",
            "<n>" => "3",
            "<command>" => "datum",
            "<you>" | "<user>" | "<name>" | "<person>" => "Ann",
            "<file>" => "copy.dna",
            "<topic>" => "start",
            "<role>=<datum>" => "member=abc/1",
            "<field>=<value>" => "age=3",
            "<field>=@<datum>" => "age=@abc/1",
            _ => "abc/1",
        };
        format!("{}{value}", &one[..start])
    }

    /// Whether this is the name of a command or a group, and nothing else.
    fn is_name(words: &[String]) -> bool {
        let mut at = Typed::command();
        words[1..].iter().all(|word| match at.find_subcommand(word) {
            Some(next) if !next.is_hide_set() => {
                at = next.clone();
                true
            }
            _ => false,
        })
    }

    /// The commands here that the program does not understand.
    fn wrong(markdown: &str) -> Vec<String> {
        let mut commands = pages::commands(markdown);
        commands.retain(|command| {
            let typed = words(command);
            let filled: Vec<_> = typed.iter().map(|word| value(word)).collect();
            !is_name(&typed) && !is_understood(&filled)
        });
        commands
    }

    #[test]
    fn a_command_that_the_program_does_not_understand_is_found() {
        let text = "`dna datum members <set>` `dna datum state x` `dna datum add 'x' --derived-from` `dna open`";
        assert_eq!(wrong(text).len(), 4, "R929: {:?}", wrong(text));
        let text = "`dna`, `dna mcp`, `dna datum add`, `dna --version`, `dna datum show <datum>`,\n\n\
                    ```sh\ndna datum add 'two words' --derived-from $A\ndna gui \"#/thread/...\"\n```";
        assert!(wrong(text).is_empty(), "R929: {:?}", wrong(text));
    }

    /// The help of `dna`, and of every group and command that help lists, with its path.
    fn helps() -> Vec<(String, String)> {
        fn all(at: &mut Command, path: &str, found: &mut Vec<(String, String)>) {
            found.push((path.to_owned(), at.render_long_help().to_string()));
            for one in at.get_subcommands_mut().filter(|one| !one.is_hide_set()) {
                let path = format!("{path} {}", one.get_name());
                all(one, &path, found);
            }
        }
        let mut dna = examples::shown(Typed::command());
        dna.build();
        let mut found = vec![];
        all(&mut dna, "dna", &mut found);
        found
    }

    #[test]
    fn every_command_in_the_pages_and_the_help_is_understood() {
        let topics: Vec<_> = teach::PAGES.iter().map(|page| page.topic).collect();
        let (mut all, mut found) = (0, vec![]);
        for (path, help) in helps() {
            all += pages::commands(&help).len();
            found.extend(wrong(&help).into_iter().map(|command| format!("{path}: {command}")));
            found.extend(pages::unknown_topics(&path, &help, &topics));
        }
        assert!(all > 15, "R929: only {all} commands were read in the help");
        for page in teach::PAGES {
            all += pages::commands(page.text).len();
            let here = wrong(page.text).into_iter();
            found.extend(here.map(|command| format!("{}: {command}", page.topic)));
        }
        assert!(all > 150, "R929: only {all} commands were read");
        assert!(found.is_empty(), "R929:\n{}", found.join("\n"));
    }

    #[test]
    fn a_help_is_short_enough_to_read() {
        let helps = helps();
        assert!(helps.len() > 40, "{}", helps.len());
        for (path, help) in helps {
            let long = help.chars().count();
            assert!(long <= 4000, "R925: {path}: {long}");
        }
    }
}
