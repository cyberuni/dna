//! The commands that are offered next. Each one names the store that was named, and is understood as it stands.

use super::links::MOST_OFFERED;
use serde_json::Value;

/// One word of a command that is offered. A placeholder is borrowed, so that it is still known as one.
pub type Word = std::borrow::Cow<'static, str>;

/// How a view is named in a command: by its name, unless that cannot stand on one line.
pub fn called(view: &Value) -> Option<&str> {
    let name = view["name"].as_str();
    name.filter(|name| !name.chars().any(char::is_control))
        .or_else(|| view["id"].as_str())
}

/// What was typed, from which the next commands are made.
/// The placeholders that are offered: somebody, by identity or by a new name, and somebody the store already holds.
///
/// A placeholder is known by being one of these very texts, and not by what it says, because a word that somebody wrote
/// into the store can say the same.
pub static YOU: &str = "<you>";
pub static IDENTITY: &str = "<your-identity>";
pub static DATUM: &str = "<datum>";
pub static FIELD: &str = "<field>";
pub static ALIAS: &str = "<alias>";
pub static TEXT: &str = "<text>";
pub static NAME: &str = "<name>";
pub static TOPIC: &str = "<topic>";
pub static WORDS: &str = "<words>";
pub static VALUE: &str = "<value>";
pub static FILE: &str = "<file>";
pub static VIEW: &str = "<view>";
pub static ITEM: &str = "<item>";
pub static LIST: &str = "<list>";
pub static POINT: &str = "<point>";

/// Before words that are all taken as they are, also one with a hyphen or a `=`. A command that is offered has it once.
/// It is known by being this very text, as a placeholder is.
pub static REST: &str = "--";

/// A mark before a word that somebody wrote, which no typed word can hold. Such a word is never a flag, also when it says
/// `--all`.
const WRITTEN: char = '\0';

/// A word that somebody wrote, such as a name or a value.
pub fn written(word: &str) -> Word {
    format!("{WRITTEN}{word}").into()
}

/// The word that somebody wrote, when it is one.
pub fn unwritten(word: &str) -> Option<&str> {
    word.strip_prefix(WRITTEN)
}

/// A placeholder among the words of a command that was typed, which are else all quoted. It has the mark that no typed word
/// can hold.
pub fn open(placeholder: &str) -> String {
    format!("{WRITTEN}{placeholder}")
}

fn is_the_text(one: &str, word: &str) -> bool {
    std::ptr::eq(one.as_ptr(), word.as_ptr()) && one.len() == word.len()
}

static PLACEHOLDERS: [&&str; 15] = [
    &YOU, &IDENTITY, &DATUM, &FIELD, &ALIAS, &TEXT, &NAME, &TOPIC, &WORDS, &VALUE, &FILE, &VIEW, &ITEM, &LIST, &POINT,
];

/// Whether a text reads as one of the placeholders. It then stands for nothing that could be looked up.
pub fn reads_open(text: &str) -> bool {
    PLACEHOLDERS.iter().any(|one| **one == text)
}

fn is_placeholder(word: &str) -> bool {
    PLACEHOLDERS.iter().any(|one| is_the_text(one, word))
}

/// The flags of offered commands that take no value, and those that take one.
const SWITCHES: [&str; 14] = [
    "--first",
    "--last",
    "--another",
    "--help",
    "--no-truncate",
    "--reverse",
    "--no-browser",
    "--now",
    "--follow",
    "--corrected-too",
    "--all",
    "--history",
    "--stale",
    "--yes",
];
const VALUED: [&str; 36] = [
    "--add",
    "--after",
    "--alias",
    "--at",
    "--answers",
    "--because",
    "--before",
    "--by",
    "--connect",
    "--cursor",
    "--depth",
    "--description",
    "--derived-from",
    "--exclude",
    "--fact",
    "--field",
    "--find",
    "--format",
    "--from",
    "--in",
    "--include",
    "--meaning",
    "--limit",
    "--most",
    "--name",
    "--of",
    "--only",
    "--recorded-by",
    "--remove",
    "--replaces",
    "--scope",
    "--since",
    "--to",
    "--view",
    "--without",
    "--without-field",
];

/// The view that every erasure is recorded in, and nothing else (store#R1277).
pub const ERASURES: &str = "dna_log:erasures";

