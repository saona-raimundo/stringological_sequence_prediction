//! Noise: a vote over what the sequence might have been.
//!
//! # The problem
//!
//! Every guarantee of the papers bounds the mistakes of a predictor by a
//! complexity of the sequence *as it is*. A few wrong symbols -- noise --
//! leave almost nothing of that: a Thue-Morse sequence in which one symbol
//! in a hundred has been changed has many more LZ77 phrases than the
//! original, is not computed by any small automaton, and obeys no short
//! linear recurrence. LZP pays several mistakes for every changed symbol,
//! because the symbol breaks the match it was following; Berlekamp-Massey,
//! after a changed symbol at position `t`, needs a register that is longer
//! than `t`, and has found it only when the sequence is twice as long.
//!
//! What one would like is a bound in terms of the sequence *before* the
//! noise. If `y` is what is observed and `x` is a simple sequence that
//! differs from it in `k` places, no predictor can promise fewer than `k`
//! mistakes -- nothing announces a changed symbol -- so the best one can
//! hope for is of the kind `C (m + k)`, where `m` is what a predictor that
//! is good on simple sequences pays on `x`, and `C` is a constant.
//!
//! # The predictor
//!
//! [`Tolerant`] wraps any predictor `A` of this crate, the *base*. It runs
//! several copies of `A`, the *hypotheses*. A hypothesis does not have to
//! believe what it is shown: each one feeds its copy of `A` with its own
//! *believed sequence* `x̂`, which starts empty, and has a *cost* in bits,
//! which starts at 0; its weight is `2^(-cost)`. In every round:
//!
//! * each hypothesis asks its copy of `A` for a guess, and the guess of
//!   [`Tolerant`] is the outcome of the weighted vote among them;
//! * the symbol `y_t` is observed. A hypothesis whose guess was `y_t`
//!   *agrees*, and believes it, at no cost. Any other one *disagrees*, and
//!   pays `b` bits (`β = 2^(-b)`; `b = 2` unless asked otherwise);
//! * a hypothesis that disagrees normally *learns*: it believes `y_t`, as
//!   `A` alone would. But if it is *settled* -- its copy of `A` has guessed
//!   what the hypothesis believed in each of the last `patience` rounds --
//!   it has a *choice*, and splits in two: one hypothesis that learns, and
//!   one that *trusts* its guess `g` and believes `g`: the observation was
//!   noise;
//! * a choice costs some more bits, by the *record* of the hypothesis: the
//!   number `T` of times it has trusted so far, and the number `L` of times
//!   it has learned when it had the choice. By Laplace's rule of succession
//!   the next choice is to trust with probability `(T + 1) / (T + L + 2)`,
//!   and a choice of probability `q` costs `log2(1/q)` bits, rounded to the
//!   nearest whole number and at most `cap` ([`choice_bits`]). A hypothesis
//!   that has always learned thus pays nothing to learn again and `cap`
//!   bits to trust; one that has seen much noise, the opposite;
//! * only the `width` hypotheses of least cost are kept, and always the one
//!   that has never trusted, the *raw* one, whose believed sequence is `y`
//!   itself.
//!
//! This is the construction by which Ben-David, Pál and Shalev-Shwartz
//! (*Agnostic online learning*, COLT 2009) turn a learner with a mistake
//! bound into one that tolerates noise -- a Weighted Majority vote
//! ([`crate::wm`]) over the runs of the learner that are corrected at
//! chosen rounds -- with three changes: the runs are created when they
//! first differ, the children sharing the weight of their parent; the
//! shares are not equal; and all but a few runs are dropped.
//!
//! # The guarantees
//!
//! Write `M_A(u)` for the number of mistakes of `A` on a sequence `u`,
//! abstentions included, and `d(u, v)` for the number of positions at which
//! two sequences of the same length differ. Let
//!
//! ```text
//! β* = (5/4) 2^(-b),        λ = log2( 2 / (1 + β*) ),
//! ```
//!
//! so that `λ = 0.608` for `b = 2`.
//!
//! **Theorem 1 (what a hypothesis has paid).** A hypothesis that believes
//! `x̂` has disagreed `D = M_A(x̂) + d(x̂, y)` times. If `n <= D` of these
//! were choices, its cost is at least `b D` and at most
//! `b D + min( cap n, 3n/2 + log2(n + 1) )`.
//!
//! *Proof.* Its copy of `A` has been fed `x̂`, so its guesses are those of
//! `A` on `x̂`. In a round in which it disagrees, either it learns, and
//! then `x̂_t = y_t` is not the guess of `A`: a mistake of `A` on `x̂`, at
//! a position where `x̂` and `y` agree; or it trusts, and then `x̂_t` is
//! the guess of `A` and is not `y_t`: no mistake of `A` on `x̂`, at a
//! position where they differ. In a round in which it agrees there is
//! neither. Every disagreement costs `b` bits, and a choice at most `cap`
//! more. The probabilities that Laplace's rule gives to the `n` choices of
//! the hypothesis multiply to `T! L! / (n + 1)!`, so the bits before
//! rounding add up to `log2( (n + 1) binom(n, T) ) <= n + log2(n + 1)`,
//! and rounding adds less than half a bit to each. ∎
//!
//! The upper bound is for a hypothesis that trusts and learns in turns.
//! One that mostly does the same thing pays almost nothing for it: when
//! one kind of choice has been made two and a half times as often as the
//! other, it is free.
//!
//! **Theorem 2 (the vote).** Whatever the width, the number of mistakes `M`
//! of [`Tolerant`] satisfies `M <= cost / λ` for the cost of every
//! hypothesis that is there at the end.
//!
//! *Proof.* Let `W` be the total weight before a round. A hypothesis that
//! agrees keeps its weight `w`. One that disagrees is replaced by a single
//! hypothesis of weight `w 2^(-b)`, or by two of weights `w 2^(-b - e)` and
//! `w 2^(-b - e')`, where `e` and `e'` are the bits of the two choices.
//! The two probabilities add up to 1, so if one of them rounds to `e = 0`
//! bits it exceeds `2^(-1/2)`, the other is below 0.3 and costs `e' >= 2`
//! bits; otherwise both cost at least one bit. Either way
//! `2^(-e) + 2^(-e') <= 5/4` (this is why `cap >= 2`), and the hypothesis
//! leaves at most `β* w` behind. If the vote is wrong, the hypotheses that
//! guessed `y_t` hold at most `W / 2`, as in the proof for [`crate::wm`],
//! so the total becomes at most `W (1 + β*) / 2`; otherwise it does not
//! grow. Dropping hypotheses only takes weight away. The total starts at 1,
//! and in the end it is at least the weight `2^(-cost)` of any hypothesis
//! that is left. ∎
//!
//! **Corollary 1 (never much worse than the base).** The raw hypothesis is
//! never dropped, never trusts, and pays for its choices twice one bit and
//! then nothing. So `M <= (b M_A(y) + 2) / λ`: with `b = 2`, at most
//! `3.3 M_A(y) + 3.3` mistakes on *every* sequence `y`.
//!
//! Call a sequence `x̂` *admissible* for `y` if each of its symbols `x̂_t`
//! is either `y_t`, or the guess of `A` after `x̂_0 ... x̂_(t-1)` in a
//! round in which a hypothesis that believes these is settled: these are
//! the sequences that some hypothesis can come to believe.
//!
//! **Corollary 2 (noise on a simple sequence).** With an unbounded width,
//! `M` is at most `1/λ` times the cost of every admissible sequence. In
//! particular, let `x` be a sequence on which `A` makes `m` mistakes, and
//! let `y` differ from `x` at `k` positions, each of which follows
//! `patience` right guesses of `A` on `x` and is one that `A` guesses
//! right as well. Then `x` is admissible, and
//!
//! ```text
//! M <= ( (b + 3/2) (m + k) + log2(m + k + 1) ) / λ,
//! ```
//!
//! and close to `(b / λ)(m + k) = 3.3 (m + k)` when one of `m` and `k` is
//! much larger than the other. With LZP as the base, `m <= z (log2 n + 1)`
//! for the number `z` of LZ77 phrases of the sequence *without* its noise.
//!
//! [`Tolerant::certificate`] is the bound of Theorem 2 for the hypothesis
//! of least cost that is left: a statement about the run that was made,
//! which can be read off the predictor at any time.
//!
//! # What is not proved
//!
//! With a finite width the hypothesis that believes the sequence without
//! its noise may be dropped: it takes later symbols to tell the two
//! children of a split apart, and until then they have to be kept both.
//! Corollary 2 is therefore a statement about the vote that drops nothing,
//! whose size can double in every round. What a width of 16 does in
//! practice is measured in `NOISE.md`: with LZP as the base and one to five
//! symbols in a hundred changed, about one and a half times `m + k`
//! mistakes in total over eight sequences, and between 1.0 and 2.4 times
//! on each of them. Nor does a larger width always do better.
//!
//! A wrong belief has to be contradicted soon for this to work. That is so
//! for LZP, which follows a match, and for Berlekamp-Massey, which follows
//! an equation. It is not so for TP and P³, where a symbol that is learned
//! or not learned changes an entry of a table that is read again much
//! later: with them as the base the vote gains little (`NOISE.md`). TP
//! needs it least, for it pays about two mistakes for a changed symbol as
//! it is.
//!
//! And the base has to learn between two changed symbols. Berlekamp-Massey
//! needs about `2 L` right symbols in a row to find a register of length
//! `L`; where the noise leaves no such stretch, no hypothesis ever holds
//! the register, and there is nothing to trust. Finding a register from a
//! sequence without such a stretch is another problem, and a hard one: it
//! is close to learning parity with noise.
//!
//! # The implementation
//!
//! * The weights are powers of two, and the masses of the symbols are
//!   compared exactly through [`crate::wm::Dyadic`]. The bits of a choice
//!   are computed in integers.
//! * The hypotheses are kept in order of cost; among equals, in the order
//!   of their parents, and the likelier child of a split first (the one
//!   that learns, if neither is). When the width is exceeded the last ones
//!   go, except the raw one. Between two symbols of equal mass, the vote
//!   goes to the one that the earliest hypothesis guesses.
//! * A copy of the base is made only for a child that is kept: a round
//!   costs `width` updates of the base, and a split one copy of its state.

