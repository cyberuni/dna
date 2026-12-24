//! Identities as numbers in the file. This is the only place that turns one into the other.
//!
//! A word is stored below 0 and a minted identity above it. So the file has room for both without end, and neither can be
//! taken for the other. Among each other, words lie the other way round in the file. Whatever lists words sorts them itself.

use crate::datum::{vocabulary as v, Id, Kind};

pub fn stored(id: Id) -> i64 {
    match id.kind() {
        Kind::Word(word) => -i64::from(word.number()),
        Kind::Minted(number) => number as i64,
    }
}

/// `None` when no datum can have this number.
pub fn restored(number: i64) -> Option<Id> {
    match number {
        0 => None,
        1.. => Id::minted(number.unsigned_abs()),
        _ => v::numbered(number.unsigned_abs()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identity_is_read_as_it_was_stored() {
        let minted = [1, 60, 1000, i64::MAX as u64].map(|number| Id::minted(number).unwrap());
        for id in v::ALL.iter().map(|(word, _)| *word).chain(minted) {
            assert_eq!(restored(stored(id)), Some(id));
        }
        assert_eq!((stored(v::SUBJECT), stored(Id::FIRST_MINTED)), (-1, 1));
        assert_eq!([0, -5, i64::MIN].map(restored), [None; 3]);
        assert_eq!(stored(Id::AFTER_ALL), i64::MAX);
    }
}
