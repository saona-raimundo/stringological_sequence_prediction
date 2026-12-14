//! The sequences of the crate's own experiments (the first table of
//! `digits_report`), for the comparison with the compressors.

use strpred::Symbol;
use strpred::rng::SplitMix64;
use strpred::seq::{self, Dfao, LayeredZlp, Sturmian};

/// A random layered zipline program over the arities 2 and 3 of length at
/// least `n`, as in `digits_report`.
fn mixed_radix_program(n: u64, width: u32, alternating: bool, seed: u64) -> LayeredZlp {
    let mut rng = SplitMix64::new(seed);
    let mut profile = Vec::new();
    let mut length = 1u64;
    while length < n {
        let r = if alternating { [2, 3][profile.len() % 2] } else { [2, 3][rng.below(2) as usize] };
        profile.push(r);
        length *= r;
    }
    LayeredZlp::random_stable(&profile, width, 2, &mut rng)
}

/// The twelve sequences, with what they are, cut at `2^exp` symbols (the
/// random bits at 4096).
pub fn sequences(exp: u32) -> Vec<(String, &'static str, Vec<Symbol>)> {
    let n = 1usize << exp;
    let d1 = exp / 2;
    let alternating = mixed_radix_program(n as u64, 6, true, 0);
    let irregular = mixed_radix_program(n as u64, 6, false, 0);
    let random_automaton = Dfao::random(2, 8, 2, &mut SplitMix64::new(0));
    let fibonacci = Sturmian::new(|j| if j == 1 { 2 } else { 1 }, n as u64);
    let cantor = Dfao::cantor();
    let digit_sum = Dfao::digit_sum(6, 2);
    let d1_len = 1usize << (2 * d1);
    vec![
        ("period 7".into(), "periodic", seq::periodic(&[0, 1, 1, 0, 2, 1, 0], n)),
        ("Fibonacci".into(), "Sturmian", seq::take(|t| fibonacci.at(t), n)),
        ("Thue-Morse".into(), "2-automatic", seq::take(seq::thue_morse, n)),
        ("Rudin-Shapiro".into(), "2-automatic", seq::take(seq::rudin_shapiro, n)),
        ("Cantor".into(), "3-automatic", seq::take(|t| cantor.eval_lsd(t, 40), n)),
        ("digit sum base 6, mod 2".into(), "6-automatic", seq::take(|t| digit_sum.eval_lsd(t, 24), n)),
        (format!("Example D.1, v_{d1}"), "automaton, right to left", seq::take(seq::example_d1_rtl(d1), d1_len)),
        (format!("Example D.1, u_{d1}"), "automaton, left to right", seq::take(seq::example_d1_ltr(d1), d1_len)),
        (
            "random automaton, base 2, 8 states".into(),
            "automaton, right to left",
            seq::take(|t| random_automaton.eval_lsd(t, 40), n),
        ),
        ("mixed radix 2, 3, 2, 3, ..., width 6".into(), "layered zipline program", seq::take(|t| alternating.at(t), n)),
        (
            "mixed radix, irregular 2s and 3s, width 6".into(),
            "layered zipline program",
            seq::take(|t| irregular.at(t), n),
        ),
        ("random bits".into(), "control", seq::random(2, 2026, n.min(1 << 12))),
    ]
}

/// The sequences of the crate's experiments with noise (`noise_report`): the
/// eight of its first tables and the outputs of two shift registers, with
/// the sizes of their alphabets, cut at `2^exp` symbols.
pub fn for_noise(exp: u32) -> Vec<(String, u32, Vec<Symbol>)> {
    let n = 1usize << exp;
    let irregular = mixed_radix_program(n as u64, 6, false, 0);
    vec![
        ("Thue-Morse".into(), 2, seq::take(seq::thue_morse, n)),
        ("Rudin-Shapiro".into(), 2, seq::take(seq::rudin_shapiro, n)),
        ("period-doubling".into(), 2, seq::take(seq::period_doubling, n)),
        ("Fibonacci".into(), 2, seq::fibonacci_word(n)),
        ("Tribonacci, 3 symbols".into(), 3, seq::tribonacci_word(n)),
        ("period 7".into(), 2, seq::periodic(&[0, 1, 1, 0, 1, 1, 0], n)),
        ("period 100, 5 symbols".into(), 5, seq::periodic(&seq::random(5, 7, 100), n)),
        ("mixed radix, irregular 2s and 3s, width 6".into(), 2, seq::take(|t| irregular.at(t), n)),
        ("shift register of length 8, period 255".into(), 2, shift_register(8, &[4, 3, 2, 0], n)),
        ("shift register of length 16, period 65535".into(), 2, shift_register(16, &[5, 3, 2, 0], n)),
    ]
}

/// The polynomials of the shift registers: `(degree, exponents of the other
/// terms)`, for `x^8 + x^4 + x^3 + x^2 + 1`, `x^12 + x^6 + x^4 + x + 1` and
/// `x^16 + x^5 + x^3 + x^2 + 1`. They are primitive: the sequences have the
/// periods `2^8 - 1`, `2^12 - 1` and `2^16 - 1` (checked by a test).
const REGISTERS: [(usize, &[usize]); 3] = [(8, &[4, 3, 2, 0]), (12, &[6, 4, 1, 0]), (16, &[5, 3, 2, 0])];

/// The first `n` outputs of the linear feedback shift register with the
/// given polynomial over the field of two elements, started from `1, 0, 0, ...`:
/// `s_{t+d} = s_{t+e_1} + s_{t+e_2} + ...` for the exponents `e_i`.
pub fn shift_register(degree: usize, exponents: &[usize], n: usize) -> Vec<Symbol> {
    let mut s: Vec<Symbol> = vec![0; degree.max(n)];
    s[0] = 1;
    for t in 0..n.saturating_sub(degree) {
        s[t + degree] = exponents.iter().map(|&e| s[t + e]).sum::<Symbol>() % 2;
    }
    s.truncate(n);
    s
}

/// Sequences outside the classes of the crate's predictors, on which an
/// algorithm made for them is run: the outputs of three shift registers.
pub fn registers(n: usize) -> Vec<(String, &'static str, Vec<Symbol>)> {
    REGISTERS
        .iter()
        .map(|&(degree, exponents)| {
            (
                format!("shift register of length {degree}, period {}", (1u64 << degree) - 1),
                "linear recurrence over two elements",
                shift_register(degree, exponents, n),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shift_registers_have_maximal_period() {
        for (degree, exponents) in REGISTERS {
            let period = (1usize << degree) - 1;
            let s = shift_register(degree, exponents, 2 * period + degree);
            // The state comes back after `period` steps and not before.
            let state = |t: usize| &s[t..t + degree];
            assert_eq!(state(0), state(period), "degree {degree}");
            assert!((1..period).all(|t| state(t) != state(0)), "degree {degree}");
        }
    }
}
