//! Path Plurality of Pluralities (Kosoy 2026c, §4 and Appendix B).
//!
//! # The predictor
//!
//! **P³** generalizes [Tabular Plurality](crate::tp) from one base to a set
//! `R` of *arities*. TP looks at the residues of the position modulo the
//! powers `1, k, k², ...` of its base; P³ does the same along every chain of
//! *scales* `1 = m_0 | m_1 | m_2 | ...` in which each scale is the previous
//! one times an element of `R`. It keeps TP-style tables on a finite
//! fragment of this lattice: for every scale `m` a set of states `Q_m`
//! (residues modulo `m` whose subsequences `x[q], x[q + m], x[q + 2m], ...`
//! have been seen to differ), and for every edge `m -> m r` a transition
//! table.
//!
//! To predict, every chain of scales forecasts as TP would along it, at the
//! first place where its knowledge of the current position is tentative,
//! and the forecasts are combined by a weighted vote. The weight of a chain
//! is the probability that a random walk on the lattice follows it, when a
//! step of arity `r` has probability `r^(-η)` and `η` solves
//! `Σ_{r ∈ R} r^(-η) = 1`.
//!
//! **Guarantee** (Kosoy 2026c, Theorem 17). If `x` is a prefix of the word
//! produced by a layered zipline program of width `s` with arities in `R`
//! -- a mixed-radix generalization of an automaton reading digits least
//! significant first -- then P³ makes
//! `O(r log r (s + σ) log(r (s + σ)) log n log(r n))` mistakes, with
//! `r = max R`, and keeps fewer than `4 (s + σ)` states per scale
//! (Lemma 44). The explicit form of the mistake bound is [`mistake_bound`].
//!
//! # The implementation
//!
//! [`P3`] transcribes Algorithms 1-9 of the paper:
//!
//! * the update (Algorithm 8) with its cascade of repairs, preprocessing
//!   (Algorithm 4) and post-processing (Algorithm 9): scales that exceed the
//!   capacity `c_max` are deleted, and when nothing is left the capacity is
//!   doubled and the predictor restarts on the rest of the input;
//! * the prediction (Algorithm 6) with the vote evaluated in the certified
//!   fixed-point arithmetic of Algorithm 7 ([`crate::exact`]).
//!
//! As for TP, the divergence tables (Algorithm 2) are kept and recomputed
//! only when the tables they depend on change, unless [`P3::strict`] asks
//! for the recomputation in every call that the paper describes. The
//! weights of Algorithm 7 depend only on `R` and on the precision `F`, and
//! are recomputed when `F` changes, i.e. when the time index doubles.
//!
//! Choices the paper leaves open: `Eval` follows the edge of smallest arity;
//! ties in a vote go to the smallest state or symbol; and when no chain
//! forecasts (the time index is itself a scale), the prediction is the
//! model's own value `Eval(n)`. For `R = {k}` this makes P³ agree with TP
//! in every round as long as it does not restart.

use std::collections::{BTreeMap, HashMap};

use crate::exact::{Nat, Weights};
use crate::{Predictor, Symbol};

/// The divergence value of a state with itself: "never".
const INF: u64 = u64::MAX;

/// The data attached to one scale `m`.
#[derive(Debug, Clone)]
struct Scale {
    /// `Q_m`: the states, residues modulo `m`, in order of creation. States
    /// are referred to by their position in this list.
    states: Vec<u64>,
    /// Residue -> position in `states`.
    index: HashMap<u64, u32>,
    /// `τ_m`, by position: the first symbol of the subsequence of each
    /// state, where it is maintained (states created beyond the horizon).
    tau: Vec<Option<Symbol>>,
    /// The outgoing edges: for the `j`-th arity `r`, the table `δ_m^r` if
    /// `(m, r)` is an edge. `table[p * r + i]` is the position, at the scale
    /// `m r`, of the state assigned to the state at position `p` and the
    /// digit `i`.
    out: Vec<Option<Vec<u32>>>,
}

impl Scale {
    fn is_sink(&self) -> bool {
        self.out.iter().all(Option::is_none)
    }
}

