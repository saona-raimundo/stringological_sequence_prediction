//! The online prediction protocol (Kosoy 2026a, §2.2).
//!
//! A predictor is a state machine: [`Predictor::predict`] is the
//! state-prediction function `P`, and [`Predictor::update`] is the
//! state-update function `U`. At round `t` the predictor guesses `x[t]` from
//! what it has seen so far, `x[..t]`, and is then shown the true symbol.

use crate::Symbol;

/// An online next-symbol predictor.
pub trait Predictor {
    /// The guess for the next symbol, given the symbols revealed so far.
    ///
    /// `None` means the predictor has nothing to propose; this only happens
    /// before the first symbol of a sequence over an alphabet that was not
    /// declared in advance. It always counts as a mistake.
    fn predict(&self) -> Option<Symbol>;

    /// Reveals the true next symbol.
    fn update(&mut self, symbol: Symbol);
}

/// Outcome of running a predictor over a sequence.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunStats {
    /// Number of rounds played, i.e. the length of the sequence.
    pub n: u64,
    /// Number of rounds in which the guess differed from the true symbol.
    pub mistakes: u64,
}

impl RunStats {
    /// Fraction of rounds predicted wrongly (0 for the empty sequence).
    pub fn error_rate(&self) -> f64 {
        if self.n == 0 { 0.0 } else { self.mistakes as f64 / self.n as f64 }
    }
}

/// Plays the prediction protocol: for every symbol, first ask for a guess,
/// then reveal the symbol. Returns the number of rounds and of mistakes.
pub fn run<P, I>(predictor: &mut P, sequence: I) -> RunStats
where
    P: Predictor + ?Sized,
    I: IntoIterator<Item = Symbol>,
{
    let mut stats = RunStats::default();
    for symbol in sequence {
        if predictor.predict() != Some(symbol) {
            stats.mistakes += 1;
        }
        predictor.update(symbol);
        stats.n += 1;
    }
    stats
}

/// The mistake bound shared by every majority-respecting Lempel-Ziv
/// predictor: `z (log2 n + 1)` for a sequence of length `n >= 1` with `z`
/// LZ77 phrases (Kosoy 2026a, Theorem 4.6; Avnery 2026, Theorem 5).
pub fn lz_mistake_bound(z: u64, n: u64) -> f64 {
    assert!(n >= 1, "the bound is stated for non-empty sequences");
    z as f64 * ((n as f64).log2() + 1.0)
}
