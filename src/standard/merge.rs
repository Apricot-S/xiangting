// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::hash::{hash_19m, hash_shupai, hash_zipai};
use super::merge_table::{
    BACKWARD_FOUR, BACKWARD_THREE, BACKWARD_ZS, BACKWARD_ZSP, MERGE_ZS, MERGE_ZSP,
    REPLACEMENT_NUMBERS_FOUR, REPLACEMENT_NUMBERS_THREE, SHUPAI_WIDTH, WANZI_19_WIDTH,
};
use super::shupai_map::SHUPAI_PATTERN_MAP;
use super::wanzi_19_map::WANZI_19_PATTERN_MAP;
use super::zipai_map::ZIPAI_PATTERN_MAP;
use crate::bingpai::{Bingpai, PlayerRule};

/// Bit `melds + 5 * pair` represents one state, counting from bit 0 (least significant).
/// For example, if only (1 meld, 0 pairs) and (0 melds, 1 pair) are optimal,
/// bits 1 and 5 are set: `(1 << 1) | (1 << 5) == 0b00001_00010`.
pub(super) type StateSet = u16;

// Low and high halves hold the left and right child state sets.
fn split(states: u32) -> (StateSet, StateSet) {
    (
        u16::try_from(states & 0xffff).unwrap(),
        u16::try_from(states >> 16).unwrap(),
    )
}

// Union the optimal child states for every requested parent state.
fn backward(table: &[u32], row: usize, mut needed: StateSet) -> (StateSet, StateSet) {
    let mut states = 0;
    while needed != 0 {
        states |= table[row * 10 + needed.trailing_zeros() as usize];
        needed &= needed - 1;
    }
    split(states)
}

pub(super) struct MergeContext {
    pub(super) hashes: [usize; 4], // man, pin, sou, honors
    pub(super) number: u8,
    sou_row: usize,
    pin_row: usize,
    final_row: usize,
    melds: usize,
}

impl MergeContext {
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
            let im = usize::from(WANZI_19_PATTERN_MAP[hm]);
            let row = zsp * WANZI_19_WIDTH + im;
            (hm, row, REPLACEMENT_NUMBERS_THREE[row][melds])
        } else {
            let hm = hash_shupai(&counts[..9]);
            let im = usize::from(SHUPAI_PATTERN_MAP[hm]);
            let row = zsp * SHUPAI_WIDTH + im;
            (hm, row, REPLACEMENT_NUMBERS_FOUR[row][melds])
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
    pub(super) fn needed_states<R: PlayerRule>(&self) -> [StateSet; 4] {
        let states = if R::IS_THREE_PLAYER {
            BACKWARD_THREE[self.final_row * 5 + self.melds]
        } else {
            BACKWARD_FOUR[self.final_row * 5 + self.melds]
        };
        let (zsp, man) = split(states);
        let (zs, pin) = backward(&BACKWARD_ZSP, self.pin_row, zsp);
        let (honors, sou) = backward(&BACKWARD_ZS, self.sou_row, zs);
        [man, pin, sou, honors]
    }
}

#[cfg(test)]
pub(super) fn union_masks(masks: &[u16; 10], mut needed: StateSet) -> u16 {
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

    #[test]
    fn union_of_predecessors() {
        let mut row = [0; 10];
        row[0] = 1 | (2 << 16);
        row[9] = 512 | (4 << 16);
        assert_eq!(backward(&row, 0, 0), (0, 0));
        assert_eq!(backward(&row, 0, 1), (1, 2));
        assert_eq!(backward(&row, 0, 513), (513, 6));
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
