//! The Weighted Majority vote against its definition and its guarantees.
//!
//! * The vote computed with sparse binary sums is compared, at every round,
//!   with the definition evaluated in plain integer arithmetic: the mass
//!   behind every symbol, and the winner.
//! * The proof of the mistake bound is checked step by step: the total
//!   weight after `M` mistakes of the vote is at most `N ((1 + β) / 2)^M`,
//!   exactly, at every round; hence the bound of Littlestone and Warmuth
//!   against every expert. For two experts, `M <= 2 m + 1`.
//! * All of this exhaustively: every way a few experts can vote or abstain
//!   over a few rounds, against every outcome.
//! * With the predictors of the crate as experts: each of them behaves
//!   inside the vote exactly as it does alone, and the vote inherits the
//!   Lempel-Ziv bound.

mod common;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::rc::Rc;

use common::{structured, unstructured};
use strpred::exact::Nat;
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::p3::P3;
use strpred::predictor::lz_mistake_bound;
use strpred::rng::SplitMix64;
use strpred::seq::{self, LayeredZlp};
use strpred::tp::Tp;
use strpred::wm::{self, Dyadic, WeightedMajority};
use strpred::{Predictor, Symbol, lz77};

// ---------------------------------------------------------------------------
// The definition
// ---------------------------------------------------------------------------

/// The mass behind every symbol, straight from the definition: the sum of
/// `β^m` over the experts voting for it, in units of `β^top = 2^(-bits top)`.
fn definition(votes: &[Option<Symbol>], mistakes: &[u64], bits: u32, top: u64) -> BTreeMap<Symbol, Nat> {
    let mut masses: BTreeMap<Symbol, Nat> = BTreeMap::new();
    for (&vote, &m) in votes.iter().zip(mistakes) {
        if let Some(symbol) = vote {
            let weight = Nat::power_of_two(bits * u32::try_from(top - m).unwrap());
            let mass = masses.entry(symbol).or_insert_with(Nat::zero);
            *mass = mass.add(&weight);
        }
    }
    masses
}

/// The value of a binary sum in units of `2^(-scale)`.
fn value(sum: &Dyadic, scale: i128) -> Nat {
    let mut total = Nat::zero();
    for &e in sum.exponents() {
        total = total.add(&Nat::power_of_two(u32::try_from(scale - e).unwrap()));
    }
    total
}

/// `2^b + 1`: a mistake of the vote multiplies the total weight by at most
/// `(1 + β) / 2 = (2^b + 1) / 2^(b + 1)`.
fn shrink_factor(bits: u32) -> Nat {
    Nat::power_of_two(bits).add(&Nat::from_u64(1))
}

/// Checks the current ballot of `vote` against the definition, and the
/// invariant behind the mistake bound. `shrink` is `(2^b + 1)^M` for the
/// current number `M` of mistakes of the vote.
fn check_ballot(vote: &WeightedMajority, shrink: &Nat) {
    let ballot = vote.ballot();
    let (n, bits) = (vote.len(), vote.penalty_bits());
    assert_eq!((ballot.votes.len(), ballot.mistakes.len()), (n, n));
    for (i, &mistakes) in ballot.mistakes.iter().enumerate() {
        assert_eq!(mistakes, vote.mistakes(i));
        assert!(mistakes <= vote.rounds());
    }
    let top = ballot.mistakes.iter().copied().max().unwrap_or(0);
    let scale = i128::from(bits) * i128::from(top);

    // The masses.
    let expected = definition(&ballot.votes, &ballot.mistakes, bits, top);
    assert_eq!(ballot.masses.len(), expected.len(), "the symbols that received a vote");
    for (symbol, mass) in &ballot.masses {
        assert!(mass.exponents().windows(2).all(|w| w[0] < w[1]), "the digits of a mass are distinct and sorted");
        assert!(!mass.is_zero());
        assert_eq!(&value(mass, scale), &expected[symbol], "the mass behind {symbol}");
    }
    assert!(ballot.masses.windows(2).all(|w| w[0].0 < w[1].0), "the masses are sorted by symbol");

    // The winner: the largest mass, the smallest symbol in a tie.
    let mut winner: Option<(Symbol, &Nat)> = None;
    for (&symbol, mass) in &expected {
        if winner.is_none_or(|(_, best)| mass > best) {
            winner = Some((symbol, mass));
        }
    }
    assert_eq!(ballot.winner, winner.map(|(symbol, _)| symbol));
    assert_eq!(vote.predict(), ballot.winner);

    // The comparison of the binary sums is the comparison of their values.
    for (a, x) in &ballot.masses {
        for (b, y) in &ballot.masses {
            assert_eq!(x.cmp(y), expected[a].cmp(&expected[b]));
        }
    }

    // The proof of the bound: W <= N ((1 + β) / 2)^M, i.e.
    // Σ 2^(b (top - m_i)) 2^((b + 1) M) <= N (2^b + 1)^M 2^(b top).
    let m = vote.own_mistakes();
    let mut weight = Nat::zero();
    for &mistakes in &ballot.mistakes {
        weight = weight.add(&Nat::power_of_two(bits * u32::try_from(top - mistakes).unwrap()));
    }
    let left = weight.shl((bits + 1) * u32::try_from(m).unwrap());
    let right = shrink.mul(&Nat::from_u64(n as u64)).shl(bits * u32::try_from(top).unwrap());
    assert!(left <= right, "the total weight after {m} mistakes");

    check_bounds(vote);
}

