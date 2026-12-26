// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use core::marker::PhantomData;

use thiserror::Error;

use crate::swar::{BYTE_HIGH_BIT, HIGH_BITS_MASK, TOP_BYTE_SHIFT};
use crate::tile::{Tile, TileCounts};

const MAX_TILE_COPIES: u8 = 4;
const MAX_NUM_BINGPAI: u8 = 14;
const COPY_LIMIT_BIAS: u64 = u64::from_le_bytes([BYTE_HIGH_BIT - (MAX_TILE_COPIES + 1); 8]);
const SUM_MULTIPLIER: u64 = u64::from_le_bytes([1; 8]);

pub(crate) trait PlayerRule {
    const IS_THREE_PLAYER: bool;

    fn validate(tile_counts: &TileCounts) -> Result<(), BingpaiError>;
}

pub(crate) enum FourPlayer {}

pub(crate) enum ThreePlayer {}

impl PlayerRule for FourPlayer {
    const IS_THREE_PLAYER: bool = false;

    #[inline]
    fn validate(_tile_counts: &TileCounts) -> Result<(), BingpaiError> {
        Ok(())
    }
}

impl PlayerRule for ThreePlayer {
    const IS_THREE_PLAYER: bool = true;

    #[inline]
    fn validate(tile_counts: &TileCounts) -> Result<(), BingpaiError> {
        if let Some(i) = tile_counts[1..=7].iter().position(|&count| count != 0) {
            let tile = Tile::try_from(i + 1).expect("three-player tile index must fit in u8");
            return Err(BingpaiError::InvalidTileForThreePlayer(tile));
        }

        Ok(())
    }
}

pub(crate) struct Bingpai<'a, R: PlayerRule> {
    tile_counts: &'a TileCounts,
    num_required_bingpai_mianzi: u8,
    rule: PhantomData<fn() -> R>,
}

/// Errors that occur when an invalid pure hand (純手牌) is provided.
#[derive(Debug, Error)]
pub enum BingpaiError {
    /// A specific tile count in the pure hand exceeds 4.
    #[error("tile {tile} count must be 4 or less but was {count}")]
    TooManyCopies {
        /// The tile that appears too many times.
        tile: Tile,
        /// The actual number of copies found in the pure hand.
        count: u8,
    },
    /// Total tile count in the pure hand exceeds 14.
    #[error("total tile count must be 14 or less but was {0}")]
    TooManyTiles(u8),
    /// Total tile count in the pure hand is not of the form 3n+1 or 3n+2.
    #[error("total tile count must be a multiple of 3 plus 1 or 2 but was {0}")]
    InvalidTileCount(u8),
    /// The pure hand contains tiles that are not used in three-player mahjong (2m-8m).
    #[error("tile {0} cannot be used in three-player mahjong")]
    InvalidTileForThreePlayer(Tile),
}

#[cold]
fn too_many_copies(tile_counts: &TileCounts) -> BingpaiError {
    let (i, &count) = tile_counts
        .iter()
        .enumerate()
        .find(|(_, c)| **c > MAX_TILE_COPIES)
        .expect("at least one tile exceeds the copy limit");
    BingpaiError::TooManyCopies {
        tile: Tile::try_from(i).expect("tile index must fit in u8"),
        count,
    }
}

fn validate_tile_counts(tile_counts: &TileCounts) -> Result<u8, BingpaiError> {
    let mut invalid = 0;
    let mut sums = 0u64;
    for i in [0, 8, 16, 24] {
        let word = u64::from_le_bytes(tile_counts[i..i + 8].try_into().unwrap());
        // The bias sets the high bit for counts 5..=127. Larger counts
        // already have it set, so even a carry implies an invalid hand.
        invalid |= word | word.wrapping_add(COPY_LIMIT_BIAS);
        sums = sums.wrapping_add(word);
    }
    if invalid & HIGH_BITS_MASK != 0 || tile_counts[32].max(tile_counts[33]) > MAX_TILE_COPIES {
        return Err(too_many_copies(tile_counts));
    }

    // Each byte now holds at most 4 * 4. Multiplying by repeated ones
    // sums all eight bytes in the top byte without a carry (at most 128).
    let subtotal = u8::try_from(sums.wrapping_mul(SUM_MULTIPLIER) >> TOP_BYTE_SHIFT).unwrap();
    let num_bingpai = subtotal + tile_counts[32] + tile_counts[33];
    match num_bingpai {
        n if n > MAX_NUM_BINGPAI => Err(BingpaiError::TooManyTiles(n)),
        n if n % 3 == 0 => Err(BingpaiError::InvalidTileCount(n)),
        n => Ok(n),
    }
}

impl<'a, R: PlayerRule> Bingpai<'a, R> {
    pub(crate) fn new(tile_counts: &'a TileCounts) -> Result<Self, BingpaiError> {
        R::validate(tile_counts)?;
        let num_bingpai = validate_tile_counts(tile_counts)?;
        let num_required_bingpai_mianzi = num_bingpai / 3;

        Ok(Self {
            tile_counts,
            num_required_bingpai_mianzi,
            rule: PhantomData,
        })
    }

    #[inline]
    #[must_use]
    pub(crate) fn tile_counts(&self) -> &'a TileCounts {
        self.tile_counts
    }

    #[inline]
    #[must_use]
    pub(crate) fn num_required_bingpai_mianzi(&self) -> u8 {
        self.num_required_bingpai_mianzi
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_value_at_every_tile() {
        for i in 0..34 {
            for n in 0..=u8::MAX {
                let mut counts = [0; 34];
                counts[i] = n;
                match validate_tile_counts(&counts) {
                    Ok(total) => {
                        assert!(n <= 4 && n % 3 != 0);
                        assert_eq!(total, n);
                    }
                    Err(BingpaiError::InvalidTileCount(total)) => {
                        assert!(matches!(n, 0 | 3));
                        assert_eq!(total, n);
                    }
                    Err(BingpaiError::TooManyCopies { tile, count }) => {
                        assert!(n > 4);
                        assert_eq!(usize::from(tile), i);
                        assert_eq!(count, n);
                    }
                    other => panic!("unexpected result for tile {i} with count {n}: {other:?}"),
                }
            }
        }
    }

    #[test]
    fn reports_maximum_total_without_overflow() {
        let counts = [4; 34];
        assert!(matches!(
            Bingpai::<FourPlayer>::new(&counts),
            Err(BingpaiError::TooManyTiles(136))
        ));
    }

    #[test]
    fn reports_first_tile_exceeding_copy_limit() {
        let mut counts = [0; 34];
        counts[7] = u8::MAX;
        counts[8] = 5;
        counts[33] = 6;
        assert!(matches!(
            Bingpai::<FourPlayer>::new(&counts),
            Err(BingpaiError::TooManyCopies {
                tile: 7,
                count: 255
            })
        ));
    }

    #[test]
    fn three_player_invalid_tile_takes_priority_over_copy_limit() {
        let mut counts = [0; 34];
        counts[0] = 5;
        counts[1] = 1;
        assert!(matches!(
            Bingpai::<ThreePlayer>::new(&counts),
            Err(BingpaiError::InvalidTileForThreePlayer(1))
        ));
    }
}
