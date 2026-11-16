//! Helpers shared by the integration tests.
#![allow(dead_code)]

use strpred::Symbol;
use strpred::seq::{self, Sturmian};

/// A named test sequence.
pub type Named = (&'static str, Vec<Symbol>);

/// Deterministic, noiseless sequences of the families the theory covers,
/// each cut at length `n`.
pub fn structured(n: usize) -> Vec<Named> {
    let sturmian = |q: &dyn Fn(usize) -> u64| {
        let s = Sturmian::new(q, n as u64);
        seq::take(|t| s.at(t), n)
    };
    vec![
        // 2-automatic
        ("thue-morse", seq::take(seq::thue_morse, n)),
        ("period-doubling", seq::take(seq::period_doubling, n)),
        ("rudin-shapiro", seq::take(seq::rudin_shapiro, n)),
        ("paperfolding", seq::take(seq::paperfolding, n)),
        // 2-automatic over four letters (the Rudin-Shapiro fixed point itself)
        ("rudin-shapiro-4", seq::fixed_point(&[&[0, 1], &[0, 2], &[3, 1], &[3, 2]], 0, n)),
        // 3-automatic: the Cantor (Mephisto waltz-like) word 0 -> 010, 1 -> 111
        ("cantor", seq::fixed_point(&[&[0, 1, 0], &[1, 1, 1]], 0, n)),
        // morphic, not automatic
        ("fibonacci", seq::fibonacci_word(n)),
        ("tribonacci", seq::tribonacci_word(n)),
        ("ternary-thue-morse", seq::fixed_point(&[&[0, 1, 2], &[0, 2], &[1]], 0, n)),
        ("chacon", seq::fixed_point(&[&[0, 0, 1, 0], &[1]], 0, n)),
        ("quadratic-growth", seq::quadratic_growth_word(n)),
        // Sturmian
        ("sturmian-golden", sturmian(&|_| 1)),
        ("sturmian-sqrt2", sturmian(&|_| 2)),
        ("sturmian-[1,2]", sturmian(&|j| [1, 2][(j - 1) % 2])),
        ("sturmian-pi-digits", sturmian(&|j| [3, 1, 4, 1, 5, 9, 2, 6][(j - 1) % 8])),
        ("sturmian-e", sturmian(&seq::quotients_of_e)),
        // eventually periodic
        ("constant", vec![5; n]),
        ("period-7", seq::periodic(&[0, 1, 1, 0, 2, 1, 0], n)),
        ("preperiodic", [seq::random(3, 1, 40.min(n)), seq::periodic(&[2, 0, 1], n)].concat()[..n].to_vec()),
    ]
}

/// Sequences without exploitable structure, or with only accidental
/// repetition, cut at length `n`.
pub fn unstructured(n: usize) -> Vec<Named> {
    vec![
        ("random-2", seq::random(2, 11, n)),
        ("random-3", seq::random(3, 12, n)),
        ("random-256", seq::random(256, 13, n)),
        ("random-huge-alphabet", seq::random(u32::MAX, 14, n)),
        ("champernowne-2", seq::champernowne(2, n)),
        ("champernowne-10", seq::champernowne(10, n)),
        ("random-repetitive-2", seq::random_repetitive(2, 15, n)),
        ("random-repetitive-4", seq::random_repetitive(4, 16, n)),
        ("random-repetitive-50", seq::random_repetitive(50, 17, n)),
    ]
}

/// The word reversed.
pub fn reversed(x: &[Symbol]) -> Vec<Symbol> {
    x.iter().rev().copied().collect()
}

/// Calls `f` on every word of length `len` over `0..sigma`, in
/// lexicographic order.
pub fn for_each_word(sigma: u32, len: usize, mut f: impl FnMut(&[Symbol])) {
    let mut w = vec![0 as Symbol; len];
    loop {
        f(&w);
        // Increment as a base-sigma counter.
        let mut i = len;
        loop {
            if i == 0 {
                return;
            }
            i -= 1;
            if w[i] + 1 < sigma {
                w[i] += 1;
                break;
            }
            w[i] = 0;
        }
    }
}