/// The mistake bounds, against every expert.
fn check_bounds(vote: &WeightedMajority) {
    let (n, bits, m) = (vote.len(), vote.penalty_bits(), vote.own_mistakes());
    assert_eq!(vote.best(), (0..n).map(|i| vote.mistakes(i)).min().unwrap_or(0));
    for i in 0..n {
        let bound = wm::mistake_bound(n, bits, vote.mistakes(i));
        assert!(m as f64 <= bound + 1e-9, "{m} mistakes, {} for expert {i}: the bound is {bound}", vote.mistakes(i));
    }
    if n == 1 {
        assert_eq!(m, vote.mistakes(0), "a single expert is followed");
    }
    if n == 2 {
        assert!(
            m <= wm::pair_mistake_bound(vote.best()),
            "{m} mistakes with two experts, the better makes {}",
            vote.best()
        );
    }
}

// ---------------------------------------------------------------------------
// Every play of a few rounds
// ---------------------------------------------------------------------------

/// An expert that votes what it is told to, through a cell it shares with
/// the test (and with its clones).
#[derive(Debug, Clone)]
struct Puppet(Rc<Cell<Option<Symbol>>>);

impl Predictor for Puppet {
    fn predict(&self) -> Option<Symbol> {
        self.0.get()
    }
    fn update(&mut self, _: Symbol) {}
}

/// The exploration of every play of `rounds` rounds between `n` experts
/// that vote for one of `sigma` symbols or abstain, and the outcomes.
struct Sweep {
    sigma: u32,
    rounds: usize,
    bits: u32,
    strings: Vec<Rc<Cell<Option<Symbol>>>>,
    /// The number of complete plays.
    plays: u64,
    /// The largest `M - 2 m` seen with two experts (the bound says 1).
    pair_excess: i64,
    /// The largest ratio of `M` to the bound of Littlestone and Warmuth.
    tightness: f64,
}

impl Sweep {
    /// Tells the experts how to vote: `code` in base `sigma + 1`, the digit
    /// 0 being an abstention.
    fn pull(&self, mut code: u64) -> Vec<Option<Symbol>> {
        let radix = u64::from(self.sigma) + 1;
        self.strings
            .iter()
            .map(|string| {
                let digit = (code % radix) as u32;
                code /= radix;
                let vote = digit.checked_sub(1);
                string.set(vote);
                vote
            })
            .collect()
    }

    fn codes(&self) -> u64 {
        (u64::from(self.sigma) + 1).pow(self.strings.len() as u32)
    }

