//! ACP for the step pair `(1, 1)` on a dynamic run-length BWT.

use std::collections::VecDeque;

use super::{Chain, Starts, Tally, gain};
use crate::rle::{BTreeRle, IncrementalRle};
use crate::{Predictor, Symbol};

/// An interval of rows.
type Rows = (u64, u64);

/// What one update overwrote.
#[derive(Debug, Clone)]
struct Undo {
    symbol: Symbol,
    p_end: u64,
    contexts: Chain<Rows>,
    since: u64,
    ballot: Vec<(u32, u128)>,
    guess: Option<Symbol>,
    created: u128,
    mistakes: u64,
}

/// Arithmetic-Copy Plurality for `S = {(1, 1)}`, the Lempel-Ziv case, on the
/// run-length BWT of the reversed history (Avnery 2026, §4).
///
/// It makes the predictions of [`Acp`](super::Acp) with the single pair
/// `(1, 1)`, in the memory of [`RlbwtLzp`](crate::lzp::RlbwtLzp). On a
/// sequence of length `n < 2^28` with `z` LZ77 phrases it makes
/// `M <= z (1 + log2( M (n + 1) ))` mistakes (Theorem 1 of the
/// [module](super)).
///
/// # How it relates to LZP
///
/// Let `Y = H^R $` be the reversed history. The earlier occurrences of a
/// suffix `P` of the history are the rows of `BWT(Y)` that start with `P^R`,
/// apart from the row of `Y` itself, and the symbol that followed each of
/// them is the BWT symbol of its row. LZP keeps the interval of one suffix,
/// the current phrase, and lets every row of it vote once; at the end of the
/// phrase it begins again, with the empty suffix. Here every mistake begins a
/// new suffix and the old ones stay, for as long as they occur earlier in the
/// history: a chain of nested intervals, in which the rows of the longer
/// suffixes have the larger weights. One backward step moves all of them on.
///
/// # Costs
///
/// With `r` runs and `K` intervals, an update takes `O(K log r)` time, and a
/// count of the votes for every interval: by visiting its runs when they are
/// few, and otherwise by two rank queries for each symbol. `K` is at most the
/// number of mistakes; in practice it is small (`CLAIMS.md`). With
/// [`Starts::Always`] it can grow like `n`, on a periodic sequence.
///
/// ```
/// use strpred::acp::RlbwtAcp;
/// use strpred::lzp::RlbwtLzp;
/// use strpred::seq;
///
/// let word = seq::take(seq::period_doubling, 1 << 16);
/// let mut acp = RlbwtAcp::new();
/// let stats = strpred::run(&mut acp, word.iter().copied());
/// let lzp = strpred::run(&mut RlbwtLzp::new(), word.iter().copied());
/// assert_eq!((stats.mistakes, lzp.mistakes), (79, 199));
/// assert_eq!(acp.runs(), 31);
/// ```
#[derive(Debug, Clone)]
pub struct RlbwtAcp<R = BTreeRle> {
    /// The BWT of `Y` without its sentinel, and the row of the sentinel.
    rle: R,
    p_end: u64,
    starts: Starts,
    /// The sources: the rows of each interval, except that of the sentinel.
    contexts: Chain<Rows>,
    /// How many symbols have passed since one was predicted wrongly.
    since: u64,
    tally: Tally,
    guess: Option<Symbol>,
    created: u128,
    mistakes: u64,
    /// How many runs are visited before rank queries are used, as `(fixed,
    /// for every symbol)`.
    patience: (usize, usize),
    undo_depth: usize,
    undo: VecDeque<Undo>,
}

impl RlbwtAcp<BTreeRle> {
    /// The predictor on the structure of Avnery 2026, §3.1.
    pub fn new() -> Self {
        Self::over(BTreeRle::new())
    }
}

