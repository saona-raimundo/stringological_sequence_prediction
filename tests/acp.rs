//! Arithmetic-Copy Plurality against its definition and its theorem.
//!
//! * [`Definition`] computes every weight from the definition in the module
//!   documentation, by following the equation of a source back to its first
//!   start and replaying the rounds from there. It keeps no sets and no
//!   weights, and shares no code with the predictors. On every short word
//!   and on longer ones, the sources of [`Acp`], their weights, the votes
//!   and the predictions must be these.
//! * [`RlbwtAcp`] must do exactly what [`Acp`] does with the pair `(1, 1)`.
//! * Theorem 1 is checked with representations of every kind that the module
//!   documentation lists, at every round; and so are the steps of its proof,
//!   for every single equation.
//! * Proposition 2 is checked by building the representation.
//! * Taking symbols back must leave the predictor that never read them.

mod common;

use common::{for_each_word, structured, unstructured};
use strpred::acp::{self, Acp, RlbwtAcp, Source, Starts, Steps, dividing, equal, powers, products};
use strpred::lz77;
use strpred::rle::{BTreeRle, NaiveRle, NoAug};
use strpred::rng::SplitMix64;
use strpred::seq::{self, Dfao, LayeredZlp};
use strpred::{Predictor, Symbol};

const ALL_STARTS: [Starts; 3] = [Starts::Mistakes, Starts::Doubling, Starts::Always];

fn pairs(list: &[(usize, usize)]) -> Vec<Steps> {
    list.iter().map(|&(source, target)| Steps::new(source, target)).collect()
}

// ---------------------------------------------------------------------------
// The definition
// ---------------------------------------------------------------------------

/// The predictor, computed from its definition in every round.
struct Definition {
    steps: Vec<Steps>,
    starts: Starts,
    x: Vec<Symbol>,
    /// For every past round: all votes, the votes for the symbol that came,
    /// and whether the prediction was wrong.
    rounds: Vec<(u128, u128, bool)>,
}

impl Definition {
    fn new(steps: &[Steps], starts: Starts) -> Self {
        Definition { steps: steps.to_vec(), starts, x: vec![], rounds: vec![] }
    }

    /// Whether the class of `j` modulo `target` starts sources after `j`.
    fn starts_after(&self, j: usize, target: usize) -> bool {
        let wrong = |j: usize| self.rounds[j].2;
        match self.starts {
            _ if wrong(j) => true,
            Starts::Mistakes => false,
            Starts::Always => true,
            Starts::Doubling => {
                // The targets of the class after the last one that was wrong.
                let since = (0..=j / target).take_while(|m| !wrong(j - m * target)).count();
                [2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096].contains(&since)
            }
        }
    }

    /// The share of every source that starts after `j`, for one pair.
    fn share(&self, steps: Steps, j: usize) -> u128 {
        let next = |i: usize| i + steps.source < j + steps.target;
        let count = (0..=j).filter(|&i| self.x[i] == self.x[j] && next(i)).count();
        2u128.pow(56) / count as u128
    }

    /// The weight of `i` as a source for the target `j`, 0 if it is none.
    fn weight(&self, steps: Steps, i: usize, j: usize) -> u128 {
        let (a, b) = (steps.source, steps.target);
        let back = (i / a).min(j / b);
        let mut weight = 0;
        for m in (1..=back).rev() {
            // The equation had this source and this target m steps ago.
            let (i, j) = (i - m * a, j - m * b);
            let (total, right, _) = self.rounds[j];
            weight = if self.x[i.min(j)] == self.x[j] && i < j && weight > 0 {
                (weight * ((total << 32) / right)) >> 32
            } else {
                0
            };
            if i <= j && self.x[i] == self.x[j] && self.starts_after(j, b) && i + a < j + b {
                weight += self.share(steps, j);
            }
            if i + a >= j + b {
                weight = 0;
            }
        }
        weight
    }

    fn sources(&self) -> Vec<Source> {
        let j = self.x.len();
        let mut sources = vec![];
        for &steps in &self.steps {
            for position in 0..j {
                let weight = self.weight(steps, position, j);
                if weight > 0 {
                    sources.push(Source { steps, position, weight });
                }
            }
        }
        sources
    }

    /// The weight of all sources, for the next target of every class. Some of
    /// them are positions that have not been read yet.
    fn alive(&self) -> u128 {
        let j = self.x.len();
        let targets = self.steps.iter().flat_map(|&steps| (j..j + steps.target).map(move |target| (steps, target)));
        targets.map(|(steps, target)| (0..target).map(|i| self.weight(steps, i, target)).sum::<u128>()).sum()
    }

    /// The votes by symbol, in the order of the symbols.
    fn votes(&self, sources: &[Source]) -> Vec<(Symbol, u128)> {
        let mut symbols: Vec<Symbol> = sources.iter().map(|s| self.x[s.position]).collect();
        symbols.sort_unstable();
        symbols.dedup();
        symbols
            .into_iter()
            .map(|c| (c, sources.iter().filter(|s| self.x[s.position] == c).map(|s| s.weight).sum()))
            .collect()
    }