/// A leaf edge of a prediction round and its forecast
/// (Algorithm 6, lines 3-9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeafEdge {
    /// The scale `m` of the source; the source state is `n mod m`.
    pub scale: u64,
    /// The arity `r` of the edge.
    pub arity: u64,
    /// The row `ℓ = ⌊n / (m r)⌋`.
    pub row: u64,
    /// `q'`: the state of the scale `m r` that the residue of `n` is
    /// identified with (and differs from).
    pub routed: u64,
    /// The candidates `D` with their populations `ν`, sorted by state.
    pub candidates: Vec<(u64, u64)>,
    /// `q*`: the candidate with the largest population (the smallest such).
    pub winner: u64,
    /// `φ = Eval(m r ℓ + q*)`: the forecast of the edge.
    pub forecast: Symbol,
}

/// Everything behind one prediction of [`P3`] (Algorithms 6 and 7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vote {
    /// The leaf edges, by increasing scale and arity.
    pub leaf_edges: Vec<LeafEdge>,
    /// The precision `F`: masses are multiples of `u = 2^(-F)`.
    pub precision: u32,
    /// `π̂(1, 0)`: the mass voting for each symbol, in units of `u`, sorted
    /// by symbol (symbols without votes are absent).
    pub masses: Vec<(Symbol, Nat)>,
    /// `θ̂(1)`: the mass of the unblocked paths, in units of `u`.
    pub unblocked: Nat,
    /// The prediction.
    pub prediction: Symbol,
}

/// The Path Plurality of Pluralities predictor for a set of arities `R`.
///
/// See the [module documentation](self).
#[derive(Debug, Clone)]
pub struct P3 {
    /// `R`, increasing.
    arities: Vec<u64>,
    /// The time index within the current epoch.
    n: u64,
    /// The number of symbols read since creation.
    total: u64,
    /// `c_max`.
    capacity: usize,
    /// The number of restarts so far.
    restarts: u32,
    /// The scale fragment `S` with its data, by increasing scale.
    scales: BTreeMap<u64, Scale>,
    /// The divergence tables, by scale: `table[p * |Q_m| + p']`. Current
    /// whenever `cached` is set.
    div: BTreeMap<u64, Vec<u64>>,
    cached: bool,
    /// The weights of Algorithm 7 for the precision of the current round.
    weights: Option<Weights>,
    diverge_calls: u64,
}

impl P3 {
    /// A predictor for the arities `arities` (distinct integers, each at
    /// least 2), starting in the empty state with capacity 1.
    pub fn new(arities: &[u64]) -> Self {
        Self::with_capacity(arities, 1)
    }

    /// As [`new`](Self::new), with the initial capacity `c_max = capacity`
    /// instead of 1. A large enough capacity never restarts; the paper's
    /// predictor finds it by doubling.
    pub fn with_capacity(arities: &[u64], capacity: usize) -> Self {
        let mut arities = arities.to_vec();
        arities.sort_unstable();
        arities.dedup();
        assert!(!arities.is_empty() && arities[0] >= 2, "arities are integers >= 2");
        assert!(capacity >= 1);
        P3 {
            arities,
            n: 0,
            total: 0,
            capacity,
            restarts: 0,
            scales: BTreeMap::new(),
            div: BTreeMap::new(),
            cached: true,
            weights: None,
            diverge_calls: 0,
        }
    }

    /// A predictor that recomputes the divergence tables in every call of
    /// `predict` and `update`, as Algorithms 6 and 8 are written. Same
    /// behaviour as [`with_capacity`](Self::with_capacity), slower.
    pub fn strict(arities: &[u64], capacity: usize) -> Self {
        P3 { cached: false, ..Self::with_capacity(arities, capacity) }
    }

    /// The arities `R`, in increasing order.
    pub fn arities(&self) -> &[u64] {
        &self.arities
    }

    /// The number of symbols read since creation.
    pub fn len(&self) -> u64 {
        self.total
    }

    /// Whether no symbol has been read yet.
    pub fn is_empty(&self) -> bool {
        self.total == 0
    }

    /// The time index within the current epoch: the number of symbols read
    /// since the last restart, counting the symbol that caused it.
    pub fn epoch_len(&self) -> u64 {
        self.n
    }

    /// The capacity `c_max`.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// The number of restarts so far.
    pub fn restarts(&self) -> u32 {
        self.restarts
    }

    /// The scales of the fragment, in increasing order.
    pub fn scales(&self) -> Vec<u64> {
        self.scales.keys().copied().collect()
    }