impl Default for RlbwtAcp<BTreeRle> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: IncrementalRle> RlbwtAcp<R> {
    /// A predictor that stores its BWT in the given (empty) structure.
    pub fn over(rle: R) -> Self {
        assert!(rle.is_empty(), "the run-length structure must start empty");
        RlbwtAcp {
            rle,
            p_end: 0,
            starts: Starts::default(),
            contexts: Chain::new(),
            since: 0,
            tally: Tally::default(),
            guess: None,
            created: 0,
            mistakes: 0,
            patience: (64, 32),
            undo_depth: 0,
            undo: VecDeque::new(),
        }
    }

    /// With more starts than the guarantee needs. To be called before the
    /// first symbol.
    pub fn with_starts(mut self, starts: Starts) -> Self {
        assert!(self.is_empty(), "the history has begun");
        self.starts = starts;
        self
    }

    /// Visits up to `fixed + per_symbol * σ` runs before it counts votes with
    /// rank queries, for `σ` distinct symbols. The predictions do not depend
    /// on it.
    pub fn with_patience(mut self, fixed: usize, per_symbol: usize) -> Self {
        self.patience = (fixed, per_symbol);
        self
    }

    /// Keeps what the last `depth` updates overwrote, so that
    /// [`pop`](Self::pop) can take them back.
    pub fn with_undo(mut self, depth: usize) -> Self {
        self.set_undo_depth(depth);
        self
    }

    /// As [`with_undo`](Self::with_undo), on a predictor in use.
    pub fn set_undo_depth(&mut self, depth: usize) {
        self.undo_depth = depth;
        while self.undo.len() > depth {
            self.undo.pop_front();
        }
        self.rle.set_undo_depth(depth);
    }

    /// The length of the history.
    pub fn len(&self) -> u64 {
        self.rle.len()
    }

    /// Whether no symbol has been read yet.
    pub fn is_empty(&self) -> bool {
        self.rle.is_empty()
    }

    /// How many of the symbols read were not what it predicted.
    pub fn mistakes(&self) -> u64 {
        self.mistakes
    }

    /// The weight of all starts so far: at most `2^56` for each of them.
    pub fn created(&self) -> u128 {
        self.created
    }

    /// The votes of the next round, for every symbol that has some, in the
    /// order of the symbols.
    pub fn votes(&self) -> Vec<(Symbol, u128)> {
        let mut votes: Vec<(Symbol, u128)> =
            self.tally.ballot().iter().map(|&(number, v)| (self.tally.names[number as usize], v)).collect();
        votes.sort_unstable();
        votes
    }

    /// The intervals of the chain: how many earlier occurrences each suffix
    /// has, from the longest suffix to the shortest, and their weight.
    pub fn contexts(&self) -> Vec<(u64, u128)> {
        self.contexts.levels.iter().map(|level| (level.count, level.weight)).collect()
    }

    /// The number of runs of the BWT.
    pub fn runs(&self) -> u64 {
        self.rle.runs()
    }

    /// Bytes of heap memory held by the BWT and the chain.
    pub fn heap_bytes(&self) -> usize {
        self.rle.heap_bytes() + self.contexts.levels.capacity() * std::mem::size_of::<super::Level<Rows>>()
    }

    /// `C_L(c) + rank_c(L, i)` on the BWT with its sentinel (Avnery 2026,
    /// Lemma 16): the sentinel is smaller than every symbol, and the
    /// positions after it are shifted by one.
    fn lf(&self, c: Symbol, i: u64) -> u64 {
        1 + self.rle.lf(c, i - u64::from(i > self.p_end))
    }

