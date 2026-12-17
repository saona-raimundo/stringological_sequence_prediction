//! Experiments on Arithmetic-Copy Plurality ([`strpred::acp`]): ACP over its
//! default step pairs, and LZ-ACP, which is ACP for the pair `(1, 1)` alone
//! on the run-length BWT.
//!
//! ```text
//! cargo run --release --bin acp_report -- [--exp E] [--max-exp A] [--threads T] [--table K] [--files FILE...]
//! ```
//!
//! Eight tables are printed (or the `K`-th one only):
//!
//! 1. the mistakes of LZP, P³, LZ-ACP, ACP and two votes on prefixes of
//!    length about `2^E` (default `E = 16`): the twelve sequences of
//!    `digits_report`, and fourteen with other kinds of structure;
//! 2. random members of classes, which had no part in the choice of the step
//!    pairs: the least, the mean and the largest number of mistakes over
//!    eight seeds, on `2^E` symbols;
//! 3. ACP on automatic sequences, for prefixes of length up to `10^A`
//!    (default 6), with the bounds of Theorem 1 of the module that follow
//!    from the kernel (Proposition 2) and from LZ77, both asserted;
//! 4. LZ-ACP next to LZP for prefixes of length up to `10^A`, with its
//!    bound, asserted;
//! 5. the sequences of the first and of the third table of NOISE.md at its
//!    four rates of noise: LZP, LZ-ACP and ACP, alone and as the base of the
//!    tolerant vote of [`strpred::noise`];
//! 6. time and memory on random symbols, the worst case;
//! 7. the time per symbol with noise, on the sequences of the last table of
//!    `noise_report`, one run at a time;
//! 8. random members of some of the classes of table 2, from other seeds, and
//!    six automatic sequences, with eight seeds of the noise: the tolerant LZP,
//!    TP and P³ with their parameters told, and the tolerant ACP, on 16384
//!    symbols.
//!
//! With `--files`, only the error rates and the times on these files, read as
//! bytes: of LZP, LZM, and LZ-ACP with each kind of start.
#![forbid(unsafe_code)]

use std::ops::RangeInclusive;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use strpred::acp::{self, Acp, RlbwtAcp, Starts};
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::noise::Tolerant;
use strpred::p3::P3;
use strpred::predictor::lz_mistake_bound;
use strpred::rng::SplitMix64;
use strpred::seq::{self, Dfao, LayeredZlp, Sturmian};
use strpred::tp::Tp;
use strpred::wm::WeightedMajority;
use strpred::{Predictor, Symbol, lz77};

type Job<'a, T> = Box<dyn FnOnce() -> T + Send + 'a>;

