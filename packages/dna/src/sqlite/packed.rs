//! A datum's connections, packed into its own row. A datum never changes, so they never move.

use super::stored::{restored, stored};
use crate::datum::Link;

pub fn pack(links: &[Link]) -> Vec<u8> {
    let mut packed = Vec::with_capacity(links.len() * 6);
    for id in links.iter().flat_map(|link| [link.role, link.to]) {
        // The lowest bit is the sign, so that a small number stays short on either side of 0.
        let number = stored(id);
        let mut number = (number.unsigned_abs() << 1) | u64::from(number < 0);
        while number >= 0x80 {
            packed.push(number as u8 | 0x80);
            number >>= 7;
        }
        packed.push(number as u8);
    }
    packed
}

/// `None` when the bytes are not what `pack` writes.
pub fn unpack(packed: &[u8]) -> Option<Vec<Link>> {
    let (mut numbers, mut number, mut shift) = (vec![], 0u64, 0u32);
    for byte in packed {
        number |= u64::from(byte & 0x7f).checked_shl(shift)?;
        shift += 7;
        if byte & 0x80 == 0 {
            let size = i64::try_from(number >> 1).ok()?;
            numbers.push(restored(if number & 1 == 1 { -size } else { size })?);
            (number, shift) = (0, 0);
        }
    }
    let whole = shift == 0 && numbers.len() % 2 == 0;
    whole.then(|| {
        numbers
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| Link {
                role: pair[0],
                to: pair[1],
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::datum::{vocabulary as v, Id};
    use proptest::prelude::*;

    fn any_id() -> impl Strategy<Value = Id> {
        let word = (0..v::ALL.len()).prop_map(|at| v::ALL[at].0);
        prop_oneof![
            word,
            (1..=i64::MAX as u64).prop_map(|number| Id::minted(number).unwrap())
        ]
    }

    proptest! {
        #[test]
        fn what_is_packed_is_unpacked(links in prop::collection::vec((any_id(), any_id()), 0..20)) {
            let links: Vec<_> = links.into_iter().map(|(role, to)| Link { role, to }).collect();
            prop_assert_eq!(unpack(&pack(&links)), Some(links));
        }
    }

    #[test]
    fn half_a_number_is_not_read() {
        assert_eq!((unpack(&[0x80]), unpack(&[2])), (None, None));
    }

    #[test]
    fn a_number_that_no_datum_has_is_not_read() {
        // 0, and a word that this DNA does not know.
        assert_eq!((unpack(&[2, 0]), unpack(&[2, 5 << 1 | 1])), (None, None));
    }
}
