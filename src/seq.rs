//! Exact generators for the sequences the theory talks about.
//!
//! Everything here is computed with integer arithmetic only, so that the
//! generated sequences are *exactly* the mathematical objects (a single wrong
//! symbol would count as noise and show up as extra mistakes).
//!
//! * automatic sequences in closed form ([`thue_morse`], [`period_doubling`],
//!   [`rudin_shapiro`], [`paperfolding`]);
//! * fixed points of morphisms ([`fixed_point`], [`fibonacci_word`], ...);
//! * characteristic (Sturmian) words of arbitrary slope ([`Sturmian`]);
//! * controls with high LZ77 complexity ([`random`], [`champernowne`]).

use crate::Symbol;
use crate::rng::SplitMix64;

// ---------------------------------------------------------------------------
// Automatic sequences, in closed form
// ---------------------------------------------------------------------------

/// The Thue-Morse sequence `0110 1001 1001 0110 ...`: the parity of the
/// number of ones in the binary expansion of `t` (Kosoy 2026a, Example 3.1).
pub fn thue_morse(t: u64) -> Symbol {
    t.count_ones() & 1
}

/// The period-doubling sequence `0100 0101 0100 0100 ...`: the parity of the
/// 2-adic valuation of `t + 1` (Kosoy 2026b, Example D.2). It is the fixed
/// point of `0 -> 01, 1 -> 00`.
pub fn period_doubling(t: u64) -> Symbol {
    (t + 1).trailing_zeros() & 1
}

/// The Rudin-Shapiro sequence `0001 0010 0001 1101 ...`: the parity of the
/// number of (possibly overlapping) occurrences of `11` in the binary
/// expansion of `t`.
pub fn rudin_shapiro(t: u64) -> Symbol {
    (t & (t >> 1)).count_ones() & 1
}

/// The regular paperfolding sequence `1101 1001 1100 100 ...`: writing
/// `t + 1 = 2^k * m` with `m` odd, the value is 1 iff `m = 1 (mod 4)`.
pub fn paperfolding(t: u64) -> Symbol {
    let m = (t + 1) >> (t + 1).trailing_zeros();
    Symbol::from(m & 3 == 1)
}

/// The first `n` symbols of a sequence given by a closed form.
pub fn take(f: impl Fn(u64) -> Symbol, n: usize) -> Vec<Symbol> {
    (0..n as u64).map(f).collect()
}

// ---------------------------------------------------------------------------
// Morphic sequences
// ---------------------------------------------------------------------------

/// The first `n` symbols of the fixed point `h^ω(start)` of the morphism `h`
/// over the alphabet `0..images.len()`, where `images[a] = h(a)`.
///
/// The morphism has to be prolongable on `start` (`h(start)` begins with
/// `start` and is longer than one symbol) and non-erasing on the symbols it
/// reaches (Kosoy 2026a, Definition G.1).
pub fn fixed_point(images: &[&[Symbol]], start: Symbol, n: usize) -> Vec<Symbol> {
    let mut w: Vec<Symbol> = images[start as usize].to_vec();
    assert!(w.len() >= 2 && w[0] == start, "the morphism must be prolongable on the start symbol");
    // w = h(w[0]) h(w[1]) h(w[2]) ...: expand the positions one after another.
    let mut i = 1;
    while w.len() < n {
        assert!(i < w.len(), "the morphism erases symbols: the fixed point is finite");
        let image = images[w[i] as usize];
        w.extend_from_slice(image);
        i += 1;
    }
    w.truncate(n);
    w
}

/// Applies a coding (a letter-to-letter map) to a sequence.
pub fn code(w: &[Symbol], coding: &[Symbol]) -> Vec<Symbol> {
    w.iter().map(|&a| coding[a as usize]).collect()
}

/// The Fibonacci word `0100101001001...`, fixed point of `0 -> 01, 1 -> 0`
/// (Kosoy 2026a, Example 4.1). It is Sturmian, hence not automatic.
pub fn fibonacci_word(n: usize) -> Vec<Symbol> {
    fixed_point(&[&[0, 1], &[0]], 0, n)
}

/// The Tribonacci word, fixed point of `0 -> 01, 1 -> 02, 2 -> 0`.
pub fn tribonacci_word(n: usize) -> Vec<Symbol> {
    fixed_point(&[&[0, 1], &[0, 2], &[0]], 0, n)
}

/// The fixed point `a b bc bcc bccc ...` of `a -> ab, b -> bc, c -> c`
/// (written over `0, 1, 2`).
///
/// The morphism has polynomial growth of degree 2, so the LZ77 complexity of
/// the prefix of length `n` is `Θ(√n)` (Kosoy 2026a, Theorem G.2): a morphic
/// sequence on which the Lempel-Ziv bound is weak.
pub fn quadratic_growth_word(n: usize) -> Vec<Symbol> {
    fixed_point(&[&[0, 1], &[1, 2], &[2]], 0, n)
}

