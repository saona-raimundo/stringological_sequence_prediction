//! Lempel-Ziv prediction with a dynamic run-length BWT
//! (Avnery 2026, §4, Algorithms 1 and 2).
//!
//! Let `H` be the history, `Y = H^R $` its reverse followed by a sentinel,
//! and `L = BWT(Y)`. Reversing turns "append a symbol to the history" into
//! "prepend a symbol to the text", which is the direction in which a BWT can
//! be updated online.
//!
//! The suffixes of `Y` that start with the reversed current phrase `P^R`
//! occupy an interval `I = [a, b)` of rows. Each of them is an occurrence of
//! `P` in the history, and its BWT symbol -- the symbol *before* it in `Y` --
//! is the symbol that *follows* that occurrence in `H`. So the votes of LZP
//! are simply the symbols of `L[a..b)`, and counting them takes two `rank`
//! queries per symbol (Lemma 17). The only row of the interval that does not
//! vote is the one of `Y` itself (the current, last occurrence of `P`), whose
//! BWT symbol is the sentinel.
//!
//! When a symbol `c` arrives, one backward-search step maps `I` to the rows
//! that start with `c P^R`. If there are any, `P c` occurs in the history and
//! the phrase is extended; otherwise `c` starts a new phrase (Lemma 2).

use std::collections::BTreeMap;

use crate::rle::{AugmentedRle, BTreeRle, IncrementalRle, Majority};
use crate::{Predictor, Symbol};

/// The state shared by RLBWT-LZP and RLBWT-LZM: the BWT of the reversed
/// history and the suffix-array interval of the reversed current phrase.
///
/// The sentinel is kept *outside* of the run-length structure
/// (Avnery 2026, §4.1): the structure stores `L⁻`, the BWT without its
/// sentinel, and `p_end` remembers where the sentinel is.
#[derive(Debug, Clone)]
pub struct RlbwtState<R> {
    /// `L⁻`: the BWT of `Y = H^R $` with the sentinel removed.
    rle: R,
    /// `p_$`: the row of the sentinel in `L`, i.e. the row of the suffix `Y`.
    p_end: u64,
    /// `I = [a, b)`: the rows of the suffixes that start with `P^R`.
    a: u64,
    b: u64,
    /// `|H|`.
    n: u64,
    /// Number of phrases of the LZ77 factorization of `H`.
    phrases: u64,
    /// `|P|`.
    phrase_len: u64,
}

impl<R: IncrementalRle> RlbwtState<R> {
    /// The state of the empty history, on top of an empty structure:
    /// `Y = $`, `L = $`, and `I` is the interval of the empty pattern.
    pub fn new(rle: R) -> Self {
        assert!(rle.is_empty(), "the run-length structure must start empty");
        RlbwtState { rle, p_end: 0, a: 0, b: 1, n: 0, phrases: 0, phrase_len: 0 }
    }

    /// The length of the history.
    pub fn len(&self) -> u64 {
        self.n
    }

    /// Whether no symbol has been read yet.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The number of phrases in the LZ77 factorization of the history.
    pub fn phrases(&self) -> u64 {
        self.phrases
    }

    /// The length of the current (last) phrase.
    pub fn phrase_len(&self) -> u64 {
        self.phrase_len
    }

    /// The interval `[a, b)` of the rows of `L` whose suffixes start with the
    /// reversed current phrase.
    pub fn interval(&self) -> (u64, u64) {
        (self.a, self.b)
    }

    /// The row of the sentinel in `L`.
    pub fn sentinel_row(&self) -> u64 {
        self.p_end
    }

    /// The run-length structure that stores `L⁻`.
    pub fn rle(&self) -> &R {
        &self.rle
    }

    /// The number of runs of `L⁻`.
    pub fn runs(&self) -> u64 {
        self.rle.runs()
    }

    /// `L`, spelled out, with `None` for the sentinel. Linear time: for tests.
    pub fn bwt(&self) -> Vec<Option<Symbol>> {
        let mut l: Vec<Option<Symbol>> = self.rle.to_vec().into_iter().map(Some).collect();
        l.insert(self.p_end as usize, None);
        l
    }

    /// `C_L(c) + rank_c(L, i)` on the BWT *with* its sentinel, for
    /// `0 <= i <= |L|` (Lemma 16(1)): the sentinel is smaller than `c`, and
    /// it shifts the positions after `p_$` by one.
    fn lf(&self, c: Symbol, i: u64) -> u64 {
        1 + self.rle.lf(c, i - u64::from(i > self.p_end))
    }

    /// `ν_c = rank_c(L, b) - rank_c(L, a)`: the number of votes for `c`,
    /// i.e. the number of occurrences of `P c` in the history (Lemma 17).
    pub fn votes_for(&self, c: Symbol) -> u64 {
        // a <= p_$ < b, so the interval is L⁻[a..b - 1] in the structure.
        self.rle.lf(c, self.b - 1) - self.rle.lf(c, self.a)
    }

    /// The total number of votes, `b - a - 1` (Lemma 17).
    pub fn total_votes(&self) -> u64 {
        self.b - self.a - 1
    }

