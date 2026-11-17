//! Experiments: TP and P³, the predictors that read the digits of the
//! position, next to the Lempel-Ziv predictor.
//!
//! ```text
//! cargo run --release --bin digits_report -- [--exp E] [--tp-exp A] [--p3-exp B] [--table K]
//! ```
//!
//! Four tables are printed (or the `K`-th one only):
//!
//! 1. which predictor handles which kind of sequence: the mistakes of LZP,
//!    TP in bases 2, 3 and 6, and P³ over the arities {2, 3}, on the same
//!    prefixes of length about `2^E` (default `E = 16`);
//! 2. the mixed-radix rows of the first table for eight random programs
//!    each;
//! 3. TP on sequences that are automatic in its base, for prefixes of length
//!    up to `10^A` (default 7), with the mistake bound of Theorem 3.4 of
//!    Kosoy 2026b and the state bound of its Lemma A.8, both asserted;
//! 4. P³ on sequences of small layered zipline complexity, for prefixes of
//!    length up to `10^B` (default 6), with the bounds of Lemmas 44 and 57
//!    of Kosoy 2026c, both asserted.
#![forbid(unsafe_code)]

use std::time::{Duration, Instant};

use strpred::lzp::RlbwtLzp;
use strpred::p3::{self, P3};
use strpred::rng::SplitMix64;
use strpred::seq::{self, Dfao, LayeredZlp, Sturmian};
use strpred::tp::{self, Tp};
use strpred::{Predictor, Symbol, lz77};

type Sequence = Box<dyn Fn(u64) -> Symbol>;