// ---------------------------------------------------------------------------
// Sturmian sequences
// ---------------------------------------------------------------------------

/// The characteristic word of slope `θ = [0; a_1, a_2, ...]`,
///
/// ```text
/// y[t] = floor((t + 2) θ) - floor((t + 1) θ)          (Kosoy 2026a, App. G.3)
/// ```
///
/// evaluated exactly for all `t` below a horizon fixed at construction.
///
/// The slope is given by its continued fraction. If `p/q` is a convergent of
/// even index (so `p/q <= θ`) and `q'` is the next denominator, then
/// `floor(m θ) = floor(m p / q)` for every `1 <= m < q'`: writing
/// `m p = A q + B` with `0 <= B < q`, we have
/// `A + B/q <= m θ < A + B/q + m/(q q') < A + (B + 1)/q <= A + 1`.
/// So a single rational stands in for the irrational slope up to the horizon.
#[derive(Debug, Clone, Copy)]
pub struct Sturmian {
    p: u128,
    q: u128,
    horizon: u64,
}

impl Sturmian {
    /// The characteristic word of slope `[0; a_1, a_2, ...]`, valid for
    /// `t < horizon`. `quotient(j)` returns `a_j >= 1` for `j = 1, 2, ...`.
    pub fn new(mut quotient: impl FnMut(usize) -> u64, horizon: u64) -> Self {
        // Convergents: p_{-1}/q_{-1} = 1/0, p_0/q_0 = 0/1, p_j = a_j p_{j-1} + p_{j-2}.
        let (mut p_prev, mut q_prev) = (1u128, 0u128);
        let (mut p, mut q) = (0u128, 1u128);
        let mut j = 0usize;
        loop {
            let a = u128::from(quotient(j + 1));
            assert!(a >= 1, "partial quotients are positive");
            let (p_next, q_next) = (a * p + p_prev, a * q + q_prev);
            // Positions t < horizon need floor(m θ) for m <= horizon + 1.
            if j.is_multiple_of(2) && q_next > u128::from(horizon) + 1 {
                return Sturmian { p, q, horizon };
            }
            (p_prev, q_prev, p, q) = (p, q, p_next, q_next);
            j += 1;
        }
    }

    /// The slope whose partial quotients repeat `period` forever.
    pub fn periodic(period: &[u64], horizon: u64) -> Self {
        Self::new(|j| period[(j - 1) % period.len()], horizon)
    }

    /// The `t`-th symbol (0 or 1). Panics beyond the horizon.
    pub fn at(&self, t: u64) -> Symbol {
        assert!(t < self.horizon, "position beyond the horizon of this Sturmian word");
        let t = u128::from(t);
        ((t + 2) * self.p / self.q - (t + 1) * self.p / self.q) as Symbol
    }
}

/// The characteristic word of slope `[0; a_1, a_2, ...]` built from
/// *characteristic blocks* (Kosoy 2026a, §G.3.1): `s_0 = 0`,
/// `s_1 = 0^(a_1 - 1) 1`, `s_(j+1) = s_j^(a_(j+1)) s_(j-1)`, each `s_j` with
/// `j >= 1` being a prefix of the word.
///
/// This is an independent construction of the same word as [`Sturmian`]; the
/// tests check that the two agree.
pub fn characteristic_by_blocks(mut quotient: impl FnMut(usize) -> u64, n: usize) -> Vec<Symbol> {
    let a1 = quotient(1) as usize;
    assert!(a1 >= 1, "partial quotients are positive");
    let mut prev: Vec<Symbol> = vec![0];
    let mut cur: Vec<Symbol> = vec![0; a1 - 1];
    cur.push(1);
    let mut j = 1;
    while cur.len() < n {
        let a = quotient(j + 1) as usize;
        assert!(a >= 1, "partial quotients are positive");
        let mut next = Vec::with_capacity(cur.len() * a + prev.len());
        for _ in 0..a {
            next.extend_from_slice(&cur);
        }
        next.extend_from_slice(&prev);
        prev = cur;
        cur = next;
        j += 1;
    }
    cur.truncate(n);
    cur
}

/// The partial quotients of `e - 2 = [0; 1, 2, 1, 1, 4, 1, 1, 6, ...]`: an
/// irrational that is not quadratic, with unbounded quotients.
pub fn quotients_of_e(j: usize) -> u64 {
    if j % 3 == 2 { 2 * (j as u64 + 1) / 3 } else { 1 }
}

// ---------------------------------------------------------------------------
// Other sequences and controls
// ---------------------------------------------------------------------------

