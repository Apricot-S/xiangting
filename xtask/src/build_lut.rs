// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

//! Deterministic pattern interning and honor -> sou -> pin -> man composition.
//! Accepts both the original packed maps and maps already converted to IDs.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

type PartialReplacementNumbers = [u8; 10];

fn unpack(v: u32) -> PartialReplacementNumbers {
    let shifts = [0, 0, 2, 5, 9, 13, 15, 18, 22, 26];
    let masks = [0, 3, 7, 15, 15, 3, 7, 15, 15, 15];
    core::array::from_fn(|i| u8::try_from((v >> shifts[i]) & masks[i]).unwrap())
}

type OptimalStates = (u16, u16);

fn combine(
    a: &PartialReplacementNumbers,
    b: &PartialReplacementNumbers,
) -> (PartialReplacementNumbers, [OptimalStates; 10]) {
    let mut numbers = [u8::MAX; 10];
    let mut backward = [(0, 0); 10];
    for (state, minimum) in numbers.iter_mut().enumerate() {
        for pair in 0..=state / 5 {
            for meld in 0..=state % 5 {
                let left = pair * 5 + meld;
                let right = state - left;
                let number = a[left] + b[right];
                if number < *minimum {
                    *minimum = number;
                    backward[state] = (0, 0);
                }
                if number == *minimum {
                    backward[state].0 |= 1 << left;
                    backward[state].1 |= 1 << right;
                }
            }
        }
    }
    (numbers, backward)
}

fn patterns(
    values: impl Iterator<Item = PartialReplacementNumbers>,
) -> Vec<PartialReplacementNumbers> {
    let result: Vec<_> = values.collect::<BTreeSet<_>>().into_iter().collect();
    assert!(result.len() <= 256, "pattern IDs must fit in u8");
    result
}

fn id(values: &[PartialReplacementNumbers], value: &PartialReplacementNumbers) -> u8 {
    u8::try_from(values.binary_search(value).unwrap()).unwrap()
}

fn dump<T: Debug>(w: &mut impl Write, name: &str, ty: &str, values: &[T]) -> io::Result<()> {
    if name.ends_with("_PATTERNS") {
        writeln!(w, "#[cfg(test)]")?;
    }
    writeln!(w, "#[rustfmt::skip]")?;
    writeln!(w, "pub(super) static {name}: [{ty}; {}] = [", values.len())?;
    for chunk in values.chunks(32) {
        for v in chunk {
            write!(w, "{v:?},")?;
        }
        writeln!(w)?;
    }
    writeln!(w, "];\n")
}

pub(super) fn write_number_map(
    w: &mut impl Write,
    name: &str,
    packed: impl Iterator<Item = u32>,
) -> io::Result<()> {
    let costs: Vec<_> = packed.map(unpack).collect();
    let dictionary = patterns(costs.iter().copied());
    dump(w, &format!("{name}_PATTERNS"), "[u8; 10]", &dictionary)?;
    let ids: Vec<_> = costs.iter().map(|c| id(&dictionary, c)).collect();
    dump(w, &format!("{name}_PATTERN_MAP"), "u8", &ids)
}

fn numbers(source: &str, name: &str) -> Vec<u32> {
    let start = source.find(&format!("static {name}:")).unwrap();
    let body = source[start..]
        .split_once("= [")
        .unwrap()
        .1
        .split_once("];")
        .unwrap()
        .0;
    body.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap())
        .collect()
}

