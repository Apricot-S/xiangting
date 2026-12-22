// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use crate::bingpai::{Bingpai, PlayerRule};
use crate::tile::{TileCounts, TileFlags};

const ALL_FOUR_PLAYER_TILES: TileFlags = (1u64 << 34) - 1;
const ALL_THREE_PLAYER_TILES: TileFlags = ALL_FOUR_PLAYER_TILES & !0b11111110;

const BYTE_HIGH_BIT: u8 = 1 << 7;
const HIGH_BITS_MASK: u64 = u64::from_le_bytes([BYTE_HIGH_BIT; 8]);
const TOP_BYTE_SHIFT: u32 = u64::BITS - u8::BITS;

// The term for k = 7-j shifts bit 8*j+7 by 7*k to bit 56+j,
// packing the high bits of all eight bytes into the top byte.
const PACK_MULTIPLIER: u64 = {
    let mut multiplier = 0;
    let mut k = 0;
    while k < 8 {
        multiplier |= 1 << (7 * k);
        k += 1;
    }
    multiplier
};

/// Cumulative tile counts shared by seven pairs and thirteen orphans.
pub(crate) struct TileCountMasks {
    pub(crate) allowed: TileFlags,
    pub(crate) present: TileFlags,
    pub(crate) at_least_two: TileFlags,
    pub(crate) at_least_three: TileFlags,
}

impl TileCountMasks {
    #[inline]
    pub(crate) fn new<R: PlayerRule>(bingpai: &Bingpai<R>) -> Self {
        debug_assert!(bingpai.num_required_bingpai_mianzi() >= 4);
        let counts = bingpai.tile_counts();
        Self {
            allowed: if R::IS_THREE_PLAYER {
                ALL_THREE_PLAYER_TILES
            } else {
                ALL_FOUR_PLAYER_TILES
            },
            present: at_least(counts, 1),
            at_least_two: at_least(counts, 2),
            at_least_three: at_least(counts, 3),
        }
    }
}

#[inline]
fn at_least(counts: &TileCounts, threshold: u8) -> TileFlags {
    // SWAR: validated counts are 0..=4, so adding the bias cannot carry
    // between bytes. Bit 7 of each byte is set iff count >= threshold.
    let bias = u64::from_le_bytes([BYTE_HIGH_BIT - threshold; 8]);
    let mut mask = 0;
    for i in [0, 8, 16, 24] {
        let word = u64::from_le_bytes(counts[i..i + 8].try_into().unwrap());
        let high = (word + bias) & HIGH_BITS_MASK;
        let packed = high.wrapping_mul(PACK_MULTIPLIER) >> TOP_BYTE_SHIFT;
        mask |= packed << i;
    }
    mask | (u64::from(counts[32] >= threshold) << 32) | (u64::from(counts[33] >= threshold) << 33)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_match_scalar_comparisons() {
        // Exercise all 256 high-bit patterns in each word and both tail bytes.
        for pattern in 0u8..=255 {
            for threshold in 1..=3 {
                let counts = core::array::from_fn(|i| {
                    let byte = pattern.wrapping_add(u8::try_from(i / 8).unwrap());
                    if byte & (1 << (i % 8)) == 0 {
                        threshold - 1
                    } else {
                        threshold
                    }
                });
                let mut expected = 0;
                for (i, &count) in counts.iter().enumerate() {
                    expected |= u64::from(count >= threshold) << i;
                }
                assert_eq!(at_least(&counts, threshold), expected);
            }
        }
    }
}
