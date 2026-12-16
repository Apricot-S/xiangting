// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use std::fmt::Debug;
use std::io::{self, Write};

pub(super) fn write_array<T: Debug>(
    w: &mut impl Write,
    name: &str,
    ty: &str,
    len: Option<&str>,
    values: &[T],
) -> io::Result<()> {
    let len = len.map_or_else(|| values.len().to_string(), str::to_owned);
    writeln!(w, "#[rustfmt::skip]")?;
    write!(w, "pub(super) static {name}: [{ty}; {len}] = [")?;
    let mut item = String::new();
    for value in values {
        use std::fmt::Write as _;
        item.clear();
        write!(item, "{value:?},").unwrap();
        item.retain(|c| c != ' ');
        w.write_all(item.as_bytes())?;
    }
    writeln!(w, "];")
}
