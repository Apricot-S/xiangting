// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

//! Compose suit dictionaries in honor -> sou -> pin -> man order.

use std::fs;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process;

use crate::output::write_array;
use crate::pattern::{Costs, Patterns, dictionary_path};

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

fn merge_table(w: &mut impl Write, name: &str, a: &[Costs], b: &[Costs]) -> io::Result<Patterns> {
    let (combined, backward): (Vec<_>, Vec<_>) = a
        .iter()
        .flat_map(|x| b.iter().map(move |y| combine(x, y)))
        .unzip();
    let dictionary = Patterns::new(combined.iter().copied());
    let ids: Vec<_> = combined.iter().map(|c| dictionary.id(c)).collect();
    write_array(w, &format!("MERGE_{name}"), "u8", None, &ids)?;
    writeln!(w)?;
    write_array(
        w,
        &format!("BACKWARD_{name}"),
        "u32",
        None,
        &backward.concat(),
    )?;
    Ok(dictionary)
}

fn final_table(w: &mut impl Write, name: &str, a: &[Costs], b: &[Costs]) -> io::Result<()> {
    // A complete hand always has a pair. Keep only states 5 through 9.
    let mut replacement_numbers = Vec::<[u8; 5]>::new();
    let mut backward = Vec::with_capacity(5 * a.len() * b.len());
    for x in a {
        for y in b {
            let (numbers, states) = combine(x, y);
            replacement_numbers.push(numbers[5..].try_into().unwrap());
            backward.extend_from_slice(&states[5..]);
        }
    }
    write_array(
        w,
        &format!("REPLACEMENT_NUMBERS_{name}"),
        "[u8; 5]",
        None,
        &replacement_numbers,
    )?;
    writeln!(w)?;
    write_array(w, &format!("BACKWARD_{name}"), "u32", None, &backward)
}

#[allow(clippy::similar_names)] // zs and zsp name successive composition stages.
fn build(path: &Path) -> io::Result<()> {
    let s = read_dictionary("SHUPAI")?;
    let z = read_dictionary("ZIPAI")?;
    let m = read_dictionary("WANZI_19")?;

    let mut w = BufWriter::new(fs::File::create(path)?);
    writeln!(w, "// SPDX-FileCopyrightText: 2026 Apricot S.")?;
    writeln!(w, "// SPDX-License-Identifier: MIT")?;
    writeln!(
        w,
        "// This file is part of https://github.com/Apricot-S/xiangting"
    )?;
    writeln!(w)?;

    writeln!(w, "pub(super) const SHUPAI_WIDTH: usize = {};", s.len())?;
    writeln!(w, "pub(super) const WANZI_19_WIDTH: usize = {};", m.len())?;
    writeln!(w)?;

    let zs = merge_table(&mut w, "ZS", &z, &s)?;
    writeln!(w)?;
    let zsp = merge_table(&mut w, "ZSP", zs.as_slice(), &s)?;
    writeln!(w)?;

    final_table(&mut w, "FOUR", zsp.as_slice(), &s)?;
    writeln!(w)?;
    final_table(&mut w, "THREE", zsp.as_slice(), &m)?;

    w.flush()
}

pub(super) fn run(args: &[String]) {
    let [path] = args else {
        eprintln!("Usage: xtask build-merge-table <PATH TO MERGE TABLE>");
        process::exit(1);
    };
    build(Path::new(path)).unwrap();
}

#[cfg(test)]
#[path = "../../src/standard/merge_table.rs"]
mod generated;

#[cfg(test)]
mod tests {
    use super::generated::*;
    use super::{Costs, Patterns, combine, read_dictionary};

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

    fn merged(left: &[Costs], right: &[Costs]) -> Patterns {
        Patterns::new(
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
        let after_pin = merged(after_sou.as_slice(), &suited);
        check_table(
            &honors,
            &suited,
            after_sou.as_slice(),
            &MERGE_ZS,
            &BACKWARD_ZS,
        );
        check_table(
            after_sou.as_slice(),
            &suited,
            after_pin.as_slice(),
            &MERGE_ZSP,
            &BACKWARD_ZSP,
        );
        check_final_table(
            after_pin.as_slice(),
            &suited,
            &REPLACEMENT_NUMBERS_FOUR,
            &BACKWARD_FOUR,
        );
        check_final_table(
            after_pin.as_slice(),
            &terminals,
            &REPLACEMENT_NUMBERS_THREE,
            &BACKWARD_THREE,
        );
    }
}
