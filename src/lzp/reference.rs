//! LZP computed the slow, obvious way: the oracles for the tests.
//!
//! [`DefinitionLzp`] recomputes everything from the history at every round,
//! reading the definition literally. [`VoterListLzp`] keeps the list of
//! voters of the current phrase and updates it symbol by symbol, as in the
//! description of the update rule in Kosoy 2026a, §4.3; it is fast enough to
//! follow long structured sequences.
//!
//! Neither shares any code with the RLBWT implementation.

use std::collections::{BTreeMap, BTreeSet};

use crate::lz77;
use crate::{Predictor, Symbol};

/// The canonical choice among tied symbols, shared by every LZP
/// implementation in this crate so that their outputs can be compared.
///
/// The *candidates* are the symbols `0..sigma` of the declared alphabet
/// (`sigma = 0` if none was declared) together with the symbols seen so far.
/// The prediction is the candidate with the most votes, the smallest such
/// symbol in case of a tie. With a declared alphabet this is exactly the
/// loop of Kosoy 2026a, Algorithm 7.
pub(crate) fn canonical_choice(votes: &BTreeMap<Symbol, u64>, sigma: u32, seen: &BTreeSet<Symbol>) -> Option<Symbol> {
    let mut best: Option<(u64, Symbol)> = None;
    for (&c, &v) in votes {
        if v > 0 && best.is_none_or(|(most, _)| v > most) {
            best = Some((v, c));
        }
    }
    match best {
        Some((_, c)) => Some(c),
        // Nobody votes: every candidate is tied, take the smallest.
        None if sigma > 0 => Some(0),
        None => seen.first().copied(),
    }
}

/// LZP read off its definition (Kosoy 2026a, §4.3; Avnery 2026, Definition 3).
///
/// At every round: factorize the whole history, take its last phrase `P`,
/// find every earlier occurrence of `P`, and let each one vote for the symbol
/// that follows it. Cubic time per round in the worst case.
#[derive(Debug, Clone, Default)]
pub struct DefinitionLzp {
    history: Vec<Symbol>,
    sigma: u32,
    seen: BTreeSet<Symbol>,
}

impl DefinitionLzp {
    /// A predictor for an alphabet that is not known in advance.
    pub fn new() -> Self {
        Self::default()
    }

    /// A predictor for the alphabet `0..sigma`.
    pub fn with_alphabet(sigma: u32) -> Self {
        DefinitionLzp { sigma, ..Self::default() }
    }

    /// The symbols revealed so far.
    pub fn history(&self) -> &[Symbol] {
        &self.history
    }

    /// The last phrase of the LZ77 factorization of the history (empty for
    /// the empty history).
    pub fn last_phrase(&self) -> &[Symbol] {
        match lz77::factorize_naive(&self.history).last() {
            Some(f) => &self.history[f.start..],
            None => &[],
        }
    }

    /// The number of phrases of the LZ77 factorization of the history.
    pub fn phrases(&self) -> u64 {
        lz77::factorize_naive(&self.history).len() as u64
    }

    /// The votes `v_H(P, c) = occ_H(P c)`: for every symbol `c` with at least
    /// one vote, the number of earlier occurrences of the last phrase `P`
    /// that are followed by `c`.
    pub fn votes(&self) -> BTreeMap<Symbol, u64> {
        let phrase = self.last_phrase();
        let (t, k) = (self.history.len(), phrase.len());
        let mut votes = BTreeMap::new();
        if k == 0 {
            return votes;
        }
        // The voters are the positions j < t - k with x[j..j + k] = P.
        for j in 0..t - k {
            if &self.history[j..j + k] == phrase {
                *votes.entry(self.history[j + k]).or_insert(0) += 1;
            }
        }
        votes
    }
}

impl Predictor for DefinitionLzp {
    fn predict(&self) -> Option<Symbol> {
        canonical_choice(&self.votes(), self.sigma, &self.seen)
    }

    fn update(&mut self, symbol: Symbol) {
        self.history.push(symbol);
        self.seen.insert(symbol);
    }
}

/// LZP with an explicit list of voters (Kosoy 2026a, §4.3, "Update rule").
///
/// The voters of the current phrase are kept as a list of positions. When a
/// symbol arrives, the voters that predicted it survive; if none does, a new
/// phrase starts and its voters are the earlier occurrences of the symbol.
/// Each round costs time proportional to the number of voters, and starting
/// a phrase costs a scan of the history.
#[derive(Debug, Clone, Default)]
pub struct VoterListLzp {
    history: Vec<Symbol>,
    sigma: u32,
    seen: BTreeSet<Symbol>,
    /// Where the current phrase starts.
    phrase_start: usize,
    /// Starting positions of the earlier occurrences of the current phrase.
    voters: Vec<usize>,
    phrases: u64,
}

