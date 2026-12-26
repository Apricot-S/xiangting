// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

mod backward;
mod core;
mod hash;
mod merge;
mod merge_table;
mod necessary_tiles;
mod packed_masks;
mod replacement_number;
mod shupai_map;
mod shupai_table;
mod unnecessary_tiles;
mod wanzi_19_map;
mod wanzi_19_table;
mod zipai_map;
mod zipai_table;

#[cfg(test)]
mod unpacked_masks;

pub(super) use necessary_tiles::calculate_necessary_tiles;
pub(super) use replacement_number::calculate_replacement_number;
pub(super) use unnecessary_tiles::calculate_unnecessary_tiles;
