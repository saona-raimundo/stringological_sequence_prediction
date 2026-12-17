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
//!
//! # Taking symbols back
//!
//! A drafter guesses `k` symbols ahead by feeding the predictor its own
//! guesses, then takes back those that were wrong. With
//! [`with_undo(depth)`](RlbwtLzp::with_undo) the predictors keep what their
//! last `depth` updates overwrote, and `pop` restores it: the state becomes
//! exactly the one an update never happened to, down to the shape of the
//! trees, so the next predictions are those of a predictor that only ever
//! saw the remaining history. The papers have no such operation.

use std::collections::{BTreeMap, VecDeque};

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
    /// How many of the last pushes can be taken back.
    undo_depth: usize,
    /// What those pushes overwrote, the most recent last.
    undo: VecDeque<Undo>,
}

/// What one push overwrote: the fields it changes, and the symbol it read.
/// The interval before a push cannot be computed from the state after it.
#[derive(Debug, Clone, Copy)]
struct Undo {
    symbol: Symbol,
    p_end: u64,
    a: u64,
    b: u64,
    phrases: u64,
    phrase_len: u64,
}

impl<R: IncrementalRle> RlbwtState<R> {
    /// The state of the empty history, on top of an empty structure:
    /// `Y = $`, `L = $`, and `I` is the interval of the empty pattern.
    pub fn new(rle: R) -> Self {
        assert!(rle.is_empty(), "the run-length structure must start empty");
        RlbwtState { rle, p_end: 0, a: 0, b: 1, n: 0, phrases: 0, phrase_len: 0, undo_depth: 0, undo: VecDeque::new() }
    }

    /// Keeps what the last `depth` pushes overwrote, so that
    /// [`pop`](Self::pop) can take them back (0, the default, keeps
    /// nothing).
    pub fn with_undo(mut self, depth: usize) -> Self {
        self.set_undo_depth(depth);
        self
    }

    /// As [`with_undo`](Self::with_undo), on a state in use: the pushes
    /// already kept stay undoable, up to the new depth.
    pub fn set_undo_depth(&mut self, depth: usize) {
        self.undo_depth = depth;
        while self.undo.len() > depth {
            self.undo.pop_front();
        }
        self.rle.set_undo_depth(depth);
    }

