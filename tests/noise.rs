//! The noise-tolerant vote against its definition.
//!
//! [`Tolerant`] keeps, for every hypothesis, a copy of the base predictor
//! and a few counters, and updates them symbol by symbol. Here a hypothesis
//! is nothing but the sequence that it believes. Its cost, its record,
//! whether it is settled and what it guesses are recomputed in every round
//! from that sequence and the observed one, by running a new base predictor
//! over the believed sequence from its start, and the vote is counted in
//! big integers. The theorems of the module are then checked on every
//! short sequence, with nothing dropped, and on long ones with a width.

use strpred::acp::{Acp, Steps};
use strpred::bm::BerlekampMassey;
use strpred::exact::Nat;
use strpred::lzp::RlbwtLzp;
use strpred::noise::{self, Belief, Tolerant};
use strpred::rng::SplitMix64;
use strpred::wm::{self, WeightedMajority};
use strpred::{Predictor, Symbol, seq};

/// Guesses the last symbol.
#[derive(Debug, Clone, Default)]
struct Last(Option<Symbol>);

impl Predictor for Last {
    fn predict(&self) -> Option<Symbol> {
        self.0
    }
    fn update(&mut self, symbol: Symbol) {
        self.0 = Some(symbol);
    }
}

/// Guesses what followed the last earlier occurrence of the last `order`
/// symbols, and nothing if there is none.
#[derive(Debug, Clone)]
struct Follower {
    order: usize,
    past: Vec<Symbol>,
}

impl Follower {
    fn new(order: usize) -> Self {
        Follower { order, past: Vec::new() }
    }
}

impl Predictor for Follower {
    fn predict(&self) -> Option<Symbol> {
        let n = self.past.len();
        if n < self.order {
            return None;
        }
        let context = &self.past[n - self.order..];
        (0..n - self.order).rev().find(|&i| &self.past[i..i + self.order] == context).map(|i| self.past[i + self.order])
    }
    fn update(&mut self, symbol: Symbol) {
        self.past.push(symbol);
    }
}

/// The parameters of a vote.
#[derive(Debug, Clone, Copy)]
struct Rules {
    penalty: u32,
    patience: u32,
    cap: u32,
}

/// `round(log2(total / count))`, at most `cap`, by the logarithm.
fn bits(count: u64, total: u64, cap: u32) -> u64 {
    let exact = (total as f64 / count as f64).log2();
    // It is never a half-integer, and for the records met here not close.
    assert!((exact - exact.floor() - 0.5).abs() > 1e-9, "too close to call: {count} of {total}");
    (exact.round() as u64).min(u64::from(cap))
}

/// What the definition says of the hypothesis that believes a sequence.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    cost: u64,
    disagreements: u64,
    trusts: u64,
    learns: u64,
    /// The rounds in a row in which the base guessed what was believed.
    run: u64,
    guess: Option<Symbol>,
}

impl Node {
    fn belief(&self, rules: Rules) -> Belief {
        Belief {
            cost: self.cost,
            disagreements: self.disagreements,
            trusts: self.trusts,
            learns: self.learns,
            settled: self.run >= u64::from(rules.patience),
            guess: self.guess,
        }
    }
}

/// Follows the sequence `believed` from its start, with a new base, when
/// `observed` is what was seen. Nothing if no hypothesis can believe it.
fn replay<P: Predictor>(new: &impl Fn() -> P, believed: &[Symbol], observed: &[Symbol], rules: Rules) -> Option<Node> {
    assert_eq!(believed.len(), observed.len());
    let mut base = new();
    let mut node = Node { cost: 0, disagreements: 0, trusts: 0, learns: 0, run: 0, guess: None };
    for (&b, &y) in believed.iter().zip(observed) {
        let guess = base.predict();
        if guess == Some(y) {
            // It agrees, and believes what it sees.
            if b != y {
                return None;
            }
            node.run += 1;
        } else {
            node.disagreements += 1;
            node.cost += u64::from(rules.penalty);
            // It has a choice if it is settled and its base has a guess.
            let choice = node.run >= u64::from(rules.patience) && guess.is_some();
            let total = node.trusts + node.learns + 2;
            if b == y {
                if choice {
                    node.cost += bits(node.learns + 1, total, rules.cap);
                    node.learns += 1;
                }
                node.run = 0;
            } else if choice && guess == Some(b) {
                node.cost += bits(node.trusts + 1, total, rules.cap);
                node.trusts += 1;
                node.run += 1;
            } else {
                return None;
            }
        }
        base.update(b);
    }
    node.guess = base.predict();
    Some(node)
}