    /// `vote` is about to play the round `depth` with the given votes;
    /// `shrink` is `(2^b + 1)^M` for its number `M` of mistakes so far.
    fn explore(&mut self, vote: &WeightedMajority, votes: &[Option<Symbol>], depth: usize, shrink: &Nat) {
        assert_eq!(vote.ballot().votes, votes);
        check_ballot(vote, shrink);
        let n = vote.len();
        if n == 2 {
            // The vote follows the expert with fewer mistakes, if it votes.
            let (a, b) = (vote.mistakes(0), vote.mistakes(1));
            let leader = if a < b { votes[0] } else { votes[1] };
            if a != b && leader.is_some() {
                assert_eq!(vote.predict(), leader);
            }
        }
        for outcome in 0..self.sigma {
            let wrong = u64::from(vote.predict() != Some(outcome));
            let mistakes: Vec<u64> = (0..n).map(|i| vote.mistakes(i) + u64::from(votes[i] != Some(outcome))).collect();
            let own = vote.own_mistakes() + wrong;
            if depth + 1 == self.rounds {
                // The last round: only the counts matter, and the update
                // has been checked to produce them in the rounds before.
                self.finish(own, &mistakes);
                continue;
            }
            let shrunk = if wrong == 1 { shrink.mul(&shrink_factor(self.bits)) } else { shrink.clone() };
            for code in 0..self.codes() {
                let next_votes = self.pull(code);
                let mut next = vote.clone();
                next.update(outcome);
                // The update charges exactly the experts that did not vote
                // for the outcome, and the vote if it did not predict it.
                assert_eq!((0..n).map(|i| next.mistakes(i)).collect::<Vec<_>>(), mistakes);
                assert_eq!(next.own_mistakes(), own);
                assert_eq!(next.rounds(), depth as u64 + 1);
                self.explore(&next, &next_votes, depth + 1, &shrunk);
            }
        }
    }

    /// A complete play: `own` mistakes of the vote, `mistakes` of the experts.
    fn finish(&mut self, own: u64, mistakes: &[u64]) {
        self.plays += 1;
        let n = mistakes.len();
        let best = *mistakes.iter().min().unwrap();
        for &m in mistakes {
            assert!(own as f64 <= wm::mistake_bound(n, self.bits, m) + 1e-9, "{own} mistakes against {mistakes:?}");
        }
        if n == 2 {
            assert!(own <= wm::pair_mistake_bound(best), "{own} mistakes against {mistakes:?}");
            self.pair_excess = self.pair_excess.max(own as i64 - 2 * best as i64);
        }
        let bound = wm::mistake_bound(n, self.bits, best);
        if bound > 0.0 {
            self.tightness = self.tightness.max(own as f64 / bound);
        }
    }
}

/// Explores every play; returns the sweep with its statistics.
fn sweep(n: usize, sigma: u32, rounds: usize, bits: u32) -> Sweep {
    let strings: Vec<_> = (0..n).map(|_| Rc::new(Cell::new(None))).collect();
    let mut sweep = Sweep { sigma, rounds, bits, strings, plays: 0, pair_excess: i64::MIN, tightness: 0.0 };
    for code in 0..sweep.codes() {
        let votes = sweep.pull(code);
        let mut vote = WeightedMajority::with_penalty(bits);
        for string in &sweep.strings {
            vote = vote.with(Puppet(Rc::clone(string)));
        }
        sweep.explore(&vote, &votes, 0, &Nat::from_u64(1));
    }
    let per_round = (u64::from(sigma) + 1).pow(n as u32) * u64::from(sigma);
    assert_eq!(sweep.plays, per_round.pow(rounds as u32));
    sweep
}

#[test]
fn every_play_of_two_experts() {
    // With two experts the penalty does not matter: the vote follows the
    // leader. The bound 2 m + 1 is attained as soon as there are two
    // symbols, so it cannot be improved. (With one symbol a wrong expert
    // can only abstain, which never misleads the vote.)
    for (sigma, rounds, bits) in [(2, 5, 1), (3, 3, 1), (2, 4, 3), (1, 6, 1), (2, 3, 64)] {
        let sweep = sweep(2, sigma, rounds, bits);
        assert_eq!(sweep.pair_excess, if sigma == 1 { 0 } else { 1 }, "sigma = {sigma}, {rounds} rounds");
    }
}

#[test]
fn every_play_of_three_experts() {
    for (sigma, rounds, bits) in [(2, 3, 1), (2, 3, 2), (2, 3, 5), (3, 2, 1)] {
        let sweep = sweep(3, sigma, rounds, bits);
        assert!(sweep.tightness <= 1.0, "tightness {}", sweep.tightness);
    }
}

