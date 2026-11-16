//! The balanced-tree run-length structure against the naive one.
//!
//! Every test drives a `BTreeRle` and a `NaiveRle` with the same insertions
//! and checks that all queries agree and that the structural invariants of
//! the trees hold. Small fan-outs are used to force deep trees, node splits
//! and label reassignments on short inputs.

use strpred::Symbol;
use strpred::rle::{Augment, AugmentedRle, BTreeRle, IncrementalRle, Majority, NaiveRle, NoAug, strict_majority};
use strpred::rng::SplitMix64;

const FANOUTS: [usize; 5] = [4, 5, 7, 16, 32];

/// Compares every query at every position (`exhaustive`), or a sample.
fn compare<A: Augment>(fast: &BTreeRle<A>, slow: &NaiveRle, probes: &[Symbol], rng: &mut SplitMix64, exhaustive: bool) {
    let n = slow.len();
    assert_eq!(fast.len(), n);
    assert_eq!(fast.runs(), slow.runs());
    for &c in probes {
        assert_eq!(fast.count_smaller(c), slow.count_smaller(c), "C_L({c})");
        let positions: Vec<u64> =
            if exhaustive { (0..=n).collect() } else { (0..8).map(|_| rng.below(n + 1)).chain([0, n]).collect() };
        for i in positions {
            assert_eq!(fast.rank(c, i), slow.rank(c, i), "rank_{c}(L, {i})");
            assert_eq!(fast.lf(c, i), slow.lf(c, i), "lf({c}, {i})");
        }
    }
    if exhaustive {
        assert_eq!(fast.to_vec(), slow.to_vec());
        for i in 0..n {
            assert_eq!(fast.get(i), slow.as_slice()[i as usize]);
        }
    } else if n > 0 {
        let i = rng.below(n);
        assert_eq!(fast.get(i), slow.as_slice()[i as usize]);
    }
}

/// Symbols to query: the alphabet in use, plus values that never occur.
fn probes(alphabet: &[Symbol]) -> Vec<Symbol> {
    let mut p = alphabet.to_vec();
    p.extend([0, 1, u32::MAX, u32::MAX - 1]);
    if let Some(&m) = alphabet.iter().max() {
        p.push(m.saturating_add(1));
    }
    p.sort_unstable();
    p.dedup();
    p
}

fn drive<A: Augment>(
    fanout: usize,
    alphabet: &[Symbol],
    steps: usize,
    seed: u64,
    mut position: impl FnMut(&mut SplitMix64, &NaiveRle) -> u64,
    mut symbol: impl FnMut(&mut SplitMix64, &NaiveRle, u64) -> Symbol,
) -> (BTreeRle<A>, NaiveRle) {
    let mut rng = SplitMix64::new(seed);
    let mut fast = BTreeRle::<A>::with_fanout(fanout);
    let mut slow = NaiveRle::new();
    let probes = probes(alphabet);
    fast.check_invariants();
    compare(&fast, &slow, &probes, &mut rng, true);
    for step in 0..steps {
        let i = position(&mut rng, &slow);
        let c = symbol(&mut rng, &slow, i);
        fast.insert(i, c);
        slow.insert(i, c);
        fast.check_invariants();
        compare(&fast, &slow, &probes, &mut rng, step % 97 == 0);
    }
    compare(&fast, &slow, &probes, &mut rng, true);
    (fast, slow)
}

fn uniform(rng: &mut SplitMix64, l: &NaiveRle) -> u64 {
    rng.below(l.len() + 1)
}

#[test]
fn uniformly_random_insertions() {
    // Random symbols at random positions: mostly new runs and run splits.
    for (k, &fanout) in FANOUTS.iter().enumerate() {
        for (j, alphabet) in
            [vec![7], vec![0, 1], vec![3, 9, 27], (0..40).collect(), vec![0, u32::MAX]].iter().enumerate()
        {
            let alphabet = alphabet.clone();
            let pick = alphabet.clone();
            drive::<NoAug>(fanout, &alphabet, 700, (k * 10 + j) as u64, uniform, move |rng, _, _| {
                pick[rng.below(pick.len() as u64) as usize]
            });
        }
    }
}

