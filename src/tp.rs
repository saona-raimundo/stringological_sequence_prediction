//! Tabular Plurality (Kosoy 2026b, §3.1 and Appendix A.2).
//!
//! # The predictor
//!
//! **TP** predicts sequences whose `t`-th symbol can be computed by a small
//! automaton that reads the base-`k` digits of `t` from the least significant
//! one ("right-to-left"). It learns such an automaton online.
//!
//! Fix the base `k`. Positions that are congruent modulo `k^m` share their
//! `m` lowest digits, so the automaton is in the same state after reading
//! them: the *subsequence* `x[q], x[q + k^m], x[q + 2 k^m], ...` of a residue
//! `q` modulo `k^m` depends only on that state. TP therefore groups the
//! residues modulo `k^m` whose subsequences agree on everything observed so
//! far, for every `m`. A group is named after its smallest residue; these
//! names are the states `Q_m`. A table `δ_m` records, for each state `q` of
//! depth `m` and each digit `i`, the state of depth `m + 1` that the refined
//! residue `q + i k^m` is currently identified with.
//!
//! An identification of a residue that has not been observed far enough is
//! tentative: several states may be consistent with what is known. When TP
//! has to predict position `n` through such a tentative identification, it
//! lets the consistent states vote, each with the number of residues already
//! filed under it, and predicts with the winner ([`Tp::ballot`]).
//!
//! **Guarantee** (Kosoy 2026b, Theorem 3.4). If the first `n` symbols of `x`
//! can be computed by an automaton with `s` states reading `⌈log_k n⌉` digits
//! least significant first -- `s` is the *right-to-left automaticity*
//! `AC^R_k` -- then TP makes `O(k s log(k s) log n)` mistakes and never keeps
//! more than `s` states per depth (Lemma A.8). The proof gives the constants:
//! at most `3 k s log2(k s) + s` mistakes per depth, see
//! [`mistake_bound`].
//!
//! # The implementation
//!
//! [`Tp`] is a direct transcription of Algorithms 1-6 of the paper. The only
//! liberty is in how often the *divergence tables* (Algorithm 2) are
//! computed. The paper recomputes them from scratch in every call, to keep
//! them out of the persistent state (Remark A.6). They only change when the
//! transition tables do, which happens at most `O(k s² log n)` times in a
//! run, so by default they are kept and recomputed after a change.
//! [`Tp::strict`] recomputes them in every call, exactly as written; the two
//! modes are tested to behave identically.

use std::collections::HashMap;

use crate::{Predictor, Symbol};

/// The divergence value of a state with itself: "never".
const INF: u64 = u64::MAX;

/// The states and the transitions of one depth `m`.
#[derive(Debug, Clone)]
struct Level {
    /// `Q_m`: the states, each the smallest residue modulo `k^m` of its
    /// class, in order of creation. States are referred to by their position
    /// in this list, which never changes.
    states: Vec<u64>,
    /// Residue -> position in `states`.
    index: HashMap<u64, u32>,
    /// `δ_m`: `delta[p * k + i]` is the position, in the next depth, of the
    /// state that `δ_m` assigns to the state at position `p` and the digit
    /// `i`. Empty at the last depth.
    delta: Vec<u32>,
}

impl Level {
    fn root() -> Self {
        Level { states: vec![0], index: HashMap::from([(0, 0)]), delta: Vec::new() }
    }
}

/// What [`Tp`] bases a prediction on (Algorithm 3): the depth at which the
/// model's knowledge of the position stops being certain, the candidate
/// states there, and their votes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ballot {
    /// The *breakpoint* `m`: the residue of `n` modulo `k^(m+1)` is the
    /// first one that is not a state of its own (or `m = m* - 1`).
    pub level: usize,
    /// The row `ℓ = ⌊n / k^(m+1)⌋` of `n` in the subsequence of its residue.
    pub row: u64,
    /// The residue `n mod k^(m+1)`.
    pub residue: u64,
    /// `q'`: the state of depth `m + 1` this residue is identified with.
    pub routed: u64,
    /// The candidates `D` (line 8) with their populations `ν` (line 10),
    /// sorted by state.
    pub candidates: Vec<(u64, u64)>,
    /// `q*`: the candidate with the largest population, the smallest such
    /// state in case of a tie.
    pub winner: u64,
    /// The already observed position `k^(m+1) ℓ + q*` whose symbol is
    /// predicted.
    pub position: u64,
}