/// The vote from the definition: the hypotheses are the sequences they
/// believe, in the order in which [`Tolerant`] keeps them.
struct Reference<F> {
    new: F,
    rules: Rules,
    width: usize,
    hypotheses: Vec<(Vec<Symbol>, Node)>,
    observed: Vec<Symbol>,
    /// How many hypotheses were dropped for the width.
    dropped: usize,
}

impl<P: Predictor, F: Fn() -> P> Reference<F> {
    fn new(new: F, rules: Rules, width: usize) -> Self {
        let empty = replay(&new, &[], &[], rules).expect("the empty sequence");
        Reference { new, rules, width, hypotheses: vec![(Vec::new(), empty)], observed: Vec::new(), dropped: 0 }
    }

    fn beliefs(&self) -> Vec<Belief> {
        self.hypotheses.iter().map(|(_, node)| node.belief(self.rules)).collect()
    }

    /// The largest cost, and the total weight in units of `2^(-largest)`.
    fn total(&self) -> (u64, Nat) {
        let top = self.hypotheses.iter().map(|(_, node)| node.cost).max().expect("a hypothesis");
        let sum = self
            .hypotheses
            .iter()
            .fold(Nat::zero(), |sum, (_, node)| sum.add(&Nat::power_of_two((top - node.cost) as u32)));
        (top, sum)
    }

    /// The symbol with the largest mass; among equals, the one that the
    /// earliest hypothesis guesses.
    fn guess(&self) -> Option<Symbol> {
        let (top, _) = self.total();
        // (symbol, mass, the first hypothesis that guesses it)
        let mut masses: Vec<(Symbol, Nat, usize)> = Vec::new();
        for (rank, (_, node)) in self.hypotheses.iter().enumerate() {
            let Some(guess) = node.guess else { continue };
            let weight = Nat::power_of_two((top - node.cost) as u32);
            match masses.iter_mut().find(|mass| mass.0 == guess) {
                Some(mass) => mass.1 = mass.1.add(&weight),
                None => masses.push((guess, weight, rank)),
            }
        }
        let mut winner: Option<(Symbol, Nat, usize)> = None;
        for mass in masses {
            let better = match &winner {
                None => true,
                Some(most) => mass.1 > most.1 || (mass.1 == most.1 && mass.2 < most.2),
            };
            if better {
                winner = Some(mass);
            }
        }
        winner.map(|mass| mass.0)
    }

    fn update(&mut self, y: Symbol) {
        let mut heirs: Vec<Vec<Symbol>> = Vec::new();
        for (x, node) in &self.hypotheses {
            let with = |c: Symbol| {
                let mut longer = x.clone();
                longer.push(c);
                longer
            };
            match node.guess {
                Some(guess) if guess != y && node.run >= u64::from(self.rules.patience) => {
                    // The likelier child first.
                    if node.trusts > node.learns {
                        heirs.extend([with(guess), with(y)]);
                    } else {
                        heirs.extend([with(y), with(guess)]);
                    }
                }
                _ => heirs.push(with(y)),
            }
        }
        self.observed.push(y);
        let mut heirs: Vec<(Vec<Symbol>, Node)> = heirs
            .into_iter()
            .map(|x| {
                let node = replay(&self.new, &x, &self.observed, self.rules).expect("a sequence that is believed");
                (x, node)
            })
            .collect();
        heirs.sort_by_key(|(_, node)| node.cost);
        if heirs.len() > self.width {
            self.dropped += heirs.len() - self.width;
            // The first `width` stay; the raw hypothesis, which believes
            // what was observed, takes the last place if it has none.
            let raw = heirs.iter().position(|(x, _)| *x == self.observed).expect("the raw hypothesis");
            if raw >= self.width {
                let raw = heirs.remove(raw);
                heirs.truncate(self.width - 1);
                heirs.push(raw);
            } else {
                heirs.truncate(self.width);
            }
        }
        self.hypotheses = heirs;
    }
}

