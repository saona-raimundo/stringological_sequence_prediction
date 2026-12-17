//! Arithmetic-Copy Plurality: a vote over copies along arithmetic
//! progressions (after Kosoy 2026b, §4; Mayer 2026).
//!
//! # The predictor
//!
//! An *equation* says that a sequence repeats itself along two arithmetic
//! progressions (Kosoy 2026b, Definition 4.1):
//!
//! ```text
//! x[σ + a t] = x[σ' + b t]      for t = 0, 1, ..., ℓ - 1.
//! ```
//!
//! The *target* `σ' + b t` moves by `b` while its *source* `σ + a t` moves by
//! `a`. With `a = b = 1` the equation copies a substring, as LZ77 does. Other
//! steps say other things: `x[2t] = x[t]` and `x[4t + 1] = x[2t + 1]` are two
//! of the three equations that make the Thue-Morse sequence (Kosoy 2026b,
//! Example G.1); steps `(2, 2)` copy within two interleaved sequences; steps
//! `(12, 12)` copy within the columns of records of 12 symbols.
//!
//! **ACP** follows all the equations at once whose steps `(a, b)` belong to a
//! finite set `S` ([`Steps`]), and drops an equation when it fails. For every
//! pair `(a, b)`, the positions with the same remainder modulo `b` form a
//! *class*, and a class holds *sources* for its next target `j`: positions
//! `i < j`, each with a weight `V(i)`. In the round of position `j`:
//!
//! 1. For every pair, the sources of the class of `j` vote: `i` gives `V(i)`
//!    votes to `x[i]`. ACP predicts the symbol with the most votes, the
//!    smallest one in a tie (and the smallest symbol seen so far when nothing
//!    votes).
//! 2. The symbol `y = x[j]` is revealed. Let `T` be all the votes and `R`
//!    those for `y`. The sources that voted for another symbol are dropped.
//!    A source `i` that voted for `y` becomes the source `i + a` of the next
//!    target `j + b`, with the weight `V(i) T / R`: the votes of the losers
//!    are divided among the winners, in proportion.
//! 3. If the prediction was wrong, every pair *starts* new sources: all the
//!    positions `i <= j` with `x[i] = y` whose next position `i + a` lies
//!    before the next target `j + b`. They share a weight of `2^56` equally,
//!    and it is added to the weight that such a source may already have.
//!
//! Weights are integers: `T / R` is rounded down to a multiple of `2^-32`,
//! and so is every product, to an integer.
//!
//! The idea of a multiplicative vote over equations is that of ARC-MUWU
//! (Kosoy 2026b, Theorem 4.11, Algorithms 7 and 8, after Joshi et al. 2026).
//! It follows *all* equations between positions below `n`, up to `n^4` of
//! them (Lemma C.3), and is of theoretical interest. What makes the idea
//! practical here: a finite `S`, so that a source and its class determine the
//! equation; sources that start only after a mistake; and the factor `T / R`
//! in every round, instead of a factor 2 after a mistake.
//!
//! # The guarantee
//!
//! A set of literals `(i, x[i])` and equations *represents* `x` when every
//! position is the position of a literal, or the target of an equation whose
//! source lies before it (an ARS: Kosoy 2026b, Definition 4.1; the least size
//! of one is the arithmetic repetition complexity `ARC(x)`).
//!
//! **Theorem 1.** Let `x` have length `n < 2^28` and be represented by `l`
//! literals and `e` equations with steps in `S`. The number `M` of mistakes
//! of ACP satisfies
//!
//! ```text
//! M <= l + e ( 1 + log2( |S| M (n + 1) ) ).
//! ```
//!
//! *Proof.* In step 2 the votes `T` are replaced by at most `R (T / R) = T`,
//! so the total weight of all sources grows only in step 3, by at most `2^56`
//! for every pair and mistake. It is at most `|S| M 2^56` throughout.
//!
//! Cut every equation to those `t` whose source lies before the target. They
//! are consecutive (Mayer 2026, Lemma B.1), and nothing else of the equation
//! represents a position. Now take one equation and let `j_1 < ... < j_m` be
//! those of its targets at which ACP errs. At `j_1` the source `i` of the
//! equation has `x[i] = y`, so it starts in step 3, with a weight of at least
//! `w = ⌊2^56 / c⌋`, where `c <= n` is the number of positions that start with
//! it; and `2^56 / w <= c + 1`, as `c (c + 1) <= 2^56`. From then on it is
//! right at every target of the equation, so it is never dropped. Its weight
//! never falls, because `T >= R`. It at least doubles at `j_2, ..., j_(m-1)`:
//! when ACP errs, the symbol it predicted has at least as many votes as `y`,
//! so `T >= 2 R`. At `j_m` it is at least `2^(m-2) w`, and it is part of `R`,
//! so `2^(m-1) w <= 2 R <= T <= |S| M 2^56`, and
//! `m <= 1 + log2(|S| M (c + 1))`. There is at most one mistake for every
//! literal. ∎
//!
//! The rounding does no harm: a factor of at least 1 or 2 is still at least
//! 1 or 2 after it is rounded down to a multiple of `2^-32`, and an integer
//! times 1 or 2 is an integer.
//!
//! The first target of a pair `(a, b)` is `b` or later, so a pair with
//! `b >= n` never votes, and `|S|` need not count it: a larger `S` costs
//! nothing in the bound until the sequence is long enough to use it.
//!
//! [`mistake_bound`] solves the inequality for `M`. Extra starts ([`Starts`])
//! only replace the factor `M` in the logarithm by the number of starts, at
//! most `n`.
//!
//! # What the theorem covers
//!
//! * **LZ77.** The phrases of the LZ77 factorization are literals and
//!   equations with steps `(1, 1)`. If `(1, 1)` is in `S`, then
//!   `M <= z (1 + log2(|S| M (n + 1)))` for `z` phrases, where the bound of
//!   LZP is `z (1 + log2 n)`. [`RlbwtAcp`] is ACP for this pair alone. Where
//!   LZP forgets everything at the end of a phrase, ACP keeps following the
//!   matches that began in earlier phrases and have not failed.
//! * **Interleaving.** If `P` is a synchronous zipline program for `x` (all
//!   occurrences of a nonterminal have the same step), then `|P|` literals
//!   and equations with equal steps `(d, d)` represent `x` (Kosoy 2026b,
//!   Proposition 4.9), for the steps `d` of the program.
//! * **The class of P³.** The layered programs over a set `R` of arities are
//!   synchronous, and their steps are products of these arities
//!   ([`products`]). A sequence with `s = LZLC_R(x)` has such a program of size
//!   at most `r ⌈log2 n⌉ (s + σ)`, for the largest arity `r` and `σ` symbols
//!   (Kosoy 2026c, Corollary 12), so with the products up to `n` in `S`, ACP
//!   makes `O(r (s + σ) log² n)` mistakes. Kosoy notes this for the predictor
//!   ARC-MUWU (after Theorem 17). The bound of [`crate::p3`] is larger by
//!   logarithmic factors; what P³ adds is a state of polylogarithmic size,
//!   while ACP keeps the whole history.
//! * **Automatic sequences**, by Proposition 2 below, with steps that are
//!   powers of the base.
//! * **Programs with arities that are powers of one integer** `b`, apart from
//!   the root's arity `d`, synchronous or not: `2 |P|` literals and equations
//!   with steps `(d b^i, d b^j)`, `i <= j` (Mayer 2026, Remark A.6). The pairs
//!   `(a, b)` in which `a` divides `b` ([`dividing`]) contain all of these,
//!   for every base and every `d`, up to a largest step.
//! * **Everything, at a price.** With all pairs of steps up to `n`, `l + e`
//!   can be as small as `ARC(x)`, and `ARC(x) <= 2 n^(1/4) ZLC(x)` for the
//!   size `ZLC(x)` of the smallest zipline program (Mayer 2026, Theorem 1.1).
//!   The exponent `1/4` cannot be improved (Corollary 1.3): no predictor
//!   whose guarantee goes through `ARC` is within polylogarithmic factors of
//!   the smallest zipline program for every sequence.
//!
//! **Proposition 2.** Let `x` be a `k`-automatic sequence whose `k`-kernel
//! `{ (x[r + k^m t])_t : 0 <= r < k^m }` has `s` elements. Every prefix of `x`
//! is represented by at most `s (k - 1) + 1` literals and as many equations,
//! with steps `(k^i, k^j)`, `i <= j <= s`.
//!
//! *Proof.* Order the pairs `(m, r)`, `0 <= r < k^m`, lexicographically, and
//! call the first pair that stands for an element of the kernel its *name*.
//! The *children* of `(m, r)` are `(m + 1, r + c k^m)`, `0 <= c < k`. The
//! parent of a name is a name: if an earlier pair stood for the same sequence
//! as the parent, its child for the same `c` would stand for the same
//! sequence as the name, and come before it. So the `s` names form a tree
//! with root `(0, 0)` and depth at most `s - 1`. Of the `s k` children of
//! names, `s - 1` are names. Let `(m, r)` be one of the other
//! `s (k - 1) + 1`, and let `(m', r')` be the name of its sequence, which
//! comes before it. Then `x[r' + k^(m') t] = x[r + k^m t]` for every `t`: an
//! equation with `m' <= m <= s`. Its source lies before its target whenever
//! `t >= 1` (if `m' = m`, then `r' < r`; otherwise the source is less than
//! `k^(m') (t + 1) <= k^m t`), so a literal for `t = 0` completes it. Every
//! position is a target of one of these equations: follow its digits from the
//! least significant one, starting from the root, until they leave the tree. ∎
//!
//! So ACP makes `O(s k log n)` mistakes on such a sequence when `S` has these
//! pairs of powers of `k`. It does not have to be told where the sequence
//! starts: it compares positions with each other, and never with zero.
//!
//! # What it does not do
//!
//! * A finite `S` stops somewhere, and the steps of a program grow with `n`.
//!   A sequence that repeats itself only along steps above the largest one is
//!   learned anew in every class of that step. For longer sequences take more
//!   steps ([`Acp::with_steps`]).
//! * It keeps the whole history, where TP and P³ need polylogarithmic space on
//!   their classes. On a sequence that it does not understand the sources take
//!   much more than that; [`Acp`] then drops pairs, the longest steps first.
//! * A changed symbol breaks every equation that writes it or reads it. Each
//!   is cut at most twice, so a representation with `e` equations grows by at
//!   most `2 e` equations and `e + 1` literals for every changed symbol. That
//!   is a guarantee, and not a good one; see [`crate::noise`].
//!
//! # The implementations
//!
//! [`Acp`] keeps the sources as sets of positions, for any `S`. [`RlbwtAcp`]
//! is the same predictor for `S = {(1, 1)}` on the run-length BWT of Avnery
//! 2026, for histories that do not fit in sets of positions. Both rely on one
//! observation: the sources of a class that started in the same round have the
//! same weight for as long as they live, and those of an earlier start are a
//! subset of those of a later one, since both are the positions with the same
//! recent past as the target, along the steps, up to the start. So a class is
//! a chain of nested sets, and an update treats each of them as a whole. Two
//! sets of the chain with the same number of elements are equal and become
//! one.

