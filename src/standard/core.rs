// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

// Indexed by the tile total before the block and the two base-5 counts.
pub type HashBlock = [[u32; 25]; 15];

pub type ShupaiTable = [HashBlock; 4];
pub type ZipaiTable = [HashBlock; 3];

// Each element contains the following structure:
//
// Index [0]:
//  0- 8 Bits: Necessary tiles of 0 pair 1 melds
//  9-17 Bits: Necessary tiles of 0 pair 2 melds
// 18-26 Bits: Necessary tiles of 0 pair 3 melds
// 27-31 Bits: Unused
//
// Index [1]:
//  0- 8 Bits: Necessary tiles of 0 pair 4 melds
//  9-17 Bits: Necessary tiles of 1 pair 0 melds
// 18-26 Bits: Necessary tiles of 1 pair 1 melds
// 27-31 Bits: Unused
//
// Index [2]:
//  0- 8 Bits: Necessary tiles of 1 pair 2 melds
//  9-17 Bits: Necessary tiles of 1 pair 3 melds
// 18-26 Bits: Necessary tiles of 1 pair 4 melds
// 27-31 Bits: Unused
pub type NecessaryTilesMapValue = [u32; 3];

// Two 48-bit groups, starting at bit 0 (no pair) and bit 48 (one pair).
// Each group stores five 9-bit unnecessary tile masks for 0..=4 melds,
// followed by three unused bits. Word 1 straddles the two groups.
pub type UnnecessaryTilesMapValue = [u32; 3];