/// The Tabular Plurality predictor for base `k`.
///
/// See the [module documentation](self).
#[derive(Debug, Clone)]
pub struct Tp {
    k: u64,
    /// The time index: the number of symbols read so far.
    n: u64,
    /// `levels[m]` for `0 <= m <= m*`; empty before the first symbol.
    levels: Vec<Level>,
    /// `pow[m] = k^m` for `0 <= m <= m*`.
    pow: Vec<u64>,
    /// `τ`: the output of every state of the last depth, by position.
    tau: Vec<Symbol>,
    /// The divergence tables: `div[m][p * |Q_m| + p']` is `d_m` of the states
    /// at positions `p` and `p'`. Current whenever `cached` is set.
    div: Vec<Vec<u64>>,
    /// Whether the divergence tables are kept between calls.
    cached: bool,
    /// How many times the divergence tables were computed.
    diverge_calls: u64,
}

impl Tp {
    /// A predictor for base `k >= 2` that keeps its divergence tables and
    /// recomputes them only when the transition tables change.
    pub fn new(k: u32) -> Self {
        assert!(k >= 2, "the base must be at least 2");
        Tp {
            k: u64::from(k),
            n: 0,
            levels: Vec::new(),
            pow: Vec::new(),
            tau: Vec::new(),
            div: Vec::new(),
            cached: true,
            diverge_calls: 0,
        }
    }

    /// A predictor that recomputes the divergence tables in every call of
    /// `predict` and `update`, as Algorithms 3 and 6 are written
    /// (Kosoy 2026b, Remark A.6). Same predictions as [`Tp::new`], slower.
    pub fn strict(k: u32) -> Self {
        Tp { cached: false, ..Self::new(k) }
    }

    /// The base `k`.
    pub fn base(&self) -> u32 {
        self.k as u32
    }

    /// The number of symbols read so far.
    pub fn len(&self) -> u64 {
        self.n
    }

    /// Whether no symbol has been read yet.
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// The depth `m*` of the model. Panics before the first symbol.
    pub fn depth(&self) -> usize {
        self.levels.len() - 1
    }

    /// `Q_m`: the states of depth `m <= m*`, in order of creation.
    pub fn states(&self, m: usize) -> &[u64] {
        &self.levels[m].states
    }

    /// The largest number of states at any depth.
    pub fn width(&self) -> usize {
        self.levels.iter().map(|l| l.states.len()).max().unwrap_or(0)
    }

    /// The total number of states over all depths.
    pub fn state_count(&self) -> usize {
        self.levels.iter().map(|l| l.states.len()).sum()
    }

    /// `δ_m(q, i)` for a state `q` of depth `m < m*` and a digit `i < k`.
    pub fn transition(&self, m: usize, q: u64, i: u32) -> u64 {
        let p = self.levels[m].index[&q] as usize;
        self.levels[m + 1].states[self.levels[m].delta[p * self.k as usize + i as usize] as usize]
    }

    /// `τ(q)` for a state `q` of the last depth.
    pub fn output(&self, q: u64) -> Symbol {
        self.tau[self.levels[self.depth()].index[&q] as usize]
    }

    /// How many times the divergence tables have been computed.
    pub fn diverge_calls(&self) -> u64 {
        self.diverge_calls
    }

