//! The mistake bound, on every short word.
//!
//! Kosoy 2026a, Theorem 4.6 and Avnery 2026, Theorem 5: every
//! majority-respecting Lempel-Ziv predictor makes at most `z (log2 n + 1)`
//! mistakes on every word of length `n >= 1` with `z` LZ77 phrases. Since
//! predictors are online, running them on all words of a given length checks
//! the bound for every shorter word too; it is asserted after every symbol.
//!
//! The predictors' own phrase counters are used for `z` here; they are
//! checked against independent factorizations in `lzp_equivalence.rs`.

mod common;

use common::for_each_word;
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::predictor::lz_mistake_bound;
use strpred::{Predictor, Symbol};

/// The largest value of `mistakes / (z (log2 n + 1))` among the words of full
/// length, with a word that attains it.
#[derive(Default)]
struct Worst {
    ratio: f64,
    word: Vec<Symbol>,
    mistakes: u64,
    z: u64,
}

fn check_all(sigma: u32, len: usize, declared: bool) -> (Worst, Worst) {
    let (mut worst_lzp, mut worst_lzm) = (Worst::default(), Worst::default());
    for_each_word(sigma, len, |w| {
        let mut lzp = if declared { RlbwtLzp::with_alphabet(sigma) } else { RlbwtLzp::new() };
        let mut lzm = RlbwtLzm::new();
        let (mut m_lzp, mut m_lzm) = (0u64, 0u64);
        for (t, &c) in w.iter().enumerate() {
            m_lzp += u64::from(lzp.predict() != Some(c));
            m_lzm += u64::from(lzm.predict() != Some(c));
            lzp.update(c);
            lzm.update(c);
            let n = t as u64 + 1;
            let z = lzp.state().phrases();
            let bound = lz_mistake_bound(z, n);
            assert!(m_lzp as f64 <= bound, "LZP: {m_lzp} mistakes on {:?}, bound {bound}", &w[..=t]);
            assert!(m_lzm as f64 <= bound, "LZM: {m_lzm} mistakes on {:?}, bound {bound}", &w[..=t]);
            // How close the bound comes to being attained at full length
            // (at n = 1 it is attained trivially: one mistake, one phrase).
            if t + 1 == len {
                for (m, worst) in [(m_lzp, &mut worst_lzp), (m_lzm, &mut worst_lzm)] {
                    if m as f64 / bound > worst.ratio {
                        *worst = Worst { ratio: m as f64 / bound, word: w.to_vec(), mistakes: m, z };
                    }
                }
            }
        }
    });
    (worst_lzp, worst_lzm)
}

fn report(what: &str, (lzp, lzm): &(Worst, Worst)) {
    for (name, w) in [("LZP", lzp), ("LZM", lzm)] {
        println!(
            "{what}: {name} is closest to the bound at ratio {:.3} ({} mistakes, z = {}, n = {}) on {:?}",
            w.ratio,
            w.mistakes,
            w.z,
            w.word.len(),
            w.word
        );
        assert!(w.ratio <= 1.0);
    }
}

#[test]
fn bound_holds_on_every_binary_word_up_to_length_20() {
    report("binary, n = 20", &check_all(2, 20, false));
}

#[test]
fn bound_holds_on_every_binary_word_with_declared_alphabet() {
    report("binary (declared), n = 18", &check_all(2, 18, true));
}

#[test]
fn bound_holds_on_every_ternary_word_up_to_length_12() {
    report("ternary, n = 12", &check_all(3, 12, false));
}

#[test]
fn bound_holds_on_every_word_over_four_to_six_letters() {
    report("4 letters, n = 9", &check_all(4, 9, false));
    report("5 letters, n = 8", &check_all(5, 8, false));
    report("6 letters, n = 7", &check_all(6, 7, false));
}
