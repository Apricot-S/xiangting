// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

//! Deterministic pattern interning and honor -> sou -> pin -> man composition.
//! Reads suit dictionaries or migrates older generated maps.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Partial replacement numbers
type Costs = [u8; 10];

fn unpack(v: u32) -> Costs {
    let shifts = [0, 0, 2, 5, 9, 13, 15, 18, 22, 26];
    let masks = [0, 3, 7, 15, 15, 3, 7, 15, 15, 15];
    core::array::from_fn(|i| u8::try_from((v >> shifts[i]) & masks[i]).unwrap())
}

// Bits 0..10 and 16..26 represent optimal left and right states respectively.

fn combine(a: &Costs, b: &Costs) -> (Costs, [u32; 10]) {
    let mut numbers = [u8::MAX; 10];
    let mut backward = [0; 10];
    for (state, minimum) in numbers.iter_mut().enumerate() {
        for pair in 0..=state / 5 {
            for meld in 0..=state % 5 {
                let left = pair * 5 + meld;
                let right = state - left;
                let number = a[left] + b[right];
                if number < *minimum {
                    *minimum = number;
                    backward[state] = 0;
                }
                if number == *minimum {
                    backward[state] |= (1 << left) | (1 << (16 + right));
                }
            }
        }
    }
    (numbers, backward)
}

fn patterns(values: impl Iterator<Item = Costs>) -> Vec<Costs> {
    let result: Vec<_> = values.collect::<BTreeSet<_>>().into_iter().collect();
    assert!(result.len() <= 256, "pattern IDs must fit in u8");
    result
}

fn id(values: &[Costs], value: &Costs) -> u8 {
    u8::try_from(values.binary_search(value).unwrap()).unwrap()
}

fn dump<T: Debug>(w: &mut impl Write, name: &str, ty: &str, values: &[T]) -> io::Result<()> {
    writeln!(w, "#[rustfmt::skip]")?;
    write!(w, "pub(super) static {name}: [{ty}; {}] = [", values.len())?;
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

fn dictionary_path(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(format!("{}.csv", name.to_ascii_lowercase()))
}

fn save_dictionary(name: &str, dictionary: &[Costs]) -> io::Result<()> {
    let path = dictionary_path(name);
    fs::create_dir_all(path.parent().unwrap())?;
    let mut w = Vec::new();
    for row in dictionary {
        write!(w, "{}", row[0])?;
        for value in &row[1..] {
            write!(w, ",{value}")?;
        }
        writeln!(w)?;
    }
    fs::write(path, w)
}

fn read_dictionary(name: &str) -> io::Result<Vec<Costs>> {
    let source = fs::read_to_string(dictionary_path(name))?;
    let mut dictionary = Vec::new();
    for line in source.lines() {
        let row: Vec<u8> = line.split(',').map(|v| v.parse().unwrap()).collect();
        dictionary.push(
            row.try_into()
                .expect("expected ten partial replacement numbers"),
        );
    }
    assert!(!dictionary.is_empty() && dictionary.len() <= 256);
    Ok(dictionary)
}

pub(super) fn write_number_map(
    w: &mut impl Write,
    name: &str,
    packed: impl Iterator<Item = u32>,
) -> io::Result<()> {
    let costs: Vec<_> = packed.map(unpack).collect();
    let dictionary = patterns(costs.iter().copied());
    save_dictionary(name, &dictionary)?;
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

fn read_map(path: &Path, name: &str) -> io::Result<Vec<Costs>> {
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
    } else if source.contains(&format!("static {name}_PATTERNS:")) {
        let values = numbers(&source, &format!("{name}_PATTERNS"));
        let dictionary: Vec<Costs> = values
            .chunks(10)
            .map(|row| {
                let row: &[u32; 10] = row.try_into().expect("incomplete dictionary row");
                row.map(|v| u8::try_from(v).unwrap())
            })
            .collect();
        assert!((1..=256).contains(&dictionary.len()));
        save_dictionary(name, &dictionary)?;
        Ok(dictionary)
    } else if source.contains(&format!("static {name}_PATTERN_MAP:")) {
        read_dictionary(name)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("missing {name} map in {}", path.display()),
        ))
    }
}

fn merge_table(w: &mut impl Write, name: &str, a: &[Costs], b: &[Costs]) -> io::Result<Vec<Costs>> {
    let (combined, backward): (Vec<_>, Vec<_>) = a
        .iter()
        .flat_map(|x| b.iter().map(move |y| combine(x, y)))
        .unzip();
    let dictionary = patterns(combined.iter().copied());
    let ids: Vec<_> = combined.iter().map(|c| id(&dictionary, c)).collect();
    dump(w, &format!("MERGE_{name}"), "u8", &ids)?;
    dump(w, &format!("BACKWARD_{name}"), "u32", &backward.concat())?;
    Ok(dictionary)
}

