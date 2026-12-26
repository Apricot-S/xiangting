// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use crate::tile_count_summary::TileCountSummary;

pub(in super::super) fn calculate_replacement_number(summary: &TileCountSummary) -> u8 {
    14 - summary.num_yaojiupai_kinds - u8::from(summary.has_yaojiupai_pair)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::{Bingpai, FourPlayer};
    use crate::test_utils::FromTileCode;
    use crate::tile::TileCounts;

    #[test]
    fn calculate_replacement_number_no_terminals_and_honors() {
        let tile_counts = TileCounts::from_code("23455m345p45678s");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 14);
    }

    #[test]
    fn calculate_replacement_number_without_pair() {
        let tile_counts = TileCounts::from_code("189m12p249s12345z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 5);
    }

    #[test]
    fn calculate_replacement_number_with_pair() {
        let tile_counts = TileCounts::from_code("119m12p299s12345z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 4);
    }

    #[test]
    fn calculate_replacement_number_tenpai() {
        let tile_counts = TileCounts::from_code("11m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 1);
    }

    #[test]
    fn calculate_replacement_number_tenpai_13_wait() {
        let tile_counts = TileCounts::from_code("19m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 1);
    }

    #[test]
    fn calculate_replacement_number_win() {
        let tile_counts = TileCounts::from_code("119m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let summary = TileCountSummary::new(&bingpai);
        let replacement_number = calculate_replacement_number(&summary);
        assert_eq!(replacement_number, 0);
    }
}
