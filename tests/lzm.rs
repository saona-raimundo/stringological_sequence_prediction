//! RLBWT-LZM: the Lempel-Ziv Majority predictor (Avnery 2026, Algorithm 2).
//!
//! LZM is not required to agree with LZP round by round: when no symbol has
//! a strict majority of the votes its prediction is arbitrary. What the
//! theory requires, and what is checked here on every round, is that it is
//! *majority-respecting* (Definition 4): whenever some symbol has more than
//! half of the votes, that symbol is predicted. The mistake bound follows
//! (Theorem 5) and is checked as well.

mod common;

use common::{for_each_word, structured, unstructured};
use strpred::lzp::{RlbwtLzm, RlbwtLzp, VoterListLzp};
use strpred::predictor::lz_mistake_bound;
use strpred::rle::{AugmentedRle, BTreeRle, IncrementalRle, Majority, NaiveRle};
use strpred::{Predictor, Symbol, lz77};

/// Runs LZM over the tree structure (for each fan-out) next to an exact LZP
/// and, unless the word is long (`thorough == false`), next to LZM over the
/// naive structure. Returns the mistakes of the first tree-based LZM and of
/// LZP.
fn check(x: &[Symbol], fanouts: &[usize], thorough: bool) -> (u64, u64) {
    let check_trees_every = if thorough { 1 } else { 997 };
    let mut exact = VoterListLzp::new();
    let mut over_naive = thorough.then(|| RlbwtLzm::over(NaiveRle::new()));
    let mut fast: Vec<RlbwtLzm<BTreeRle<Majority>>> =
        fanouts.iter().map(|&f| RlbwtLzm::over(BTreeRle::with_fanout(f))).collect();
    let mut mistakes = vec![0u64; fast.len()];
    let (mut naive_mistakes, mut lzp_mistakes) = (0u64, 0u64);

    for (t, &c) in x.iter().enumerate() {
        let votes = exact.votes();
        let total: u64 = votes.values().sum();
        let majority = votes.iter().find(|&(_, &v)| 2 * v > total).map(|(&s, _)| s);
        if let Some(p) = &over_naive {
            // Over the naive structure the candidate is exactly the strict
            // majority, if any.
            let (a, b) = p.state().interval();
            assert_eq!(p.state().rle().candidate(a, b - 1), majority, "exact majority at round {t}");
            if p.predict() != Some(c) {
                naive_mistakes += 1;
            }
        }
        for (k, p) in fast.iter().enumerate() {
            let state = p.state();
            let (a, b) = state.interval();
            assert_eq!(state.total_votes(), total, "number of votes at round {t}");
            assert_eq!(state.phrases(), exact.phrases());
            // Definition 4: a strict majority is always predicted.
            if let Some(m) = majority {
                assert_eq!(p.predict(), Some(m), "majority symbol not predicted at round {t}");
            }
            // The candidate is always a symbol that received a vote.
            if let Some(s) = state.rle().candidate(a, b - 1) {
                assert!(votes.contains_key(&s), "candidate {s} has no vote at round {t}");
                assert_eq!(p.predict(), Some(s));
            }
            if p.predict() != Some(c) {
                mistakes[k] += 1;
            }
        }
        if exact.predict() != Some(c) {
            lzp_mistakes += 1;
        }
        exact.update(c);
        if let Some(p) = &mut over_naive {
            p.update(c);
        }
        for p in &mut fast {
            p.update(c);
            if t % check_trees_every == 0 || t + 1 == x.len() {
                p.state().rle().check_invariants();
            }
        }
    }

    let z = lz77::factorize(x).len() as u64;
    if !x.is_empty() {
        // Theorem 19.
        let bound = lz_mistake_bound(z, x.len() as u64);
        for &m in mistakes.iter().chain([&naive_mistakes]) {
            assert!(m as f64 <= bound, "{m} mistakes exceed the bound {bound}");
        }
    }
    for p in &fast {
        assert_eq!(p.state().phrases(), z);
        // Every implementation maintains the very same transform.
        if let Some(q) = &over_naive {
            assert_eq!(p.state().rle().to_vec(), q.state().rle().to_vec());
        }
    }
    (mistakes[0], lzp_mistakes)
}

#[test]
fn majority_respecting_on_every_short_word() {
    for_each_word(2, 14, |w| {
        check(w, &[4], true);
    });
    for_each_word(3, 9, |w| {
        check(w, &[4], true);
    });
    for_each_word(4, 7, |w| {
        check(w, &[4, 32], true);
    });
}

#[test]
fn majority_respecting_on_medium_words() {
    for (name, x) in structured(4000).into_iter().chain(unstructured(4000)) {
        let (lzm, lzp) = check(&x, &[4, 5, 32], true);
        println!("{name:>22}: n = {}, LZM mistakes = {lzm}, LZP mistakes = {lzp}", x.len());
    }
}

#[test]
fn majority_respecting_on_long_structured_words() {
    for (name, x) in structured(100_000) {
        let (lzm, lzp) = check(&x, &[6, 32], false);
        println!("{name:>22}: n = {}, LZM mistakes = {lzm}, LZP mistakes = {lzp}", x.len());
    }
}

#[test]
fn lzm_does_not_depend_on_the_alphabet_size() {
    // A word over thousands of distinct symbols, with plenty of repetition:
    // LZM handles it without enumerating the alphabet. LZP gives the same
    // number of phrases (their mistakes may differ).
    let base = strpred::seq::random_repetitive(6, 5, 30_000);
    let x: Vec<Symbol> = base.iter().enumerate().map(|(t, &s)| s + 1000 * ((t / 7) % 3000) as Symbol).collect();
    let mut lzm = RlbwtLzm::new();
    let stats = strpred::run(&mut lzm, x.iter().copied());
    let z = lz77::factorize(&x).len() as u64;
    assert_eq!(lzm.state().phrases(), z);
    assert!(stats.mistakes as f64 <= lz_mistake_bound(z, stats.n));
    let mut lzp = RlbwtLzp::new();
    for &c in &x[..3000] {
        lzp.update(c);
    }
    assert_eq!(lzp.state().phrases(), lz77::factorize(&x[..3000]).len() as u64);
}