/// Runs [`Tolerant`] next to the definition over `y` and compares them
/// after every symbol: the guess, and every hypothesis, in order. Returns
/// the definition at the end and the number of mistakes of the vote.
fn compare<P: Predictor + Clone, F: Fn() -> P>(
    new: F,
    rules: Rules,
    width: usize,
    y: &[Symbol],
) -> (Reference<F>, u64) {
    let mut tolerant = Tolerant::with_parameters(new(), width, rules.penalty, rules.patience, rules.cap);
    let mut reference = Reference::new(new, rules, width);
    let mut mistakes = 0;
    for (t, &symbol) in y.iter().enumerate() {
        assert_eq!(tolerant.predict(), reference.guess(), "the guess for position {t} of {y:?}, {rules:?}");
        mistakes += u64::from(tolerant.predict() != Some(symbol));
        tolerant.update(symbol);
        reference.update(symbol);
        assert_eq!(tolerant.beliefs(), reference.beliefs(), "after position {t} of {y:?}, {rules:?}, width {width}");
        assert_eq!(tolerant.own_mistakes(), mistakes);
        assert_eq!(tolerant.rounds(), t as u64 + 1);
    }
    assert_eq!(tolerant.predict(), reference.guess());
    (reference, mistakes)
}

/// `(2^(b+2) + 5)^m`: the numerator of `((1 + β*) / 2)^m`, whose
/// denominator is `2^((b+3) m)`.
fn shrink(penalty: u32, m: u64) -> Nat {
    let factor = Nat::from_u64((1 << (penalty + 2)) + 5);
    (0..m).fold(Nat::from_u64(1), |product, _| product.mul(&factor))
}

/// The theorems of the module, for a vote from which nothing was dropped.
fn check_the_theorems<P: Predictor, F: Fn() -> P>(reference: &Reference<F>, mistakes: u64) {
    let rules = reference.rules;
    let y = &reference.observed;
    let penalty = u64::from(rules.penalty);
    assert_eq!(reference.dropped, 0);
    for (x, node) in &reference.hypotheses {
        // Theorem 1: the disagreements are the mistakes of the base on what
        // is believed plus the positions where that is not what was seen.
        let on_believed = strpred::run(&mut (reference.new)(), x.iter().copied()).mistakes;
        let distance = x.iter().zip(y).filter(|(a, b)| a != b).count() as u64;
        assert_eq!(node.disagreements, on_believed + distance, "{x:?} for {y:?}");
        assert_eq!(node.trusts, distance);
        let choices = node.trusts + node.learns;
        assert!(choices <= node.disagreements);
        assert!(node.cost >= penalty * node.disagreements);
        let extra = (node.cost - penalty * node.disagreements) as f64;
        assert!(extra <= (u64::from(rules.cap) * choices) as f64);
        assert!(extra <= 1.5 * choices as f64 + (choices as f64 + 1.0).log2() + 1e-9, "{x:?} for {y:?}: {extra}");
        // Theorem 2 and Corollary 2, for this hypothesis.
        assert!(mistakes as f64 <= noise::cost_bound(rules.penalty, node.cost) + 1e-9);
        let bound = noise::noise_bound(rules.penalty, node.disagreements);
        assert!(noise::cost_bound(rules.penalty, node.cost) <= bound + 1e-9);
    }
    // The proof of Theorem 2: the total weight is at most
    // ((1 + β*) / 2)^M, as an inequality between integers.
    let (top, total) = reference.total();
    let left = total.shl(((rules.penalty + 3) as u64 * mistakes) as u32);
    let right = shrink(rules.penalty, mistakes).shl(top as u32);
    assert!(left <= right, "the total weight after {mistakes} mistakes on {y:?}, {rules:?}");
    // Corollary 1: the raw hypothesis believes what was seen.
    let raw: Vec<&Node> = reference.hypotheses.iter().filter(|(x, _)| x == y).map(|(_, node)| node).collect();
    assert_eq!(raw.len(), 1);
    let alone = strpred::run(&mut (reference.new)(), y.iter().copied()).mistakes;
    assert_eq!((raw[0].disagreements, raw[0].trusts), (alone, 0));
    assert!(raw[0].cost <= penalty * alone + 2);
    assert!(mistakes as f64 <= noise::base_bound(rules.penalty, alone) + 1e-9);
}

