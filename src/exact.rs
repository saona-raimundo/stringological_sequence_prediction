//! Certified real arithmetic for the prediction weights of P³.
//!
//! P³ aggregates forecasts with weights `r^(-η)`, where `η` solves
//! `Σ_{r ∈ R} r^(-η) = 1` and is in general irrational. The paper does not
//! leave the arithmetic to floating point: it fixes a precision `F` that
//! grows with the time index, computes a rational `η̂` by a bisection that is
//! robust to evaluation errors, and works with weights rounded *down* to
//! within `2^(-F-1)` (Kosoy 2026c, Algorithms 5 and 7, Lemmas 35 and 36).
//! `F` reaches a few hundred bits, beyond any primitive type.
//!
//! This module supplies exactly what those steps need:
//!
//! * [`Nat`], arbitrary-precision natural numbers;
//! * [`Fixed`], interval arithmetic on fixed-point numbers: every operation
//!   returns an enclosure `[lo, hi]` of the true real result, so that the
//!   error bounds the paper asks for are *checked* at run time rather than
//!   argued on paper;
//! * [`Weights`], the calibrated weights `ρ_r` of Algorithm 7, lines 1-3.

use std::cmp::Ordering;

// ---------------------------------------------------------------------------
// Natural numbers
// ---------------------------------------------------------------------------

/// An arbitrary-precision natural number.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Nat(
    /// Base-2^64 digits, least significant first, without leading zeros.
    Vec<u64>,
);

impl Nat {
    /// Zero.
    pub fn zero() -> Self {
        Nat(Vec::new())
    }

    fn trim(mut self) -> Self {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
        self
    }

    /// The number `v`.
    pub fn from_u64(v: u64) -> Self {
        Nat(vec![v]).trim()
    }

    /// The number `v`.
    pub fn from_u128(v: u128) -> Self {
        Nat(vec![v as u64, (v >> 64) as u64]).trim()
    }

    /// `2^bits`.
    pub fn power_of_two(bits: u32) -> Self {
        Nat::from_u64(1).shl(bits)
    }

    /// Whether the number is zero.
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// The number of binary digits (0 for zero).
    pub fn bit_len(&self) -> u64 {
        match self.0.last() {
            None => 0,
            Some(&top) => 64 * (self.0.len() as u64 - 1) + u64::from(64 - top.leading_zeros()),
        }
    }

    /// `self + other`.
    pub fn add(&self, other: &Nat) -> Nat {
        let (long, short) = if self.0.len() >= other.0.len() { (&self.0, &other.0) } else { (&other.0, &self.0) };
        let mut out = Vec::with_capacity(long.len() + 1);
        let mut carry = 0u128;
        for (i, &a) in long.iter().enumerate() {
            let sum = u128::from(a) + u128::from(short.get(i).copied().unwrap_or(0)) + carry;
            out.push(sum as u64);
            carry = sum >> 64;
        }
        if carry > 0 {
            out.push(carry as u64);
        }
        Nat(out)
    }

    /// `self - other`. Panics if the result would be negative.
    pub fn sub(&self, other: &Nat) -> Nat {
        assert!(*self >= *other, "subtraction below zero");
        let mut out = Vec::with_capacity(self.0.len());
        let mut borrow = false;
        for (i, &a) in self.0.iter().enumerate() {
            let (d, b1) = a.overflowing_sub(other.0.get(i).copied().unwrap_or(0));
            let (d, b2) = d.overflowing_sub(u64::from(borrow));
            out.push(d);
            borrow = b1 || b2;
        }
        debug_assert!(!borrow);
        Nat(out).trim()
    }

    /// `self * other`.
    pub fn mul(&self, other: &Nat) -> Nat {
        if self.is_zero() || other.is_zero() {
            return Nat::zero();
        }
        let mut out = vec![0u64; self.0.len() + other.0.len()];
        for (i, &a) in self.0.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &b) in other.0.iter().enumerate() {
                let cur = u128::from(out[i + j]) + u128::from(a) * u128::from(b) + carry;
                out[i + j] = cur as u64;
                carry = cur >> 64;
            }
            out[i + other.0.len()] = carry as u64;
        }
        Nat(out).trim()
    }

    /// `self * 2^bits`.
    pub fn shl(&self, bits: u32) -> Nat {
        if self.is_zero() {
            return Nat::zero();
        }
        let (limbs, shift) = ((bits / 64) as usize, bits % 64);
        let mut out = vec![0u64; limbs];
        let mut carry = 0u64;
        for &a in &self.0 {
            out.push((a << shift) | carry);
            carry = if shift == 0 { 0 } else { a >> (64 - shift) };
        }
        out.push(carry);
        Nat(out).trim()
    }

    /// `⌊self / 2^bits⌋`.
    pub fn shr(&self, bits: u32) -> Nat {
        let (limbs, shift) = ((bits / 64) as usize, bits % 64);
        if limbs >= self.0.len() {
            return Nat::zero();
        }
        let src = &self.0[limbs..];
        let mut out = Vec::with_capacity(src.len());
        for (i, &a) in src.iter().enumerate() {
            let above = src.get(i + 1).copied().unwrap_or(0);
            out.push(if shift == 0 { a } else { (a >> shift) | (above << (64 - shift)) });
        }
        Nat(out).trim()
    }

    /// `⌈self / 2^bits⌉`.
    pub fn shr_ceil(&self, bits: u32) -> Nat {
        let floor = self.shr(bits);
        if floor.shl(bits) == *self { floor } else { floor.add(&Nat::from_u64(1)) }
    }

    /// `(⌊self / d⌋, self mod d)` for a nonzero `d`.
    pub fn div_rem_small(&self, d: u64) -> (Nat, u64) {
        assert!(d != 0, "division by zero");
        let mut out = vec![0u64; self.0.len()];
        let mut rem = 0u128;
        for i in (0..self.0.len()).rev() {
            let cur = (rem << 64) | u128::from(self.0[i]);
            out[i] = (cur / u128::from(d)) as u64;
            rem = cur % u128::from(d);
        }
        (Nat(out).trim(), rem as u64)
    }

    /// The nearest `f64`, up to the usual rounding of the top 128 bits.
    pub fn to_f64(&self) -> f64 {
        let mut value = 0.0f64;
        for &limb in self.0.iter().rev() {
            value = value * 18_446_744_073_709_551_616.0 + limb as f64;
        }
        value
    }
}

