//! The Weighted Majority vote (Littlestone and Warmuth 1994).
//!
//! # The predictor
//!
//! Every predictor of this crate is good on its own kind of sequence: the
//! Lempel-Ziv predictors on few LZ77 phrases, TP and P³ on small automata
//! over the digits of the position. **WM** runs several predictors -- the
//! *experts* -- side by side on the same sequence and predicts by a vote in
//! which an expert that has been wrong `m` times so far has the weight
//! `β^m`, for a fixed `0 < β < 1`. The symbol with the largest total weight
//! wins. Then the true symbol is revealed to every expert, and the weight of
//! each expert that did not vote for it is multiplied by `β`.
//!
//! This is the Weighted Majority algorithm of Littlestone and Warmuth (*The
//! weighted majority algorithm*, Inf. Comput. 108, 1994), which Kosoy 2026c,
//! §D.2 compares the vote inside P³ with. Two things are spelled out here
//! that the original, which is about two symbols, does not need: with more
//! symbols the vote is a plurality, and an expert may abstain. As everywhere
//! in the papers, an abstention is charged like a wrong vote.
//!
//! # The guarantees
//!
//! **For any number of experts.** If WM over `N` experts makes `M` mistakes
//! on a sequence on which one of the experts makes `m`, then
//!
//! ```text
//! M <= (log N + m log(1/β)) / log(2 / (1 + β)),
//! ```
//!
//! which is `2.41 (m + log2 N)` for `β = 1/2`. *Proof.* Let `W` be the total
//! weight before a round. If the prediction is wrong, the predicted symbol
//! received at least as much weight as the true one, from other experts, so
//! the experts that voted for the true symbol hold at most `W / 2`. They
//! keep their weight and all the others are multiplied by `β`: the total
//! weight after the round is at most `W (1 + β) / 2`. It never increases, so
//! after `M` mistakes it is at most `N ((1 + β) / 2)^M`, and it is at least
//! the weight `β^m` of the one expert. ∎
//!
//! **For two experts.** `M <= 2 m + 1`, for every `β` and every way of
//! breaking ties. *Proof.* With two experts the vote follows the one with
//! fewer mistakes so far, the leader, and only ties between the two counts
//! are left to the tie-breaking rule. Let `m` be the smaller count. A wrong
//! prediction while the counts differ means that the leader voted wrongly
//! or abstained, so `m` grows. A wrong prediction at a tie either has both
//! experts wrong, and `m` grows, or one of them, and then the counts differ
//! by one; they can only become equal again in a round in which the leader
//! alone is wrong, which makes `m` grow. So the wrong predictions that leave
//! `m` unchanged are separated by rounds in which `m` grows: there are at
//! most `m + 1` of them, and at most `m` wrong predictions of the other
//! kind. ∎
//!
//! Together with the theorems of the experts: the vote over LZP and P³ makes
//! at most `2 min(z (log2 n + 1), B) + 1` mistakes on a sequence of length
//! `n` with `z` LZ77 phrases on which P³ is guaranteed at most `B` mistakes
//! -- it is as good as the better of the two on every sequence, up to the
//! factor 2. See [`mistake_bound`] and [`pair_mistake_bound`].
//!
//! # The implementation
//!
//! * `β = 2^(-b)` for an integer `b >= 1` (by default `β = 1/2`). A weight is
//!   then a power of two and is stored as its exponent, the mass behind a
//!   symbol is a sum of a few powers of two, kept as the list of its binary
//!   digits ([`Dyadic`]), and the comparison of two masses is exact however
//!   far apart the weights are. No rounding can decide a vote.
//! * Ties between symbols go to the smallest symbol, as in the other
//!   predictors of the crate.
//! * The experts are asked for their next vote once, right after an update,
//!   and [`WeightedMajority::predict`] returns the stored outcome.

use std::cmp::Ordering;
use std::fmt;

use crate::{Predictor, Symbol};

/// A predictor that can take part in a vote: any [`Predictor`] that can be
/// cloned and printed. This is implemented automatically.
pub trait Expert: Predictor + fmt::Debug {
    /// A copy of the expert in its current state.
    fn boxed_clone(&self) -> Box<dyn Expert>;
}

impl<P: Predictor + Clone + fmt::Debug + 'static> Expert for P {
    fn boxed_clone(&self) -> Box<dyn Expert> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn Expert> {
    fn clone(&self) -> Self {
        (**self).boxed_clone()
    }
}