    /// The size in bits of the state under the encoding of
    /// Kosoy 2026b, §A.3.4, for an alphabet of `sigma` symbols.
    pub fn encoded_bits(&self, sigma: u32) -> u64 {
        let bits = |x: u64| u64::from(u64::BITS - x.max(1).leading_zeros()); // bit length of x >= 1
        let gamma = |x: u64| 2 * bits(x + 1) - 1; // Elias gamma code of x + 1
        if self.levels.is_empty() {
            return gamma(0);
        }
        let width = bits(self.n.max(1));
        let mut total = gamma(self.n) + gamma(self.depth() as u64);
        for (m, level) in self.levels.iter().enumerate() {
            let size = level.states.len() as u64;
            total += gamma(size) + size * width;
            if m < self.depth() {
                let next = self.levels[m + 1].states.len() as u64;
                total += size * self.k * bits(next.max(2) - 1);
            }
        }
        total + self.tau.len() as u64 * bits(u64::from(sigma.max(2)) - 1)
    }

    /// Algorithm 1: the model's value at position `t`, read off the tables
    /// by following the `m*` lowest digits of `t`.
    pub fn eval(&self, t: u64) -> Symbol {
        let k = self.k as usize;
        let mut p = 0usize;
        for m in 0..self.depth() {
            let digit = ((t / self.pow[m]) % self.k) as usize;
            p = self.levels[m].delta[p * k + digit] as usize;
        }
        self.tau[p]
    }

    /// Algorithm 2: the divergence tables. For two states of depth `m`,
    /// `d_m` is the first row at which the model evaluates their subsequences
    /// differently.
    fn diverge(&self) -> Vec<Vec<u64>> {
        let (k, depth) = (self.k as usize, self.depth());
        let mut tables: Vec<Vec<u64>> = vec![Vec::new(); depth + 1];
        // Lines 1-2: at the last depth, distinct states differ at row 0.
        let last = self.levels[depth].states.len();
        tables[depth] = (0..last * last).map(|x| if x / last == x % last { INF } else { 0 }).collect();
        // Lines 3-5.
        for m in (0..depth).rev() {
            let size = self.levels[m].states.len();
            let next = self.levels[m + 1].states.len();
            let delta = &self.levels[m].delta;
            let mut table = vec![INF; size * size];
            for p in 0..size {
                for q in 0..p {
                    let mut best = INF;
                    for i in 0..k {
                        let below = tables[m + 1][delta[p * k + i] as usize * next + delta[q * k + i] as usize];
                        if below != INF {
                            best = best.min(self.k * below + i as u64);
                        }
                    }
                    table[p * size + q] = best;
                    table[q * size + p] = best;
                }
            }
            tables[m] = table;
        }
        tables
    }

    /// `d_m(q1, q2)` in the current state, `None` if the model cannot tell
    /// the two states apart (in particular if `q1 == q2`).
    pub fn divergence(&self, m: usize, q1: u64, q2: u64) -> Option<u64> {
        let level = &self.levels[m];
        let (p1, p2) = (level.index[&q1] as usize, level.index[&q2] as usize);
        self.divergence_tables()[m][p1 * level.states.len() + p2]
    }

    /// All divergence values of the current state (Algorithm 2), computed
    /// afresh: entry `a * |Q_m| + b` of the `m`-th table is `d_m` of the
    /// `a`-th and the `b`-th state of [`states(m)`](Self::states), `None`
    /// if the model cannot tell them apart.
    pub fn divergence_tables(&self) -> Vec<Vec<Option<u64>>> {
        self.diverge().into_iter().map(|t| t.into_iter().map(|d| (d != INF).then_some(d)).collect()).collect()
    }