    fn guess(&self, votes: &[(Symbol, u128)]) -> Option<Symbol> {
        let most = votes.iter().map(|v| v.1).max();
        match most {
            Some(most) => votes.iter().find(|v| v.1 == most).map(|v| v.0),
            None => self.x.iter().copied().min(),
        }
    }

    fn push(&mut self, symbol: Symbol, votes: &[(Symbol, u128)]) {
        let total = votes.iter().map(|v| v.1).sum();
        let right = votes.iter().find(|v| v.0 == symbol).map_or(0, |v| v.1);
        self.rounds.push((total, right, self.guess(votes) != Some(symbol)));
        self.x.push(symbol);
    }
}

/// Plays a word with [`Acp`] and with the definition side by side.
fn follows_the_definition(x: &[Symbol], steps: &[Steps], starts: Starts) -> u64 {
    follows_within(x, steps, starts, (usize::MAX, 0)).0
}

/// The same, within a budget. The definition is told which pairs are dropped,
/// and forgets their sources. Returns the mistakes and the pairs left.
fn follows_within(x: &[Symbol], steps: &[Steps], starts: Starts, budget: (usize, usize)) -> (u64, usize) {
    let mut acp = Acp::with_steps(steps).with_starts(starts).with_budget(budget.0, budget.1);
    let mut definition = Definition::new(acp.steps(), starts);
    for (t, &c) in x.iter().enumerate() {
        let sources = definition.sources();
        assert_eq!(acp.sources(), sources, "the sources at {t} of {x:?}, {starts:?}");
        let votes = definition.votes(&sources);
        assert_eq!(acp.votes(), votes, "the votes at {t} of {x:?}, {starts:?}");
        assert_eq!(acp.predict(), definition.guess(&votes), "the guess at {t} of {x:?}, {starts:?}");
        definition.push(c, &votes);
        acp.update(c);
        assert!(definition.steps.starts_with(acp.steps()), "not the longest steps were dropped");
        definition.steps.truncate(acp.steps().len());
        let (stored, allowed) = acp.budget();
        assert!(stored <= allowed || acp.steps().len() == 1, "{stored} bytes where {allowed} are allowed");
        assert!(acp.alive() <= acp.created(), "the weight has grown");
        if x.len() <= 12 {
            assert_eq!(acp.alive(), definition.alive(), "the weight after {t} of {x:?}, {starts:?}");
        }
    }
    let mistakes = definition.rounds.iter().filter(|r| r.2).count() as u64;
    assert_eq!(acp.mistakes(), mistakes);
    (mistakes, acp.steps().len())
}

/// The pairs of the exhaustive tests: the one of LZ77; all small ones, with
/// sources that move faster than their targets among them; some of each kind.
fn small_sets() -> Vec<Vec<Steps>> {
    vec![
        pairs(&[(1, 1)]),
        pairs(&[(1, 2)]),
        pairs(&[(3, 2)]),
        powers(2, 4),
        (1..=3).flat_map(|a| (1..=3).map(move |b| Steps::new(a, b))).collect(),
        pairs(&[(1, 1), (2, 2), (2, 3), (1, 5), (7, 4)]),
    ]
}

#[test]
fn every_short_word_follows_the_definition() {
    let mut words = 0;
    for (sigma, len) in [(2u32, 10usize), (3, 6), (4, 5)] {
        for_each_word(sigma, len, |x| {
            words += 1;
            for steps in small_sets() {
                for starts in ALL_STARTS {
                    follows_the_definition(x, &steps, starts);
                }
            }
        });
    }
    assert_eq!(words, 1024 + 729 + 1024);
}

/// With budgets from nothing to nearly enough.
#[test]
fn dropped_pairs_are_forgotten() {
    let mut left = vec![0; dividing(6).len() + 1];
    for_each_word(2, 8, |x| {
        for budget in [(0, 0), (700, 0), (0, 150), (1500, 50)] {
            left[follows_within(x, &dividing(6), Starts::Mistakes, budget).1] += 1;
        }
    });
    for (_, x) in structured(150).into_iter().chain(unstructured(150)) {
        for (starts, budget) in ALL_STARTS.into_iter().zip([(2000, 20), (500, 60), (4000, 0)]) {
            left[follows_within(&x, &dividing(6), starts, budget).1] += 1;
        }
    }
    assert_eq!(left[0], 0);
    assert!(left[1..].iter().all(|&runs| runs > 0), "no run ended with some number of pairs: {left:?}");
}

#[test]
fn longer_words_follow_the_definition() {
    for (name, x) in structured(260).into_iter().chain(unstructured(200)) {
        for starts in ALL_STARTS {
            let mistakes = follows_the_definition(&x, &dividing(4), starts);
            assert!(mistakes >= 1, "{name}");
        }
        follows_the_definition(&x, &pairs(&[(1, 1), (4, 1), (3, 5), (5, 3), (9, 9)]), Starts::Mistakes);
    }
}

