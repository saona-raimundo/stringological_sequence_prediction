//! Experiments: Lempel-Ziv prediction on noiseless deterministic sequences.
//!
//! Runs RLBWT-LZP and RLBWT-LZM over sequences from the families the theory
//! covers (automatic, morphic, Sturmian, periodic) and over high-complexity
//! controls, and prints, for growing prefix lengths `n`: the number of LZ77
//! phrases `z`, the mistakes of both predictors next to the bound
//! `z (log2 n + 1)`, the number of BWT runs `r`, the size of the state, and
//! the time per symbol.
//!
//! ```text
//! cargo run --release --bin lzp_report -- [--max-exp E] [--verify-exp V] [--only NAME]
//! ```
//!
//! `--max-exp E` (default 7) sets the longest prefix to `10^E`. Up to
//! `10^V` symbols (`--verify-exp`, default 6) the phrase counts are checked
//! against an independent LZ77 factorization, and the mistake bound is
//! asserted at every checkpoint.
#![forbid(unsafe_code)]

use std::time::{Duration, Instant};

use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::predictor::lz_mistake_bound;
use strpred::rle::IncrementalRle;
use strpred::seq::{self, Sturmian};
use strpred::{Predictor, Symbol, lz77};

/// Where the symbols come from.
enum Source {
    /// A closed form: nothing is stored.
    Closed(Box<dyn Fn(u64) -> Symbol>),
    /// A materialized prefix.
    Stored(Vec<Symbol>),
}

impl Source {
    fn fill(&self, start: u64, buf: &mut Vec<Symbol>, len: usize) {
        buf.clear();
        match self {
            Source::Closed(f) => buf.extend((start..start + len as u64).map(f)),
            Source::Stored(v) => buf.extend_from_slice(&v[start as usize..start as usize + len]),
        }
    }
}

struct Case {
    name: &'static str,
    family: &'static str,
    /// Longest prefix to run, as a power of ten (may be below `--max-exp`
    /// for materialized sequences and for the high-complexity controls).
    max_exp: u32,
    source: Source,
}

/// One checkpoint of one run.
#[derive(Clone, Copy)]
struct Row {
    n: u64,
    z: u64,
    mistakes: u64,
    runs: u64,
    bytes: usize,
    elapsed: Duration,
}

/// Feeds the predictor up to the last checkpoint, recording a row at each
/// one. Only the calls to the predictor are timed.
fn measure<P: Predictor>(
    predictor: &mut P,
    source: &Source,
    checkpoints: &[u64],
    probe: impl Fn(&P) -> (u64, u64, usize),
) -> Vec<Row> {
    const CHUNK: u64 = 1 << 15;
    let mut rows = Vec::new();
    let mut buf = Vec::with_capacity(CHUNK as usize);
    let (mut t, mut mistakes, mut elapsed) = (0u64, 0u64, Duration::ZERO);
    for &checkpoint in checkpoints {
        while t < checkpoint {
            let len = CHUNK.min(checkpoint - t);
            source.fill(t, &mut buf, len as usize);
            let started = Instant::now();
            for &c in &buf {
                mistakes += u64::from(predictor.predict() != Some(c));
                predictor.update(c);
            }
            elapsed += started.elapsed();
            t += len;
        }
        let (z, runs, bytes) = probe(predictor);
        rows.push(Row { n: t, z, mistakes, runs, bytes, elapsed });
    }
    rows
}

fn cases(max_exp: u32) -> Vec<Case> {
    let closed = |f: fn(u64) -> Symbol| Source::Closed(Box::new(f));
    let horizon = 10u64.pow(max_exp);
    let sturmian = |q: &dyn Fn(usize) -> u64| {
        let s = Sturmian::new(q, horizon);
        Source::Closed(Box::new(move |t| s.at(t)))
    };
    // Sequences that have to be materialized are capped at 10^7 symbols.
    let stored_exp = max_exp.min(7);
    let stored_n = 10usize.pow(stored_exp);
    // The controls have z = Θ(n / log n): their BWT has Θ(n) runs.
    let control_exp = max_exp.min(6);
    let control_n = 10usize.pow(control_exp);
    let case = |name, family, max_exp, source| Case { name, family, max_exp, source };
    vec![
        case("constant", "periodic", max_exp, closed(|_| 0)),
        case("period 7", "periodic", max_exp, closed(|t| [0, 1, 1, 0, 2, 1, 0][(t % 7) as usize])),
        case("Thue-Morse", "2-automatic", max_exp, closed(seq::thue_morse)),
        case("period-doubling", "2-automatic", max_exp, closed(seq::period_doubling)),
        case("Rudin-Shapiro", "2-automatic", max_exp, closed(seq::rudin_shapiro)),
        case("paperfolding", "2-automatic", max_exp, closed(seq::paperfolding)),
        case("Cantor", "3-automatic", max_exp, closed(cantor)),
        case("Fibonacci", "Sturmian, morphic", max_exp, sturmian(&|j| if j == 1 { 2 } else { 1 })),
        case("Sturmian √2-1", "Sturmian, morphic", max_exp, sturmian(&|_| 2)),
        case("Sturmian e-2", "Sturmian, not morphic", max_exp, sturmian(&seq::quotients_of_e)),
        case("Tribonacci", "morphic", stored_exp, Source::Stored(seq::tribonacci_word(stored_n))),
        case("Chacon", "morphic", stored_exp, Source::Stored(seq::fixed_point(&[&[0, 0, 1, 0], &[1]], 0, stored_n))),
        case(
            "quadratic growth",
            "morphic, z = Θ(√n)",
            stored_exp,
            Source::Stored(seq::quadratic_growth_word(stored_n)),
        ),
        case("Champernowne (base 2)", "control", control_exp, Source::Stored(seq::champernowne(2, control_n))),
        case("random bits", "control", control_exp, Source::Stored(seq::random(2, 2026, control_n))),
    ]
}