    /// Algorithm 3, lines 1-11, on the given divergence tables.
    fn ballot_with(&self, tables: &[Vec<u64>]) -> Ballot {
        let (k, n, depth) = (self.k as usize, self.n, self.depth());
        debug_assert!(depth >= 1);
        // Lines 1-5: follow the digits of n for as long as the residue of n
        // is a state of its own.
        let mut m = 0;
        let mut p1 = self.levels[0].delta[(n % self.k) as usize] as usize; // q' = δ_0(0, n mod k)
        while m + 1 < depth && self.levels[m + 1].states[p1] == n % self.pow[m + 1] {
            m += 1;
            // q ← q'; q' ← δ_m(q, ⌊n / k^m⌋ mod k)
            p1 = self.levels[m].delta[p1 * k + ((n / self.pow[m]) % self.k) as usize] as usize;
        }
        let (here, next) = (&self.levels[m], &self.levels[m + 1]);
        // Line 7.
        let row = n / self.pow[m + 1];
        let residue = n % self.pow[m + 1];
        // Lines 9-10: for every state of depth m + 1, the number of refined
        // residues i k^m + q̂ below n mod k^(m+1) that are filed under it.
        let size = next.states.len();
        let mut population = vec![0u64; size];
        for (ph, &qh) in here.states.iter().enumerate() {
            for i in 0..k {
                if self.pow[m] * i as u64 + qh < residue {
                    population[here.delta[ph * k + i] as usize] += 1;
                }
            }
        }
        // Line 8: the states that have not been seen to differ from q' before
        // row ℓ.
        let mut candidates: Vec<(u64, u64)> = (0..size)
            .filter(|&pt| tables[m + 1][p1 * size + pt] >= row)
            .map(|pt| (next.states[pt], population[pt]))
            .collect();
        candidates.sort_unstable();
        // Line 11.
        let mut winner = candidates[0];
        for &c in &candidates[1..] {
            if c.1 > winner.1 {
                winner = c;
            }
        }
        Ballot {
            level: m,
            row,
            residue,
            routed: next.states[p1],
            candidates,
            winner: winner.0,
            position: self.pow[m + 1] * row + winner.0,
        }
    }

    /// The vote behind the next prediction (Algorithm 3, lines 1-11).
    ///
    /// `None` while the model has no transitions yet, i.e. before the second
    /// symbol.
    pub fn ballot(&self) -> Option<Ballot> {
        if self.levels.len() < 2 {
            return None;
        }
        Some(if self.cached { self.ballot_with(&self.div) } else { self.ballot_with(&self.diverge()) })
    }

    /// Algorithm 4.
    fn initialize(&mut self, a: Symbol) {
        self.levels = vec![Level::root()];
        self.pow = vec![1];
        self.tau = vec![a];
    }

    /// Algorithm 5: when the time index reaches `k^(m*)`, add a depth. Every
    /// state is promoted to the new last depth; reading the digit 0 keeps
    /// the residue, and the residues of the other digits, which nothing is
    /// known about yet, are filed under the smallest state.
    fn preprocess(&mut self) -> bool {
        let top = self.depth();
        if self.n != self.pow[top] {
            return false;
        }
        let k = self.k as usize;
        let size = self.levels[top].states.len();
        let mut delta = vec![0u32; size * k];
        for p in 0..size {
            delta[p * k] = p as u32;
        }
        self.levels[top].delta = delta;
        let promoted =
            Level { states: self.levels[top].states.clone(), index: self.levels[top].index.clone(), delta: Vec::new() };
        self.levels.push(promoted);
        self.pow.push(self.pow[top].checked_mul(self.k).expect("position index overflow"));
        true
    }

