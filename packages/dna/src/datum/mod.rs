//! The model. It depends on nothing else in this crate.

pub mod described;
pub mod vocabulary;

/// A datum's identity inside one store: a word of the starting vocabulary, or a number that the store minted. `kind`
/// tells which. The order of the two kinds matters: every word was there before the first datum that a store mints, so
/// identities compare in recorded order (K25).
///
/// The sign keeps the kinds apart: words are below 0. It is one number and not an enum, because a question can look up very
/// many identities, and an enum takes twice the memory (D117). Only this module knows the number.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(i64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A word of the starting vocabulary, the same in every store.
    Word(Word),
    /// The number that the store gave. It begins at 1, only goes up, and is never reused.
    Minted(u64),
}

/// One word of the starting vocabulary. Only the vocabulary makes these, so no number that comes from outside becomes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Word(u16);

impl Word {
    /// For the adapter that writes identities to a file.
    pub fn number(self) -> u16 {
        self.0
    }
}

impl Id {
    /// Stands for no datum. It is after every word and before everything that a store records.
    pub const BEFORE_MINTED: Id = Id(0);
    pub const FIRST_MINTED: Id = Id(1);
    /// Stands for no datum. It is after everything that a store records.
    pub const AFTER_ALL: Id = Id(i64::MAX);

    /// Among each other, words keep the order of their numbers.
    const fn word(number: u16) -> Id {
        Id(i64::MIN + number as i64)
    }

    /// The identity with this number. It is never a word. `None` when no store ever gives this number.
    pub fn minted(number: u64) -> Option<Id> {
        i64::try_from(number).ok().filter(|number| *number > 0).map(Id)
    }

    pub fn kind(self) -> Kind {
        if self.is_vocabulary() {
            Kind::Word(Word((self.0 - i64::MIN) as u16))
        } else {
            Kind::Minted(self.0 as u64)
        }
    }

    pub fn is_vocabulary(self) -> bool {
        self.0 < 0
    }

    /// The identity that a store mints this many after it. The first one comes right after the words.
    pub fn later(self, by: usize) -> Id {
        Id(self.0.max(0).saturating_add_unsigned(by as u64))
    }

    /// The one before it, which can be no datum of a store.
    pub fn earlier(self) -> Id {
        Id((self.0 - 1).max(0))
    }

    /// Every identity that a store mints from this one on, up to `end` and without it.
    pub fn until(self, end: Id) -> impl Iterator<Item = Id> {
        (self.0.max(1)..end.0).map(Id)
    }
}

impl std::fmt::Debug for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.kind().fmt(f)
    }
}

/// For a message about the store itself. Actors see the mark of the store too.
impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind() {
            Kind::Word(_) => f.write_str(vocabulary::named_as(*self)),
            Kind::Minted(number) => number.fmt(f),
        }
    }
}

/// What a datum says by itself (K17). A datum with empty text is not a datum with no content.
#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Text(String),
    Whole(i64),
    Fraction(f64),
    Truth(bool),
}

impl From<&str> for Content {
    fn from(text: &str) -> Self {
        Content::Text(text.to_owned())
    }
}

impl From<i64> for Content {
    fn from(number: i64) -> Self {
        Content::Whole(number)
    }
}

impl From<f64> for Content {
    fn from(number: f64) -> Self {
        Content::Fraction(number)
    }
}

impl From<bool> for Content {
    fn from(truth: bool) -> Self {
        Content::Truth(truth)
    }
}

/// One connection: the datum `to`, in the role `role`. A role is a datum too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Link<T = Id> {
    pub role: T,
    pub to: T,
}

/// What is left of a datum's content.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    Held(Option<Content>),
    /// Erased is never the same as empty.
    Erased,
    /// Dropped to keep less history. What it connected is kept, so its replacement still reads right.
    Dropped,
}

/// An identity, some content, and the datums it connects, each in a named role. It never changes.
#[derive(Clone, Debug, PartialEq)]
pub struct Datum {
    pub id: Id,
    pub body: Body,
    pub links: Vec<Link>,
}

impl Datum {
    pub fn content(&self) -> Option<&Content> {
        match &self.body {
            Body::Held(content) => content.as_ref(),
            Body::Erased | Body::Dropped => None,
        }
    }

    pub fn is_erased(&self) -> bool {
        self.body == Body::Erased
    }

    pub fn is_dropped(&self) -> bool {
        self.body == Body::Dropped
    }

    /// Its content was erased or dropped.
    pub fn is_gone(&self) -> bool {
        self.is_erased() || self.is_dropped()
    }

    pub fn is_correction(&self) -> bool {
        self.links
            .iter()
            .any(|link| link.role == vocabulary::REPLACES || link.role == vocabulary::WITHDRAWS)
    }

    /// It says of others that they hold no longer from a time on.
    pub fn is_removal(&self) -> bool {
        self.one(vocabulary::REMOVES).is_some()
    }

    /// Every datum connected in this role, in the order they were captured.
    pub fn all(&self, role: Id) -> impl Iterator<Item = Id> + '_ {
        self.links
            .iter()
            .filter(move |link| link.role == role)
            .map(|link| link.to)
    }

    pub fn one(&self, role: Id) -> Option<Id> {
        self.all(role).next()
    }

    /// Whether it connects this datum in this role, or in any when none is given.
    pub fn connects(&self, role: Option<Id>, to: Id) -> bool {
        self.links
            .iter()
            .any(|link| link.to == to && role.is_none_or(|role| role == link.role))
    }

    /// A fact gives one field of a thing. This is a way of using a datum, not a kind of datum.
    pub fn is_fact(&self) -> bool {
        self.one(vocabulary::SUBJECT).is_some() && self.one(vocabulary::FIELD).is_some()
    }
}

/// Who recorded a datum, when, from where and why. It is a datum itself, read here in one go.
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub id: Id,
    /// Author time, in microseconds since 1970. The store assigns it, and it always increases.
    pub at: i64,
    pub by: Id,
    pub from: Option<Id>,
    pub why: Option<Id>,
    /// The view in which it was recorded (D180). What an older DNA recorded names none.
    pub view: Option<Id>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_comes_before_everything_that_a_store_mints() {
        for (word, name) in vocabulary::ALL {
            assert!(word.is_vocabulary(), "{name}");
            for minted in [Id::BEFORE_MINTED, Id::FIRST_MINTED, Id(60), Id::AFTER_ALL] {
                assert!(*word < minted, "{name} and {minted:?}");
            }
        }
    }

    #[test]
    fn words_keep_the_order_of_their_numbers() {
        assert!(vocabulary::ALL.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }

    #[test]
    fn no_number_makes_a_word() {
        let word = |number: u16| Id::word(number).0 as u64;
        for number in [0, word(1), word(u16::MAX), u64::MAX, i64::MAX as u64 + 1] {
            assert_eq!(Id::minted(number), None, "{number}");
        }
        assert_eq!(Id::minted(1), Some(Id::FIRST_MINTED));
        assert_eq!(Id::minted(1).map(Id::kind), Some(Kind::Minted(1)));
    }

    #[test]
    fn identities_go_on_from_one_to_the_next() {
        assert_eq!(vocabulary::SUBJECT.later(1), Id::FIRST_MINTED);
        assert_eq!(Id::BEFORE_MINTED.later(1), Id::FIRST_MINTED);
        assert_eq!(Id::AFTER_ALL.later(1), Id::AFTER_ALL);
        let run: Vec<_> = Id::FIRST_MINTED.until(Id(4)).collect();
        assert_eq!(run, [Id(1), Id(2), Id(3)]);
    }
}
