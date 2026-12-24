//! The model. It depends on nothing else in this crate.

pub mod vocabulary;

/// A datum's identity inside one store. The order of the two kinds matters: every word was there before the first datum
/// that a store mints, so identities compare in recorded order (K25).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Id {
    /// A word of the starting vocabulary, the same in every store.
    Word(Word),
    /// The number that the store gave. It begins at 1, only goes up, and is never reused.
    Minted(u64),
}

/// One word of the starting vocabulary. Only the vocabulary makes these, so no number that comes from outside becomes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Word(u16);

impl Word {
    /// For the adapter that writes identities to a file.
    pub fn number(self) -> u16 {
        self.0
    }
}

impl Id {
    /// Stands for no datum. It is after every word and before everything that a store records.
    pub const BEFORE_MINTED: Id = Id::Minted(0);
    pub const FIRST_MINTED: Id = Id::Minted(1);
    /// Stands for no datum. It is after everything that a store records.
    pub const AFTER_ALL: Id = Id::Minted(u64::MAX);

    pub fn is_vocabulary(self) -> bool {
        matches!(self, Id::Word(_))
    }

    /// The identity that a store mints this many after it. The first one comes right after the words.
    pub fn later(self, by: usize) -> Id {
        match self {
            Id::Word(_) => Id::Minted(by as u64),
            Id::Minted(number) => Id::Minted(number.saturating_add(by as u64)),
        }
    }

    /// Every identity that a store mints from this one on, up to `end` and without it.
    pub fn until(self, end: Id) -> impl Iterator<Item = Id> {
        let number = |id| match id {
            Id::Word(_) => 1,
            Id::Minted(number) => number,
        };
        (number(self)..number(end)).map(Id::Minted)
    }
}

/// One number for both kinds, because a question can look up very many identities.
impl std::hash::Hash for Id {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write_u64(match self {
            Id::Word(word) => !u64::from(word.0),
            Id::Minted(number) => *number,
        });
    }
}

/// For a message about the store itself. Actors see the mark of the store too.
impl std::fmt::Display for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Id::Word(_) => f.write_str(vocabulary::named_as(*self)),
            Id::Minted(number) => number.fmt(f),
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

    pub fn is_correction(&self) -> bool {
        self.links
            .iter()
            .any(|link| link.role == vocabulary::REPLACES || link.role == vocabulary::WITHDRAWS)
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_comes_before_everything_that_a_store_mints() {
        for (word, name) in vocabulary::ALL {
            assert!(word.is_vocabulary(), "{name}");
            for minted in [Id::BEFORE_MINTED, Id::FIRST_MINTED, Id::Minted(60), Id::AFTER_ALL] {
                assert!(*word < minted, "{name} and {minted:?}");
            }
        }
    }

    #[test]
    fn identities_go_on_from_one_to_the_next() {
        assert_eq!(vocabulary::SUBJECT.later(1), Id::FIRST_MINTED);
        assert_eq!(Id::BEFORE_MINTED.later(1), Id::FIRST_MINTED);
        assert_eq!(Id::AFTER_ALL.later(1), Id::AFTER_ALL);
        let run: Vec<_> = Id::FIRST_MINTED.until(Id::Minted(4)).collect();
        assert_eq!(run, [Id::Minted(1), Id::Minted(2), Id::Minted(3)]);
    }
}