impl VoterListLzp {
    /// A predictor for an alphabet that is not known in advance.
    pub fn new() -> Self {
        Self::default()
    }

    /// A predictor for the alphabet `0..sigma`.
    pub fn with_alphabet(sigma: u32) -> Self {
        VoterListLzp { sigma, ..Self::default() }
    }

    /// The number of phrases started so far.
    pub fn phrases(&self) -> u64 {
        self.phrases
    }

    /// The length of the current phrase.
    pub fn phrase_len(&self) -> usize {
        self.history.len() - self.phrase_start
    }

    /// The votes of the current round, as in [`DefinitionLzp::votes`].
    pub fn votes(&self) -> BTreeMap<Symbol, u64> {
        let k = self.phrase_len();
        let mut votes = BTreeMap::new();
        for &j in &self.voters {
            *votes.entry(self.history[j + k]).or_insert(0) += 1;
        }
        votes
    }
}

impl Predictor for VoterListLzp {
    fn predict(&self) -> Option<Symbol> {
        canonical_choice(&self.votes(), self.sigma, &self.seen)
    }

    fn update(&mut self, symbol: Symbol) {
        let k = self.phrase_len();
        let history = &self.history;
        // The voters whose continuation is the revealed symbol.
        self.voters.retain(|&j| history[j + k] == symbol);
        let t = self.history.len();
        self.history.push(symbol);
        self.seen.insert(symbol);
        if self.voters.is_empty() {
            // No survivors: the symbol starts a new phrase.
            self.phrase_start = t;
            self.phrases += 1;
            self.voters = (0..t).filter(|&j| self.history[j] == symbol).collect();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(s: &str) -> Vec<Symbol> {
        s.bytes().map(Symbol::from).collect()
    }

    fn feed<P: Predictor>(p: &mut P, w: &[Symbol]) {
        for &c in w {
            p.update(c);
        }
    }

    #[test]
    fn votes_on_a_small_example() {
        // History abab|ab.. : the factorization of "ababa" is a | b | aba,
        // the last phrase "aba" occurs earlier at position 0, followed by b.
        let mut p = DefinitionLzp::new();
        feed(&mut p, &word("ababa"));
        assert_eq!(p.last_phrase(), word("aba").as_slice());
        assert_eq!(p.votes(), BTreeMap::from([(Symbol::from(b'b'), 1)]));
        assert_eq!(p.predict(), Some(Symbol::from(b'b')));
        assert_eq!(p.phrases(), 3);
    }

    #[test]
    fn the_example_of_avnery_section_4_3() {
        // "For a history H = cc, the last phrase is c with the single vote c."
        let mut p = DefinitionLzp::new();
        feed(&mut p, &word("cc"));
        assert_eq!(p.last_phrase(), word("c").as_slice());
        assert_eq!(p.votes(), BTreeMap::from([(Symbol::from(b'c'), 1)]));
    }

    #[test]
    fn empty_history_and_fresh_symbols() {
        assert_eq!(DefinitionLzp::new().predict(), None);
        assert_eq!(DefinitionLzp::with_alphabet(3).predict(), Some(0));
        assert_eq!(VoterListLzp::new().predict(), None);
        assert_eq!(VoterListLzp::with_alphabet(3).predict(), Some(0));
        // After a first occurrence of a symbol nobody votes.
        let mut p = VoterListLzp::new();
        feed(&mut p, &[7, 5]);
        assert!(p.votes().is_empty());
        assert_eq!(p.predict(), Some(5));
    }

    #[test]
    fn the_two_oracles_agree() {
        for seed in 0..30u64 {
            let sigma = [2, 3, 5][seed as usize % 3];
            let x = crate::seq::random_repetitive(sigma, seed, 150);
            let (mut a, mut b) = (DefinitionLzp::new(), VoterListLzp::new());
            for &c in &x {
                assert_eq!(a.votes(), b.votes());
                assert_eq!(a.predict(), b.predict());
                a.update(c);
                b.update(c);
                assert_eq!(a.phrases(), b.phrases());
                assert_eq!(a.last_phrase().len(), b.phrase_len());
            }
        }
    }
}