mod rlbwt;
mod sets;

use std::collections::HashMap;

pub use rlbwt::RlbwtAcp;
pub use sets::{Acp, Source};

use crate::Symbol;

/// The steps of an equation `x[σ + source t] = x[σ' + target t]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Steps {
    /// How far the target moves.
    pub target: usize,
    /// How far the source moves at the same time.
    pub source: usize,
}

impl Steps {
    /// The source moves by `source` while the target moves by `target`.
    pub fn new(source: usize, target: usize) -> Self {
        assert!(source >= 1 && target >= 1, "steps are positive");
        Steps { target, source }
    }
}

/// The pairs `(d, d)` for `1 <= d <= max`: repetition within interleaved
/// sequences, and within the columns of records of up to `max` symbols.
pub fn equal(max: usize) -> Vec<Steps> {
    (1..=max).map(|d| Steps::new(d, d)).collect()
}

/// The pairs `(d, d)` for the products `d <= max` of the arities, each used
/// any number of times: those of the layered zipline programs over these
/// arities, the class of [`crate::p3`].
pub fn products(arities: &[usize], max: usize) -> Vec<Steps> {
    assert!(arities.iter().all(|&r| r >= 2), "an arity must be at least 2");
    let mut products = vec![1usize];
    let mut next = 0;
    while next < products.len() {
        let larger = arities.iter().filter_map(|&r| products[next].checked_mul(r)).filter(|&d| d <= max);
        let new: Vec<usize> = larger.filter(|d| !products.contains(d)).collect();
        products.extend(new);
        next += 1;
    }
    products.sort_unstable();
    products.dedup();
    products.into_iter().map(|d| Steps::new(d, d)).collect()
}

