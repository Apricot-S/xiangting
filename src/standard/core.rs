// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

// Indexed by the tile total before the block and the two base-5 counts.
pub type HashBlock = [[u32; 25]; 15];

pub type ShupaiTable = [HashBlock; 4];
pub type ZipaiTable = [HashBlock; 3];

// Each Sn is a 9-bit tile mask for state n = 5 * pairs + melds.
// Bits run from high to low. Numbers mark field boundaries (upper bound exclusive).
//
// Logical layout: two 48-bit groups, each with 3 unused high bits.
//                      4 melds   3 melds   2 melds   1 meld    0 melds
//                96    93        84        75        66        57        48
// one pair       | pad |   S9    |   S8    |   S7    |   S6    |   S5    |
//                48    45        36        27        18        9         0
// no pair        | pad |   S4    |   S3    |   S2    |   S1    |   S0    |
//
// Storage: bit offsets are local to each u32. H and L denote the high and
// low parts of a split mask. The two groups meet at bit 16 of pack[1].
//
//          32    29                20                11                2   0
// pack[2]  | pad |       S9        |       S8        |       S7        |S6H|
//          32            25                16    13                4       0
// pack[1]  |     S6L     |       S5        | pad |       S4        |  S3H  |
//          32        27                18                9                 0
// pack[0]  |   S3L   |       S2        |       S1        |       S0        |
pub type PackedTileMasks = [u32; 3];