    /// Reads the symbol `c`: Algorithm 1, lines 2 and 4-9. Returns whether
    /// `c` occurs in the history for the first time (line 3).
    pub fn push(&mut self, c: Symbol) -> bool {
        // Line 2: J = [a', b') = I_Y(c P^R), by a backward step from I.
        let a1 = self.lf(c, self.a);
        let b1 = self.lf(c, self.b);
        // Line 3: is c a new symbol?
        let is_new = self.rle.rank(c, self.rle.len()) == 0;
        // Line 4: prepend c to Y (Lemma 16(2)). The row of Y gets the symbol
        // c instead of the sentinel, and the new suffix cY -- whose BWT
        // symbol is the sentinel -- lands on row s (Equation (4)).
        let s = self.rle.lf(c, self.p_end) + 1;
        self.rle.insert(self.p_end, c);
        self.p_end = s;
        self.n += 1;
        if b1 > a1 {
            // Lines 5-6: P c occurs in H, the phrase becomes P c. Its rows
            // are the old ones and the row of the new suffix.
            self.a = a1;
            self.b = b1 + 1;
            self.phrase_len += 1;
        } else {
            // Lines 7-8: c starts a new phrase; I = I_{cY}(c), by a backward
            // step from the full interval [0, N + 1) of the new text.
            self.a = self.lf(c, 0);
            self.b = self.lf(c, self.n + 1);
            self.phrases += 1;
            self.phrase_len = 1;
        }
        // Lemma 17: the row of Y belongs to the interval.
        debug_assert!(self.a <= self.p_end && self.p_end < self.b);
        debug_assert_eq!(self.rle.len(), self.n);
        is_new
    }
}

/// RLBWT-LZP (Avnery 2026, Algorithm 1): the Lempel-Ziv Plurality predictor
/// of Kosoy 2026a, on a run-length BWT of the reversed history.
///
/// On every sequence of length `n >= 1` with `z` LZ77 phrases it makes at
/// most `z (log2 n + 1)` mistakes (Kosoy 2026a, Theorem 4.6; Avnery 2026,
/// Theorems 5 and 18).
///
/// With the default structure, [`BTreeRle`], an update takes `O(log r)` time
/// and a prediction `O(σ log r)`, where `r` is the number of runs of the BWT
/// and `σ` the number of distinct symbols; the space is `O(r)` words. For a
/// history with `z` phrases, `r = O(z log z log n)` (Avnery 2026, Lemma 20).
///
/// Ties between symbols are broken towards the smallest symbol. With
/// [`with_alphabet`](Self::with_alphabet), all the symbols of the declared
/// alphabet compete from the start, which makes the predictions identical to
/// those of Kosoy 2026a, Algorithm 7.
#[derive(Debug, Clone)]
pub struct RlbwtLzp<R = BTreeRle> {
    state: RlbwtState<R>,
    /// The symbols that compete for the prediction: the declared alphabet
    /// and the symbols seen so far ("active" symbols).
    candidates: Vec<Symbol>,
    /// Size of the declared alphabet `0..sigma`, 0 if none.
    sigma: u32,
}

impl RlbwtLzp<BTreeRle> {
    /// A predictor for an alphabet that is not known in advance.
    pub fn new() -> Self {
        Self::over(BTreeRle::new())
    }

    /// A predictor for the alphabet `0..sigma`. Symbols outside of it are
    /// still accepted, and join the alphabet when they first appear.
    pub fn with_alphabet(sigma: u32) -> Self {
        Self::over_with_alphabet(BTreeRle::new(), sigma)
    }
}

impl Default for RlbwtLzp<BTreeRle> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: IncrementalRle> RlbwtLzp<R> {
    /// A predictor that stores its BWT in the given (empty) structure.
    pub fn over(rle: R) -> Self {
        Self::over_with_alphabet(rle, 0)
    }

    /// As [`over`](Self::over), for the declared alphabet `0..sigma`.
    pub fn over_with_alphabet(rle: R, sigma: u32) -> Self {
        RlbwtLzp { state: RlbwtState::new(rle), candidates: (0..sigma).collect(), sigma }
    }

    /// The BWT state: history length, phrases, interval, structure.
    pub fn state(&self) -> &RlbwtState<R> {
        &self.state
    }

    /// The votes of the current round: for every symbol with at least one
    /// vote, the number of earlier occurrences of the current phrase that
    /// are followed by it.
    pub fn votes(&self) -> BTreeMap<Symbol, u64> {
        self.candidates.iter().map(|&c| (c, self.state.votes_for(c))).filter(|&(_, v)| v > 0).collect()
    }
}

impl<R: IncrementalRle> Predictor for RlbwtLzp<R> {
    /// Algorithm 1, lines 10-16.
    fn predict(&self) -> Option<Symbol> {
        let mut best: Option<(u64, Symbol)> = None;
        for &c in &self.candidates {
            let v = self.state.votes_for(c);
            if best.is_none_or(|(most, sym)| v > most || (v == most && c < sym)) {
                best = Some((v, c));
            }
        }
        best.map(|(_, c)| c)
    }