#[test]
fn every_play_of_four_and_five_experts() {
    for (n, sigma, rounds, bits) in [(4, 2, 2, 1), (4, 2, 2, 2), (5, 2, 2, 1), (5, 1, 4, 3), (1, 2, 7, 1)] {
        let sweep = sweep(n, sigma, rounds, bits);
        assert!(sweep.tightness <= 1.0, "tightness {}", sweep.tightness);
    }
}

/// The same on longer plays: a few minutes.
/// Run with `cargo test --test wm -- --ignored`.
#[test]
#[ignore = "long: a few minutes"]
fn every_longer_play() {
    for (n, sigma, rounds, bits) in
        [(2, 3, 4, 1), (2, 2, 6, 1), (3, 2, 4, 1), (3, 2, 4, 2), (3, 3, 3, 1), (4, 2, 3, 1), (4, 2, 3, 2)]
    {
        let sweep = sweep(n, sigma, rounds, bits);
        assert!(sweep.tightness <= 1.0, "tightness {}", sweep.tightness);
        if n == 2 {
            assert_eq!(sweep.pair_excess, 1);
        }
        println!(
            "{n} experts, {sigma} symbols, {rounds} rounds, β = 2^-{bits}: {} plays, tightness {:.3}",
            sweep.plays, sweep.tightness
        );
    }
}

// ---------------------------------------------------------------------------
// Longer plays between scripted experts
// ---------------------------------------------------------------------------

/// An expert that votes according to a script.
#[derive(Debug, Clone)]
struct Scripted {
    script: Rc<Vec<Option<Symbol>>>,
    round: usize,
}

impl Predictor for Scripted {
    fn predict(&self) -> Option<Symbol> {
        self.script.get(self.round).copied().flatten()
    }
    fn update(&mut self, _: Symbol) {
        self.round += 1;
    }
}

#[test]
fn random_plays() {
    let mut rng = SplitMix64::new(77);
    for round in 0..400 {
        let n = 1 + rng.below(9) as usize;
        let sigma = 1 + rng.below(5) as u32;
        let length = 20 + rng.below(380) as usize;
        let bits = [1, 1, 2, 3, 4, 7, 64][round % 7];
        let outcomes = seq::random(sigma, rng.next_u64(), length);
        // Experts of all qualities: right with a probability of its own,
        // otherwise a random vote or an abstention. Some are copies of
        // others, so that equal weights meet in the same camp and carry.
        let mut scripts: Vec<Rc<Vec<Option<Symbol>>>> = Vec::new();
        for i in 0..n {
            if i > 0 && rng.chance(1, 4) {
                let twin = scripts[rng.below(i as u64) as usize].clone();
                scripts.push(twin);
                continue;
            }
            let skill = rng.below(101);
            let script = outcomes
                .iter()
                .map(|&c| {
                    if rng.below(100) < skill {
                        Some(c)
                    } else if rng.chance(1, 5) {
                        None
                    } else {
                        Some(rng.below(u64::from(sigma)) as Symbol)
                    }
                })
                .collect();
            scripts.push(Rc::new(script));
        }
        let mut vote = WeightedMajority::with_penalty(bits);
        for script in &scripts {
            vote = vote.with(Scripted { script: script.clone(), round: 0 });
        }
        let mut shrink = Nat::from_u64(1);
        let mut mistakes = vec![0u64; n];
        for (t, &c) in outcomes.iter().enumerate() {
            assert_eq!(vote.ballot().votes, scripts.iter().map(|s| s[t]).collect::<Vec<_>>());
            // The exact check costs big numbers that grow with the spread
            // of the weights: all of it for the mild penalties, the first
            // rounds otherwise.
            if bits <= 4 || t < 40 {
                check_ballot(&vote, &shrink);
            }
            if vote.predict() != Some(c) {
                shrink = shrink.mul(&shrink_factor(bits));
            }
            vote.update(c);
            for (i, script) in scripts.iter().enumerate() {
                mistakes[i] += u64::from(script[t] != Some(c));
                assert_eq!(vote.mistakes(i), mistakes[i]);
            }
            check_bounds(&vote);
        }
    }
}