/// Runs the jobs on `threads` threads and returns their results in order.
fn parallel<T: Send>(threads: usize, jobs: Vec<Job<'_, T>>) -> Vec<T> {
    let mut queue: Vec<_> = jobs.into_iter().enumerate().collect();
    queue.reverse();
    let queue = Mutex::new(queue);
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads {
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

/// The predictors of the tables, by name.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Who {
    Lzp,
    Lzm,
    /// TP in a given base.
    Tp(u32),
    /// P³ over given arities.
    P3(&'static [u64]),
    LzAcp(Starts),
    Acp,
    TolerantLzp,
    TolerantLzAcp,
    TolerantAcp,
}

/// TP is stopped when a depth holds more states than this.
const TP_GIVES_UP: usize = 4000;

impl Who {
    fn predictor(self) -> Box<dyn Predictor> {
        match self {
            Who::Lzp => Box::new(RlbwtLzp::new()),
            Who::Lzm => Box::new(RlbwtLzm::new()),
            Who::Tp(k) => Box::new(Tp::new(k)),
            Who::P3(arities) => Box::new(P3::new(arities)),
            Who::LzAcp(starts) => Box::new(RlbwtAcp::new().with_starts(starts)),
            Who::Acp => Box::new(Acp::new()),
            Who::TolerantLzp => Box::new(Tolerant::new(RlbwtLzp::new())),
            Who::TolerantLzAcp => Box::new(Tolerant::new(RlbwtAcp::new())),
            Who::TolerantAcp => Box::new(Tolerant::new(Acp::new())),
        }
    }
}

/// A run of a predictor over a sequence.
#[derive(Debug, Clone, Copy)]
struct Run {
    /// `None` for TP when it was stopped.
    mistakes: Option<u64>,
    time: Duration,
    /// For ACP, the pairs that it did not drop.
    pairs: Option<usize>,
}

fn play_all(who: Who, x: &[Symbol]) -> Run {
    let started = Instant::now();
    let (mistakes, pairs) = match who {
        Who::Tp(k) => {
            let (mut tp, mut mistakes) = (Tp::new(k), Some(0));
            for &c in x {
                mistakes = mistakes.map(|m| m + u64::from(tp.predict() != Some(c)));
                tp.update(c);
                if tp.width() > TP_GIVES_UP {
                    mistakes = None;
                    break;
                }
            }
            (mistakes, None)
        }
        Who::Acp => {
            let mut acp = Acp::new();
            let stats = strpred::run(&mut acp, x.iter().copied());
            (Some(stats.mistakes), Some(acp.steps().len()))
        }
        _ => (Some(strpred::run(&mut *who.predictor(), x.iter().copied()).mistakes), None),
    };
    Run { mistakes, time: started.elapsed(), pairs }
}

/// What a predictor guessed before every symbol, as a predictor that makes
/// the same guesses again. An expert guesses inside a vote what it guesses
/// alone (`tests/wm.rs`), so a vote over recordings is the vote over the
/// predictors, and P³, which takes by far the longest, runs only once.
#[derive(Debug, Clone)]
struct Recording {
    guesses: Arc<[Option<Symbol>]>,
    at: usize,
}

impl Recording {
    fn new(who: Who, x: &[Symbol]) -> Self {
        let mut predictor = who.predictor();
        let guesses = x.iter().map(|&c| {
            let guess = predictor.predict();
            predictor.update(c);
            guess
        });
        Recording { guesses: guesses.collect(), at: 0 }
    }

    fn mistakes(&self, x: &[Symbol]) -> u64 {
        self.guesses.iter().zip(x).filter(|(guess, c)| **guess != Some(**c)).count() as u64
    }
}

impl Predictor for Recording {
    fn predict(&self) -> Option<Symbol> {
        self.guesses.get(self.at).copied().flatten()
    }

    fn update(&mut self, _: Symbol) {
        self.at += 1;
    }
}

fn cell(mistakes: Option<u64>) -> String {
    mistakes.map_or_else(|| "-".to_owned(), |m| m.to_string())
}

/// The outputs of an automaton that reads 40 digits of the position, the
/// least significant one first.
fn automaton(automaton: Dfao, n: usize) -> Vec<Symbol> {
    seq::take(|t| automaton.eval_lsd(t, 40), n)
}

/// The value of a random layered zipline program over two arities, as in
/// `digits_report`, cut to `n` symbols.
fn mixed_radix(arities: [u64; 2], n: usize, width: u32, alternating: bool, seed: u64) -> Vec<Symbol> {
    let mut rng = SplitMix64::new(seed);
    let mut profile = Vec::new();
    let mut length = 1u64;
    while length < n as u64 {
        let r = arities[if alternating { profile.len() % 2 } else { rng.below(2) as usize }];
        profile.push(r);
        length *= r;
    }
    let program = LayeredZlp::random_stable(&profile, width, 2, &mut rng);
    seq::take(|t| program.at(t), n)
}

/// One symbol of each word in turn.
fn interleave(words: &[Vec<Symbol>], n: usize) -> Vec<Symbol> {
    (0..n).map(|t| words[t % words.len()][t / words.len()]).collect()
}

/// `x` with `k` random bits inserted at random places, cut to its length.
fn with_insertions(x: &[Symbol], k: usize, seed: u64) -> Vec<Symbol> {
    let mut rng = SplitMix64::new(seed);
    let mut places: Vec<usize> = (0..k).map(|_| rng.below(x.len() as u64) as usize).collect();
    places.sort_unstable();
    let mut out = Vec::with_capacity(x.len() + k);
    let mut places = places.into_iter().peekable();
    for (t, &c) in x.iter().enumerate() {
        while places.next_if_eq(&t).is_some() {
            out.push(rng.below(2) as Symbol);
        }
        out.push(c);
    }
    out.truncate(x.len());
    out
}

/// Records of `width` bits, each with the next value of a counter, most
/// significant bit first.
fn counter(width: usize, start: usize, n: usize) -> Vec<Symbol> {
    (0..n).map(|t| ((start + t / width) >> (width - 1 - t % width) & 1) as Symbol).collect()
}

/// The sequences of the first table of `digits_report`.
fn twelve(exp: u32) -> Vec<(String, Vec<Symbol>)> {
    let n = 1usize << exp;
    let d = exp / 2;
    vec![
        ("period 7".into(), seq::periodic(&[0, 1, 1, 0, 2, 1, 0], n)),
        ("Fibonacci".into(), seq::fibonacci_word(n)),
        ("Thue-Morse".into(), seq::take(seq::thue_morse, n)),
        ("Rudin-Shapiro".into(), seq::take(seq::rudin_shapiro, n)),
        ("Cantor".into(), automaton(Dfao::cantor(), n)),
        ("digit sum base 6, mod 2".into(), automaton(Dfao::digit_sum(6, 2), n)),
        (format!("Example D.1, v_{d}"), seq::take(seq::example_d1_rtl(d), 1 << (2 * d))),
        (format!("Example D.1, u_{d}"), seq::take(seq::example_d1_ltr(d), 1 << (2 * d))),
        ("random automaton, base 2, 8 states".into(), automaton(Dfao::random(2, 8, 2, &mut SplitMix64::new(0)), n)),
        ("mixed radix 2, 3, 2, 3, ..., width 6".into(), mixed_radix([2, 3], n, 6, true, 0)),
        ("mixed radix, irregular 2s and 3s, width 6".into(), mixed_radix([2, 3], n, 6, false, 0)),
        ("random bits".into(), seq::random(2, 2026, n.min(4096))),
    ]
}

/// Other kinds of structure: interleaved sequences and records, sequences
/// that do not start at the position 0 or are made of pieces, and classical
/// words; with the arities for P³. Those are the prime factors of the number
/// of columns, and 2 for what is in them; 2 and 3 for the last two words,
/// which no arities fit.
fn others(exp: u32) -> Vec<(String, Vec<Symbol>, &'static [u64])> {
    let n = 1usize << exp;
    let fibonacci = seq::fibonacci_word(n);
    let thue_morse = seq::take(seq::thue_morse, n);
    let rudin_shapiro = seq::take(seq::rudin_shapiro, n);
    let paperfolding = seq::take(seq::paperfolding, n);
    let periods: Vec<Vec<Symbol>> =
        [3, 5, 7, 11, 13].iter().map(|&p| seq::periodic(&seq::random(2, p as u64, p), n)).collect();
    let preamble = seq::random(2, 5, 100);
    let quarters = [&thue_morse, &rudin_shapiro, &fibonacci, &paperfolding].map(|x| &x[..n / 4]).concat();
    vec![
        (
            "Thue-Morse and Fibonacci, interleaved".into(),
            interleave(&[fibonacci.clone(), thue_morse.clone()], n),
            &[2][..],
        ),
        (
            "Thue-Morse, Rudin-Shapiro and paperfolding, interleaved".into(),
            interleave(&[thue_morse.clone(), rudin_shapiro.clone(), paperfolding.clone()], n),
            &[2, 3],
        ),
        ("periods 3, 5, 7, 11, 13, interleaved".into(), interleave(&periods, n), &[2, 5]),
        ("100 random bits, then Thue-Morse".into(), [&preamble[..], &thue_morse[..n - 100]].concat(), &[2]),
        ("100 random bits, then Rudin-Shapiro".into(), [&preamble[..], &rudin_shapiro[..n - 100]].concat(), &[2]),
        ("Thue-Morse with 8 insertions".into(), with_insertions(&thue_morse, 8, 1), &[2]),
        ("Rudin-Shapiro with 8 insertions".into(), with_insertions(&rudin_shapiro, 8, 1), &[2]),
        ("Thue-Morse, Rudin-Shapiro, Fibonacci, paperfolding, a quarter each".into(), quarters, &[2]),
        ("a counter in records of 12 bits".into(), counter(12, 1000, n), &[2, 3]),
        ("a counter in records of 16 bits".into(), counter(16, 40_000, n), &[2]),
        ("a counter in records of 40 bits".into(), counter(40, 1_000_000, n), &[2, 5]),
        ("binary Champernowne".into(), seq::champernowne(2, n), &[2]),
        ("Tribonacci".into(), seq::tribonacci_word(n), &[2, 3]),
        ("quadratic growth, a b bc bcc ...".into(), seq::quadratic_growth_word(n), &[2, 3]),
    ]
}

fn table_sequences(exp: u32, threads: usize) {
    println!("### The kinds of sequences\n");
    println!(
        "Mistakes on the first 2^{exp} symbols (fewer for the random bits). P³ has the arities of the third column: 2 and 3 for the first twelve and the last two, and for the others the prime factors of the number of columns, and 2. The time is that of ACP alone, one run at a time, and the last column the pairs that it did not drop.\n"
    );
    let names = ["LZP", "P³", "LZ-ACP", "LZ-ACP, doubling starts", "**ACP**"];
    let votes = [([0, 1], "vote of LZP and P³"), ([4, 1], "vote of ACP and P³")];
    let columns: Vec<&str> = names.into_iter().chain(votes.map(|v| v.1)).collect();
    println!("| sequence | n | arities of P³ | z | {} | ACP, µs/symbol | pairs left |", columns.join(" | "));
    println!("|---|--:|---|--:|{}--:|--:|", "--:|".repeat(columns.len()));
    let first = twelve(exp).into_iter().map(|(name, x)| (name, x, &[2, 3][..]));
    let rows: Vec<(String, Vec<Symbol>, &'static [u64])> = first.chain(others(exp)).collect();
    let mut jobs: Vec<Job<'_, Recording>> = Vec::new();
    for (name, x, arities) in &rows {
        let [plain, doubling] = [Starts::Mistakes, Starts::Doubling].map(Who::LzAcp);
        for who in [Who::Lzp, Who::P3(arities), plain, doubling, Who::Acp] {
            jobs.push(Box::new(move || {
                let started = Instant::now();
                let recording = Recording::new(who, x);
                // P³ may take minutes: say how far the table is.
                eprintln!("{name}: {who:?}: {} in {:.1?}", recording.mistakes(x), started.elapsed());
                recording
            }));
        }
    }
    let results = parallel(threads, jobs);
    for ((name, x, arities), runs) in rows.iter().zip(results.chunks(names.len())) {
        let vote = |experts: [usize; 2]| {
            let [first, second] = experts.map(|k| runs[k].clone());
            strpred::run(&mut WeightedMajority::new().with(first).with(second), x.iter().copied()).mistakes
        };
        let cells = runs.iter().map(|run| run.mistakes(x)).chain(votes.iter().map(|v| vote(v.0)));
        let cells: Vec<String> = cells.map(|m| m.to_string()).collect();
        let acp = play_all(Who::Acp, x);
        assert_eq!(acp.mistakes, Some(runs[4].mistakes(x)), "{name}: the same run twice");
        println!(
            "| {name} | {} | {} | {} | {} | {:.1} | {} |",
            x.len(),
            arities.iter().map(u64::to_string).collect::<Vec<_>>().join(", "),
            lz77::complexity(x),
            cells.join(" | "),
            1e6 * acp.time.as_secs_f64() / x.len() as f64,
            acp.pairs.expect("the pairs of ACP"),
        );
    }
    println!();
}

/// A random automaton over two symbols; constant sequences, and those that
/// become periodic at once, are skipped.
fn random_automatic(k: u32, states: u32, seed: u64, n: usize) -> Vec<Symbol> {
    let mut rng = SplitMix64::new(seed);
    loop {
        let x = automaton(Dfao::random(k, states, 2, &mut rng), n);
        if lz77::complexity(&x) >= 20 {
            return x;
        }
    }
}

/// The eight random sequences of a class, the base that TP is told, and the
/// arities that P³ is told.
type Class = (String, Vec<Vec<Symbol>>, Option<u32>, Option<&'static [u64]>);

/// Classes of random sequences, one from each seed. The seeds of tables 2 and 8
/// were not used for anything else: change them after a change of the default
/// step pairs that they led to.
fn classes(n: usize, seeds: RangeInclusive<u64>) -> Vec<Class> {
    let eight = |f: &dyn Fn(u64) -> Vec<Symbol>| seeds.clone().map(f).collect::<Vec<_>>();
    let mut classes: Vec<Class> = Vec::new();
    for (k, states) in [(2, 6), (2, 12), (3, 6), (5, 6), (6, 6), (7, 6), (10, 6), (12, 6), (16, 6), (17, 6)] {
        let name = format!("automaton, base {k}, {states} states");
        classes.push((name, eight(&|seed| random_automatic(k, states, seed, n)), Some(k), None));
    }
    for d in [3usize, 6, 12, 24, 40] {
        let columns = |seed: u64| {
            let columns: Vec<Vec<Symbol>> =
                (0..d as u64).map(|c| random_automatic(2, 4, 1000 * seed + c, n / d + 1)).collect();
            interleave(&columns, n)
        };
        // As a layered program: the number of the column, then the base-2 digits.
        let told: &[u64] = if d == 40 { &[2, 5] } else { &[2, 3] };
        classes.push((format!("{d} automata, base 2, 4 states, interleaved"), eight(&columns), None, Some(told)));
    }
    for (arities, told, alternating, how) in [
        ([2, 3], &[2u64, 3][..], true, "alternating"),
        ([2, 3], &[2, 3], false, "irregular"),
        ([3, 5], &[3, 5], true, "alternating"),
        ([5, 7], &[5, 7], false, "irregular"),
    ] {
        let name = format!("mixed radix {} and {}, {how}, width 6", arities[0], arities[1]);
        classes.push((name, eight(&|seed| mixed_radix(arities, n, 6, alternating, seed)), None, Some(told)));
    }
    classes.push((
        "Sturmian, random slope".into(),
        eight(&|seed| {
            let mut rng = SplitMix64::new(seed);
            let slope: Vec<u64> = (0..64).map(|_| 1 + rng.below(4)).collect();
            let word = Sturmian::new(move |j| slope[j % 64], n as u64);
            seq::take(|t| word.at(t), n)
        }),
        None,
        None,
    ));
    classes
}

fn table_classes(exp: u32, threads: usize) {
    println!("### Random members of classes\n");
    println!(
        "Least, mean and largest number of mistakes on the first 2^{exp} symbols over eight random members of each class. None of them was looked at before the step pairs of ACP were chosen. TP is told the base and P³ the arities, for interleaved automata those of their number and 2; a dash where it does not apply. ACP is told nothing. Its steps above 32 are powers of the bases up to 16 and products of 2 and 3: base 17 and the radices 3, 5 and 7 would need others.\n"
    );
    let classes = classes(1 << exp, 301..=308);
    let columns = |tp: Option<u32>, p3: Option<&'static [u64]>| {
        [Some(Who::Lzp), tp.map(Who::Tp), p3.map(Who::P3), Some(Who::LzAcp(Starts::Mistakes)), Some(Who::Acp)]
    };
    println!("| class | LZP | TP, told the base | P³, told the arities | LZ-ACP | **ACP** |");
    println!("|---|--:|--:|--:|--:|--:|");
    let mut jobs: Vec<Job<'_, Option<u64>>> = Vec::new();
    for (_, members, tp, p3) in &classes {
        for who in columns(*tp, *p3) {
            for x in members {
                jobs.push(Box::new(move || who.and_then(|who| play_all(who, x).mistakes)));
            }
        }
    }
    let results = parallel(threads, jobs);
    for ((name, members, ..), cells) in classes.iter().zip(results.chunks(8 * 5)) {
        let cells: Vec<String> = cells.chunks(members.len()).map(spread).collect();
        println!("| {name} | {} |", cells.join(" | "));
    }
    println!();
}

fn power_of_ten(exp: u32) -> String {
    format!(
        "10{}",
        exp.to_string().chars().map(|d| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(d as usize - 48).unwrap()).collect::<String>()
    )
}

/// Runs a predictor over the symbols `from..n` of a sequence; returns the
/// mistakes and the time spent in the predictor.
fn play(predictor: &mut dyn Predictor, f: &dyn Fn(u64) -> Symbol, from: u64, n: u64) -> (u64, Duration) {
    let (mut mistakes, mut elapsed) = (0, Duration::ZERO);
    let mut buffer: Vec<Symbol> = Vec::with_capacity(1 << 14);
    let mut t = from;
    while t < n {
        buffer.clear();
        buffer.extend((t..n.min(t + (1 << 14))).map(f));
        let started = Instant::now();
        for &c in &buffer {
            mistakes += u64::from(predictor.predict() != Some(c));
            predictor.update(c);
        }
        elapsed += started.elapsed();
        t += buffer.len() as u64;
    }
    (mistakes, elapsed)
}

type Formula = Box<dyn Fn(u64) -> Symbol + Send>;

/// Table 3. `s` is the number of elements of the `k`-kernel: Proposition 2
/// gives a representation with `s (k - 1) + 1` literals and as many
/// equations, whose steps are among the default ones (both are checked by
/// `tests/acp.rs`).
fn table_automatic(max_exp: u32, threads: usize) {
    println!("### ACP on automatic sequences\n");
    println!(
        "`s` is the number of elements of the `k`-kernel. The bounds are those of Theorem 1 of `src/acp/mod.rs` at the last length: from the kernel (Proposition 2) and from the LZ77 phrases. `sets` is the number of sets of sources, over the {} pairs, at the end.\n",
        acp::default_steps().len()
    );
    let exps: Vec<u32> = (3..=max_exp).collect();
    let last = power_of_ten(max_exp);
    println!(
        "| sequence | k | s | {} | bound from the kernel | from LZ77 | sets | memory | µs/symbol |",
        exps.iter().map(|&e| format!("mistakes at {}", power_of_ten(e))).collect::<Vec<_>>().join(" | ")
    );
    println!("|---|--:|--:|{}--:|--:|--:|--:|--:|", "--:|".repeat(exps.len()));
    let of = |automaton: Dfao| -> Formula {
        Box::new(move |t| automaton.eval_lsd(t, if automaton.k == 2 { 40 } else { 24 }))
    };
    let cases: Vec<(&str, u64, u64, Formula)> = vec![
        ("Thue-Morse", 2, 2, Box::new(seq::thue_morse)),
        ("Rudin-Shapiro", 2, 4, Box::new(seq::rudin_shapiro)),
        ("period-doubling", 2, 4, Box::new(seq::period_doubling)),
        ("paperfolding", 2, 4, Box::new(seq::paperfolding)),
        ("Cantor", 3, 2, of(Dfao::cantor())),
        ("digit sum base 3, mod 5", 3, 5, of(Dfao::digit_sum(3, 5))),
        ("digit sum base 6, mod 2", 6, 2, of(Dfao::digit_sum(6, 2))),
        ("digit sum base 10, mod 7", 10, 7, of(Dfao::digit_sum(10, 7))),
    ];
    let jobs: Vec<Job<'_, String>> = cases
        .into_iter()
        .map(|(name, k, s, f)| {
            let exps = &exps;
            let job: Job<'_, String> = Box::new(move || {
                let mut acp = Acp::new();
                let (mut mistakes, mut from, mut elapsed, mut cells) = (0, 0, Duration::ZERO, Vec::new());
                let size = s * (k - 1) + 1;
                let pairs = acp.steps().len();
                let mut bounds = [0.0; 2];
                for &e in exps {
                    let n = 10u64.pow(e);
                    let (more, time) = play(&mut acp, &f, from, n);
                    (mistakes, from, elapsed) = (mistakes + more, n, elapsed + time);
                    // One literal for every symbol of the alphabet, and one
                    // equation for every phrase that copies.
                    let x: Vec<Symbol> = (0..n).map(&f).collect();
                    let phrases = lz77::complexity(&x) as u64;
                    let literals = x.iter().max().map_or(0, |&c| u64::from(c) + 1);
                    let bound = |l, e| acp::mistake_bound(l, e, pairs, Starts::Mistakes, n);
                    bounds = [bound(size, size), bound(literals, phrases - literals)];
                    assert!(mistakes as f64 <= bounds[0].min(bounds[1]), "{name}: {mistakes} at {n}");
                    assert_eq!(acp.steps().len(), pairs, "{name}: a pair was dropped, the bounds need not hold");
                    cells.push(mistakes.to_string());
                }
                format!(
                    "| {name} | {k} | {s} | {} | {:.0} | {:.0} | {} | {:.1} MB | {:.1} |",
                    cells.join(" | "),
                    bounds[0].floor(),
                    bounds[1].floor(),
                    acp.sets(),
                    acp.heap_bytes() as f64 / 1e6,
                    1e6 * elapsed.as_secs_f64() / from as f64,
                )
            });
            job
        })
        .collect();
    for line in parallel(threads, jobs) {
        println!("{line}");
    }
    println!("\nThe last columns are for {last} symbols.\n");
}

/// Table 4.
fn table_scale(max_exp: u32, threads: usize) {
    println!("### LZ-ACP at scale\n");
    println!(
        "LZ-ACP is ACP for the pair (1, 1) alone, on the run-length BWT; its bound is that of Theorem 1 for the LZ77 phrases. `contexts` is the length of its chain of intervals at the end.\n"
    );
    println!(
        "| sequence | n | z | LZP | LZ-ACP | its bound | doubling starts | contexts | BWT runs | ns/symbol: LZP | LZ-ACP | doubling starts |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    let sturmian = |f: fn(usize) -> u64| -> Formula {
        let word = Sturmian::new(f, 10u64.pow(max_exp));
        Box::new(move |t| word.at(t))
    };
    let cantor = Dfao::cantor();
    let cases: Vec<(&str, Formula)> = vec![
        ("period 7", Box::new(|t| [0, 1, 1, 0, 2, 1, 0][(t % 7) as usize])),
        ("Thue-Morse", Box::new(seq::thue_morse)),
        ("period-doubling", Box::new(seq::period_doubling)),
        ("Rudin-Shapiro", Box::new(seq::rudin_shapiro)),
        ("paperfolding", Box::new(seq::paperfolding)),
        ("Cantor", Box::new(move |t| cantor.eval_lsd(t, 24))),
        ("Fibonacci", sturmian(|j| if j == 1 { 2 } else { 1 })),
        ("Sturmian √2-1", sturmian(|_| 2)),
    ];
    let mut exps: Vec<u32> = (4..=max_exp).step_by(2).collect();
    if exps.last() != Some(&max_exp) {
        exps.push(max_exp);
    }
    let jobs: Vec<Job<'_, Vec<String>>> = cases
        .into_iter()
        .map(|(name, f)| {
            let exps = &exps;
            let job: Job<'_, Vec<String>> = Box::new(move || {
                let mut lzp = RlbwtLzp::new();
                let mut first = RlbwtAcp::new();
                let mut second = RlbwtAcp::new().with_starts(Starts::Doubling);
                let (mut from, mut totals) = (0, [(0u64, Duration::ZERO); 3]);
                let mut lines = Vec::new();
                for &e in exps {
                    let n = 10u64.pow(e);
                    let players: [&mut dyn Predictor; 3] = [&mut lzp, &mut first, &mut second];
                    for (total, player) in totals.iter_mut().zip(players) {
                        let (mistakes, time) = play(player, &f, from, n);
                        *total = (total.0 + mistakes, total.1 + time);
                    }
                    from = n;
                    // LZP counts the phrases.
                    let z = lzp.state().phrases();
                    assert!(totals[0].0 as f64 <= lz_mistake_bound(z, n), "{name}: the bound of LZP");
                    let literals = lzp.votes().len() as u64;
                    let bound = |starts| acp::mistake_bound(literals, z - literals, 1, starts, n);
                    assert!(totals[1].0 as f64 <= bound(Starts::Mistakes), "{name}: the bound of LZ-ACP");
                    assert!(totals[2].0 as f64 <= bound(Starts::Doubling), "{name}: with doubling starts");
                    assert_eq!(first.runs(), lzp.state().runs());
                    let ns = |total: (u64, Duration)| format!("{:.0}", 1e9 * total.1.as_secs_f64() / n as f64);
                    lines.push(format!(
                        "| {name} | {} | {z} | {} | {} | {:.0} | {} | {} | {} | {} | {} | {} |",
                        power_of_ten(e),
                        totals[0].0,
                        totals[1].0,
                        bound(Starts::Mistakes).floor(),
                        totals[2].0,
                        first.contexts().len(),
                        first.runs(),
                        ns(totals[0]),
                        ns(totals[1]),
                        ns(totals[2]),
                    ));
                }
                lines
            });
            job
        })
        .collect();
    for lines in parallel(threads, jobs) {
        for line in lines {
            println!("{line}");
        }
    }
    println!();
}

