//! Experiments with noise: what a few wrong symbols do to the predictors,
//! and what the vote over beliefs of [`strpred::noise`] recovers.
//!
//! ```text
//! cargo run --release --bin noise_report -- [--exp E] [--seed S] [--table K]
//! ```
//!
//! A sequence of length `2^E` (default `E = 14`) is taken, and each of its
//! symbols is replaced by another one with probability 0, 0.1%, 1% or 5%
//! (`seq::with_noise`, seed `S`, default 1). Eight tables are printed (or
//! the `K`-th one only):
//!
//! 1. the mistakes of LZP, LZM, TP in base 2, P³ over {2} and over {2, 3},
//!    and of the tolerant LZP, on eight sequences at the four rates; and
//!    from the same runs, how many mistakes a changed symbol costs each of
//!    them;
//! 2. the tolerant LZP at widths 2, 4, 16 and 64 next to `m + k` -- the
//!    mistakes of LZP on the sequence without its noise plus the number of
//!    changed symbols -- with the certificate of Theorem 2 and the bound of
//!    Corollary 1, both asserted;
//! 3. the same for nine sequences that had no part in the choice of the
//!    rule and of its parameters;
//! 4. Berlekamp-Massey on the outputs of registers: alone, with a cap on
//!    the length of the register, and tolerant;
//! 5. TP and P³ as the base, on sequences that are automatic in base 2;
//! 6. the vote over LZP, P³ and Berlekamp-Massey, and the vote over the
//!    tolerant LZP, P³ and the tolerant Berlekamp-Massey, with the bound of
//!    the vote, asserted;
//! 7. the parameters: totals over the eight sequences and three seeds for
//!    other widths, penalties, patiences and caps;
//! 8. the time per symbol.
#![forbid(unsafe_code)]

use std::sync::{Arc, Mutex};
use std::time::Instant;

use strpred::bm::{self, BerlekampMassey};
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::noise::{self, Tolerant};
use strpred::p3::P3;
use strpred::rng::SplitMix64;
use strpred::seq::{self, Dfao, LayeredZlp, Sturmian};
use strpred::tp::Tp;
use strpred::wm::{self, WeightedMajority};
use strpred::{Predictor, Symbol};

/// The rates of noise, with their names.
const RATES: [(f64, &str); 4] = [(0.0, "0"), (0.001, "0.1%"), (0.01, "1%"), (0.05, "5%")];

/// TP is stopped when a depth holds more states than this.
const TP_GIVES_UP: usize = 4000;

/// The cap on the register of Berlekamp-Massey.
const BM_CAP: usize = 64;

/// A sequence without noise.
#[derive(Clone)]
struct Case {
    name: &'static str,
    sigma: u32,
    clean: Arc<Vec<Symbol>>,
}

impl Case {
    fn new(name: &'static str, sigma: u32, clean: Vec<Symbol>) -> Self {
        assert!(clean.iter().all(|&c| c < sigma));
        Case { name, sigma, clean: Arc::new(clean) }
    }

    /// The sequence with noise, and the number of changed symbols.
    fn noisy(&self, rate: f64, seed: u64) -> (Vec<Symbol>, u64) {
        let y = seq::with_noise(&self.clean, self.sigma, rate, seed);
        let changed = self.clean.iter().zip(&y).filter(|(a, b)| a != b).count() as u64;
        (y, changed)
    }
}

/// The eight sequences of the first, second and seventh table.
fn cases(n: usize) -> Vec<Case> {
    let irregular = mixed_radix_program(n as u64, 6, 0);
    vec![
        Case::new("Thue-Morse", 2, seq::take(seq::thue_morse, n)),
        Case::new("Rudin-Shapiro", 2, seq::take(seq::rudin_shapiro, n)),
        Case::new("period-doubling", 2, seq::take(seq::period_doubling, n)),
        Case::new("Fibonacci", 2, seq::fibonacci_word(n)),
        Case::new("Tribonacci, 3 symbols", 3, seq::tribonacci_word(n)),
        Case::new("period 7", 2, seq::periodic(&[0, 1, 1, 0, 1, 1, 0], n)),
        Case::new("period 100, 5 symbols", 5, seq::periodic(&seq::random(5, 7, 100), n)),
        Case::new(MIXED_RADIX, 2, seq::take(|t| irregular.at(t), n)),
    ]
}

/// The name of the sequence of `mixed_radix_program`.
const MIXED_RADIX: &str = "mixed radix, irregular 2s and 3s, width 6";

