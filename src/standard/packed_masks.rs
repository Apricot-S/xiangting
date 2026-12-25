// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::core::PackedTileMasks;
use super::merge::StateSet;

const TILE_MASK: u64 = (1 << 9) - 1;

// Expand each 5-bit state selection to five 9-bit tile masks.
const SELECT_MASKS: [u64; 32] = {
    let mut masks = [0; 32];
    let mut states = 0;
    while states < masks.len() {
        let mut melds = 0;
        while melds < 5 {
            if states & (1 << melds) != 0 {
                masks[states] |= TILE_MASK << (9 * melds);
            }
            melds += 1;
        }
        states += 1;
    }
    masks
};

#[inline]
pub(super) fn union_tiles(pack: &PackedTileMasks, needed: StateSet) -> u16 {
    // The selection masks discard padding and any bits from the next group.
    let without_pair = u64::from(pack[0]) | (u64::from(pack[1]) << 32);
    let with_pair = (u64::from(pack[1]) >> 16) | (u64::from(pack[2]) << 16);
    let selected = (without_pair & SELECT_MASKS[usize::from(needed & 0b11111)])
        | (with_pair & SELECT_MASKS[usize::from((needed >> 5) & 0b11111)]);

    // Fold the first four masks in pairs, then include the fifth.
    let folded = selected | (selected >> 18);
    let union = folded | (folded >> 9) | (selected >> 36);
    u16::try_from(union & TILE_MASK).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::merge::union_masks;
    use crate::standard::unpack::unpack_tiles;

    #[test]
    fn packed_masks_match_unpacked_union() {
        for bit in 0..96 {
            let mut pack = [0; 3];
            pack[bit / 32] = 1 << (bit % 32);
            let masks = unpack_tiles(&pack);
            for needed in 0..1024 {
                assert_eq!(
                    union_tiles(&pack, needed),
                    union_masks(&masks, needed),
                    "bit={bit}, needed={needed:010b}"
                );
            }
        }
    }
}
