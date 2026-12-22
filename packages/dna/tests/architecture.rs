//! D18: folders are named for what DNA does, and imports point inward only.

use std::{fs, path::Path};

/// Each folder, and what it may use from the rest of the crate.
const MAY_USE: &[(&str, &[&str])] = &[
    ("api", &["datum", "ask", "capture", "follow", "forget", "store"]),
    ("datum", &[]),
    ("browse", &[]),
    ("service", &["api", "browse", "sqlite", "store"]),
    ("agents", &["service"]),
    ("cli", &["agents", "service"]),
    ("ask", &["datum"]),
    ("capture", &["datum", "ask"]),
    ("follow", &["datum"]),
    ("forget", &["datum", "ask", "capture"]),
    ("memory", &["datum", "ask", "capture", "follow", "forget", "store"]),
    ("sqlite", &["datum", "ask", "capture", "follow", "forget", "store"]),
];

/// The first name after each `crate::`, also inside `crate::{one::A, two::{B, C}}`.
fn uses(source: &str) -> Vec<String> {
    let name = |text: &str| {
        text.trim_start()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect::<String>()
    };
    let mut found = vec![];
    for (at, start) in source.match_indices("crate::") {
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

fn forbidden(folder: &str, source: &str) -> Vec<String> {
    let allowed = MAY_USE
        .iter()
        .find(|(name, _)| *name == folder)
        .map(|(_, allowed)| *allowed);
    let Some(allowed) = allowed else {
        return vec![];
    };
    uses(source)
        .into_iter()
        .filter(|used| used != folder && !allowed.contains(&used.as_str()))
        .collect()
}

fn check(folder: &str, path: &Path, wrong: &mut Vec<String>) {
    for entry in fs::read_dir(path).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            check(folder, &path, wrong);
        } else {
            let source = fs::read_to_string(&path).unwrap();
            wrong.extend(
                forbidden(folder, &source)
                    .iter()
                    .map(|used| format!("{} uses {used}", path.display())),
            );
            if source.contains("rusqlite") && folder != "sqlite" {
                wrong.push(format!("{} uses the database", path.display()));
            }
        }
    }
}

#[test]
fn imports_point_inward() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut wrong = vec![];
    for (folder, _) in MAY_USE {
        let path = source.join(folder);
        if path.exists() {
            check(folder, &path, &mut wrong);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn an_import_that_points_outward_is_caught() {
    assert_eq!(forbidden("datum", "use crate::ask::Question;"), ["ask"]);
    assert_eq!(forbidden("ask", "use crate::sqlite::File;"), ["sqlite"]);
    assert_eq!(
        forbidden("ask", "use crate::{\n    datum::{Id, Link},\n    memory::Memory,\n};"),
        ["memory"]
    );
    assert!(forbidden("ask", "use crate::{datum::{Id, Link}};").is_empty());
}