/// Steps around and above the 64 positions of a word of bits, and sets that
/// are large enough to be kept as bits.
#[test]
fn long_steps_follow_the_definition() {
    let long = pairs(&[(64, 64), (63, 64), (65, 64), (1, 64), (128, 128), (64, 130), (130, 64), (100, 7), (7, 100)]);
    let columns = seq::random(2, 21, 64);
    let mut rng = SplitMix64::new(22);
    // Records of 64 symbols, of which a quarter change from one to the next.
    let records: Vec<Symbol> =
        (0..700).map(|t| if rng.below(4) == 0 { rng.below(2) as Symbol } else { columns[t % 64] }).collect();
    for x in [records, vec![3; 500], seq::random(2, 23, 500), seq::random_repetitive(3, 24, 500)] {
        for starts in ALL_STARTS {
            follows_the_definition(&x, &long, starts);
        }
    }
}

/// Rare and frequent symbols together: the history indexes them differently.
#[test]
fn mixed_alphabets_follow_the_definition() {
    let mut rng = SplitMix64::new(31);
    for round in 0..6 {
        let x: Vec<Symbol> = (0..300)
            .map(|_| match rng.below(10) {
                0..=5 => 7,
                6..=8 => 1_000_000,
                _ => 100 + rng.below(60) as Symbol,
            })
            .collect();
        follows_the_definition(&x, &pairs(&[(1, 1), (1, 2), (2, 2)]), ALL_STARTS[round % 3]);
        // Sources that catch up with their targets.
        follows_the_definition(&x, &pairs(&[(3, 1), (70, 2)]), ALL_STARTS[round % 3]);
    }
}

#[test]
fn repeated_pairs_count_once() {
    let x = seq::take(seq::rudin_shapiro, 500);
    let mut once = Acp::with_steps(&pairs(&[(1, 1), (1, 2)]));
    let mut twice = Acp::with_steps(&pairs(&[(1, 2), (1, 1), (1, 2), (1, 1)]));
    for &c in &x {
        assert_eq!((once.votes(), once.sources()), (twice.votes(), twice.sources()));
        once.update(c);
        twice.update(c);
    }
    assert_eq!(twice.steps(), pairs(&[(1, 1), (1, 2)]));
}

// ---------------------------------------------------------------------------
// The version on the run-length BWT
// ---------------------------------------------------------------------------

/// The BWT version and the sets, in lockstep: votes, weights, predictions.
fn the_two_versions_agree(x: &[Symbol], starts: Starts, patience: (usize, usize), naive: bool) {
    let mut sets = Acp::with_steps(&equal(1)).with_starts(starts);
    let tree: BTreeRle<NoAug> = BTreeRle::with_fanout(4);
    let mut bwt = RlbwtAcp::over(tree).with_starts(starts).with_patience(patience.0, patience.1);
    let mut plain =
        naive.then(|| RlbwtAcp::over(NaiveRle::new()).with_starts(starts).with_patience(patience.0, patience.1));
    for (t, &c) in x.iter().enumerate() {
        let what = || format!("at {t} of {x:?}, {starts:?}, {patience:?}");
        assert_eq!(bwt.predict(), sets.predict(), "the guess {}", what());
        assert_eq!(bwt.votes(), sets.votes(), "the votes {}", what());
        assert_eq!((bwt.created(), bwt.mistakes()), (sets.created(), sets.mistakes()), "{}", what());
        assert_eq!((bwt.len(), bwt.is_empty()), (t as u64, t == 0));
        bwt.update(c);
        sets.update(c);
        if let Some(plain) = &mut plain {
            plain.update(c);
            assert_eq!(plain.votes(), bwt.votes(), "the votes on the plain structure {}", what());
            assert_eq!(plain.contexts(), bwt.contexts(), "the contexts {}", what());
        }
    }
    assert_eq!((bwt.predict(), bwt.votes()), (sets.predict(), sets.votes()));
    // The chain, from the sources: every level is the number of sources of at
    // least its weight.
    let weights: Vec<u128> = sets.sources().iter().map(|s| s.weight).collect();
    let contexts = bwt.contexts();
    assert!(contexts.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 > w[1].1), "{contexts:?}");
    for (count, weight) in contexts {
        assert_eq!(weights.iter().filter(|&&w| w >= weight).count() as u64, count);
    }
}

#[test]
fn the_bwt_version_on_every_short_word() {
    for (sigma, len) in [(2u32, 12usize), (3, 8), (4, 6)] {
        for_each_word(sigma, len, |x| {
            for starts in ALL_STARTS {
                // Always scanning, always rank queries, and both in turns.
                for patience in [(usize::MAX / 2, 0), (0, 0), (2, 0)] {
                    the_two_versions_agree(x, starts, patience, false);
                }
            }
        });
    }
}

