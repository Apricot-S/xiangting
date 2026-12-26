// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::by_hand_type::ByHandType;
use super::qiduizi;
use super::shisanyao;
use super::standard;
use crate::bingpai::{Bingpai, BingpaiError, FourPlayer, PlayerRule, ThreePlayer};
use crate::config::PlayerCount;
use crate::tile::TileCounts;
use crate::tile_count_summary::TileCountSummary;

/// Calculates the replacement number (= xiàngtīng number + 1) for a given hand.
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
/// # use xiangting::{PlayerCount, calculate_replacement_number};
/// # fn main() -> Result<(), BingpaiError> {
/// // 123m456p789s11222z
/// let hand: [u8; 34] = [
///     1, 1, 1, 0, 0, 0, 0, 0, 0, // m
///     0, 0, 0, 1, 1, 1, 0, 0, 0, // p
///     0, 0, 0, 0, 0, 0, 1, 1, 1, // s
///     2, 3, 0, 0, 0, 0, 0, // z
/// ];
///
/// let replacement_number = calculate_replacement_number(&hand, PlayerCount::Four)?.overall;
/// assert_eq!(replacement_number, 0u8);
/// # Ok(())
/// # }
/// ```
///
/// In three-player mahjong, the tiles from 2m (二萬) to 8m (八萬) are not used.
///
/// ```
/// # use xiangting::BingpaiError;
/// # use xiangting::{PlayerCount, calculate_replacement_number};
/// # fn main() -> Result<(), BingpaiError> {
/// // 1111m111122233z
/// let hand: [u8; 34] = [
///     4, 0, 0, 0, 0, 0, 0, 0, 0, // m
///     0, 0, 0, 0, 0, 0, 0, 0, 0, // p
///     0, 0, 0, 0, 0, 0, 0, 0, 0, // s
///     4, 3, 2, 0, 0, 0, 0, // z
/// ];
///
/// let replacement_number_4p = calculate_replacement_number(&hand, PlayerCount::Four)?.overall;
/// assert_eq!(replacement_number_4p, 2u8);
///
/// let replacement_number_3p = calculate_replacement_number(&hand, PlayerCount::Three)?.overall;
/// assert_eq!(replacement_number_3p, 3u8);
/// # Ok(())
/// # }
/// ```
#[inline]
pub fn calculate_replacement_number(
    bingpai: &TileCounts,
    player_count: PlayerCount,
) -> Result<ByHandType<u8>, BingpaiError> {
    match player_count {
        PlayerCount::Four => calculate_for::<FourPlayer>(bingpai),
        PlayerCount::Three => calculate_for::<ThreePlayer>(bingpai),
    }
}

fn calculate_for<R: PlayerRule>(tile_counts: &TileCounts) -> Result<ByHandType<u8>, BingpaiError> {
    let bingpai = Bingpai::<R>::new(tile_counts)?;

    let standard = standard::calculate_replacement_number(&bingpai);
    if bingpai.num_required_bingpai_mianzi() < 4 {
        return Ok(ByHandType::standard_only(standard));
    }

    let summary = TileCountSummary::new(&bingpai);
    Ok(ByHandType::from_numbers(
        standard,
        qiduizi::calculate_replacement_number(&summary),
        shisanyao::calculate_replacement_number(&summary),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingpai::BingpaiError;
    use crate::test_utils::FromTileCode;

    #[test]
    fn calculate_replacement_number_ok_standard_tenpai() {
        let bingpai = TileCounts::from_code("123m456p789s1122z");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 1,
                qiduizi: Some(5),
                shisanyao: Some(9),
            }
        );
    }

    #[test]
    fn calculate_replacement_number_ok_qiduizi_tenpai() {
        let bingpai = TileCounts::from_code("1188m288p55s1177z");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 4,
                qiduizi: Some(1),
                shisanyao: Some(10),
            }
        );
    }

    #[test]
    fn calculate_replacement_number_ok_shisanyao_tenpai() {
        let bingpai = TileCounts::from_code("19m19p19s1234567z");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 9,
                qiduizi: Some(7),
                shisanyao: Some(1),
            }
        );
    }

    #[test]
    fn calculate_replacement_number_err_bingpai_empty() {
        let bingpai = TileCounts::from_code("");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert!(matches!(
            replacement_number,
            Err(BingpaiError::InvalidTileCount(0))
        ));
    }

    #[test]
    fn calculate_replacement_number_ok_bingpai_1_tile() {
        let bingpai = TileCounts::from_code("1m");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 1,
                qiduizi: None,
                shisanyao: None,
            }
        );
    }

    #[test]
    fn calculate_replacement_number_ok_bingpai_2_tiles() {
        let bingpai = TileCounts::from_code("2p3s");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 1,
                qiduizi: None,
                shisanyao: None,
            }
        );
    }

    #[test]
    fn calculate_replacement_number_err_bingpai_3_tiles() {
        let bingpai = TileCounts::from_code("2p3s7z");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert!(matches!(
            replacement_number,
            Err(BingpaiError::InvalidTileCount(3))
        ));
    }

    #[test]
    fn calculate_replacement_number_err_bingpai_15_tiles() {
        let bingpai = TileCounts::from_code("111222333444555m");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert!(matches!(
            replacement_number,
            Err(BingpaiError::TooManyTiles(15))
        ));
    }

    #[test]
    fn calculate_replacement_number_err_bingpai_5_same_tiles() {
        let bingpai = TileCounts::from_code("11111m");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Four);
        assert!(matches!(
            replacement_number,
            Err(BingpaiError::TooManyCopies { tile: 0, count: 5 })
        ));
    }

    #[test]
    fn calculate_replacement_number_3_player_ok_standard_tenpai() {
        let bingpai = TileCounts::from_code("111m456p789s1122z");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Three);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 1,
                qiduizi: Some(4),
                shisanyao: Some(9),
            }
        );
    }

    #[test]
    fn calculate_replacement_number_3_player_ok_qiduizi_tenpai() {
        let bingpai = TileCounts::from_code("1199m288p55s1177z");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Three);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 4,
                qiduizi: Some(1),
                shisanyao: Some(9),
            }
        );
    }

    #[test]
    fn calculate_replacement_number_3_player_ok_shisanyao_tenpai() {
        let bingpai = TileCounts::from_code("19m19p19s1234567z");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Three);
        assert_eq!(
            replacement_number.unwrap(),
            ByHandType {
                overall: 1,
                standard: 9,
                qiduizi: Some(7),
                shisanyao: Some(1),
            }
        );
    }

    #[test]
    fn calculate_replacement_number_3_player_err_bingpai_2m() {
        let bingpai = TileCounts::from_code("2m");
        let replacement_number = calculate_replacement_number(&bingpai, PlayerCount::Three);
        assert!(matches!(
            replacement_number,
            Err(BingpaiError::InvalidTileForThreePlayer(1))
        ));
    }
}