    /// `Q_m`: the states of the scale `m`, in order of creation.
    pub fn states(&self, m: u64) -> &[u64] {
        &self.scales[&m].states
    }

    /// The largest number of states at any scale.
    pub fn width(&self) -> usize {
        self.scales.values().map(|s| s.states.len()).max().unwrap_or(0)
    }

    /// The total number of states over all scales.
    pub fn state_count(&self) -> usize {
        self.scales.values().map(|s| s.states.len()).sum()
    }

    fn arity_index(&self, r: u64) -> usize {
        self.arities.iter().position(|&a| a == r).expect("not an arity of this predictor")
    }

    /// Whether `(m, r)` is an edge of the fragment.
    pub fn has_edge(&self, m: u64, r: u64) -> bool {
        self.scales.get(&m).is_some_and(|s| s.out[self.arity_index(r)].is_some())
    }

    /// `δ_m^r(q, i)` for an edge `(m, r)`, a state `q` of `m` and a digit
    /// `i < r`.
    pub fn transition(&self, m: u64, r: u64, q: u64, i: u64) -> u64 {
        let scale = &self.scales[&m];
        let table = scale.out[self.arity_index(r)].as_ref().expect("not an edge");
        let p = scale.index[&q] as usize;
        self.scales[&(m * r)].states[table[p * r as usize + i as usize] as usize]
    }

    /// `τ_m(q)`, where it is maintained.
    pub fn output(&self, m: u64, q: u64) -> Option<Symbol> {
        let scale = &self.scales[&m];
        scale.tau[scale.index[&q] as usize]
    }

    /// How many times the divergence tables have been computed.
    pub fn diverge_calls(&self) -> u64 {
        self.diverge_calls
    }

    /// The weights of Algorithm 7 in force for the next prediction.
    pub fn weights(&self) -> Option<&Weights> {
        self.weights.as_ref()
    }

    /// Algorithm 1: the model's value at the epoch-local position `t`,
    /// following the edge of smallest arity at every scale.
    pub fn eval(&self, t: u64) -> Symbol {
        let (mut m, mut p) = (1u64, 0usize);
        loop {
            let scale = &self.scales[&m];
            let Some(j) = scale.out.iter().position(Option::is_some) else {
                return scale.tau[p].expect("the output function is maintained at the sinks");
            };
            let r = self.arities[j];
            p = scale.out[j].as_ref().expect("edge")[p * r as usize + ((t / m) % r) as usize] as usize;
            m *= r;
        }
    }

