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
    // The runs of a range: all of them, and no more than a few.
    let ranges: Vec<(u64, u64)> = if exhaustive && n <= 40 {
        (0..=n).flat_map(|a| (a..=n).map(move |b| (a, b))).collect()
    } else {
        let mut range = || {
            let a = rng.below(n + 1);
            (a, a + rng.below(n - a + 1))
        };
        vec![range(), range(), range(), (0, n)]
    };
    for (a, b) in ranges {
        for most in [usize::MAX, rng.below(5) as usize] {
            let runs = |l: &dyn IncrementalRle| {
                let mut runs = vec![];
                (l.runs_in(a, b, most, &mut |c, length| runs.push((c, length))), runs)
            };
            assert_eq!(runs(fast), runs(slow), "the runs of {a}..{b}, at most {most}");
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

/// Which symbols the undo tests insert.
#[derive(Clone, Copy)]
enum Symbols {
    /// Half the time a copy of the left neighbour, so that runs grow as
    /// well as split.
    Mixed,
    /// Never a neighbour: every insertion makes new runs, at the place the
    /// positions choose. Inserted at one place, they use up the labels.
    NewRuns,
}

/// Insertions and undos as a drafter makes them: each step inserts a draft
/// of up to `depth` symbols, undoes the last ones of it, and inserts one
/// symbol that stays. After every undo the tree structure must equal, node
/// for node, a copy taken before the insertion it undoes; the naive
/// structure mirrors the string, and every query is compared against it.
fn drive_with_undo<A: Augment + PartialEq>(
    fanout: usize,
    sigma: u32,
    depth: usize,
    steps: usize,
    seed: u64,
    symbols: Symbols,
    mut position: impl FnMut(&mut SplitMix64, &NaiveRle) -> u64,
) {
    let mut rng = SplitMix64::new(seed);
    let mut fast = BTreeRle::<A>::with_fanout(fanout);
    fast.set_undo_depth(depth);
    let mut slow = NaiveRle::new();
    let probes = probes(&(0..sigma).collect::<Vec<_>>());
    let symbol = |rng: &mut SplitMix64, l: &NaiveRle, i: u64| -> Symbol {
        let left = (i > 0).then(|| l.as_slice()[i as usize - 1]);
        let right = (i < l.len()).then(|| l.as_slice()[i as usize]);
        match symbols {
            Symbols::Mixed if left.is_some() && rng.chance(1, 2) => left.unwrap(),
            Symbols::Mixed => rng.below(u64::from(sigma)) as Symbol,
            Symbols::NewRuns => loop {
                let c = rng.below(u64::from(sigma)) as Symbol;
                if Some(c) != left && Some(c) != right {
                    break c;
                }
            },
        }
    };
    // The number of insertions that can be undone, and how many were.
    let (mut undoable, mut undone) = (0, 0);
    for step in 0..steps {
        let k = rng.below(depth as u64 + 1) as usize;
        let j = rng.below(k as u64 + 1) as usize;
        // Copies taken before the insertions that will be undone.
        let mut before: Vec<(BTreeRle<A>, u64)> = Vec::with_capacity(j);
        for d in 0..=k {
            if d == k {
                // Undo the last j insertions of the draft, the last first.
                while let Some((copy, i)) = before.pop() {
                    fast.undo_insert(i);
                    slow.undo_insert(i);
                    assert!(fast == copy, "undo did not restore the structure (step {step})");
                    undoable -= 1;
                    undone += 1;
                    assert_eq!(fast.undoable(), undoable);
                }
            }
            // A symbol of the draft, or (for d == k) the one that stays.
            let i = position(&mut rng, &slow);
            let c = symbol(&mut rng, &slow, i);
            if d < k && d >= k - j {
                before.push((fast.clone(), i));
            }
            fast.insert(i, c);
            slow.insert(i, c);
            undoable = (undoable + 1).min(depth);
            assert_eq!(fast.undoable(), undoable);
        }
        fast.check_invariants();
        compare(&fast, &slow, &probes, &mut rng, step % 61 == 0);
    }
    assert!(undone > steps / 8, "too few undos to test anything: {undone}");
}

#[test]
fn undoing_insertions_restores_the_exact_structure() {
    for (k, &fanout) in FANOUTS.iter().enumerate() {
        for (j, &(sigma, depth)) in [(1u32, 4usize), (2, 1), (3, 8), (8, 33), (40, 5)].iter().enumerate() {
            let seed = (k * 10 + j) as u64;
            drive_with_undo::<NoAug>(fanout, sigma, depth, 300, seed, Symbols::Mixed, uniform);
            drive_with_undo::<Majority>(fanout, sigma, depth, 300, 1000 + seed, Symbols::Mixed, uniform);
        }
    }
}

#[test]
fn undoing_insertions_at_one_place() {
    // The worst case for the labels: the relabellings of the undone
    // insertions must be undone too.
    for &fanout in &[4usize, 6, 32] {
        drive_with_undo::<Majority>(fanout, 6, 24, 400, 9, Symbols::NewRuns, |_, l| l.len() / 3);
        drive_with_undo::<NoAug>(fanout, 3, 24, 400, 10, Symbols::NewRuns, |_, _| 0);
        drive_with_undo::<NoAug>(fanout, 3, 24, 400, 11, Symbols::NewRuns, |_, l| l.len());
    }
}

#[test]
fn candidate_answers_as_before_an_undone_insertion() {
    // Without a strict majority the answer of `candidate` depends on the
    // shape of the trees; after an undo it must be the old answer.
    let mut rng = SplitMix64::new(4);
    for &fanout in &FANOUTS {
        let mut rle = BTreeRle::<Majority>::with_fanout(fanout);
        rle.set_undo_depth(16);
        for _ in 0..400 {
            let i = rng.below(rle.len() + 1);
            rle.insert(i, rng.below(4) as Symbol);
        }
        let n = rle.len();
        let answers = |rle: &BTreeRle<Majority>| -> Vec<Option<Symbol>> {
            (0..=n)
                .step_by(7)
                .flat_map(|a| (a..=n).step_by(5).map(move |b| (a, b)))
                .map(|(a, b)| rle.candidate(a, b))
                .collect()
        };
        let old = answers(&rle);
        let mut positions = Vec::new();
        for _ in 0..16 {
            let i = rng.below(rle.len() + 1);
            rle.insert(i, rng.below(4) as Symbol);
            positions.push(i);
        }
        for &i in positions.iter().rev() {
            rle.undo_insert(i);
        }
        assert_eq!(answers(&rle), old);
    }
}

#[test]
fn the_undo_depth_bounds_what_is_kept() {
    let mut rle = BTreeRle::<NoAug>::with_fanout(4);
    for i in 0..50 {
        rle.insert(i, (i % 3) as Symbol);
    }
    assert_eq!(rle.undoable(), 0, "nothing is kept by default");
    rle.set_undo_depth(5);
    for i in 0..9 {
        rle.insert(i, 7);
    }
    assert_eq!(rle.undoable(), 5);
    rle.set_undo_depth(2);
    assert_eq!(rle.undoable(), 2, "lowering the depth drops the oldest insertions");
    let mut expected = rle.to_vec();
    rle.undo_insert(8);
    expected.remove(8);
    assert_eq!(rle.to_vec(), expected);
    rle.undo_insert(7);
    expected.remove(7);
    assert_eq!(rle.to_vec(), expected);
    assert_eq!(rle.undoable(), 0);
    rle.check_invariants();
}

#[test]
#[should_panic(expected = "another position")]
fn undoing_at_the_wrong_position_is_refused() {
    let mut rle = BTreeRle::<NoAug>::new();
    rle.set_undo_depth(1);
    rle.insert(0, 1);
    rle.insert(1, 2);
    rle.undo_insert(0);
}