#[test]
fn the_bwt_version_on_longer_words() {
    for (_, x) in structured(1500).into_iter().chain(unstructured(700)) {
        for (starts, patience) in ALL_STARTS.into_iter().zip([(64, 16), (3, 1), (0, 1)]) {
            the_two_versions_agree(&x, starts, patience, true);
            the_two_versions_agree(&x, starts, (0, 0), false);
        }
    }
}

// ---------------------------------------------------------------------------
// The theorem
// ---------------------------------------------------------------------------

/// `x[source + steps.source t] = x[target + steps.target t]` for `t < len`.
#[derive(Debug, Clone, Copy)]
struct Equation {
    steps: Steps,
    source: usize,
    target: usize,
    len: usize,
}

/// Literals and equations that represent a word.
#[derive(Debug, Clone, Default)]
struct Representation {
    literals: Vec<usize>,
    equations: Vec<Equation>,
}

impl Representation {
    /// Checks that the equations hold, that every source lies before its
    /// target, and that every position is a literal or a target.
    fn check(&self, x: &[Symbol]) {
        let mut covered = vec![false; x.len()];
        for &i in &self.literals {
            covered[i] = true;
        }
        for e in &self.equations {
            assert!(e.len >= 1, "an empty equation");
            for t in 0..e.len {
                let (i, j) = (e.source + e.steps.source * t, e.target + e.steps.target * t);
                assert!(i < j, "{e:?} is not forward at {t}");
                assert_eq!(x[i], x[j], "{e:?} fails at {t}");
                covered[j] = true;
            }
        }
        assert!(covered.iter().all(|&c| c), "a position is not represented");
    }

    /// The representation of the first `n` positions.
    fn prefix(&self, n: usize) -> Representation {
        let cut = |e: &Equation| {
            let len = e.len.min(n.saturating_sub(e.target).div_ceil(e.steps.target));
            (len > 0).then_some(Equation { len, ..*e })
        };
        Representation {
            literals: self.literals.iter().copied().filter(|&i| i < n).collect(),
            equations: self.equations.iter().filter_map(cut).collect(),
        }
    }
}

/// The phrases of the LZ77 factorization.
fn from_phrases(x: &[Symbol]) -> Representation {
    let mut out = Representation::default();
    for p in lz77::factorize(x) {
        match p.source {
            None => out.literals.push(p.start),
            Some(source) => {
                out.equations.push(Equation { steps: Steps::new(1, 1), source, target: p.start, len: p.len })
            }
        }
    }
    out
}

/// A representation found by comparing subsequences: the positions are split
/// by their remainders modulo the products of the arities, the subsequence of
/// a remainder is compared with the ones named before, and only new ones are
/// split further. With `across`, names of earlier scales count too, so that
/// the steps of an equation may differ; otherwise only names of the same
/// scale, as for a synchronous program.
fn from_subsequences(x: &[Symbol], arities: &[usize], across: bool) -> Representation {
    let n = x.len();
    let mut out = Representation::default();
    let mut names: Vec<(usize, usize)> = vec![];
    let mut layer = vec![0usize];
    let mut scale = 1;
    for &arity in arities {
        let next_scale = scale * arity;
        names.extend(layer.iter().map(|&r| (scale, r)));
        let mut children: Vec<usize> =
            layer.iter().flat_map(|&r| (0..arity).map(move |c| r + c * scale)).filter(|&r| r < n).collect();
        // In increasing order, so that a source lies before its target.
        children.sort_unstable();
        let mut next: Vec<usize> = vec![];
        for r in children {
            let agrees = |&(s, q): &(usize, usize)| {
                (across || s == next_scale)
                    && (r..n).step_by(next_scale).zip((q..n).step_by(s)).all(|(j, i)| x[i] == x[j])
            };
            let mut named = names.iter().copied().chain(next.iter().map(|&q| (next_scale, q)));
            match named.find(agrees) {
                Some((s, q)) => {
                    // The position for t = 0 may lie before its source.
                    let first = usize::from(q >= r);
                    if first == 1 {
                        out.literals.push(r);
                    }
                    let (source, target) = (q + s * first, r + next_scale * first);
                    if target < n {
                        let len = (n - target).div_ceil(next_scale);
                        out.equations.push(Equation { steps: Steps::new(s, next_scale), source, target, len });
                    }
                }
                None => next.push(r),
            }
        }
        layer = next;
        scale = next_scale;
    }
    // What is left is represented symbol by symbol.
    for r in layer {
        out.literals.extend((r..n).step_by(scale));
    }
    out
}