/// The pairs `(a, b)` in which `a` divides `b`, for `1 <= b <= max`.
pub fn dividing(max: usize) -> Vec<Steps> {
    (1..=max).flat_map(|b| (1..=b).filter(move |a| b % a == 0).map(move |a| Steps::new(a, b))).collect()
}

/// The pairs `(base^i, base^j)` with `i <= j` and `base^j <= max`: those of
/// the automatic sequences in this base.
pub fn powers(base: usize, max: usize) -> Vec<Steps> {
    assert!(base >= 2, "the base must be at least 2");
    let powers: Vec<usize> =
        std::iter::successors(Some(1usize), |&p| p.checked_mul(base)).take_while(|&p| p <= max).collect();
    powers.iter().enumerate().flat_map(|(j, &b)| powers[..=j].iter().map(move |&a| Steps::new(a, b))).collect()
}

/// The pairs that [`Acp::new`] uses. They are 323:
///
/// * [`dividing`]`(32)`, for records and interleaved sequences, and for
///   automatic sequences inside of them;
/// * [`powers`]`(k, 4096)` for every base `k` up to 16, for automatic
///   sequences;
/// * [`products`]`(&[2, 3], 4096)`, for programs that mix these two arities.
pub fn default_steps() -> Vec<Steps> {
    let mut steps = dividing(32);
    steps.extend((2..=16).flat_map(|k| powers(k, 4096)));
    steps.extend(products(&[2, 3], 4096));
    steps.sort_unstable();
    steps.dedup();
    steps
}