#[test]
fn binary_sums_against_integers() {
    // Sums of many powers of two, with repetitions that carry, against
    // integer arithmetic; and their order against the order of integers.
    let mut rng = SplitMix64::new(5);
    for _ in 0..3000 {
        let draw = |rng: &mut SplitMix64| -> Vec<i128> {
            let count = rng.below(12) as usize;
            let spread = 1 + rng.below(9);
            (0..count).map(|_| rng.below(spread) as i128 * [1, 1, 3][rng.below(3) as usize] - 2).collect()
        };
        let (a, b) = (draw(&mut rng), draw(&mut rng));
        let exact = |terms: &[i128]| {
            terms.iter().fold(Nat::zero(), |acc, &e| acc.add(&Nat::power_of_two(u32::try_from(40 - e).unwrap())))
        };
        let (x, y) = (Dyadic::sum(a.clone()), Dyadic::sum(b.clone()));
        assert!(x.exponents().windows(2).all(|w| w[0] < w[1]));
        assert_eq!(value(&x, 40), exact(&a), "the sum of {a:?}");
        assert_eq!(x.cmp(&y), exact(&a).cmp(&exact(&b)), "{a:?} against {b:?}");
        assert_eq!(x == y, exact(&a) == exact(&b));
        assert_eq!(x.is_zero(), a.is_empty());
        // The order of the terms does not matter.
        let mut reversed = a.clone();
        reversed.reverse();
        assert_eq!(Dyadic::sum(reversed), x);
    }
}

// ---------------------------------------------------------------------------
// The predictors of the crate as experts
// ---------------------------------------------------------------------------

