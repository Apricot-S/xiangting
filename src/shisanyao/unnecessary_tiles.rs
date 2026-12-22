// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::common::YAOJIUPAI_MASKS;
use crate::tile::TileFlags;
use crate::tile_count_masks::TileCountMasks;

pub(in super::super) fn calculate_unnecessary_tiles(masks: &TileCountMasks) -> (u8, TileFlags) {
    let num_kinds = u8::try_from((masks.present & YAOJIUPAI_MASKS).count_ones()).unwrap();
    let pairs = masks.at_least_two & YAOJIUPAI_MASKS;
    let replacement_number = 14 - num_kinds - u8::from(pairs != 0);

    let mut unnecessary_tiles = (masks.present & !YAOJIUPAI_MASKS) | masks.at_least_three;
    if pairs.count_ones() >= 2 {
        unnecessary_tiles |= pairs;
    }

    (replacement_number, unnecessary_tiles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::{Bingpai, FourPlayer};
    use crate::test_utils::FromTileCode;
    use crate::tile::{TileCounts, TileFlags};

    #[test]
    fn calculate_unnecessary_tiles_no_terminals_and_honors() {
        let tile_counts = TileCounts::from_code("23455m345p45678s");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, unnecessary_tiles) = calculate_unnecessary_tiles(&masks);
        assert_eq!(replacement_number, 14);
        assert_eq!(unnecessary_tiles, TileFlags::from_code("23455m345p45678s"));
    }

    #[test]
    fn calculate_unnecessary_tiles_without_pair() {
        let tile_counts = TileCounts::from_code("189m12p249s12345z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, unnecessary_tiles) = calculate_unnecessary_tiles(&masks);
        assert_eq!(replacement_number, 5);
        assert_eq!(unnecessary_tiles, TileFlags::from_code("8m2p24s"));
    }

    #[test]
    fn calculate_unnecessary_tiles_with_pair() {
        let tile_counts = TileCounts::from_code("119m12p299s12345z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, unnecessary_tiles) = calculate_unnecessary_tiles(&masks);
        assert_eq!(replacement_number, 4);
        assert_eq!(unnecessary_tiles, TileFlags::from_code("1m2p29s"));
    }

    #[test]
    fn calculate_unnecessary_tiles_tenpai() {
        let tile_counts = TileCounts::from_code("11m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, unnecessary_tiles) = calculate_unnecessary_tiles(&masks);
        assert_eq!(replacement_number, 1);
        assert_eq!(unnecessary_tiles, TileFlags::from_code(""));
    }

    #[test]
    fn calculate_unnecessary_tiles_tenpai_13_wait() {
        let tile_counts = TileCounts::from_code("19m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, unnecessary_tiles) = calculate_unnecessary_tiles(&masks);
        assert_eq!(replacement_number, 1);
        assert_eq!(unnecessary_tiles, TileFlags::from_code(""));
    }

    #[test]
    fn calculate_unnecessary_tiles_win() {
        let tile_counts = TileCounts::from_code("119m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, unnecessary_tiles) = calculate_unnecessary_tiles(&masks);
        assert_eq!(replacement_number, 0);
        assert_eq!(unnecessary_tiles, TileFlags::from_code(""));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "bingpai.num_required_bingpai_mianzi() >= 4")]
    fn calculate_unnecessary_tiles_incomplete_hand() {
        let tile_counts = TileCounts::from_code("19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        calculate_unnecessary_tiles(&masks);
    }
}