/// When the sources of a class start.
///
/// The guarantee needs them to start after a mistake. More starts keep the
/// guarantee, with `n` in the place of `M` in the logarithm, and give more
/// contexts a say: on text they are worth it (`README.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Starts {
    /// After every mistake.
    #[default]
    Mistakes,
    /// Also when 2, 4, 8, ... targets of the class have passed since a
    /// mistake was made at one of them.
    Doubling,
    /// After every target.
    Always,
}

impl Starts {
    /// Whether a class starts sources after a target, given whether it was
    /// predicted wrongly and how many targets of the class have passed since
    /// one was, this one included.
    fn now(self, mistake: bool, since: u64) -> bool {
        mistake
            || match self {
                Starts::Mistakes => false,
                Starts::Doubling => since >= 2 && since.is_power_of_two(),
                Starts::Always => true,
            }
    }
}

/// The weight that the sources of one start share: `2^56`.
const MASS: u128 = 1 << 56;

/// The factor `T / R` has this many binary digits after the point.
const FRACTION: u32 = 32;

/// `⌊2^32 T / R⌋`, the factor of the sources that were right, when there are
/// any.
fn gain(total: u128, right: u128) -> u128 {
    debug_assert!(right <= total);
    // A start adds 2^56 to the weight: this is 2^40 starts.
    assert!(total < 1 << (u128::BITS - FRACTION), "the weights are out of range");
    (total << FRACTION).checked_div(right).unwrap_or(0)
}

/// Sources of one class.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Level<S> {
    /// The weight of the sources of this level that are not in the one
    /// before it.
    weight: u128,
    /// How many sources the set has.
    count: u64,
    set: S,
}

/// The sources of one class: nested sets, from the smallest one, whose
/// sources have the largest weight, to the largest one. A source has the
/// weight of the first level that contains it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Chain<S> {
    levels: Vec<Level<S>>,
}

impl<S> Chain<S> {
    fn new() -> Self {
        Chain { levels: Vec::new() }
    }

    /// The levels, each with the part of its weight that the levels after it
    /// do not have: the votes for a symbol are the sum over the levels of
    /// this part times the number of sources in the whole set with the symbol.
    fn parts(&self) -> impl Iterator<Item = (u128, &Level<S>)> {
        self.levels
            .iter()
            .enumerate()
            .map(|(k, level)| (level.weight - self.levels.get(k + 1).map_or(0, |next| next.weight), level))
    }

