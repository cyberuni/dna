//! Names that DNA gave up. Each one is refused, and the refusal says the new name (D144).

use crate::datum::vocabulary as v;

/// What a part of a request is called now. A list of `voices` has one name in a new view and another in a question.
pub fn part(old: &str, of_new_view: bool) -> Option<&'static str> {
    Some(match old {
        "instances" => "views",
        "set-up" => "new-view",
        "handle" => "alias",
        "voices" if of_new_view => "include",
        "voices" => "only",
        "instance" => "view",
        "voice" => "includes",
        _ => return None,
    })
}

/// What a word of the starting vocabulary is called now, by a name that it had before its names got a prefix, and `_` in
/// place of a space.
pub fn word(old: &str) -> Option<&'static str> {
    let old = match old {
        "instance" => "view",
        "voice" => "includes",
        "recorded in view" => "recorded_in",
        old => old,
    };
    Some(v::named_as(
        v::plainly(old).or_else(|| v::plainly(&old.replace([' ', '-'], "_")))?,
    ))
}

/// What a role is called now.
pub fn role(old: &str) -> Option<&'static str> {
    word(old)
        .filter(|_| v::plainly(old).is_none())
        .map(|new| new.trim_start_matches("dna:"))
}

/// What a command or an option is called now. `words` is all that was typed, because `--voice` has one name on a new view
/// and another on a question, and there `every` has a flag of its own.
pub fn typed(old: &str, words: &[String]) -> Option<&'static str> {
    Some(match old {
        "instance" => "view",
        "set-up" => "add",
        "--include-all" => "--all",
        "add-voice" => "change",
        "--handle" => "--alias",
        "--instance" | "-i" => "--view",
        "--voice"
            if words.windows(2).any(|two| {
                ["add", "new", "set-up"].iter().any(|verb| two == ["view", verb]) || two == ["view", "change"]
            }) =>
        {
            "--include"
        }
        "--voice" if every_voice(words) => "--all",
        "--voice" => "--only",
        _ => return None,
    })
}

fn every_voice(words: &[String]) -> bool {
    words.iter().any(|word| word == "--voice=every") || words.windows(2).any(|two| two == ["--voice", "every"])
}

/// What a tool for agents is called now.
pub fn tool(old: &str) -> Option<&'static str> {
    match old {
        "dna_instances" => Some("dna_views"),
        "dna_set_up" => Some("dna_new_view"),
        "dna_handle" => Some("dna_alias"),
        _ => None,
    }
}

/// Why a request was not understood, which first says the new name when the part that is named has an old one.
pub fn told(why: String) -> String {
    let named = ["unknown field `", "unknown variant `"]
        .iter()
        .find_map(|start| why.strip_prefix(start)?.split_once('`'));
    // The parts that a new view expects are told after the name that it does not know.
    match named.and_then(|(old, expected)| Some((old, part(old, expected.contains("`include`"))?))) {
        Some((old, new)) => format!("`{old}` is now `{new}`: {why}"),
        None => why,
    }
}
