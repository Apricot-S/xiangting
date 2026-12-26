// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use crate::tile_count_summary::TileCountSummary;

pub(in super::super) fn calculate_replacement_number(summary: &TileCountSummary) -> u8 {
    7 - summary.num_duizi + 7u8.saturating_sub(summary.num_kinds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::{Bingpai, FourPlayer};
    use crate::test_utils::FromTileCode;
    use crate::tile::TileCounts;

    #[test]
    fn calculate_replacement_number_without_pair() {
        let tile_counts = TileCounts::from_code("19m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 7);
    }

    #[test]
    fn calculate_replacement_number_with_quadruple() {
        let tile_counts = TileCounts::from_code("1188m288p55s1111z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 3);
    }

    #[test]
    fn calculate_replacement_number_with_triplet() {
        let tile_counts = TileCounts::from_code("1188m2388p55s111z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 2);
    }

    #[test]
    fn calculate_replacement_number_with_2_triplets() {
        let tile_counts = TileCounts::from_code("1188m288p555s111z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 3);
    }

    #[test]
    fn calculate_replacement_number_tenpai() {
        let tile_counts = TileCounts::from_code("1188m288p55s1177z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 1);
    }

    #[test]
    fn calculate_replacement_number_win() {
        let tile_counts = TileCounts::from_code("1188m2288p55s1177z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 0);
    }
}