#[test]
fn insertions_that_mostly_extend_runs() {
    // Usually repeat the symbol next to the insertion point: long runs.
    for (k, &fanout) in FANOUTS.iter().enumerate() {
        for sigma in [2u32, 5, 30] {
            let alphabet: Vec<Symbol> = (0..sigma).collect();
            let (fast, _) = drive::<NoAug>(fanout, &alphabet, 1500, 100 + k as u64, uniform, move |rng, l, i| {
                if l.len() > 0 && rng.chance(4, 5) {
                    l.as_slice()[(i.max(1) - 1) as usize]
                } else {
                    rng.below(u64::from(sigma)) as Symbol
                }
            });
            assert!(fast.runs() < fast.len(), "expected runs longer than one symbol");
        }
    }
}

#[test]
fn insertions_at_the_ends() {
    for &fanout in &FANOUTS {
        let alphabet: Vec<Symbol> = (0..4).collect();
        // Always at the front, always at the back, and alternating.
        drive::<NoAug>(fanout, &alphabet, 600, 1, |_, _| 0, |rng, _, _| rng.below(4) as Symbol);
        drive::<NoAug>(fanout, &alphabet, 600, 2, |_, l| l.len(), |rng, _, _| rng.below(4) as Symbol);
        let mut flip = false;
        drive::<NoAug>(
            fanout,
            &alphabet,
            600,
            3,
            move |_, l| {
                flip = !flip;
                if flip { 0 } else { l.len() }
            },
            |rng, _, _| rng.below(4) as Symbol,
        );
    }
}

#[test]
fn hammering_one_position() {
    // Thousands of new runs created at the same place: the worst case for
    // the labels, and a tall, lopsided history of node splits.
    for &fanout in &[4usize, 6, 32] {
        let mut fast = BTreeRle::<NoAug>::with_fanout(fanout);
        let mut slow = NaiveRle::new();
        for k in 0..6000u32 {
            let i = (slow.len() / 3).min(slow.len());
            // Alternate symbols so that every insertion creates a run.
            let c = k % 3 + if slow.len() > 0 && slow.as_slice()[(i.max(1) - 1) as usize] == k % 3 { 3 } else { 0 };
            fast.insert(i, c);
            slow.insert(i, c);
            if k % 500 == 0 {
                fast.check_invariants();
            }
        }
        fast.check_invariants();
        assert_eq!(fast.to_vec(), slow.to_vec());
        let mut rng = SplitMix64::new(5);
        compare(&fast, &slow, &probes(&[0, 1, 2, 3, 4, 5]), &mut rng, false);
        let shape = fast.shape();
        assert_eq!(shape.runs, slow.runs());
        if fanout == 4 {
            assert!(shape.l_height >= 6, "fan-out 4 should give a deep tree, got height {}", shape.l_height);
        }
    }
}

#[test]
fn candidate_returns_every_strict_majority() {
    for (k, &fanout) in FANOUTS.iter().enumerate() {
        for sigma in [1u32, 2, 3, 8] {
            let alphabet: Vec<Symbol> = (0..sigma).collect();
            // Biased towards extending runs, so that majorities are common.
            let (fast, slow) = drive::<Majority>(fanout, &alphabet, 500, 200 + k as u64, uniform, move |rng, l, i| {
                if l.len() > 0 && rng.chance(2, 3) {
                    l.as_slice()[(i.max(1) - 1) as usize]
                } else {
                    rng.below(u64::from(sigma)) as Symbol
                }
            });
            let n = slow.len();
            let mut with_majority = 0;
            for a in 0..=n {
                for b in a..=n {
                    let window = &slow.as_slice()[a as usize..b as usize];
                    let got = fast.candidate(a, b);
                    // One-sided guarantee of Definition 7 ...
                    if let Some(c) = strict_majority(window) {
                        assert_eq!(got, Some(c), "majority of L[{a}..{b}]");
                        with_majority += 1;
                    }
                    // ... and a valid summary only ever names a symbol of the range.
                    if let Some(c) = got {
                        assert!(window.contains(&c), "candidate {c} does not occur in L[{a}..{b}]");
                    }
                    assert_eq!(slow.candidate(a, b), strict_majority(window));
                }
            }
            assert!(with_majority > 0);
        }
    }
}

#[test]
fn the_majority_augmentation_does_not_change_the_string() {
    let mut rng = SplitMix64::new(77);
    let mut plain = BTreeRle::<NoAug>::with_fanout(5);
    let mut augmented = BTreeRle::<Majority>::with_fanout(5);
    for _ in 0..3000 {
        let i = rng.below(plain.len() + 1);
        let c = rng.below(3) as Symbol;
        plain.insert(i, c);
        augmented.insert(i, c);
    }
    augmented.check_invariants();
    assert_eq!(plain.to_vec(), augmented.to_vec());
    assert_eq!(plain.shape(), augmented.shape());
}
