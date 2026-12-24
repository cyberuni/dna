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
pub const YOU: &str = "<you>";
pub const IDENTITY: &str = "<your-identity>";
const PLACEHOLDERS: [&str; 10] = [
    YOU, IDENTITY, "<datum>", "<text>", "<name>", "<handle>", "<value>", "<file>", "<topic>", "<words>",
];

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
        let line = Self::line(self.typed.store, words, instance);
        self.add(line);
    }

    /// A search for a text that names nothing. One that begins like a flag is put after `--`.
    pub fn search(&mut self, words: &str, instance: &str) {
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
        let mut words = without(self.typed.words, flag);
        words.extend([flag.to_owned(), from.to_owned()]);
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
        let mut words = without(self.typed.words, "--most");
        words.extend(["--most".to_owned(), most.to_string()]);
        self.again(&words);
    }

    /// The command that was typed, with everything of it shown.
    pub fn again_full(&mut self) {
        let mut words = without(self.typed.words, "--full");
        words.push("--full".to_owned());
        self.again(&words);
    }

    fn send(&mut self, request: &Value) {
        self.offer(&["do", &request.to_string()], None);
    }

    fn again(&mut self, words: &[String]) {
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
    let is_placeholder = PLACEHOLDERS.contains(&word);
    let is_bare = !word.is_empty()
        && word
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || "_-./:=@,+".contains(one));
    match is_bare || is_placeholder {
        true => word.into(),
        false => format!("'{}'", word.replace('\'', "'\\''")),
    }
}
