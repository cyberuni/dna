//! What a check of a store finds. It names what is wrong, and repairs nothing.

use crate::datum::Id;

pub const MOST_PROBLEMS: usize = 100;

/// Something that is wrong. Each `{}` stands for the next of the datums it is about.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub what: String,
    pub about: Vec<Id>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Checked {
    /// How many datums were looked at, without the starting vocabulary and the recordings.
    pub datums: u64,
    pub problems: Vec<Problem>,
    /// There may be more than `problems` names.
    pub more: bool,
}

impl Checked {
    pub fn is_whole(&self) -> bool {
        self.problems.is_empty()
    }

    pub fn note(&mut self, what: impl Into<String>, about: &[Id]) {
        if self.problems.len() == MOST_PROBLEMS {
            self.more = true;
            return;
        }
        self.problems.push(Problem {
            what: what.into(),
            about: about.into(),
        });
    }
}
