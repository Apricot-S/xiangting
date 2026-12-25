// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::core::{NecessaryTilesMapValue, UnnecessaryTilesMapValue};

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
pub(super) fn unpack_necessary_tiles(pack: &NecessaryTilesMapValue) -> UnpackedTiles {
    [
        0u16,
        (pack[0] & 0x01FF) as u16,
        ((pack[0] >> 9) & 0x01FF) as u16,
        ((pack[0] >> (9 * 2)) & 0x01FF) as u16,
        (pack[1] & 0x01FF) as u16,
        ((pack[1] >> 9) & 0x01FF) as u16,
        ((pack[1] >> (9 * 2)) & 0x01FF) as u16,
        (pack[2] & 0x01FF) as u16,
        ((pack[2] >> 9) & 0x01FF) as u16,
        ((pack[2] >> (9 * 2)) & 0x01FF) as u16,
    ]
}

#[inline]
#[allow(clippy::cast_possible_truncation)]
pub(super) fn unpack_unnecessary_tiles(pack: &UnnecessaryTilesMapValue) -> UnpackedTiles {
    let bits = u128::from(pack[0]) | (u128::from(pack[1]) << 32) | (u128::from(pack[2]) << 64);
    core::array::from_fn(|state| {
        let shift = 48 * (state / 5) + 9 * (state % 5);
        ((bits >> shift) & 0x01ff) as u16
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unpack_necessary_tiles() {
        // 23489x : [0, 1, 1, 1, 0, 0, 0, 1, 1]
        let pack: NecessaryTilesMapValue = [
            /* 0b000000000 | */ (0b001000000 << 9) | (0b111111111 << (9 * 2)),
            0b111111111 | (0b110000000 << 9) | (0b111111111 << (9 * 2)),
            0b111111111 | (0b111111111 << 9) | (0b111111111 << (9 * 2)),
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

        assert_eq!(unpack_necessary_tiles(&pack), unpacked);
    }

    #[test]
    fn test_unpack_unnecessary_tiles() {
        // 23455689x : [0, 1, 1, 1, 2, 1, 0, 1, 1]
        let pack: UnnecessaryTilesMapValue = [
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

        assert_eq!(unpack_unnecessary_tiles(&pack), unpacked);
    }
}
