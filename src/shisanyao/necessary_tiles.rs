// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::common::YAOJIUPAI_MASKS;
use crate::tile::TileFlags;
use crate::tile_count_masks::TileCountMasks;

pub(in super::super) fn calculate_necessary_tiles(masks: &TileCountMasks) -> (u8, TileFlags) {
    let num_kinds = u8::try_from((masks.present & YAOJIUPAI_MASKS).count_ones()).unwrap();
    let pairs = masks.at_least_two & YAOJIUPAI_MASKS;
    let replacement_number = 14 - num_kinds - u8::from(pairs != 0);

    let necessary_tiles = if pairs == 0 {
        YAOJIUPAI_MASKS
    } else {
        YAOJIUPAI_MASKS & !masks.present
    };

    (replacement_number, necessary_tiles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::{Bingpai, FourPlayer};
    use crate::test_utils::FromTileCode;
    use crate::tile::{TileCounts, TileFlags};

    #[test]
    fn calculate_necessary_tiles_no_terminals_and_honors() {
        let tile_counts = TileCounts::from_code("23455m345p45678s");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 14);
        assert_eq!(necessary_tiles, TileFlags::from_code("19m19p19s1234567z"));
    }

    #[test]
    fn calculate_necessary_tiles_without_pair() {
        let tile_counts = TileCounts::from_code("189m12p249s12345z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 5);
        assert_eq!(necessary_tiles, TileFlags::from_code("19m19p19s1234567z"));
    }

    #[test]
    fn calculate_necessary_tiles_with_pair() {
        let tile_counts = TileCounts::from_code("119m12p299s12345z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 4);
        assert_eq!(necessary_tiles, TileFlags::from_code("9p1s67z"));
    }

    #[test]
    fn calculate_necessary_tiles_tenpai() {
        let tile_counts = TileCounts::from_code("11m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 1);
        assert_eq!(necessary_tiles, TileFlags::from_code("9m"));
    }

    #[test]
    fn calculate_necessary_tiles_tenpai_13_wait() {
        let tile_counts = TileCounts::from_code("19m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 1);
        assert_eq!(necessary_tiles, TileFlags::from_code("19m19p19s1234567z"));
    }

    #[test]
    fn calculate_necessary_tiles_win() {
        let tile_counts = TileCounts::from_code("119m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 0);
        assert_eq!(necessary_tiles, TileFlags::from_code(""));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "bingpai.num_required_bingpai_mianzi() >= 4")]
    fn calculate_necessary_tiles_incomplete_hand() {
        let tile_counts = TileCounts::from_code("19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        calculate_necessary_tiles(&masks);
    }
}