/// Theorem 1 at every round, and every step of its proof for every equation.
fn the_theorem_holds(x: &[Symbol], representation: &Representation, starts: Starts, extra: &[Steps], what: &str) {
    representation.check(x);
    let mut steps: Vec<Steps> = representation.equations.iter().map(|e| e.steps).chain(extra.iter().copied()).collect();
    steps.sort_unstable();
    steps.dedup();
    if steps.is_empty() {
        steps = equal(1);
    }
    let (literals, equations) = (representation.literals.len() as u64, representation.equations.len());
    let mut acp = Acp::with_steps(&steps).with_starts(starts);
    // For every equation: its mistakes, the weight it started with, and the
    // least weight that the proof gives its source in the next of its rounds.
    let mut states: Vec<(u32, u128, u128)> = vec![(0, 0, 0); equations];
    for (j, &c) in x.iter().enumerate() {
        let sources = acp.sources();
        let mistake = acp.predict() != Some(c);
        let mut starting = vec![];
        for (e, state) in representation.equations.iter().zip(&mut states) {
            let Some(d) = j.checked_sub(e.target) else { continue };
            if d % e.steps.target != 0 || d / e.steps.target >= e.len {
                continue;
            }
            let position = e.source + d / e.steps.target * e.steps.source;
            let weight = sources.iter().find(|s| s.steps == e.steps && s.position == position).map_or(0, |s| s.weight);
            assert!(weight >= state.2, "{what}: the source of {e:?} has lost weight at {j}");
            if mistake {
                state.0 += 1;
                if state.0 == 1 {
                    starting.push(e.steps);
                    let next = |i: usize| i + e.steps.source < j + e.steps.target;
                    let count = (0..=j).filter(|&i| x[i] == c && next(i)).count() as u128;
                    if next(position) {
                        *state = (1, (1 << 56) / count, weight + (1 << 56) / count);
                    }
                } else {
                    state.2 = 2 * weight;
                }
            } else if state.0 > 0 {
                state.2 = weight;
            }
        }
        acp.update(c);
        for &(mistakes, start, _) in &states {
            if mistakes >= 2 {
                // m <= 1 + log2(weight of all starts / weight at the start)
                let allowed = 1.0 + (acp.created() as f64 / start as f64).log2();
                assert!(f64::from(mistakes) <= allowed, "{what}: too many mistakes at one equation");
            }
        }
        let n = j as u64 + 1;
        let bound = acp::mistake_bound(literals, equations as u64, steps.len(), starts, n);
        assert!(acp.mistakes() as f64 <= bound, "{what}: {} mistakes after {n} symbols", acp.mistakes());
    }
    // And with what is needed for the whole word only.
    let total: u32 = states.iter().map(|s| s.0).sum();
    assert!(acp.mistakes() <= literals + u64::from(total), "{what}: a mistake outside of the representation");
}

#[test]
fn the_theorem_on_every_short_word() {
    for (sigma, len) in [(2u32, 9usize), (3, 6)] {
        for_each_word(sigma, len, |x| {
            for starts in ALL_STARTS {
                the_theorem_holds(x, &from_phrases(x), starts, &[], "phrases");
                for arities in [&[2, 2, 2][..], &[3, 2], &[2, 5]] {
                    for across in [false, true] {
                        let what = format!("{x:?} with {arities:?}, {across}");
                        the_theorem_holds(x, &from_subsequences(x, arities, across), starts, &[], &what);
                    }
                }
            }
        });
    }
}

#[test]
fn the_theorem_on_lz77_phrases() {
    for (name, x) in structured(1200).into_iter().chain(unstructured(300)) {
        for starts in ALL_STARTS {
            the_theorem_holds(&x, &from_phrases(&x), starts, &[], name);
        }
        // Pairs that do not help cost little.
        the_theorem_holds(&x, &from_phrases(&x), Starts::Mistakes, &dividing(6), name);
    }
}

#[test]
fn the_theorem_on_interleaved_sequences_and_programs() {
    let n = 1200;
    let mut rng = SplitMix64::new(41);
    let (arities, width) = ([2, 3, 2, 3, 2, 3, 2, 3], 3);
    let program = LayeredZlp::random_stable(&arities, width, 2, &mut rng);
    let mixed = seq::take(|t| program.at(t), n);
    let words = [seq::take(seq::thue_morse, n), seq::take(seq::period_doubling, n), seq::take(seq::paperfolding, n)];
    let interleaved: Vec<Symbol> = (0..n).map(|t| words[t % 3][t / 3]).collect();
    let columns: Vec<Symbol> = (0..n).map(|t| [0, 1, 1, 0, 1][t % 5] ^ words[0][t / 5]).collect();
    // The scales go up to the length of the word, or less far where equations
    // across the scales are enough.
    let doubled = |first: usize, times: usize| [vec![first], vec![2; times]].concat();
    let cases: Vec<(&str, &[Symbol], Vec<usize>)> = vec![
        ("a mixed-radix program", &mixed, vec![2, 3, 2, 3, 2, 3, 2, 3]),
        ("three interleaved sequences", &interleaved, doubled(3, 9)),
        ("records", &columns, doubled(5, 8)),
        ("thue-morse", &words[0], doubled(2, 10)),
    ];
    for (name, x, arities) in cases {
        for across in [false, true] {
            let representation = from_subsequences(x, &arities, across);
            let size = representation.literals.len() + representation.equations.len();
            assert!(size < n / 10, "{name}, {across}: {size} is no short representation");
            let steps = representation.equations.iter().map(|e| e.steps);
            assert!(across || steps.clone().all(|s| s.source == s.target), "{name}: unequal steps");
            assert!(steps.clone().all(|s| s.target % s.source == 0), "{name}: a step that does not divide");
            if !across && name == "a mixed-radix program" {
                // Corollary 12 of Kosoy 2026c, and the steps that it needs.
                assert!(size <= 3 * n.next_power_of_two().ilog2() as usize * (width as usize + 2), "{name}: {size}");
                // The steps of an equation with one position say nothing.
                let known = products(&[2, 3], n);
                let long = representation.equations.iter().filter(|e| e.len > 1);
                assert!(long.clone().count() > 10 && long.clone().all(|e| known.contains(&e.steps)), "{name}");
            }
            for starts in ALL_STARTS {
                the_theorem_holds(x, &representation, starts, &[], name);
            }
        }
    }
}