#[derive(Clone, Copy)]
pub struct Typed<'a> {
    /// The words after the name of the program.
    pub words: &'a [String],
    pub store: Option<&'a str>,
    /// The request that `request` sent, which takes no flags of its own, so the next one is written into it.
    pub sent: Option<&'a Value>,
}

pub struct Steps<'a> {
    typed: Typed<'a>,
    all: Vec<String>,
}

impl<'a> Steps<'a> {
    pub fn new(typed: Typed<'a>) -> Self {
        Steps { typed, all: vec![] }
    }

    fn line(store: Option<&str>, words: &[&str], view: Option<&str>) -> String {
        // No view is in use, so none is named.
        let view = view.filter(|view| !view.is_empty());
        let mut line = vec!["dna".to_owned()];
        if let Some(store) = store {
            line.extend(["--store".into(), quoted(store)]);
        }
        // A text that begins with a hyphen would be read as a flag. As the value of one it is joined to it, and else it
        // goes after `--`, with every text after it, so that they keep their order.
        let mut after = vec![];
        let mut takes_all = false;
        let mut words = words.iter();
        while let Some(word) = words.next() {
            if is_the_text(REST, word) {
                takes_all = true;
                continue;
            }
            if let Some(word) = word.strip_prefix(WRITTEN) {
                match takes_all || word.starts_with('-') || !after.is_empty() {
                    true => after.push(quoted(word)),
                    false => line.push(quoted(word)),
                }
                continue;
            }
            if VALUED.contains(word) {
                if let Some(value) = words.next() {
                    Self::flag(&mut line, word, value.trim_start_matches(WRITTEN));
                    continue;
                }
            }
            match !SWITCHES.contains(word) && (word.starts_with('-') || !after.is_empty()) {
                true => after.push(quoted(word)),
                false => line.push(quoted(word)),
            }
        }
        if let Some(view) = view {
            Self::flag(&mut line, "--view", view);
        }
        if !after.is_empty() {
            line.push("--".into());
            line.append(&mut after);
        }
        line.join(" ")
    }

    fn flag(line: &mut Vec<String>, flag: &str, value: &str) {
        match value.starts_with('-') {
            true => line.push(format!("{flag}={}", quoted(value))),
            false => line.extend([flag.to_owned(), quoted(value)]),
        }
    }

    /// A command, with the view it is to read in, when it takes one.
    pub fn offer(&mut self, words: &[&str], view: Option<&str>) {
        // Only DNA records in this one, so it would be refused.
        if view == Some(ERASURES) && records(words) {
            return;
        }
        if !words.iter().all(|word| can_be_written(word)) || names_no_field(words) {
            return;
        }
        let line = Self::line(self.typed.store, words, view);
        self.add(line);
    }

    /// The commands that show some datums, for the first few of them.
    pub fn datums(&mut self, ids: &[String], view: Option<&str>) {
        for id in ids.iter().take(MOST_OFFERED) {
            self.offer(&["datum", "show", id], view);
        }
    }

    /// A command whose words are owned.
    pub fn command(&mut self, words: &[Word], view: Option<&str>) {
        let words: Vec<&str> = words.iter().map(Word::as_ref).collect();
        self.offer(&words, view);
    }

    /// A search for a text that names nothing.
    pub fn search(&mut self, words: &str, view: &str, history: bool) {
        // A line break ends a word as a space does, and would split the line that offers this.
        let words = words.replace(char::is_control, " ");
        // A word with a `=` would be read as a fact, and one with a `<` or a `>` as a comparison.
        let mut all = vec!["datum".into(), "search".into()];
        if history {
            all.push("--history".into());
        }
        if words.contains(['=', '<', '>']) {
            all.push(REST.into());
        }
        all.push(written(&words));
        self.command(&all, Some(view));
    }

    /// What sets a variable in the shell, for the commands after it.
    pub fn export(&mut self, name: &str, value: &str) {
        if can_be_written(value) {
            self.add(format!("export {name}={}", quoted(value)));
        }
    }

    /// A command on another store.
    pub fn offer_in(&mut self, store: &str, words: &[&str]) {
        let line = Self::line(Some(store), words, None);
        self.add(line);
    }

    /// The command that was typed, going on from a place.
    pub fn go_on(&mut self, flag: &str, from: &str, view: Option<&str>) {
        if let Some(sent) = self.typed.sent {
            let mut next = sent.clone();
            match flag {
                "--cursor" => next["part"]["from"] = from.into(),
                _ => next[flag.trim_start_matches('-')] = from.into(),
            }
            return self.send(&next);
        }
        let words = with(self.typed.words, flag, &[flag, from]);
        self.again(words, view);
    }

