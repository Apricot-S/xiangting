// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::by_hand_type::ByHandType;
use super::qiduizi;
use super::shisanyao;
use super::standard;
use crate::bingpai::{Bingpai, BingpaiError, FourPlayer, PlayerRule, ThreePlayer};
use crate::config::PlayerCount;
use crate::tile::{TileCounts, TileFlags};
use crate::tile_count_masks::TileCountMasks;

/// Calculates the replacement number (= xiàngtīng number + 1) and necessary tiles for a given hand.
///
/// Returns the overall value and the value for each hand type. See [`ByHandType`].
///
/// # Arguments
///
/// * `bingpai` - 兵牌: A reference to a hand excluding melds (a.k.a. pure hand, 純手牌).
/// * `player_count` - The number of players.
///
/// # Errors
///
/// Returns [`Err`] if the hand is invalid.
///
/// # Examples
///
/// ```
/// # use xiangting::BingpaiError;
/// # use xiangting::{PlayerCount, calculate_necessary_tiles};
/// # fn main() -> Result<(), BingpaiError> {
/// // 199m146779p12s246z
/// let hand: [u8; 34] = [
///     1, 0, 0, 0, 0, 0, 0, 0, 2, // m
///     1, 0, 0, 1, 0, 1, 2, 0, 1, // p
///     1, 1, 0, 0, 0, 0, 0, 0, 0, // s
///     0, 1, 0, 1, 0, 1, 0, // z
/// ];
///
/// let (replacement_number, necessary_tiles) =
///     calculate_necessary_tiles(&hand, PlayerCount::Four)?.overall;
/// assert_eq!(replacement_number, 5u8);
/// assert_eq!(necessary_tiles, 0b1111111_100000111_111111111_100000111); // 1239m123456789p1239s1234567z
/// # Ok(())
/// # }
/// ```
///
/// In three-player mahjong, the tiles from 2m (二萬) to 8m (八萬) are not used.
///
/// ```
/// # use xiangting::BingpaiError;
/// # use xiangting::{PlayerCount, calculate_necessary_tiles};
/// # fn main() -> Result<(), BingpaiError> {
/// // 1111m111122233z
/// let hand: [u8; 34] = [
///     4, 0, 0, 0, 0, 0, 0, 0, 0, // m
///     0, 0, 0, 0, 0, 0, 0, 0, 0, // p
///     0, 0, 0, 0, 0, 0, 0, 0, 0, // s
///     4, 3, 2, 0, 0, 0, 0, // z
/// ];
///
/// let (replacement_number_4p, necessary_tiles_4p) =
///     calculate_necessary_tiles(&hand, PlayerCount::Four)?.overall;
/// assert_eq!(replacement_number_4p, 2u8);
/// assert_eq!(necessary_tiles_4p, 0b0000000_000000000_000000000_000000110); // 23m
///
/// let (replacement_number_3p, necessary_tiles_3p) =
///     calculate_necessary_tiles(&hand, PlayerCount::Three)?.overall;
/// assert_eq!(replacement_number_3p, 3u8);
/// assert_eq!(necessary_tiles_3p, 0b1111100_111111111_111111111_100000000); // 9m123456789p123456789s34567z
/// # Ok(())
/// # }
/// ```
#[inline]
pub fn calculate_necessary_tiles(
    bingpai: &TileCounts,
    player_count: PlayerCount,
) -> Result<ByHandType<(u8, TileFlags)>, BingpaiError> {
    match player_count {
        PlayerCount::Four => calculate_for::<FourPlayer>(bingpai),
        PlayerCount::Three => calculate_for::<ThreePlayer>(bingpai),
    }
}