/// The Cantor word, fixed point of `0 -> 010, 1 -> 111`: 1 iff the base-3
/// expansion of `t` contains the digit 1.
fn cantor(mut t: u64) -> Symbol {
    while t > 0 {
        if t % 3 == 1 {
            return 1;
        }
        t /= 3;
    }
    0
}

/// `n` as a power of ten when it is one.
fn power_of_ten(n: u64) -> String {
    let exp = n.ilog10();
    if 10u64.pow(exp) == n { format!("10^{exp}") } else { n.to_string() }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|k| args.get(k + 1)).cloned();
    let max_exp: u32 = flag("--max-exp").map_or(7, |v| v.parse().expect("--max-exp takes an integer"));
    let verify_exp: u32 = flag("--verify-exp").map_or(6, |v| v.parse().expect("--verify-exp takes an integer"));
    let only = flag("--only");
    assert!((3..=10).contains(&max_exp), "--max-exp must be between 3 and 10");

    println!(
        "| sequence | family | n | z | LZP mistakes | LZM mistakes | bound z(log₂n+1) | LZP error rate | runs r | state | LZP ns/symbol | LZM ns/symbol |"
    );
    println!("|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for case in cases(max_exp) {
        if only.as_deref().is_some_and(|o| !case.name.to_lowercase().contains(&o.to_lowercase())) {
            continue;
        }
        let checkpoints: Vec<u64> = (3..=case.max_exp).map(|e| 10u64.pow(e)).collect();

        let mut lzp = RlbwtLzp::new();
        let lzp_rows = measure(&mut lzp, &case.source, &checkpoints, |p| {
            (p.state().phrases(), p.state().runs(), p.state().rle().heap_bytes())
        });
        let mut lzm = RlbwtLzm::new();
        let lzm_rows = measure(&mut lzm, &case.source, &checkpoints, |p| {
            (p.state().phrases(), p.state().runs(), p.state().rle().heap_bytes())
        });

        // Independent phrase counts: the phrases of a prefix are the phrases
        // of the word that start inside it (Avnery 2026, Corollary A.1).
        let verified_n = 10u64.pow(case.max_exp.min(verify_exp));
        let mut prefix = Vec::new();
        case.source.fill(0, &mut prefix, verified_n as usize);
        let phrases = lz77::factorize(&prefix);
        drop(prefix);

        for (p, m) in lzp_rows.iter().zip(&lzm_rows) {
            assert_eq!(p.z, m.z, "{}: LZP and LZM disagree on the factorization", case.name);
            let verified = p.n <= verified_n;
            if verified {
                let z = phrases.iter().filter(|f| (f.start as u64) < p.n).count() as u64;
                assert_eq!(p.z, z, "{}: wrong number of phrases at n = {}", case.name, p.n);
            }
            let bound = lz_mistake_bound(p.z, p.n);
            assert!(p.mistakes as f64 <= bound && m.mistakes as f64 <= bound, "{}: bound violated", case.name);
            println!(
                "| {} | {} | {} | {}{} | {} | {} | {:.0} | {:.1e} | {} | {:.0} KiB | {:.0} | {:.0} |",
                case.name,
                case.family,
                power_of_ten(p.n),
                p.z,
                if verified { "" } else { "*" },
                p.mistakes,
                m.mistakes,
                bound,
                p.mistakes as f64 / p.n as f64,
                p.runs,
                p.bytes as f64 / 1024.0,
                p.elapsed.as_nanos() as f64 / p.n as f64,
                m.elapsed.as_nanos() as f64 / m.n as f64,
            );
        }
    }
    println!();
    println!(
        "z: number of LZ77 phrases, checked against an independent suffix-automaton factorization up to n = 10^{verify_exp} (beyond that, marked *, it is the predictors' own count)."
    );
    println!("The mistake bound z(log₂n+1) was asserted at every row, for both predictors.");
}
