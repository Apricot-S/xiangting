// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::core::PackedTileMasks;
use super::merge::StateSet;

const TILE_MASK: u64 = (1 << 9) - 1;

// Expand each 5-bit state selection to five 9-bit tile masks.
const SELECT_MASKS: [u64; 32] = [
    0b000000000_000000000_000000000_000000000_000000000, // 00000
    0b000000000_000000000_000000000_000000000_111111111, // 00001
    0b000000000_000000000_000000000_111111111_000000000, // 00010
    0b000000000_000000000_000000000_111111111_111111111, // 00011
    0b000000000_000000000_111111111_000000000_000000000, // 00100
    0b000000000_000000000_111111111_000000000_111111111, // 00101
    0b000000000_000000000_111111111_111111111_000000000, // 00110
    0b000000000_000000000_111111111_111111111_111111111, // 00111
    0b000000000_111111111_000000000_000000000_000000000, // 01000
    0b000000000_111111111_000000000_000000000_111111111, // 01001
    0b000000000_111111111_000000000_111111111_000000000, // 01010
    0b000000000_111111111_000000000_111111111_111111111, // 01011
    0b000000000_111111111_111111111_000000000_000000000, // 01100
    0b000000000_111111111_111111111_000000000_111111111, // 01101
    0b000000000_111111111_111111111_111111111_000000000, // 01110
    0b000000000_111111111_111111111_111111111_111111111, // 01111
    0b111111111_000000000_000000000_000000000_000000000, // 10000
    0b111111111_000000000_000000000_000000000_111111111, // 10001
    0b111111111_000000000_000000000_111111111_000000000, // 10010
    0b111111111_000000000_000000000_111111111_111111111, // 10011
    0b111111111_000000000_111111111_000000000_000000000, // 10100
    0b111111111_000000000_111111111_000000000_111111111, // 10101
    0b111111111_000000000_111111111_111111111_000000000, // 10110
    0b111111111_000000000_111111111_111111111_111111111, // 10111
    0b111111111_111111111_000000000_000000000_000000000, // 11000
    0b111111111_111111111_000000000_000000000_111111111, // 11001
    0b111111111_111111111_000000000_111111111_000000000, // 11010
    0b111111111_111111111_000000000_111111111_111111111, // 11011
    0b111111111_111111111_111111111_000000000_000000000, // 11100
    0b111111111_111111111_111111111_000000000_111111111, // 11101
    0b111111111_111111111_111111111_111111111_000000000, // 11110
    0b111111111_111111111_111111111_111111111_111111111, // 11111
];

#[inline]
pub(super) fn union_tiles(pack: &PackedTileMasks, needed: StateSet) -> u16 {
    // The selection masks discard padding and any bits from the next group.
    let without_pair = u64::from(pack[0]) | (u64::from(pack[1]) << 32);
    let with_pair = (u64::from(pack[1]) >> 16) | (u64::from(pack[2]) << 16);
    let selected = (without_pair & SELECT_MASKS[usize::from(needed & 0b11111)])
        | (with_pair & SELECT_MASKS[usize::from((needed >> 5) & 0b11111)]);

    // A through E are the 9-bit tile masks for 0 through 4 melds.
    // Shifting by two masks combines A with C and B with D in parallel.
    //
    // selected        [  E  ][  D  ][  C  ][  B  ][  A  ]
    // selected >> 18  [  0  ][  0  ][  E  ][  D  ][  C  ]
    // folded          [  E  ][  D  ][ C|E ][ B|D ][ A|C ]
    let folded = selected | (selected >> 18);

    // Only the low 9 bits of each term contribute to the result.
    //
    // folded             [   A|C   ]
    // folded >> 9        [   B|D   ]
    // selected >> 36     [    E    ]
    // union & TILE_MASK  [A|B|C|D|E]
    let union = folded | (folded >> 9) | (selected >> 36);
    u16::try_from(union & TILE_MASK).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::unpacked_masks::{union_masks, unpack_tiles};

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