/// A set of experts, built twice: inside a vote, and on their own.
type Panel = Vec<(&'static str, fn() -> Box<dyn Predictor>, fn(WeightedMajority) -> WeightedMajority)>;

fn lzp_and_p3() -> Panel {
    vec![
        ("LZP", || Box::new(RlbwtLzp::new()), |v| v.with(RlbwtLzp::new())),
        ("P3{2,3}", || Box::new(P3::new(&[2, 3])), |v| v.with(P3::new(&[2, 3]))),
    ]
}

fn five_experts() -> Panel {
    vec![
        ("LZP", || Box::new(RlbwtLzp::new()), |v| v.with(RlbwtLzp::new())),
        ("LZM", || Box::new(RlbwtLzm::new()), |v| v.with(RlbwtLzm::new())),
        ("TP(2)", || Box::new(Tp::new(2)), |v| v.with(Tp::new(2))),
        ("P3{2,3}", || Box::new(P3::new(&[2, 3])), |v| v.with(P3::new(&[2, 3]))),
        ("P3{3,5}", || Box::new(P3::new(&[3, 5])), |v| v.with(P3::new(&[3, 5]))),
    ]
}

/// What a run of a panel on a word produced.
struct Outcome {
    vote: u64,
    experts: Vec<u64>,
}

/// Runs the vote over the panel on `x`, next to the same predictors on
/// their own: inside the vote they must vote, and err, exactly as alone.
fn run_panel(what: &str, panel: &Panel, bits: u32, x: &[Symbol], thorough: bool) -> Outcome {
    let mut vote = WeightedMajority::with_penalty(bits);
    for (_, _, join) in panel {
        vote = join(vote);
    }
    let mut alone: Vec<Box<dyn Predictor>> = panel.iter().map(|(_, make, _)| make()).collect();
    let mut mistakes = vec![0u64; panel.len()];
    let mut own = 0u64;
    let mut shrink = Nat::from_u64(1);
    for (t, &c) in x.iter().enumerate() {
        if thorough {
            let votes: Vec<Option<Symbol>> = alone.iter().map(|p| p.predict()).collect();
            assert_eq!(vote.ballot().votes, votes, "{what}: the votes at round {t}");
            check_ballot(&vote, &shrink);
        }
        if vote.predict() != Some(c) {
            own += 1;
            shrink = shrink.mul(&shrink_factor(bits));
        }
        vote.update(c);
        for (i, expert) in alone.iter_mut().enumerate() {
            mistakes[i] += u64::from(expert.predict() != Some(c));
            expert.update(c);
            assert_eq!(vote.mistakes(i), mistakes[i], "{what}: the mistakes of {} after round {t}", panel[i].0);
        }
        assert_eq!(vote.own_mistakes(), own);
        check_bounds(&vote);
    }
    if !x.is_empty() {
        check_ballot(&vote, &shrink);
        let votes: Vec<Option<Symbol>> = alone.iter().map(|p| p.predict()).collect();
        assert_eq!(vote.ballot().votes, votes, "{what}: the votes after the last round");
    }
    Outcome { vote: own, experts: mistakes }
}

#[test]
fn the_experts_vote_as_they_predict_alone() {
    let mut inputs = structured(350);
    inputs.extend(unstructured(250));
    for (name, x) in &inputs {
        let out = run_panel(name, &lzp_and_p3(), 1, x, true);
        // The vote inherits the Lempel-Ziv bound through LZP ...
        let z = lz77::complexity(x);
        let lz = lz_mistake_bound(z, x.len() as u64).floor() as u64;
        assert!(out.experts[0] <= lz);
        assert!(out.vote <= 2 * lz + 1, "{name}: {} mistakes, z = {z}", out.vote);
        // ... and whatever P³ achieves.
        assert!(out.vote <= 2 * out.experts[1] + 1);
    }
}

#[test]
fn five_experts_on_automatic_and_other_sequences() {
    let mut inputs = structured(260);
    inputs.truncate(12);
    inputs.extend(unstructured(160).into_iter().take(3));
    for (round, (name, x)) in inputs.iter().enumerate() {
        let bits = [1, 2, 3][round % 3];
        let out = run_panel(name, &five_experts(), bits, x, true);
        let best = *out.experts.iter().min().unwrap();
        assert!(out.vote as f64 <= wm::mistake_bound(5, bits, best));
    }
}

#[test]
fn long_runs() {
    // Light checks at every round, the full check at the end. The lengths
    // are what P³ can read in a few seconds: it is slow on the sequences
    // that it cannot predict.
    let mut rng = SplitMix64::new(9);
    let mixed = LayeredZlp::random_stable(&[3, 2, 2, 3, 2, 3, 3, 2, 3, 2, 2, 3], 5, 2, &mut rng);
    let cases: Vec<(&str, Vec<Symbol>)> = vec![
        ("thue-morse", seq::take(seq::thue_morse, 40_000)),
        ("fibonacci", seq::fibonacci_word(12_000)),
        ("period 7", seq::periodic(&[0, 1, 1, 0, 2, 1, 0], 20_000)),
        ("mixed radix", seq::take(|t| mixed.at(t), mixed.len() as usize)),
        ("example D.1, right to left", seq::take(seq::example_d1_rtl(7), 16_384)),
    ];
    for (name, x) in cases {
        let out = run_panel(name, &lzp_and_p3(), 1, &x, false);
        let best = *out.experts.iter().min().unwrap();
        assert!(out.vote <= 2 * best + 1);
        // On these sequences the vote does far better than its guarantee:
        // it stays within a few mistakes of the better expert.
        assert!(out.vote <= best + 3, "{name}: {} mistakes, the better expert makes {best}", out.vote);
        println!(
            "{name:>28}: n = {}, LZP {}, P3 {}, vote {} (at most {})",
            x.len(),
            out.experts[0],
            out.experts[1],
            out.vote,
            2 * best + 1
        );
    }
}

#[test]
fn a_copy_goes_its_own_way() {
    // A clone taken in the middle of a run is independent of the original:
    // it can be fed a hypothetical continuation (a forecast) without
    // disturbing it.
    let x = seq::take(seq::thue_morse, 600);
    let mut vote = WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3])).with(RlbwtLzm::new());
    let mut reference = vote.clone();
    for (t, &c) in x.iter().enumerate() {
        if t % 97 == 50 {
            // Roll a copy forward on its own predictions.
            let mut forecast = vote.clone();
            for _ in 0..40 {
                let guess = forecast.predict().unwrap_or(0);
                forecast.update(guess);
            }
            assert_eq!(forecast.rounds(), vote.rounds() + 40);
        }
        assert_eq!(vote.ballot(), reference.ballot(), "round {t}");
        vote.update(c);
        reference.update(c);
    }
    assert_eq!(vote.own_mistakes(), reference.own_mistakes());
    // A vote among votes.
    let nested = WeightedMajority::new().with(vote.clone()).with(Tp::new(2));
    assert_eq!(nested.predict(), vote.predict());
}