impl Ord for Nat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.len().cmp(&other.0.len()).then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for Nat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// ---------------------------------------------------------------------------
// Interval arithmetic on fixed-point numbers
// ---------------------------------------------------------------------------

/// A nonnegative real number known to lie in `[lo, hi] / 2^p`, for the
/// precision `p` of the [`Fixed`] context that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interval {
    /// A lower bound, in units of `2^(-p)`.
    pub lo: Nat,
    /// An upper bound, in units of `2^(-p)`.
    pub hi: Nat,
}

impl Interval {
    /// `hi - lo`, in units of `2^(-p)`.
    pub fn width(&self) -> Nat {
        self.hi.sub(&self.lo)
    }
}

/// Fixed-point interval arithmetic with `p` fractional bits.
///
/// Every operation rounds the lower bound down and the upper bound up, so
/// the result always encloses the exact real value.
#[derive(Clone, Copy, Debug)]
pub struct Fixed {
    /// The number of fractional bits.
    pub p: u32,
}

impl Fixed {
    /// The integer `v`, exactly.
    pub fn int(&self, v: u64) -> Interval {
        let n = Nat::from_u64(v).shl(self.p);
        Interval { lo: n.clone(), hi: n }
    }

    /// An exactly known number of units `2^(-p)`.
    pub fn exact(&self, units: Nat) -> Interval {
        Interval { lo: units.clone(), hi: units }
    }

    /// The fraction `num / den`.
    pub fn frac(&self, num: u64, den: u64) -> Interval {
        self.div_small(&self.int(num), den)
    }

    /// `a + b`.
    pub fn add(&self, a: &Interval, b: &Interval) -> Interval {
        Interval { lo: a.lo.add(&b.lo), hi: a.hi.add(&b.hi) }
    }

    /// `a * b`.
    pub fn mul(&self, a: &Interval, b: &Interval) -> Interval {
        Interval { lo: a.lo.mul(&b.lo).shr(self.p), hi: a.hi.mul(&b.hi).shr_ceil(self.p) }
    }

    /// `a / d` for a positive integer `d`.
    pub fn div_small(&self, a: &Interval, d: u64) -> Interval {
        let (lo, _) = a.lo.div_rem_small(d);
        let (hi, rem) = a.hi.div_rem_small(d);
        Interval { lo, hi: if rem == 0 { hi } else { hi.add(&Nat::from_u64(1)) } }
    }

    /// `a / 2^bits`.
    pub fn shr(&self, a: &Interval, bits: u32) -> Interval {
        Interval { lo: a.lo.shr(bits), hi: a.hi.shr_ceil(bits) }
    }

    /// `2 atanh(z) = ln((1 + z) / (1 - z))` for `0 <= z <= 1/3`, by the
    /// series `2 Σ z^(2j+1) / (2j+1)`. All terms are nonnegative; the tail
    /// after the term of exponent `e` is at most `(9/8) z^(e+2) / (e+2)`.
    fn two_atanh(&self, z: &Interval) -> Interval {
        // The true argument is at most 1/3; its upper bound may exceed 1/3 by
        // the rounding of one unit, which the slack in the tail bound covers.
        assert!(z.lo.mul(&Nat::from_u64(3)) <= Nat::power_of_two(self.p), "argument above 1/3");
        let square = self.mul(z, z);
        let mut power = z.clone(); // z^(2j+1)
        let mut sum = Interval { lo: Nat::zero(), hi: Nat::zero() };
        let mut exponent = 1u64;
        loop {
            let term = self.div_small(&power, exponent);
            sum = self.add(&sum, &term);
            power = self.mul(&power, &square);
            exponent += 2;
            if power.hi <= Nat::from_u64(1) {
                // The next power is at most one unit (upper bounds are
                // rounded up, so they never reach zero): enlarge the upper
                // bound by the tail bound (9/8) * (next term) < 2 units.
                sum.hi = sum.hi.add(&Nat::from_u64(2));
                break;
            }
        }
        Interval { lo: sum.lo.shl(1), hi: sum.hi.shl(1) }
    }