/// A finite sum of powers of two `Σ 2^(-e)`, with integer exponents `e` of
/// either sign, in binary: the increasing list of the exponents of its
/// nonzero digits. Two such numbers are compared exactly.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dyadic {
    /// The exponents `e` of the digits, strictly increasing: the largest
    /// term `2^(-e)` comes first.
    exponents: Vec<i128>,
}

impl Dyadic {
    /// The sum of `2^(-e)` over the given exponents, which may repeat.
    pub fn sum(mut exponents: Vec<i128>) -> Self {
        // Binary addition, from the smallest terms (the largest exponents)
        // up: an even number of equal terms carries into the next digit.
        exponents.sort_unstable_by(|a, b| b.cmp(a));
        let mut terms = exponents.into_iter().peekable();
        let mut digits = Vec::new();
        // `count` terms `2^(-e)` carried over from the digit below.
        let mut carry: Option<(i128, u64)> = None;
        loop {
            // The carry sits one digit above the last terms read, and no
            // remaining term is above it.
            let (e, mut count) = match carry.take() {
                Some(carried) => carried,
                None => match terms.peek() {
                    Some(&e) => (e, 0),
                    None => break,
                },
            };
            while terms.peek() == Some(&e) {
                terms.next();
                count += 1;
            }
            if count % 2 == 1 {
                digits.push(e);
            }
            if count >= 2 {
                carry = Some((e - 1, count / 2));
            }
        }
        digits.reverse();
        Dyadic { exponents: digits }
    }

    /// The exponents `e` of the binary digits, strictly increasing: the
    /// number is the sum of `2^(-e)` over them.
    pub fn exponents(&self) -> &[i128] {
        &self.exponents
    }

    /// Whether the number is zero (the empty sum).
    pub fn is_zero(&self) -> bool {
        self.exponents.is_empty()
    }

    /// The nearest floating-point number, for display.
    pub fn to_f64(&self) -> f64 {
        self.exponents.iter().rev().map(|&e| 0.5f64.powi(e.clamp(-2000, 2000) as i32)).sum()
    }
}

impl Ord for Dyadic {
    fn cmp(&self, other: &Self) -> Ordering {
        // Like decimals: the first digit that is not shared decides, and it
        // belongs to the larger number if its exponent is the smaller one;
        // if one number is a prefix of the other, the longer one is larger.
        for (a, b) in self.exponents.iter().zip(&other.exponents) {
            if a != b {
                return b.cmp(a);
            }
        }
        self.exponents.len().cmp(&other.exponents.len())
    }
}

impl PartialOrd for Dyadic {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// What a prediction of [`WeightedMajority`] is based on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ballot {
    /// The vote of each expert; `None` is an abstention.
    pub votes: Vec<Option<Symbol>>,
    /// The number of mistakes of each expert so far: its weight is
    /// `β^mistakes`.
    pub mistakes: Vec<u64>,
    /// The total weight behind each symbol that received a vote, sorted by
    /// symbol.
    pub masses: Vec<(Symbol, Dyadic)>,
    /// The symbol with the largest mass, the smallest one in case of a tie;
    /// `None` if every expert abstained.
    pub winner: Option<Symbol>,
}

/// The Weighted Majority vote over a set of predictors.
///
/// See the [module documentation](self).
///
/// ```
/// use strpred::lzp::RlbwtLzp;
/// use strpred::p3::P3;
/// use strpred::wm::WeightedMajority;
/// use strpred::{Predictor, seq};
///
/// let mut vote = WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3]));
/// let stats = strpred::run(&mut vote, (0..10_000).map(seq::thue_morse));
/// // LZP alone makes 102 mistakes on these symbols and P³ alone 60.
/// assert_eq!((vote.mistakes(0), vote.mistakes(1)), (102, 60));
/// assert_eq!(stats.mistakes, 62);
/// ```
#[derive(Debug, Clone)]
pub struct WeightedMajority {
    /// The experts.
    experts: Vec<Box<dyn Expert>>,
    /// The number of mistakes of each expert so far.
    mistakes: Vec<u64>,
    /// The vote of each expert for the next round.
    votes: Vec<Option<Symbol>>,
    /// The outcome of the vote for the next round.
    winner: Option<Symbol>,
    /// `b`: the weights are multiplied by `β = 2^(-b)`.
    penalty_bits: u32,
    /// The number of symbols read.
    rounds: u64,
    /// The number of mistakes of the vote itself.
    own_mistakes: u64,
}

