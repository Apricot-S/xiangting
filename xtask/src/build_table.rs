// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process;

// suffixes[i][n] counts completions after tile i, with n tiles already used.
// After the last tile there is exactly one completion: the empty suffix.
fn suffix_counts<const N: usize>() -> [[u32; 15]; N] {
    let mut suffixes = [[1; 15]; N];
    for i in (0..N - 1).rev() {
        for n in 0..=14 {
            suffixes[i][n] = suffixes[i + 1][n..=(n + 4).min(14)].iter().sum();
        }
    }
    suffixes
}

// Count hands skipped in lexicographic order by choosing these three counts.
// The first tile is the least significant base-5 digit of the lookup key.
fn block_rank(suffixes: &[[u32; 15]], mut n: usize, mut key: usize) -> u32 {
    let mut rank = 0;
    for row in suffixes {
        let count = key % 5;
        key /= 5;
        if n + count > 14 {
            return 0; // Unreachable for a validated hand.
        }
        rank += row[n..n + count].iter().sum::<u32>();
        n += count;
    }
    rank
}

fn dump_table<const N: usize>(path: &Path, name: &str, size: u32) -> io::Result<()> {
    let suffixes = suffix_counts::<N>();
    assert_eq!(suffixes[0][..=4].iter().sum::<u32>(), size);

    let mut w = BufWriter::new(File::create(path)?);
    let prefix = name.to_ascii_uppercase();
    writeln!(w, "// SPDX-FileCopyrightText: 2024 Apricot S.")?;
    writeln!(w, "// SPDX-License-Identifier: MIT")?;
    writeln!(
        w,
        "// This file is part of https://github.com/Apricot-S/xiangting"
    )?;
    writeln!(w)?;
    writeln!(w, "use super::core::{name}Table;")?;
    writeln!(w)?;
    writeln!(w, "pub const {prefix}_SIZE: usize = {size};")?;
    writeln!(w)?;
    writeln!(w, "#[rustfmt::skip]")?;
    writeln!(w, "pub static {prefix}_TABLE: {name}Table = [")?;
    // The seventh honor is handled directly by hash_zipai.
    for i in 0..N / 3 {
        let block = &suffixes[3 * i..3 * i + 3];
        writeln!(w, "    [ // block {i}")?;
        for n in 0..=14 {
            write!(w, "        [")?;
            for key in 0..125 {
                if key != 0 {
                    write!(w, ",")?;
                }
                write!(w, "{}", block_rank(block, n, key))?;
            }
            writeln!(w, "], // n = {n}")?;
        }
        writeln!(w, "    ],")?;
    }
    writeln!(w, "];")?;
    w.flush()
}

pub fn run(args: &[String]) {
    let [shupai, zipai] = args else {
        eprintln!("Usage: xtask build-table <PATH TO SHUPAI TABLE> <PATH TO ZIPAI TABLE>");
        process::exit(1);
    };

    dump_table::<9>(Path::new(shupai), "Shupai", 405_350).expect("Failed to dump shupai table");
    dump_table::<7>(Path::new(zipai), "Zipai", 43_130).expect("Failed to dump zipai table");
}