    /// Algorithm 6, for the symbol `a = x[n]`.
    fn absorb(&mut self, a: Symbol) {
        if self.levels.is_empty() {
            self.initialize(a);
            self.n = 1;
            if self.cached {
                self.div = self.diverge();
                self.diverge_calls += 1;
            }
            return;
        }
        let (k, n) = (self.k as usize, self.n);
        // Line 1.
        let grew = self.preprocess();
        // Line 2. The tables are those of the state before the loop; the loop
        // only consults them on states that existed then.
        let tables = if self.cached && !grew {
            std::mem::take(&mut self.div)
        } else {
            self.diverge_calls += 1;
            self.diverge()
        };
        let depth = self.depth();
        let mut changed = false;
        // Line 3.
        for m in 0..depth {
            // Line 4: is the residue of n modulo k^m a state?
            let Some(&p) = self.levels[m].index.get(&(n % self.pow[m])) else {
                continue;
            };
            let p = p as usize;
            // Line 5.
            let i = ((n / self.pow[m]) % self.k) as usize;
            let row = n / self.pow[m + 1];
            let p1 = self.levels[m].delta[p * k + i] as usize;
            let q1 = self.levels[m + 1].states[p1];
            // Line 6: the residue of n is identified with a smaller state,
            // whose subsequence has a different symbol at this row.
            if q1 == n % self.pow[m + 1] || self.eval(self.pow[m + 1] * row + q1) == a {
                continue;
            }
            changed = true;
            // Line 7: the smallest state that agrees with q' on all earlier
            // rows and carries the new symbol at this one.
            let size = self.levels[m + 1].states.len();
            let mut reroute: Option<(u64, usize)> = None;
            for pt in 0..size {
                let qt = self.levels[m + 1].states[pt];
                if tables[m + 1][pt * size + p1] >= row
                    && reroute.is_none_or(|(best, _)| qt < best)
                    && self.eval(self.pow[m + 1] * row + qt) == a
                {
                    reroute = Some((qt, pt));
                }
            }
            if let Some((_, pt)) = reroute {
                // Line 8.
                self.levels[m].delta[p * k + i] = pt as u32;
            } else {
                // Lines 10-12: the residue of n becomes a state.
                let q_new = n % self.pow[m + 1];
                let p_new = self.levels[m + 1].states.len();
                self.levels[m + 1].states.push(q_new);
                self.levels[m + 1].index.insert(q_new, p_new as u32);
                self.levels[m].delta[p * k + i] = p_new as u32;
                if m + 1 < depth {
                    // Line 14: it starts with the transitions of q'.
                    let inherited = self.levels[m + 1].delta[p1 * k..(p1 + 1) * k].to_vec();
                    self.levels[m + 1].delta.extend(inherited);
                } else {
                    // Line 15.
                    self.tau.push(a);
                }
            }
        }
        self.n += 1;
        if self.cached {
            if changed {
                self.diverge_calls += 1;
                self.div = self.diverge();
            } else {
                self.div = tables;
            }
        }
    }

    /// Bytes of heap memory currently held by the predictor.
    pub fn heap_bytes(&self) -> usize {
        use std::mem::size_of;
        let levels: usize = self
            .levels
            .iter()
            .map(|l| {
                l.states.capacity() * size_of::<u64>()
                    + l.delta.capacity() * size_of::<u32>()
                    + l.index.capacity() * (size_of::<u64>() + size_of::<u32>())
            })
            .sum();
        levels
            + self.tau.capacity() * size_of::<Symbol>()
            + self.pow.capacity() * size_of::<u64>()
            + self.div.iter().map(|t| t.capacity() * size_of::<u64>()).sum::<usize>()
    }
}

impl Predictor for Tp {
    /// Algorithm 3. Before the first symbol there is nothing to predict
    /// with; before the second one the model is a single output.
    fn predict(&self) -> Option<Symbol> {
        match self.levels.len() {
            0 => None,
            1 => Some(self.tau[0]),
            // Line 12.
            _ => self.ballot().map(|b| self.eval(b.position)),
        }
    }

    fn update(&mut self, symbol: Symbol) {
        self.absorb(symbol);
    }
}