use std::fmt;

use crate::wm::Dyadic;
use crate::{Predictor, Symbol};

/// One hypothesis of a [`Tolerant`] predictor, for inspection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Belief {
    /// The weight of this hypothesis is `2^(-cost)`.
    pub cost: u64,
    /// The number of rounds in which the guess of this hypothesis was not
    /// the observed symbol: by Theorem 1 of the [module](self), the mistakes
    /// of the base on the believed sequence plus the number of positions at
    /// which that sequence differs from the observed one.
    pub disagreements: u64,
    /// The number of times it believed its guess: the positions at which
    /// its sequence differs from the observed one.
    pub trusts: u64,
    /// The number of times it believed the observed symbol when it could
    /// have believed its guess.
    pub learns: u64,
    /// Whether it may trust its next guess: the base has guessed what this
    /// hypothesis believed for at least `patience` rounds in a row.
    pub settled: bool,
    /// The guess of this hypothesis for the next symbol.
    pub guess: Option<Symbol>,
}

impl Belief {
    /// Whether this is the hypothesis that believes the observed sequence.
    pub fn is_raw(&self) -> bool {
        self.trusts == 0
    }
}

#[derive(Debug, Clone)]
struct Hypothesis<P> {
    predictor: P,
    cost: u64,
    disagreements: u64,
    trusts: u64,
    learns: u64,
    /// The number of rounds in a row in which `predictor` has guessed what
    /// this hypothesis went on to believe.
    run: u32,
    /// The guess of `predictor` for the next round.
    guess: Option<Symbol>,
}

