//! D18: folders are named for what DNA does, and imports point inward only.

use std::{fs, path::Path};

/// Each folder, and what it may use from the rest of the crate.
const MAY_USE: &[(&str, &[&str])] = &[
    (
        "api",
        &["datum", "ask", "capture", "copy", "derive", "follow", "forget", "store"],
    ),
    ("datum", &[]),
    ("browse", &[]),
    ("service", &["api", "ask", "browse", "copy", "datum", "sqlite", "store"]),
    ("agents", &["service"]),
    ("install", &["service"]),
    ("cli", &["agents", "install", "service", "teach"]),
    ("teach", &[]),
    ("ask", &["datum"]),
    ("capture", &["datum", "ask", "derive"]),
    ("check", &["datum"]),
    ("copy", &["datum", "ask", "capture"]),
    ("derive", &["datum", "ask"]),
    ("follow", &["datum", "ask"]),
    ("forget", &["datum", "ask", "capture"]),
    (
        "memory",
        &["datum", "ask", "capture", "check", "follow", "forget", "store"],
    ),
    (
        "sqlite",
        &["datum", "ask", "capture", "check", "copy", "follow", "forget", "store"],
    ),
];

/// Files that stand beside the folders. The first two put the parts together.
const FILES: &[(&str, &[&str])] = &[
    ("main.rs", &["cli"]),
    ("lib.rs", &[]),
    ("store.rs", &["datum", "ask", "capture", "check", "follow", "forget"]),
];

/// The first name after each `start`, such as `crate::`, also inside `crate::{one::A, two::{B, C}}`.
fn uses(source: &str, start: &str) -> Vec<String> {
    let name = |text: &str| {
        text.trim_start()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>()
    };
    let mut found = vec![];
    for (at, start) in source.match_indices(start) {
        let rest = &source[at + start.len()..];
        let Some(group) = rest.strip_prefix('{') else {
            found.push(name(rest));
            continue;
        };
        let (mut depth, mut from) = (0, 0);
        for (at, c) in group.char_indices() {
            match c {
                '{' => depth += 1,
                '}' if depth > 0 => depth -= 1,
                ',' | '}' if depth == 0 => {
                    found.push(name(&group[from..at]));
                    from = at + 1;
                    if c == '}' {
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    found.retain(|name| !name.is_empty());
    found
}

/// What a file uses and may not. In the first file of a folder, `super` is the whole crate.
fn forbidden(folder: &str, source: &str, is_first: bool) -> Vec<String> {
    let mut used = uses(source, "crate::");
    if is_first {
        // The tests at the end of a file say `super` for the file itself.
        used.extend(uses(source.split("#[cfg(test)]").next().unwrap(), "super::"));
    }
    let known = MAY_USE.iter().chain(FILES).find(|(name, _)| *name == folder);
    let Some((_, allowed)) = known else {
        return vec!["a place that D18 does not know".into()];
    };
    used.retain(|used| used != folder && !allowed.contains(&used.as_str()));
    used
}

fn check(folder: &str, path: &Path, is_first: bool, wrong: &mut Vec<String>) {
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            let inside = entry.unwrap().path();
            let is_first = path.ends_with(Path::new("src").join(folder)) && inside.ends_with("mod.rs");
            check(folder, &inside, is_first, wrong);
        }
        return;
    }
    let source = fs::read_to_string(path).unwrap();
    let found = forbidden(folder, &source, is_first);
    wrong.extend(found.iter().map(|used| format!("{} uses {used}", path.display())));
    // D117: how an identity is a number in a file concerns the adapter alone. The vocabulary checks itself in its tests.
    let numbers = ["numbered(", ".number()"];
    if numbers.iter().any(|used| source.contains(used)) && !["sqlite", "datum"].contains(&folder) {
        wrong.push(format!("{} uses the numbers of the words", path.display()));
    }
    if source.contains("rusqlite") && folder != "sqlite" {
        wrong.push(format!("{} uses the database", path.display()));
    }
}

#[test]
fn imports_point_inward() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut wrong = vec![];
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        check(entry.file_name().to_str().unwrap(), &entry.path(), false, &mut wrong);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_import_that_points_outward_is_caught() {
    assert_eq!(forbidden("datum", "use crate::ask::Question;", false), ["ask"]);
    assert_eq!(forbidden("ask", "use crate::sqlite::File;", false), ["sqlite"]);
    assert_eq!(
        forbidden(
            "ask",
            "use crate::{\n    datum::{Id, Link},\n    memory::Memory,\n};",
            false
        ),
        ["memory"]
    );
    assert!(forbidden("ask", "use crate::{datum::{Id, Link}};", false).is_empty());
    assert_eq!(forbidden("ask", "use super::sqlite::File;", true), ["sqlite"]);
    assert!(forbidden("ask", "use super::state::State;", false).is_empty());
    assert_eq!(forbidden("new", "", false).len(), 1);
}