/// The mistake bound that the proof of Kosoy 2026b, Theorem 3.4 establishes
/// for TP in base `k` on a word of length `n >= 2` with right-to-left
/// automaticity at most `s`:
///
/// ```text
/// |B| + M (3 k s log2(k s) + s),   M = ⌈log_k n⌉,   |B| = 1 + ⌈log_k n⌉
/// ```
///
/// where `B` is the set of rounds `0, 1, k, k², ...`, which are counted
/// separately, and the other term bounds the mistakes at each of the `M`
/// depths.
pub fn mistake_bound(k: u32, s: u64, n: u64) -> f64 {
    assert!(k >= 2 && s >= 1 && n >= 2);
    let (kf, sf) = (f64::from(k), s as f64);
    // ⌈log_k n⌉ in integers.
    let mut depth = 0u32;
    let mut power = 1u128;
    while power < u128::from(n) {
        power *= u128::from(k);
        depth += 1;
    }
    let m = f64::from(depth);
    (1.0 + m) + m * (3.0 * kf * sf * (kf * sf).log2() + sf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seq;

    #[test]
    fn learns_thue_morse_with_two_states_per_depth() {
        let mut tp = Tp::new(2);
        let stats = crate::run(&mut tp, (0..1 << 16).map(seq::thue_morse));
        assert_eq!(stats.n, 1 << 16);
        assert_eq!(tp.depth(), 16);
        // Lemma A.8: at most AC^R_2 = 2 states at every depth.
        assert!((1..=16).all(|m| tp.states(m).len() == 2), "{:?}", (0..=16).map(|m| tp.states(m)).collect::<Vec<_>>());
        assert!((stats.mistakes as f64) < mistake_bound(2, 2, stats.n));
        // The model reproduces everything it has seen (data consistency).
        assert!((0..1 << 16).all(|t| tp.eval(t) == seq::thue_morse(t)));
        // The learnt table is the Thue-Morse automaton: the two states are
        // the classes of even and odd digit sum, named after their smallest
        // residues 0 and 1, and reading a 1 switches between them.
        for m in 1..16 {
            assert_eq!(tp.states(m), &[0, 1]);
            assert_eq!((tp.transition(m, 0, 0), tp.transition(m, 0, 1)), (0, 1));
            assert_eq!((tp.transition(m, 1, 0), tp.transition(m, 1, 1)), (1, 0));
        }
        assert_eq!((tp.output(0), tp.output(1)), (0, 1));
    }

    #[test]
    fn first_rounds() {
        let mut tp = Tp::new(3);
        assert!(tp.is_empty());
        assert_eq!(tp.predict(), None);
        assert_eq!(tp.ballot(), None);
        tp.update(7);
        // One symbol seen: a single state that outputs it.
        assert_eq!((tp.len(), tp.depth()), (1, 0));
        assert_eq!(tp.states(0), &[0]);
        assert_eq!(tp.output(0), 7);
        assert_eq!(tp.predict(), Some(7));
        tp.update(9);
        // Position 1 = k^0 added a depth; the residue 1 modulo 3 differs
        // from the residue 0 and became a state.
        assert_eq!(tp.depth(), 1);
        assert_eq!(tp.states(1), &[0, 1]);
        assert_eq!(tp.transition(0, 0, 0), 0);
        assert_eq!(tp.transition(0, 0, 1), 1);
        assert_eq!(tp.transition(0, 0, 2), 0);
        assert_eq!((tp.output(0), tp.output(1)), (7, 9));
        assert_eq!((tp.eval(0), tp.eval(1)), (7, 9));
        assert_eq!(tp.divergence(1, 0, 1), Some(0));
        assert_eq!(tp.divergence(1, 1, 1), None);
        // Position 2: its residue is filed under the state 0, the only
        // candidate (the state 1 differs from 0 at row 0... but row 0 is the
        // current row, so both are still compatible).
        let ballot = tp.ballot().unwrap();
        assert_eq!((ballot.level, ballot.row, ballot.residue, ballot.routed), (0, 0, 2, 0));
        assert_eq!(ballot.candidates, vec![(0, 1), (1, 1)]);
        assert_eq!((ballot.winner, ballot.position), (0, 0));
        assert_eq!(tp.predict(), Some(7));
    }

    #[test]
    fn the_bound_formula() {
        // k = 2, s = 2, n = 2^16: M = 16, |B| = 17, 16 * (3*2*2*2 + 2) = 416.
        assert_eq!(mistake_bound(2, 2, 1 << 16), 17.0 + 416.0);
        // ⌈log_3 10⌉ = 3.
        assert_eq!(mistake_bound(3, 1, 10), 4.0 + 3.0 * (9.0 * 3f64.log2() + 1.0));
    }
}
