// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

// Indexed by the tile total before the block and the two base-5 counts.
pub type HashBlock = [[u32; 25]; 15];

pub type ShupaiTable = [HashBlock; 4];
pub type ZipaiTable = [HashBlock; 3];

// Two 48-bit groups, starting at bit 0 (no pair) and bit 48 (one pair).
// Each group stores five 9-bit tile masks for 0..=4 melds,
// followed by three unused bits.
// The middle word (pack[1]) holds the last 16 bits of the no-pair group
// in bits 0..16 and the first 16 bits of the one-pair group in bits 16..32.
pub type PackedTileMasks = [u32; 3];
