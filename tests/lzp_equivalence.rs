//! RLBWT-LZP against LZP computed from the definition.
//!
//! The efficient predictor is run in lockstep with the oracles, and at every
//! round the following are compared:
//!
//! * the complete vote vector and the prediction (all implementations);
//! * the maintained BWT, sentinel row and suffix-array interval, against a
//!   brute-force suffix sort of the reversed history;
//! * the number of phrases and the length of the current phrase, against an
//!   independent LZ77 factorization;
//! * the invariants of Avnery 2026, Lemma 17, and of the tree structure.
//!
//! At the end of every word the number of mistakes is checked against the
//! bound `z (log2 n + 1)`.

mod common;

use std::collections::BTreeMap;

use common::{for_each_word, reversed, structured, unstructured};
use strpred::lzp::{DefinitionLzp, RlbwtLzp, VoterListLzp};
use strpred::predictor::lz_mistake_bound;
use strpred::rle::{BTreeRle, IncrementalRle, NaiveRle};
use strpred::{Predictor, Symbol, bwt, lz77};

/// How much is recomputed from scratch at every round.
#[derive(Clone, Copy, PartialEq)]
enum Oracle {
    /// The definition of LZP and a brute-force BWT: cubic, for short words.
    Definition,
    /// The voter-list predictor and RLBWT-LZP over the naive structure.
    VoterListAndNaiveRle,
    /// The voter-list predictor only: for long words.
    VoterList,
}

