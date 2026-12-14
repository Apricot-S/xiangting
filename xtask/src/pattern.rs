// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::io::{self, Write};
use std::path::PathBuf;

/// Partial replacement numbers
pub(super) type Costs = [u8; 10];

pub(super) fn patterns(values: impl Iterator<Item = Costs>) -> Vec<Costs> {
    let result: Vec<_> = values.collect::<BTreeSet<_>>().into_iter().collect();
    assert!(result.len() <= 256, "pattern IDs must fit in u8");
    result
}

pub(super) fn id(values: &[Costs], value: &Costs) -> u8 {
    u8::try_from(values.binary_search(value).unwrap()).unwrap()
}

pub(super) fn dump<T: Debug>(
    w: &mut impl Write,
    name: &str,
    ty: &str,
    values: &[T],
) -> io::Result<()> {
    dump_with_len(w, name, ty, values.len(), values)
}

pub(super) fn dump_with_len<T: Debug>(
    w: &mut impl Write,
    name: &str,
    ty: &str,
    len: impl std::fmt::Display,
    values: &[T],
) -> io::Result<()> {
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
    writeln!(w, "];\n")
}

pub(super) fn dictionary_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(format!("{}.csv", name.to_ascii_lowercase()))
}