    /// `ln r` for an integer `r >= 1`: `k ln 2 + ln(r / 2^k)` with
    /// `1 <= r / 2^k < 2`, both logarithms by the series of `2 atanh`.
    pub fn ln(&self, r: u64) -> Interval {
        assert!(r >= 1);
        let k = r.ilog2();
        // ln 2 = 2 atanh(1/3); ln x = 2 atanh((x - 1) / (x + 1)).
        let ln2 = self.two_atanh(&self.frac(1, 3));
        let whole =
            Interval { lo: ln2.lo.mul(&Nat::from_u64(u64::from(k))), hi: ln2.hi.mul(&Nat::from_u64(u64::from(k))) };
        let rest = r - (1 << k);
        if rest == 0 {
            return whole;
        }
        self.add(&whole, &self.two_atanh(&self.frac(rest, r + (1 << k))))
    }

    /// An enclosure of `exp(-v)` for the exactly known `v = units / 2^p` in
    /// `[0, 1/2]`, by the alternating Taylor series, whose terms decrease.
    fn exp_neg_point(&self, units: &Nat) -> Interval {
        let one = Nat::power_of_two(self.p);
        assert!(units.shl(1) <= one, "argument above 1/2");
        if units.is_zero() {
            return self.int(1);
        }
        let v = self.exact(units.clone());
        // Even-order terms count positively, odd-order terms negatively.
        let (mut plus, mut minus) = (self.int(1), Interval { lo: Nat::zero(), hi: Nat::zero() });
        let mut term = self.int(1);
        let mut order = 0u64;
        loop {
            order += 1;
            term = self.div_small(&self.mul(&term, &v), order);
            if order % 2 == 1 {
                minus = self.add(&minus, &term);
            } else {
                plus = self.add(&plus, &term);
            }
            if term.hi <= Nat::from_u64(1) {
                break;
            }
        }
        // The last term added is at most one unit (upper bounds are rounded
        // up, so they never reach zero). The neglected tail alternates with
        // decreasing terms: it changes the sum by less than one unit either
        // way.
        let unit = Nat::from_u64(1);
        let lo = if plus.lo > minus.hi.add(&unit) { plus.lo.sub(&minus.hi).sub(&unit) } else { Nat::zero() };
        let hi = plus.hi.add(&unit).sub(&minus.lo).min(one);
        Interval { lo, hi }
    }

    /// `exp(-w)` for `w >= 0`: halve the argument until it is at most `1/2`,
    /// use the Taylor series, and square back.
    pub fn exp_neg(&self, w: &Interval) -> Interval {
        let halvings = (w.hi.bit_len() + 1).saturating_sub(u64::from(self.p)) as u32;
        let v = self.shr(w, halvings);
        // exp(-v) decreases in v.
        let mut e = Interval { lo: self.exp_neg_point(&v.hi).lo, hi: self.exp_neg_point(&v.lo).hi };
        for _ in 0..halvings {
            e = self.mul(&e, &e);
        }
        e
    }

    /// `r^(-t) = exp(-t ln r)` for an integer `r >= 1` and `t >= 0`.
    pub fn pow_neg(&self, r: u64, t: &Interval) -> Interval {
        self.exp_neg(&self.mul(t, &self.ln(r)))
    }
}

// ---------------------------------------------------------------------------
// The weights of P³
// ---------------------------------------------------------------------------

/// `⌈log2 v⌉` for `v >= 1`.
pub fn ceil_log2(v: u128) -> u32 {
    assert!(v >= 1);
    u128::BITS - (v - 1).leading_zeros()
}

/// Extra fractional bits carried beyond the `F` bits of the vote.
const GUARD_BITS: u32 = 64;

/// The calibrated arithmetic of the prediction vote of P³
/// (Kosoy 2026c, Algorithm 7, lines 1-3).
///
/// For a set of arities `R` and a precision `F`, it holds the unit
/// `u = 2^(-F)` and, for every `r ∈ R`, a weight `ρ_r` with
/// `0 <= r^(-η̂) - ρ_r <= 2^(-F-1)`, where `η̂ = Bisect(ε) + 3ε` and
/// `ε = u / (16 ⌈log2 r_max⌉)`. By Lemma 36, `0 <= η̂ - η <= 6ε` and
/// `0 <= r^(-η) - ρ_r <= u`.
#[derive(Clone, Debug)]
pub struct Weights {
    /// The precision `F` of the vote: masses are multiples of `2^(-F)`.
    pub f_bits: u32,
    /// The working precision of the weights.
    p: u32,
    /// `ρ_r` for each arity, in units of `2^(-p)`.
    rho: Vec<Nat>,
    /// An enclosure of `η̂`, in units of `2^(-p)`.
    eta_hat: Interval,
    /// The number of iterations Bisect ran.
    pub bisect_iterations: u32,
}

