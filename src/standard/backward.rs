// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use super::merge_table::{BACKWARD_HIGH, BACKWARD_LOW, BACKWARD_MIDDLE};

// From least to most significant, the three IDs occupy 7, 5 and 11 bits.
// They identify rows of precomputed unions for states 0..5, 5..7 and 7..10.
#[inline]
pub(super) fn backward(entry: u32, needed: u16) -> u32 {
    let low = (entry & 0x7f) as usize;
    let middle = ((entry >> 7) & 0x1f) as usize;
    let high = ((entry >> 12) & 0x7ff) as usize;

    let mask = usize::from(needed);
    BACKWARD_LOW[(low << 5) | (mask & 0b11111)]
        | BACKWARD_MIDDLE[(middle << 2) | ((mask >> 5) & 0b11)]
        | BACKWARD_HIGH[(high << 3) | ((mask >> 7) & 0b111)]
}
