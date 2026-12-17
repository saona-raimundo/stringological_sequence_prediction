//! Predicting sequences online: LZP and LZM on a Sturmian word, TP and P³
//! on sequences defined through the digits of the position, the vote that
//! combines them, ACP on records and on interleaved sequences, and LZP on a
//! sequence in which a few symbols are wrong.
//!
//! ```text
//! cargo run --release --example quickstart
//! ```
#![forbid(unsafe_code)]

use strpred::acp::Acp;
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::noise::Tolerant;
use strpred::p3::P3;
use strpred::predictor::lz_mistake_bound;
use strpred::rng::SplitMix64;
use strpred::seq::LayeredZlp;
use strpred::tp::{self, Tp};
use strpred::wm::{self, WeightedMajority};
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

    // The Rudin-Shapiro sequence: the parity of the number of "11" in the
    // binary expansion of the position. An automaton with 4 states computes
    // it from the binary digits, and TP in base 2 finds that automaton.
    let mut tp = Tp::new(2);
    let stats = strpred::run(&mut tp, (0..n).map(seq::rudin_shapiro));
    println!("Rudin-Shapiro sequence, {n} symbols");
    println!("  TP(2) mistakes          : {}", stats.mistakes);
    println!("  mistake bound (Thm 3.4) : {:.0}", tp::mistake_bound(2, 4, n));
    println!("  states per digit        : {} (over {} digits)", tp.width(), tp.depth());
    println!("  state size              : {} bits", tp.encoded_bits(2));

    // A mixed-radix sequence: the symbol depends on the digits of the
    // position in a number system whose radices are an irregular mix of 2s
    // and 3s, through a transition table that changes from digit to digit
    // (a layered zipline program of width 5). It is not automatic in any
    // fixed base; P³ is only told that the radices are among {2, 3}.
    let radices = [3, 2, 2, 3, 2, 3, 3, 2, 3, 2, 2, 3, 2, 2, 3];
    let program = LayeredZlp::random_stable(&radices, 5, 2, &mut SplitMix64::new(1));
    let length = program.len().min(200_000);
    let mut p3 = P3::new(&[2, 3]);
    let stats = strpred::run(&mut p3, (0..length).map(|t| program.at(t)));
    println!("Mixed-radix sequence (radices 2 and 3, width 5), {length} symbols");
    println!("  P³({{2, 3}}) mistakes     : {}", stats.mistakes);
    println!("  restarts, capacity      : {}, {}", p3.restarts(), p3.capacity());
    println!("  scales kept             : {}", p3.scales().len());
    let mut lzp = RlbwtLzp::new();
    let stats = strpred::run(&mut lzp, (0..length).map(|t| program.at(t)));
    println!("  LZP mistakes            : {} ({} LZ77 phrases)", stats.mistakes, lzp.state().phrases());

    // One predictor for both kinds of sequence: the weighted majority vote
    // over LZP and P³ follows whichever has been wrong less often, and makes
    // at most twice the mistakes of the better one, plus one.
    let both = || WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3]));
    let mut vote = both();
    let stats = strpred::run(&mut vote, (0..length).map(|t| program.at(t)));
    println!("  vote over LZP and P³    : {} (guaranteed {})", stats.mistakes, wm::pair_mistake_bound(vote.best()));
    let short = 20_000;
    let mut vote = both();
    let stats = strpred::run(&mut vote, word[..short].iter().copied());
    println!("Fibonacci word again, the first {short} symbols");
    println!("  LZP, P³, their vote     : {}, {}, {}", vote.mistakes(0), vote.mistakes(1), stats.mistakes);

    // Copies along arithmetic progressions. A counter in records of 12 bits:
    // every column repeats itself, at its own pace. And three sequences of
    // different kinds, one symbol of each in turn. ACP is told neither the
    // length of the records nor how many sequences there are.
    let counter: Vec<u32> = (0..short).map(|t| ((1000 + t / 12) >> (11 - t % 12) & 1) as u32).collect();
    let words = [seq::take(seq::thue_morse, short), seq::take(seq::rudin_shapiro, short), word[..short].to_vec()];
    let interleaved: Vec<u32> = (0..short).map(|t| words[t % 3][t / 3]).collect();
    for (name, x) in [("A counter in records of 12 bits", counter), ("Three interleaved sequences", interleaved)] {
        let acp = strpred::run(&mut Acp::new(), x.iter().copied());
        let lzp = strpred::run(&mut RlbwtLzp::new(), x.iter().copied());
        println!("{name}, {short} symbols");
        println!("  ACP, LZP mistakes       : {}, {}", acp.mistakes, lzp.mistakes);
    }

    // A few wrong symbols. The guarantees are about the sequence as it is,
    // and a changed symbol costs LZP several mistakes. `Tolerant` runs
    // copies of LZP that disagree about which of the symbols to believe,
    // and lets them vote.
    let clean = seq::take(seq::thue_morse, short);
    let noisy = seq::with_noise(&clean, 2, 0.01, 1);
    let changed = clean.iter().zip(&noisy).filter(|(a, b)| a != b).count();
    let alone = strpred::run(&mut RlbwtLzp::new(), noisy.iter().copied());
    let mut tolerant = Tolerant::new(RlbwtLzp::new());
    let stats = strpred::run(&mut tolerant, noisy.iter().copied());
    println!("Thue-Morse sequence, {short} symbols, {changed} of them changed");
    println!("  LZP mistakes            : {}", alone.mistakes);
    println!("  tolerant LZP mistakes   : {} (certified at most {:.0})", stats.mistakes, tolerant.certificate());
}
