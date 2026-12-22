//! The dashboard: a page that asks what everyone else can ask. It is part of the program, so it needs no network.

pub struct File {
    pub kind: &'static str,
    pub text: &'static str,
}

const HTML: &str = "text/html; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";

/// What someone without a session sees. It shows nothing of the store.
pub const CLOSED: File = File {
    kind: HTML,
    text: include_str!("closed.html"),
};

const FILES: &[(&str, File)] = &[
    (
        "/",
        File {
            kind: HTML,
            text: include_str!("page.html"),
        },
    ),
    (
        "/page.css",
        File {
            kind: CSS,
            text: include_str!("page.css"),
        },
    ),
    (
        "/page.js",
        File {
            kind: JS,
            text: include_str!("page.js"),
        },
    ),
];

pub fn file(path: &str) -> Option<&'static File> {
    FILES.iter().find(|(known, _)| *known == path).map(|(_, file)| file)
}
