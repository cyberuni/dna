//! Names that DNA gave up. Each one is refused, and the refusal says the new name (D144).

/// What a part of a request is called now.
fn part(old: &str) -> Option<&'static str> {
    Some(match old {
        "instances" => "views",
        "set-up" => "new-view",
        _ => return word(old).or_else(|| (old == "voices").then_some("viewpoints")),
    })
}

/// What a word of the starting vocabulary is called now.
pub fn word(old: &str) -> Option<&'static str> {
    match old {
        "instance" => Some("view"),
        "voice" => Some("viewpoint"),
        _ => None,
    }
}

/// Whether a word of the starting vocabulary has this name since a rename. A store from before it may hold a handle that a
/// person gave with that text.
pub fn is_new_word(text: &str) -> bool {
    matches!(text, "view" | "viewpoint")
}

/// What a command or an option is called now.
pub fn typed(old: &str) -> Option<&'static str> {
    Some(match old {
        "instance" => "view",
        "set-up" => "new",
        "add-voice" => "add-viewpoint",
        "--instance" | "-i" => "--view",
        "--voice" => "--viewpoint",
        _ => return None,
    })
}

/// What a tool for agents is called now.
pub fn tool(old: &str) -> Option<&'static str> {
    match old {
        "dna_instances" => Some("dna_views"),
        "dna_set_up" => Some("dna_new_view"),
        _ => None,
    }
}

/// Why a request was not understood, which first says the new name when the part that is named has an old one.
pub fn told(why: String) -> String {
    let named = ["unknown field `", "unknown variant `"]
        .iter()
        .find_map(|start| why.strip_prefix(start)?.split_once('`'));
    match named.and_then(|(old, _)| Some((old, part(old)?))) {
        Some((old, new)) => format!("`{old}` is now `{new}`: {why}"),
        None => why,
    }
}