    /// The total weight of the sources.
    fn weight(&self) -> u128 {
        self.parts().map(|(part, level)| part * u128::from(level.count)).sum()
    }

    /// Step 2 of the algorithm: `keep` cuts a set to the sources that were
    /// right, moves them on, and returns how many they are.
    fn advance(&mut self, gain: u128, mut keep: impl FnMut(&mut S) -> u64) {
        let mut inner = 0;
        self.levels.retain_mut(|level| {
            let count = keep(&mut level.set);
            // Of two equal sets the first one stays, with its larger weight.
            let stays = count > inner;
            if stays {
                // At most R, as a source of this weight is left; so the
                // product is at most 2^32 T.
                level.weight = (level.weight * gain) >> FRACTION;
                level.count = count;
                inner = count;
            }
            stays
        });
    }

    /// Step 3 of the algorithm: the `count` sources of `set` start. Every
    /// source that the class has is one of them. Returns the weight added.
    fn start(&mut self, set: S, count: u64) -> u128 {
        if count == 0 {
            return 0;
        }
        let share = MASS / u128::from(count);
        for level in &mut self.levels {
            level.weight += share;
        }
        if self.levels.last().is_none_or(|outer| outer.count < count) {
            self.levels.push(Level { weight: share, count, set });
        }
        share * u128::from(count)
    }
}

/// The distinct symbols and the votes of one round.
#[derive(Debug, Clone, Default)]
struct Tally {
    /// The symbols, in the order in which they first occurred. A symbol is
    /// known by its place in this list, its *number*.
    names: Vec<Symbol>,
    numbers: HashMap<Symbol, u32>,
    /// The votes of each symbol.
    votes: Vec<u128>,
    /// The symbols with votes, in the order in which they got them.
    voted: Vec<u32>,
    total: u128,
    /// The smallest symbol.
    smallest: Option<Symbol>,
}

impl Tally {
    /// The number of a symbol, a new one if it has none.
    fn number(&mut self, symbol: Symbol) -> u32 {
        if let Some(&number) = self.numbers.get(&symbol) {
            return number;
        }
        let number = self.names.len() as u32;
        self.names.push(symbol);
        self.numbers.insert(symbol, number);
        self.votes.push(0);
        self.smallest = Some(self.smallest.map_or(symbol, |least| least.min(symbol)));
        number
    }

    /// Forgets the symbol that was numbered last, which has no votes.
    fn forget_last(&mut self) {
        let symbol = self.names.pop().expect("a symbol to forget");
        self.numbers.remove(&symbol);
        self.votes.pop();
        self.smallest = self.names.iter().copied().min();
    }

    /// Takes all votes back.
    fn clear(&mut self) {
        for number in self.voted.drain(..) {
            self.votes[number as usize] = 0;
        }
        self.total = 0;
    }

    fn add(&mut self, number: u32, votes: u128) {
        if votes > 0 {
            let sum = &mut self.votes[number as usize];
            if *sum == 0 {
                self.voted.push(number);
            }
            *sum += votes;
            self.total += votes;
        }
    }

    /// The votes for a symbol.
    fn votes_for(&self, symbol: Symbol) -> u128 {
        self.numbers.get(&symbol).map_or(0, |&number| self.votes[number as usize])
    }

    /// The symbol with the most votes, the smallest one in a tie; the smallest
    /// symbol if there are no votes.
    fn winner(&self) -> Option<Symbol> {
        self.voted
            .iter()
            .map(|&number| (self.votes[number as usize], std::cmp::Reverse(self.names[number as usize])))
            .max()
            .map(|(_, std::cmp::Reverse(symbol))| symbol)
            .or(self.smallest)
    }

    /// The symbols with votes, with their votes.
    fn ballot(&self) -> Vec<(u32, u128)> {
        self.voted.iter().map(|&number| (number, self.votes[number as usize])).collect()
    }

    /// Puts back the votes that [`ballot`](Self::ballot) returned.
    fn restore(&mut self, ballot: &[(u32, u128)]) {
        self.clear();
        for &(number, votes) in ballot {
            self.add(number, votes);
        }
    }
}