    /// Counts the votes of the next round.
    fn count_votes(&mut self) {
        self.tally.clear();
        let levels = &self.contexts.levels;
        // The rows [a, b) of a level contain the sentinel, so its sources are
        // the positions [a, b - 1) of the structure, which has none.
        let range = |k: usize| (levels[k].set.0, levels[k].set.1 - 1);
        // From the smallest set outwards, visit the runs that each level adds
        // on both sides of the one before it, while there are few.
        let mut left = self.patience.0 + self.patience.1 * self.tally.names.len();
        let mut visited: Vec<(usize, Symbol, u64)> = Vec::new();
        let mut visit = |k: usize, a: u64, b: u64| {
            let before = visited.len();
            let all = self.rle.runs_in(a, b, left, &mut |symbol, length| visited.push((k, symbol, length)));
            left -= visited.len() - before;
            all
        };
        let complete = (0..levels.len())
            .take_while(|&k| {
                let (a, b) = range(k);
                let (inner_a, inner_b) = if k == 0 { (b, b) } else { range(k - 1) };
                visit(k, a, inner_a) && visit(k, inner_b, b)
            })
            .count();
        // The other levels count all of their sources, with the weight that
        // these have in common with the ones visited. What was visited of the
        // first of them counts zero.
        let common = levels.get(complete).map_or(0, |level| level.weight);
        for &(k, symbol, length) in &visited {
            let number = self.tally.numbers[&symbol];
            self.tally.add(number, (levels[k].weight - common) * u128::from(length));
        }
        for (k, (part, _)) in self.contexts.parts().enumerate().skip(complete) {
            let (a, b) = range(k);
            for number in 0..self.tally.names.len() {
                let symbol = self.tally.names[number];
                let votes = self.rle.lf(symbol, b) - self.rle.lf(symbol, a);
                self.tally.add(number as u32, part * u128::from(votes));
            }
        }
        self.guess = self.tally.winner();
    }

    /// Takes back the last symbol read, and returns it; `None` if no update
    /// is kept (see [`with_undo`](Self::with_undo)).
    pub fn pop(&mut self) -> Option<Symbol> {
        let undo = self.undo.pop_back()?;
        self.rle.undo_insert(undo.p_end);
        self.p_end = undo.p_end;
        self.contexts = undo.contexts;
        self.since = undo.since;
        self.tally.clear();
        if self.rle.rank(undo.symbol, self.rle.len()) == 0 {
            self.tally.forget_last();
        }
        self.tally.restore(&undo.ballot);
        self.guess = undo.guess;
        self.created = undo.created;
        self.mistakes = undo.mistakes;
        Some(undo.symbol)
    }
}

impl<R: IncrementalRle> Predictor for RlbwtAcp<R> {
    fn predict(&self) -> Option<Symbol> {
        self.guess
    }

    fn update(&mut self, symbol: Symbol) {
        if self.undo_depth > 0 {
            if self.undo.len() == self.undo_depth {
                self.undo.pop_front();
            }
            self.undo.push_back(Undo {
                symbol,
                p_end: self.p_end,
                contexts: self.contexts.clone(),
                since: self.since,
                ballot: self.tally.ballot(),
                guess: self.guess,
                created: self.created,
                mistakes: self.mistakes,
            });
        }
        let mistake = self.guess != Some(symbol);
        self.mistakes += u64::from(mistake);
        self.since = if mistake { 0 } else { self.since + 1 };
        let gain = gain(self.tally.total, self.tally.votes_for(symbol));
        self.tally.number(symbol);

        // One backward step for every interval, as in Avnery 2026,
        // Algorithm 1. Its sources are the rows found in the old BWT; the
        // suffix inserted below is one more row at the end of them.
        let mut contexts = std::mem::replace(&mut self.contexts, Chain::new());
        contexts.advance(gain, |rows| {
            let (a, b) = (self.lf(symbol, rows.0), self.lf(symbol, rows.1));
            *rows = (a, b + 1);
            b - a
        });
        let row = self.rle.lf(symbol, self.p_end) + 1;
        self.rle.insert(self.p_end, symbol);
        self.p_end = row;
        if self.starts.now(mistake, self.since) {
            // All rows that start with the symbol. The one of the whole text
            // is no source.
            let rows = (self.lf(symbol, 0), self.lf(symbol, self.rle.len() + 1));
            self.created += contexts.start(rows, rows.1 - rows.0 - 1);
        }
        debug_assert!(contexts.levels.iter().all(|l| l.set.0 <= self.p_end && self.p_end < l.set.1));
        debug_assert!(contexts.weight() <= self.created, "the weight has grown");
        self.contexts = contexts;
        self.count_votes();
    }
}