    /// The values that the runs of Algorithm 1 at position `t` can return,
    /// over all the ways of selecting edges (sorted, without repetition).
    /// By Lemma 16 it is a single value at every observed position.
    pub fn eval_all(&self, t: u64) -> Vec<Symbol> {
        fn visit(p3: &P3, t: u64, m: u64, p: usize, seen: &mut HashMap<(u64, usize), ()>, out: &mut Vec<Symbol>) {
            if seen.insert((m, p), ()).is_some() {
                return;
            }
            let scale = &p3.scales[&m];
            if scale.is_sink() {
                out.push(scale.tau[p].expect("the output function is maintained at the sinks"));
                return;
            }
            for (j, table) in scale.out.iter().enumerate() {
                if let Some(table) = table {
                    let r = p3.arities[j];
                    visit(p3, t, m * r, table[p * r as usize + ((t / m) % r) as usize] as usize, seen, out);
                }
            }
        }
        let mut out = Vec::new();
        visit(self, t, 1, 0, &mut HashMap::new(), &mut out);
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Algorithm 2: the divergence tables, from the sinks downwards.
    fn diverge(&self) -> BTreeMap<u64, Vec<u64>> {
        let mut tables: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for (&m, scale) in self.scales.iter().rev() {
            let size = scale.states.len();
            let mut table = vec![INF; size * size];
            for p in 0..size {
                for q in 0..p {
                    // Line 2: at a sink, distinct states differ at row 0.
                    let mut best = if scale.is_sink() { 0 } else { INF };
                    // Line 6.
                    for (j, delta) in scale.out.iter().enumerate() {
                        let Some(delta) = delta else { continue };
                        let r = self.arities[j];
                        let (below, next) = (&tables[&(m * r)], self.scales[&(m * r)].states.len());
                        for i in 0..r as usize {
                            let d =
                                below[delta[p * r as usize + i] as usize * next + delta[q * r as usize + i] as usize];
                            if d != INF {
                                best = best.min(r * d + i as u64);
                            }
                        }
                    }
                    table[p * size + q] = best;
                    table[q * size + p] = best;
                }
            }
            tables.insert(m, table);
        }
        tables
    }

    /// All divergence values of the current state, computed afresh: for
    /// every scale `m`, entry `a * |Q_m| + b` is `d_m` of the `a`-th and the
    /// `b`-th state of [`states(m)`](Self::states), `None` if the model
    /// cannot tell them apart.
    pub fn divergence_tables(&self) -> BTreeMap<u64, Vec<Option<u64>>> {
        self.diverge().into_iter().map(|(m, t)| (m, t.into_iter().map(|d| (d != INF).then_some(d)).collect())).collect()
    }

    /// Algorithm 3.
    fn initialize(&mut self, a: Symbol) {
        self.n = 0;
        self.scales.clear();
        self.scales.insert(
            1,
            Scale {
                states: vec![0],
                index: HashMap::from([(0, 0)]),
                tau: vec![Some(a)],
                out: vec![None; self.arities.len()],
            },
        );
    }

    /// Algorithm 4: when the time index reaches a scale, give that scale its
    /// outgoing edges, adjoining the target scales that are missing.
    fn preprocess(&mut self) -> bool {
        let n = self.n;
        if !self.scales.contains_key(&n) {
            return false;
        }
        let mut grew = false;
        for j in 0..self.arities.len() {
            let r = self.arities[j];
            // Line 2.
            if self.scales[&n].out[j].is_some() {
                continue;
            }
            let target = n.checked_mul(r).expect("scale overflow");
            // Line 3.
            if !self.scales.contains_key(&target) {
                let source = &self.scales[&n];
                let copy = Scale {
                    states: source.states.clone(),
                    index: source.index.clone(),
                    tau: source.tau.clone(),
                    out: vec![None; self.arities.len()],
                };
                self.scales.insert(target, copy);
            }
            // Lines 4-7: the digit 0 keeps the residue; the other digits,
            // about which nothing is known, go to the smallest state.
            let source = &self.scales[&n];
            let above = &self.scales[&target];
            let mut table = vec![above.index[&0]; source.states.len() * r as usize];
            for (p, q) in source.states.iter().enumerate() {
                table[p * r as usize] =
                    *above.index.get(q).expect("beyond the horizon all scales have the same states");
            }
            self.scales.get_mut(&n).expect("scale").out[j] = Some(table);
            grew = true;
        }
        grew
    }

    /// The edges `(m', r)` into the scale `m` whose source residue
    /// `n mod m'` is a state: pairs (source scale, arity position), by
    /// increasing source scale (Algorithm 8, line 4).
    fn active_incoming(&self, m: u64) -> Vec<(u64, usize)> {
        let mut edges: Vec<(u64, usize)> = Vec::new();
        for (j, &r) in self.arities.iter().enumerate() {
            if m % r != 0 {
                continue;
            }
            let source = m / r;
            if let Some(scale) = self.scales.get(&source) {
                if scale.out[j].is_some() && scale.index.contains_key(&(self.n % source)) {
                    edges.push((source, j));
                }
            }
        }
        edges.sort_unstable();
        edges
    }

    /// The slot of the table of the edge `(source, r)` that refines the
    /// residue of `n`: state `n mod source`, digit `⌊n / source⌋ mod r`.
    fn slot(&self, source: u64, j: usize) -> usize {
        let r = self.arities[j];
        let p = self.scales[&source].index[&(self.n % source)] as usize;
        p * r as usize + ((self.n / source) % r) as usize
    }

    /// Algorithm 8, for the symbol `a = x[n]`.
    fn absorb(&mut self, a: Symbol) {
        self.total += 1;
        // Line 1.
        let fresh = self.scales.is_empty();
        if fresh {
            self.initialize(a);
        }
        // Line 2.
        let grew = self.preprocess();
        let tables = if self.cached && !grew {
            std::mem::take(&mut self.div)
        } else {
            self.diverge_calls += 1;
            self.diverge()
        };
        let n = self.n;
        let mut changed = false;
        // Line 3. The pass neither adds nor removes scales.
        let order: Vec<u64> = self.scales.keys().copied().filter(|&m| m != 1).collect();
        for m in order {
            // Line 4.
            let incoming = self.active_incoming(m);
            let (row, residue) = (n / m, n % m);
            // Line 5.
            if !self.scales[&m].index.contains_key(&residue) {
                // Line 6.
                for &(source, j) in &incoming {
                    // Line 7.
                    let slot = self.slot(source, j);
                    let p1 = self.scales[&source].out[j].as_ref().expect("edge")[slot] as usize;
                    let q1 = self.scales[&m].states[p1];
                    // Line 8: the residue of n is identified with the state
                    // q', whose subsequence has another symbol at this row.
                    if self.eval(m * row + q1) == a {
                        continue;
                    }
                    changed = true;
                    // Line 9: the smallest state that agrees with q' on all
                    // earlier rows and carries the new symbol at this one.
                    let size = self.scales[&m].states.len();
                    let mut reroute: Option<(u64, usize)> = None;
                    for pt in 0..size {
                        let qt = self.scales[&m].states[pt];
                        if tables[&m][pt * size + p1] >= row
                            && reroute.is_none_or(|(best, _)| qt < best)
                            && self.eval(m * row + qt) == a
                        {
                            reroute = Some((qt, pt));
                        }
                    }
                    if let Some((_, pt)) = reroute {
                        // Line 10.
                        self.scales.get_mut(&source).expect("scale").out[j].as_mut().expect("edge")[slot] = pt as u32;
                    } else {
                        // Lines 12-14: the residue of n becomes a state, with
                        // the transitions of q' on every outgoing edge.
                        let scale = self.scales.get_mut(&m).expect("scale");
                        scale.index.insert(residue, size as u32);
                        scale.states.push(residue);
                        scale.tau.push((m > n).then_some(a));
                        for (jj, table) in scale.out.iter_mut().enumerate() {
                            if let Some(table) = table {
                                let r = self.arities[jj] as usize;
                                let inherited = table[p1 * r..(p1 + 1) * r].to_vec();
                                table.extend(inherited);
                            }
                        }
                        // Line 15.
                        break;
                    }
                }
            }
            // Lines 16-17: once the residue of n is a state, every active
            // edge into m routes it to that state exactly.
            if let Some(&pm) = self.scales[&m].index.get(&residue) {
                for &(source, j) in &incoming {
                    let slot = self.slot(source, j);
                    let entry = &mut self.scales.get_mut(&source).expect("scale").out[j].as_mut().expect("edge")[slot];
                    if *entry != pm {
                        *entry = pm;
                        changed = true;
                    }
                }
            }
        }
        // Line 18.
        let pruned = self.post_process(a);
        // Line 19.
        self.n += 1;

        if self.cached {
            if changed || pruned || fresh {
                self.diverge_calls += 1;
                self.div = self.diverge();
            } else {
                self.div = tables;
            }
        }
        // Algorithm 7, lines 1-3, for the round that is about to be
        // predicted: they depend on n only through the precision F.
        let precision = Weights::precision_for(*self.arities.last().expect("nonempty"), self.n);
        if self.weights.as_ref().is_none_or(|w| w.f_bits != precision) {
            self.weights = Some(Weights::new(&self.arities, precision));
        }
    }

    /// Algorithm 9. Returns whether anything was deleted.
    fn post_process(&mut self, a: Symbol) -> bool {
        let n = self.n;
        // Line 1.
        let mut doomed: Vec<u64> =
            self.scales.iter().filter(|(_, s)| s.states.len() > self.capacity).map(|(&m, _)| m).collect();
        if doomed.is_empty() {
            return false;
        }
        // Line 2.
        while !doomed.is_empty() {
            // Line 3: delete the scales, and the edges that lost an endpoint.
            for m in &doomed {
                self.scales.remove(m);
            }
            let alive: Vec<u64> = self.scales.keys().copied().collect();
            for (&m, scale) in self.scales.iter_mut() {
                for (j, table) in scale.out.iter_mut().enumerate() {
                    if table.is_some() && alive.binary_search(&(m * self.arities[j])).is_err() {
                        *table = None;
                    }
                }
            }
            // Line 4: the scales that are no longer the target of an edge,
            // and those at or below the time index without outgoing edges.
            doomed = alive
                .iter()
                .copied()
                .filter(|&m| {
                    let scale = &self.scales[&m];
                    let unreachable =
                        m != 1
                            && !self.arities.iter().enumerate().any(|(j, &r)| {
                                m % r == 0 && self.scales.get(&(m / r)).is_some_and(|s| s.out[j].is_some())
                            });
                    unreachable || (m <= n && scale.is_sink())
                })
                .collect();
        }
        // Line 5.
        if self.scales.is_empty() {
            self.capacity *= 2;
            self.restarts += 1;
            self.initialize(a);
        }
        true
    }

    /// Algorithm 6 with lines 10-14 as in Algorithm 7, on the given
    /// divergence tables.
    fn vote_with(&self, tables: &BTreeMap<u64, Vec<u64>>) -> Vote {
        let n = self.n;
        let weights = self.weights.as_ref().expect("weights are calibrated after every update");
        // Line 2: the active pairs, one per scale at which the residue of n
        // is a state.
        let active: BTreeMap<u64, usize> =
            self.scales.iter().filter_map(|(&m, scale)| scale.index.get(&(n % m)).map(|&p| (m, p as usize))).collect();

        // Lines 3-9: the leaf edges and their forecasts.
        let mut leaf_edges = Vec::new();
        let mut forecast_of: HashMap<(u64, usize), Symbol> = HashMap::new();
        for (&m, &p) in &active {
            let scale = &self.scales[&m];
            for (j, table) in scale.out.iter().enumerate() {
                let Some(table) = table else { continue };
                let r = self.arities[j];
                let above = &self.scales[&(m * r)];
                let residue = n % (m * r);
                let p1 = table[p * r as usize + ((n / m) % r) as usize] as usize;
                // Line 3: a leaf edge routes the residue of n to another state.
                if above.states[p1] == residue {
                    continue;
                }
                // Line 5.
                let row = n / (m * r);
                // Line 7: for every state of m r, the number of refined
                // residues i m + q̂ below n mod m r that are filed under it.
                let size = above.states.len();
                let mut population = vec![0u64; size];
                for (ph, &qh) in scale.states.iter().enumerate() {
                    for i in 0..r {
                        if i * m + qh < residue {
                            population[table[ph * r as usize + i as usize] as usize] += 1;
                        }
                    }
                }
                // Line 6.
                let mut candidates: Vec<(u64, u64)> = (0..size)
                    .filter(|&pt| tables[&(m * r)][p1 * size + pt] >= row)
                    .map(|pt| (above.states[pt], population[pt]))
                    .collect();
                candidates.sort_unstable();
                // Line 8.
                let mut winner = candidates[0];
                for &c in &candidates[1..] {
                    if c.1 > winner.1 {
                        winner = c;
                    }
                }
                // Line 9.
                let forecast = self.eval(m * r * row + winner.0);
                forecast_of.insert((m, j), forecast);
                leaf_edges.push(LeafEdge {
                    scale: m,
                    arity: r,
                    row,
                    routed: above.states[p1],
                    candidates,
                    winner: winner.0,
                    forecast,
                });
            }
        }

        // Algorithm 7, lines 4-7, by decreasing scale: the unblocked mass
        // θ̂(m) of every scale and, at the active pairs, the mass π̂ voting
        // for each symbol. Masses are integers in units of u = 2^(-F).
        let mut theta: BTreeMap<u64, Nat> = BTreeMap::new();
        let mut pi: BTreeMap<u64, BTreeMap<Symbol, Nat>> = BTreeMap::new();
        for (&m, scale) in self.scales.iter().rev() {
            // Line 5.
            let mass = if scale.is_sink() {
                weights.one()
            } else {
                let mut sum = Nat::zero();
                for (j, table) in scale.out.iter().enumerate() {
                    if table.is_some() {
                        sum = sum.add(&weights.scale(j, &theta[&(m * self.arities[j])]));
                    }
                }
                sum
            };
            theta.insert(m, mass);
            // Lines 6-7.
            if active.contains_key(&m) {
                let mut votes: BTreeMap<Symbol, Nat> = BTreeMap::new();
                for (j, table) in scale.out.iter().enumerate() {
                    if table.is_none() {
                        continue;
                    }
                    let target = m * self.arities[j];
                    if let Some(&forecast) = forecast_of.get(&(m, j)) {
                        // A leaf edge: all the unblocked paths through it
                        // cast its forecast.
                        let share = weights.scale(j, &theta[&target]);
                        let entry = votes.entry(forecast).or_insert_with(Nat::zero);
                        *entry = entry.add(&share);
                    } else {
                        // The residue of n is a state of the target, which
                        // is active: pass its votes down.
                        for (&symbol, mass) in &pi[&target] {
                            let share = weights.scale(j, mass);
                            let entry = votes.entry(symbol).or_insert_with(Nat::zero);
                            *entry = entry.add(&share);
                        }
                    }
                }
                pi.insert(m, votes);
            }
        }

        // Line 8.
        let masses: Vec<(Symbol, Nat)> = pi.remove(&1).expect("the root is active").into_iter().collect();
        let mut best: Option<(&Nat, Symbol)> = None;
        for (symbol, mass) in &masses {
            if !mass.is_zero() && best.is_none_or(|(most, _)| mass > most) {
                best = Some((mass, *symbol));
            }
        }
        // No chain forecasts (the time index is a scale): the model's value.
        let prediction = best.map_or_else(|| self.eval(n), |(_, symbol)| symbol);
        Vote { leaf_edges, precision: weights.f_bits, masses, unblocked: theta.remove(&1).expect("root"), prediction }
    }

    /// The vote behind the next prediction. `None` before the first symbol.
    pub fn vote(&self) -> Option<Vote> {
        if self.scales.is_empty() {
            return None;
        }
        Some(if self.cached { self.vote_with(&self.div) } else { self.vote_with(&self.diverge()) })
    }

    /// Bytes of heap memory currently held by the tables of the predictor.
    pub fn heap_bytes(&self) -> usize {
        use std::mem::size_of;
        let scales: usize = self
            .scales
            .values()
            .map(|s| {
                s.states.capacity() * size_of::<u64>()
                    + s.tau.capacity() * size_of::<Option<Symbol>>()
                    + s.index.capacity() * (size_of::<u64>() + size_of::<u32>())
                    + s.out.iter().flatten().map(|t| t.capacity() * size_of::<u32>()).sum::<usize>()
            })
            .sum();
        scales + self.div.values().map(|t| t.capacity() * size_of::<u64>()).sum::<usize>()
    }
}

impl Predictor for P3 {
    fn predict(&self) -> Option<Symbol> {
        self.vote().map(|v| v.prediction)
    }