/// A predictor that tolerates noise: a vote over copies of a base predictor
/// that disagree about which of the observed symbols to believe.
///
/// See the [module documentation](self).
///
/// ```
/// use strpred::lzp::RlbwtLzp;
/// use strpred::noise::Tolerant;
/// use strpred::{Predictor, seq};
///
/// // The Thue-Morse sequence with one symbol in a hundred changed.
/// let clean = seq::take(seq::thue_morse, 20_000);
/// let noisy = seq::with_noise(&clean, 2, 0.01, 1);
/// let changed = clean.iter().zip(&noisy).filter(|(a, b)| a != b).count() as u64;
/// assert_eq!(changed, 204);
///
/// // LZP makes 117 mistakes on the sequence without the noise, and with
/// // it 1 351: more than six for every changed symbol.
/// let alone = strpred::run(&mut RlbwtLzp::new(), noisy.iter().copied());
/// assert_eq!(alone.mistakes, 1351);
///
/// // LZP that may doubt what it sees.
/// let mut tolerant = Tolerant::new(RlbwtLzp::new());
/// let stats = strpred::run(&mut tolerant, noisy.iter().copied());
/// assert_eq!(stats.mistakes, 411);
/// // A changed symbol cannot be foreseen: one mistake for each of them is
/// // the least that can be expected.
/// assert!(stats.mistakes >= changed);
/// // What Theorem 2 says about this run.
/// assert!(stats.mistakes as f64 <= tolerant.certificate());
/// ```
#[derive(Clone)]
pub struct Tolerant<P> {
    /// The hypotheses, by increasing cost.
    hypotheses: Vec<Hypothesis<P>>,
    width: usize,
    penalty_bits: u32,
    patience: u32,
    cap: u32,
    /// The outcome of the vote for the next round.
    winner: Option<Symbol>,
    rounds: u64,
    own_mistakes: u64,
}