/// Every word of the given length over `sigma` symbols.
fn words(sigma: u32, length: usize) -> impl Iterator<Item = Vec<Symbol>> {
    let count = u64::from(sigma).pow(length as u32);
    (0..count).map(move |mut code| {
        (0..length)
            .map(|_| {
                let digit = (code % u64::from(sigma)) as Symbol;
                code /= u64::from(sigma);
                digit
            })
            .collect()
    })
}

/// The rules of the exhaustive tests.
const RULES: [Rules; 5] = [
    Rules { penalty: 2, patience: 0, cap: 3 },
    Rules { penalty: 2, patience: 1, cap: 2 },
    Rules { penalty: 1, patience: 2, cap: 3 },
    Rules { penalty: 3, patience: 1, cap: 4 },
    Rules { penalty: 2, patience: 3, cap: 3 },
];

/// A belief as something that can be sorted.
fn key(belief: &Belief) -> (u64, u64, u64, u64, bool, Option<Symbol>) {
    (belief.cost, belief.disagreements, belief.trusts, belief.learns, belief.settled, belief.guess)
}

/// With nothing dropped, the hypotheses are the admissible sequences: of
/// all the sequences of the length of `y` over its alphabet, those that
/// the definition accepts.
fn check_the_set<P: Predictor + Clone>(new: impl Fn() -> P, sigma: u32, y: &[Symbol], rules: Rules) -> usize {
    let mut expected: Vec<_> =
        words(sigma, y.len()).filter_map(|x| replay(&new, &x, y, rules)).map(|node| key(&node.belief(rules))).collect();
    expected.sort();
    let mut tolerant = Tolerant::with_parameters(new(), usize::MAX, rules.penalty, rules.patience, rules.cap);
    strpred::run(&mut tolerant, y.iter().copied());
    let mut found: Vec<_> = tolerant.beliefs().iter().map(key).collect();
    found.sort();
    assert_eq!(found, expected, "{y:?}, {rules:?}");
    found.len()
}

#[test]
fn the_hypotheses_are_the_admissible_sequences() {
    let mut hypotheses = 0;
    for (sigma, length) in [(2u32, 11usize), (3, 7)] {
        for rules in RULES {
            for y in words(sigma, length) {
                hypotheses += check_the_set(Last::default, sigma, &y, rules);
                hypotheses += check_the_set(|| Follower::new(1), sigma, &y, rules);
                hypotheses += check_the_set(|| Follower::new(2), sigma, &y, rules);
            }
        }
    }
    // In 63 525 runs: six or seven at the end of each, on average.
    assert_eq!(hypotheses, 413_113);
}

#[test]
fn every_short_sequence_with_nothing_dropped() {
    let mut most = 0;
    for (sigma, length) in [(2u32, 14usize), (3, 8)] {
        for rules in RULES {
            for y in words(sigma, length) {
                let (reference, mistakes) = compare(Last::default, rules, usize::MAX, &y);
                check_the_theorems(&reference, mistakes);
                most = most.max(reference.hypotheses.len());
                let (reference, mistakes) = compare(|| Follower::new(1), rules, usize::MAX, &y);
                check_the_theorems(&reference, mistakes);
                let (reference, mistakes) = compare(|| Follower::new(2), rules, usize::MAX, &y);
                check_the_theorems(&reference, mistakes);
            }
        }
    }
    // Many hypotheses lived side by side.
    assert_eq!(most, 610);
}