/// Runs the jobs on all the cores and returns their results in order.
fn parallel<T: Send, F: FnOnce() -> T + Send>(jobs: Vec<F>) -> Vec<T> {
    let workers = std::thread::available_parallelism().map_or(1, |cores| cores.get()).min(jobs.len().max(1));
    let mut queue: Vec<(usize, F)> = jobs.into_iter().enumerate().collect();
    queue.reverse();
    let queue = Mutex::new(queue);
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let job = queue.lock().expect("the queue").pop();
                    let Some((index, job)) = job else { break };
                    let result = job();
                    results.lock().expect("the results").push((index, result));
                }
            });
        }
    });
    let mut results = results.into_inner().expect("the results");
    results.sort_by_key(|&(index, _)| index);
    results.into_iter().map(|(_, result)| result).collect()
}

fn mistakes_of<P: Predictor>(mut predictor: P, y: &[Symbol]) -> u64 {
    strpred::run(&mut predictor, y.iter().copied()).mistakes
}

/// The guesses of a predictor on a sequence.
fn guesses_of<P: Predictor>(mut predictor: P, y: &[Symbol]) -> Vec<Option<Symbol>> {
    y.iter()
        .map(|&c| {
            let guess = predictor.predict();
            predictor.update(c);
            guess
        })
        .collect()
}

fn wrong(guesses: &[Option<Symbol>], y: &[Symbol]) -> u64 {
    guesses.iter().zip(y).filter(|&(guess, &c)| *guess != Some(c)).count() as u64
}

/// The mistakes of TP in base `k`, or where it was stopped and its
/// mistakes up to there.
fn tp_of(k: u32, y: &[Symbol]) -> (u64, Option<usize>) {
    let mut predictor = Tp::new(k);
    let mut mistakes = 0;
    for (t, &c) in y.iter().enumerate() {
        mistakes += u64::from(predictor.predict() != Some(c));
        predictor.update(c);
        if predictor.width() > TP_GIVES_UP {
            return (mistakes, Some(t + 1));
        }
    }
    (mistakes, None)
}

/// A run of the tolerant version of a predictor: its mistakes and the
/// certificate of Theorem 2. Asserts the theorem and Corollary 1, given the
/// mistakes of the base alone.
fn tolerant_of<P: Predictor + Clone>(tolerant: Tolerant<P>, y: &[Symbol], alone: u64) -> (u64, f64) {
    let mut tolerant = tolerant;
    let mistakes = strpred::run(&mut tolerant, y.iter().copied()).mistakes;
    let certificate = tolerant.certificate();
    let bound = noise::base_bound(tolerant.penalty_bits(), alone);
    assert_eq!(tolerant.raw().disagreements, alone, "the raw hypothesis is not the base");
    assert!(mistakes as f64 <= certificate + 1e-9, "Theorem 2 fails: {mistakes} > {certificate}");
    assert!(certificate <= bound + 1e-9, "Corollary 1 fails: {certificate} > {bound}");
    (mistakes, certificate)
}

/// What one row of the first table holds.
struct Degraded {
    changed: u64,
    lzp: u64,
    lzm: u64,
    tp: (u64, Option<usize>),
    p3_two: u64,
    p3_both: u64,
    /// The seconds that P³ over {2, 3} took.
    p3_seconds: f64,
    tolerant: u64,
}