/// Example G.1 of Kosoy 2026b: five literals and equations for the
/// Thue-Morse sequence, at every length.
#[test]
fn the_thue_morse_sequence_takes_a_handful_of_mistakes() {
    let n = 1 << 14;
    let x = seq::take(seq::thue_morse, n);
    let equation = |a, b, source, target: usize| {
        let len = (n - target).div_ceil(b);
        Equation { steps: Steps::new(a, b), source, target, len }
    };
    let full = Representation {
        literals: vec![0, 1],
        // x[2t] = x[t] for t >= 1, x[4t+1] = x[2t+1] for t >= 1, x[4t+3] = x[t].
        equations: vec![equation(1, 2, 1, 2), equation(2, 4, 3, 5), equation(1, 4, 0, 3)],
    };
    for n in [10, 100, 1000, 3000] {
        the_theorem_holds(&x[..n], &full.prefix(n), Starts::Mistakes, &powers(2, 4), "thue-morse");
    }
    full.check(&x);
    let mut acp = Acp::with_steps(&powers(2, 4));
    let stats = strpred::run(&mut acp, x.iter().copied());
    assert!(stats.mistakes as f64 <= acp::mistake_bound(2, 3, 6, Starts::Mistakes, n as u64));
    assert_eq!(stats.mistakes, 4);
}

// ---------------------------------------------------------------------------
// Automatic sequences
// ---------------------------------------------------------------------------

/// The representation of Proposition 2, for an automaton whose output does
/// not change when zeros are read after the last digit; and the number of
/// elements of the kernel.
fn from_kernel(automaton: &Dfao, n: usize) -> (Representation, usize) {
    let k = automaton.k as usize;
    for (q, row) in automaton.delta.iter().enumerate() {
        assert_eq!(automaton.tau[q], automaton.tau[row[0] as usize], "a zero changes the output");
    }
    // States with the same future are one element of the kernel (Moore).
    let mut block: Vec<usize> = automaton.tau.iter().map(|&c| c as usize).collect();
    loop {
        let signature = |q: usize| -> Vec<usize> {
            std::iter::once(block[q]).chain(automaton.delta[q].iter().map(|&to| block[to as usize])).collect()
        };
        let mut seen: Vec<Vec<usize>> = vec![];
        let next: Vec<usize> = (0..automaton.states())
            .map(|q| {
                let s = signature(q);
                seen.iter().position(|t| *t == s).unwrap_or_else(|| {
                    seen.push(s);
                    seen.len() - 1
                })
            })
            .collect();
        let before = block.iter().collect::<std::collections::BTreeSet<_>>().len();
        let done = seen.len() == before;
        block = next;
        if done {
            break;
        }
    }
    // The names, scale by scale and by remainder within a scale.
    let mut out = Representation::default();
    let mut names: Vec<(usize, usize, usize)> = vec![(block[0], 1, 0)];
    let mut layer = vec![(0usize, 0usize)];
    let mut scale = 1;
    let mut edges = 0;
    while !layer.is_empty() {
        let mut children: Vec<(usize, usize)> = layer
            .iter()
            .flat_map(|&(q, r)| (0..k).map(move |c| (q, r, c)))
            .map(|(q, r, c)| (r + c * scale, automaton.delta[q][c] as usize))
            .collect();
        children.sort_unstable();
        scale *= k;
        layer = vec![];
        for (r, q) in children {
            match names.iter().find(|name| name.0 == block[q]) {
                None => {
                    names.push((block[q], scale, r));
                    layer.push((q, r));
                }
                Some(&(_, s, p)) => {
                    edges += 1;
                    // From t = 1 on, or from t = 0 if that is forward.
                    let first = usize::from(p >= r);
                    if r < n && first == 1 {
                        out.literals.push(r);
                    }
                    let (source, target) = (p + s * first, r + scale * first);
                    if target < n {
                        let len = (n - target).div_ceil(scale);
                        out.equations.push(Equation { steps: Steps::new(s, scale), source, target, len });
                    }
                }
            }
        }
    }
    let size = names.len();
    assert_eq!(edges, size * (k - 1) + 1, "the edges that leave the tree");
    (out, size)
}

