//! The commands that are offered next. Each one names the store that was named, and is understood as it stands.

/// What was typed, from which the next commands are made.
#[derive(Clone, Copy)]
pub struct Typed<'a> {
    /// The words after the name of the program.
    pub words: &'a [String],
    pub store: Option<&'a str>,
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

    /// A command on another store.
    pub fn offer_in(&mut self, store: &str, words: &[&str]) {
        let line = Self::line(Some(store), words, None);
        self.add(line);
    }

    /// The command that was typed, going on from a place.
    pub fn go_on(&mut self, flag: &str, from: &str) {
        let mut words = without(self.typed.words, flag);
        words.extend([flag.to_owned(), from.to_owned()]);
        self.again(&words);
    }

    /// The command that was typed, showing more, for a list that cannot go on from a place.
    pub fn larger(&mut self, shown: usize) {
        let mut words = without(self.typed.words, "--most");
        words.extend(["--most".to_owned(), (shown * 2).max(100).to_string()]);
        self.again(&words);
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

/// A word as a shell takes it. A placeholder, such as `<you>`, stays as it is written, to be replaced.
fn quoted(word: &str) -> String {
    let is_placeholder = word.starts_with('<') && word.ends_with('>') && !word.contains(' ');
    let is_bare = !word.is_empty()
        && word
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || "_-./:=@,+".contains(one));
    match is_bare || is_placeholder {
        true => word.into(),
        false => format!("'{}'", word.replace('\'', "'\\''")),
    }
}
