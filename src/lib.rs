//! Stringological sequence prediction in safe Rust.
//!
//! This crate implements online next-symbol predictors with *provable mistake
//! bounds* on highly repetitive sequences, following
//!
//! * V. Kosoy, *Stringological sequence prediction I–III* (arXiv:2603.26852,
//!   2607.17369, 2609.19940), and
//! * O. Avnery, *Efficient Lempel-Ziv Prediction with the Run-Length BWT*
//!   (arXiv:2611.01874).
//!
//! One more predictor, [`acp`], is made from ideas of Kosoy's second paper
//! and of M. G. Mayer, *Copying along Arithmetic Progressions Cannot Simulate
//! Interleaving with Polylogarithmic Loss* (arXiv:2611.20980).
//!
//! The setting is deterministic online prediction: at every round the
//! predictor outputs a guess for the next symbol, then sees the true symbol.
//! Nothing is assumed about the sequence; the guarantees bound the number of
//! wrong guesses by a *complexity measure* of the sequence, so that sequences
//! with a lot of exact structure are predicted almost perfectly.
//!
//! # What is here
//!
//! Five kinds of predictors, each with a proved guarantee, a vote that
//! combines them, and a second vote that makes one of them tolerate noise:
//!
//! * [`lzp`] — the Lempel-Ziv Plurality predictor (Kosoy 2026a, §4.3) and the
//!   Lempel-Ziv Majority predictor (Avnery 2026, §4.3). Both make at most
//!   `z (log2 n + 1)` mistakes on every sequence of length `n` with `z` LZ77
//!   phrases. The efficient versions keep a run-length encoded Burrows-Wheeler
//!   transform of the reversed history (Avnery 2026, Algorithms 1 and 2).
//! * [`tp`] — Tabular Plurality (Kosoy 2026b, §3). It learns an automaton
//!   that computes the symbol at a position from the base-`k` digits of the
//!   position, read from the least significant one. If such an automaton
//!   with `s` states exists, TP makes `O(k s log(k s) log n)` mistakes and
//!   keeps at most `s` states per digit.
//! * [`p3`] — Path Plurality of Pluralities (Kosoy 2026c, §4). The same for
//!   mixed radices: every digit may have its own radix from a set `R` of
//!   arities, and P³ is not told which (layered zipline programs). Its vote
//!   is evaluated in certified fixed-point arithmetic.
//! * [`acp`] — Arithmetic-Copy Plurality, a vote over copies along arithmetic
//!   progressions, `x[σ + a t] = x[σ' + b t]`, for a finite set of step pairs
//!   `(a, b)`. If `e` such equations and `l` literals determine the sequence,
//!   it makes at most `l + e (1 + log2(p M (n + 1)))` mistakes `M` with `p`
//!   pairs. That covers few LZ77 phrases, automatic sequences in many bases
//!   at once, interleaved sequences and records, and sequences made of pieces
//!   of these. The predictor is new: the papers have the equations, and a
//!   vote over all of them that is not meant to be run.
//! * [`bm`] — Berlekamp-Massey (Massey 1969), the one predictor that has
//!   nothing to do with the papers. It keeps the shortest linear recurrence over a prime
//!   field that produces what it has seen, and makes at most `2 L` mistakes
//!   on a sequence that obeys a recurrence of length `L`, such as the output
//!   of a shift register: a class on which the predictors above are at
//!   chance.
//! * [`wm`] — the Weighted Majority vote (Littlestone and Warmuth 1994) over
//!   any of the above. If the best of its `N` experts makes `m` mistakes, the
//!   vote makes at most `2.41 (m + log2 N)`, and at most `2 m + 1` when there
//!   are two experts: it is as good as the best expert on every sequence, up
//!   to a constant factor.
//! * [`noise`] — a vote over what the sequence might have been (after
//!   Ben-David, Pál and Shalev-Shwartz 2009), around any one of the above,
//!   for sequences in which a few symbols are wrong. Its copies of the
//!   predictor disagree about which of the observed symbols to believe. It
//!   never makes more than `3.3 M + 3.3` mistakes where the predictor alone
//!   makes `M`; and as long as no copy is dropped, at most about
//!   `5.8 (m + k)` on a sequence that differs, at `k` positions where the
//!   predictor is sure of itself, from one on which it makes `m` mistakes.
//!
//! What they are built on, and what they are checked against:
//!
//! * [`rle`] — the dynamic run-length encoded string under the Lempel-Ziv
//!   predictors (Avnery 2026, Definitions 6 and 7).
//! * [`exact`] — arbitrary-precision natural numbers and outward-rounded
//!   interval arithmetic, for the vote of P³ (Kosoy 2026c, Algorithm 7).
//! * [`lz77`], [`bwt`] — reference implementations used as test oracles.
//! * [`seq`] — exact generators for the sequences the theory is about
//!   (automatic, morphic and Sturmian words, layered zipline programs) and
//!   for high-complexity controls.
//!
//! The crate has no dependencies and contains no `unsafe` code.
//!
//! # Examples
//!
//! ```
//! use strpred::lzp::RlbwtLzp;
//! use strpred::{Predictor, seq};
//!
//! // Predict the Thue-Morse sequence, one symbol at a time.
//! let mut predictor = RlbwtLzp::new();
//! let stats = strpred::run(&mut predictor, (0..100_000).map(seq::thue_morse));
//!
//! // The first 100 000 symbols have 33 LZ77 phrases, so the theory allows at
//! // most 33 * (log2(100 000) + 1) = 581 mistakes. LZP makes 159 ...
//! assert_eq!(predictor.state().phrases(), 33);
//! assert_eq!(stats.mistakes, 159);
//! // ... while remembering the whole history in a BWT with 45 runs.
//! assert_eq!(predictor.state().runs(), 45);
//!
//! // The predictor can be queried at any time.
//! assert_eq!(predictor.predict(), Some(seq::thue_morse(100_000)));
//! ```
//!
//! The Thue-Morse sequence is also the output of an automaton with two
//! states that reads the binary digits of the position. The predictors that
//! look for such an automaton need fewer mistakes:
//!
//! ```
//! use strpred::p3::P3;
//! use strpred::tp::{self, Tp};
//! use strpred::{Predictor, seq};
//!
//! // TP in base 2 makes 34 mistakes; Theorem 3.4 of Kosoy 2026b allows 460.
//! let mut predictor = Tp::new(2);
//! let stats = strpred::run(&mut predictor, (0..100_000).map(seq::thue_morse));
//! assert_eq!(stats.mistakes, 34);
//! assert_eq!(tp::mistake_bound(2, 2, 100_000).floor(), 460.0);
//! // It has found the two states, at every one of the 17 digits.
//! assert_eq!((predictor.depth(), predictor.width()), (17, 2));
//!
//! // P³ over the arities {2, 3} is not told that the base is 2.
//! let mut predictor = P3::new(&[2, 3]);
//! let stats = strpred::run(&mut predictor, (0..10_000).map(seq::thue_morse));
//! assert_eq!(stats.mistakes, 60);
//! assert_eq!(predictor.predict(), Some(seq::thue_morse(10_000)));
//! ```
//!
//! Both look at the position. ACP looks for copies along arithmetic
//! progressions instead, so it needs neither the base nor the place where the
//! sequence starts:
//!
//! ```
//! use strpred::acp::Acp;
//! use strpred::lzp::RlbwtLzp;
//! use strpred::p3::P3;
//! use strpred::{Predictor, seq};
//!
//! let mistakes = |predictor: &mut dyn Predictor, x: &[u32]| strpred::run(predictor, x.iter().copied()).mistakes;
//!
//! let thue_morse = seq::take(seq::thue_morse, 10_000);
//! assert_eq!(mistakes(&mut Acp::new(), &thue_morse), 7);
//!
//! // The same after 100 random bits, of which about half are mistakes.
//! let late = [seq::random(2, 5, 100), thue_morse].concat();
//! let all = (
//!     mistakes(&mut Acp::new(), &late),
//!     mistakes(&mut RlbwtLzp::new(), &late),
//!     mistakes(&mut P3::new(&[2, 3]), &late),
//! );
//! assert_eq!(all, (67, 150, 200));
//! ```
//!
//! No predictor is good on every kind of sequence, so they vote:
//!
//! ```
//! use strpred::lzp::RlbwtLzp;
//! use strpred::p3::P3;
//! use strpred::wm::{self, WeightedMajority};
//! use strpred::seq;
//!
//! let vote = || WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3]));
//!
//! // The Fibonacci word is LZP's kind of sequence: 83 mistakes, where P³
//! // makes 502. The vote makes 83.
//! let mut fibonacci = vote();
//! let stats = strpred::run(&mut fibonacci, seq::fibonacci_word(12_000));
//! assert_eq!((fibonacci.mistakes(0), fibonacci.mistakes(1), stats.mistakes), (83, 502, 83));
//!
//! // The Thue-Morse sequence is P³'s kind: 60 mistakes, where LZP makes 102.
//! // The vote makes 62.
//! let mut thue_morse = vote();
//! let stats = strpred::run(&mut thue_morse, (0..10_000).map(seq::thue_morse));
//! assert_eq!((thue_morse.mistakes(0), thue_morse.mistakes(1), stats.mistakes), (102, 60, 62));
//!
//! // The guarantee: never more than twice the better expert, plus one.
//! assert!(stats.mistakes <= wm::pair_mistake_bound(60));
//! ```
//!
//! The Fibonacci numbers modulo a prime are a sequence that neither of the
//! two predicts: nothing in it repeats for a long time, and the digits of a
//! position say nothing about its symbol. But they obey an equation, and a
//! third expert finds it:
//!
//! ```
//! use strpred::bm::BerlekampMassey;
//! use strpred::lzp::RlbwtLzp;
//! use strpred::p3::P3;
//! use strpred::wm::{self, WeightedMajority};
//! use strpred::seq;
//!
//! // s(t) = s(t-1) + s(t-2) modulo 65 521, from 0, 1.
//! let fibonacci = seq::linear_recurrence(&[1, 1], &[0, 1], 65_521, 1000);
//! let mut vote = WeightedMajority::new()
//!     .with(RlbwtLzp::new())
//!     .with(P3::new(&[2, 3]))
//!     .with(BerlekampMassey::with_cap(65_521, 64));
//! let stats = strpred::run(&mut vote, fibonacci.iter().copied());
//!
//! // LZP is wrong every time and P³ all but once. Berlekamp-Massey is wrong
//! // twice, as many times as the recurrence is long; the vote, three times.
//! assert_eq!((vote.mistakes(0), vote.mistakes(1), vote.mistakes(2)), (1000, 999, 2));
//! assert_eq!(stats.mistakes, 3);
//! assert!(stats.mistakes as f64 <= wm::mistake_bound(3, 1, 2));
//! ```
//!
//! All of these guarantees are about the sequence as it is, and a few wrong
//! symbols spoil them. The last module is for that case:
//!
//! ```
//! use strpred::lzp::RlbwtLzp;
//! use strpred::noise::{self, Tolerant};
//! use strpred::seq;
//!
//! // Thue-Morse with one symbol in a hundred replaced by the other one:
//! // 204 symbols of 20 000.
//! let clean = seq::take(seq::thue_morse, 20_000);
//! let noisy = seq::with_noise(&clean, 2, 0.01, 1);
//!
//! // LZP makes 117 mistakes without the noise and 1 351 with it: more than
//! // six for every changed symbol. The vote over its beliefs makes 411.
//! let alone = strpred::run(&mut RlbwtLzp::new(), noisy.iter().copied());
//! let mut tolerant = Tolerant::new(RlbwtLzp::new());
//! let stats = strpred::run(&mut tolerant, noisy.iter().copied());
//! assert_eq!((alone.mistakes, stats.mistakes), (1351, 411));
//!
//! // And on no sequence much more than LZP alone.
//! assert!(stats.mistakes as f64 <= noise::base_bound(2, alone.mistakes));
//! ```
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod acp;
pub mod bm;
pub mod bwt;
pub mod exact;
pub mod lz77;
pub mod lzp;
pub mod noise;
pub mod p3;
pub mod predictor;
pub mod rle;
pub mod rng;
pub mod seq;
pub mod tp;
pub mod wm;

pub use predictor::{Predictor, RunStats, run};

/// A symbol of the sequence being predicted.
///
/// The alphabet does not have to be declared in advance: any `u32` value may
/// show up at any time (the "dynamic alphabet" setting of Avnery 2026, §2.1).
pub type Symbol = u32;
