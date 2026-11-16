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
//! The setting is deterministic online prediction: at every round the
//! predictor outputs a guess for the next symbol, then sees the true symbol.
//! Nothing is assumed about the sequence; the guarantees bound the number of
//! wrong guesses by a *complexity measure* of the sequence, so that sequences
//! with a lot of exact structure are predicted almost perfectly.
//!
//! # What is here
//!
//! * [`lzp`] — the Lempel-Ziv Plurality predictor (Kosoy 2026a, §4.3) and the
//!   Lempel-Ziv Majority predictor (Avnery 2026, §4.3). Both make at most
//!   `z (log2 n + 1)` mistakes on every sequence of length `n` with `z` LZ77
//!   phrases. The efficient versions keep a run-length encoded Burrows-Wheeler
//!   transform of the reversed history (Avnery 2026, Algorithms 1 and 2).
//! * [`rle`] — the dynamic run-length encoded string the predictors are built
//!   on (Avnery 2026, Definitions 6 and 7).
//! * [`lz77`], [`bwt`] — reference implementations used as test oracles.
//! * [`seq`] — exact generators for the sequences the theory is about
//!   (automatic, morphic and Sturmian words) and for high-complexity controls.
//!
//! The crate has no dependencies and contains no `unsafe` code.
//!
//! # Example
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
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod bwt;
pub mod exact;
pub mod lz77;
pub mod lzp;
pub mod p3;
pub mod predictor;
pub mod rle;
pub mod rng;
pub mod seq;
pub mod tp;

pub use predictor::{Predictor, RunStats, run};

/// A symbol of the sequence being predicted.
///
/// The alphabet does not have to be declared in advance: any `u32` value may
/// show up at any time (the "dynamic alphabet" setting of Avnery 2026, §2.1).
pub type Symbol = u32;
