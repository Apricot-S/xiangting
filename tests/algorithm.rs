// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

#![cfg(not(feature = "build-map"))]

use rand::SeedableRng;
use rand::seq::SliceRandom;
use rand_pcg::Pcg64Mcg;
use shanten_dp::{Data, Mode, calc_shanten, calc_shanten2, make_tile_limits};
use xiangting::{
    PlayerCount, calculate_necessary_tiles, calculate_replacement_number,
    calculate_unnecessary_tiles,
};

fn calc_shanten2_with_discards(mut hand: [u8; 34], limits: &[u8; 35], melds: usize) -> Data {
    let mut result = calc_shanten2(&hand, limits, melds, Mode::all(), false, false)
        .unwrap()
        .unwrap();

    // shanten-dp 0.3.2 omits simple tiles from thirteen orphans discards.
    // Recompute the mask with the original target meld count.
    result.discards = 0;
    for tile in 0..hand.len() {
        if hand[tile] == 0 {
            continue;
        }
        hand[tile] -= 1;
        let shanten = calc_shanten(&hand, limits, melds, Mode::all(), false, false)
            .unwrap()
            .unwrap();
        hand[tile] += 1;
        if shanten == result.shanten {
            result.discards |= 1 << tile;
        }
    }
    result
}

fn make_wall(three: bool, flush: bool) -> Vec<usize> {
    (0..34)
        .filter(|&i| (!three || !(1..=7).contains(&i)) && (!flush || (9..18).contains(&i)))
        .flat_map(|i| [i; 4])
        .collect()
}

fn draw_hand(wall: &[usize], length: usize) -> [u8; 34] {
    let mut hand = [0; 34];
    for &tile in &wall[..length] {
        hand[tile] += 1;
    }
    hand
}

fn test_seed() -> u64 {
    match std::env::var("XIANGTING_TEST_SEED") {
        Ok(value) => value
            .parse::<u64>()
            .expect("XIANGTING_TEST_SEED must be a u64"),
        Err(std::env::VarError::NotPresent) => rand::random(),
        Err(err) => panic!("Invalid XIANGTING_TEST_SEED: {err}"),
    }
}

#[test]
fn all_apis_match_independent_solver_for_both_rules_and_all_lengths() {
    let seed = test_seed();
    eprintln!("XIANGTING_TEST_SEED={seed}");
    let mut rng = Pcg64Mcg::seed_from_u64(seed);

    for three in [false, true] {
        let rule = if three {
            PlayerCount::Three
        } else {
            PlayerCount::Four
        };
        let limits = make_tile_limits(three);
        for flush in [false, true] {
            let mut wall = make_wall(three, flush);
            for length in [1, 2, 4, 5, 7, 8, 10, 11, 13, 14] {
                for _ in 0..250 {
                    wall.shuffle(&mut rng);
                    let hand = draw_hand(&wall, length);
                    let expected = calc_shanten2_with_discards(hand, &limits, length / 3);
                    let number = u8::try_from(expected.shanten + 1).unwrap();
                    assert_eq!(
                        calculate_replacement_number(&hand, rule).unwrap().overall,
                        number,
                        "{rule:?} {hand:?}"
                    );
                    assert_eq!(
                        calculate_necessary_tiles(&hand, rule).unwrap().overall,
                        (number, expected.waits),
                        "{rule:?} {hand:?}"
                    );
                    assert_eq!(
                        calculate_unnecessary_tiles(&hand, rule).unwrap().overall,
                        (number, expected.discards),
                        "{rule:?} {hand:?}"
                    );
                }
            }
        }
    }
}
