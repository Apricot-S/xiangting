// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::core::{NecessaryTilesMapValue, UnnecessaryTilesMapValue};
use super::merge::StateSet;

const TILE_MASK: u32 = (1 << 9) - 1;

// Expand each of the three state bits to a full 9-bit tile mask.
const SELECT_MASKS: [u32; 8] = {
    let mut masks = [0; 8];
    let mut states = 0;
    while states < masks.len() {
        let mut i = 0;
        while i < 3 {
            if states & (1 << i) != 0 {
                masks[states] |= TILE_MASK << (9 * i);
            }
            i += 1;
        }
        states += 1;
    }
    masks
};

#[inline]
fn select(word: u32, states: StateSet) -> u32 {
    word & SELECT_MASKS[usize::from(states & 0b111)]
}

// `selected` contains three packed 9-bit tile masks.
// Fold them into a single set of tile flags for one suit.
#[inline]
fn fold_masks(selected: u32) -> u16 {
    let union = selected | (selected >> 9) | (selected >> 18);
    u16::try_from(union & TILE_MASK).unwrap()
}

#[inline]
pub(super) fn union_necessary_tiles(pack: &NecessaryTilesMapValue, needed: StateSet) -> u16 {
    // State 0 has no necessary tiles and is omitted from the map.
    let selected =
        select(pack[0], needed >> 1) | select(pack[1], needed >> 4) | select(pack[2], needed >> 7);
    fold_masks(selected)
}

#[inline]
pub(super) fn union_unnecessary_tiles(pack: &UnnecessaryTilesMapValue, needed: StateSet) -> u16 {
    // State 3 spans two words: its high five bits end word 0 and its
    // low four bits precede states 4..=6 in word 1.
    let state3 = if needed & (1 << 3) != 0 {
        ((pack[0] >> 27) << 4) | (pack[1] & 0b1111)
    } else {
        0
    };
    let selected =
        select(pack[0], needed) | select(pack[1] >> 4, needed >> 4) | select(pack[2], needed >> 7);
    fold_masks(selected | state3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::merge::union_masks;
    use crate::standard::unpack::{unpack_necessary_tiles, unpack_unnecessary_tiles};

    #[test]
    fn necessary_tiles_match_unpacked_union() {
        for bit in 0..96 {
            let mut pack = [0; 3];
            pack[bit / 32] = 1 << (bit % 32);
            let masks = unpack_necessary_tiles(&pack);
            for needed in 0..1024 {
                assert_eq!(
                    union_necessary_tiles(&pack, needed),
                    union_masks(&masks, needed),
                    "bit={bit}, needed={needed:010b}"
                );
            }
        }
    }

    #[test]
    fn unnecessary_tiles_match_unpacked_union() {
        for bit in 0..96 {
            let mut pack = [0; 3];
            pack[bit / 32] = 1 << (bit % 32);
            let masks = unpack_unnecessary_tiles(&pack);
            for needed in 0..1024 {
                assert_eq!(
                    union_unnecessary_tiles(&pack, needed),
                    union_masks(&masks, needed),
                    "bit={bit}, needed={needed:010b}"
                );
            }
        }
    }
}
