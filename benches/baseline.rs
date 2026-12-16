// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use xiangting::{PlayerCount, TileCounts, calculate_replacement_number};

/// Calculates necessary tiles for a 3n+1 hand.
///
/// # Panics
///
/// Panics if the hand is invalid for four players.
#[must_use]
pub fn calculate_necessary_tiles(bingpai: &TileCounts) -> u64 {
    let mut hand = *bingpai;
    let number = calculate_replacement_number(&hand, PlayerCount::Four)
        .unwrap()
        .overall;
    debug_assert_eq!(hand.iter().sum::<u8>() % 3, 1);

    let mut tiles = 0;
    for tile in 0..hand.len() {
        if hand[tile] == 4 {
            continue;
        }

        hand[tile] += 1;
        let new_number = calculate_replacement_number(&hand, PlayerCount::Four)
            .unwrap()
            .overall;
        hand[tile] -= 1;

        if new_number < number {
            tiles |= 1 << tile;
        }
    }
    tiles
}

/// Calculates unnecessary tiles for a 3n+2 hand.
///
/// # Panics
///
/// Panics if the hand is invalid for four players.
#[must_use]
pub fn calculate_unnecessary_tiles(bingpai: &TileCounts) -> u64 {
    let mut hand = *bingpai;
    let number = calculate_replacement_number(&hand, PlayerCount::Four)
        .unwrap()
        .overall;
    debug_assert_eq!(hand.iter().sum::<u8>() % 3, 2);
    if number == 0 {
        return 0;
    }

    let mut tiles = 0;
    for tile in 0..hand.len() {
        if hand[tile] == 0 {
            continue;
        }

        hand[tile] -= 1;
        let new_number = calculate_replacement_number(&hand, PlayerCount::Four)
            .unwrap()
            .overall;
        hand[tile] += 1;

        if new_number == number {
            tiles |= 1 << tile;
        }
    }
    tiles
}
