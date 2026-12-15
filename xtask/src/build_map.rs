// SPDX-FileCopyrightText: 2024 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

mod replacement_number;

use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process;

use xiangting::standard::core::{NecessaryTilesMapValue, UnnecessaryTilesMapValue};
use xiangting::standard::hash::{hash_19m, hash_shupai, hash_zipai};
use xiangting::standard::shupai_table::SHUPAI_SIZE;
use xiangting::standard::wanzi_19_table::WANZI_19_SIZE;
use xiangting::standard::zipai_table::ZIPAI_SIZE;

use self::replacement_number::{
    get_19m_replacement_number, get_shupai_replacement_number, get_zipai_replacement_number,
};
use crate::output::dump;
use crate::pattern::{Costs, Patterns, dictionary_path};

const MAX_REPLACEMENT_NUMBER: u8 = 14;

#[derive(Default)]
struct MapValue {
    costs: Costs,
    necessary_tiles: NecessaryTilesMapValue,
    unnecessary_tiles: UnnecessaryTilesMapValue,
}

type Map = Vec<MapValue>;

fn pack_values<const N: usize>(hand: &[u8; N]) -> MapValue {
    debug_assert!([9, 7, 2].contains(&N));

    let mut pack = MapValue::default();

    for num_pair in 0..=1 {
        for num_meld in 0..=4 {
            let (replacement_number, necessary_tiles, unnecessary_tiles) = match N {
                9 => {
                    let hand9 = hand.first_chunk::<9>().unwrap();
                    let mut initial_target_hand: [u8; 9] = [0u8; 9];
                    get_shupai_replacement_number(
                        hand9,
                        num_meld,
                        num_pair,
                        0,
                        0,
                        0,
                        &mut initial_target_hand,
                        MAX_REPLACEMENT_NUMBER,
                        0,
                        0,
                    )
                }
                7 => {
                    let hand7 = hand.first_chunk::<7>().unwrap();
                    let mut initial_target_hand: [u8; 7] = [0u8; 7];
                    get_zipai_replacement_number(
                        hand7,
                        num_meld,
                        num_pair,
                        0,
                        0,
                        0,
                        &mut initial_target_hand,
                        MAX_REPLACEMENT_NUMBER,
                        0,
                        0,
                    )
                }
                2 => {
                    let full_hand = [hand[0], 0, 0, 0, 0, 0, 0, 0, hand[1]];
                    let mut initial_target_hand: [u8; 9] = [0u8; 9];
                    get_19m_replacement_number(
                        &full_hand,
                        num_meld,
                        num_pair,
                        0,
                        0,
                        0,
                        &mut initial_target_hand,
                        MAX_REPLACEMENT_NUMBER,
                        0,
                        0,
                    )
                }
                _ => unreachable!(),
            };
            pack.costs[usize::from(num_pair * 5 + num_meld)] = replacement_number;
            let necessary_tiles = u32::from(necessary_tiles);
            let unnecessary_tiles = u32::from(unnecessary_tiles);

            match (num_pair, num_meld) {
                (0, 0) => (),
                (0, 1) => pack.necessary_tiles[0] |= necessary_tiles,
                (0, 2) => pack.necessary_tiles[0] |= necessary_tiles << 9,
                (0, 3) => pack.necessary_tiles[0] |= necessary_tiles << (9 * 2),
                (0, 4) => pack.necessary_tiles[1] |= necessary_tiles,
                (1, 0) => pack.necessary_tiles[1] |= necessary_tiles << 9,
                (1, 1) => pack.necessary_tiles[1] |= necessary_tiles << (9 * 2),
                (1, 2) => pack.necessary_tiles[2] |= necessary_tiles,
                (1, 3) => pack.necessary_tiles[2] |= necessary_tiles << 9,
                (1, 4) => pack.necessary_tiles[2] |= necessary_tiles << (9 * 2),
                _ => unreachable!(),
            }

            match (num_pair, num_meld) {
                (0, 0) => pack.unnecessary_tiles[0] |= unnecessary_tiles,
                (0, 1) => pack.unnecessary_tiles[0] |= unnecessary_tiles << 9,
                (0, 2) => pack.unnecessary_tiles[0] |= unnecessary_tiles << (9 * 2),
                (0, 3) => {
                    pack.unnecessary_tiles[0] |= (unnecessary_tiles & 0x01F0) << (9 * 3 - 4);
                    pack.unnecessary_tiles[1] |= unnecessary_tiles & 0x0F;
                }
                (0, 4) => pack.unnecessary_tiles[1] |= unnecessary_tiles << 4,
                (1, 0) => pack.unnecessary_tiles[1] |= unnecessary_tiles << (4 + 9),
                (1, 1) => pack.unnecessary_tiles[1] |= unnecessary_tiles << (4 + 9 * 2),
                (1, 2) => pack.unnecessary_tiles[2] |= unnecessary_tiles,
                (1, 3) => pack.unnecessary_tiles[2] |= unnecessary_tiles << 9,
                (1, 4) => pack.unnecessary_tiles[2] |= unnecessary_tiles << (9 * 2),
                _ => unreachable!(),
            }
        }
    }

    pack
}