/// `pattern` repeated forever, cut at length `n`.
pub fn periodic(pattern: &[Symbol], n: usize) -> Vec<Symbol> {
    assert!(!pattern.is_empty());
    (0..n).map(|t| pattern[t % pattern.len()]).collect()
}

/// The first `n` terms of the linear recurrence
/// `s(t) = a_1 s(t-1) + ... + a_L s(t-L)` modulo `modulus`, which starts
/// with the `L` symbols of `initial`. With `modulus` prime these are the
/// sequences of linear complexity at most `L` over that field: the outputs
/// of shift registers, the powers of a number, the values of a polynomial.
/// They are the kind of sequence of [`crate::bm`].
pub fn linear_recurrence(coefficients: &[Symbol], initial: &[Symbol], modulus: u32, n: usize) -> Vec<Symbol> {
    assert_eq!(coefficients.len(), initial.len(), "one initial symbol per coefficient");
    assert!(modulus >= 1);
    let p = u64::from(modulus);
    let mut s: Vec<Symbol> = initial.iter().map(|&c| c % modulus).collect();
    while s.len() < n {
        let t = s.len();
        let next: u64 = coefficients
            .iter()
            .enumerate()
            .map(|(i, &a)| u64::from(a) % p * u64::from(s[t - 1 - i]) % p)
            .fold(0, |sum, term| (sum + term) % p);
        s.push(next as Symbol);
    }
    s.truncate(n);
    s
}

/// `x` with noise: every symbol is replaced, independently and with
/// probability `rate`, by one of the other symbols of `0..sigma`, each
/// equally likely. The symbols of `x` must be below `sigma >= 2`.
pub fn with_noise(x: &[Symbol], sigma: u32, rate: f64, seed: u64) -> Vec<Symbol> {
    assert!(sigma >= 2, "noise needs another symbol to put");
    assert!((0.0..=1.0).contains(&rate), "a probability");
    let mut rng = SplitMix64::new(seed);
    // 53 uniform bits against the rate, as for a floating-point number.
    let threshold = (rate * (1u64 << 53) as f64) as u64;
    x.iter()
        .map(|&c| {
            assert!(c < sigma, "the symbol {c} is not below {sigma}");
            if rng.next_u64() >> 11 < threshold {
                (c + 1 + rng.below(u64::from(sigma) - 1) as Symbol) % sigma
            } else {
                c
            }
        })
        .collect()
}

/// `n` independent uniform symbols from `0..sigma` (a control: its LZ77
/// complexity is `Θ(n / log n)`, so no Lempel-Ziv predictor can do well).
pub fn random(sigma: u32, seed: u64, n: usize) -> Vec<Symbol> {
    let mut rng = SplitMix64::new(seed);
    (0..n).map(|_| rng.below(u64::from(sigma)) as Symbol).collect()
}

/// The Champernowne word in base `base`: the base-`base` expansions of
/// `1, 2, 3, ...` written one after another, cut at length `n`. Deterministic
/// and simple to describe, but every block occurs in it, so its LZ77
/// complexity is `Θ(n / log n)`: a control that is *not* random.
pub fn champernowne(base: u32, n: usize) -> Vec<Symbol> {
    assert!(base >= 2);
    let mut out = Vec::with_capacity(n + 64);
    let mut k: u64 = 1;
    let mut digits = Vec::new();
    while out.len() < n {
        digits.clear();
        let mut m = k;
        while m > 0 {
            digits.push((m % u64::from(base)) as Symbol);
            m /= u64::from(base);
        }
        out.extend(digits.iter().rev());
        k += 1;
    }
    out.truncate(n);
    out
}

/// A random sequence with a lot of exact repetition: starting from a few
/// random symbols, repeatedly append a copy of a random earlier block, now
/// and then followed by a fresh random symbol. Used by the tests to exercise
/// long phrases and overlapping copies on inputs with no other structure.
pub fn random_repetitive(sigma: u32, seed: u64, n: usize) -> Vec<Symbol> {
    let mut rng = SplitMix64::new(seed);
    let mut out: Vec<Symbol> = Vec::with_capacity(n + 64);
    out.push(rng.below(u64::from(sigma)) as Symbol);
    while out.len() < n {
        if rng.chance(1, 8) {
            out.push(rng.below(u64::from(sigma)) as Symbol);
            continue;
        }
        let start = rng.below(out.len() as u64) as usize;
        // The copy may run past the current end, i.e. overlap itself.
        let len = 1 + rng.below(2 * out.len() as u64) as usize;
        for k in 0..len {
            let s = out[start + k];
            out.push(s);
        }
    }
    out.truncate(n);
    out
}

// ---------------------------------------------------------------------------
// Automata reading the digits of the position
// ---------------------------------------------------------------------------

