// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::core::PackedTileMasks;
use super::merge::StateSet;

// Index:
// [0] : 0 pair, 0 melds
// [1] : 0 pair, 1 melds
// [2] : 0 pair, 2 melds
// [3] : 0 pair, 3 melds
// [4] : 0 pair, 4 melds
// [5] : 1 pair, 0 melds
// [6] : 1 pair, 1 melds
// [7] : 1 pair, 2 melds
// [8] : 1 pair, 3 melds
// [9] : 1 pair, 4 melds
pub(super) type UnpackedTiles = [u16; 10];

#[inline]
#[allow(clippy::cast_possible_truncation)]
pub(super) fn unpack_tiles(pack: &PackedTileMasks) -> UnpackedTiles {
    let bits = u128::from(pack[0]) | (u128::from(pack[1]) << 32) | (u128::from(pack[2]) << 64);
    core::array::from_fn(|state| {
        let pairs = state / 5;
        let melds = state % 5;
        let shift = 48 * pairs + 9 * melds;
        ((bits >> shift) & 0x01ff) as u16
    })
}

pub(super) fn union_masks(masks: &UnpackedTiles, needed: StateSet) -> u16 {
    let mut result = 0;
    for (state, &mask) in masks.iter().enumerate() {
        if needed & (1 << state) != 0 {
            result |= mask;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unpack_necessary_tiles() {
        // 23489x : [0, 1, 1, 1, 0, 0, 0, 1, 1]
        let pack: PackedTileMasks = [
            (0b001000000 << 18) | (0b11111 << 27),
            0b1111 | (0b111111111 << 4) | (0b110000000 << 16) | (0b1111111 << 25),
            0b11 | (0b111111111 << 2) | (0b111111111 << 11) | (0b111111111 << 20),
        ];
        let unpacked: UnpackedTiles = [
            0b000000000,
            0b000000000,
            0b001000000,
            0b111111111,
            0b111111111,
            0b110000000,
            0b111111111,
            0b111111111,
            0b111111111,
            0b111111111,
        ];

        assert_eq!(unpack_tiles(&pack), unpacked);
    }

    #[test]
    fn test_unpack_unnecessary_tiles() {
        // 23455689x : [0, 1, 1, 1, 2, 1, 0, 1, 1]
        let pack: PackedTileMasks = [
            0b110111110 | (0b110110000 << 9) | (0b110110000 << 18) | (0b10000 << 27),
            0b0001 | (0b110101110 << 16) | (0b0100000 << 25),
            0b11 | (0b100100000 << 2),
        ];
        let unpacked: UnpackedTiles = [
            0b110111110,
            0b110110000,
            0b110110000,
            0b000110000,
            0b000000000,
            0b110101110,
            0b110100000,
            0b100100000,
            0b000000000,
            0b000000000,
        ];

        assert_eq!(unpack_tiles(&pack), unpacked);
    }

    #[test]
    fn union_of_selected_masks() {
        let mut masks = [0; 10];
        masks[0] = 0b0011;
        masks[4] = 0b1000;
        masks[9] = 0b0110;

        assert_eq!(union_masks(&masks, 0), 0);
        assert_eq!(union_masks(&masks, 1 << 9), 0b0110);
        assert_eq!(union_masks(&masks, (1 << 0) | (1 << 9)), 0b0111);
    }
}