impl<P: fmt::Debug> fmt::Debug for Tolerant<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tolerant")
            .field("width", &self.width)
            .field("penalty_bits", &self.penalty_bits)
            .field("patience", &self.patience)
            .field("cap", &self.cap)
            .field("rounds", &self.rounds)
            .field("own_mistakes", &self.own_mistakes)
            .field("hypotheses", &self.hypotheses)
            .finish()
    }
}

/// The width of [`Tolerant::new`].
pub const DEFAULT_WIDTH: usize = 16;

/// `b` of [`Tolerant::new`]: a disagreement costs `b` bits.
pub const DEFAULT_PENALTY_BITS: u32 = 2;

/// The patience of [`Tolerant::new`]: a hypothesis may trust its guess when
/// its base has been right about what it believed this many times in a row.
pub const DEFAULT_PATIENCE: u32 = 8;

/// The cap of [`Tolerant::new`]: no choice costs more than this many bits.
pub const DEFAULT_CAP: u32 = 3;

impl<P: Predictor + Clone> Tolerant<P> {
    /// A tolerant version of `base`, which must not have seen any symbol,
    /// with at most [`DEFAULT_WIDTH`] hypotheses and the other parameters
    /// at their defaults.
    pub fn new(base: P) -> Self {
        Self::with_width(base, DEFAULT_WIDTH)
    }

    /// A tolerant version of `base` with at most `width` hypotheses
    /// (`usize::MAX` for all of them: their number can double in every
    /// round). With a width of 1 it is `base` itself.
    pub fn with_width(base: P, width: usize) -> Self {
        Self::with_parameters(base, width, DEFAULT_PENALTY_BITS, DEFAULT_PATIENCE, DEFAULT_CAP)
    }

    /// A tolerant version of `base` with at most `width >= 1` hypotheses,
    /// `1 <= penalty_bits <= 60` bits for a disagreement, the given
    /// patience (0: a hypothesis that has a guess may always trust it) and
    /// at most `2 <= cap <= 60` bits for a choice.
    pub fn with_parameters(base: P, width: usize, penalty_bits: u32, patience: u32, cap: u32) -> Self {
        assert!(width >= 1, "at least the raw hypothesis is kept");
        assert!((1..=60).contains(&penalty_bits), "a disagreement costs between 1 and 60 bits");
        assert!((2..=60).contains(&cap), "a choice costs at most `cap` bits, between 2 and 60");
        let guess = base.predict();
        Tolerant {
            hypotheses: vec![Hypothesis {
                predictor: base,
                cost: 0,
                disagreements: 0,
                trusts: 0,
                learns: 0,
                run: 0,
                guess,
            }],
            width,
            penalty_bits,
            patience,
            cap,
            winner: guess,
            rounds: 0,
            own_mistakes: 0,
        }
    }

