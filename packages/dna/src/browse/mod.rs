//! The dashboard: a page that asks what everyone else can ask. It is part of the program, so it needs no network.

pub struct File {
    pub kind: &'static str,
    pub text: &'static str,
}

const HTML: &str = "text/html; charset=utf-8";
const CSS: &str = "text/css; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";
const SVG: &str = "image/svg+xml";

/// What someone without a session sees. It shows nothing of the store.
pub const CLOSED: File = File {
    kind: HTML,
    text: include_str!("closed.html"),
};

macro_rules! scripts {
    ($($name:literal)*) => {
        &[$((concat!("/", $name), File { kind: JS, text: include_str!($name) })),*]
    };
}

const PAGE: File = File {
    kind: HTML,
    text: include_str!("page.html"),
};
const STYLE: File = File {
    kind: CSS,
    text: include_str!("page.css"),
};
const ICON: File = File {
    kind: SVG,
    text: include_str!("icon.svg"),
};
const SCRIPTS: &[(&str, File)] = scripts! {
    "address.js" "ask.js" "changes.js" "datum.js" "inbox.js" "instance.js" "marks.js" "moments.js" "page.js" "person.js" "settings.js" "show.js" "thread.js" "threads.js" "waits.js"
};

pub fn file(path: &str) -> Option<&'static File> {
    match path {
        "/" => Some(&PAGE),
        "/page.css" => Some(&STYLE),
        "/icon.svg" => Some(&ICON),
        _ => SCRIPTS.iter().find(|(known, _)| *known == path).map(|(_, file)| file),
    }
}