impl Default for WeightedMajority {
    fn default() -> Self {
        Self::new()
    }
}

impl WeightedMajority {
    /// A vote with `β = 1/2` and no expert yet; add them with
    /// [`with`](Self::with).
    pub fn new() -> Self {
        Self::with_penalty(1)
    }

    /// A vote with `β = 2^(-bits)` and no expert yet, `1 <= bits <= 64`.
    pub fn with_penalty(bits: u32) -> Self {
        assert!((1..=64).contains(&bits), "β = 2^(-bits) needs 1 <= bits <= 64");
        WeightedMajority {
            experts: Vec::new(),
            mistakes: Vec::new(),
            votes: Vec::new(),
            winner: None,
            penalty_bits: bits,
            rounds: 0,
            own_mistakes: 0,
        }
    }

    /// Adds an expert, with the weight 1. Experts join before the first
    /// symbol: they must have seen the same sequence as the vote.
    pub fn with<P: Predictor + Clone + fmt::Debug + 'static>(mut self, expert: P) -> Self {
        assert!(self.rounds == 0, "experts join before the first symbol");
        self.votes.push(expert.predict());
        self.mistakes.push(0);
        self.experts.push(Box::new(expert));
        self.winner = self.tally().1;
        self
    }

    /// The number of experts.
    pub fn len(&self) -> usize {
        self.experts.len()
    }

    /// Whether there is no expert (the vote then always abstains).
    pub fn is_empty(&self) -> bool {
        self.experts.is_empty()
    }

    /// `b`: the weight of an expert is multiplied by `β = 2^(-b)` at each
    /// of its mistakes.
    pub fn penalty_bits(&self) -> u32 {
        self.penalty_bits
    }

    /// The number of symbols read so far.
    pub fn rounds(&self) -> u64 {
        self.rounds
    }

    /// The `i`-th expert, in its current state.
    pub fn expert(&self, i: usize) -> &dyn Expert {
        &*self.experts[i]
    }

    /// The number of mistakes -- wrong votes and abstentions -- of the
    /// `i`-th expert so far. Its weight is `β` to this power.
    pub fn mistakes(&self, i: usize) -> u64 {
        self.mistakes[i]
    }

    /// The number of mistakes of the vote itself so far.
    pub fn own_mistakes(&self) -> u64 {
        self.own_mistakes
    }

    /// The smallest number of mistakes of an expert so far (0 without
    /// experts).
    pub fn best(&self) -> u64 {
        self.mistakes.iter().copied().min().unwrap_or(0)
    }

    /// Everything behind the current prediction.
    pub fn ballot(&self) -> Ballot {
        let (masses, winner) = self.tally();
        Ballot { votes: self.votes.clone(), mistakes: self.mistakes.clone(), masses, winner }
    }

    /// The mass behind each symbol that received a vote, by increasing
    /// symbol, and the winner.
    fn tally(&self) -> (Vec<(Symbol, Dyadic)>, Option<Symbol>) {
        // The weight of an expert with `m` mistakes is `2^(-b m)`.
        let mut cast: Vec<(Symbol, i128)> = self
            .votes
            .iter()
            .zip(&self.mistakes)
            .filter_map(|(&vote, &m)| vote.map(|symbol| (symbol, i128::from(self.penalty_bits) * i128::from(m))))
            .collect();
        cast.sort_unstable();
        let mut masses: Vec<(Symbol, Dyadic)> = Vec::new();
        for group in cast.chunk_by(|x, y| x.0 == y.0) {
            masses.push((group[0].0, Dyadic::sum(group.iter().map(|&(_, e)| e).collect())));
        }
        // The largest mass; the symbols come in increasing order, so the
        // smallest symbol wins a tie.
        let mut winner: Option<&(Symbol, Dyadic)> = None;
        for candidate in &masses {
            if winner.is_none_or(|w| candidate.1 > w.1) {
                winner = Some(candidate);
            }
        }
        let winner = winner.map(|w| w.0);
        (masses, winner)
    }
}

impl Predictor for WeightedMajority {
    fn predict(&self) -> Option<Symbol> {
        self.winner
    }

    fn update(&mut self, symbol: Symbol) {
        if self.winner != Some(symbol) {
            self.own_mistakes += 1;
        }
        // Whoever did not vote for the true symbol is charged; then every
        // expert sees it and is asked for its next vote.
        for ((expert, vote), mistakes) in self.experts.iter_mut().zip(&mut self.votes).zip(&mut self.mistakes) {
            if *vote != Some(symbol) {
                *mistakes += 1;
            }
            expert.update(symbol);
            *vote = expert.predict();
        }
        self.rounds += 1;
        self.winner = self.tally().1;
    }
}

