//! A datum's connections, packed into its own row. A datum never changes, so they never move.

use crate::datum::{Id, Link};

pub fn pack(links: &[Link]) -> Vec<u8> {
    let mut packed = Vec::with_capacity(links.len() * 6);
    for mut number in links.iter().flat_map(|link| [link.role.0, link.to.0]) {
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
            numbers.push(Id(number));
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
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn what_is_packed_is_unpacked(links in prop::collection::vec((any::<u64>(), any::<u64>()), 0..20)) {
            let links: Vec<_> = links.into_iter().map(|(role, to)| Link { role: Id(role), to: Id(to) }).collect();
            prop_assert_eq!(unpack(&pack(&links)), Some(links));
        }
    }

    #[test]
    fn half_a_number_is_not_read() {
        assert_eq!((unpack(&[0x80]), unpack(&[1])), (None, None));
    }
}