/// A deterministic finite automaton with output (DFAO) over the digits
/// `0..k`, started in state 0.
///
/// Feeding it the base-`k` digits of a position defines a sequence; the
/// number of states of the automaton bounds the *automaticity* of that
/// sequence (Kosoy 2026b, Definition 3.1), in the direction in which the
/// digits are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dfao {
    /// The base: the number of digits.
    pub k: u32,
    /// `delta[q][i]`: the state reached from state `q` on the digit `i`.
    pub delta: Vec<Vec<u32>>,
    /// `tau[q]`: the symbol output in state `q`.
    pub tau: Vec<Symbol>,
}

impl Dfao {
    /// The number of states.
    pub fn states(&self) -> usize {
        self.tau.len()
    }

    /// The symbol at position `t` when the `depth` lowest base-`k` digits of
    /// `t` are read **least significant first** (right to left), i.e.
    /// `M((⟨t⟩_k^depth)^R)` in the notation of the paper.
    pub fn eval_lsd(&self, mut t: u64, depth: u32) -> Symbol {
        let k = u64::from(self.k);
        let mut q = 0usize;
        for _ in 0..depth {
            q = self.delta[q][(t % k) as usize] as usize;
            t /= k;
        }
        self.tau[q]
    }

    /// The symbol at position `t` when the `depth` lowest base-`k` digits of
    /// `t` are read **most significant first** (left to right).
    pub fn eval_msd(&self, t: u64, depth: u32) -> Symbol {
        let k = u64::from(self.k);
        let mut q = 0usize;
        for j in (0..depth).rev() {
            q = self.delta[q][((t / k.pow(j)) % k) as usize] as usize;
        }
        self.tau[q]
    }

    /// A uniformly random automaton with the given number of states over the
    /// digits `0..k`, with outputs in `0..sigma`.
    pub fn random(k: u32, states: u32, sigma: u32, rng: &mut SplitMix64) -> Self {
        let delta = (0..states).map(|_| (0..k).map(|_| rng.below(u64::from(states)) as u32).collect()).collect();
        let tau = (0..states).map(|_| rng.below(u64::from(sigma)) as Symbol).collect();
        Dfao { k, delta, tau }
    }

    /// The sum of the base-`k` digits modulo `modulus` (`modulus` states).
    /// For `k = modulus = 2` this is the Thue-Morse sequence. When
    /// `k ≡ 1 (mod modulus)` the digit sum is congruent to the number itself
    /// and the sequence is just `t mod modulus`: periodic.
    pub fn digit_sum(k: u32, modulus: u32) -> Self {
        let delta = (0..modulus).map(|q| (0..k).map(|i| (q + i) % modulus).collect()).collect();
        Dfao { k, delta, tau: (0..modulus).collect() }
    }

    /// The period-doubling sequence, least significant digit first: count
    /// the trailing ones of `t` modulo 2 (4 states).
    pub fn period_doubling() -> Self {
        // 0, 1: an even / odd number of ones so far; 2, 3: decided.
        Dfao { k: 2, delta: vec![vec![2, 1], vec![3, 0], vec![2, 2], vec![3, 3]], tau: vec![0, 1, 0, 1] }
    }

    /// The Rudin-Shapiro sequence, least significant digit first: the state
    /// is the last digit and the parity of the number of `11` so far
    /// (4 states).
    pub fn rudin_shapiro() -> Self {
        // state = 2 * last digit + parity
        Dfao { k: 2, delta: vec![vec![0, 2], vec![1, 3], vec![0, 3], vec![1, 2]], tau: vec![0, 1, 0, 1] }
    }

    /// The regular paperfolding sequence, least significant digit first:
    /// skip the trailing ones of `t` and the zero after them; the next digit
    /// decides (4 states).
    pub fn paperfolding() -> Self {
        // 0: in the trailing ones; 1: just after them; 2, 3: decided 0 / 1.
        Dfao { k: 2, delta: vec![vec![1, 0], vec![3, 2], vec![2, 2], vec![3, 3]], tau: vec![1, 1, 0, 1] }
    }

    /// The Cantor word: 1 iff the base-3 expansion contains the digit 1
    /// (2 states, in either reading direction).
    pub fn cantor() -> Self {
        Dfao { k: 3, delta: vec![vec![0, 1, 0], vec![1, 1, 1]], tau: vec![0, 1] }
    }
}