fn calculate_for<R: PlayerRule>(
    tile_counts: &TileCounts,
) -> Result<ByHandType<(u8, TileFlags)>, BingpaiError> {
    let bingpai = Bingpai::<R>::new(tile_counts)?;

    let standard = standard::calculate_necessary_tiles(&bingpai);
    if bingpai.num_required_bingpai_mianzi() < 4 {
        return Ok(ByHandType::standard_only(standard));
    }

    let masks = TileCountMasks::new(&bingpai);
    Ok(ByHandType::from_tiles(
        standard,
        qiduizi::calculate_necessary_tiles(&masks),
        shisanyao::calculate_necessary_tiles(&masks),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::BingpaiError;
    use crate::test_utils::FromTileCode;

    #[test]
    fn calculate_necessary_tiles_ok_standard_tenpai() {
        let bingpai = TileCounts::from_code("123m456p789s1122z");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("12z")),
                standard: (1, TileFlags::from_code("12z")),
                qiduizi: Some((5, TileFlags::from_code("123m456p789s"))),
                shisanyao: Some((9, TileFlags::from_code("9m19p1s34567z"))),
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_ok_qiduizi_tenpai() {
        let bingpai = TileCounts::from_code("1188m288p55s1177z");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("2p")),
                standard: (4, TileFlags::from_code("18m8p5s17z")),
                qiduizi: Some((1, TileFlags::from_code("2p"))),
                shisanyao: Some((10, TileFlags::from_code("9m19p19s23456z"))),
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_ok_shisanyao_tenpai() {
        let bingpai = TileCounts::from_code("19m19p19s1234567z");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("19m19p19s1234567z")),
                standard: (9, TileFlags::from_code("123789m123789p123789s1234567z")),
                qiduizi: Some((7, TileFlags::from_code("19m19p19s1234567z"))),
                shisanyao: Some((1, TileFlags::from_code("19m19p19s1234567z"))),
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_err_bingpai_empty() {
        let bingpai = TileCounts::from_code("");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert!(matches!(ret, Err(BingpaiError::InvalidTileCount(0))));
    }

    #[test]
    fn calculate_necessary_tiles_ok_bingpai_1_tile() {
        let bingpai = TileCounts::from_code("1m");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("1m")),
                standard: (1, TileFlags::from_code("1m")),
                qiduizi: None,
                shisanyao: None,
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_ok_bingpai_2_tiles() {
        let bingpai = TileCounts::from_code("2p3s");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("2p3s")),
                standard: (1, TileFlags::from_code("2p3s")),
                qiduizi: None,
                shisanyao: None,
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_err_bingpai_3_tiles() {
        let bingpai = TileCounts::from_code("2p3s7z");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert!(matches!(ret, Err(BingpaiError::InvalidTileCount(3))));
    }

    #[test]
    fn calculate_necessary_tiles_err_bingpai_15_tiles() {
        let bingpai = TileCounts::from_code("111222333444555m");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert!(matches!(ret, Err(BingpaiError::TooManyTiles(15))));
    }

    #[test]
    fn calculate_necessary_tiles_err_bingpai_5_same_tiles() {
        let bingpai = TileCounts::from_code("11111m");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Four);
        assert!(matches!(
            ret,
            Err(BingpaiError::TooManyCopies { tile: 0, count: 5 })
        ));
    }

    #[test]
    fn calculate_necessary_tiles_3_player_ok_standard_tenpai() {
        let bingpai = TileCounts::from_code("111m456p789s1122z");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Three);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("12z")),
                standard: (1, TileFlags::from_code("12z")),
                qiduizi: Some((4, TileFlags::from_code("456p789s"))),
                shisanyao: Some((9, TileFlags::from_code("9m19p1s34567z"))),
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_3_player_ok_qiduizi_tenpai() {
        let bingpai = TileCounts::from_code("1199m288p55s1177z");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Three);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("2p")),
                standard: (4, TileFlags::from_code("19m8p5s17z")),
                qiduizi: Some((1, TileFlags::from_code("2p"))),
                shisanyao: Some((9, TileFlags::from_code("19p19s23456z"))),
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_3_player_ok_shisanyao_tenpai() {
        let bingpai = TileCounts::from_code("19m19p19s1234567z");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Three);
        assert_eq!(
            ret.unwrap(),
            ByHandType {
                overall: (1, TileFlags::from_code("19m19p19s1234567z")),
                standard: (9, TileFlags::from_code("19m123789p123789s1234567z")),
                qiduizi: Some((7, TileFlags::from_code("19m19p19s1234567z"))),
                shisanyao: Some((1, TileFlags::from_code("19m19p19s1234567z"))),
            }
        );
    }

    #[test]
    fn calculate_necessary_tiles_3_player_err_bingpai_2m() {
        let bingpai = TileCounts::from_code("2m");
        let ret = calculate_necessary_tiles(&bingpai, PlayerCount::Three);
        assert!(matches!(
            ret,
            Err(BingpaiError::InvalidTileForThreePlayer(1))
        ));
    }
}
