// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use crate::tile::TileFlags;
use crate::tile_count_masks::TileCountMasks;

pub(in super::super) fn calculate_necessary_tiles(masks: &TileCountMasks) -> (u8, TileFlags) {
    let num_kinds = u8::try_from(masks.present.count_ones()).unwrap();
    let num_duizi = u8::try_from(masks.at_least_two.count_ones()).unwrap();
    let replacement_number = 7 - num_duizi + 7u8.saturating_sub(num_kinds);

    let necessary_tiles = if num_kinds < 7 {
        masks.allowed & !masks.at_least_two
    } else {
        masks.present & !masks.at_least_two
    };

    (replacement_number, necessary_tiles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::{Bingpai, FourPlayer, ThreePlayer};
    use crate::test_utils::FromTileCode;
    use crate::tile::{TileCounts, TileFlags};

    #[test]
    fn calculate_necessary_tiles_without_pair() {
        let tile_counts = TileCounts::from_code("19m19p19s1234567z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 7);
        assert_eq!(necessary_tiles, TileFlags::from_code("19m19p19s1234567z"));
    }

    #[test]
    fn calculate_necessary_tiles_with_quadruple() {
        let tile_counts = TileCounts::from_code("1188m288p55s1111z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 3);
        assert_eq!(
            necessary_tiles,
            TileFlags::from_code("2345679m12345679p12346789s234567z")
        );
    }

    #[test]
    fn calculate_necessary_tiles_with_triplet() {
        let tile_counts = TileCounts::from_code("1188m2388p55s111z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 2);
        assert_eq!(necessary_tiles, TileFlags::from_code("23p"));
    }

    #[test]
    fn calculate_necessary_tiles_with_2_triplets() {
        let tile_counts = TileCounts::from_code("1188m288p555s111z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 3);
        assert_eq!(
            necessary_tiles,
            TileFlags::from_code("2345679m12345679p12346789s234567z")
        );
    }

    #[test]
    fn calculate_necessary_tiles_tenpai() {
        let tile_counts = TileCounts::from_code("1188m288p55s1177z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 1);
        assert_eq!(necessary_tiles, TileFlags::from_code("2p"));
    }

    #[test]
    fn calculate_necessary_tiles_win() {
        let tile_counts = TileCounts::from_code("1188m2288p55s1177z");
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
        let tile_counts = TileCounts::from_code("1188m55s1122z");
        let bingpai = Bingpai::<FourPlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        calculate_necessary_tiles(&masks);
    }

    #[test]
    fn calculate_necessary_tiles_3p_with_quadruple() {
        let tile_counts = TileCounts::from_code("288p5599s111122z");
        let bingpai = Bingpai::<ThreePlayer>::new(&tile_counts).unwrap();
        let masks = TileCountMasks::new(&bingpai);
        let (replacement_number, necessary_tiles) = calculate_necessary_tiles(&masks);
        assert_eq!(replacement_number, 3);
        assert_eq!(
            necessary_tiles,
            TileFlags::from_code("19m12345679p1234678s34567z")
        );
    }
}