#[test]
fn every_short_sequence_with_a_width() {
    let mut dropped = 0;
    for (sigma, length) in [(2u32, 14usize), (3, 8)] {
        for (width, rules) in [(1, RULES[0]), (2, RULES[0]), (3, RULES[1]), (4, RULES[2]), (5, RULES[0])] {
            for y in words(sigma, length) {
                dropped += compare(Last::default, rules, width, &y).0.dropped;
                dropped += compare(|| Follower::new(1), rules, width, &y).0.dropped;
            }
        }
    }
    assert!(dropped > 50_000, "{dropped}");
}

/// A sequence with structure and a few symbols changed.
fn noisy(rng: &mut SplitMix64, sigma: u32, n: usize) -> Vec<Symbol> {
    let period = 1 + rng.below(6) as usize;
    let pattern: Vec<Symbol> = (0..period).map(|_| rng.below(u64::from(sigma)) as Symbol).collect();
    let clean = seq::periodic(&pattern, n);
    let rate = [0.0, 0.03, 0.1, 0.3][rng.below(4) as usize];
    seq::with_noise(&clean, sigma, rate, rng.next_u64())
}

#[test]
fn with_a_width_it_drops_what_the_definition_drops() {
    let mut rng = SplitMix64::new(2026);
    let mut dropped = [0usize; 4];
    for trial in 0..160 {
        let sigma = 2 + (trial % 3) as u32;
        let y = noisy(&mut rng, sigma, 80);
        let rules =
            Rules { penalty: 1 + rng.below(3) as u32, patience: rng.below(5) as u32, cap: 2 + rng.below(3) as u32 };
        let width = [1usize, 2, 3, 5, 8, 13][rng.below(6) as usize];
        dropped[trial % 4] += match trial % 4 {
            0 => compare(Last::default, rules, width, &y).0.dropped,
            1 => compare(|| Follower::new(2), rules, width, &y).0.dropped,
            2 => compare(RlbwtLzp::new, rules, width, &y).0.dropped,
            _ => compare(|| BerlekampMassey::with_cap(5, 3), rules, width, &y).0.dropped,
        };
    }
    // Every base had hypotheses dropped.
    assert!(dropped.iter().all(|&count| count > 1000), "{dropped:?}");
}

/// The invariants of a run with a width, in every round: the order, the
/// one raw hypothesis and what it has paid, and the bounds that hold
/// whatever was dropped. Returns the number of mistakes.
fn check_a_long_run<P: Predictor + Clone>(new: impl Fn() -> P, width: usize, penalty: u32, y: &[Symbol]) -> u64 {
    let mut tolerant = Tolerant::with_parameters(new(), width, penalty, 8, 3);
    let mut base = new();
    let mut alone = 0u64;
    // ((1 + β*) / 2)^M as (2^(b+2) + 5)^M over 2^((b+3) M).
    let factor = Nat::from_u64((1 << (penalty + 2)) + 5);
    let mut power = Nat::from_u64(1);
    for &symbol in y {
        alone += u64::from(base.predict() != Some(symbol));
        base.update(symbol);
        if tolerant.predict() != Some(symbol) {
            power = power.mul(&factor);
        }
        tolerant.update(symbol);
        let beliefs = tolerant.beliefs();
        assert!(!beliefs.is_empty() && beliefs.len() <= width);
        assert!(beliefs.windows(2).all(|pair| pair[0].cost <= pair[1].cost));
        assert_eq!(beliefs.iter().filter(|belief| belief.is_raw()).count(), 1);
        let raw = tolerant.raw();
        // The raw hypothesis is the base alone.
        assert_eq!(raw.disagreements, alone);
        assert_eq!(raw.guess, base.predict());
        assert!(raw.cost <= u64::from(penalty) * alone + 2);
        assert_eq!(tolerant.best(), beliefs[0].cost);
        // Theorem 2, for every hypothesis that is left, and Corollary 1.
        let mistakes = tolerant.own_mistakes();
        assert!(mistakes as f64 <= tolerant.certificate() + 1e-9);
        assert!(tolerant.certificate() <= noise::cost_bound(penalty, raw.cost) + 1e-9);
        assert!(mistakes as f64 <= noise::base_bound(penalty, alone) + 1e-9);
        // The same in integers, for the total weight that is left.
        let top = beliefs[beliefs.len() - 1].cost;
        let total =
            beliefs.iter().fold(Nat::zero(), |sum, belief| sum.add(&Nat::power_of_two((top - belief.cost) as u32)));
        assert!(total.shl(((penalty + 3) as u64 * mistakes) as u32) <= power.shl(top as u32));
        for belief in &beliefs {
            assert!(belief.trusts + belief.learns <= belief.disagreements);
            assert!(belief.cost >= u64::from(penalty) * belief.disagreements);
            assert!(belief.cost <= u64::from(penalty + 3) * belief.disagreements);
        }
    }
    tolerant.own_mistakes()
}

