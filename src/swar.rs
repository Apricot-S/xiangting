// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

pub(crate) const BYTE_HIGH_BIT: u8 = 1 << 7;
pub(crate) const HIGH_BITS_MASK: u64 = u64::from_le_bytes([BYTE_HIGH_BIT; 8]);
pub(crate) const TOP_BYTE_SHIFT: u32 = u64::BITS - u8::BITS;