/// An exact layered zipline program (Kosoy 2026c, Definitions 5 and 9).
///
/// The vertices are arranged in layers; all vertices of layer `j` have
/// `arities[j]` children, which are vertices of layer `j + 1` or, in the last
/// layer, symbols. The value of a vertex is the *zip* (round-robin
/// interleaving) of the values of its children. Equivalently (Lemma 18),
/// the symbol at position `t` is found like in an automaton reading the
/// digits of `t` least significant first, in the mixed-radix system whose
/// radices are the arities -- with a different transition table per layer.
///
/// The *width* -- the largest number of vertices in a layer -- bounds the
/// layered zipline complexity `LZLC_R` of every prefix of the value, for
/// every `R` that contains the arities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayeredZlp {
    /// The arity of each layer.
    pub arities: Vec<u64>,
    /// `children[j][v][i]`: the `i`-th child of the vertex `v` of layer `j`:
    /// a vertex of layer `j + 1`, or a symbol if `j` is the last layer. The
    /// root is the vertex 0 of layer 0.
    pub children: Vec<Vec<Vec<u32>>>,
}

impl LayeredZlp {
    /// The length of the value: the product of the arities.
    pub fn len(&self) -> u64 {
        self.arities.iter().product()
    }

    /// Whether the value is empty (it never is).
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The width: the largest number of vertices in a layer.
    pub fn width(&self) -> usize {
        self.children.iter().map(Vec::len).max().unwrap_or(0)
    }

    /// The symbol at position `t` of the value, by descending along the
    /// mixed-radix digits of `t` (Kosoy 2026c, Lemma 18).
    pub fn at(&self, mut t: u64) -> Symbol {
        let mut v = 0usize;
        for (j, &r) in self.arities.iter().enumerate() {
            v = self.children[j][v][(t % r) as usize] as usize;
            t /= r;
        }
        v as Symbol
    }

    /// A random program with the given arity profile, at most `width`
    /// vertices per layer, and symbols in `0..sigma`.
    pub fn random(arities: &[u64], width: u32, sigma: u32, rng: &mut SplitMix64) -> Self {
        assert!(!arities.is_empty() && width >= 1 && sigma >= 1);
        // Layer 0 is the root alone.
        let sizes: Vec<u64> =
            (0..arities.len()).map(|j| if j == 0 { 1 } else { 1 + rng.below(u64::from(width)) }).collect();
        let children = (0..arities.len())
            .map(|j| {
                let targets = if j + 1 < arities.len() { sizes[j + 1] } else { u64::from(sigma) };
                (0..sizes[j]).map(|_| (0..arities[j]).map(|_| rng.below(targets) as u32).collect()).collect()
            })
            .collect();
        LayeredZlp { arities: arities.to_vec(), children }
    }