/// The output of the register `x^8 + x^4 + x^3 + x^2 + 1`, of period 255.
fn register(n: usize) -> Vec<Symbol> {
    seq::linear_recurrence(&[0, 0, 0, 1, 1, 1, 0, 1], &[1, 0, 0, 0, 0, 0, 0, 0], 2, n)
}

#[test]
fn the_bounds_hold_whatever_is_dropped() {
    let n = 6000;
    let clean = [
        seq::take(seq::thue_morse, n),
        seq::fibonacci_word(n),
        seq::periodic(&[0, 1, 1, 0, 1, 1, 0], n),
        seq::random(2, 5, n),
    ];
    for (i, x) in clean.iter().enumerate() {
        for (rate, width, penalty) in [(0.0, 4, 2), (0.01, 16, 2), (0.05, 3, 1), (0.2, 8, 3)] {
            let y = seq::with_noise(x, 2, rate, 11 + i as u64);
            check_a_long_run(RlbwtLzp::new, width, penalty, &y);
        }
    }
    for rate in [0.0, 0.01, 0.05] {
        let y = seq::with_noise(&register(n), 2, rate, 3);
        check_a_long_run(|| BerlekampMassey::with_cap(2, 32), 16, 2, &y);
    }
    // ACP with the powers of two up to 64, on a sequence that it learns and
    // on one that it does not.
    let steps: Vec<Steps> = (0..7).flat_map(|i| (i..7).map(move |j| Steps::new(1 << i, 1 << j))).collect();
    for x in [seq::take(seq::rudin_shapiro, n), seq::random(2, 5, n)] {
        for (rate, width, penalty) in [(0.0, 4, 2), (0.01, 16, 2), (0.05, 3, 1)] {
            let y = seq::with_noise(&x[..n / 3], 2, rate, 12);
            check_a_long_run(|| Acp::with_steps(&steps), width, penalty, &y);
        }
    }
}

