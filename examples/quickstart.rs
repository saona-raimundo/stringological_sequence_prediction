//! Predicting a sequence online with LZP and LZM.
//!
//! ```text
//! cargo run --release --example quickstart
//! ```
#![forbid(unsafe_code)]

use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::predictor::lz_mistake_bound;
use strpred::{Predictor, seq};

fn main() {
    let n: u64 = 1_000_000;

    // The Fibonacci word 0100101001001..., a Sturmian sequence: not periodic,
    // not automatic, but highly repetitive.
    let word = seq::fibonacci_word(n as usize);

    let mut lzp = RlbwtLzp::new();
    let mut mistakes = 0u64;
    let mut last_mistake = 0u64;
    for (t, &symbol) in word.iter().enumerate() {
        // Guess first ...
        if lzp.predict() != Some(symbol) {
            mistakes += 1;
            last_mistake = t as u64;
        }
        // ... then see the truth.
        lzp.update(symbol);
    }
    let state = lzp.state();
    println!("Fibonacci word, {n} symbols");
    println!("  LZ77 phrases z          : {}", state.phrases());
    println!("  mistake bound z(log2 n+1): {:.0}", lz_mistake_bound(state.phrases(), n));
    println!("  LZP mistakes            : {mistakes} (the last one at position {last_mistake})");
    println!("  BWT runs kept in memory : {}", state.runs());

    // LZM: same guarantee, and a prediction cost that does not depend on the
    // size of the alphabet.
    let mut lzm = RlbwtLzm::new();
    let stats = strpred::run(&mut lzm, word.iter().copied());
    println!("  LZM mistakes            : {}", stats.mistakes);
}