impl Weights {
    /// The precision `F = (⌈log r_max⌉ + 1) ⌈log(2 r_max n)⌉ + 2` that
    /// Algorithm 7 uses at time index `n >= 1` (line 1).
    pub fn precision_for(r_max: u64, n: u64) -> u32 {
        assert!(r_max >= 2 && n >= 1);
        (ceil_log2(u128::from(r_max)) + 1) * ceil_log2(2 * u128::from(r_max) * u128::from(n)) + 2
    }

    /// Lines 1-3 of Algorithm 7 for the arities `arities` (distinct, each at
    /// least 2) at precision `f_bits`.
    pub fn new(arities: &[u64], f_bits: u32) -> Self {
        assert!(!arities.is_empty() && arities.iter().all(|&r| r >= 2));
        let fx = Fixed { p: f_bits + GUARD_BITS };
        let count = arities.len() as u64;
        let r_max = *arities.iter().max().expect("nonempty");
        let a = u64::from(ceil_log2(u128::from(r_max))); // ⌈log r_max⌉ >= 1
        // ε = 2^(-F) / (16 a), in units of 2^(-p): an enclosure, and a lower
        // bound to compare enclosure widths against.
        let epsilon = fx.shr(&fx.frac(1, 16 * a), f_bits);
        let logs: Vec<Interval> = arities.iter().map(|&r| fx.ln(r)).collect();
        let power = |index: usize, t: &Interval| fx.exp_neg(&fx.mul(t, &logs[index]));

        // Algorithm 5, Bisect(ε). The bracket [l, h] has dyadic endpoints:
        // l = numerator / 2^j and h = l + H / 2^j, with H = ⌈log |R|⌉.
        let h0 = u64::from(ceil_log2(u128::from(count)));
        let mut numerator = Nat::zero();
        let mut j = 0u32;
        // Line 2: while h - l > ε / (2 |R| a), i.e. while
        // H * 32 |R| a² * 2^F > 2^j.
        let scale = Nat::from_u64(h0 * 32 * count * a * a).shl(f_bits);
        while scale > Nat::power_of_two(j) {
            // Line 3: t = (l + h) / 2 = (2 numerator + H) / 2^(j+1).
            let middle = numerator.shl(1).add(&Nat::from_u64(h0));
            assert!(j < fx.p, "the bracket is finer than the working precision");
            let t = fx.exact(middle.shl(fx.p - (j + 1)));
            // Line 4: f̃ with |f̃ - f(t)| <= ε / 2, where f(t) = Σ r^(-t):
            // the midpoint of an enclosure of width at most ε.
            let mut f = Interval { lo: Nat::zero(), hi: Nat::zero() };
            for index in 0..arities.len() {
                f = fx.add(&f, &power(index, &t));
            }
            assert!(f.width() <= epsilon.lo, "f(t) is not known to within ε");
            // Line 5: f̃ >= 1 iff lo + hi >= 2.
            if f.lo.add(&f.hi) >= Nat::power_of_two(fx.p + 1) {
                numerator = middle;
            } else {
                numerator = numerator.shl(1);
            }
            j += 1;
        }
        // Line 6 returns l; line 2 of Algorithm 7: η̂ = l + 3ε.
        let l = if j <= fx.p { numerator.shl(fx.p - j) } else { unreachable!("j < p inside the loop") };
        let three_epsilon = Interval { lo: epsilon.lo.mul(&Nat::from_u64(3)), hi: epsilon.hi.mul(&Nat::from_u64(3)) };
        let eta_hat = fx.add(&fx.exact(l), &three_epsilon);

        // Line 3 of Algorithm 7: ρ_r in [0, r^(-η̂)] with r^(-η̂) - ρ_r <= 2^(-F-1).
        let tolerance = Nat::power_of_two(fx.p - f_bits - 1);
        let rho: Vec<Nat> = (0..arities.len())
            .map(|index| {
                let enclosure = power(index, &eta_hat);
                assert!(enclosure.width() <= tolerance, "r^(-η̂) is not known to within 2^(-F-1)");
                enclosure.lo
            })
            .collect();
        Weights { f_bits, p: fx.p, rho, eta_hat, bisect_iterations: j }
    }

    /// The mass 1, in units of `u = 2^(-F)`.
    pub fn one(&self) -> Nat {
        Nat::power_of_two(self.f_bits)
    }

    /// `⌊ρ_r x⌋_u` for the arity at position `index` and a mass `x` given in
    /// units of `u`: the product rounded down to a multiple of `u`
    /// (Algorithm 7, lines 5 and 7).
    pub fn scale(&self, index: usize, mass: &Nat) -> Nat {
        self.rho[index].mul(mass).shr(self.p)
    }

    /// `ρ_r` for the arity at position `index`, as an `f64`.
    pub fn rho(&self, index: usize) -> f64 {
        self.rho[index].to_f64() / 2f64.powi(self.p as i32)
    }

    /// `ρ_r` for the arity at position `index`, in units of `2^(-p)`, with
    /// the working precision `p`.
    pub fn rho_exact(&self, index: usize) -> (&Nat, u32) {
        (&self.rho[index], self.p)
    }

