//! Running a predictor over a sequence: mistakes, time, and the length of
//! the code that its guesses give for the sequence.

use std::time::Instant;

use strpred::{Predictor, Symbol};

/// The code a predictor induces: at every round, one binary event -- was the
/// guess right? -- coded with the Krichevsky-Trofimov estimator, followed,
/// when the guess was wrong, by the true symbol among the others. A decoder
/// running the same predictor recovers the sequence, so this is the size of
/// a real compressed file, up to the two bits of an arithmetic coder.
#[derive(Debug, Clone)]
pub struct MistakeCode {
    alphabet: u32,
    right: u64,
    wrong: u64,
    bits: f64,
}

impl MistakeCode {
    /// A code for sequences over an alphabet of the given size.
    pub fn new(alphabet: u32) -> Self {
        MistakeCode { alphabet: alphabet.max(1), right: 0, wrong: 0, bits: 0.0 }
    }

    /// Accounts for one round: the guess (if any) and whether it was right.
    pub fn record(&mut self, guessed: bool, right: bool) {
        let total = (self.right + self.wrong + 1) as f64;
        if right {
            self.bits -= ((self.right as f64 + 0.5) / total).log2();
            self.right += 1;
        } else {
            self.bits -= ((self.wrong as f64 + 0.5) / total).log2();
            self.wrong += 1;
            // The true symbol: one of the others, or any symbol if there was
            // no guess to exclude.
            let choices = if guessed { self.alphabet - 1 } else { self.alphabet };
            self.bits += f64::from(choices.max(1)).log2();
        }
    }

    /// The length of the code so far, in bits.
    pub fn bits(&self) -> f64 {
        self.bits
    }
}

/// What a predictor did on a sequence.
#[derive(Debug, Clone, Copy, Default)]
pub struct Outcome {
    /// The length of the sequence.
    pub n: u64,
    /// The number of wrong guesses (abstentions included).
    pub mistakes: u64,
    /// The length in bits of the code induced by the guesses.
    pub bits: f64,
    /// Whether the guess for the last symbol was right.
    pub last_right: bool,
    /// The time spent in the predictor, in seconds.
    pub seconds: f64,
}

impl Outcome {
    /// Wrong guesses per symbol.
    pub fn error_rate(&self) -> f64 {
        if self.n == 0 { 0.0 } else { self.mistakes as f64 / self.n as f64 }
    }

    /// Bits of the induced code per symbol.
    pub fn bits_per_symbol(&self) -> f64 {
        if self.n == 0 { 0.0 } else { self.bits / self.n as f64 }
    }
}

/// Plays the prediction protocol on `x`: guess, then see the symbol.
pub fn evaluate<P: Predictor + ?Sized>(predictor: &mut P, x: &[Symbol], alphabet: u32) -> Outcome {
    let mut code = MistakeCode::new(alphabet);
    let mut out = Outcome { n: x.len() as u64, ..Outcome::default() };
    let started = Instant::now();
    for &c in x {
        let guess = predictor.predict();
        let right = guess == Some(c);
        out.mistakes += u64::from(!right);
        out.last_right = right;
        code.record(guess.is_some(), right);
        predictor.update(c);
    }
    out.seconds = started.elapsed().as_secs_f64();
    out.bits = code.bits();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yardstick::Last;

    #[test]
    fn the_code_length_of_a_perfect_and_of_a_useless_predictor() {
        // Always right: n rounds cost log2 of 2n choose n over 4^n, about
        // half a bit times log n.
        let mut code = MistakeCode::new(2);
        for _ in 0..1000 {
            code.record(true, true);
        }
        assert!(code.bits() > 4.0 && code.bits() < 7.0, "{}", code.bits());
        // Right half of the time on a binary sequence: about one bit per
        // round, the second symbol being implied.
        let mut code = MistakeCode::new(2);
        for t in 0..1000 {
            code.record(true, t % 2 == 0);
        }
        assert!((code.bits() - 1000.0).abs() < 10.0, "{}", code.bits());
        // A wrong guess over 256 symbols costs log2(255) bits more, an
        // abstention log2(256).
        let (mut a, mut b) = (MistakeCode::new(256), MistakeCode::new(256));
        a.record(true, false);
        b.record(false, false);
        assert!((a.bits() - (1.0 + 255f64.log2())).abs() < 1e-9);
        assert!((b.bits() - 9.0).abs() < 1e-9);
    }

    #[test]
    fn evaluation_counts_what_it_should() {
        let x = [5, 5, 5, 7, 7, 5];
        let out = evaluate(&mut Last::default(), &x, 2);
        // Wrong at rounds 0 (no guess), 3 and 5.
        assert_eq!((out.n, out.mistakes, out.last_right), (6, 3, false));
        assert!((out.error_rate() - 0.5).abs() < 1e-12);
        assert!(out.bits > 0.0);
    }
}