fn table_degrade(n: usize, seed: u64) {
    let cases = cases(n);
    let jobs: Vec<_> = cases
        .iter()
        .flat_map(|case| RATES.iter().map(move |&(rate, _)| (case.clone(), rate)))
        .map(|(case, rate)| {
            move || {
                let (y, changed) = case.noisy(rate, seed);
                let lzp = mistakes_of(RlbwtLzp::new(), &y);
                let started = Instant::now();
                let p3_both = mistakes_of(P3::new(&[2, 3]), &y);
                let p3_seconds = started.elapsed().as_secs_f64();
                Degraded {
                    changed,
                    lzp,
                    lzm: mistakes_of(RlbwtLzm::new(), &y),
                    tp: tp_of(2, &y),
                    p3_two: mistakes_of(P3::new(&[2]), &y),
                    p3_both,
                    p3_seconds,
                    tolerant: tolerant_of(Tolerant::new(RlbwtLzp::new()), &y, lzp).0,
                }
            }
        })
        .collect();
    let rows = parallel(jobs);

    println!("### What noise does to the predictors");
    println!();
    println!(
        "Mistakes on {n} symbols of which the given share was changed. The tolerant LZP is the vote of \
         `strpred::noise` over at most {} hypotheses. TP is stopped when one of its depths holds more than \
         {TP_GIVES_UP} states. The time is that of P³({{2,3}}) alone, in seconds, with one run on every core.",
        noise::DEFAULT_WIDTH
    );
    println!();
    println!(
        "| sequence | changed | symbols changed | LZP | LZM | TP(2) | P³({{2}}) | P³({{2,3}}) | its time | \
         tolerant LZP |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    let tp_cell = |tp: (u64, Option<usize>)| match tp {
        (mistakes, None) => mistakes.to_string(),
        (mistakes, Some(at)) => format!("stopped at {at} ({:.0}% wrong)", 100.0 * mistakes as f64 / at as f64),
    };
    for (i, case) in cases.iter().enumerate() {
        for (j, &(_, rate)) in RATES.iter().enumerate() {
            let row = &rows[RATES.len() * i + j];
            println!(
                "| {} | {rate} | {} | {} | {} | {} | {} | {} | {:.1} s | {} |",
                case.name,
                row.changed,
                row.lzp,
                row.lzm,
                tp_cell(row.tp),
                row.p3_two,
                row.p3_both,
                row.p3_seconds,
                row.tolerant
            );
        }
    }
    println!();

    println!("### What a changed symbol costs");
    println!();
    println!(
        "From the same runs: the mistakes on the sequence with noise minus those on the sequence without, for \
         each changed symbol. One is the least that can be expected: a changed symbol cannot be foreseen. A \
         dash where the predictor is wrong more than one time in ten without any noise, or was stopped. The \
         means are over the sequences that have no dash."
    );
    println!();
    println!("| sequence | changed | LZP | LZM | TP(2) | P³({{2}}) | P³({{2,3}}) | tolerant LZP |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|");
    // For every sequence and rate, what a changed symbol costs each predictor.
    let costs: Vec<Vec<[Option<f64>; 6]>> = (0..cases.len())
        .map(|i| {
            let clean = &rows[RATES.len() * i];
            (1..RATES.len())
                .map(|j| {
                    let row = &rows[RATES.len() * i + j];
                    let columns = [
                        (Some(clean.lzp), Some(row.lzp)),
                        (Some(clean.lzm), Some(row.lzm)),
                        (clean.tp.1.is_none().then_some(clean.tp.0), row.tp.1.is_none().then_some(row.tp.0)),
                        (Some(clean.p3_two), Some(row.p3_two)),
                        (Some(clean.p3_both), Some(row.p3_both)),
                        (Some(clean.tolerant), Some(row.tolerant)),
                    ];
                    columns.map(|column| match column {
                        (Some(before), Some(after)) if 10 * before <= n as u64 => {
                            Some((after as f64 - before as f64) / row.changed as f64)
                        }
                        _ => None,
                    })
                })
                .collect()
        })
        .collect();
    for (case, of_case) in cases.iter().zip(&costs) {
        for (&(_, rate), cells) in RATES.iter().skip(1).zip(of_case) {
            let mut line = format!("| {} | {rate} |", case.name);
            for cell in cells {
                match cell {
                    Some(each) => line += &format!(" {each:.2} |"),
                    None => line += " - |",
                }
            }
            println!("{line}");
        }
    }
    let complete: Vec<&Vec<[Option<f64>; 6]>> =
        costs.iter().filter(|of_case| of_case.iter().flatten().all(Option::is_some)).collect();
    for (j, &(_, rate)) in RATES.iter().skip(1).enumerate() {
        let mut line = format!("| **mean of {}** | {rate} |", complete.len());
        for c in 0..6 {
            let sum: f64 = complete.iter().map(|of_case| of_case[j][c].expect("no dash")).sum();
            line += &format!(" **{:.2}** |", sum / complete.len().max(1) as f64);
        }
        println!("{line}");
    }
    println!();
}

/// The nine sequences of the third table: none of them was looked at while
/// the rule of `strpred::noise` and its parameters were chosen.
fn other_cases(n: usize) -> Vec<Case> {
    let cantor = Dfao::cantor();
    let digit_sum = Dfao::digit_sum(6, 2);
    let silver = Sturmian::new(|_| 2, n as u64);
    let e = Sturmian::new(seq::quotients_of_e, n as u64);
    let half = (n.ilog2()).div_ceil(2);
    vec![
        Case::new("paperfolding", 2, seq::take(seq::paperfolding, n)),
        Case::new("Cantor", 2, seq::take(|t| cantor.eval_lsd(t, 40), n)),
        Case::new("digit sum base 6, mod 2", 2, seq::take(|t| digit_sum.eval_lsd(t, 24), n)),
        Case::new("Chacon", 2, seq::fixed_point(&[&[0, 0, 1, 0], &[1]], 0, n)),
        Case::new("Sturmian √2-1", 2, seq::take(|t| silver.at(t), n)),
        Case::new("Sturmian e-2", 2, seq::take(|t| e.at(t), n)),
        Case::new("Example D.1, u", 2, seq::take(seq::example_d1_ltr(half), n)),
        Case::new("quadratic growth, 3 symbols", 3, seq::quadratic_growth_word(n)),
        Case::new("period 31, 3 symbols", 3, seq::periodic(&seq::random(3, 31, 31), n)),
    ]
}