#[test]
fn noise_on_a_simple_sequence() {
    // Corollary 2. A periodic sequence, and changed symbols that each
    // follow `patience` right guesses of the base and are guessed right
    // themselves: the hypothesis that believes the sequence without its
    // noise is there, has disagreed m + k times, and bounds the vote.
    let mut rng = SplitMix64::new(77);
    let rules = Rules { penalty: 2, patience: 3, cap: 3 };
    let mut checked = 0;
    for _ in 0..60 {
        let sigma = 2 + rng.below(2) as u32;
        let period = 2 + rng.below(4) as usize;
        let pattern: Vec<Symbol> = (0..period).map(|_| rng.below(u64::from(sigma)) as Symbol).collect();
        let x = seq::periodic(&pattern, 40);
        // The rounds in which the base, fed with x, is settled and right.
        let mut base = Follower::new(2);
        let mut run = 0u32;
        let mut eligible = Vec::new();
        let mut m = 0u64;
        for (t, &symbol) in x.iter().enumerate() {
            let right = base.predict() == Some(symbol);
            if right && run >= rules.patience {
                eligible.push(t);
            }
            run = if right { run + 1 } else { 0 };
            m += u64::from(!right);
            base.update(symbol);
        }
        // Up to three of them, changed.
        let mut y = x.clone();
        let mut k = 0u64;
        for _ in 0..3 {
            if eligible.is_empty() {
                break;
            }
            let t = eligible[rng.below(eligible.len() as u64) as usize];
            if y[t] == x[t] {
                y[t] = (x[t] + 1 + rng.below(u64::from(sigma) - 1) as Symbol) % sigma;
                k += 1;
            }
        }
        if k == 0 {
            continue;
        }
        // x is admissible for y, with m + k disagreements.
        let clean = replay(&|| Follower::new(2), &x, &y, rules).expect("an admissible sequence");
        assert_eq!((clean.disagreements, clean.trusts), (m + k, k));
        // Nothing dropped: the hypothesis is among those of the vote.
        let mut tolerant =
            Tolerant::with_parameters(Follower::new(2), usize::MAX, rules.penalty, rules.patience, rules.cap);
        let stats = strpred::run(&mut tolerant, y.iter().copied());
        assert!(tolerant.beliefs().contains(&clean.belief(rules)), "{x:?} is not believed for {y:?}");
        assert!(stats.mistakes as f64 <= noise::cost_bound(rules.penalty, clean.cost));
        assert!(stats.mistakes as f64 <= noise::noise_bound(rules.penalty, m + k));
        checked += 1;
    }
    assert!(checked >= 30, "{checked}");
}

#[test]
fn a_choice_that_is_made_most_of_the_time_is_free() {
    // The remark after Theorem 1: two and a half times as often.
    for cap in [2, 3, 8] {
        for often in 0..300u64 {
            for seldom in 0..300u64 {
                if 2 * (often + 1) >= 5 * (seldom + 1) {
                    assert_eq!(noise::choice_bits(often, seldom, cap).0, 0, "{often} {seldom}");
                    assert_eq!(noise::choice_bits(seldom, often, cap).1, 0, "{often} {seldom}");
                    assert!(noise::choice_bits(often, seldom, cap).1 >= 2);
                }
            }
        }
    }
    // The raw hypothesis: one bit twice, then nothing (Corollary 1).
    assert_eq!([0, 1, 2, 3, 50].map(|learns| noise::choice_bits(0, learns, 3).1), [1, 1, 0, 0, 0]);
}

#[test]
fn what_it_is_for() {
    // One symbol in fifty changed.
    let n = 8000;
    let clean = seq::take(seq::thue_morse, n);
    let y = seq::with_noise(&clean, 2, 0.02, 4);
    let changed = clean.iter().zip(&y).filter(|(a, b)| a != b).count() as u64;
    let on_clean = strpred::run(&mut RlbwtLzp::new(), clean.iter().copied()).mistakes;
    let alone = strpred::run(&mut RlbwtLzp::new(), y.iter().copied()).mistakes;
    let tolerant = check_a_long_run(RlbwtLzp::new, 16, 2, &y);
    println!("Thue-Morse: {changed} changed, LZP {on_clean} without them and {alone} with, tolerant {tolerant}");
    assert!(changed <= tolerant);
    // Less than half of what LZP pays alone, and less than twice what the
    // changed symbols and the mistakes on the clean sequence add up to.
    assert!(2 * tolerant < alone, "{tolerant} against {alone}");
    assert!(tolerant < 2 * (changed + on_clean), "{tolerant} for {changed} + {on_clean}");

    // With a cap, Berlekamp-Massey starts again after a wrong symbol, and
    // pays ten mistakes for each. Its tolerant version pays one for each,
    // and some sixty at the start: with this noise the first changed symbol
    // comes six symbols after the register is found, before any hypothesis
    // is settled, and the register has to be found a second time.
    let y = seq::with_noise(&register(n), 2, 0.02, 4);
    let changed = register(n).iter().zip(&y).filter(|(a, b)| a != b).count() as u64;
    let alone = strpred::run(&mut BerlekampMassey::with_cap(2, 32), y.iter().copied()).mistakes;
    let tolerant = check_a_long_run(|| BerlekampMassey::with_cap(2, 32), 16, 2, &y);
    println!("register: {changed} changed, Berlekamp-Massey {alone}, tolerant {tolerant}");
    assert!(alone > 10 * changed, "{alone}");
    assert!(changed <= tolerant && tolerant < changed + 80, "{tolerant} for {changed}");
}