fn create_entry<const N: usize>(hand: &[u8; N], map: &mut Map) {
    debug_assert!([9, 7, 2].contains(&N));

    let h = match N {
        9 => hash_shupai(hand),
        7 => hash_zipai(hand),
        2 => {
            let full_hand = [hand[0], 0, 0, 0, 0, 0, 0, 0, hand[1]];
            hash_19m(&full_hand)
        }
        _ => unreachable!(),
    };
    map[h] = pack_values(hand);
}

fn build_map<const N: usize>(hand: &mut [u8; N], i: usize, n: u8, map: &mut Map) {
    debug_assert!([9, 7, 2].contains(&N));
    debug_assert!(i <= N);
    debug_assert!(n <= 14);

    if i == N {
        create_entry(hand, map);
        return;
    }

    for c in 0..=4 {
        if n + c > 14 {
            break;
        }

        hand[i] = c;
        build_map(hand, i + 1, n + c, map);
        hand[i] = 0;
    }
}

const fn map_name<const N: usize>() -> &'static str {
    match N {
        9 => "SHUPAI",
        7 => "ZIPAI",
        2 => "WANZI_19",
        _ => unreachable!(),
    }
}

fn dump_dictionary<const N: usize>(dictionary: &Patterns) -> io::Result<()> {
    let path = dictionary_path(map_name::<N>());
    fs::create_dir_all(path.parent().unwrap())?;
    let mut w = Vec::new();
    for row in dictionary.as_slice() {
        write!(w, "{}", row[0])?;
        for value in &row[1..] {
            write!(w, ",{value}")?;
        }
        writeln!(w)?;
    }
    fs::write(path, w)
}

