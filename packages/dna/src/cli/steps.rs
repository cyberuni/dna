//! The commands that are offered next. Each one names the store that was named, and is understood as it stands.

use serde_json::Value;

/// How an instance is named in a command: by its name, unless that cannot stand on one line.
pub fn called(instance: &Value) -> Option<&str> {
    let name = instance["name"].as_str();
    name.filter(|name| !name.chars().any(char::is_control))
        .or_else(|| instance["id"].as_str())
}

/// What was typed, from which the next commands are made.
/// The placeholders that are offered: somebody, by identity or by a new name, and somebody the store already holds.
///
/// A placeholder is known by being one of these very texts, and not by what it says, because a word that somebody wrote
/// into the store can say the same.
pub static YOU: &str = "<you>";
pub static IDENTITY: &str = "<your-identity>";
pub static DATUM: &str = "<datum>";
pub static TEXT: &str = "<text>";
pub static NAME: &str = "<name>";
pub static TOPIC: &str = "<topic>";
pub static WORDS: &str = "<words>";
pub static VALUE: &str = "<value>";
pub static FILE: &str = "<file>";

fn is_placeholder(word: &str) -> bool {
    let all = [YOU, IDENTITY, DATUM, TEXT, NAME, TOPIC, WORDS, VALUE, FILE];
    all.iter()
        .any(|one| std::ptr::eq(one.as_ptr(), word.as_ptr()) && one.len() == word.len())
}

#[derive(Clone, Copy)]
pub struct Typed<'a> {
    /// The words after the name of the program.
    pub words: &'a [String],
    pub store: Option<&'a str>,
    /// The request that `do` sent, which takes no flags of its own, so the next one is written into it.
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

    fn line(store: Option<&str>, words: &[&str], instance: Option<&str>) -> String {
        let mut line = vec!["dna".to_owned()];
        if let Some(store) = store {
            line.extend(["--store".into(), quoted(store)]);
        }
        line.extend(words.iter().map(|word| quoted(word)));
        if let Some(instance) = instance {
            line.extend(["--instance".into(), quoted(instance)]);
        }
        line.join(" ")
    }

    /// A command, with the instance it is to read in, when it takes one.
    pub fn offer(&mut self, words: &[&str], instance: Option<&str>) {
        if !words.iter().all(|word| can_be_written(word)) {
            return;
        }
        let line = Self::line(self.typed.store, words, instance);
        self.add(line);
    }

    /// A search for a text that names nothing. One that begins like a flag is put after `--`.
    pub fn search(&mut self, words: &str, instance: &str) {
        // A line break ends a word as a space does, and would split the line that offers this.
        let words = &words.replace(char::is_control, " ");
        match words.starts_with('-') {
            true => {
                let mut line = Self::line(self.typed.store, &["datum", "search"], Some(instance));
                line += " -- ";
                line += &quoted(words);
                self.add(line);
            }
            false => self.offer(&["datum", "search", words], Some(instance)),
        }
    }

    /// A command on another store.
    pub fn offer_in(&mut self, store: &str, words: &[&str]) {
        let line = Self::line(Some(store), words, None);
        self.add(line);
    }

    /// The command that was typed, going on from a place.
    pub fn go_on(&mut self, flag: &str, from: &str) {
        if let Some(sent) = self.typed.sent {
            let mut next = sent.clone();
            match flag {
                "--part" => next["part"]["from"] = from.into(),
                _ => next[flag.trim_start_matches('-')] = from.into(),
            }
            return self.send(&next);
        }
        let words = with(self.typed.words, flag, &[flag, from]);
        self.again(&words);
    }

    /// The command that was typed, showing more, for a list that cannot go on from a place.
    pub fn larger(&mut self, shown: usize) {
        let most = (shown * 2).max(100);
        if let Some(sent) = self.typed.sent {
            let mut next = sent.clone();
            next["most"] = most.into();
            return self.send(&next);
        }
        let words = with(self.typed.words, "--most", &["--most", &most.to_string()]);
        self.again(&words);
    }

    /// The command that was typed, with everything of it shown.
    pub fn again_full(&mut self) {
        // It takes no value, so only the flag itself goes.
        let mut words = self.typed.words.to_vec();
        let end = words.iter().position(|word| word == "--").unwrap_or(words.len());
        if !words[..end].iter().any(|word| word == "--full") {
            words.insert(end, "--full".to_owned());
        }
        self.again(&words);
    }

    fn send(&mut self, request: &Value) {
        self.offer(&["do", &request.to_string()], None);
    }

    fn again(&mut self, words: &[String]) {
        if !words.iter().all(|word| can_be_written(word)) {
            return;
        }
        let words: Vec<_> = words.iter().map(|word| quoted(word)).collect();
        let line = format!("dna {}", words.join(" "));
        self.add(line);
    }

    fn add(&mut self, line: String) {
        if !self.all.contains(&line) {
            self.all.push(line);
        }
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

/// A shell has no way to write a line break at the end of a word without breaking the line.
fn can_be_written(word: &str) -> bool {
    !word.ends_with('\n')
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
    let is_bare = !word.is_empty()
        && word
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || "_-./:=@,+".contains(one));
    match is_bare {
        true => word.into(),
        false => format!("'{}'", word.replace('\'', "'\\''")),
    }
}