/// The bound of Theorem 1 of the [module](self): the largest `M <= n` with
/// `M <= l + e (1 + log2(p N (n + 1)))`, for a sequence of length `n` that is
/// represented by `l` literals and `e` equations with steps among the `p`
/// pairs of the predictor. Here `N`, the number of starts, is `M` with
/// [`Starts::Mistakes`], and `n` otherwise.
///
/// ```
/// use strpred::acp::{self, Acp, Starts, powers};
/// use strpred::seq;
///
/// // The Thue-Morse sequence has an ARS of size 5 at every length: two
/// // literals, x[0] = 0 and x[1] = 1, and three equations (Kosoy 2026b,
/// // Example G.1): x[2t] = x[t], x[4t+1] = x[2t+1], x[4t+3] = x[t].
/// let steps = powers(2, 4);
/// let mut predictor = Acp::with_steps(&steps);
/// let stats = strpred::run(&mut predictor, (0..1 << 16).map(seq::thue_morse));
/// assert_eq!(steps.len(), 6);
/// assert!(stats.mistakes as f64 <= acp::mistake_bound(2, 3, 6, Starts::Mistakes, 1 << 16));
/// ```
pub fn mistake_bound(literals: u64, equations: u64, pairs: usize, starts: Starts, n: u64) -> f64 {
    let (n, pairs) = (n as f64, pairs as f64);
    let allowed = |rounds: f64| literals as f64 + equations as f64 * (1.0 + (pairs * rounds * (n + 1.0)).log2());
    // M <= n, so M <= allowed(n); then M <= allowed(allowed(n)), and so on.
    let mut bound = n.min(allowed(n));
    if starts == Starts::Mistakes {
        loop {
            let next = allowed(bound.max(1.0));
            if next >= bound {
                break;
            }
            bound = next;
        }
    }
    bound
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_step_pairs() {
        let pairs = |steps: &[Steps]| steps.iter().map(|s| (s.source, s.target)).collect::<Vec<_>>();
        assert_eq!(pairs(&equal(3)), [(1, 1), (2, 2), (3, 3)]);
        assert_eq!(pairs(&dividing(4)), [(1, 1), (1, 2), (2, 2), (1, 3), (3, 3), (1, 4), (2, 4), (4, 4)]);
        assert_eq!(pairs(&powers(3, 10)), [(1, 1), (1, 3), (3, 3), (1, 9), (3, 9), (9, 9)]);
        assert_eq!(pairs(&powers(5, 4)), [(1, 1)]);
        let numbers = |steps: &[Steps]| {
            assert!(steps.iter().all(|s| s.source == s.target));
            steps.iter().map(|s| s.target).collect::<Vec<_>>()
        };
        assert_eq!(numbers(&products(&[2, 3], 24)), [1, 2, 3, 4, 6, 8, 9, 12, 16, 18, 24]);
        assert_eq!(numbers(&products(&[4, 6], 100)), [1, 4, 6, 16, 24, 36, 64, 96]);
        assert_eq!(numbers(&products(&[7], 7)), [1, 7]);
        assert_eq!(numbers(&products(&[], 100)), [1]);
        let all = default_steps();
        assert_eq!(all.len(), 323);
        assert!(all.windows(2).all(|w| w[0] < w[1]));
        assert!(all.iter().all(|s| s.target % s.source == 0 && s.target <= 4096));
        assert!(powers(2, 4096).iter().chain(&dividing(32)).all(|s| all.contains(s)));
        assert!(products(&[2, 3], 4096).iter().all(|s| all.contains(s)));
    }

    #[test]
    fn the_gain_is_rounded_down() {
        assert_eq!(gain(10, 10), 1 << 32);
        assert_eq!(gain(10, 5), 2 << 32);
        assert_eq!(gain(10, 3), (10 << 32) / 3);
        assert_eq!(gain(10, 0), 0);
        assert_eq!(gain((1 << 96) - 1, 1), ((1 << 96) - 1) << 32);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_weight_that_would_overflow_is_refused() {
        gain(1 << 96, 1);
    }

    /// Sets of numbers in a chain, in place of sources.
    #[test]
    fn a_chain_is_a_sum_over_its_starts() {
        let mut chain: Chain<Vec<u32>> = Chain::new();
        assert_eq!(chain.start(vec![], 0), 0);
        assert!(chain.levels.is_empty());
        // 2^56 / 4 for each of four sources.
        assert_eq!(chain.start(vec![1, 2, 3, 4], 4), MASS);
        assert_eq!(chain.weight(), MASS);
        let keep = |least: u32| {
            move |set: &mut Vec<u32>| {
                set.retain(|&i| i >= least);
                set.len() as u64
            }
        };
        // Two are right, out of four: they take the votes of the others.
        chain.advance(gain(MASS, MASS / 2), keep(3));
        assert_eq!(chain.levels, [Level { weight: MASS / 2, count: 2, set: vec![3, 4] }]);
        // Three sources start, with those two among them.
        let added = chain.start(vec![3, 4, 5], 3);
        assert_eq!(added, MASS / 3 * 3);
        assert_eq!(
            chain.levels.iter().map(|l| (l.weight, l.count)).collect::<Vec<_>>(),
            [(MASS / 2 + MASS / 3, 2), (MASS / 3, 3)]
        );
        assert_eq!(chain.weight(), MASS / 2 * 2 + MASS / 3 * 3);
        // The two sets become equal: one level is left, with the larger weight.
        chain.advance(1 << FRACTION, keep(4));
        assert_eq!(chain.levels.len(), 2);
        chain.levels[1].set = vec![4];
        chain.advance(1 << FRACTION, keep(0));
        assert_eq!(chain.levels, [Level { weight: MASS / 2 + MASS / 3, count: 1, set: vec![4] }]);
        // A start that adds no source adds weight to those there are.
        assert_eq!(chain.start(vec![4], 1), MASS);
        assert_eq!(chain.levels.len(), 1);
        assert_eq!(chain.weight(), MASS / 2 + MASS / 3 + MASS);
        // Nobody is right: nothing is left.
        chain.advance(0, keep(9));
        assert!(chain.levels.is_empty());
    }

    #[test]
    fn a_tally() {
        let mut tally = Tally::default();
        assert_eq!(tally.winner(), None);
        for (number, symbol) in [7, 3, 9].into_iter().enumerate() {
            assert_eq!(tally.number(symbol), number as u32);
        }
        assert_eq!((tally.number(3), tally.winner()), (1, Some(3)));
        tally.add(2, 5);
        tally.add(0, 2);
        tally.add(1, 0);
        assert_eq!((tally.winner(), tally.total, tally.votes_for(9), tally.votes_for(8)), (Some(9), 7, 5, 0));
        assert_eq!(tally.ballot(), [(2, 5), (0, 2)]);
        tally.add(0, 3);
        assert_eq!(tally.winner(), Some(7), "the smaller symbol wins a tie");
        tally.restore(&[(2, 5), (0, 2)]);
        assert_eq!((tally.winner(), tally.total), (Some(9), 7));
        tally.clear();
        assert_eq!((tally.winner(), tally.total), (Some(3), 0));
        tally.forget_last();
        assert_eq!((tally.names.len(), tally.votes_for(9), tally.number(9)), (2, 0, 2));
    }

    #[test]
    fn the_bound_solves_its_inequality() {
        for (l, e, p, n) in [(2, 3, 6, 1 << 16), (0, 1, 1, 1), (5, 0, 10, 100), (1, 40, 186, 1 << 20), (9, 9, 9, 50)] {
            let allowed = |m: f64| l as f64 + e as f64 * (1.0 + (p as f64 * m * (n as f64 + 1.0)).log2());
            let bound = mistake_bound(l, e, p as usize, Starts::Mistakes, n);
            // Nothing above the bound satisfies M <= allowed(M) and M <= n.
            for m in 1..=2000u32 {
                let m = f64::from(m);
                assert!(m <= bound + 1e-6 || m > n as f64 || m > allowed(m), "{l} {e} {p} {n}: {m} > {bound}");
            }
            // With more starts, what the theorem says for M = n.
            let more = mistake_bound(l, e, p as usize, Starts::Always, n);
            assert!(bound <= more && more == allowed(n as f64).min(n as f64));
        }
    }
}