/// A random automaton whose output does not change when zeros are read after
/// the last digit: states joined by the digit 0 have the same output.
fn random_automaton(k: u32, states: u32, rng: &mut SplitMix64) -> Dfao {
    let mut automaton = Dfao::random(k, states, 2, rng);
    let mut component: Vec<usize> = (0..states as usize).collect();
    for q in 0..states as usize {
        let (from, to) = (component[q], component[automaton.delta[q][0] as usize]);
        component.iter_mut().filter(|c| **c == from).for_each(|c| *c = to);
    }
    let tau: Vec<Symbol> = component.iter().map(|&c| automaton.tau[c]).collect();
    automaton.tau = tau;
    automaton
}

#[test]
fn automatic_sequences_have_small_representations() {
    let mut rng = SplitMix64::new(51);
    let mut automata = vec![
        (Dfao::digit_sum(2, 2), 2),
        (Dfao::period_doubling(), 4),
        (Dfao::rudin_shapiro(), 4),
        (Dfao::paperfolding(), 4),
        (Dfao::cantor(), 2),
        (Dfao::digit_sum(6, 2), 2),
        (Dfao::digit_sum(3, 5), 5),
        (Dfao::digit_sum(10, 7), 7),
    ];
    let classical = automata.len();
    for k in [2, 2, 2, 3, 3, 5] {
        for states in [3, 5, 8] {
            automata.push((random_automaton(k, states, &mut rng), states as usize));
        }
    }
    let mut kernels = vec![];
    for (which, (automaton, states)) in automata.iter().enumerate() {
        let k = automaton.k as usize;
        for n in [1, 7, 64, 500, 1500] {
            let x = seq::take(|t| automaton.eval_lsd(t, 40), n);
            let (representation, kernel) = from_kernel(automaton, n);
            assert!(kernel <= *states);
            assert!(representation.literals.len() <= kernel * (k - 1) + 1);
            assert!(representation.equations.len() <= kernel * (k - 1) + 1);
            // The steps of the proposition.
            let allowed = powers(k, k.pow(kernel as u32));
            assert!(representation.equations.iter().all(|e| allowed.contains(&e.steps)));
            // `Acp::new` has all of them for the classical sequences.
            let default = acp::default_steps();
            assert!(which >= classical || representation.equations.iter().all(|e| default.contains(&e.steps)));
            the_theorem_holds(&x, &representation, Starts::Mistakes, &powers(k, k * k), &format!("{automaton:?}"));
            if n == 1500 {
                kernels.push(kernel);
            }
        }
    }
    assert_eq!(kernels[..classical], [2, 4, 4, 4, 2, 2, 5, 7]);
    assert!(kernels[classical..].iter().any(|&s| s >= 6), "{kernels:?}");
}

// ---------------------------------------------------------------------------
// What it is for
// ---------------------------------------------------------------------------

/// Where the sequence starts does not matter, and neither do others between
/// its symbols.
#[test]
fn what_it_is_for() {
    let n = 20_000;
    let mistakes = |x: &[Symbol]| strpred::run(&mut Acp::new(), x.iter().copied()).mistakes;
    let lzp = |x: &[Symbol]| strpred::run(&mut strpred::lzp::RlbwtLzp::new(), x.iter().copied()).mistakes;
    let thue_morse = seq::take(seq::thue_morse, n);
    let rudin_shapiro = seq::take(seq::rudin_shapiro, n);
    let shifted = [seq::random(2, 61, 33), rudin_shapiro.clone()].concat();
    let zipped: Vec<Symbol> = (0..n).map(|t| [&thue_morse, &rudin_shapiro][t % 2][t / 2]).collect();
    let counter: Vec<Symbol> = (0..n).map(|t| ((t / 12) >> (11 - t % 12)) as Symbol & 1).collect();
    for (name, x, most, at_least) in [
        ("thue-morse", &thue_morse, 10, 100),
        ("rudin-shapiro", &rudin_shapiro, 25, 180),
        ("after a preamble", &shifted, 60, 150),
        ("interleaved", &zipped, 60, 300),
        ("a counter", &counter, 100, 5000),
    ] {
        let (with, without) = (mistakes(x), lzp(x));
        assert!(with <= most && without >= at_least, "{name}: {with} against {without}");
    }
}

// ---------------------------------------------------------------------------
// Copies, votes, and symbols taken back
// ---------------------------------------------------------------------------

