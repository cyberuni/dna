//! Builds the pages of the website into the program (D126). When one of them cannot be built in, no program is built
//! (R930).

#[path = "build/pages.rs"]
mod pages;

use std::{env, fmt::Write, fs, path::PathBuf};

fn main() {
    let program = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let site = program.join("../../apps/web");
    let content = site.join("src/content/docs");
    let public = site.join("public");
    for watched in [&content, &public, &program.join("build/pages.rs")] {
        println!("cargo::rerun-if-changed={}", watched.display());
    }

    let pages = match pages::build(&content, &public) {
        Ok(pages) => pages,
        Err(told) => {
            for line in told {
                println!("{line}");
            }
            return;
        }
    };

    let mut code = String::from("pub const PAGES: &[Page] = &[\n");
    for page in &pages {
        let _ = writeln!(
            code,
            "    Page {{ topic: {:?}, title: {:?}, description: {:?}, text: {:?} }},",
            page.topic, page.title, page.description, page.text
        );
    }
    code.push_str("];\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default()).join("teach.rs");
    if let Err(error) = fs::write(&out, code) {
        println!("cargo::error={}: {error}", out.display());
    }
}
