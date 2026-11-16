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
    fn quadratic_growth_word_has_the_expected_shape() {
        // a b bc bcc bccc ...
        assert_eq!(quadratic_growth_word(16), digits("0 1 12 122 1222 12222"));
    }
}