fn final_table(w: &mut impl Write, name: &str, a: &[Costs], b: &[Costs]) -> io::Result<()> {
    // A complete hand always has a pair. Keep only states 5 through 9.
    let mut direct = Vec::<[u8; 5]>::new();
    let mut backward = Vec::with_capacity(5 * a.len() * b.len());
    for x in a {
        for y in b {
            let (numbers, states) = combine(x, y);
            direct.push(numbers[5..].try_into().unwrap());
            backward.extend_from_slice(&states[5..]);
        }
    }
    dump(w, &format!("DIRECT_{name}"), "[u8; 5]", &direct)?;
    dump(w, &format!("BACKWARD_{name}"), "u32", &backward)
}

#[allow(clippy::similar_names)] // zs and zsp name successive composition stages.
fn build(args: &[String]) -> io::Result<()> {
    let (s, z, m) = if args.len() == 1 {
        (
            read_dictionary("SHUPAI")?,
            read_dictionary("ZIPAI")?,
            read_dictionary("WANZI_19")?,
        )
    } else {
        (
            read_map(Path::new(&args[0]), "SHUPAI")?,
            read_map(Path::new(&args[1]), "ZIPAI")?,
            read_map(Path::new(&args[2]), "WANZI_19")?,
        )
    };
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
    fs::write(args.last().unwrap(), w)
}

pub(super) fn run(args: &[String]) {
    assert!(
        matches!(args.len(), 1 | 4),
        "build-lut [<SHUPAI MAP> <ZIPAI MAP> <WANZI 19 MAP>] <MERGE TABLE>"
    );
    build(args).unwrap();
}

#[cfg(test)]
#[path = "../../src/standard/merge_table.rs"]
mod generated;

#[cfg(test)]
mod tests {
    use super::generated::*;
    use super::{Costs, combine, patterns, read_dictionary};

    // Enumerate all child pairs independently of the generator's split loops.
    fn check_costs(a: &Costs, b: &Costs, costs: &Costs, row: &[u32]) {
        let first_state = 10 - row.len();
        for (state, &cost) in costs.iter().enumerate().skip(first_state) {
            let mut minimum = u8::MAX;
            let (mut expected_left, mut expected_right) = (0, 0);
            for (i, &a_cost) in a.iter().enumerate() {
                for (j, &b_cost) in b.iter().enumerate() {
                    if i / 5 + j / 5 != state / 5 || i % 5 + j % 5 != state % 5 {
                        continue;
                    }
                    let candidate = a_cost + b_cost;
                    if candidate < minimum {
                        minimum = candidate;
                        expected_left = 0;
                        expected_right = 0;
                    }
                    if candidate == minimum {
                        expected_left |= 1 << i;
                        expected_right |= 1 << j;
                    }
                }
            }
            assert_eq!(cost, minimum);
            let packed = row[state - first_state];
            assert_eq!(packed & 0xffff, expected_left);
            assert_eq!(packed >> 16, expected_right);
        }
    }

    fn check_table(left: &[Costs], right: &[Costs], output: &[Costs], table: &[u8], rows: &[u32]) {
        assert_eq!(table.len(), left.len() * right.len());
        assert_eq!(rows.len(), table.len() * 10);
        for (i, (a, b)) in left
            .iter()
            .flat_map(|a| right.iter().map(move |b| (a, b)))
            .enumerate()
        {
            let costs = &output[usize::from(table[i])];
            check_costs(a, b, costs, &rows[i * 10..][..10]);
        }
    }

    fn check_final_table(left: &[Costs], right: &[Costs], table: &[[u8; 5]], rows: &[u32]) {
        assert_eq!(table.len(), left.len() * right.len());
        assert_eq!(rows.len(), table.len() * 5);
        for (i, (a, b)) in left
            .iter()
            .flat_map(|a| right.iter().map(move |b| (a, b)))
            .enumerate()
        {
            let mut costs = [0; 10];
            costs[5..].copy_from_slice(&table[i]);
            check_costs(a, b, &costs, &rows[i * 5..][..5]);
        }
    }

    fn merged(left: &[Costs], right: &[Costs]) -> Vec<Costs> {
        patterns(
            left.iter()
                .flat_map(|a| right.iter().map(move |b| combine(a, b).0)),
        )
    }

    #[test]
    fn every_lut_entry_and_all_optimal_predecessors() {
        let honors = read_dictionary("ZIPAI").unwrap();
        let suited = read_dictionary("SHUPAI").unwrap();
        let terminals = read_dictionary("WANZI_19").unwrap();
        assert_eq!(SHUPAI_WIDTH, suited.len());
        assert_eq!(WANZI_19_WIDTH, terminals.len());

        let after_sou = merged(&honors, &suited);
        let after_pin = merged(&after_sou, &suited);
        check_table(&honors, &suited, &after_sou, &MERGE_ZS, &BACKWARD_ZS);
        check_table(&after_sou, &suited, &after_pin, &MERGE_ZSP, &BACKWARD_ZSP);
        check_final_table(&after_pin, &suited, &DIRECT_FOUR, &BACKWARD_FOUR);
        check_final_table(&after_pin, &terminals, &DIRECT_THREE, &BACKWARD_THREE);
    }
}