/// Runs all implementations on `x` in lockstep and returns the number of
/// mistakes (the same for all of them) and of LZ77 phrases.
fn lockstep(x: &[Symbol], sigma: u32, oracle: Oracle, fanouts: &[usize]) -> (u64, u64) {
    let mut definition = (oracle == Oracle::Definition).then(|| DefinitionLzp::with_alphabet(sigma));
    let mut voters = VoterListLzp::with_alphabet(sigma);
    let mut over_naive = (oracle != Oracle::VoterList).then(|| RlbwtLzp::over_with_alphabet(NaiveRle::new(), sigma));
    let mut fast: Vec<RlbwtLzp<BTreeRle>> =
        fanouts.iter().map(|&f| RlbwtLzp::over_with_alphabet(BTreeRle::with_fanout(f), sigma)).collect();
    let check_trees_every = if oracle == Oracle::VoterList { 997 } else { 1 };

    let mut mistakes = 0u64;
    for (t, &c) in x.iter().enumerate() {
        let history = &x[..t];
        let votes: BTreeMap<Symbol, u64> = voters.votes();
        let prediction = voters.predict();

        if let Some(d) = &definition {
            assert_eq!(d.votes(), votes, "votes of the voter list at round {t}");
            assert_eq!(d.predict(), prediction, "prediction of the voter list at round {t}");
            assert_eq!(d.phrases(), voters.phrases());
            assert_eq!(d.last_phrase().len(), voters.phrase_len());
        }
        if let Some(p) = &over_naive {
            assert_eq!(p.votes(), votes, "votes over the naive structure at round {t}");
            assert_eq!(p.predict(), prediction, "prediction over the naive structure at round {t}");
        }
        for p in &fast {
            let state = p.state();
            assert_eq!(p.votes(), votes, "votes at round {t}");
            assert_eq!(p.predict(), prediction, "prediction at round {t}");
            assert_eq!(state.len(), t as u64);
            assert_eq!(state.phrases(), voters.phrases(), "number of phrases at round {t}");
            assert_eq!(state.phrase_len(), voters.phrase_len() as u64, "phrase length at round {t}");
            // Lemma 17: the sentinel row is in the interval, and the other
            // rows of the interval are the votes.
            let (a, b) = state.interval();
            assert!(a <= state.sentinel_row() && state.sentinel_row() < b);
            assert_eq!(state.total_votes(), votes.values().sum::<u64>());
        }
        if oracle == Oracle::Definition {
            // The maintained transform is the BWT of the reversed history,
            // and the interval is that of the reversed current phrase.
            let text = reversed(history);
            let expected_bwt = bwt::bwt(&text);
            let phrase = &history[t - voters.phrase_len()..];
            let (a, b) = bwt::interval(&text, &reversed(phrase));
            for p in &fast {
                assert_eq!(p.state().bwt(), expected_bwt, "BWT at round {t}");
                assert_eq!(p.state().interval(), (a as u64, b as u64), "interval at round {t}");
                assert_eq!(p.state().runs(), bwt::runs(&p.state().rle().to_vec()) as u64);
            }
        }

        if prediction != Some(c) {
            mistakes += 1;
        }
        voters.update(c);
        if let Some(d) = &mut definition {
            d.update(c);
        }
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

    // The phrases are those of an independently computed factorization.
    let z = lz77::factorize(x).len() as u64;
    assert_eq!(voters.phrases(), z);
    for p in &fast {
        assert_eq!(p.state().phrases(), z);
        assert_eq!(p.state().len(), x.len() as u64);
    }
    if let Some(p) = &over_naive {
        assert_eq!(p.state().rle().to_vec(), fast[0].state().rle().to_vec());
    }
    // Kosoy 2026a, Theorem 4.6 / Avnery 2026, Theorem 5.
    if !x.is_empty() {
        let bound = lz_mistake_bound(z, x.len() as u64);
        assert!(mistakes as f64 <= bound, "{mistakes} mistakes exceed the bound {bound} (z = {z}, n = {})", x.len());
    }
    (mistakes, z)
}

#[test]
fn every_binary_word_of_length_15() {
    let mut words = 0u64;
    for_each_word(2, 15, |w| {
        lockstep(w, 0, Oracle::Definition, &[4]);
        words += 1;
    });
    assert_eq!(words, 1 << 15);
}

#[test]
fn every_ternary_word_of_length_9() {
    for_each_word(3, 9, |w| {
        lockstep(w, 0, Oracle::Definition, &[4]);
    });
}

#[test]
fn every_word_of_length_7_over_four_and_five_letters() {
    for_each_word(4, 7, |w| {
        lockstep(w, 0, Oracle::Definition, &[4]);
    });
    for_each_word(5, 6, |w| {
        lockstep(w, 0, Oracle::Definition, &[4, 32]);
    });
}

#[test]
fn every_short_word_with_a_declared_alphabet() {
    // With the alphabet declared in advance the predictor is Kosoy's
    // Algorithm 7: all symbols compete from the first round.
    for_each_word(2, 12, |w| {
        lockstep(w, 2, Oracle::Definition, &[4]);
    });
    for_each_word(3, 8, |w| {
        lockstep(w, 3, Oracle::Definition, &[4]);
    });
    // A declared alphabet that turns out to be too small.
    for_each_word(4, 6, |w| {
        lockstep(w, 2, Oracle::Definition, &[4]);
    });
}

#[test]
fn structured_words_against_the_definition() {
    for (name, x) in structured(260) {
        let (mistakes, z) = lockstep(&x, 0, Oracle::Definition, &[4, 5, 32]);
        println!("{name:>22}: n = {}, z = {z}, mistakes = {mistakes}", x.len());
    }
}

#[test]
fn unstructured_words_against_the_definition() {
    for (name, x) in unstructured(220) {
        let (mistakes, z) = lockstep(&x, 0, Oracle::Definition, &[4, 5, 32]);
        println!("{name:>22}: n = {}, z = {z}, mistakes = {mistakes}", x.len());
    }
    // Many short random words over small alphabets.
    for seed in 0..300u64 {
        let sigma = 2 + (seed % 4) as u32;
        let x = strpred::seq::random(sigma, 1000 + seed, 40 + (seed as usize % 60));
        lockstep(&x, 0, Oracle::Definition, &[4]);
        let x = strpred::seq::random_repetitive(sigma, 2000 + seed, 40 + (seed as usize % 90));
        lockstep(&x, 0, Oracle::Definition, &[4]);
    }
}

#[test]
fn medium_words_against_the_naive_structure() {
    for (name, x) in structured(3000).into_iter().chain(unstructured(3000)) {
        let (mistakes, z) = lockstep(&x, 0, Oracle::VoterListAndNaiveRle, &[4, 32]);
        println!("{name:>22}: n = {}, z = {z}, mistakes = {mistakes}", x.len());
    }
}

#[test]
fn long_structured_words() {
    for (name, x) in structured(150_000) {
        let started = std::time::Instant::now();
        let (mistakes, z) = lockstep(&x, 0, Oracle::VoterList, &[6, 32]);
        println!("{name:>22}: n = {}, z = {z}, mistakes = {mistakes}  ({:.1?})", x.len(), started.elapsed());
    }
}

#[test]
fn long_unstructured_words() {
    for (name, mut x) in unstructured(20_000) {
        // An LZP prediction costs time proportional to the number of distinct
        // symbols seen (Algorithm 1, line 14), so the words over very large
        // alphabets are cut shorter.
        let mut distinct = x.clone();
        distinct.sort_unstable();
        distinct.dedup();
        if distinct.len() > 64 {
            x.truncate(2500);
        }
        let started = std::time::Instant::now();
        let (mistakes, z) = lockstep(&x, 0, Oracle::VoterList, &[6, 32]);
        println!("{name:>22}: n = {}, z = {z}, mistakes = {mistakes}  ({:.1?})", x.len(), started.elapsed());
    }
}

/// The same lockstep comparison on prefixes of several million symbols.
/// Takes a few minutes; run it with `cargo test --test lzp_equivalence -- --ignored`.
#[test]
#[ignore = "long: several minutes"]
fn very_long_structured_words() {
    let n = 4_000_000;
    let wanted = ["thue-morse", "rudin-shapiro", "paperfolding", "fibonacci", "sturmian-e", "tribonacci", "period-7"];
    for (name, x) in structured(n).into_iter().filter(|(name, _)| wanted.contains(name)) {
        let started = std::time::Instant::now();
        let (mistakes, z) = lockstep(&x, 0, Oracle::VoterList, &[32]);
        println!("{name:>22}: n = {}, z = {z}, mistakes = {mistakes}  ({:.1?})", x.len(), started.elapsed());
    }
}