#[allow(clippy::chunks_exact_to_as_chunks)] // as_chunks requires Rust 1.88; MSRV is 1.85.
#[allow(clippy::manual_is_multiple_of)] // is_multiple_of requires Rust 1.87.
fn read_map(path: &Path, name: &str) -> io::Result<Vec<PartialReplacementNumbers>> {
    let source = fs::read_to_string(path)?;
    if source.contains(&format!("static {name}_REPLACEMENT_NUMBER_MAP:")) {
        let packed = numbers(&source, &format!("{name}_REPLACEMENT_NUMBER_MAP"));
        let dictionary = patterns(packed.iter().copied().map(unpack));
        let start = source[..source
            .find(&format!("static {name}_REPLACEMENT_NUMBER_MAP:"))
            .unwrap()]
            .rfind("#[rustfmt::skip]")
            .unwrap();
        let end = start + source[start..].find("];").unwrap() + 2;
        let mut generated = Vec::new();
        write_number_map(&mut generated, name, packed.into_iter())?;
        let rewritten = format!(
            "{}{}{}",
            &source[..start],
            String::from_utf8(generated).unwrap(),
            source[end..].trim_start_matches('\n')
        )
        .replace(
            "NecessaryTilesMapValue, ReplacementNumberMapValue, UnnecessaryTilesMapValue",
            "NecessaryTilesMapValue, UnnecessaryTilesMapValue",
        );
        fs::write(path, rewritten)?;
        Ok(dictionary)
    } else {
        let values = numbers(&source, &format!("{name}_PATTERNS"));
        assert!(
            !values.is_empty() && values.len() % 10 == 0,
            "invalid cost dictionary"
        );
        Ok(values
            .chunks_exact(10)
            .map(|c| core::array::from_fn(|i| u8::try_from(c[i]).unwrap()))
            .collect())
    }
}

fn merge_table(
    w: &mut impl Write,
    name: &str,
    a: &[PartialReplacementNumbers],
    b: &[PartialReplacementNumbers],
) -> io::Result<Vec<PartialReplacementNumbers>> {
    let (combined, backward): (Vec<_>, Vec<_>) = a
        .iter()
        .flat_map(|x| b.iter().map(move |y| combine(x, y)))
        .unzip();
    let dictionary = patterns(combined.iter().copied());
    let ids: Vec<_> = combined.iter().map(|c| id(&dictionary, c)).collect();
    dump(w, &format!("{name}_PATTERNS"), "[u8; 10]", &dictionary)?;
    dump(w, &format!("MERGE_{name}"), "u8", &ids)?;
    dump(
        w,
        &format!("BACKWARD_{name}"),
        "[(u16, u16); 10]",
        &backward,
    )?;
    Ok(dictionary)
}

fn final_table(
    w: &mut impl Write,
    name: &str,
    a: &[PartialReplacementNumbers],
    b: &[PartialReplacementNumbers],
) -> io::Result<()> {
    // A complete hand always has a pair. Keep only states 5 through 9.
    let mut direct = Vec::<[u8; 5]>::new();
    let mut backward = Vec::<[OptimalStates; 5]>::new();
    for x in a {
        for y in b {
            let (numbers, states) = combine(x, y);
            direct.push(numbers[5..].try_into().unwrap());
            backward.push(states[5..].try_into().unwrap());
        }
    }
    dump(w, &format!("DIRECT_{name}"), "[u8; 5]", &direct)?;
    dump(w, &format!("BACKWARD_{name}"), "[(u16, u16); 5]", &backward)
}

#[allow(clippy::similar_names)] // zs and zsp name successive composition stages.
fn build(args: &[String]) -> io::Result<()> {
    let s = read_map(Path::new(&args[0]), "SHUPAI")?;
    let z = read_map(Path::new(&args[1]), "ZIPAI")?;
    let m = read_map(Path::new(&args[2]), "WANZI_19")?;
    let mut w = Vec::new();
    writeln!(
        w,
        "// SPDX-FileCopyrightText: 2026 Apricot S.\n// SPDX-License-Identifier: MIT\n// Generated by xtask build-lut; do not edit.\n"
    )?;
    writeln!(w, "pub(super) const SHUPAI_WIDTH: usize = {};", s.len())?;
    writeln!(w, "pub(super) const WANZI_19_WIDTH: usize = {};\n", m.len())?;
    let zs = merge_table(&mut w, "ZS", &z, &s)?;
    let zsp = merge_table(&mut w, "ZSP", &zs, &s)?;
    final_table(&mut w, "FOUR", &zsp, &s)?;
    final_table(&mut w, "THREE", &zsp, &m)?;
    // rustfmt removes a trailing empty line even on skipped array literals.
    assert!(w.ends_with(b"\n\n"));
    w.pop();
    fs::write(&args[3], w)
}

pub(super) fn run(args: &[String]) {
    assert_eq!(
        args.len(),
        4,
        "build-lut <SHUPAI MAP> <ZIPAI MAP> <WANZI 19 MAP> <LUT>"
    );
    build(args).unwrap();
}