/// The mistake bound of Littlestone and Warmuth for a vote with
/// `β = 2^(-penalty_bits)` over `experts` experts, the best of which makes
/// `best` mistakes: `(log N + m log(1/β)) / log(2 / (1 + β))`.
pub fn mistake_bound(experts: usize, penalty_bits: u32, best: u64) -> f64 {
    assert!(experts >= 1 && (1..=64).contains(&penalty_bits));
    let beta = 0.5f64.powi(penalty_bits as i32);
    ((experts as f64).log2() + f64::from(penalty_bits) * best as f64) / (2.0 / (1.0 + beta)).log2()
}

/// The mistake bound of a vote over two experts, the better of which makes
/// `best` mistakes: `2 m + 1`, for every `β`.
pub fn pair_mistake_bound(best: u64) -> u64 {
    2 * best + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Predicts a fixed symbol, or abstains.
    #[derive(Debug, Clone)]
    struct Fixed(Option<Symbol>);

    impl Predictor for Fixed {
        fn predict(&self) -> Option<Symbol> {
            self.0
        }
        fn update(&mut self, _: Symbol) {}
    }

    /// Predicts the last symbol seen.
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

    fn dyadic(exponents: &[i128]) -> Dyadic {
        Dyadic::sum(exponents.to_vec())
    }

    #[test]
    fn dyadic_sums_carry() {
        assert_eq!(dyadic(&[]).exponents(), &[] as &[i128]);
        assert!(dyadic(&[]).is_zero());
        assert_eq!(dyadic(&[3]).exponents(), &[3]);
        // 1/8 + 1/8 = 1/4.
        assert_eq!(dyadic(&[3, 3]).exponents(), &[2]);
        // 3/8 + 1/4 = 1/2 + 1/8.
        assert_eq!(dyadic(&[3, 2, 3, 3]).exponents(), &[1, 3]);
        // 1 + 1 = 2: exponents may become negative.
        assert_eq!(dyadic(&[0, 0]).exponents(), &[-1]);
        // 1/2 + 1/4 + 1/8 + 1/8 = 1: a carry that ripples to the top.
        assert_eq!(dyadic(&[1, 2, 3, 3]).exponents(), &[0]);
        // Seven equal terms: 7/16 = 1/4 + 1/8 + 1/16.
        assert_eq!(dyadic(&[4; 7]).exponents(), &[2, 3, 4]);
        // Far apart: nothing to carry, whatever the distance.
        let far = dyadic(&[1_000_000_000_000_000_000_000, 5, 1_000_000_000_000_000_000_000]);
        assert_eq!(far.exponents(), &[5, 999_999_999_999_999_999_999]);
        assert_eq!(dyadic(&[1, 3]).to_f64(), 0.625);
    }

    #[test]
    fn dyadic_numbers_are_ordered_by_value() {
        // Increasing values.
        let chain = [
            dyadic(&[]),
            dyadic(&[1_000_000]),
            dyadic(&[3]),
            dyadic(&[3, 1_000_000]),
            dyadic(&[3, 4]),
            dyadic(&[2]),
            dyadic(&[1, 9]),
            dyadic(&[1, 2]),
            dyadic(&[0]),
            dyadic(&[-1]),
            dyadic(&[-1, 0, 1]),
            dyadic(&[-2]),
        ];
        for (i, a) in chain.iter().enumerate() {
            for (j, b) in chain.iter().enumerate() {
                assert_eq!(a.cmp(b), i.cmp(&j), "{a:?} against {b:?}");
            }
        }
        // 1/2 = 1/4 + 1/4, and 1/2 + 1/2^40 beats two quarters.
        assert_eq!(dyadic(&[1]), dyadic(&[2, 2]));
        assert!(dyadic(&[1, 40]) > dyadic(&[2, 2]));
        assert!(dyadic(&[2, 3, 3]) == dyadic(&[1]));
    }

    #[test]
    fn the_vote_follows_the_weights() {
        // Three experts with fixed opinions on the sequence 1, 1, 1, ...
        let mut vote = WeightedMajority::new().with(Fixed(Some(0))).with(Fixed(Some(1))).with(Fixed(Some(0)));
        // 2 against 1: the majority is wrong once ...
        assert_eq!(vote.predict(), Some(0));
        vote.update(1);
        assert_eq!((vote.mistakes(0), vote.mistakes(1), vote.mistakes(2)), (1, 0, 1));
        // ... then 1/2 + 1/2 against 1 is a tie, which goes to the smallest
        // symbol ...
        let ballot = vote.ballot();
        assert_eq!(ballot.masses, vec![(0, dyadic(&[0])), (1, dyadic(&[0]))]);
        assert_eq!(vote.predict(), Some(0));
        vote.update(1);
        // ... and 1/4 + 1/4 against 1 is not.
        assert_eq!(vote.predict(), Some(1));
        vote.update(1);
        assert_eq!((vote.own_mistakes(), vote.best(), vote.rounds()), (2, 0, 3));
    }

    #[test]
    fn abstentions_are_charged_and_carry_no_vote() {
        let mut vote = WeightedMajority::new().with(Fixed(None)).with(Last::default());
        // Nobody votes: the vote abstains, and everybody is charged.
        assert_eq!(vote.predict(), None);
        assert_eq!(vote.ballot().masses, vec![]);
        vote.update(7);
        assert_eq!((vote.mistakes(0), vote.mistakes(1), vote.own_mistakes()), (1, 1, 1));
        // A single vote wins, whatever its weight.
        assert_eq!(vote.predict(), Some(7));
        vote.update(7);
        assert_eq!((vote.mistakes(0), vote.mistakes(1), vote.own_mistakes()), (2, 1, 1));
        // Without experts the vote abstains for ever.
        let mut empty = WeightedMajority::new();
        assert!(empty.is_empty());
        assert_eq!(empty.predict(), None);
        empty.update(3);
        assert_eq!((empty.predict(), empty.own_mistakes(), empty.best()), (None, 1, 0));
    }

    #[test]
    fn the_penalty_decides_three_way_votes() {
        // Mistakes 0, 1, 1: with β = 1/2 the two losers tie with the leader
        // (and the smallest symbol wins), with β = 1/4 they do not.
        for (bits, expected) in [(1, Some(0)), (2, Some(1)), (5, Some(1))] {
            let mut vote =
                WeightedMajority::with_penalty(bits).with(Last::default()).with(Fixed(Some(0))).with(Fixed(Some(0)));
            assert_eq!(vote.penalty_bits(), bits);
            vote.update(1);
            assert_eq!((vote.mistakes(0), vote.mistakes(1), vote.mistakes(2)), (1, 1, 1));
            vote.update(1);
            assert_eq!((vote.mistakes(0), vote.mistakes(1), vote.mistakes(2)), (1, 2, 2));
            // Now `Last` votes 1 with weight β, the others 0 with 2 β².
            assert_eq!(vote.predict(), expected, "β = 2^-{bits}");
        }
    }

    #[test]
    fn a_vote_is_an_expert() {
        let inner = WeightedMajority::new().with(Last::default()).with(Fixed(Some(2)));
        let mut outer = WeightedMajority::new().with(inner).with(Fixed(Some(5)));
        let mut copy = outer.clone();
        for &c in &[2, 2, 5, 5, 5, 2, 9, 9] {
            assert_eq!(outer.predict(), copy.predict());
            outer.update(c);
            copy.update(c);
        }
        assert_eq!(outer.len(), 2);
        assert_eq!(format!("{:?}", outer.expert(1)), "Fixed(Some(5))");
        // A copy taken in the middle of a run goes on like the original.
        let mut fork = outer.clone();
        outer.update(4);
        fork.update(4);
        assert_eq!(outer.ballot(), fork.ballot());
    }

    #[test]
    fn the_bounds() {
        // β = 1/2: (log2 N + m) / log2(4/3).
        let c = 1.0 / (4.0f64 / 3.0).log2();
        assert!((mistake_bound(1, 1, 0) - 0.0).abs() < 1e-12);
        assert!((mistake_bound(2, 1, 0) - c).abs() < 1e-12);
        assert!((mistake_bound(8, 1, 10) - 13.0 * c).abs() < 1e-12);
        assert!((c - 2.409_420_839_653_209).abs() < 1e-12);
        // β = 1/4: (log2 N + 2 m) / log2(8/5).
        assert!((mistake_bound(4, 2, 7) - 16.0 / 1.6f64.log2()).abs() < 1e-12);
        assert_eq!(pair_mistake_bound(0), 1);
        assert_eq!(pair_mistake_bound(70), 141);
    }
}
