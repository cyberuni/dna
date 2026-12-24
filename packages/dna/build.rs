//! Builds the pages of the website and the instructions for an agent into the program (D126). When one of them cannot
//! be built in, no program is built (R930).

#[path = "build/pages.rs"]
mod pages;

use std::{env, fmt::Write, fs, path::PathBuf};

fn main() {
    let program = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let site = program.join("../../apps/web");
    let content = site.join("src/content/docs");
    let public = site.join("public");
    let parts = ["src/agents/rules.md", "src/agents/skill.md"].map(|part| program.join(part));
    for watched in [&content, &public, &program.join("build/pages.rs")]
        .into_iter()
        .chain(&parts)
    {
        println!("cargo::rerun-if-changed={}", watched.display());
    }

    let (held, mut wrong) = match pages::pages(&content, &public) {
        Ok(held) => (held, vec![]),
        Err(wrong) => (vec![], wrong),
    };
    let mut instructions = vec![];
    for part in &parts {
        match fs::read_to_string(part) {
            Ok(text) => instructions.push(text.trim().to_owned()),
            Err(error) => wrong.push(format!("{}: {error}", part.display())),
        }
    }
    let instructions = instructions.join("\n\n");
    wrong.extend(pages::too_long(&instructions));
    // With a page that was not read, every topic would look unknown.
    if wrong.is_empty() {
        let topics: Vec<_> = held.iter().map(|page| page.topic.as_str()).collect();
        for page in &held {
            wrong.extend(pages::unknown_topics(&page.topic, &page.text, &topics));
        }
        wrong.extend(pages::unknown_topics("the instructions", &instructions, &topics));
    }
    if !wrong.is_empty() {
        for why in &wrong {
            println!("cargo::error={why}");
        }
        return;
    }

    let mut code = String::from("pub const PAGES: &[Page] = &[\n");
    for page in &held {
        let _ = writeln!(
            code,
            "    Page {{ topic: {:?}, title: {:?}, description: {:?}, text: {:?} }},",
            page.topic, page.title, page.description, page.text
        );
    }
    let _ = writeln!(code, "];\npub const INSTRUCTIONS: &str = {instructions:?};");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default()).join("teach.rs");
    if let Err(error) = fs::write(&out, code) {
        println!("cargo::error={}: {error}", out.display());
    }
}