    /// The command that was typed, in the whole store.
    pub fn widened(&mut self, view: Option<&str>) {
        if let Some(sent) = self.typed.sent {
            let mut next = sent.clone();
            next["asked"]["all"] = true.into();
            return self.send(&next);
        }
        self.again(with(self.typed.words, "--all", &["--all"]), view);
    }

    /// The threads that a request asked for, with more of them.
    pub fn larger(&mut self, shown: usize, view: Option<&str>) {
        let most = (shown * 2).max(100);
        if let Some(sent) = self.typed.sent {
            let mut next = sent.clone();
            next["most"] = most.into();
            return self.send(&next);
        }
        let words = with(self.typed.words, "--limit", &["--limit", &most.to_string()]);
        self.again(words, view);
    }

    /// A command that was typed, in a view that nobody named.
    pub fn again_in(&mut self, words: Vec<String>, view: &str) {
        self.again(unconfirmed(&words), Some(view));
    }

    /// The command that was typed, with some of its words written as they were meant.
    pub fn again_with(&mut self, words: Vec<String>, view: Option<&str>) {
        self.again(words, view);
    }

    /// The command that was typed, in another view than the one it named. What erases is offered without `--yes`.
    pub fn again_within(&mut self, words: &[String], view: &str) {
        let words = unconfirmed(&without_in_front(words, "--view"));
        self.again(words, Some(view));
    }

    /// The command that was typed, with an identity in place of a text.
    pub fn again_as(&mut self, words: &[String], text: &str, id: &str) {
        let words = unconfirmed(words).into_iter();
        let words = words.map(|word| if word == text { id.to_owned() } else { word });
        self.again(words.collect(), None);
    }

    /// The command that was typed, in the whole store.
    pub fn again_of_all(&mut self, words: &[String]) {
        self.again(with(words, "--all", &["--all"]), None);
    }

    /// The command that was typed, with every row of each list.
    pub fn again_whole(&mut self, view: Option<&str>) {
        self.again(with(self.typed.words, "--limit", &["--limit", "all"]), view);
    }

    /// The command that was typed, with no text cut.
    pub fn again_uncut(&mut self, view: Option<&str>) {
        if let Some(sent) = self.typed.sent {
            return self.offer(&["request", &sent.to_string(), "--no-truncate"], None);
        }
        let mut words = self.typed.words.to_vec();
        let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
        if !words[..end].iter().any(|word| word == "--no-truncate") {
            words.insert(end, "--no-truncate".to_owned());
        }
        self.again(words, view);
    }

    fn send(&mut self, request: &Value) {
        self.offer(&["request", &request.to_string()], None);
    }

    /// The command that was typed, with the view that it read in, which the environment may have named.
    fn again(&mut self, mut words: Vec<String>, view: Option<&str>) {
        let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
        // Where a placeholder stands, which is not quoted.
        let mut is_open = None;
        if let Some(view) = view.filter(|_| !names_a_view(&words)) {
            match view.starts_with('-') {
                true => words.insert(end, format!("--view={view}")),
                false => drop(words.splice(end..end, ["--view".to_owned(), view.to_owned()])),
            }
            is_open = is_placeholder(view).then_some(end + 1);
        }
        if !words.iter().all(|word| can_be_written(word)) {
            return;
        }
        let words = words
            .iter()
            .enumerate()
            .map(|(at, word)| match word.strip_prefix(WRITTEN) {
                Some(open) => open.to_owned(),
                None if is_open == Some(at) => word.clone(),
                None => quoted(word),
            });
        let words: Vec<_> = words.collect();
        let line = format!("dna {}", words.join(" "));
        self.add(line);
    }

