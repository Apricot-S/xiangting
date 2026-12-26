// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use crate::bingpai::{Bingpai, PlayerRule};

const YAOJIUPAI: [u8; 34] = [
    1, 0, 0, 0, 0, 0, 0, 0, 1, // m
    1, 0, 0, 0, 0, 0, 0, 0, 1, // p
    1, 0, 0, 0, 0, 0, 0, 0, 1, // s
    1, 1, 1, 1, 1, 1, 1, // z
];

/// Statistics shared by the seven pairs and thirteen orphans replacement numbers.
pub(crate) struct TileCountSummary {
    pub(crate) num_kinds: u8,
    pub(crate) num_duizi: u8,
    pub(crate) num_yaojiupai_kinds: u8,
    pub(crate) has_yaojiupai_pair: bool,
}

impl TileCountSummary {
    #[inline]
    pub(crate) fn new<R: PlayerRule>(bingpai: &Bingpai<R>) -> Self {
        debug_assert!(bingpai.num_required_bingpai_mianzi() >= 4);

        let mut num_kinds = 0;
        let mut num_duizi = 0;
        let mut num_yaojiupai_kinds = 0;
        let mut has_yaojiupai_pair = false;

        for (&count, yaojiupai) in bingpai.tile_counts().iter().zip(YAOJIUPAI) {
            let present = u8::from(count > 0);
            let paired = u8::from(count >= 2);
            num_kinds += present;
            num_duizi += paired;
            num_yaojiupai_kinds += present & yaojiupai;
            has_yaojiupai_pair |= (paired & yaojiupai) != 0;
        }

        Self {
            num_kinds,
            num_duizi,
            num_yaojiupai_kinds,
            has_yaojiupai_pair,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::FourPlayer;
    use crate::test_utils::FromTileCode;
    use crate::tile::TileCounts;

    #[test]
    fn counts_distinct_kinds_and_pairs() {
        for (hand, has_pair) in [("12222m999p345s67z", true), ("12222m888p345s67z", false)] {
            let counts = TileCounts::from_code(hand);
            let bingpai = Bingpai::<FourPlayer>::new(&counts).unwrap();
            let summary = TileCountSummary::new(&bingpai);
            assert_eq!(summary.num_kinds, 8);
            assert_eq!(summary.num_duizi, 2);
            assert_eq!(summary.num_yaojiupai_kinds, 3 + u8::from(has_pair));
            assert_eq!(summary.has_yaojiupai_pair, has_pair);
        }
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "bingpai.num_required_bingpai_mianzi() >= 4")]
    fn incomplete_hand() {
        let counts = TileCounts::from_code("19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&counts).unwrap();
        TileCountSummary::new(&bingpai);
    }
}