    /// Algorithm 1, lines 1-9.
    fn update(&mut self, symbol: Symbol) {
        let is_new = self.state.push(symbol);
        if is_new && symbol >= self.sigma {
            self.candidates.push(symbol);
        }
    }
}

/// RLBWT-LZM (Avnery 2026, Algorithm 2): the Lempel-Ziv Majority predictor.
///
/// It predicts the symbol that holds a strict majority of the votes whenever
/// there is one, found with a single range-majority query instead of one
/// count per symbol. That is all the mistake bound needs (Theorem 5), so LZM
/// also makes at most `z (log2 n + 1)` mistakes (Theorem 19), with a
/// prediction time that does not depend on the alphabet.
///
/// When no symbol has a strict majority the choice is arbitrary: it is
/// whatever the cancellation summaries leave standing or, if nothing is
/// left, the most recent symbol. The result then depends on the shape of the
/// trees, so two LZM implementations may disagree on such rounds.
#[derive(Debug, Clone)]
pub struct RlbwtLzm<R = BTreeRle<Majority>> {
    state: RlbwtState<R>,
    /// The most recent symbol: the fallback prediction.
    last: Option<Symbol>,
}

impl RlbwtLzm<BTreeRle<Majority>> {
    /// A predictor for an alphabet that is not known in advance.
    pub fn new() -> Self {
        Self::over(BTreeRle::new())
    }
}

impl Default for RlbwtLzm<BTreeRle<Majority>> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: AugmentedRle> RlbwtLzm<R> {
    /// A predictor that stores its BWT in the given (empty) structure.
    pub fn over(rle: R) -> Self {
        RlbwtLzm { state: RlbwtState::new(rle), last: None }
    }

    /// The BWT state: history length, phrases, interval, structure.
    pub fn state(&self) -> &RlbwtState<R> {
        &self.state
    }
}

impl<R: AugmentedRle> Predictor for RlbwtLzm<R> {
    /// Algorithm 2, lines 3-9. The votes are the symbols of the rows of `I`
    /// other than the sentinel row, i.e. `L⁻[a..b - 1]`.
    fn predict(&self) -> Option<Symbol> {
        let (a, b) = self.state.interval();
        self.state.rle().candidate(a, b - 1).or(self.last)
    }

    fn update(&mut self, symbol: Symbol) {
        self.state.push(symbol);
        self.last = Some(symbol);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rle::NaiveRle;

    fn word(s: &str) -> Vec<Symbol> {
        s.bytes().map(Symbol::from).collect()
    }

    fn show(l: &[Option<Symbol>]) -> String {
        l.iter().map(|c| c.map_or('$', |c| char::from(c as u8))).collect()
    }

    #[test]
    fn initial_state_represents_the_empty_history() {
        let p = RlbwtLzp::new();
        assert_eq!(p.state().bwt(), vec![None]);
        assert_eq!(p.state().interval(), (0, 1));
        assert_eq!(p.state().total_votes(), 0);
        assert_eq!(p.predict(), None);
        assert_eq!(RlbwtLzp::with_alphabet(4).predict(), Some(0));
        assert_eq!(RlbwtLzm::new().predict(), None);
    }

    #[test]
    fn maintains_the_bwt_of_the_reversed_history() {
        // Reading "ananab" builds the BWT of its reverse "banana".
        let mut p = RlbwtLzp::over(NaiveRle::new());
        for &c in &word("ananab") {
            p.update(c);
        }
        assert_eq!(show(&p.state().bwt()), "annb$aa");
        assert_eq!(p.state().sentinel_row(), 4);
        assert_eq!(p.state().len(), 6);
    }

    #[test]
    fn the_example_of_section_4_3() {
        // History cc: the last phrase is c, the rows of I have the BWT
        // symbols c and $, and there is a single vote, for c.
        for mut p in [RlbwtLzp::new(), RlbwtLzp::with_alphabet(200)] {
            p.update(Symbol::from(b'c'));
            p.update(Symbol::from(b'c'));
            assert_eq!(show(&p.state().bwt()), "cc$");
            assert_eq!(p.state().interval(), (1, 3));
            assert_eq!(p.state().phrases(), 2);
            assert_eq!(p.state().phrase_len(), 1);
            assert_eq!(p.votes(), BTreeMap::from([(Symbol::from(b'c'), 1)]));
            assert_eq!(p.predict(), Some(Symbol::from(b'c')));
        }
        let mut m = RlbwtLzm::new();
        m.update(Symbol::from(b'c'));
        m.update(Symbol::from(b'c'));
        assert_eq!(m.predict(), Some(Symbol::from(b'c')));
    }

    #[test]
    fn follows_the_factorization() {
        // a | b | r | a | c | a | d | abra
        let mut p = RlbwtLzp::new();
        let mut boundaries = Vec::new();
        for (t, &c) in word("abracadabra").iter().enumerate() {
            let before = p.state().phrases();
            p.update(c);
            if p.state().phrases() > before {
                boundaries.push(t);
            }
        }
        assert_eq!(boundaries, vec![0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(p.state().phrases(), 8);
        assert_eq!(p.state().phrase_len(), 4);
    }
}
