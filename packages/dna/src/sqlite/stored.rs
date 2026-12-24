//! Identities as numbers in the file. This is the only place that turns one into the other.
//!
//! A word is stored below 0 and a minted identity above it. So the file has room for both without end, and neither can be
//! taken for the other. Among each other, words lie the other way round in the file. Whatever lists words sorts them itself.

use crate::datum::{vocabulary as v, Id};

pub fn stored(id: Id) -> i64 {
    match id {
        Id::Word(word) => -i64::from(word.number()),
        // No store ever gives a number that is too large for the file, so the largest one stands for all of them.
        Id::Minted(number) => i64::try_from(number).unwrap_or(i64::MAX),
    }
}

/// `None` when no datum can have this number.
pub fn restored(number: i64) -> Option<Id> {
    match number {
        0 => None,
        1.. => Some(Id::Minted(number.unsigned_abs())),
        _ => v::numbered(number.unsigned_abs()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identity_is_read_as_it_was_stored() {
        let minted = [1, 60, 1000, i64::MAX as u64].map(Id::Minted);
        for id in v::ALL.iter().map(|(word, _)| *word).chain(minted) {
            assert_eq!(restored(stored(id)), Some(id));
        }
        assert_eq!((stored(v::SUBJECT), stored(Id::FIRST_MINTED)), (-1, 1));
        assert_eq!([0, -5, i64::MIN].map(restored), [None; 3]);
        // Taken as it is, this one would be -1 in the file, which is a word.
        assert_eq!(stored(Id::AFTER_ALL), i64::MAX);
    }
}