    fn add(&mut self, line: String) {
        if !self.all.contains(&line) {
            self.all.push(line);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    pub fn all(self) -> Vec<String> {
        self.all
    }
}

/// The words with a flag set anew. What follows `--` is no flag, so the flag goes before it.
fn with(words: &[String], flag: &str, set: &[&str]) -> Vec<String> {
    let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
    let mut kept = without(&words[..end], flag);
    kept.extend(set.iter().map(|word| (*word).to_owned()));
    kept.extend_from_slice(&words[end..]);
    kept
}

/// The words without a flag and its value, but for what follows `--`.
pub fn without_in_front(words: &[String], flag: &str) -> Vec<String> {
    let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
    [without(&words[..end], flag), words[end..].to_vec()].concat()
}

/// The words without `--yes`, so that a command that is offered never erases by itself.
fn unconfirmed(words: &[String]) -> Vec<String> {
    let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
    let front = words[..end].iter().filter(|word| *word != "--yes");
    front.chain(&words[end..]).cloned().collect()
}

/// Whether the words of a command name the view, before a `--`.
pub fn names_a_view(words: &[String]) -> bool {
    let mut words = words.iter().take_while(|word| *word != "--");
    words.any(|word| {
        let flag = word.split('=').next().unwrap_or_default();
        ["--view", "--instance"].contains(&flag) || word.starts_with("-i")
    })
}

/// A shell has no way to write a line break at the end of a word without breaking the line.
fn can_be_written(word: &str) -> bool {
    !word.ends_with('\n')
}

/// Whether a command records something in the view in use.
fn records(words: &[&str]) -> bool {
    let verbs = ["add", "change", "correct", "remove", "move", "post"];
    words.first() != Some(&"view") && words.get(1).is_some_and(|verb| verbs.contains(verb))
}

/// Whether a command names a field by an empty text, which is refused.
fn names_no_field(words: &[&str]) -> bool {
    let is_blank = |field: &str| field.trim().is_empty();
    let is_written = |word: &&&str| word.starts_with(WRITTEN);
    match words {
        ["fact", "show" | "remove", _, field, ..] => field.strip_prefix(WRITTEN).is_some_and(is_blank),
        ["fact", "add" | "change" | "correct", _, pairs @ ..] | ["datum", "add", _, pairs @ ..] => {
            let mut pairs = pairs.iter().take_while(is_written);
            pairs.any(|word| {
                let pair = word.trim_start_matches(WRITTEN).split_once('=');
                pair.is_some_and(|(field, _)| !field.is_empty() && is_blank(field))
            })
        }
        _ => false,
    }
}

/// The words without a flag and its value.
fn without(words: &[String], flag: &str) -> Vec<String> {
    let mut kept = vec![];
    let mut words = words.iter();
    let with_value = format!("{flag}=");
    while let Some(word) = words.next() {
        if word == flag {
            words.next();
        } else if !word.starts_with(&with_value) {
            kept.push(word.clone());
        }
    }
    kept
}

/// The words of a line that is offered, after the name of the program, with something in place of each placeholder. `None`
/// for one that is no command of DNA, or that has a placeholder in whose place `fill` has nothing.
pub fn read(line: &str, fill: &dyn Fn(&str) -> Option<String>) -> Option<Vec<String>> {
    let is_open = |word: &str| PLACEHOLDERS.iter().any(|one| word.contains(**one));
    let mut words = vec![];
    let mut rest = line.strip_prefix("dna ")?;
    while !rest.is_empty() {
        let (mut word, mut is_quoted) = (String::new(), false);
        while let Some(one) = rest.chars().next().filter(|one| *one != ' ') {
            rest = &rest[one.len_utf8()..];
            match one {
                '\'' => {
                    let (text, after) = rest.split_once('\'')?;
                    word += text;
                    rest = after;
                    is_quoted = true;
                }
                '\\' => {
                    word.push(rest.chars().next()?);
                    rest = &rest[1..];
                }
                // What `printf` writes has a line break in it.
                '"' => return None,
                one => word.push(one),
            }
        }
        words.push(match is_open(&word) {
            true if is_quoted => return None,
            true => fill(&word)?,
            false => word,
        });
        rest = rest.trim_start_matches(' ');
    }
    Some(words)
}

/// A word as a shell takes it. A placeholder stays as it is written, to be replaced. Nothing else does, because a
/// word can be what somebody else wrote into the store.
fn quoted(word: &str) -> String {
    if is_placeholder(word) {
        return word.into();
    }
    // One line, also of a word with line breaks: `printf` puts them back.
    if word.contains(['\n', '\r']) {
        let escaped = word.replace('\\', "\\\\").replace('\n', "\\n").replace('\r', "\\r");
        return format!("\"$(printf %b {})\"", quoted(&escaped));
    }
    // zsh reads a word that begins with `=` as the name of a command.
    let is_bare = !word.is_empty()
        && !word.starts_with('=')
        && word
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || "_-./:=@,+".contains(one));
    match is_bare {
        true => word.into(),
        false => format!("'{}'", word.replace('\'', "'\\''")),
    }
}