#[test]
fn a_copy_goes_its_own_way() {
    let x = seq::take(seq::rudin_shapiro, 600);
    let mut one = Acp::with_steps(&dividing(4));
    strpred::run(&mut one, x[..300].iter().copied());
    let mut two = one.clone();
    strpred::run(&mut one, x[300..].iter().copied());
    strpred::run(&mut two, seq::random(3, 71, 200));
    let mut fresh = Acp::with_steps(&dividing(4));
    strpred::run(&mut fresh, x.iter().copied());
    assert_eq!((one.sources(), one.votes()), (fresh.sources(), fresh.votes()));
}

fn same(one: &Acp, two: &Acp, what: &str) {
    assert_eq!(one.len(), two.len(), "{what}: length");
    assert_eq!(one.predict(), two.predict(), "{what}: guess");
    assert_eq!(one.votes(), two.votes(), "{what}: votes");
    assert_eq!(one.sources(), two.sources(), "{what}: sources");
    assert_eq!((one.created(), one.alive(), one.mistakes()), (two.created(), two.alive(), two.mistakes()), "{what}");
    assert_eq!(one.sets(), two.sets(), "{what}: sets");
    assert_eq!((one.steps(), one.budget()), (two.steps(), two.budget()), "{what}: pairs");
}

fn same_bwt(one: &RlbwtAcp, two: &RlbwtAcp, what: &str) {
    assert_eq!((one.len(), one.runs()), (two.len(), two.runs()), "{what}: size");
    assert_eq!(one.predict(), two.predict(), "{what}: guess");
    assert_eq!(one.votes(), two.votes(), "{what}: votes");
    assert_eq!(one.contexts(), two.contexts(), "{what}: contexts");
    assert_eq!((one.created(), one.mistakes()), (two.created(), two.mistakes()), "{what}");
}

/// Pushes and pops at random. The predictor must be the one that has read
/// only what is left, and stay so for what comes later. With some budgets this
/// brings back pairs that were dropped.
#[test]
fn symbols_taken_back_were_never_read() {
    let mut rng = SplitMix64::new(81);
    let mut brought_back = 0;
    for round in 0..72 {
        let starts = ALL_STARTS[round % 3];
        let steps = [equal(1), dividing(3), pairs(&[(1, 1), (2, 1), (2, 4), (64, 3)])][round / 3 % 3].clone();
        let depth = 1 + rng.below(8) as usize;
        let sigma = 2 + rng.below(3);
        let (first, more) = [(usize::MAX, 0), (800, 15)][round / 9 % 2];
        let fresh = || Acp::with_steps(&steps).with_starts(starts).with_budget(first, more);
        let fresh_bwt = || RlbwtAcp::new().with_starts(starts);
        let (mut acp, mut bwt) = (fresh().with_undo(depth), fresh_bwt().with_undo(depth));
        let (mut x, mut kept): (Vec<Symbol>, usize) = (vec![], 0);
        for step in 0..250 {
            let what = format!("round {round}, step {step}, {starts:?}");
            if rng.below(5) < 2 {
                let last = if kept > 0 { x.pop() } else { None };
                let pairs = acp.steps().len();
                assert_eq!((acp.pop(), bwt.pop()), (last, last), "{what}");
                kept = kept.saturating_sub(1);
                brought_back += acp.steps().len() - pairs;
            } else {
                // What it guesses, or any symbol, sometimes one never seen.
                let c = match rng.below(12) {
                    0..=5 => acp.predict().unwrap_or(0),
                    11 => 1000 + step,
                    _ => rng.below(sigma) as Symbol,
                };
                acp.update(c);
                bwt.update(c);
                x.push(c);
                kept = (kept + 1).min(depth);
            }
            if step % 5 == 0 {
                let (mut other, mut other_bwt) = (fresh(), fresh_bwt());
                for &c in &x {
                    other.update(c);
                    other_bwt.update(c);
                }
                same(&acp, &other, &what);
                same_bwt(&bwt, &other_bwt, &what);
            }
        }
    }
    assert!(brought_back > 20, "only {brought_back} pairs were dropped and brought back");
}

#[test]
fn nothing_is_kept_unless_asked() {
    let mut acp = Acp::with_steps(&equal(2));
    let mut bwt = RlbwtAcp::new();
    for c in [1, 2, 1, 2, 1] {
        acp.update(c);
        bwt.update(c);
    }
    assert_eq!((acp.pop(), bwt.pop()), (None, None));
    acp.set_undo_depth(3);
    bwt.set_undo_depth(3);
    for c in [2, 1, 1, 2] {
        acp.update(c);
        bwt.update(c);
    }
    // A smaller depth forgets the oldest updates.
    acp.set_undo_depth(2);
    bwt.set_undo_depth(2);
    for expected in [Some(2), Some(1), None] {
        assert_eq!((acp.pop(), bwt.pop()), (expected, expected));
    }
    assert_eq!((acp.len(), bwt.len()), (7, 7));
}
