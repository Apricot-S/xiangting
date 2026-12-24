// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::core::HashBlock;
use super::shupai_table::SHUPAI_TABLE;
use super::zipai_table::ZIPAI_TABLE;

// Each lookup adds the lexicographic rank contribution of three tile counts.
#[inline]
fn hash_blocks<const N: usize>(counts: &[u8], table: &[HashBlock; N]) -> usize {
    debug_assert_eq!(counts.len(), 3 * N);
    let mut hash = 0;
    let mut n = 0;
    for (i, block) in table.iter().enumerate() {
        let a = usize::from(counts[3 * i]);
        let b = usize::from(counts[3 * i + 1]);
        let c = usize::from(counts[3 * i + 2]);
        debug_assert!(a <= 4 && b <= 4 && c <= 4);
        debug_assert!(n + a + b + c <= 14);

        let key = a + 5 * (b + 5 * c);
        hash += block[n][key];
        n += a + b + c;
    }
    usize::try_from(hash).unwrap()
}

#[inline]
#[must_use]
pub fn hash_shupai(single_color_bingpai: &[u8]) -> usize {
    hash_blocks(single_color_bingpai, &SHUPAI_TABLE)
}

#[inline]
#[must_use]
pub fn hash_zipai(zipai_bingpai: &[u8]) -> usize {
    debug_assert_eq!(zipai_bingpai.len(), 7);
    debug_assert!(zipai_bingpai[6] <= 4);
    debug_assert!(zipai_bingpai.iter().sum::<u8>() <= 14);
    // Each smaller count of the last honor skips exactly one hand.
    hash_blocks(&zipai_bingpai[..6], &ZIPAI_TABLE) + usize::from(zipai_bingpai[6])
}

#[inline]
#[must_use]
pub fn hash_19m(wanzi_bingpai: &[u8]) -> usize {
    debug_assert_eq!(wanzi_bingpai.len(), 9);
    debug_assert!(wanzi_bingpai[0] <= 4 && wanzi_bingpai[8] <= 4);
    usize::from(wanzi_bingpai[0]) * 5 + usize::from(wanzi_bingpai[8])
}

#[cfg(test)]
mod tests {
    use super::super::shupai_table::SHUPAI_SIZE;
    use super::super::wanzi_19_table::WANZI_19_SIZE;
    use super::super::zipai_table::ZIPAI_SIZE;
    use super::*;

    // Enumerate in the lexicographic order used by the generated maps.
    // Checking the exact rank catches permutations as well as collisions.
    fn check_hashes<const N: usize>(hash: impl Fn(&[u8; N]) -> usize, size: usize) {
        let mut expected = 0;
        build_hand(0, &mut [0; N], 0, &mut |hand| {
            assert_eq!(hash(hand), expected, "hand = {hand:?}");
            expected += 1;
        });
        assert_eq!(expected, size);
    }

    fn build_hand<const N: usize>(
        i: usize,
        hand: &mut [u8; N],
        n: u8,
        check: &mut impl FnMut(&[u8; N]),
    ) {
        if i == N {
            check(hand);
            return;
        }

        for c in 0..=4.min(14 - n) {
            hand[i] = c;
            build_hand(i + 1, hand, n + c, check);
        }
    }

    #[test]
    fn test_hash_shupai() {
        check_hashes::<9>(|hand| hash_shupai(hand), SHUPAI_SIZE);
    }

    #[test]
    fn test_hash_zipai() {
        check_hashes::<7>(|hand| hash_zipai(hand), ZIPAI_SIZE);
    }

    #[test]
    fn test_hash_19m() {
        check_hashes::<2>(
            |&[first, last]| hash_19m(&[first, 0, 0, 0, 0, 0, 0, 0, last]),
            WANZI_19_SIZE,
        );
    }
}
