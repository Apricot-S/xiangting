// SPDX-FileCopyrightText: 2026 Apricot S.
// SPDX-License-Identifier: MIT
// This file is part of https://github.com/Apricot-S/xiangting

use std::collections::BTreeSet;
use std::path::PathBuf;

/// Partial replacement numbers
pub(super) type Costs = [u8; 10];

pub(super) struct Patterns(Vec<Costs>);

impl Patterns {
    pub(super) fn new(values: impl Iterator<Item = Costs>) -> Self {
        let result: Vec<_> = values.collect::<BTreeSet<_>>().into_iter().collect();
        assert!(result.len() <= 256, "pattern IDs must fit in u8");
        Self(result)
    }

    pub(super) fn id(&self, value: &Costs) -> u8 {
        u8::try_from(self.0.binary_search(value).unwrap()).unwrap()
    }

    pub(super) fn as_slice(&self) -> &[Costs] {
        &self.0
    }
}

pub(super) fn dictionary_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(format!("{}.csv", name.to_ascii_lowercase()))
}