    /// The enclosure of `η̂`, in units of `2^(-p)`, with the precision `p`.
    pub fn eta_hat(&self) -> (&Interval, u32) {
        (&self.eta_hat, self.p)
    }

    /// `η̂` as an `f64`.
    pub fn eta(&self) -> f64 {
        self.eta_hat.lo.to_f64() / 2f64.powi(self.p as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::SplitMix64;

    fn random_nat(rng: &mut SplitMix64, limbs: usize) -> Nat {
        Nat((0..limbs).map(|_| rng.next_u64()).collect()).trim()
    }

    #[test]
    fn natural_numbers_agree_with_u128() {
        let mut rng = SplitMix64::new(1);
        for _ in 0..2000 {
            let (a, b) = (rng.next_u64() >> rng.below(64), rng.next_u64() >> rng.below(64));
            let (na, nb) = (Nat::from_u64(a), Nat::from_u64(b));
            assert_eq!(na.add(&nb), Nat::from_u128(u128::from(a) + u128::from(b)));
            assert_eq!(na.mul(&nb), Nat::from_u128(u128::from(a) * u128::from(b)));
            assert_eq!(na.cmp(&nb), a.cmp(&b));
            if a >= b {
                assert_eq!(na.sub(&nb), Nat::from_u64(a - b));
            }
            let wide = u128::from(a) << 64 | u128::from(b);
            let bits = rng.below(128) as u32;
            assert_eq!(Nat::from_u128(wide).shr(bits), Nat::from_u128(wide >> bits));
            assert_eq!(Nat::from_u128(wide >> bits).shl(bits), Nat::from_u128((wide >> bits) << bits));
            let d = 1 + rng.next_u64() % 1000;
            assert_eq!(
                Nat::from_u128(wide).div_rem_small(d),
                (Nat::from_u128(wide / u128::from(d)), (wide % u128::from(d)) as u64)
            );
            assert_eq!(Nat::from_u128(wide).bit_len(), u64::from(128 - wide.leading_zeros()));
        }
    }

    #[test]
    fn natural_number_identities_on_many_limbs() {
        let mut rng = SplitMix64::new(2);
        for _ in 0..300 {
            let (a, b, c) = (random_nat(&mut rng, 5), random_nat(&mut rng, 3), random_nat(&mut rng, 4));
            // Distributivity, commutativity, and add/sub as inverses.
            assert_eq!(a.mul(&b.add(&c)), a.mul(&b).add(&a.mul(&c)));
            assert_eq!(a.mul(&b), b.mul(&a));
            assert_eq!(a.add(&b).sub(&b), a);
            // Shifts are multiplications by powers of two.
            let bits = rng.below(200) as u32;
            assert_eq!(a.shl(bits), a.mul(&Nat::power_of_two(bits)));
            assert_eq!(a.shl(bits).shr(bits), a);
            let floor = a.shr(bits);
            let ceil = a.shr_ceil(bits);
            assert!(floor.shl(bits) <= a && a <= ceil.shl(bits));
            assert!(ceil.sub(&floor) <= Nat::from_u64(1));
            // Division by a small number.
            let d = 1 + rng.next_u64() % 100_000;
            let (q, r) = a.div_rem_small(d);
            assert!(r < d);
            assert_eq!(q.mul(&Nat::from_u64(d)).add(&Nat::from_u64(r)), a);
        }
        assert!(Nat::zero().is_zero());
        assert_eq!(Nat::zero().bit_len(), 0);
        assert_eq!(Nat::power_of_two(200).bit_len(), 201);
    }

    /// Parses a decimal number `0.d1 d2 ...` or `i.d1 d2 ...` into the pair
    /// (numerator, number of decimals).
    fn decimal(text: &str) -> (Nat, u32) {
        let mut value = Nat::zero();
        let mut decimals = 0;
        let mut after_point = false;
        for c in text.chars() {
            if c == '.' {
                after_point = true;
                continue;
            }
            value = value.mul(&Nat::from_u64(10)).add(&Nat::from_u64(c.to_digit(10).unwrap().into()));
            decimals += u32::from(after_point);
        }
        (value, decimals)
    }

    /// Checks that the enclosure contains the reference value, given by its
    /// first decimals (truncated), and is tight.
    fn assert_encloses(fx: &Fixed, got: &Interval, reference: &str) {
        let (value, decimals) = decimal(reference);
        let mut scale = Nat::from_u64(1);
        for _ in 0..decimals {
            scale = scale.mul(&Nat::from_u64(10));
        }
        // lo / 2^p <= value / 10^d + 10^(-d)  and  value / 10^d <= hi / 2^p.
        assert!(got.lo.mul(&scale) <= value.add(&Nat::from_u64(1)).shl(fx.p), "lower bound above {reference}");
        assert!(value.shl(fx.p) <= got.hi.mul(&scale), "upper bound below {reference}");
        assert!(got.width().bit_len() <= 24, "enclosure of {reference} is {} units wide", got.width().to_f64());
    }

    // 60 decimals each, from an independent arbitrary-precision library.
    const LN_2: &str = "0.693147180559945309417232121458176568075500134360255254120680";
    const LN_3: &str = "1.098612288668109691395245236922525704647490557822749451734694";
    const LN_7: &str = "1.945910149055313305105352743443179729637084729581861188459390";
    const LN_10: &str = "2.302585092994045684017991454684364207601101488628772976033327";
    const EXP_M1: &str = "0.367879441171442321595523770161460867445811131031767834507836";
    const EXP_M5: &str = "0.006737946999085467096636048423148424248849585027355085430305";
    const POW_3_M075: &str = "0.438691337650830820273072967265666351720022863401940725577307";
    const POW_10_M25: &str = "0.003162277660168379331998893544432718533719555139325216826857";
    const ETA_2_4: &str = "0.694241913630617301738790266898595223463567285227129715980989";
    const ETA_2_3: &str = "0.787884911025869783628555917298434738269083137354182194199332";

    #[test]
    fn logarithms_and_exponentials_enclose_the_true_values() {
        for p in [64, 128, 190, 260] {
            let fx = Fixed { p };
            // Compare on as many decimals as the precision resolves.
            let cut = |s: &str| s[..(2 + (p as usize * 3 / 10).min(58))].to_string();
            assert_encloses(&fx, &fx.ln(2), &cut(LN_2));
            assert_encloses(&fx, &fx.ln(3), &cut(LN_3));
            assert_encloses(&fx, &fx.ln(7), &cut(LN_7));
            assert_encloses(&fx, &fx.ln(10), &cut(LN_10));
            assert_encloses(&fx, &fx.exp_neg(&fx.int(1)), &cut(EXP_M1));
            assert_encloses(&fx, &fx.exp_neg(&fx.int(5)), &cut(EXP_M5));
            assert_encloses(&fx, &fx.pow_neg(3, &fx.frac(3, 4)), &cut(POW_3_M075));
            assert_encloses(&fx, &fx.pow_neg(10, &fx.frac(5, 2)), &cut(POW_10_M25));
            assert_eq!(fx.ln(1), fx.int(0));
            assert_eq!(fx.exp_neg(&fx.int(0)), fx.int(1));
        }
    }

    #[test]
    fn interval_operations_round_outwards() {
        // On exactly known operands the exact result is a rational number;
        // each operation must enclose it, in an interval at most one unit wide.
        let mut rng = SplitMix64::new(3);
        for p in [10u32, 64, 100, 257] {
            let fx = Fixed { p };
            let scale = Nat::power_of_two(p);
            for _ in 0..300 {
                let (a, b) = (random_nat(&mut rng, 1 + p as usize / 40), random_nat(&mut rng, 1 + p as usize / 50));
                let (ia, ib) = (fx.exact(a.clone()), fx.exact(b.clone()));
                // Product: a b / 2^(2p), in units of 2^(-p): a b / 2^p.
                let product = fx.mul(&ia, &ib);
                let exact = a.mul(&b);
                assert!(product.lo.mul(&scale) <= exact && exact <= product.hi.mul(&scale));
                assert!(product.width() <= Nat::from_u64(1));
                // Quotient by a small integer.
                let d = 1 + rng.next_u64() % 1000;
                let quotient = fx.div_small(&ia, d);
                assert!(quotient.lo.mul(&Nat::from_u64(d)) <= a && a <= quotient.hi.mul(&Nat::from_u64(d)));
                assert!(quotient.width() <= Nat::from_u64(1));
                // Division by a power of two.
                let bits = rng.below(u64::from(p)) as u32;
                let shifted = fx.shr(&ia, bits);
                assert!(shifted.lo.shl(bits) <= a && a <= shifted.hi.shl(bits));
                assert!(shifted.width() <= Nat::from_u64(1));
                // Sums are exact.
                assert_eq!(fx.add(&ia, &ib), fx.exact(a.add(&b)));
            }
            // An inexact product must have a strictly larger upper bound.
            let third = fx.frac(1, 3);
            let ninth = fx.mul(&third, &third);
            assert!(ninth.lo < ninth.hi);
            assert!(ninth.lo.mul(&Nat::from_u64(9)) <= scale && scale <= ninth.hi.mul(&Nat::from_u64(9)));
        }
    }

    #[test]
    fn enclosures_at_different_precisions_intersect() {
        // The true value lies in the enclosure at every precision, so two
        // enclosures of the same number can never be disjoint. The one at
        // the higher precision is far tighter than a unit of the lower one,
        // which makes this sharp for both bounds of the latter.
        let (coarse, fine) = (Fixed { p: 70 }, Fixed { p: 330 });
        let check = |what: &str, low: &Interval, high: &Interval| {
            let shift = fine.p - coarse.p;
            assert!(low.lo.shl(shift) <= high.hi, "{what}: lower bound above the true value");
            assert!(high.lo <= low.hi.shl(shift), "{what}: upper bound below the true value");
        };
        for r in [2u64, 3, 5, 6, 7, 10, 12, 100, 12345] {
            check(&format!("ln {r}"), &coarse.ln(r), &fine.ln(r));
            for (num, den) in [(1u64, 1u64), (3, 4), (1, 7), (22, 7), (9, 2), (1, 1000)] {
                check(
                    &format!("{r}^(-{num}/{den})"),
                    &coarse.pow_neg(r, &coarse.frac(num, den)),
                    &fine.pow_neg(r, &fine.frac(num, den)),
                );
            }
        }
        for (num, den) in [(0u64, 1u64), (1, 3), (1, 2), (2, 3), (1, 1), (5, 2), (17, 3), (40, 1)] {
            check(
                &format!("exp(-{num}/{den})"),
                &coarse.exp_neg(&coarse.frac(num, den)),
                &fine.exp_neg(&fine.frac(num, den)),
            );
        }
    }

    #[test]
    fn low_precision_enclosures_contain_the_floating_point_values() {
        // With few fractional bits the series stop after a term or two, the
        // roundings are few, and the bounds on the neglected tails are what
        // keeps the enclosures valid. Sweep small arguments at every low
        // precision against the standard library, which is exact for this
        // purpose: its error is far below a unit of 2^(-p).
        let mut rng = SplitMix64::new(8);
        for p in 2..=30u32 {
            let fx = Fixed { p };
            let unit = 0.5f64.powi(p as i32);
            let check = |what: &str, got: &Interval, truth: f64| {
                let (lo, hi) = (got.lo.to_f64() * unit, got.hi.to_f64() * unit);
                assert!(lo <= truth + 1e-13, "p = {p}, {what}: lower bound {lo} above {truth}");
                assert!(hi >= truth - 1e-13, "p = {p}, {what}: upper bound {hi} below {truth}");
            };
            for r in 1..=600u64 {
                check(&format!("ln {r}"), &fx.ln(r), (r as f64).ln());
            }
            // The series behind the logarithm, on the rationals up to 1/3
            // (inside `ln`, the slack of `ln 2` hides its rounding).
            for b in 3..=150u64 {
                for a in 0..=b / 3 {
                    let z = a as f64 / b as f64;
                    check(&format!("2 atanh({a}/{b})"), &fx.two_atanh(&fx.frac(a, b)), 2.0 * z.atanh());
                }
            }
            // exp(-v) on the points of [0, 1/2] (all of them while they are
            // few), and on larger arguments, which are halved first.
            let half = 1u64 << (p - 1);
            for j in 0..=half.min(3000) {
                let units = if half <= 3000 { j } else { rng.below(half + 1) };
                let v = units as f64 * unit;
                check(&format!("exp(-{v})"), &fx.exp_neg(&fx.exact(Nat::from_u64(units))), (-v).exp());
            }
            for _ in 0..300 {
                let units = rng.below(40 << p);
                let w = units as f64 * unit;
                check(&format!("exp(-{w})"), &fx.exp_neg(&fx.exact(Nat::from_u64(units))), (-w).exp());
            }
            for r in [2u64, 3, 5, 6, 10, 97] {
                for (num, den) in [(1u64, 2u64), (1, 3), (3, 4), (1, 1), (7, 5), (5, 2)] {
                    let truth = (r as f64).powf(-(num as f64) / den as f64);
                    check(&format!("{r}^(-{num}/{den})"), &fx.pow_neg(r, &fx.frac(num, den)), truth);
                }
            }
        }
    }

    #[test]
    fn powers_satisfy_their_identities() {
        let fx = Fixed { p: 200 };
        let contains = |outer: &Interval, inner: &Interval| outer.lo <= inner.hi && inner.lo <= outer.hi;
        for r in [2u64, 3, 5, 6, 10, 17, 64, 1000] {
            // r^(-1) = 1 / r and r^(-2) = 1 / r².
            assert!(contains(&fx.pow_neg(r, &fx.int(1)), &fx.frac(1, r)), "{r}^-1");
            assert!(contains(&fx.pow_neg(r, &fx.int(2)), &fx.frac(1, r * r)), "{r}^-2");
            // r^(-s) r^(-t) = r^(-(s + t)).
            let (s, t) = (fx.frac(3, 7), fx.frac(11, 5));
            let product = fx.mul(&fx.pow_neg(r, &s), &fx.pow_neg(r, &t));
            assert!(contains(&product, &fx.pow_neg(r, &fx.add(&s, &t))), "{r}: product rule");
            // Decreasing in the exponent.
            assert!(fx.pow_neg(r, &t).hi < fx.pow_neg(r, &s).lo);
            assert!(fx.pow_neg(r, &t).width().bit_len() <= 24);
        }
    }

    #[test]
    fn the_precision_of_algorithm_7() {
        // F = (⌈log r_max⌉ + 1) ⌈log(2 r_max n)⌉ + 2.
        assert_eq!(Weights::precision_for(2, 1), 2 * 2 + 2);
        assert_eq!(Weights::precision_for(3, 1_000_000), 3 * 23 + 2);
        assert_eq!(Weights::precision_for(10, 1_000_000_000), 5 * 35 + 2);
        assert_eq!(ceil_log2(1), 0);
        assert_eq!(ceil_log2(2), 1);
        assert_eq!(ceil_log2(3), 2);
        assert_eq!(ceil_log2(1024), 10);
        assert_eq!(ceil_log2(1025), 11);
    }

    /// Lemma 36 for a set R whose exponent η is known: 0 <= η̂ - η <= 6ε,
    /// and 0 <= r^(-η) - ρ_r <= u for every r.
    fn check_weights(arities: &[u64], f_bits: u32, eta: &str) {
        let w = Weights::new(arities, f_bits);
        let fx = Fixed { p: w.p };
        let r_max = *arities.iter().max().unwrap();
        let a = u64::from(ceil_log2(u128::from(r_max)));
        let (eta_value, decimals) = decimal(eta);
        let mut scale = Nat::from_u64(1);
        for _ in 0..decimals {
            scale = scale.mul(&Nat::from_u64(10));
        }
        // η as an enclosure: exact if given as an integer ("1."), otherwise
        // [value, value + 1] / 10^decimals for the truncated decimals.
        let eta_iv = if decimals == 0 {
            fx.exact(eta_value.shl(fx.p))
        } else {
            Interval {
                lo: divide(&eta_value.shl(fx.p), &scale),
                hi: divide(&eta_value.add(&Nat::from_u64(1)).shl(fx.p), &scale).add(&Nat::from_u64(1)),
            }
        };
        // Claim 2: η <= η̂ <= η + 6ε, with ε = u / (16 a).
        let six_epsilon = fx.shr(&fx.frac(6, 16 * a), f_bits);
        assert!(w.eta_hat.hi >= eta_iv.lo, "η̂ is below η");
        assert!(w.eta_hat.lo <= eta_iv.hi.add(&six_epsilon.hi), "η̂ exceeds η + 6ε");
        // Claim 3: ρ_r <= r^(-η) <= ρ_r + u.
        let unit = Nat::power_of_two(fx.p - f_bits);
        for (index, &r) in arities.iter().enumerate() {
            let ideal = fx.pow_neg(r, &eta_iv);
            assert!(w.rho[index] <= ideal.hi, "ρ_{r} above r^(-η)");
            assert!(ideal.lo <= w.rho[index].add(&unit), "ρ_{r} more than u below r^(-η)");
        }
        // The weights sum to at most 1, and to at least 1 - |R| u.
        let total = w.rho.iter().fold(Nat::zero(), |acc, x| acc.add(x));
        assert!(total <= Nat::power_of_two(fx.p));
        assert!(total.add(&unit.mul(&Nat::from_u64(arities.len() as u64))) >= Nat::power_of_two(fx.p));
    }

    /// `⌊a / b⌋` by binary long division (tests only).
    fn divide(a: &Nat, b: &Nat) -> Nat {
        let mut quotient = Nat::zero();
        let mut rest = a.clone();
        for bit in (0..=a.bit_len().saturating_sub(b.bit_len()) as u32).rev() {
            let shifted = b.shl(bit);
            if shifted <= rest {
                rest = rest.sub(&shifted);
                quotient = quotient.add(&Nat::power_of_two(bit));
            }
        }
        quotient
    }

    #[test]
    fn weights_satisfy_lemma_36() {
        for f_bits in [6, 40, 71, 98, 177, 300] {
            // {2, 3, 6}: 1/2 + 1/3 + 1/6 = 1, so η = 1 exactly.
            check_weights(&[2, 3, 6], f_bits, "1.");
            // A single arity: η = 0, the weight is 1 up to the unit.
            check_weights(&[2], f_bits, "0.");
            check_weights(&[7], f_bits, "0.");
            // {2, 4}: 2^(-η) is the inverse golden ratio.
            check_weights(&[2, 4], f_bits, &ETA_2_4[..62.min(4 + f_bits as usize / 3)]);
            check_weights(&[2, 3], f_bits, &ETA_2_3[..62.min(4 + f_bits as usize / 3)]);
        }
    }

    #[test]
    fn weights_match_floating_point() {
        for arities in [vec![2u64, 3], vec![2, 3, 5], vec![2, 3, 5, 7], (2..=10).collect(), vec![3, 4], vec![2, 1000]] {
            let w = Weights::new(&arities, 90);
            // η by plain bisection in f64.
            let (mut lo, mut hi) = (0.0f64, 16.0f64);
            for _ in 0..200 {
                let mid = (lo + hi) / 2.0;
                if arities.iter().map(|&r| (r as f64).powf(-mid)).sum::<f64>() >= 1.0 { lo = mid } else { hi = mid }
            }
            assert!((w.eta() - lo).abs() < 1e-12, "{arities:?}: η̂ = {}, f64 says {lo}", w.eta());
            for (index, &r) in arities.iter().enumerate() {
                assert!((w.rho(index) - (r as f64).powf(-lo)).abs() < 1e-12);
            }
            // ⌊ρ_r x⌋_u on the unit mass is ρ_r rounded down to F bits.
            let scaled = w.scale(0, &w.one());
            assert!(scaled <= w.one());
            assert!((scaled.to_f64() / w.one().to_f64() - w.rho(0)).abs() < 1e-12);
        }
    }
}