#[test]
fn without_noise_little_is_lost() {
    // Corollary 1 allows 3.3 times the mistakes of the base. On sequences
    // without noise the vote stays within a few of them.
    let n = 6000;
    for x in [
        seq::take(seq::thue_morse, n),
        seq::fibonacci_word(n),
        seq::periodic(&[0, 1, 1, 0, 1, 1, 0], n),
        seq::take(seq::rudin_shapiro, n),
        seq::random(2, 5, n),
    ] {
        let alone = strpred::run(&mut RlbwtLzp::new(), x.iter().copied()).mistakes;
        let tolerant = check_a_long_run(RlbwtLzp::new, 16, 2, &x);
        println!("without noise: LZP {alone}, tolerant {tolerant}");
        assert!(tolerant <= alone + alone / 10 + 5, "{tolerant} against {alone}");
    }
}

#[test]
fn in_a_vote_it_is_an_expert_like_any_other() {
    let n = 5000;
    let vote = || {
        WeightedMajority::new()
            .with(Tolerant::new(RlbwtLzp::new()))
            .with(Tolerant::new(BerlekampMassey::with_cap(2, 32)))
    };
    for (x, expert) in [(seq::take(seq::thue_morse, n), 0), (register(n), 1)] {
        let y = seq::with_noise(&x, 2, 0.01, 9);
        let mut vote = vote();
        let alone = [
            strpred::run(&mut Tolerant::new(RlbwtLzp::new()), y.iter().copied()).mistakes,
            strpred::run(&mut Tolerant::new(BerlekampMassey::with_cap(2, 32)), y.iter().copied()).mistakes,
        ];
        let stats = strpred::run(&mut vote, y.iter().copied());
        println!("in a vote: experts {alone:?}, vote {}", stats.mistakes);
        // Inside the vote an expert errs as it does alone.
        assert_eq!([vote.mistakes(0), vote.mistakes(1)], alone);
        // The vote follows the expert whose kind of sequence it is.
        assert!(alone[expert] < alone[1 - expert] / 2, "{alone:?}");
        assert!(stats.mistakes <= wm::pair_mistake_bound(alone[expert]));
        assert!(stats.mistakes <= alone[expert] + 30, "{} against {alone:?}", stats.mistakes);
    }
}

#[test]
fn a_copy_goes_its_own_way() {
    let y = seq::with_noise(&seq::take(seq::thue_morse, 600), 2, 0.05, 1);
    let mut original = Tolerant::with_width(RlbwtLzp::new(), 6);
    for &symbol in &y[..300] {
        original.update(symbol);
    }
    let before = original.beliefs();
    assert_eq!((original.width(), before.len()), (6, 6));
    // The copy reads something else; the original does not notice.
    let mut copy = original.clone();
    for t in 0..200 {
        copy.update((t % 3 == 0) as Symbol);
    }
    assert_eq!(original.beliefs(), before);
    let mut fresh = Tolerant::with_width(RlbwtLzp::new(), 6);
    for &symbol in &y[..300] {
        fresh.update(symbol);
    }
    for &symbol in &y[300..] {
        assert_eq!(original.predict(), fresh.predict());
        original.update(symbol);
        fresh.update(symbol);
    }
    assert_eq!(original.beliefs(), fresh.beliefs());
    assert_ne!(copy.beliefs(), original.beliefs());
}