    /// The number of pushes that can be taken back now.
    pub fn undoable(&self) -> usize {
        self.undo.len()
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

    /// The symbols with votes, in order, and their votes: what
    /// [`votes_for`](Self::votes_for) says, found by visiting the runs of the
    /// interval. `None` if it has more than `most` runs.
    fn votes_by_run(&self, most: usize) -> Option<Vec<(Symbol, u64)>> {
        let mut votes = Vec::new();
        let all = self.rle.runs_in(self.a, self.b - 1, most, &mut |c, length| votes.push((c, length)));
        votes.sort_unstable();
        votes.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            kept.1 += if same { next.1 } else { 0 };
            same
        });
        all.then_some(votes)
    }

    /// Reads the symbol `c`: Algorithm 1, lines 2 and 4-9. Returns whether
    /// `c` occurs in the history for the first time (line 3).
    pub fn push(&mut self, c: Symbol) -> bool {
        if self.undo_depth > 0 {
            if self.undo.len() == self.undo_depth {
                self.undo.pop_front();
            }
            let (p_end, a, b, phrases, phrase_len) = (self.p_end, self.a, self.b, self.phrases, self.phrase_len);
            self.undo.push_back(Undo { symbol: c, p_end, a, b, phrases, phrase_len });
        }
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

    /// Takes back the last symbol pushed, and returns it; `None` if no push
    /// is kept (see [`with_undo`](Self::with_undo)). `push` inserted it into
    /// `L⁻` at the old row of the sentinel, which is where it is removed.
    pub fn pop(&mut self) -> Option<Symbol> {
        let u = self.undo.pop_back()?;
        self.rle.undo_insert(u.p_end);
        (self.p_end, self.a, self.b, self.phrases, self.phrase_len) = (u.p_end, u.a, u.b, u.phrases, u.phrase_len);
        self.n -= 1;
        debug_assert_eq!(self.rle.len(), self.n);
        Some(u.symbol)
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
/// A prediction first visits up to `4 σ` runs of the interval, and counts
/// with rank queries only if there are more: when the current phrase is long
/// the interval has few runs, and then the alphabet does not matter.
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

    /// Keeps what the last `depth` updates overwrote, so that
    /// [`pop`](Self::pop) can take them back.
    pub fn with_undo(mut self, depth: usize) -> Self {
        self.set_undo_depth(depth);
        self
    }

    /// As [`with_undo`](Self::with_undo), on a predictor in use. A drafter
    /// sets the depth to 0 while it reads symbols that are certain, so that
    /// nothing is kept for them, and back before it guesses.
    pub fn set_undo_depth(&mut self, depth: usize) {
        self.state.set_undo_depth(depth);
    }

    /// Takes back the last symbol read, and returns it; `None` if no update
    /// is kept. A symbol that joined the candidates when it first appeared
    /// leaves them with its only occurrence; pops come in the reverse order
    /// of pushes, so it is the last candidate.
    pub fn pop(&mut self) -> Option<Symbol> {
        let c = self.state.pop()?;
        if c >= self.sigma && self.state.rle().rank(c, self.state.len()) == 0 {
            let last = self.candidates.pop();
            debug_assert_eq!(last, Some(c));
        }
        Some(c)
    }
}

impl<R: IncrementalRle> Predictor for RlbwtLzp<R> {
    /// Algorithm 1, lines 10-16.
    fn predict(&self) -> Option<Symbol> {
        let mut best: Option<(u64, Symbol)> = None;
        let mut count = |c, v| {
            if best.is_none_or(|(most, sym)| v > most || (v == most && c < sym)) {
                best = Some((v, c));
            }
        };
        match self.state.votes_by_run(4 * self.candidates.len()) {
            // Somebody votes: the symbols without votes do not matter.
            Some(votes) if !votes.is_empty() => votes.into_iter().for_each(|(c, v)| count(c, v)),
            Some(_) => self.candidates.iter().for_each(|&c| count(c, 0)),
            None => self.candidates.iter().for_each(|&c| count(c, self.state.votes_for(c))),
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
    /// The values of `last` that the kept updates overwrote.
    lasts: VecDeque<Option<Symbol>>,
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
        RlbwtLzm { state: RlbwtState::new(rle), last: None, lasts: VecDeque::new() }
    }

    /// The BWT state: history length, phrases, interval, structure.
    pub fn state(&self) -> &RlbwtState<R> {
        &self.state
    }

    /// The prediction with the votes behind it: `(guess, votes for it, all
    /// votes)`, where the votes are those of Lemma 17 (the earlier
    /// occurrences of the current phrase, by the symbol that follows them).
    /// The guess holds a strict majority exactly when
    /// `2 * votes > all`; otherwise it is the arbitrary choice of the
    /// majority query, or the most recent symbol. `None` before the first
    /// symbol. One rank query more than [`predict`](Predictor::predict).
    pub fn guess_with_share(&self) -> Option<(Symbol, u64, u64)> {
        let guess = self.predict()?;
        Some((guess, self.state.votes_for(guess), self.state.total_votes()))
    }

    /// Keeps what the last `depth` updates overwrote, so that
    /// [`pop`](Self::pop) can take them back.
    ///
    /// # Example: drafting
    ///
    /// As in speculative decoding: guess 8 symbols ahead by feeding LZM its
    /// own guesses, keep those that a pass of the verifier confirms, take
    /// back the rest, and add the symbol that the pass computes after them.
    ///
    /// ```
    /// use strpred::lzp::RlbwtLzm;
    /// use strpred::{Predictor, seq};
    ///
    /// let word = seq::take(seq::thue_morse, 100_000);
    /// let mut lzm = RlbwtLzm::new().with_undo(8);
    /// let (mut t, mut passes) = (0, 0);
    /// while t < word.len() {
    ///     passes += 1;
    ///     let mut draft = Vec::new();
    ///     for _ in 0..8 {
    ///         let guess = lzm.predict().unwrap_or(0);
    ///         lzm.update(guess);
    ///         draft.push(guess);
    ///     }
    ///     let right = draft.iter().zip(&word[t..]).take_while(|(g, s)| g == s).count();
    ///     for _ in right..8 {
    ///         lzm.pop();
    ///     }
    ///     t += right;
    ///     if t < word.len() {
    ///         lzm.update(word[t]);
    ///         t += 1;
    ///     }
    /// }
    /// assert_eq!(lzm.state().len(), 100_000);
    ///
    /// // A wrong guess is a mistake that LZM makes when it only predicts the
    /// // next symbol, and every other pass writes 9 symbols: so at most
    /// // ⌈100 000 / 9⌉ = 11 112 passes plus LZM's 166 mistakes. It takes
    /// // 11 203.
    /// let alone = strpred::run(&mut RlbwtLzm::new(), word.iter().copied());
    /// assert_eq!((alone.mistakes, passes), (166, 11_203));
    /// assert!(passes <= 11_112 + alone.mistakes);
    /// ```
    pub fn with_undo(mut self, depth: usize) -> Self {
        self.set_undo_depth(depth);
        self
    }

    /// As [`with_undo`](Self::with_undo), on a predictor in use. A drafter
    /// sets the depth to 0 while it reads symbols that are certain, so that
    /// nothing is kept for them, and back before it guesses.
    pub fn set_undo_depth(&mut self, depth: usize) {
        self.state.set_undo_depth(depth);
        while self.lasts.len() > depth {
            self.lasts.pop_front();
        }
    }

    /// Takes back the last symbol read, and returns it; `None` if no update
    /// is kept.
    pub fn pop(&mut self) -> Option<Symbol> {
        let c = self.state.pop()?;
        self.last = self.lasts.pop_back().expect("one fallback kept per update");
        Some(c)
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
        let depth = self.state.undo_depth;
        if depth > 0 {
            if self.lasts.len() == depth {
                self.lasts.pop_front();
            }
            self.lasts.push_back(self.last);
        }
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

    /// Votes counted by visiting runs are those of the rank queries, and
    /// the guess does not depend on which of the two is used.
    #[test]
    fn votes_by_run_are_the_votes() {
        let (mut by_run, mut by_rank) = (0, 0);
        for (sigma, seed) in [(2, 1), (3, 2), (30, 3)] {
            let mut p = RlbwtLzp::new();
            for c in crate::seq::random(sigma, seed, 400) {
                let votes: Vec<(Symbol, u64)> = p.votes().into_iter().filter(|&(_, v)| v > 0).collect();
                let runs = {
                    let mut runs = 0;
                    let rows = p.state.bwt()[p.state.a as usize..p.state.b as usize].to_vec();
                    rows.into_iter().flatten().fold(None, |last, c| {
                        runs += usize::from(last != Some(c));
                        Some(c)
                    });
                    runs
                };
                for most in [0, runs.max(1) - 1, runs, usize::MAX] {
                    let expected = (runs <= most).then(|| votes.clone());
                    assert_eq!(p.state.votes_by_run(most), expected, "{runs} runs, at most {most}");
                }
                let most = votes.iter().map(|v| v.1).max();
                let guess = votes.iter().find(|v| Some(v.1) == most).map(|v| v.0);
                assert_eq!(p.predict(), guess.or(p.candidates.iter().copied().min()));
                *if runs <= 4 * p.candidates.len() { &mut by_run } else { &mut by_rank } += 1;
                p.update(c);
            }
        }
        assert!(by_run > 100 && by_rank > 100, "{by_run} and {by_rank}");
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
