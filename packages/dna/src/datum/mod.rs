//! The model. It depends on nothing else in this crate.

pub mod vocabulary;

/// A datum's identity inside one store: a number that only goes up and is never reused.
/// Because it only goes up, it is also the recorded order (K25).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub u64);

/// The first number a store mints. Everything below it is the starting vocabulary, the same in every store.
pub const FIRST_MINTED: u64 = 1000;

impl Id {
    pub fn is_vocabulary(self) -> bool {
        self.0 < FIRST_MINTED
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
