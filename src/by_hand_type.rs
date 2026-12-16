// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use crate::TileFlags;

/// Overall and per-hand-type values for a single hand.
///
/// Each value is a replacement number or a pair of a replacement number and tile flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByHandType<T> {
    /// Minimum replacement number and, when present, the union of tile flags
    /// for all hand types that attain that minimum.
    pub overall: T,
    /// Value for a standard hand.
    pub standard: T,
    /// Value for seven pairs, or `None` for fewer than 13 concealed tiles.
    pub seven_pairs: Option<T>,
    /// Value for thirteen orphans, or `None` for fewer than 13 concealed tiles.
    pub thirteen_orphans: Option<T>,
}

impl ByHandType<u8> {
    pub(crate) fn from_numbers(standard: u8, seven_pairs: u8, thirteen_orphans: u8) -> Self {
        Self {
            overall: standard.min(seven_pairs).min(thirteen_orphans),
            standard,
            seven_pairs: (seven_pairs != u8::MAX).then_some(seven_pairs),
            thirteen_orphans: (thirteen_orphans != u8::MAX).then_some(thirteen_orphans),
        }
    }
}

impl ByHandType<(u8, TileFlags)> {
    pub(crate) fn from_tiles(
        standard: (u8, TileFlags),
        seven_pairs: (u8, TileFlags),
        thirteen_orphans: (u8, TileFlags),
    ) -> Self {
        let minimum = standard.0.min(seven_pairs.0).min(thirteen_orphans.0);
        let mut tiles = 0;
        for (number, flags) in [standard, seven_pairs, thirteen_orphans] {
            if number == minimum {
                tiles |= flags;
            }
        }
        Self {
            overall: (minimum, tiles),
            standard,
            seven_pairs: (seven_pairs.0 != u8::MAX).then_some(seven_pairs),
            thirteen_orphans: (thirteen_orphans.0 != u8::MAX).then_some(thirteen_orphans),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_utils::FromTileCode;
    use crate::{
        PlayerCount, TileCounts, TileFlags, calculate_necessary_tiles,
        calculate_replacement_number, calculate_unnecessary_tiles,
    };

    #[test]
    fn tied_hand_types_keep_their_own_waits() {
        let hand = TileCounts::from_code("1122334455667p");
        let numbers = calculate_replacement_number(&hand, PlayerCount::Four).unwrap();
        assert_eq!(numbers.standard, 1);
        assert_eq!(numbers.seven_pairs, Some(1));
        assert_eq!(numbers.thirteen_orphans, Some(12));
        assert_eq!(numbers.overall, 1);

        let waits = calculate_necessary_tiles(&hand, PlayerCount::Four).unwrap();
        assert_eq!(waits.standard, (1, TileFlags::from_code("147p")));
        assert_eq!(waits.seven_pairs, Some((1, TileFlags::from_code("7p"))));
        assert_eq!(
            waits.thirteen_orphans,
            Some((12, TileFlags::from_code("19m9p19s1234567z")))
        );
        assert_eq!(waits.overall, waits.standard);
    }

    #[test]
    fn discards_include_non_minimal_hand_types_separately() {
        let hand = TileCounts::from_code("11223344556678p");
        let discards = calculate_unnecessary_tiles(&hand, PlayerCount::Three).unwrap();
        assert_eq!(discards.seven_pairs, Some((1, TileFlags::from_code("78p"))));
        assert_eq!(
            discards.thirteen_orphans,
            Some((12, TileFlags::from_code("2345678p")))
        );
        assert_eq!(discards.overall.0, 1);
        assert_eq!(
            discards.overall.1,
            discards.standard.1 | TileFlags::from_code("78p")
        );
    }

    #[test]
    fn short_hands_only_have_a_standard_value() {
        fn check<T: PartialEq + core::fmt::Debug>(values: &super::ByHandType<T>) {
            assert_eq!(values.overall, values.standard);
            assert_eq!(values.seven_pairs, None);
            assert_eq!(values.thirteen_orphans, None);
        }

        let hand = TileCounts::from_code("123p456s1122z");
        check(&calculate_replacement_number(&hand, PlayerCount::Four).unwrap());
        check(&calculate_necessary_tiles(&hand, PlayerCount::Four).unwrap());
        check(&calculate_unnecessary_tiles(&hand, PlayerCount::Four).unwrap());
    }
}
