// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use rand::seq::{IndexedRandom, SliceRandom};
use rand::{RngExt, SeedableRng};
use rand_pcg::Pcg64Mcg;

#[must_use]
pub fn create_rng() -> Pcg64Mcg {
    Pcg64Mcg::seed_from_u64(42)
}

fn tile_from_index(index: usize) -> u8 {
    u8::try_from(index).expect("tile index must fit in u8")
}

pub const ALL_LENGTHS: &[usize] = &[1, 2, 4, 5, 7, 8, 10, 11, 13, 14];
pub const BEFORE_DRAW: &[usize] = &[1, 4, 7, 10, 13];
pub const AFTER_DRAW: &[usize] = &[2, 5, 8, 11, 14];

#[inline]
fn choose_hand_length(lengths: &[usize], rng: &mut Pcg64Mcg) -> usize {
    *lengths.choose(rng).expect("hand lengths must not be empty")
}

#[inline]
fn fill_hand(wall: &[u8], hand_length: usize) -> [u8; 34] {
    wall.iter()
        .take(hand_length)
        .fold([0u8; 34], |mut hand, &t| {
            hand[t as usize] += 1;
            hand
        })
}

/// # Panics
///
/// The returned closure panics when called if `lengths` is empty.
pub fn random_pure_hand_generator(lengths: &[usize]) -> impl FnMut(&mut Pcg64Mcg) -> [u8; 34] {
    let mut wall: [u8; 136] = std::array::from_fn(|i| tile_from_index(i / 4));

    move |rng| {
        wall.shuffle(rng);
        fill_hand(&wall, choose_hand_length(lengths, rng))
    }
}

pub fn random_half_flush_pure_hand_generator() -> impl FnMut(&mut Pcg64Mcg) -> [u8; 34] {
    let mut walls: [[u8; 64]; 3] = std::array::from_fn(|color| {
        std::array::from_fn(|i| {
            if i < 36 {
                tile_from_index(i / 4 + color * 9)
            } else {
                tile_from_index((i - 36) / 4 + 27)
            }
        })
    });

    move |rng| {
        let wall = &mut walls[rng.random_range(0..3)];
        wall.shuffle(rng);
        fill_hand(wall, choose_hand_length(ALL_LENGTHS, rng))
    }
}

pub fn random_full_flush_pure_hand_generator() -> impl FnMut(&mut Pcg64Mcg) -> [u8; 34] {
    let mut walls: [[u8; 36]; 3] =
        std::array::from_fn(|color| std::array::from_fn(|i| tile_from_index(i / 4 + color * 9)));

    move |rng| {
        let wall = &mut walls[rng.random_range(0..3)];
        wall.shuffle(rng);
        fill_hand(wall, choose_hand_length(ALL_LENGTHS, rng))
    }
}

pub fn random_non_simple_pure_hand_generator() -> impl FnMut(&mut Pcg64Mcg) -> [u8; 34] {
    const NON_SIMPLES: [u8; 13] = [0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];
    let mut wall: [u8; 52] = std::array::from_fn(|i| NON_SIMPLES[i % 13]);

    move |rng| {
        wall.shuffle(rng);
        fill_hand(&wall, choose_hand_length(ALL_LENGTHS, rng))
    }
}
