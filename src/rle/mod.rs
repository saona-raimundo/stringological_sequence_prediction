//! Dynamic run-length encoded strings (Avnery 2026, §3).
//!
//! The Lempel-Ziv predictors store the Burrows-Wheeler transform of the
//! reversed history as a run-length encoded string `L = c_1^{e_1} ... c_r^{e_r}`
//! and only ever touch it through the small interface of
//! [`IncrementalRle`] (Avnery 2026, Definition 6): `rank`, `C_L` and
//! `insert`. The majority variant needs one more query, `candidate`
//! ([`AugmentedRle`], Definition 7). Drafting adds one operation the paper
//! does not have: undoing the last insertions.
//!
//! Two implementations are provided:
//!
//! * [`NaiveRle`] stores the string symbol by symbol. It is obviously correct
//!   and linear-time; it is the oracle the tests compare against.
//! * [`BTreeRle`] stores the runs in balanced trees and answers every
//!   operation in `O(log r)` time using `O(r)` words, where `r` is the number
//!   of runs.

pub mod btree;

pub use btree::{Augment, BTreeRle, DEFAULT_FANOUT, Majority, NoAug, Shape};

use crate::Symbol;

/// An incremental run-length encoded string (Avnery 2026, Definition 6).
///
/// It maintains a string `L` over the symbols, initially empty.
pub trait IncrementalRle {
    /// The length `N` of the string.
    fn len(&self) -> u64;

    /// Whether the string is empty.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `rank_c(L, i)`: the number of occurrences of `c` in `L[..i]`, for
    /// `0 <= i <= N`. The symbol does not have to occur in `L`.
    fn rank(&self, c: Symbol, i: u64) -> u64;

    /// `C_L(c)`: the number of symbols of `L` that are smaller than `c`.
    fn count_smaller(&self, c: Symbol) -> u64;

    /// Replaces `L` by `L[..i] c L[i..]`, for `0 <= i <= N`.
    fn insert(&mut self, i: u64, c: Symbol);

    /// Keeps what the last `depth` insertions changed, so that they can be
    /// undone (0, the default, keeps nothing). Not in the paper: drafters use
    /// it to take back the guesses they inserted.
    fn set_undo_depth(&mut self, depth: usize);

    /// Undoes the most recent insertion that is kept and not yet undone,
    /// which put a symbol at position `i`. The structure becomes exactly what
    /// it was before that insertion, so every query answers as it did then.
    fn undo_insert(&mut self, i: u64);

    /// `C_L(c) + rank_c(L, i)`: the quantity every backward-search step needs
    /// (Avnery 2026, Equation (1)). Implementations may answer it faster than
    /// two separate queries.
    fn lf(&self, c: Symbol, i: u64) -> u64 {
        self.count_smaller(c) + self.rank(c, i)
    }

    /// The number `r` of runs of `L`.
    fn runs(&self) -> u64;

    /// Bytes of heap memory currently held by the structure.
    fn heap_bytes(&self) -> usize;

    /// Calls `f(symbol, length)` for every run of `L`, from left to right.
    fn for_each_run(&self, f: &mut dyn FnMut(Symbol, u64));

    /// Calls `f(symbol, length)` for the runs of `L[a..b]`, cut to this
    /// range, from left to right, for `0 <= a <= b <= N`. Returns whether
    /// there were no more than `most` runs; if there are more, it calls `f`
    /// for the first `most` of them. Not in the paper: it is the faster way
    /// to count the symbols of a range with few runs.
    fn runs_in(&self, a: u64, b: u64, most: usize, f: &mut dyn FnMut(Symbol, u64)) -> bool;

    /// The string, spelled out. Linear in `N`: for tests and debugging.
    fn to_vec(&self) -> Vec<Symbol> {
        let mut out = Vec::with_capacity(self.len() as usize);
        self.for_each_run(&mut |c, e| out.extend(std::iter::repeat_n(c, e as usize)));
        out
    }
}

/// An incremental RLE structure with a range-majority query
/// (Avnery 2026, Definition 7).
pub trait AugmentedRle: IncrementalRle {
    /// A candidate for the majority symbol of `L[a..b]`, `0 <= a <= b <= N`.
    ///
    /// The guarantee is one-sided: if some symbol occurs in `L[a..b]` more
    /// than `(b - a) / 2` times, that symbol is returned. Otherwise the
    /// answer is arbitrary (any symbol, or `None`).
    fn candidate(&self, a: u64, b: u64) -> Option<Symbol>;
}