/// A name, the size of the alphabet, and the sequence.
type NoiseCase = (&'static str, u32, Vec<Symbol>);

/// The sequences of the first and of the third table of `noise_report`.
fn noise_cases(n: usize) -> [(&'static str, Vec<NoiseCase>); 2] {
    let silver = Sturmian::new(|_| 2, n as u64);
    let e = Sturmian::new(seq::quotients_of_e, n as u64);
    let half = n.ilog2().div_ceil(2);
    let first = vec![
        ("Thue-Morse", 2, seq::take(seq::thue_morse, n)),
        ("Rudin-Shapiro", 2, seq::take(seq::rudin_shapiro, n)),
        ("period-doubling", 2, seq::take(seq::period_doubling, n)),
        ("Fibonacci", 2, seq::fibonacci_word(n)),
        ("Tribonacci, 3 symbols", 3, seq::tribonacci_word(n)),
        ("period 7", 2, seq::periodic(&[0, 1, 1, 0, 1, 1, 0], n)),
        ("period 100, 5 symbols", 5, seq::periodic(&seq::random(5, 7, 100), n)),
        ("mixed radix, irregular 2s and 3s, width 6", 2, mixed_radix([2, 3], n, 6, false, 0)),
    ];
    let third = vec![
        ("paperfolding", 2, seq::take(seq::paperfolding, n)),
        ("Cantor", 2, automaton(Dfao::cantor(), n)),
        ("digit sum base 6, mod 2", 2, automaton(Dfao::digit_sum(6, 2), n)),
        ("Chacon", 2, seq::fixed_point(&[&[0, 0, 1, 0], &[1]], 0, n)),
        ("Sturmian √2-1", 2, seq::take(|t| silver.at(t), n)),
        ("Sturmian e-2", 2, seq::take(|t| e.at(t), n)),
        ("Example D.1, u", 2, seq::take(seq::example_d1_ltr(half), n)),
        ("quadratic growth, 3 symbols", 3, seq::quadratic_growth_word(n)),
        ("period 31, 3 symbols", 3, seq::periodic(&seq::random(3, 31, 31), n)),
    ];
    [("these eight", first), ("these nine", third)]
}

/// The rates of NOISE.md.
const RATES: [(f64, &str); 4] = [(0.0, "0"), (0.001, "0.1%"), (0.01, "1%"), (0.05, "5%")];

/// Table 5: the sequences, the rates and the seed of the first and of the
/// third table of `noise_report`.
fn table_noise(threads: usize) {
    println!("### With noise\n");
    println!(
        "Mistakes on the 16384 symbols of the first and of the third table of NOISE.md, of which the given share was changed. A tolerant predictor is the vote of `strpred::noise` with that base and at most 16 hypotheses. The nine sequences at the end had no part in the choices of `strpred::noise`. The step pairs of ACP were chosen on a list that has, without noise, six of the first eight sequences and five of the last nine, and three of the eight with 1% changed. Chacon, the two Sturmian words and the periods 31 and 100 are not on it.\n"
    );
    let n = 1 << 14;
    let columns = [
        (Who::Lzp, "LZP"),
        (Who::LzAcp(Starts::Mistakes), "LZ-ACP"),
        (Who::Acp, "ACP"),
        (Who::TolerantLzp, "tolerant LZP"),
        (Who::TolerantLzAcp, "tolerant LZ-ACP"),
        (Who::TolerantAcp, "**tolerant ACP**"),
    ];
    println!("| sequence | changed | symbols changed | {} |", columns.map(|c| c.1).join(" | "));
    println!("|---|--:|--:|{}", "--:|".repeat(columns.len()));
    for (group, cases) in noise_cases(n) {
        let noisy: Vec<(String, u64, Vec<Symbol>, usize)> = cases
            .iter()
            .flat_map(|(name, sigma, clean)| {
                RATES.iter().enumerate().map(move |(r, &(rate, shown))| {
                    let y = seq::with_noise(clean, *sigma, rate, 1);
                    let changed = clean.iter().zip(&y).filter(|(a, b)| a != b).count() as u64;
                    (format!("{name} | {shown}"), changed, y, r)
                })
            })
            .collect();
        let mut jobs: Vec<Job<'_, Run>> = Vec::new();
        for (_, _, y, _) in &noisy {
            for &(who, _) in &columns {
                jobs.push(Box::new(move || play_all(who, y)));
            }
        }
        let results = parallel(threads, jobs);
        let mut totals = vec![vec![(0, usize::MAX); columns.len()]; RATES.len()];
        let mut changes = [0; RATES.len()];
        for ((name, changed, _, r), runs) in noisy.iter().zip(results.chunks(columns.len())) {
            let cells: Vec<String> = runs.iter().map(|run| cell(run.mistakes)).collect();
            println!("| {name} | {changed} | {} |", cells.join(" | "));
            changes[*r] += changed;
            for (total, run) in totals[*r].iter_mut().zip(runs) {
                let least = run.pairs.map_or(total.1, |pairs| total.1.min(pairs));
                *total = (total.0 + run.mistakes.unwrap_or(0), least);
            }
        }
        for ((&(_, shown), changed), total) in RATES.iter().zip(changes).zip(&totals) {
            let sums: Vec<String> = total.iter().map(|t| t.0.to_string()).collect();
            println!("| **{group}** | {shown} | {changed} | {} |", sums.join(" | "));
        }
        for (&(_, shown), total) in RATES.iter().zip(&totals) {
            let least = |t: &(u64, usize)| if t.1 == usize::MAX { String::new() } else { t.1.to_string() };
            println!(
                "| pairs left, at least | {shown} | | {} |",
                total.iter().map(least).collect::<Vec<_>>().join(" | ")
            );
        }
    }
    println!();
}

/// Table 6.
fn table_cost(exp: u32) {
    println!("### The worst case: random symbols\n");
    println!("ACP drops its longest steps when its sources take more than 32 MiB and 1 KiB for every symbol.\n");
    println!("| symbols | n | ACP, µs/symbol | memory | pairs left | LZ-ACP, µs/symbol | memory | LZP, µs/symbol |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|");
    for (name, sigma) in [("2", 2), ("256", 256)] {
        for e in (exp.saturating_sub(6)..=exp).step_by(2) {
            let x = seq::random(sigma, 1, 1 << e);
            let micros = |d: Duration| 1e6 * d.as_secs_f64() / x.len() as f64;
            let (mut acp, mut lz) = (Acp::new(), RlbwtAcp::new());
            let started = Instant::now();
            strpred::run(&mut acp, x.iter().copied());
            let first = started.elapsed();
            let started = Instant::now();
            strpred::run(&mut lz, x.iter().copied());
            let second = started.elapsed();
            println!(
                "| {name} | {} | {:.1} | {:.1} MB | {} | {:.1} | {:.1} MB | {:.1} |",
                x.len(),
                micros(first),
                acp.heap_bytes() as f64 / 1e6,
                acp.steps().len(),
                micros(second),
                lz.heap_bytes() as f64 / 1e6,
                micros(play_all(Who::Lzp, &x).time),
            );
        }
    }
    println!();
}

/// The classes of table 8, by how their names begin.
const NOISY_CLASSES: [&str; 8] = [
    "automaton, base 2, 6",
    "automaton, base 2, 12",
    "automaton, base 3",
    "automaton, base 5",
    "automaton, base 10",
    "3 automata",
    "mixed radix 2 and 3, irregular",
    "Sturmian",
];

/// Table 8: what table 5 cannot say, because its sequences had a part in the
/// choices of ACP or of `strpred::noise`.
fn table_noisy_classes(threads: usize) {
    println!("### Random members of classes, with noise\n");
    println!(
        "Least, mean and largest number of mistakes on 2^14 symbols with the given share of the symbols changed: over eight random members of each class, from seeds that were not used before, each with another seed of the noise; and, in the last rows, over eight seeds of the noise for one sequence. TP is told the base and P³ the arities; a dash where it does not apply, or where TP was stopped at {TP_GIVES_UP} states for some digit. `m` is what the plain predictor makes without the noise.\n"
    );
    println!(
        "| class | changed | symbols changed | LZP, `m` | tolerant LZP | TP or P³, told | ACP, `m` | ACP | tolerant ACP |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|");
    let n = 1 << 14;
    let mut chosen: Vec<Class> = classes(n, 401..=408)
        .into_iter()
        .filter(|class| NOISY_CLASSES.iter().any(|name| class.0.starts_with(name)))
        .collect();
    assert_eq!(chosen.len(), NOISY_CLASSES.len());
    chosen.extend(
        [
            ("Thue-Morse", 2, seq::take(seq::thue_morse, n)),
            ("Rudin-Shapiro", 2, seq::take(seq::rudin_shapiro, n)),
            ("period-doubling", 2, seq::take(seq::period_doubling, n)),
            ("paperfolding", 2, seq::take(seq::paperfolding, n)),
            ("Cantor", 3, automaton(Dfao::cantor(), n)),
            ("digit sum base 6, mod 2", 6, automaton(Dfao::digit_sum(6, 2), n)),
        ]
        .map(|(name, base, x)| (name.to_owned(), vec![x; 8], Some(base), None)),
    );
    let rates = &RATES[2..];
    // For every class, rate and member: the clean sequence and the noisy one.
    let noisy: Vec<Vec<Symbol>> = chosen
        .iter()
        .flat_map(|(_, members, ..)| {
            rates.iter().flat_map(move |&(rate, _)| {
                members.iter().enumerate().map(move |(i, x)| seq::with_noise(x, 2, rate, 1 + i as u64))
            })
        })
        .collect();
    let columns = |tp: Option<u32>, p3: Option<&'static [u64]>| {
        [
            (Some(Who::Lzp), true),
            (Some(Who::TolerantLzp), false),
            (tp.map(Who::Tp).or(p3.map(Who::P3)), false),
            (Some(Who::Acp), true),
            (Some(Who::Acp), false),
            (Some(Who::TolerantAcp), false),
        ]
    };
    let mut jobs: Vec<Job<'_, Option<u64>>> = Vec::new();
    for (c, (_, members, tp, p3)) in chosen.iter().enumerate() {
        for r in 0..rates.len() {
            for (who, clean) in columns(*tp, *p3) {
                for (i, x) in members.iter().enumerate() {
                    let y = &noisy[(c * rates.len() + r) * members.len() + i];
                    let x = if clean { x } else { y };
                    jobs.push(Box::new(move || who.and_then(|who| play_all(who, x).mistakes)));
                }
            }
        }
    }
    let results = parallel(threads, jobs);
    let mut results = results.chunks(8);
    for (c, (name, members, ..)) in chosen.iter().enumerate() {
        for (r, &(_, shown)) in rates.iter().enumerate() {
            let changed: Vec<Option<u64>> = members
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let y = &noisy[(c * rates.len() + r) * members.len() + i];
                    Some(x.iter().zip(y).filter(|(a, b)| a != b).count() as u64)
                })
                .collect();
            let cells: Vec<String> = (0..6).map(|_| spread(results.next().expect("eight runs"))).collect();
            println!("| {name} | {shown} | {} | {} |", spread(&changed), cells.join(" | "));
        }
    }
    println!();
}