    /// The largest number of hypotheses that are kept.
    pub fn width(&self) -> usize {
        self.width
    }

    /// `b`: the number of bits that a disagreement costs.
    pub fn penalty_bits(&self) -> u32 {
        self.penalty_bits
    }

    /// The number of rounds in a row in which the base of a hypothesis must
    /// have guessed what the hypothesis believed, for it to be settled.
    pub fn patience(&self) -> u32 {
        self.patience
    }

    /// The largest number of bits that a choice costs.
    pub fn cap(&self) -> u32 {
        self.cap
    }

    /// The number of symbols read.
    pub fn rounds(&self) -> u64 {
        self.rounds
    }

    /// The number of wrong guesses of the vote so far.
    pub fn own_mistakes(&self) -> u64 {
        self.own_mistakes
    }

    /// The hypotheses, by increasing cost.
    pub fn beliefs(&self) -> Vec<Belief> {
        self.hypotheses
            .iter()
            .map(|h| Belief {
                cost: h.cost,
                disagreements: h.disagreements,
                trusts: h.trusts,
                learns: h.learns,
                settled: h.run >= self.patience,
                guess: h.guess,
            })
            .collect()
    }

    /// The smallest cost of a hypothesis.
    pub fn best(&self) -> u64 {
        self.hypotheses[0].cost
    }

    /// The raw hypothesis, which believes the observed sequence: its
    /// disagreements are the mistakes that the base alone makes on it.
    pub fn raw(&self) -> Belief {
        self.beliefs().into_iter().find(Belief::is_raw).expect("the raw hypothesis is never dropped")
    }

    /// The base predictor of the hypothesis of least cost, as fed with what
    /// that hypothesis believes.
    pub fn leader(&self) -> &P {
        &self.hypotheses[0].predictor
    }

    /// The bound of Theorem 2 of the [module](self) for this run: the
    /// number of mistakes made so far is at most this.
    pub fn certificate(&self) -> f64 {
        cost_bound(self.penalty_bits, self.best())
    }

    /// The weighted vote among the guesses of the hypotheses; between two
    /// symbols of equal mass, the one that the earlier hypothesis guesses.
    fn tally(&self) -> Option<Symbol> {
        // (symbol, cost, rank of the hypothesis)
        let mut votes: Vec<(Symbol, i128, usize)> = self
            .hypotheses
            .iter()
            .enumerate()
            .filter_map(|(rank, h)| h.guess.map(|g| (g, i128::from(h.cost), rank)))
            .collect();
        votes.sort_unstable();
        let mut winner: Option<(Symbol, Dyadic, usize)> = None;
        let mut rest = votes.as_slice();
        while let Some(&(symbol, _, _)) = rest.first() {
            let count = rest.iter().take_while(|&&(s, _, _)| s == symbol).count();
            let mass = Dyadic::sum(rest[..count].iter().map(|&(_, e, _)| e).collect());
            let first = rest[..count].iter().map(|&(_, _, rank)| rank).min().expect("a vote");
            let better = match &winner {
                None => true,
                Some((_, most, earliest)) => mass > *most || (mass == *most && first < *earliest),
            };
            if better {
                winner = Some((symbol, mass, first));
            }
            rest = &rest[count..];
        }
        winner.map(|(symbol, _, _)| symbol)
    }
}

/// What becomes of a hypothesis when a symbol is observed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fate {
    /// Its guess was the symbol.
    Agrees,
    /// It believes the symbol, having no choice: it is not settled, or its
    /// base had no guess.
    Follows,
    /// It believes the symbol against its guess, by choice.
    Learns,
    /// It believes its guess against the symbol.
    Trusts(Symbol),
}

impl<P: Predictor + Clone> Predictor for Tolerant<P> {
    fn predict(&self) -> Option<Symbol> {
        self.winner
    }