/// The string stored symbol by symbol: the reference implementation.
///
/// Every operation takes time linear in the length of the string. The
/// `candidate` query is exact: it returns the strict majority symbol of the
/// range if there is one, and `None` otherwise.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NaiveRle {
    data: Vec<Symbol>,
}

impl NaiveRle {
    /// The empty string.
    pub fn new() -> Self {
        Self::default()
    }

    /// The string as a slice.
    pub fn as_slice(&self) -> &[Symbol] {
        &self.data
    }
}

impl IncrementalRle for NaiveRle {
    fn len(&self) -> u64 {
        self.data.len() as u64
    }

    fn rank(&self, c: Symbol, i: u64) -> u64 {
        self.data[..i as usize].iter().filter(|&&d| d == c).count() as u64
    }

    fn count_smaller(&self, c: Symbol) -> u64 {
        self.data.iter().filter(|&&d| d < c).count() as u64
    }

    fn insert(&mut self, i: u64, c: Symbol) {
        self.data.insert(i as usize, c);
    }

    /// Nothing to keep: the string is the whole structure.
    fn set_undo_depth(&mut self, _depth: usize) {}

    fn undo_insert(&mut self, i: u64) {
        self.data.remove(i as usize);
    }

    fn runs(&self) -> u64 {
        crate::bwt::runs(&self.data) as u64
    }

    fn heap_bytes(&self) -> usize {
        self.data.capacity() * std::mem::size_of::<Symbol>()
    }

    fn for_each_run(&self, f: &mut dyn FnMut(Symbol, u64)) {
        let mut i = 0;
        while i < self.data.len() {
            let mut j = i;
            while j < self.data.len() && self.data[j] == self.data[i] {
                j += 1;
            }
            f(self.data[i], (j - i) as u64);
            i = j;
        }
    }

    fn runs_in(&self, a: u64, b: u64, most: usize, f: &mut dyn FnMut(Symbol, u64)) -> bool {
        let runs: Vec<&[Symbol]> = self.data[a as usize..b as usize].chunk_by(|c, d| c == d).collect();
        for run in runs.iter().take(most) {
            f(run[0], run.len() as u64);
        }
        runs.len() <= most
    }

    fn to_vec(&self) -> Vec<Symbol> {
        self.data.clone()
    }
}

impl AugmentedRle for NaiveRle {
    fn candidate(&self, a: u64, b: u64) -> Option<Symbol> {
        strict_majority(&self.data[a as usize..b as usize])
    }
}

/// The symbol that occupies more than half of `window`, if there is one.
pub fn strict_majority(window: &[Symbol]) -> Option<Symbol> {
    let mut counts = std::collections::BTreeMap::new();
    for &c in window {
        *counts.entry(c).or_insert(0usize) += 1;
    }
    counts.into_iter().find(|&(_, k)| 2 * k > window.len()).map(|(c, _)| c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naive_structure_behaves_like_a_string() {
        let mut l = NaiveRle::new();
        for (i, c) in [(0, 5), (0, 3), (2, 5), (1, 5), (4, 9)] {
            l.insert(i, c);
        }
        assert_eq!(l.as_slice(), &[3, 5, 5, 5, 9]);
        assert_eq!(l.len(), 5);
        assert_eq!(l.runs(), 3);
        assert_eq!(l.rank(5, 0), 0);
        assert_eq!(l.rank(5, 3), 2);
        assert_eq!(l.rank(5, 5), 3);
        assert_eq!(l.rank(7, 5), 0);
        assert_eq!(l.count_smaller(5), 1);
        assert_eq!(l.count_smaller(6), 4);
        assert_eq!(l.count_smaller(100), 5);
        assert_eq!(l.lf(5, 3), 3);
        assert_eq!(l.candidate(0, 5), Some(5));
        assert_eq!(l.candidate(0, 2), None);
        assert_eq!(l.candidate(2, 2), None);
        let mut runs = Vec::new();
        l.for_each_run(&mut |c, e| runs.push((c, e)));
        assert_eq!(runs, vec![(3, 1), (5, 3), (9, 1)]);
        for (a, b, most, expected) in [
            (0, 5, 3, vec![(3, 1), (5, 3), (9, 1)]),
            (0, 5, 2, vec![(3, 1), (5, 3)]),
            (2, 5, 2, vec![(5, 2), (9, 1)]),
            (2, 3, 1, vec![(5, 1)]),
            (4, 4, 0, vec![]),
        ] {
            let mut runs = Vec::new();
            let all = l.runs_in(a, b, most, &mut |c, e| runs.push((c, e)));
            assert_eq!((all, runs), ((a, b, most) != (0, 5, 2), expected), "{a}..{b}, {most}");
        }
    }
}
