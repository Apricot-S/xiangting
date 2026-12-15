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
        let index = self.0.binary_search(value).expect("unknown pattern");
        u8::try_from(index).unwrap()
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

#[cfg(test)]
mod tests {
    use super::Patterns;

    #[test]
    fn empty_input() {
        let patterns = Patterns::new(std::iter::empty());
        assert_eq!(patterns.as_slice().len(), 0);
    }

    #[test]
    fn assigns_ids_in_lexicographic_order_after_deduplication() {
        let a = [0; 10];
        let b = [0, 0, 0, 0, 0, 0, 0, 0, 0, 2];
        let c = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let patterns = Patterns::new([c, b, a, b].into_iter());

        assert_eq!(patterns.as_slice(), &[a, b, c]);
        assert_eq!(patterns.id(&a), 0);
        assert_eq!(patterns.id(&b), 1);
        assert_eq!(patterns.id(&c), 2);
    }

    #[test]
    fn accepts_256_unique_patterns_with_duplicates() {
        let values = (0..=u8::MAX).map(|i| [i; 10]);
        let patterns = Patterns::new(values.chain([[0; 10]]));

        assert_eq!(patterns.as_slice().len(), 256);
        assert_eq!(patterns.id(&[u8::MAX; 10]), u8::MAX);
    }

    #[test]
    #[should_panic(expected = "pattern IDs must fit in u8")]
    fn rejects_257_unique_patterns() {
        let values = (0..=u8::MAX).map(|i| [i; 10]);
        Patterns::new(values.chain([[0, 1, 0, 0, 0, 0, 0, 0, 0, 0]]));
    }

    #[test]
    #[should_panic(expected = "unknown pattern")]
    fn id_panics_for_unknown_pattern() {
        let patterns = Patterns::new([[0; 10]].into_iter());
        patterns.id(&[1; 10]);
    }
}