    fn update(&mut self, symbol: Symbol) {
        self.absorb(symbol);
    }
}

/// The exponent `η >= 0` with `Σ_{r ∈ R} r^(-η) = 1`, as an `f64`.
pub fn exponent(arities: &[u64]) -> f64 {
    if arities.len() == 1 {
        return 0.0;
    }
    let f = |t: f64| arities.iter().map(|&r| (r as f64).powf(-t)).sum::<f64>();
    let (mut lo, mut hi) = (0.0f64, (arities.len() as f64).log2().ceil().max(1.0));
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if f(mid) >= 1.0 { lo = mid } else { hi = mid }
    }
    lo
}

/// `B(c) = 3 r_max c log2(r_max c)`: the number of wrong forecasts a single
/// edge can make in an epoch of capacity `c` (Kosoy 2026c, Lemma 54).
pub fn edge_budget(r_max: u64, capacity: u64) -> f64 {
    let rc = (r_max * capacity) as f64;
    3.0 * rc * rc.log2()
}

/// The bound of Kosoy 2026c, Lemma 56 on the mistakes of one epoch with
/// capacity `capacity` whose last round has the local index `t >= 1`:
/// `8 K (η ln(r_max T) + ln 2)` with `K = (⌊log2 T⌋ + 1)(B(c) + 1)`.
pub fn epoch_mistake_bound(arities: &[u64], capacity: u64, t: u64) -> f64 {
    assert!(t >= 1);
    let r_max = *arities.iter().max().expect("nonempty") as f64;
    let k = f64::from(t.ilog2() + 1) * (edge_budget(r_max as u64, capacity) + 1.0);
    8.0 * k * (exponent(arities) * (r_max * t as f64).ln() + std::f64::consts::LN_2)
}

