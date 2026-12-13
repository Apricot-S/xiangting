// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::hash::{hash_19m, hash_shupai, hash_zipai};
use super::lut::{
    BACKWARD_FOUR, BACKWARD_THREE, BACKWARD_ZS, BACKWARD_ZSP, DIRECT_FOUR, DIRECT_THREE, MERGE_ZS,
    MERGE_ZSP, SHUPAI_WIDTH, WANZI_19_WIDTH,
};
use super::shupai_map::SHUPAI_PATTERN_MAP;
use super::wanzi_19_map::WANZI_19_PATTERN_MAP;
use super::zipai_map::ZIPAI_PATTERN_MAP;
use crate::bingpai::{Bingpai, PlayerRule};

type OptimalStates = (u16, u16);

pub(super) struct Forward {
    pub(super) hashes: [usize; 4], // man, pin, sou, honors
    pub(super) number: u8,
    sou_row: usize,
    pin_row: usize,
    final_row: usize,
    melds: usize,
}

impl Forward {
    #[inline]
    pub(super) fn new<R: PlayerRule>(hand: &Bingpai<R>) -> Self {
        let counts = hand.tile_counts();
        let hz = hash_zipai(&counts[27..]);
        let iz = usize::from(ZIPAI_PATTERN_MAP[hz]);
        let hs = hash_shupai(&counts[18..27]);
        let is = usize::from(SHUPAI_PATTERN_MAP[hs]);
        let sou_row = iz * SHUPAI_WIDTH + is;
        let zs = usize::from(MERGE_ZS[sou_row]);
        let hp = hash_shupai(&counts[9..18]);
        let ip = usize::from(SHUPAI_PATTERN_MAP[hp]);
        let pin_row = zs * SHUPAI_WIDTH + ip;
        let zsp = usize::from(MERGE_ZSP[pin_row]);
        let melds = usize::from(hand.num_required_bingpai_mianzi());
        let (hm, final_row, number) = if R::IS_THREE_PLAYER {
            let hm = hash_19m(&counts[..9]);
            let row = zsp * WANZI_19_WIDTH + usize::from(WANZI_19_PATTERN_MAP[hm]);
            (hm, row, DIRECT_THREE[row][melds])
        } else {
            let hm = hash_shupai(&counts[..9]);
            let row = zsp * SHUPAI_WIDTH + usize::from(SHUPAI_PATTERN_MAP[hm]);
            (hm, row, DIRECT_FOUR[row][melds])
        };
        Self {
            hashes: [hm, hp, hs, hz],
            number,
            sou_row,
            pin_row,
            final_row,
            melds,
        }
    }

    /// Each backward table uses the same row as its forward lookup.
    pub(super) fn needed<R: PlayerRule>(&self) -> [u16; 4] {
        let (zsp, man) = if R::IS_THREE_PLAYER {
            BACKWARD_THREE[self.final_row][self.melds]
        } else {
            BACKWARD_FOUR[self.final_row][self.melds]
        };
        let (zs, pin) = backward(&BACKWARD_ZSP[self.pin_row], zsp);
        let (honors, sou) = backward(&BACKWARD_ZS[self.sou_row], zs);
        [man, pin, sou, honors]
    }
}

// Union the optimal child states for every requested parent state.
fn backward(row: &[OptimalStates; 10], mut needed: u16) -> OptimalStates {
    let (mut left, mut right) = (0, 0);
    while needed != 0 {
        let (l, r) = row[needed.trailing_zeros() as usize];
        needed &= needed - 1;
        left |= l;
        right |= r;
    }
    (left, right)
}

pub(super) fn union_masks(masks: &[u16; 10], mut needed: u16) -> u16 {
    let mut result = 0;
    while needed != 0 {
        result |= masks[needed.trailing_zeros() as usize];
        needed &= needed - 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standard::lut::{ZS_PATTERNS, ZSP_PATTERNS};
    use crate::standard::shupai_map::SHUPAI_PATTERNS;
    use crate::standard::wanzi_19_map::WANZI_19_PATTERNS;
    use crate::standard::zipai_map::ZIPAI_PATTERNS;
    type Costs = [u8; 10];

    // Enumerate the Cartesian product independently of the runtime split loops.
    // Besides the minimum, test all minimizers, including output state zero.
    fn check_costs(a: &Costs, b: &Costs, costs: &Costs, row: &[OptimalStates]) {
        let first_state = 10 - row.len();
        let mut states = [(0, 0); 10];
        states[first_state..].copy_from_slice(row);
        let mut all_left = 0;
        let mut all_right = 0;
        let mut needed = 0;
        for (state, &cost) in costs.iter().enumerate().skip(first_state) {
            let mut minimum = u8::MAX;
            let (mut expected_left, mut expected_right) = (0, 0);
            for (i, &a_cost) in a.iter().enumerate() {
                for (j, &b_cost) in b.iter().enumerate() {
                    if i / 5 + j / 5 != state / 5 || i % 5 + j % 5 != state % 5 {
                        continue;
                    }
                    let candidate = a_cost + b_cost;
                    if candidate < minimum {
                        minimum = candidate;
                        expected_left = 0;
                        expected_right = 0;
                    }
                    if candidate == minimum {
                        expected_left |= 1 << i;
                        expected_right |= 1 << j;
                    }
                }
            }
            assert_eq!(cost, minimum);
            assert_eq!(
                backward(&states, 1 << state),
                (expected_left, expected_right)
            );
            all_left |= expected_left;
            all_right |= expected_right;
            needed |= 1 << state;
        }
        assert_eq!(backward(&states, needed), (all_left, all_right));
        assert_eq!(backward(&states, 0), (0, 0));
    }

    fn check_table(
        left: &[Costs],
        right: &[Costs],
        output: &[Costs],
        table: &[u8],
        rows: &[[OptimalStates; 10]],
    ) {
        for (left_id, a) in left.iter().enumerate() {
            for (right_id, b) in right.iter().enumerate() {
                let costs = &output[usize::from(table[left_id * right.len() + right_id])];
                check_costs(a, b, costs, &rows[left_id * right.len() + right_id]);
            }
        }
    }

    fn check_final_table(
        left: &[Costs],
        right: &[Costs],
        table: &[[u8; 5]],
        rows: &[[OptimalStates; 5]],
    ) {
        for (left_id, a) in left.iter().enumerate() {
            for (right_id, b) in right.iter().enumerate() {
                let mut costs = [0; 10];
                costs[5..].copy_from_slice(&table[left_id * right.len() + right_id]);
                check_costs(a, b, &costs, &rows[left_id * right.len() + right_id]);
            }
        }
    }

    #[test]
    fn every_lut_entry_and_all_optimal_predecessors() {
        check_table(
            &ZIPAI_PATTERNS,
            &SHUPAI_PATTERNS,
            &ZS_PATTERNS,
            &MERGE_ZS,
            &BACKWARD_ZS,
        );
        check_table(
            &ZS_PATTERNS,
            &SHUPAI_PATTERNS,
            &ZSP_PATTERNS,
            &MERGE_ZSP,
            &BACKWARD_ZSP,
        );
        check_final_table(
            &ZSP_PATTERNS,
            &SHUPAI_PATTERNS,
            &DIRECT_FOUR,
            &BACKWARD_FOUR,
        );
        check_final_table(
            &ZSP_PATTERNS,
            &WANZI_19_PATTERNS,
            &DIRECT_THREE,
            &BACKWARD_THREE,
        );
    }
}