    fn update(&mut self, symbol: Symbol) {
        self.rounds += 1;
        self.own_mistakes += u64::from(self.winner != Some(symbol));

        // The hypotheses of the next round: (cost, parent, fate).
        let penalty = u64::from(self.penalty_bits);
        let mut heirs: Vec<(u64, usize, Fate)> = Vec::with_capacity(2 * self.hypotheses.len());
        for (index, h) in self.hypotheses.iter().enumerate() {
            match h.guess {
                Some(guess) if guess == symbol => heirs.push((h.cost, index, Fate::Agrees)),
                Some(guess) if h.run >= self.patience => {
                    let (trust, learn) = choice_bits(h.trusts, h.learns, self.cap);
                    let trusts = (h.cost + penalty + u64::from(trust), index, Fate::Trusts(guess));
                    let learns = (h.cost + penalty + u64::from(learn), index, Fate::Learns);
                    // The likelier child first.
                    if h.trusts > h.learns {
                        heirs.extend([trusts, learns]);
                    } else {
                        heirs.extend([learns, trusts]);
                    }
                }
                _ => heirs.push((h.cost + penalty, index, Fate::Follows)),
            }
        }
        // By cost; among equals, in the order of the parents.
        heirs.sort_by_key(|&(cost, _, _)| cost);
        if heirs.len() > self.width {
            // The raw hypothesis has never trusted; it stays.
            let raw = heirs
                .iter()
                .position(|&(_, index, fate)| self.hypotheses[index].trusts == 0 && !matches!(fate, Fate::Trusts(_)))
                .expect("the raw hypothesis");
            if raw >= self.width {
                heirs.swap(self.width - 1, raw);
            }
            heirs.truncate(self.width);
        }

        // How many heirs each hypothesis has: the last one takes the
        // predictor, the others a copy.
        let mut pending = vec![0u32; self.hypotheses.len()];
        for &(_, index, _) in &heirs {
            pending[index] += 1;
        }
        let mut parents: Vec<Option<Hypothesis<P>>> =
            std::mem::take(&mut self.hypotheses).into_iter().map(Some).collect();
        self.hypotheses = heirs
            .into_iter()
            .map(|(cost, index, fate)| {
                pending[index] -= 1;
                let parent = if pending[index] == 0 {
                    parents[index].take().expect("a hypothesis is handed over once")
                } else {
                    parents[index].clone().expect("a hypothesis with heirs to come")
                };
                let Hypothesis { mut predictor, disagreements, trusts, learns, run, .. } = parent;
                let (believed, disagreements, trusts, learns, run) = match fate {
                    Fate::Agrees => (symbol, disagreements, trusts, learns, run.saturating_add(1)),
                    Fate::Follows => (symbol, disagreements + 1, trusts, learns, 0),
                    Fate::Learns => (symbol, disagreements + 1, trusts, learns + 1, 0),
                    Fate::Trusts(guess) => (guess, disagreements + 1, trusts + 1, learns, run.saturating_add(1)),
                };
                predictor.update(believed);
                let guess = predictor.predict();
                Hypothesis { predictor, cost, disagreements, trusts, learns, run, guess }
            })
            .collect();
        self.winner = self.tally();
    }
}

/// `round(log2(total / count))`, at most `cap`, for `1 <= count <= total`.
fn rounded_log2(total: u64, count: u64, cap: u32) -> u32 {
    debug_assert!(1 <= count && count <= total);
    let (total, count) = (u128::from(total), u128::from(count));
    // log2(total / count) > e + 1/2 exactly when total² > count² 2^(2e + 1);
    // the two sides are never equal, the square root of 2 being irrational.
    let above = |e: u32| {
        let (square, shift) = (count * count, 2 * e + 1);
        square <= u128::MAX >> shift && total * total > square << shift
    };
    (0..cap).find(|&e| !above(e)).unwrap_or(cap)
}

/// The bits that a hypothesis pays, on top of those of the disagreement,
/// for each of its two choices -- to trust its guess, to learn the symbol --
/// when it has trusted `trusts` times and has chosen to learn `learns` times
/// before: the code lengths `log2(1/q)` of the probabilities
/// `(trusts + 1) / (trusts + learns + 2)` and
/// `(learns + 1) / (trusts + learns + 2)` of Laplace's rule of succession,
/// rounded to the nearest integer and cut at `cap`.
///
/// ```
/// use strpred::noise::choice_bits;
///
/// // (to trust, to learn)
/// assert_eq!(choice_bits(0, 0, 3), (1, 1));
/// // A hypothesis that has always learned: nothing to learn again.
/// assert_eq!(choice_bits(0, 2, 3), (2, 0));
/// assert_eq!(choice_bits(0, 100, 3), (3, 0));
/// // One that has trusted nine times in ten.
/// assert_eq!(choice_bits(90, 10, 3), (0, 3));
/// ```
pub fn choice_bits(trusts: u64, learns: u64, cap: u32) -> (u32, u32) {
    let total = trusts + learns + 2;
    (rounded_log2(total, trusts + 1, cap), rounded_log2(total, learns + 1, cap))
}