/// The least, the mean and the largest number of mistakes.
fn spread(runs: &[Option<u64>]) -> String {
    match runs.iter().copied().collect::<Option<Vec<u64>>>() {
        Some(runs) => {
            let (least, most) = (runs.iter().min().expect("a run"), runs.iter().max().expect("a run"));
            let mean = (runs.iter().sum::<u64>() + runs.len() as u64 / 2) / runs.len() as u64;
            format!("{least}, {mean}, {most}")
        }
        None => "-".to_owned(),
    }
}

/// Table 7: the sequences, the rates and the seed of the last table of
/// `noise_report`.
fn table_noise_cost() {
    println!("### The time with noise\n");
    println!(
        "Microseconds per symbol on the 16384 symbols of NOISE.md §3.7, one run at a time, and the pairs that ACP did not drop.\n"
    );
    println!(
        "| sequence | changed | LZP | LZ-ACP | ACP | pairs left | tolerant LZP | tolerant LZ-ACP | tolerant ACP |"
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|");
    let n = 1 << 14;
    // s(t) = s(t - 11) + s(t - 13) + s(t - 14) + s(t - 16), from 1, 0, 0, ...
    let coefficients: Vec<Symbol> = (1..=16).map(|back| [11, 13, 14, 16].contains(&back).into()).collect();
    let mut initial = [0; 16];
    initial[0] = 1;
    let cases: [NoiseCase; 3] = [
        ("Thue-Morse", 2, seq::take(seq::thue_morse, n)),
        ("period 100, 5 symbols", 5, seq::periodic(&seq::random(5, 7, 100), n)),
        ("shift register x^16 + x^5 + x^3 + x^2 + 1", 2, seq::linear_recurrence(&coefficients, &initial, 2, n)),
    ];
    for (name, sigma, clean) in &cases {
        for (rate, shown) in RATES {
            let y = seq::with_noise(clean, *sigma, rate, 1);
            let acp = play_all(Who::Acp, &y);
            let micros = |run: Run| format!("{:.1}", 1e6 * run.time.as_secs_f64() / n as f64);
            let time = |who| micros(play_all(who, &y));
            println!(
                "| {name} | {shown} | {} | {} | {} | {} | {} | {} | {} |",
                time(Who::Lzp),
                time(Who::LzAcp(Starts::Mistakes)),
                micros(acp),
                acp.pairs.expect("the pairs of ACP"),
                time(Who::TolerantLzp),
                time(Who::TolerantLzAcp),
                time(Who::TolerantAcp),
            );
        }
    }
    println!();
}

/// The error rates and times on files.
fn table_files(files: &[String]) {
    let columns = [
        (Who::Lzp, "LZP"),
        (Who::Lzm, "LZM"),
        (Who::LzAcp(Starts::Mistakes), "LZ-ACP"),
        (Who::LzAcp(Starts::Doubling), "LZ-ACP, doubling starts"),
        (Who::LzAcp(Starts::Always), "LZ-ACP, every start"),
    ];
    println!("### Files\n");
    println!("The share of the bytes that was not predicted, and µs/byte.\n");
    println!("| file | bytes | {} |", columns.map(|c| format!("{} | µs", c.1)).join(" | "));
    println!("|---|--:|{}", "--:|--:|".repeat(columns.len()));
    for path in files {
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let x: Vec<Symbol> = bytes.iter().map(|&b| Symbol::from(b)).collect();
        let cells: Vec<String> = columns
            .iter()
            .map(|&(who, _)| {
                let run = play_all(who, &x);
                let n = x.len() as f64;
                let wrong = 100.0 * run.mistakes.unwrap_or(0) as f64 / n;
                format!("{wrong:.2}% | {:.1}", 1e6 * run.time.as_secs_f64() / n)
            })
            .collect();
        println!("| {} | {} | {} |", path.rsplit('/').next().unwrap_or(path), x.len(), cells.join(" | "));
    }
    println!();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(at) = args.iter().position(|a| a == "--files") {
        return table_files(&args[at + 1..]);
    }
    let option = |name: &str| -> Option<u32> {
        let value = args.iter().skip_while(|a| *a != name).nth(1)?;
        Some(value.parse().unwrap_or_else(|_| panic!("{name} takes a number")))
    };
    let exp = option("--exp").unwrap_or(16);
    let max_exp = option("--max-exp").unwrap_or(6);
    let cores = std::thread::available_parallelism().map_or(1, |cores| cores.get());
    let threads = option("--threads").map_or(cores, |t| t.max(1) as usize);
    let table = option("--table");
    let wanted = |k: u32| table.is_none_or(|t| t == k);
    if wanted(1) {
        table_sequences(exp, threads);
    }
    if wanted(2) {
        table_classes(exp, threads);
    }
    if wanted(3) {
        table_automatic(max_exp, threads);
    }
    if wanted(4) {
        table_scale(max_exp, threads);
    }
    if wanted(5) {
        table_noise(threads);
    }
    if wanted(6) {
        table_cost(exp);
    }
    if wanted(7) {
        table_noise_cost();
    }
    if wanted(8) {
        table_noisy_classes(threads);
    }
}