fn dump_map<const N: usize>(map: &Map, dictionary: &Patterns, map_path: &Path) -> io::Result<()> {
    debug_assert!([9, 7, 2].contains(&N));

    let file = File::create(map_path)?;
    let mut w = BufWriter::new(file);

    writeln!(w, "// SPDX-FileCopyrightText: 2024 Apricot S.")?;
    writeln!(w, "// SPDX-License-Identifier: MIT")?;
    writeln!(
        w,
        "// This file is part of https://github.com/Apricot-S/xiangting"
    )?;
    writeln!(w)?;
    writeln!(
        w,
        "use super::core::{{NecessaryTilesMapValue, UnnecessaryTilesMapValue}};"
    )?;

    match N {
        9 => writeln!(w, "use super::shupai_table::SHUPAI_SIZE;")?,
        7 => writeln!(w, "use super::zipai_table::ZIPAI_SIZE;")?,
        2 => writeln!(w, "use super::wanzi_19_table::WANZI_19_SIZE;")?,
        _ => unreachable!(),
    }

    writeln!(w)?;
    let name = map_name::<N>();
    let ids: Vec<_> = map
        .iter()
        .map(|entry| dictionary.id(&entry.costs))
        .collect();
    dump(
        &mut w,
        &format!("{name}_PATTERN_MAP"),
        "u8",
        Some(&format!("{name}_SIZE")),
        &ids,
    )?;
    writeln!(w)?;

    writeln!(w, "#[rustfmt::skip]")?;

    match N {
        9 => write!(
            w,
            "pub(super) static SHUPAI_NECESSARY_TILES_MAP: [NecessaryTilesMapValue; SHUPAI_SIZE] = ["
        )?,
        7 => write!(
            w,
            "pub(super) static ZIPAI_NECESSARY_TILES_MAP: [NecessaryTilesMapValue; ZIPAI_SIZE] = ["
        )?,
        2 => write!(
            w,
            "pub(super) static WANZI_19_NECESSARY_TILES_MAP: [NecessaryTilesMapValue; WANZI_19_SIZE] = ["
        )?,
        _ => unreachable!(),
    }

    for entry in map {
        write!(w, "[")?;
        write!(w, "{},", entry.necessary_tiles[0])?;
        write!(w, "{},", entry.necessary_tiles[1])?;
        write!(w, "{}", entry.necessary_tiles[2])?;
        write!(w, "],")?;
    }

    writeln!(w, "];")?;

    writeln!(w)?;
    writeln!(w, "#[rustfmt::skip]")?;

    match N {
        9 => write!(
            w,
            "pub(super) static SHUPAI_UNNECESSARY_TILES_MAP: [UnnecessaryTilesMapValue; SHUPAI_SIZE] = ["
        )?,
        7 => write!(
            w,
            "pub(super) static ZIPAI_UNNECESSARY_TILES_MAP: [UnnecessaryTilesMapValue; ZIPAI_SIZE] = ["
        )?,
        2 => write!(
            w,
            "pub(super) static WANZI_19_UNNECESSARY_TILES_MAP: [UnnecessaryTilesMapValue; WANZI_19_SIZE] = ["
        )?,
        _ => unreachable!(),
    }

    for entry in map {
        write!(w, "[")?;
        write!(w, "{},", entry.unnecessary_tiles[0])?;
        write!(w, "{},", entry.unnecessary_tiles[1])?;
        write!(w, "{}", entry.unnecessary_tiles[2])?;
        write!(w, "],")?;
    }

    writeln!(w, "];")?;

    w.flush()?;

    Ok(())
}

pub fn run(args: &[String]) {
    let start = std::time::Instant::now();

    if args.len() != 3 {
        eprintln!(
            "Usage: cargo xtask build-map <PATH TO SHUPAI MAP> <PATH TO ZIPAI MAP> <PATH TO WANZI 19 MAP>"
        );
        process::exit(1);
    }

    let shupai_map_path = Path::new(&args[0]);
    let zipai_map_path = Path::new(&args[1]);
    let wanzi_19_map_path = Path::new(&args[2]);

    {
        let mut shupai_map = Map::new();
        shupai_map.resize_with(SHUPAI_SIZE, Default::default);
        let mut hand = [0u8; 9];
        build_map(&mut hand, 0, 0, &mut shupai_map);
        let shupai_dictionary = Patterns::new(shupai_map.iter().map(|entry| entry.costs));

        dump_map::<9>(&shupai_map, &shupai_dictionary, shupai_map_path)
            .expect("Failed to dump shupai map");
        dump_dictionary::<9>(&shupai_dictionary).expect("Failed to dump shupai dictionary");
    }

    {
        let mut zipai_map = Map::new();
        zipai_map.resize_with(ZIPAI_SIZE, Default::default);
        let mut hand = [0u8; 7];
        build_map(&mut hand, 0, 0, &mut zipai_map);
        let zipai_dictionary = Patterns::new(zipai_map.iter().map(|entry| entry.costs));

        dump_map::<7>(&zipai_map, &zipai_dictionary, zipai_map_path)
            .expect("Failed to dump zipai map");
        dump_dictionary::<7>(&zipai_dictionary).expect("Failed to dump zipai dictionary");
    }

    {
        let mut wanzi_19_map = Map::new();
        wanzi_19_map.resize_with(WANZI_19_SIZE, Default::default);
        let mut hand = [0u8; 2];
        build_map(&mut hand, 0, 0, &mut wanzi_19_map);
        let wanzi_19_dictionary = Patterns::new(wanzi_19_map.iter().map(|entry| entry.costs));

        dump_map::<2>(&wanzi_19_map, &wanzi_19_dictionary, wanzi_19_map_path)
            .expect("Failed to dump wanzi 19 map");
        dump_dictionary::<2>(&wanzi_19_dictionary).expect("Failed to dump wanzi 19 dictionary");
    }

    let elapsed_time = start.elapsed();
    println!("elapsed time: {elapsed_time:?}");
}
