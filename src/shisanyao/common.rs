// SPDX-FileCopyrightText: 2025 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use crate::tile::TileFlags;

pub(super) const YAOJIUPAI_INDICES: [usize; 13] = [0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];

pub(super) const YAOJIUPAI_MASKS: TileFlags = {
    let mut mask = 0;
    let mut i = 0;
    while i < YAOJIUPAI_INDICES.len() {
        mask |= 1 << YAOJIUPAI_INDICES[i];
        i += 1;
    }
    mask
};