fn table_tolerant(cases: &[Case], heading: &str, intro: &str, all: &str, n: usize, seed: u64) {
    const WIDTHS: [usize; 4] = [2, 4, 16, 64];
    // (changed, m, LZP, [(mistakes, certificate)], bound of Corollary 1)
    type Row = (u64, u64, u64, Vec<(u64, f64)>, f64);
    let jobs: Vec<_> = cases
        .iter()
        .flat_map(|case| RATES.iter().map(move |&(rate, _)| (case.clone(), rate)))
        .map(|(case, rate)| {
            move || -> Row {
                let (y, changed) = case.noisy(rate, seed);
                let clean = mistakes_of(RlbwtLzp::new(), &case.clean);
                let lzp = mistakes_of(RlbwtLzp::new(), &y);
                let runs = WIDTHS
                    .iter()
                    .map(|&width| tolerant_of(Tolerant::with_width(RlbwtLzp::new(), width), &y, lzp))
                    .collect();
                (changed, clean, lzp, runs, noise::base_bound(noise::DEFAULT_PENALTY_BITS, lzp))
            }
        })
        .collect();
    let rows = parallel(jobs);

    println!("### {heading}");
    println!();
    println!(
        "{intro}`k` symbols of {n} are changed, and `m` is the number of mistakes of LZP on the sequence without \
         its noise: the hypothesis that believes that sequence disagrees `m + k` times. The certificate is the \
         bound of Theorem 2 for the run at width 16, `cost / λ` for the cheapest hypothesis that is left; the \
         last column is the bound of Corollary 1, `(2 M + 2) / λ` for the `M` mistakes of LZP. Both are \
         asserted, at every width."
    );
    println!();
    println!(
        "| sequence | changed | k | m + k | LZP | width 2 | width 4 | width 16 | width 64 | width 16 over m + k | \
         certificate | Corollary 1 |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    let mut totals = vec![[0u64; 3 + WIDTHS.len()]; RATES.len()];
    for (i, case) in cases.iter().enumerate() {
        for (j, &(_, rate)) in RATES.iter().enumerate() {
            let (changed, clean, lzp, runs, bound) = &rows[RATES.len() * i + j];
            let floor = clean + changed;
            let mut line = format!("| {} | {rate} | {changed} | {floor} | {lzp} |", case.name);
            for (mistakes, _) in runs {
                line += &format!(" {mistakes} |");
            }
            let (at_16, certificate) = runs[2];
            line += &format!(" {:.2} | {certificate:.0} | {bound:.0} |", at_16 as f64 / floor as f64);
            println!("{line}");
            totals[j][0] += changed;
            totals[j][1] += floor;
            totals[j][2] += lzp;
            for (w, (mistakes, _)) in runs.iter().enumerate() {
                totals[j][3 + w] += mistakes;
            }
        }
    }
    for (j, &(_, rate)) in RATES.iter().enumerate() {
        let total = totals[j];
        let mut line = format!("| **{all}** | {rate} |");
        for value in total {
            line += &format!(" **{value}** |");
        }
        println!("{line} **{:.2}** | | |", total[5] as f64 / total[1] as f64);
    }
    println!();
}

/// The outputs of a binary shift register, `s(t + d) = sum of s(t + e)` over
/// the exponents `e`, started from 1, 0, 0, ...
fn shift_register(degree: usize, exponents: &[usize], n: usize) -> Vec<Symbol> {
    let mut coefficients = vec![0; degree];
    for &e in exponents {
        coefficients[degree - 1 - e] = 1;
    }
    let mut initial = vec![0; degree];
    initial[0] = 1;
    seq::linear_recurrence(&coefficients, &initial, 2, n)
}

/// A register of the given length with random coefficients, the last one
/// not zero, from a random start.
fn random_register(length: usize, modulus: u32, seed: u64, n: usize) -> Vec<Symbol> {
    let mut rng = SplitMix64::new(seed);
    let p = u64::from(modulus);
    let mut coefficients: Vec<Symbol> = (0..length).map(|_| rng.below(p) as Symbol).collect();
    coefficients[length - 1] = 1 + rng.below(p - 1) as Symbol;
    let initial: Vec<Symbol> = (0..length).map(|_| rng.below(p) as Symbol).collect();
    seq::linear_recurrence(&coefficients, &initial, modulus, n)
}

fn table_registers(n: usize, seed: u64) {
    let cases = [
        Case::new("x^8 + x^4 + x^3 + x^2 + 1, period 255", 2, shift_register(8, &[4, 3, 2, 0], n)),
        Case::new("x^16 + x^5 + x^3 + x^2 + 1, period 65 535", 2, shift_register(16, &[5, 3, 2, 0], n)),
        Case::new("random register of length 32", 2, random_register(32, 2, 32, n)),
        Case::new("random register of length 64", 2, random_register(64, 2, 64, n)),
        Case::new("random register of length 8, three symbols", 3, random_register(8, 3, 8, n)),
        Case::new("random register of length 4, 251 symbols", 251, random_register(4, 251, 4, n)),
    ];
    /// The number of seeds of the last two columns.
    const SEEDS: u64 = 8;
    // (changed, LZP, BM, BM with a cap, tolerant BM, its certificate, and for each of the seeds
    // the changed symbols and the mistakes of the tolerant BM)
    type Row = (u64, u64, u64, u64, u64, f64, Vec<(u64, u64)>);
    let jobs: Vec<_> = cases
        .iter()
        .flat_map(|case| RATES.iter().map(move |&(rate, _)| (case.clone(), rate)))
        .map(|(case, rate)| {
            move || -> Row {
                let run = |seed: u64| {
                    let (y, changed) = case.noisy(rate, seed);
                    let capped = mistakes_of(BerlekampMassey::with_cap(case.sigma, BM_CAP), &y);
                    let (tolerant, certificate) =
                        tolerant_of(Tolerant::new(BerlekampMassey::with_cap(case.sigma, BM_CAP)), &y, capped);
                    (y, changed, capped, tolerant, certificate)
                };
                let (y, changed, capped, tolerant, certificate) = run(seed);
                let seeds = (seed..seed + SEEDS)
                    .map(|other| {
                        let (_, changed, _, tolerant, _) = run(other);
                        (changed, tolerant)
                    })
                    .collect();
                (
                    changed,
                    mistakes_of(RlbwtLzp::new(), &y),
                    mistakes_of(BerlekampMassey::new(case.sigma), &y),
                    capped,
                    tolerant,
                    certificate,
                    seeds,
                )
            }
        })
        .collect();
    let rows = parallel(jobs);

    println!("### Berlekamp-Massey with noise");
    println!();
    println!(
        "The outputs of registers over the field of `p` elements, {n} symbols. After a changed symbol at \
         position `t`, the shortest register for what Berlekamp-Massey (BM) has read is longer than `t`, and \
         BM has found it only at position `2 t`; the next changed symbol usually comes before that. With a \
         cap of {BM_CAP} cells it starts again when the register gets longer than that. The tolerant one is \
         the vote of `strpred::noise` over the capped one, at most {} hypotheses. The last three columns are \
         its mistakes beyond those without noise, for each changed symbol: with the noise of the other \
         columns, and then the mean and the worst of {SEEDS} seeds of the noise.",
        noise::DEFAULT_WIDTH
    );
    println!();
    println!(
        "| register | p | changed | symbols changed | LZP | BM | BM, cap {BM_CAP} | tolerant BM | certificate | \
         for each changed symbol | mean of {SEEDS} seeds | worst |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for (i, case) in cases.iter().enumerate() {
        let clean = rows[RATES.len() * i].4;
        for (j, &(_, rate)) in RATES.iter().enumerate() {
            let (changed, lzp, alone, capped, tolerant, certificate, seeds) = &rows[RATES.len() * i + j];
            let each = |changed: u64, tolerant: u64| (tolerant as f64 - clean as f64) / changed as f64;
            let cells = match changed {
                0 => ["-".to_owned(), "-".to_owned(), "-".to_owned()],
                _ => {
                    let total: u64 = seeds.iter().map(|&(changed, _)| changed).sum();
                    let mistakes: u64 = seeds.iter().map(|&(_, tolerant)| tolerant).sum();
                    let mean = (mistakes as f64 - (SEEDS * clean) as f64) / total as f64;
                    let worst = seeds.iter().map(|&(changed, tolerant)| each(changed, tolerant)).fold(0.0, f64::max);
                    [format!("{:.2}", each(*changed, *tolerant)), format!("{mean:.2}"), format!("{worst:.2}")]
                }
            };
            println!(
                "| {} | {} | {rate} | {changed} | {lzp} | {alone} | {capped} | {tolerant} | {certificate:.0} | {} |",
                case.name,
                case.sigma,
                cells.join(" | ")
            );
        }
    }
    println!();
}

/// What the fifth table holds for one sequence and rate: the mistakes of
/// a base and of its tolerant versions at widths 4 and 16.
struct Wrapped {
    changed: u64,
    /// The states that TP alone holds at the end, over all its depths.
    states: usize,
    tp: [u64; 3],
    p3: [u64; 3],
}

fn table_bases(n: usize, seed: u64) {
    let cases = [
        Case::new("Thue-Morse", 2, seq::take(seq::thue_morse, n)),
        Case::new("Rudin-Shapiro", 2, seq::take(seq::rudin_shapiro, n)),
        Case::new("period-doubling", 2, seq::take(seq::period_doubling, n)),
    ];
    fn three<P: Predictor + Clone>(base: P, y: &[Symbol]) -> [u64; 3] {
        let alone = mistakes_of(base.clone(), y);
        [
            alone,
            tolerant_of(Tolerant::with_width(base.clone(), 4), y, alone).0,
            tolerant_of(Tolerant::with_width(base, 16), y, alone).0,
        ]
    }
    let jobs: Vec<_> = cases
        .iter()
        .flat_map(|case| RATES.iter().map(move |&(rate, _)| (case.clone(), rate)))
        .map(|(case, rate)| {
            move || {
                let (y, changed) = case.noisy(rate, seed);
                let mut alone = Tp::new(2);
                strpred::run(&mut alone, y.iter().copied());
                let states = alone.state_count();
                Wrapped { changed, states, tp: three(Tp::new(2), &y), p3: three(P3::new(&[2]), &y) }
            }
        })
        .collect();
    let rows = parallel(jobs);

    println!("### TP and P³ as the base");
    println!();
    println!(
        "Sequences of {n} symbols that are automatic in base 2, with TP in base 2 and P³ over {{2}} alone and \
         as the base of the vote of `strpred::noise`, at most 4 and at most 16 hypotheses. The states are those \
         that TP alone holds at the end, over all its depths. The last two columns are the mistakes beyond \
         those without noise, for each changed symbol, of TP alone and of the tolerant LZP of the first table."
    );
    println!();
    println!(
        "| sequence | changed | symbols changed | TP(2) | tolerant, width 4 | width 16 | states of TP(2) | \
         P³({{2}}) | tolerant, width 4 | width 16 | TP(2), for each changed symbol | tolerant LZP |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for (i, case) in cases.iter().enumerate() {
        // The tolerant LZP on the same sequences, for the last column.
        let lzp: Vec<u64> = RATES
            .iter()
            .map(|&(rate, _)| {
                let (y, _) = case.noisy(rate, seed);
                mistakes_of(Tolerant::new(RlbwtLzp::new()), &y)
            })
            .collect();
        for (j, &(_, rate)) in RATES.iter().enumerate() {
            let (clean, row) = (&rows[RATES.len() * i], &rows[RATES.len() * i + j]);
            let each = |noisy: u64, clean: u64| match row.changed {
                0 => "-".to_string(),
                changed => format!("{:.2}", (noisy as f64 - clean as f64) / changed as f64),
            };
            println!(
                "| {} | {rate} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                case.name,
                row.changed,
                row.tp[0],
                row.tp[1],
                row.tp[2],
                row.states,
                row.p3[0],
                row.p3[1],
                row.p3[2],
                each(row.tp[0], clean.tp[0]),
                each(lzp[j], lzp[0]),
            );
        }
    }
    println!();
}

/// A predictor that makes the guesses that another one made.
#[derive(Debug, Clone)]
struct Replay {
    guesses: Arc<Vec<Option<Symbol>>>,
    at: usize,
}

impl Replay {
    fn new(guesses: Vec<Option<Symbol>>) -> Self {
        Replay { guesses: Arc::new(guesses), at: 0 }
    }
}

impl Predictor for Replay {
    fn predict(&self) -> Option<Symbol> {
        self.guesses.get(self.at).copied().flatten()
    }
    fn update(&mut self, _: Symbol) {
        self.at += 1;
    }
}

/// A random exact layered zipline program over the arities 2 and 3, of
/// length at least `n`, with `width` vertices in every layer (as in
/// `digits_report`).
fn mixed_radix_program(n: u64, width: u32, seed: u64) -> LayeredZlp {
    let mut rng = SplitMix64::new(seed);
    let mut profile = Vec::new();
    let mut length = 1u64;
    while length < n {
        let r = [2, 3][rng.below(2) as usize];
        profile.push(r);
        length *= r;
    }
    LayeredZlp::random_stable(&profile, width, 2, &mut rng)
}

fn table_votes(n: usize, seed: u64) {
    let irregular = mixed_radix_program(n as u64, 6, 0);
    let cases = [
        Case::new("Thue-Morse", 2, seq::take(seq::thue_morse, n)),
        Case::new("Fibonacci", 2, seq::fibonacci_word(n)),
        Case::new("period 7", 2, seq::periodic(&[0, 1, 1, 0, 1, 1, 0], n)),
        Case::new(MIXED_RADIX, 2, seq::take(|t| irregular.at(t), n)),
        Case::new("shift register x^16 + x^5 + x^3 + x^2 + 1", 2, shift_register(16, &[5, 3, 2, 0], n)),
    ];
    // (changed, LZP, P³, BM, vote, tolerant LZP, tolerant BM, vote, its bound)
    type Row = (u64, [u64; 7], f64);
    let jobs: Vec<_> = cases
        .iter()
        .flat_map(|case| RATES.iter().map(move |&(rate, _)| (case.clone(), rate)))
        .map(|(case, rate)| {
            move || -> Row {
                let (y, changed) = case.noisy(rate, seed);
                let bm = || BerlekampMassey::with_cap(case.sigma, BM_CAP);
                let lzp = guesses_of(RlbwtLzp::new(), &y);
                let p3 = guesses_of(P3::new(&[2, 3]), &y);
                let register = guesses_of(bm(), &y);
                let tolerant_lzp = guesses_of(Tolerant::new(RlbwtLzp::new()), &y);
                let tolerant_bm = guesses_of(Tolerant::new(bm()), &y);
                let counts = [&lzp, &p3, &register, &tolerant_lzp, &tolerant_bm].map(|guesses| wrong(guesses, &y));
                // The experts of a vote guess what they guess alone, so the
                // votes can be taken over the guesses that were made.
                let vote = |experts: [&Vec<Option<Symbol>>; 3]| {
                    let mut vote = WeightedMajority::new();
                    for guesses in experts {
                        vote = vote.with(Replay::new(guesses.clone()));
                    }
                    let mistakes = strpred::run(&mut vote, y.iter().copied()).mistakes;
                    let bound = wm::mistake_bound(3, vote.penalty_bits(), vote.best());
                    assert!(mistakes as f64 <= bound + 1e-9, "the bound of the vote fails");
                    (mistakes, bound)
                };
                let (plain, _) = vote([&lzp, &p3, &register]);
                let (tolerant, bound) = vote([&tolerant_lzp, &p3, &tolerant_bm]);
                (changed, [counts[0], counts[1], counts[2], plain, counts[3], counts[4], tolerant], bound)
            }
        })
        .collect();
    let rows = parallel(jobs);

    println!("### Votes");
    println!();
    println!(
        "The vote of `strpred::wm` over LZP, P³({{2,3}}) and Berlekamp-Massey (BM) with a register of at most \
         {BM_CAP} cells, and the vote over the tolerant LZP, the same P³ and the tolerant BM, on {n} symbols. \
         The bound is that of the second vote, `2.41 (min + log₂ 3)` for the least number of mistakes among \
         its three experts; it is asserted."
    );
    println!();
    println!(
        "| sequence | changed | symbols changed | LZP | P³({{2,3}}) | BM | their vote | tolerant LZP | tolerant BM | \
         vote with the tolerant ones | its bound |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for (i, case) in cases.iter().enumerate() {
        for (j, &(_, rate)) in RATES.iter().enumerate() {
            let (changed, m, bound) = &rows[RATES.len() * i + j];
            println!(
                "| {} | {rate} | {changed} | {} | {} | {} | {} | {} | {} | {} | {bound:.0} |",
                case.name, m[0], m[1], m[2], m[3], m[4], m[5], m[6]
            );
        }
    }
    println!();
}

fn table_parameters(n: usize) {
    const SEEDS: [u64; 3] = [1, 2, 3];
    let (width, penalty, patience, cap) =
        (noise::DEFAULT_WIDTH, noise::DEFAULT_PENALTY_BITS, noise::DEFAULT_PATIENCE, noise::DEFAULT_CAP);
    // (name, width, penalty, patience, cap); a width of 1 is LZP itself.
    let mut settings: Vec<(String, usize, u32, u32, u32)> = vec![
        ("LZP".into(), 1, penalty, patience, cap),
        (format!("**width {width}, {penalty} bits, patience {patience}, cap {cap}**"), width, penalty, patience, cap),
    ];
    for other in [2, 4, 8, 32, 64] {
        settings.push((format!("width {other}"), other, penalty, patience, cap));
    }
    for other in [1, 3] {
        let bits = if other == 1 { "bit" } else { "bits" };
        settings.push((format!("{other} {bits} for a disagreement"), width, other, patience, cap));
    }
    for other in [0, 2, 4, 16, 32] {
        settings.push((format!("patience {other}"), width, penalty, other, cap));
    }
    for other in [2, 4, 6] {
        settings.push((format!("cap {other}"), width, penalty, patience, other));
    }
    let cases = cases(n);
    // For every setting, rate, seed and sequence: the mistakes.
    let jobs: Vec<_> = settings
        .iter()
        .flat_map(|setting| RATES.iter().map(move |&(rate, _)| (setting.clone(), rate)))
        .flat_map(|job| SEEDS.iter().map(move |&seed| (job.clone(), seed)))
        .flat_map(|job| cases.iter().map(move |case| (job.clone(), case.clone())))
        .map(|((((_, width, penalty, patience, cap), rate), seed), case)| {
            move || {
                let (y, _) = case.noisy(rate, seed);
                let lzp = mistakes_of(RlbwtLzp::new(), &y);
                let tolerant = Tolerant::with_parameters(RlbwtLzp::new(), width, penalty, patience, cap);
                tolerant_of(tolerant, &y, lzp).0
            }
        })
        .collect();
    let per_rate = SEEDS.len() * cases.len();
    let mistakes = parallel(jobs);
    // The same for m + k.
    let mut floors = [0u64; RATES.len()];
    for case in &cases {
        let clean = mistakes_of(RlbwtLzp::new(), &case.clean);
        for (j, &(rate, _)) in RATES.iter().enumerate() {
            for seed in SEEDS {
                floors[j] += clean + case.noisy(rate, seed).1;
            }
        }
    }

    println!("### The parameters");
    println!();
    println!(
        "Mistakes of the tolerant LZP on the eight sequences of the tables above, {n} symbols each, summed \
         over three seeds of the noise. The first row is what the hypothesis that believes the sequence \
         without its noise pays, `m + k`; in bold, the parameters of `Tolerant::new`; every other row \
         changes one of them."
    );
    println!();
    println!("| | no noise | 0.1% | 1% | 5% |");
    println!("|---|--:|--:|--:|--:|");
    println!("| m + k | {} | {} | {} | {} |", floors[0], floors[1], floors[2], floors[3]);
    for (s, (name, ..)) in settings.iter().enumerate() {
        let mut line = format!("| {name} |");
        for (j, &floor) in floors.iter().enumerate() {
            let start = (s * RATES.len() + j) * per_rate;
            let total: u64 = mistakes[start..start + per_rate].iter().sum();
            line += &format!(" {total} ({:.2}) |", total as f64 / floor as f64);
        }
        println!("{line}");
    }
    println!();
}

fn table_time(n: usize, seed: u64) {
    let cases = [
        Case::new("Thue-Morse", 2, seq::take(seq::thue_morse, n)),
        Case::new("period 100, 5 symbols", 5, seq::periodic(&seq::random(5, 7, 100), n)),
        Case::new("shift register x^16 + x^5 + x^3 + x^2 + 1", 2, shift_register(16, &[5, 3, 2, 0], n)),
    ];
    fn time<P: Predictor>(predictor: P, y: &[Symbol]) -> String {
        let started = Instant::now();
        mistakes_of(predictor, y);
        format!("{:.2}", started.elapsed().as_secs_f64() * 1e6 / y.len() as f64)
    }
    println!("### Time");
    println!();
    println!(
        "Microseconds per symbol on {n} symbols, one run at a time. A round of the tolerant predictor costs \
         `width` updates of the base, and a copy of its state for every hypothesis that splits and is kept."
    );
    println!();
    println!(
        "| sequence | changed | LZP | tolerant LZP, width 4 | width 16 | width 64 | BM, cap {BM_CAP} | \
         tolerant BM, width 16 |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|");
    for case in &cases {
        for (rate, name) in RATES {
            let (y, _) = case.noisy(rate, seed);
            let bm = || BerlekampMassey::with_cap(bm_field(case.sigma), BM_CAP);
            println!(
                "| {} | {name} | {} | {} | {} | {} | {} | {} |",
                case.name,
                time(RlbwtLzp::new(), &y),
                time(Tolerant::with_width(RlbwtLzp::new(), 4), &y),
                time(Tolerant::with_width(RlbwtLzp::new(), 16), &y),
                time(Tolerant::with_width(RlbwtLzp::new(), 64), &y),
                time(bm(), &y),
                time(Tolerant::new(bm()), &y),
            );
        }
    }
    println!();
}

/// The smallest prime that is at least the size of the alphabet.
fn bm_field(sigma: u32) -> u32 {
    (sigma.max(2)..).find(|&p| bm::is_prime(p)).expect("a prime")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|k| args.get(k + 1)).cloned();
    let exp: u32 = flag("--exp").map_or(14, |v| v.parse().expect("--exp takes an integer"));
    let seed: u64 = flag("--seed").map_or(1, |v| v.parse().expect("--seed takes an integer"));
    let only: Option<u32> = flag("--table").map(|v| v.parse().expect("--table takes a number from 1 to 8"));
    assert!((8..=20).contains(&exp), "--exp must be between 8 and 20");
    assert!(only.is_none_or(|k| (1..=8).contains(&k)), "--table takes a number from 1 to 8");
    let n = 1usize << exp;
    let wanted = |k: u32| only.is_none_or(|o| o == k);
    if wanted(1) {
        table_degrade(n, seed);
    }
    if wanted(2) {
        table_tolerant(&cases(n), "The tolerant LZP", "", "all eight", n, seed);
    }
    if wanted(3) {
        table_tolerant(
            &other_cases(n),
            "Sequences that had no part in the design",
            "The table above, for nine sequences that were not looked at while the rule of `strpred::noise` and \
             its parameters were chosen. ",
            "all nine",
            n,
            seed,
        );
    }
    if wanted(4) {
        table_registers(n, seed);
    }
    if wanted(5) {
        table_bases(n, seed);
    }
    if wanted(6) {
        table_votes(n, seed);
    }
    if wanted(7) {
        table_parameters(n);
    }
    if wanted(8) {
        table_time(n, seed);
    }
}