    /// A random program with the given arity profile that behaves like the
    /// beginning of an infinite mixed-radix sequence: leading zero digits do
    /// not matter.
    ///
    /// Every layer below the root has exactly `width` vertices; the child 0
    /// of a vertex is the vertex with the same index in the next layer (the
    /// symbol `v mod sigma` for the vertex `v` of the last layer), and all
    /// other children are uniformly random. Hence the prefix of length
    /// `arities[0] * ... * arities[j - 1]` of the value is the value of the
    /// program cut after `j` layers, for every `j`: all prefixes are as rich
    /// as the whole word. (In a program with independent layers, the
    /// positions with many leading zeros run through a composition of random
    /// maps, which is nearly constant: long prefixes are trivial.)
    pub fn random_stable(arities: &[u64], width: u32, sigma: u32, rng: &mut SplitMix64) -> Self {
        assert!(!arities.is_empty() && width >= 1 && sigma >= 1);
        let layers = arities.len();
        let children = (0..layers)
            .map(|j| {
                let size = if j == 0 { 1 } else { width };
                let last = j + 1 == layers;
                let targets = if last { u64::from(sigma) } else { u64::from(width) };
                (0..size)
                    .map(|v| {
                        (0..arities[j])
                            .map(|i| match i {
                                0 if last => v % sigma,
                                0 => v,
                                _ => rng.below(targets) as u32,
                            })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        LayeredZlp { arities: arities.to_vec(), children }
    }

    /// The program that an automaton reading `depth` base-`k` digits least
    /// significant first amounts to: all arities equal to `k`.
    pub fn from_dfao(automaton: &Dfao, depth: u32) -> Self {
        let states = automaton.states();
        let children = (0..depth)
            .map(|j| {
                // Layer 0 is the initial state alone.
                let layer = if j == 0 { 1 } else { states };
                (0..layer)
                    .map(|q| {
                        automaton.delta[q]
                            .iter()
                            .map(|&to| if j + 1 < depth { to } else { automaton.tau[to as usize] })
                            .collect()
                    })
                    .collect()
            })
            .collect();
        LayeredZlp { arities: vec![u64::from(automaton.k); depth as usize], children }
    }
}

/// The word `v_n` of length `4^n` of Kosoy 2026b, Example D.1: the symbol at
/// `t > 0` is the binary digit of `t` that sits `n` places above its lowest
/// 1 (the top digit, if that falls outside of the `2n` digits); `v_n[0] = 0`.
///
/// An automaton reading the digits least significant first needs `O(n)`
/// states for it; one reading them most significant first needs `Ω(2^n)`.
pub fn example_d1_rtl(n: u32) -> impl Fn(u64) -> Symbol {
    move |t| if t == 0 { 0 } else { ((t >> (t.trailing_zeros() + n).min(2 * n - 1)) & 1) as Symbol }
}

/// The word `u_n` of length `4^n` of Kosoy 2026b, Example D.1, the mirror
/// image of [`example_d1_rtl`]: the digit `n` places below the highest 1 of
/// `t` (the lowest digit, if that falls outside); `u_n[0] = 0`.
///
/// Easy for an automaton reading most significant digit first (`O(n)`
/// states), hard in the other direction (`Ω(2^n)`).
pub fn example_d1_ltr(n: u32) -> impl Fn(u64) -> Symbol {
    move |t| if t == 0 { 0 } else { ((t >> t.ilog2().saturating_sub(n)) & 1) as Symbol }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digits(s: &str) -> Vec<Symbol> {
        s.bytes().filter(|b| b.is_ascii_digit()).map(|b| Symbol::from(b - b'0')).collect()
    }

    #[test]
    fn known_prefixes() {
        assert_eq!(take(thue_morse, 32), digits("0110 1001 1001 0110 1001 0110 0110 1001"));
        assert_eq!(take(rudin_shapiro, 16), digits("0001 0010 0001 1101"));
        assert_eq!(take(paperfolding, 15), digits("1101 1001 1100 100"));
        // Kosoy 2026a, Equation (25).
        assert_eq!(fibonacci_word(34), digits("0100101001001010010100100101001001"));
        assert_eq!(champernowne(10, 15), digits("123456789101112"));
        assert_eq!(champernowne(2, 11), digits("1 10 11 100 101"));
    }

    #[test]
    fn noise_changes_the_share_it_should() {
        let x = take(thue_morse, 100_000);
        assert_eq!(with_noise(&x, 2, 0.0, 1), x);
        let all: Vec<Symbol> = x.iter().map(|&c| 1 - c).collect();
        assert_eq!(with_noise(&x, 2, 1.0, 1), all);
        for (rate, seed) in [(0.001, 1), (0.01, 2), (0.05, 3), (0.2, 4)] {
            let y = with_noise(&x, 2, rate, seed);
            let changed = x.iter().zip(&y).filter(|(a, b)| a != b).count() as f64;
            // Within five standard deviations of the mean.
            let (mean, deviation) = (rate * 1e5, (rate * (1.0 - rate) * 1e5).sqrt());
            assert!((changed - mean).abs() < 5.0 * deviation, "{changed} changed at rate {rate}");
            // The same seed gives the same noise, another seed another.
            assert_eq!(with_noise(&x, 2, rate, seed), y);
            assert_ne!(with_noise(&x, 2, rate, seed + 100), y);
        }
        // With more symbols, every other symbol is put about equally often.
        let zeros = vec![0; 60_000];
        let y = with_noise(&zeros, 4, 0.5, 9);
        for other in 1..4 {
            let count = y.iter().filter(|&&c| c == other).count();
            assert!((9_300..10_700).contains(&count), "{count} times {other}");
        }
        assert!(y.iter().all(|&c| c < 4));
    }

    #[test]
    fn linear_recurrences() {
        // Fibonacci numbers modulo 10, the powers of 3 modulo 7, squares
        // modulo 11 (third differences vanish: 3, -3, 1), a constant.
        assert_eq!(linear_recurrence(&[1, 1], &[0, 1], 10, 12), [0, 1, 1, 2, 3, 5, 8, 3, 1, 4, 5, 9]);
        assert_eq!(linear_recurrence(&[3], &[1], 7, 8), [1, 3, 2, 6, 4, 5, 1, 3]);
        let squares: Vec<Symbol> = (0..30u32).map(|t| t * t % 11).collect();
        assert_eq!(linear_recurrence(&[3, 8, 1], &[0, 1, 4], 11, 30), squares);
        assert_eq!(linear_recurrence(&[], &[], 5, 4), [0, 0, 0, 0]);
        // The start is cut, and reduced.
        assert_eq!(linear_recurrence(&[1, 0, 0], &[7, 8, 9], 5, 2), [2, 3]);
        // A shift register: s(t+4) = s(t+1) + s(t) has period 15.
        let register = linear_recurrence(&[0, 0, 1, 1], &[1, 0, 0, 0], 2, 45);
        assert_eq!(register[..15], register[15..30]);
        assert!((1..15).all(|shift| register[..15] != register[shift..shift + 15]));
    }

    #[test]
    fn closed_forms_agree_with_morphisms() {
        let n = 5000;
        assert_eq!(take(thue_morse, n), fixed_point(&[&[0, 1], &[1, 0]], 0, n));
        assert_eq!(take(period_doubling, n), fixed_point(&[&[0, 1], &[0, 0]], 0, n));
        // Rudin-Shapiro: coding of a -> ab, b -> ac, c -> db, d -> dc.
        let rs = fixed_point(&[&[0, 1], &[0, 2], &[3, 1], &[3, 2]], 0, n);
        assert_eq!(take(rudin_shapiro, n), code(&rs, &[0, 0, 1, 1]));
        // Paperfolding: coding of a -> ab, b -> cb, c -> ad, d -> cd.
        let pf = fixed_point(&[&[0, 1], &[2, 1], &[0, 3], &[2, 3]], 0, n);
        assert_eq!(take(paperfolding, n), code(&pf, &[1, 1, 0, 0]));
    }

    #[test]
    fn fibonacci_word_is_sturmian() {
        // The Fibonacci word is the characteristic word of slope
        // 1/φ² = [0; 2, 1, 1, 1, ...].
        let n = 20_000;
        let q = |j: usize| if j == 1 { 2 } else { 1 };
        let s = Sturmian::new(q, n as u64);
        assert_eq!(take(|t| s.at(t), n), fibonacci_word(n));
        assert_eq!(characteristic_by_blocks(q, n), fibonacci_word(n));
    }

    #[test]
    fn sturmian_constructions_agree() {
        let n = 30_000usize;
        let mut rng = SplitMix64::new(7);
        let random_quotients: Vec<u64> = (0..64).map(|_| 1 + rng.below(5)).collect();
        let slopes: Vec<Box<dyn Fn(usize) -> u64>> = vec![
            Box::new(|_| 1),
            Box::new(|_| 2),
            Box::new(|j| [1, 2][(j - 1) % 2]),
            Box::new(|j| [3, 1, 4, 1, 5, 9, 2, 6][(j - 1) % 8]),
            Box::new(quotients_of_e),
            Box::new(move |j| random_quotients[(j - 1) % random_quotients.len()]),
        ];
        for q in &slopes {
            let s = Sturmian::new(q, n as u64);
            assert_eq!(take(|t| s.at(t), n), characteristic_by_blocks(q, n));
        }
    }

    #[test]
    fn sturmian_matches_floating_point_on_short_prefixes() {
        // For short prefixes, f64 is accurate enough to evaluate the
        // definition directly.
        let theta = (5f64.sqrt() - 1.0) / 2.0; // 1/φ = [0; 1, 1, 1, ...]
        let s = Sturmian::periodic(&[1], 2000);
        for t in 0..2000u64 {
            let direct = ((t + 2) as f64 * theta).floor() - ((t + 1) as f64 * theta).floor();
            assert_eq!(s.at(t), direct as Symbol);
        }
        let theta = 2f64.sqrt() - 1.0; // [0; 2, 2, 2, ...]
        let s = Sturmian::periodic(&[2], 2000);
        for t in 0..2000u64 {
            let direct = ((t + 2) as f64 * theta).floor() - ((t + 1) as f64 * theta).floor();
            assert_eq!(s.at(t), direct as Symbol);
        }
    }

    #[test]
    fn quotients_of_e_are_right() {
        let got: Vec<u64> = (1..=12).map(quotients_of_e).collect();
        assert_eq!(got, vec![1, 2, 1, 1, 4, 1, 1, 6, 1, 1, 8, 1]);
        // e - 2 = 0.718281828...
        let s = Sturmian::new(quotients_of_e, 5000);
        let theta = std::f64::consts::E - 2.0;
        for t in 0..5000u64 {
            let direct = ((t + 2) as f64 * theta).floor() - ((t + 1) as f64 * theta).floor();
            assert_eq!(s.at(t), direct as Symbol);
        }
    }

    #[test]
    fn automata_compute_the_closed_forms() {
        // Least significant digit first, with any amount of padding.
        for depth in [17, 18, 25] {
            for t in 0..(1u64 << 16) {
                assert_eq!(Dfao::digit_sum(2, 2).eval_lsd(t, depth), thue_morse(t));
                assert_eq!(Dfao::period_doubling().eval_lsd(t, depth), period_doubling(t));
                assert_eq!(Dfao::rudin_shapiro().eval_lsd(t, depth), rudin_shapiro(t));
            }
        }
        // The paperfolding automaton needs two digits beyond the trailing ones.
        for t in 0..(1u64 << 16) {
            assert_eq!(Dfao::paperfolding().eval_lsd(t, 18), paperfolding(t));
        }
        let cantor = fixed_point(&[&[0, 1, 0], &[1, 1, 1]], 0, 3usize.pow(8));
        for (t, &c) in cantor.iter().enumerate() {
            assert_eq!(Dfao::cantor().eval_lsd(t as u64, 8), c);
            assert_eq!(Dfao::cantor().eval_msd(t as u64, 8), c);
        }
        // Digit sums do not depend on the reading direction.
        let d = Dfao::digit_sum(5, 3);
        for t in 0..5u64.pow(5) {
            assert_eq!(d.eval_lsd(t, 5), d.eval_msd(t, 5));
            assert_eq!(d.eval_lsd(t, 5), (0..5).map(|j| (t / 5u64.pow(j) % 5) as u32).sum::<u32>() % 3);
        }
    }

    #[test]
    fn layered_programs_are_zips() {
        // The value of a vertex is the round-robin interleaving of the
        // values of its children (Kosoy 2026b, Equation (8)).
        fn value(h: &LayeredZlp, layer: usize, vertex: usize) -> Vec<Symbol> {
            let kids = &h.children[layer][vertex];
            if layer + 1 == h.arities.len() {
                return kids.clone();
            }
            let parts: Vec<Vec<Symbol>> = kids.iter().map(|&c| value(h, layer + 1, c as usize)).collect();
            let r = parts.len();
            (0..r * parts[0].len()).map(|i| parts[i % r][i / r]).collect()
        }
        let mut rng = SplitMix64::new(3);
        for arities in [vec![2u64, 3, 2], vec![3, 3, 2, 2], vec![2, 2, 2, 2, 2], vec![5, 2, 3], vec![4]] {
            for _ in 0..20 {
                let h = LayeredZlp::random(&arities, 4, 3, &mut rng);
                assert!(h.width() <= 4);
                let direct = value(&h, 0, 0);
                assert_eq!(direct.len() as u64, h.len());
                assert_eq!(take(|t| h.at(t), direct.len()), direct);
            }
        }
        // A stable program: the same, and cutting it after any number of
        // layers yields a prefix of its value.
        for arities in [vec![2u64, 3, 2, 3], vec![3, 2, 2, 3, 2], vec![2, 2, 2, 2, 2, 2], vec![5, 2, 3], vec![3]] {
            for sigma in [2u32, 3] {
                let h = LayeredZlp::random_stable(&arities, 4, sigma, &mut rng);
                assert_eq!(h.width(), if arities.len() == 1 { 1 } else { 4 });
                let whole = value(&h, 0, 0);
                assert_eq!(take(|t| h.at(t), whole.len()), whole);
                for cut in 1..arities.len() {
                    let mut children = h.children[..cut].to_vec();
                    for vertex in &mut children[cut - 1] {
                        for child in vertex {
                            *child %= sigma;
                        }
                    }
                    let head = LayeredZlp { arities: arities[..cut].to_vec(), children };
                    assert_eq!(value(&head, 0, 0), whole[..head.len() as usize]);
                }
            }
        }
        // An automaton is the special case of equal arities.
        for automaton in [Dfao::digit_sum(2, 2), Dfao::rudin_shapiro(), Dfao::cantor(), Dfao::digit_sum(5, 3)] {
            let depth = 6;
            let h = LayeredZlp::from_dfao(&automaton, depth);
            assert!(h.width() <= automaton.states());
            for t in 0..h.len() {
                assert_eq!(h.at(t), automaton.eval_lsd(t, depth));
            }
        }
    }

    #[test]
    fn example_d1_words() {
        // n = 2, 16 symbols, straight from the definition with ⟨t⟩ written
        // most significant digit first over 2n = 4 digits.
        let n = 2u32;
        let digits = |t: u64| -> Vec<u64> { (0..2 * n).rev().map(|j| (t >> j) & 1).collect() };
        for t in 1..16u64 {
            let w = digits(t);
            let leftmost = w.iter().position(|&b| b == 1).unwrap();
            let rightmost = w.iter().rposition(|&b| b == 1).unwrap();
            let u = w[(leftmost + n as usize).min(2 * n as usize - 1)];
            let v = w[rightmost.saturating_sub(n as usize)];
            assert_eq!(u64::from(example_d1_ltr(n)(t)), u, "u at {t}");
            assert_eq!(u64::from(example_d1_rtl(n)(t)), v, "v at {t}");
        }
        assert_eq!(example_d1_ltr(n)(0), 0);
        assert_eq!(example_d1_rtl(n)(0), 0);
    }

    #[test]
    fn quadratic_growth_word_has_the_expected_shape() {
        // a b bc bcc bccc ...
        assert_eq!(quadratic_growth_word(16), digits("0 1 12 122 1222 12222"));
    }
}