/// The bound that the proof of Kosoy 2026c, Lemma 57 gives on the mistakes
/// of P³ on a word of length `n >= 2`, when the predictor went through the
/// capacities `1, 2, ..., 2^restarts`:
///
/// ```text
/// 1 + 8 (η ln(r_max n) + ln 2) (⌊log2 n⌋ + 1) Σ_i (B(2^i) + 1)
/// ```
///
/// By Lemma 44, `2^restarts < 4 (s + σ)` for a word of layered zipline
/// complexity `s` over `σ` symbols.
pub fn mistake_bound(arities: &[u64], restarts: u32, n: u64) -> f64 {
    assert!(n >= 2);
    let r_max = *arities.iter().max().expect("nonempty");
    let budgets: f64 = (0..=restarts).map(|i| edge_budget(r_max, 1 << i) + 1.0).sum();
    1.0 + 8.0
        * (exponent(arities) * (r_max as f64 * n as f64).ln() + std::f64::consts::LN_2)
        * f64::from(n.ilog2() + 1)
        * budgets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seq;

    #[test]
    fn exponents() {
        assert_eq!(exponent(&[2]), 0.0);
        assert!((exponent(&[2, 3, 6]) - 1.0).abs() < 1e-12);
        assert!((exponent(&[2, 3]) - 0.787_884_911_025_869_8).abs() < 1e-12);
    }

    #[test]
    fn first_rounds_and_restarts() {
        let mut p = P3::new(&[2, 3]);
        assert_eq!(p.predict(), None);
        assert!(p.scales().is_empty());
        p.update(5);
        // One symbol: the root alone, beyond the horizon.
        assert_eq!((p.scales(), p.epoch_len(), p.capacity()), (vec![1], 1, 1));
        assert_eq!((p.states(1), p.output(1, 0)), (&[0u64][..], Some(5)));
        assert_eq!(p.predict(), Some(5));
        p.update(5);
        // Position 1 is the scale 1: it got its edges to 2 and 3. The symbol
        // repeated, so nothing had to be repaired.
        assert_eq!((p.scales(), p.restarts()), (vec![1, 2, 3], 0));
        assert!(p.has_edge(1, 2) && p.has_edge(1, 3) && !p.has_edge(2, 2));
        assert_eq!(p.predict(), Some(5));
        p.update(8);
        // A second distinct symbol needs two states beyond the horizon: more
        // than the capacity 1. Everything is deleted, the capacity doubles,
        // and the epoch restarts at this symbol.
        assert_eq!((p.restarts(), p.capacity(), p.epoch_len(), p.len()), (1, 2, 1, 3));
        assert_eq!((p.scales(), p.output(1, 0)), (vec![1], Some(8)));
        assert_eq!(p.predict(), Some(8));
    }

    #[test]
    fn learns_thue_morse_like_tp() {
        // With a single arity and no restart, P³ is TP.
        let n = 1u64 << 12;
        let mut p3 = P3::with_capacity(&[2], 1 << 20);
        let mut tp = crate::tp::Tp::new(2);
        for t in 0..n {
            assert_eq!(p3.predict(), tp.predict(), "round {t}");
            p3.update(seq::thue_morse(t));
            tp.update(seq::thue_morse(t));
        }
        assert_eq!(p3.restarts(), 0);
        assert_eq!(p3.scales(), (0..=12).map(|j| 1u64 << j).collect::<Vec<_>>());
        for j in 1..=12u32 {
            assert_eq!(p3.states(1 << j), tp.states(j as usize));
        }
    }

    #[test]
    fn the_bounds_are_the_formulas_of_the_paper() {
        // B(c) = 3 r c log2(r c).
        assert_eq!(edge_budget(2, 4), 3.0 * 8.0 * 3.0);
        // η = 0 for a single arity: 8 K ln 2 with K = (⌊log2 T⌋ + 1)(B + 1).
        assert_eq!(epoch_mistake_bound(&[2], 4, 1000), 8.0 * (10.0 * 73.0) * std::f64::consts::LN_2);
        let b: f64 = (0..=2).map(|i| edge_budget(2, 1 << i) + 1.0).sum();
        assert_eq!(mistake_bound(&[2], 2, 1000), 1.0 + 8.0 * std::f64::consts::LN_2 * 10.0 * b);
    }
}