/// Runs a predictor over the symbols `from..n` of a sequence; returns the
/// mistakes and the time spent in the predictor.
fn play<P: Predictor>(predictor: &mut P, sequence: &Sequence, from: u64, n: u64) -> (u64, Duration) {
    let mut mistakes = 0;
    let mut elapsed = Duration::ZERO;
    let mut buffer: Vec<Symbol> = Vec::with_capacity(1 << 14);
    let mut t = from;
    while t < n {
        buffer.clear();
        buffer.extend((t..n.min(t + (1 << 14))).map(sequence));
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

fn automaton_sequence(automaton: Dfao, depth: u32) -> Sequence {
    Box::new(move |t| automaton.eval_lsd(t, depth))
}

/// A random exact layered zipline program over the arities 2 and 3, of
/// length at least `n`, with `width` vertices in every layer and such that
/// leading zero digits do not matter (so that every prefix is the value of
/// a program of the same kind). The arities either alternate
/// (2, 3, 2, 3, ...) or are drawn at random.
fn mixed_radix_program(n: u64, width: u32, alternating: bool, seed: u64) -> LayeredZlp {
    let mut rng = SplitMix64::new(seed);
    let mut profile = Vec::new();
    let mut length = 1u64;
    while length < n {
        let r = if alternating { [2, 3][profile.len() % 2] } else { [2, 3][rng.below(2) as usize] };
        profile.push(r);
        length *= r;
    }
    LayeredZlp::random_stable(&profile, width, 2, &mut rng)
}

/// In the first table, TP is stopped when a depth holds more states than this.
const TP_GIVES_UP: usize = 200;

/// The mistakes of TP in base `k` on the first `n` symbols, as a table cell.
///
/// TP keeps as many states as it needs: on sequences that are not automatic
/// in its base that is a lot, and its tables of divergences are quadratic in
/// it. Its states at a depth are pairwise distinguishable residues, so their
/// number is a lower bound on the size of any automaton for the prefix read
/// so far (Lemma A.8): stop when it passes `TP_GIVES_UP`, and report the
/// error rate up to there.
fn tp_cell(k: u32, sequence: &Sequence, n: u64) -> String {
    let mut predictor = Tp::new(k);
    let mut mistakes = 0u64;
    for t in 0..n {
        let c = sequence(t);
        mistakes += u64::from(predictor.predict() != Some(c));
        predictor.update(c);
        if predictor.width() > TP_GIVES_UP {
            return format!("stopped at {} ({:.0}% wrong)", t + 1, 100.0 * mistakes as f64 / (t + 1) as f64);
        }
    }
    mistakes.to_string()
}

struct Row {
    name: String,
    structure: &'static str,
    n: u64,
    sequence: Sequence,
}

fn table_one(exp: u32) {
    let n = 1u64 << exp;
    // Example D.1 has words of length 4^j: take the one of length 2^exp or
    // the next shorter one.
    let d1 = exp / 2;
    let alternating = mixed_radix_program(n, 6, true, 0);
    let irregular = mixed_radix_program(n, 6, false, 0);
    let random_automaton = Dfao::random(2, 8, 2, &mut SplitMix64::new(0));
    let fibonacci = Sturmian::new(|j| if j == 1 { 2 } else { 1 }, n);
    let row = |name: &str, structure, n, sequence| Row { name: name.to_owned(), structure, n, sequence };
    let rows = vec![
        row("period 7", "periodic", n, Box::new(|t| [0, 1, 1, 0, 2, 1, 0][(t % 7) as usize])),
        row("Fibonacci", "Sturmian", n, Box::new(move |t| fibonacci.at(t))),
        row("Thue-Morse", "2-automatic", n, Box::new(seq::thue_morse)),
        row("Rudin-Shapiro", "2-automatic", n, Box::new(seq::rudin_shapiro)),
        row("Cantor", "3-automatic", n, automaton_sequence(Dfao::cantor(), 40)),
        row("digit sum base 6, mod 2", "6-automatic", n, automaton_sequence(Dfao::digit_sum(6, 2), 24)),
        row(
            &format!("Example D.1, v_{d1}"),
            "small automaton, digits read right to left",
            1 << (2 * d1),
            Box::new(seq::example_d1_rtl(d1)),
        ),
        row(
            &format!("Example D.1, u_{d1}"),
            "small automaton, digits read left to right",
            1 << (2 * d1),
            Box::new(seq::example_d1_ltr(d1)),
        ),
        row(
            "random automaton, base 2, 8 states",
            "automaton, digits read right to left",
            n,
            automaton_sequence(random_automaton, 40),
        ),
        row("mixed radix 2, 3, 2, 3, ..., width 6", "layered zipline program", n, Box::new(move |t| alternating.at(t))),
        row(
            "mixed radix, irregular 2s and 3s, width 6",
            "layered zipline program",
            n,
            Box::new(move |t| irregular.at(t)),
        ),
        // On random bits TP and P³ keep growing their tables; a short prefix
        // is enough to see that nobody predicts them.
        row("random bits", "control", n.min(1 << 12), {
            let bits = seq::random(2, 2026, (n.min(1 << 12)) as usize);
            Box::new(move |t| bits[t as usize])
        }),
    ];

    println!("### Which predictor handles what");
    println!();
    println!(
        "Mistakes on the first `n` symbols; `z` is the number of LZ77 phrases. `stopped at t (p% wrong)`: after `t` symbols TP held more than {TP_GIVES_UP} states at one depth, which proves that no automaton with {TP_GIVES_UP} states computes that prefix in that base (Kosoy 2026b, Lemma A.8); until then it had mispredicted `p`% of the symbols."
    );
    println!();
    println!("| sequence | structure | n | z | LZP | TP(2) | TP(3) | TP(6) | P³({{2,3}}) |");
    println!("|---|---|--:|--:|--:|--:|--:|--:|--:|");
    for row in rows {
        let word: Vec<Symbol> = (0..row.n).map(&row.sequence).collect();
        let z = lz77::complexity(&word);
        drop(word);
        let lzp = play(&mut RlbwtLzp::new(), &row.sequence, 0, row.n).0;
        let tp = |k: u32| tp_cell(k, &row.sequence, row.n);
        let (tp2, tp3, tp6) = (tp(2), tp(3), tp(6));
        let p3 = play(&mut P3::new(&[2, 3]), &row.sequence, 0, row.n).0;
        println!("| {} | {} | {} | {z} | {lzp} | {tp2} | {tp3} | {tp6} | {p3} |", row.name, row.structure, row.n);
    }
    println!();
}

/// The two mixed-radix rows of the first table again, for eight random
/// programs each: what depends on the program, and what on the order of the
/// radices.
fn table_mixed(exp: u32) {
    let n = 1u64 << exp;
    println!("### Mixed radices: eight random programs of each kind");
    println!();
    println!(
        "The mixed-radix rows of the first table (width 6, first `n = {n}` symbols) for the seeds 0 to 7. The radices are listed from the least significant digit."
    );
    println!();
    println!("| radices | seed | z | LZP | TP(6) | P³({{2,3}}) |");
    println!("|---|--:|--:|--:|--:|--:|");
    for alternating in [true, false] {
        for seed in 0..8 {
            let program = mixed_radix_program(n, 6, alternating, seed);
            let radices: String = program.arities.iter().map(u64::to_string).collect();
            let sequence: Sequence = Box::new(move |t| program.at(t));
            let word: Vec<Symbol> = (0..n).map(&sequence).collect();
            let z = lz77::complexity(&word);
            drop(word);
            let lzp = play(&mut RlbwtLzp::new(), &sequence, 0, n).0;
            let tp6 = tp_cell(6, &sequence, n);
            let p3 = play(&mut P3::new(&[2, 3]), &sequence, 0, n).0;
            println!("| {radices} | {seed} | {z} | {lzp} | {tp6} | {p3} |");
        }
    }
    println!();
}

fn table_two(max_exp: u32) {
    let mut rng = SplitMix64::new(99);
    let random_binary = Dfao::random(2, 20, 2, &mut rng);
    let random_ternary = Dfao::random(3, 12, 3, &mut rng);
    let cases: Vec<(&str, Dfao)> = vec![
        ("Thue-Morse", Dfao::digit_sum(2, 2)),
        ("Rudin-Shapiro", Dfao::rudin_shapiro()),
        ("paperfolding", Dfao::paperfolding()),
        ("Cantor", Dfao::cantor()),
        ("digit sum base 10, mod 7", Dfao::digit_sum(10, 7)),
        ("random automaton, 20 states", random_binary),
        ("random automaton, 12 states", random_ternary),
    ];
    println!("### TP on sequences that are automatic in its base");
    println!();
    println!(
        "`s` is the number of states of the generating automaton, an upper bound on the right-to-left automaticity; the bound is `|B| + M (3 k s log₂(k s) + s)`."
    );
    println!();
    println!("| sequence | k | s | n | mistakes | bound | most states at a depth | state (bits) | ns/symbol |");
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|");
    for (name, automaton) in cases {
        let (k, s) = (automaton.k, automaton.states() as u64);
        let depth = (10u64.pow(max_exp)).ilog(u64::from(k)) + 3;
        let sigma = automaton.tau.iter().max().map_or(1, |&m| m + 1);
        let sequence = automaton_sequence(automaton, depth);
        let mut predictor = Tp::new(k);
        let (mut mistakes, mut elapsed, mut done) = (0u64, Duration::ZERO, 0u64);
        for exp in 3..=max_exp {
            let n = 10u64.pow(exp);
            let (m, e) = play(&mut predictor, &sequence, done, n);
            mistakes += m;
            elapsed += e;
            done = n;
            let bound = tp::mistake_bound(k, s, n);
            assert!(mistakes as f64 <= bound, "{name}: the mistake bound fails");
            assert!(predictor.width() as u64 <= s, "{name}: more states than the automaton has");
            println!(
                "| {name} | {k} | {s} | 10^{exp} | {mistakes} | {bound:.0} | {} | {} | {:.0} |",
                predictor.width(),
                predictor.encoded_bits(sigma),
                elapsed.as_nanos() as f64 / n as f64
            );
        }
    }
    println!();
}

fn table_three(max_exp: u32) {
    let n_max = 10u64.pow(max_exp);
    let program = mixed_radix_program(n_max, 4, false, 1);
    let wide = mixed_radix_program(n_max, 8, false, 2);
    let (w1, w2) = (program.width(), wide.width());
    let cases: Vec<(String, Vec<u64>, usize, Sequence)> = vec![
        ("Thue-Morse".into(), vec![2, 3], 2, Box::new(seq::thue_morse)),
        ("Cantor".into(), vec![2, 3], 2, automaton_sequence(Dfao::cantor(), 40)),
        // 6 = 2 * 3: LZLC is at most (6 / 2) times the automaticity.
        ("digit sum base 6, mod 2".into(), vec![2, 3], 3 * 2, automaton_sequence(Dfao::digit_sum(6, 2), 24)),
        ("digit sum base 10, mod 4".into(), vec![2, 5], 5 * 4, automaton_sequence(Dfao::digit_sum(10, 4), 20)),
        (format!("mixed radix, irregular 2s and 3s, width {w1}"), vec![2, 3], w1, Box::new(move |t| program.at(t))),
        (format!("mixed radix, irregular 2s and 3s, width {w2}"), vec![2, 3], w2, Box::new(move |t| wide.at(t))),
        ("Rudin-Shapiro".into(), vec![2, 3, 5], 4, Box::new(seq::rudin_shapiro)),
    ];
    println!("### P³ on sequences of small layered zipline complexity");
    println!();
    println!(
        "`s` bounds the layered zipline complexity over the arities `R`; the capacity must stay below `4 (s + σ)`, and the mistake bound is that of Lemma 57 for the observed number of restarts."
    );
    println!();
    println!(
        "| sequence | R | s | n | mistakes | bound | restarts | capacity | 4(s+σ) | scales | most states at a scale | ns/symbol |"
    );
    println!("|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for (name, arities, s, sequence) in cases {
        let mut predictor = P3::new(&arities);
        let (mut mistakes, mut elapsed, mut done) = (0u64, Duration::ZERO, 0u64);
        let mut symbols = std::collections::BTreeSet::new();
        for exp in 3..=max_exp {
            let n = 10u64.pow(exp);
            symbols.extend((done..n).map(&sequence));
            let (m, e) = play(&mut predictor, &sequence, done, n);
            mistakes += m;
            elapsed += e;
            done = n;
            let bound = p3::mistake_bound(&arities, predictor.restarts(), n);
            let cap = 4 * (s + symbols.len());
            assert!(mistakes as f64 <= bound, "{name}: the mistake bound fails");
            assert!(predictor.capacity() < cap, "{name}: the capacity bound fails");
            println!(
                "| {name} | {{{}}} | {s} | 10^{exp} | {mistakes} | {bound:.0} | {} | {} | {cap} | {} | {} | {:.0} |",
                arities.iter().map(u64::to_string).collect::<Vec<_>>().join(","),
                predictor.restarts(),
                predictor.capacity(),
                predictor.scales().len(),
                predictor.width(),
                elapsed.as_nanos() as f64 / n as f64
            );
        }
    }
    println!();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|k| args.get(k + 1)).cloned();
    let exp: u32 = flag("--exp").map_or(16, |v| v.parse().expect("--exp takes an integer"));
    let tp_exp: u32 = flag("--tp-exp").map_or(7, |v| v.parse().expect("--tp-exp takes an integer"));
    let p3_exp: u32 = flag("--p3-exp").map_or(6, |v| v.parse().expect("--p3-exp takes an integer"));
    let only: Option<u32> = flag("--table").map(|v| v.parse().expect("--table takes a number from 1 to 4"));
    assert!((8..=24).contains(&exp), "--exp must be between 8 and 24");
    assert!(only.is_none_or(|k| (1..=4).contains(&k)), "--table takes a number from 1 to 4");
    let wanted = |k: u32| only.is_none_or(|o| o == k);
    if wanted(1) {
        table_one(exp);
    }
    if wanted(2) {
        table_mixed(exp);
    }
    if wanted(3) {
        table_two(tp_exp);
    }
    if wanted(4) {
        table_three(p3_exp);
    }
}