/// `λ = log2(2 / (1 + β*))` of the [module](self), with
/// `β* = (5/4) 2^(-penalty_bits)`: every mistake of the vote takes at least
/// this many bits from every hypothesis.
pub fn rate(penalty_bits: u32) -> f64 {
    assert!((1..=60).contains(&penalty_bits));
    let beta = 1.25 * 0.5f64.powi(penalty_bits as i32);
    (2.0 / (1.0 + beta)).log2()
}

/// The bound of Theorem 2 of the [module](self) for a hypothesis of the
/// given cost: `cost / λ`.
pub fn cost_bound(penalty_bits: u32, cost: u64) -> f64 {
    cost as f64 / rate(penalty_bits)
}

/// The bound of Corollary 1 of the [module](self), for a base that makes
/// `mistakes` mistakes on the observed sequence: `(b mistakes + 2) / λ`.
pub fn base_bound(penalty_bits: u32, mistakes: u64) -> f64 {
    cost_bound(penalty_bits, u64::from(penalty_bits) * mistakes + 2)
}

/// The bound of Corollary 2 of the [module](self), for a believed sequence
/// with `disagreements` disagreements, when nothing is dropped:
/// `((b + 3/2) D + log2(D + 1)) / λ`.
pub fn noise_bound(penalty_bits: u32, disagreements: u64) -> f64 {
    let d = disagreements as f64;
    ((f64::from(penalty_bits) + 1.5) * d + (d + 1.0).log2()) / rate(penalty_bits)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Guesses the last symbol it was fed.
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

    #[test]
    fn the_constants() {
        assert!((rate(1) - 0.29956).abs() < 1e-5);
        assert!((rate(2) - 0.60768).abs() < 1e-5);
        assert!((rate(3) - 0.79055).abs() < 1e-5);
        // A disagreement that costs b bits: 3.34, 3.29, 3.79 mistakes.
        assert!((cost_bound(1, 1) - 3.3382).abs() < 1e-3);
        assert!((cost_bound(2, 2) - 3.2912).abs() < 1e-3);
        assert!((cost_bound(3, 3) - 3.7948).abs() < 1e-3);
        assert_eq!(cost_bound(2, 0), 0.0);
        assert!((base_bound(2, 100) - cost_bound(2, 202)).abs() < 1e-9);
        assert!((noise_bound(2, 15) - (3.5 * 15.0 + 4.0) / rate(2)).abs() < 1e-9);
        assert_eq!(noise_bound(2, 0), 0.0);
    }

    #[test]
    fn the_bits_of_a_choice() {
        // Against the logarithm, where it is far from a half-integer.
        for trusts in 0..60u64 {
            for learns in 0..60u64 {
                let total = (trusts + learns + 2) as f64;
                let (trust, learn) = choice_bits(trusts, learns, 60);
                for (bits, count) in [(trust, trusts + 1), (learn, learns + 1)] {
                    let exact = (total / count as f64).log2();
                    assert!((exact - f64::from(bits)).abs() <= 0.5 + 1e-9, "{trusts} {learns}: {bits} for {exact}");
                }
                // The record is symmetric, and the cap cuts.
                assert_eq!(choice_bits(learns, trusts, 60), (learn, trust));
                for cap in 2..6 {
                    assert_eq!(choice_bits(trusts, learns, cap), (trust.min(cap), learn.min(cap)));
                }
            }
        }
        // Half-integers are never met: 2^(k + 1/2) is irrational.
        assert_eq!(rounded_log2(1 << 20, 1, 60), 20);
        assert_eq!(rounded_log2(u64::MAX, 1, 60), 60);
        assert_eq!(rounded_log2(u64::MAX, u64::MAX, 60), 0);
        assert_eq!(rounded_log2(u64::MAX, u64::MAX / 3, 60), 2);
    }

    #[test]
    fn the_two_children_weigh_at_most_five_quarters() {
        // 2^(-e) + 2^(-e') <= 5/4, the step of Theorem 2, in integers.
        for cap in [2u32, 3, 4, 7] {
            for trusts in 0..200u64 {
                for learns in 0..200u64 {
                    let (trust, learn) = choice_bits(trusts, learns, cap);
                    let (a, b) = (1u64 << (cap - trust), 1u64 << (cap - learn));
                    assert!(4 * (a + b) <= 5 << cap, "{trusts} {learns} cap {cap}: {trust} {learn}");
                }
            }
        }
        // With a cap of 1 it would fail.
        assert_eq!((rounded_log2(7, 6, 1), rounded_log2(7, 1, 1)), (0, 1));
    }

    #[test]
    fn a_width_of_one_is_the_base() {
        let x = [0, 0, 1, 1, 1, 0, 2, 2, 2, 2, 0, 1];
        let mut tolerant = Tolerant::with_parameters(Last::default(), 1, 2, 0, 3);
        let mut base = Last::default();
        for &c in &x {
            assert_eq!(tolerant.predict(), base.predict());
            tolerant.update(c);
            base.update(c);
            assert_eq!(tolerant.beliefs().len(), 1);
            assert!(tolerant.beliefs()[0].is_raw());
        }
        // Wrong at the start and at every change: 1 + 5.
        assert_eq!((tolerant.own_mistakes(), tolerant.raw().disagreements), (6, 6));
        assert_eq!(tolerant.rounds(), 12);
    }

    #[test]
    fn one_wrong_symbol_in_a_constant_sequence() {
        // 0 0 0 0 0 0 1 0 0 0 0: the base that repeats the last symbol is
        // wrong three times (the start, the 1, the 0 after it). The
        // hypothesis that does not believe the 1 is wrong twice.
        let x = [0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        let mut tolerant = Tolerant::with_parameters(Last::default(), 8, 2, 4, 3);
        let mut mistakes = Vec::new();
        for (t, &c) in x.iter().enumerate() {
            if tolerant.predict() != Some(c) {
                mistakes.push(t);
            }
            tolerant.update(c);
        }
        // The 1 cannot be guessed. After it the two children of the split
        // weigh the same, and the one that learned comes first, because its
        // parent had never trusted: one more mistake, the only one that the
        // changed symbol costs beyond itself.
        assert_eq!(mistakes, [0, 6, 7]);
        // Two hypotheses. After five right guesses the base was settled,
        // and the 1 was a choice, of one bit either way: to learn it (the
        // raw hypothesis, which then had to follow the 0: 2, then 2 + 1,
        // then 2 bits), or not (2 for the start, then 2 + 1).
        let trusting = Belief { cost: 5, disagreements: 2, trusts: 1, learns: 0, settled: true, guess: Some(0) };
        let raw = Belief { cost: 7, disagreements: 3, trusts: 0, learns: 1, settled: false, guess: Some(0) };
        assert_eq!(tolerant.beliefs(), [trusting, raw]);
        assert_eq!(tolerant.raw(), raw);
        assert_eq!(tolerant.best(), 5);
        assert!(tolerant.own_mistakes() as f64 <= tolerant.certificate());
        assert_eq!(tolerant.leader().predict(), Some(0));
    }

    #[test]
    #[should_panic(expected = "at least the raw hypothesis")]
    fn a_width_of_zero_is_refused() {
        let _ = Tolerant::with_width(Last::default(), 0);
    }

    #[test]
    #[should_panic(expected = "between 2 and 60")]
    fn a_cap_of_one_is_refused() {
        let _ = Tolerant::with_parameters(Last::default(), 4, 2, 4, 1);
    }

    #[test]
    #[should_panic(expected = "between 1 and 60")]
    fn a_penalty_of_nothing_is_refused() {
        let _ = Tolerant::with_parameters(Last::default(), 4, 0, 4, 3);
    }
}
