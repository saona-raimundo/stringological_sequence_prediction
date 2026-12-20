//! Cumulative regret and accuracy on a test set, as in Grau-Moya et al.,
//! "Learning Universal Predictors" (ICML 2024): for the predictors of the
//! crate, and for programs that write down the probabilities they gave
//! (the neural networks of that paper, its Context Tree Weighting; see
//! `bench/drivers`).
//!
//! The *regret* of a predictor at a step is the number of bits it loses to
//! the source that made the sequence: `log2 (mu / pi)` for the symbol that
//! came, `mu` and `pi` being the probabilities that the source and the
//! predictor gave it. For a deterministic source `mu` is 1 and the regret is
//! the log-loss; for a stochastic binary source whose probabilities are
//! known, the expectation of the regret over the symbol that could have
//! come is used, which is the Kullback-Leibler divergence between the two
//! distributions of that step. The *cumulative regret* at `n` is the sum
//! over the first `n` steps, and the tables show its mean over the
//! sequences. A *mistake* is a step where the most probable symbol of the
//! predictor is not the one that came.
//!
//! The predictors of the crate make guesses, not probabilities. They are
//! given probabilities in the simplest way: the guess gets the estimated
//! probability that it is right, the other symbols share the rest equally
//! (see [`mixture`]). The estimate is that of Krichevsky and Trofimov on
//! the guesses so far, right or wrong: with it, a predictor that makes `m`
//! mistakes in `n` rounds loses about `log2 (n choose m) + m log2 (k - 1)`
//! bits, which is what a bound on the number of mistakes is worth in bits
//! and no more. That is the *plain code*. Mistakes come early, though, so
//! the *adaptive code* is the Bayes mixture of that estimate with three
//! that forget (half of the weight of a guess is gone after 64, 16 or 4
//! guesses): at most 2 bits worse than the best of the four on every
//! sequence. Finally the *mixture* is the Bayes mixture of the adaptive
//! codes of all the predictors: at most `log2` of their number worse than
//! the best of them.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use strpred::Symbol;

use crate::versus;

/// The half-lives, in guesses, of the estimates of "the guess is right".
const HALF_LIVES: [f64; 4] = [f64::INFINITY, 64.0, 16.0, 4.0];

/// The predictors of the crate that are run when none are named.
const OWN: &str = "lzp,tp2,tp3,p3,bm";

/// A test set written by `sample --test`.
pub struct TestSet {
    pub alphabet: u32,
    pub rows: Vec<Vec<Symbol>>,
    pub family: Vec<String>,
    pub knob: Vec<u64>,
    pub z: Vec<u64>,
    /// For a stochastic binary source: the probability of a 1 at every step.
    pub theta: Option<Vec<Vec<f64>>>,
}

impl TestSet {
    /// Reads `PREFIX.seq`, `PREFIX.meta` and, if it is there, `PREFIX.theta`.
    pub fn read(prefix: &str) -> Self {
        let text = |extension: &str| {
            let path = format!("{prefix}.{extension}");
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
        };
        let mut alphabet = 0;
        let rows: Vec<Vec<Symbol>> = text("seq")
            .lines()
            .map(|line| {
                let mut numbers = line.split_ascii_whitespace().map(|w| w.parse::<u32>().expect("a number"));
                alphabet = alphabet.max(numbers.next().expect("the size of the alphabet"));
                let n = numbers.next().expect("the length") as usize;
                let x: Vec<Symbol> = numbers.collect();
                assert_eq!(x.len(), n, "{prefix}.seq: a line of the wrong length");
                x
            })
            .collect();
        let (mut family, mut knob, mut z) = (Vec::new(), Vec::new(), Vec::new());
        for line in text("meta").lines().filter(|line| !line.starts_with('#')) {
            let fields: Vec<&str> = line.split('\t').collect();
            family.push(fields[0].to_owned());
            knob.push(fields[1].parse().expect("a number"));
            z.push(fields[3].parse().expect("a number"));
        }
        assert_eq!(family.len(), rows.len(), "{prefix}.meta: one line per sequence");
        let theta = fs::read(format!("{prefix}.theta")).ok().map(|bytes| {
            let (floats, rest) = bytes.as_chunks::<4>();
            assert!(rest.is_empty(), "{prefix}.theta: four bytes per probability");
            let mut numbers = floats.iter().map(|&b| f64::from(f32::from_le_bytes(b)));
            let theta: Vec<Vec<f64>> = rows.iter().map(|x| numbers.by_ref().take(x.len()).collect()).collect();
            assert!(
                numbers.next().is_none() && theta.iter().zip(&rows).all(|(p, x)| p.len() == x.len()),
                "{prefix}.theta: one probability per symbol"
            );
            theta
        });
        TestSet { alphabet, rows, family, knob, z, theta }
    }

    fn symbols(&self) -> usize {
        self.rows.iter().map(Vec::len).sum()
    }
}

/// What a predictor did on a sequence: at every step, the regret in bits
/// and whether its guess was wrong.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Steps {
    pub regret: Vec<f64>,
    pub wrong: Vec<bool>,
}

/// The Kullback-Leibler divergence, in bits, between a coin that shows 1
/// with probability `p` and one for which the natural logarithm of the odds
/// of a 1 is `odds`. (The odds keep their precision when the probability is
/// next to 0 or to 1, which is where a confident predictor puts it.)
fn divergence_from_odds(p: f64, odds: f64) -> f64 {
    // -ln q and -ln (1 - q) are ln (1 + e^-odds) and ln (1 + e^odds).
    let minus_ln = |v: f64| if v > 40.0 { v } else { v.exp().ln_1p() };
    let term = |a: f64, lost: f64| if a > 0.0 { a * (a.log2() + lost / std::f64::consts::LN_2) } else { 0.0 };
    term(p, minus_ln(-odds)) + term(1.0 - p, minus_ln(odds))
}

/// The same between two coins that show 1 with probabilities `p` and `q`.
fn divergence(p: f64, q: f64) -> f64 {
    divergence_from_odds(p, (q / (1.0 - q)).ln())
}

/// One estimate of the probability that the guess of one expert is right.
struct Component {
    expert: usize,
    /// What is kept of the past guesses after each new one.
    keep: f64,
    right: f64,
    wrong: f64,
    weight: f64,
}

impl Component {
    /// The estimate of Krichevsky and Trofimov, on what is remembered.
    fn confidence(&self) -> f64 {
        (self.right + 0.5) / (self.right + self.wrong + 1.0)
    }

    /// The probability this component gives to `symbol` when its expert
    /// guesses `guess`.
    fn probability(&self, guess: Option<Symbol>, symbol: Symbol, alphabet: u32) -> f64 {
        match guess {
            None => 1.0 / f64::from(alphabet),
            Some(g) if g == symbol => self.confidence(),
            Some(_) => (1.0 - self.confidence()) / f64::from(alphabet - 1),
        }
    }
}

/// Probabilities from guesses. `guesses[e][t]` is what expert `e` guessed
/// for `x[t]`. Every expert comes with one estimate of the probability that
/// its guess is right per half-life; an estimate gives that probability to
/// the guess and shares the rest among the other symbols (all symbols are
/// equally likely if the expert makes no guess, and the estimate is left
/// alone). The predictor is the Bayes mixture of all the estimates, with
/// equal weights at the start.
///
/// The steps hold the regret of the mixture and, if `own_guess`, the
/// mistakes of the first expert; otherwise those of the mixture, whose
/// guess is its most probable symbol.
pub fn mixture(
    guesses: &[&[Option<Symbol>]],
    half_lives: &[f64],
    x: &[Symbol],
    alphabet: u32,
    theta: Option<&[f64]>,
    own_guess: bool,
) -> Steps {
    assert!(alphabet >= 2 && !guesses.is_empty() && !half_lives.is_empty());
    let count = (guesses.len() * half_lives.len()) as f64;
    let mut components: Vec<Component> = (0..guesses.len())
        .flat_map(|expert| {
            half_lives.iter().map(move |&half_life| Component {
                expert,
                keep: 0.5f64.powf(1.0 / half_life),
                right: 0.0,
                wrong: 0.0,
                weight: 1.0 / count,
            })
        })
        .collect();
    let mut steps = Steps::default();
    for (t, &c) in x.iter().enumerate() {
        let of = |symbol: Symbol| -> f64 {
            components.iter().map(|k| k.weight * k.probability(guesses[k.expert][t], symbol, alphabet)).sum()
        };
        let given = of(c);
        steps.regret.push(match theta {
            Some(theta) => divergence(theta[t], of(1)),
            None => -given.log2(),
        });
        steps.wrong.push(if own_guess {
            guesses[0][t] != Some(c)
        } else {
            // The most probable symbol: one of the guesses, or -- when the
            // experts are worse than chance -- a symbol that nobody guessed.
            let mut best: Option<(f64, Symbol)> = None;
            let mut consider = |symbol: Symbol| {
                let p = of(symbol);
                if best.is_none_or(|(most, held)| p > most || (p == most && symbol < held)) {
                    best = Some((p, symbol));
                }
            };
            let mut guessed: Vec<Symbol> = guesses.iter().filter_map(|g| g[t]).collect();
            guessed.sort_unstable();
            guessed.dedup();
            guessed.iter().for_each(|&g| consider(g));
            if let Some(other) = (0..alphabet).find(|a| !guessed.contains(a)) {
                consider(other);
            }
            best.map(|(_, symbol)| symbol) != Some(c)
        });
        let mut total = 0.0;
        for k in &mut components {
            let guess = guesses[k.expert][t];
            k.weight *= k.probability(guess, c, alphabet) / given;
            total += k.weight;
            if let Some(g) = guess {
                k.right *= k.keep;
                k.wrong *= k.keep;
                if g == c {
                    k.right += 1.0;
                } else {
                    k.wrong += 1.0;
                }
            }
        }
        for k in &mut components {
            k.weight /= total;
        }
    }
    steps
}

/// The steps of a program that wrote down, for every symbol, the natural
/// logarithm of the probability it gave to it and its most probable symbol
/// -- and, for a stochastic binary source, the natural logarithm of the
/// odds it gave to a 1.
pub fn external(
    log_probability: &[f32],
    most_probable: &[u8],
    x: &[Symbol],
    stochastic: Option<(&[f64], &[f32])>,
) -> Steps {
    let regret = (0..x.len())
        .map(|t| match stochastic {
            None => -f64::from(log_probability[t]) / std::f64::consts::LN_2,
            Some((theta, odds)) => divergence_from_odds(theta[t], f64::from(odds[t])),
        })
        .collect();
    let wrong = x.iter().zip(most_probable).map(|(&c, &guess)| Symbol::from(guess) != c).collect();
    Steps { regret, wrong }
}

/// The count, the sum and the sum of the squares of some numbers.
#[derive(Debug, Clone, Copy, Default)]
struct Moments {
    n: f64,
    sum: f64,
    squares: f64,
}

impl Moments {
    fn add(&mut self, value: f64) {
        self.n += 1.0;
        self.sum += value;
        self.squares += value * value;
    }

    fn mean(&self) -> f64 {
        if self.n == 0.0 { 0.0 } else { self.sum / self.n }
    }

    /// The standard error of the mean.
    fn error(&self) -> f64 {
        if self.n < 2.0 {
            return 0.0;
        }
        let variance = (self.squares - self.sum * self.sum / self.n) / (self.n - 1.0);
        (variance.max(0.0) / self.n).sqrt()
    }
}

/// A predictor on a group of sequences, at one length.
#[derive(Debug, Clone, Copy, Default)]
struct Cell {
    regret: Moments,
    mistakes: Moments,
    positions: f64,
}

impl Cell {
    fn accuracy(&self) -> f64 {
        if self.positions == 0.0 { 0.0 } else { 1.0 - self.mistakes.sum / self.positions }
    }
}

/// Everything that is kept about one predictor.
struct Tally {
    name: String,
    /// Whether it makes guesses (the uniform distribution does not).
    guesses: bool,
    /// The regret of the same guesses with the plain code, if this is a
    /// predictor of the crate.
    plain: Option<Vec<Moments>>,
    /// Processor time per symbol, in microseconds.
    micros: Option<f64>,
    note: String,
    /// `cells[group][length]`: group 0 is every sequence, the others are
    /// the families.
    cells: Vec<Vec<Cell>>,
    /// At every point of the grid: the sums over the sequences of the
    /// cumulative regret and of the cumulative mistakes.
    curve: Vec<(f64, f64)>,
    /// For every sequence and length: cumulative regret and mistakes.
    rows: Vec<Vec<(f64, u32)>>,
}

/// The cumulative sums of `values` at the lengths of `at` (increasing): the
/// sum of the whole sequence where it is shorter.
fn cumulative(values: impl Iterator<Item = f64>, at: &[usize]) -> Vec<f64> {
    let mut out = Vec::with_capacity(at.len());
    let mut sum = 0.0;
    let mut next = 0;
    for (t, value) in values.enumerate() {
        while next < at.len() && at[next] == t {
            out.push(sum);
            next += 1;
        }
        sum += value;
    }
    out.resize(at.len(), sum);
    out
}

impl Tally {
    fn new(name: &str, groups: usize, lengths: usize, grid: usize) -> Self {
        Tally {
            name: name.to_owned(),
            guesses: true,
            plain: None,
            micros: None,
            note: String::new(),
            cells: vec![vec![Cell::default(); lengths]; groups],
            curve: vec![(0.0, 0.0); grid],
            rows: Vec::new(),
        }
    }

    fn add(&mut self, sums: &Sums, group: usize, lengths: &[usize]) {
        for (i, &length) in lengths.iter().enumerate() {
            for g in [0, group] {
                let cell = &mut self.cells[g][i];
                cell.regret.add(sums.regret[i]);
                cell.mistakes.add(sums.mistakes[i]);
                cell.positions += length.min(sums.n) as f64;
            }
        }
        self.rows.push(sums.regret.iter().zip(&sums.mistakes).map(|(&r, &m)| (r, m as u32)).collect());
        for (point, (r, m)) in self.curve.iter_mut().zip(sums.regret_along.iter().zip(&sums.mistakes_along)) {
            point.0 += r;
            point.1 += m;
        }
    }
}

/// What is kept of the steps of a predictor on a sequence: the cumulative
/// regret and mistakes at the lengths of the tables and along the grid.
struct Sums {
    n: usize,
    regret: Vec<f64>,
    mistakes: Vec<f64>,
    regret_along: Vec<f64>,
    mistakes_along: Vec<f64>,
}

impl Sums {
    fn of(steps: &Steps, lengths: &[usize], grid: &[usize]) -> Self {
        let mistakes = || steps.wrong.iter().map(|&w| f64::from(u8::from(w)));
        Sums {
            n: steps.regret.len(),
            regret: cumulative(steps.regret.iter().copied(), lengths),
            mistakes: cumulative(mistakes(), lengths),
            regret_along: cumulative(steps.regret.iter().copied(), grid),
            mistakes_along: cumulative(mistakes(), grid),
        }
    }
}

/// `work(0), ..., work(count - 1)`, computed by several threads.
fn in_parallel<T: Send>(count: usize, threads: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let mut slots: Vec<Option<T>> = (0..count).map(|_| None).collect();
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.clamp(1, count.max(1)))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= count {
                            break done;
                        }
                        done.push((i, work(i)));
                    }
                })
            })
            .collect();
        for worker in workers {
            for (i, value) in worker.join().expect("a worker") {
                slots[i] = Some(value);
            }
        }
    });
    slots.into_iter().map(|slot| slot.expect("every index")).collect()
}

/// The lengths at which the curves are sampled: every step at first, then
/// about nine per doubling, and the lengths of the tables.
fn grid(longest: usize, lengths: &[usize]) -> Vec<usize> {
    let mut points: Vec<usize> = (1..=longest.min(32)).collect();
    let mut at = 32.0f64;
    while (at as usize) < longest {
        at *= 2f64.powf(0.125);
        points.push((at.round() as usize).min(longest));
    }
    points.extend(lengths.iter().copied().filter(|&l| l <= longest));
    points.push(longest);
    points.sort_unstable();
    points.dedup();
    points
}

/// How the predictors of the crate are called in the tables.
fn display(name: &str) -> String {
    match name {
        "lzp" => "LZP".into(),
        "lzm" => "LZM".into(),
        "tp2" => "TP(2)".into(),
        "tp3" => "TP(3)".into(),
        "tp6" => "TP(6)".into(),
        "p3" => "P³({2, 3})".into(),
        "bm" => "Berlekamp-Massey".into(),
        "vote5" => "weighted majority of the five".into(),
        "majority" => "most frequent symbol so far".into(),
        other => other.to_owned(),
    }
}

/// The guesses of one of the crate's predictors on a sequence, and the
/// time they took.
fn own_guesses(name: &str, alphabet: u32, x: &[Symbol]) -> (Vec<Option<Symbol>>, f64) {
    let mut predictor = versus::named(name, alphabet);
    let started = Instant::now();
    let guesses = x
        .iter()
        .map(|&c| {
            let guess = predictor.predict();
            predictor.update(c);
            guess
        })
        .collect();
    (guesses, started.elapsed().as_secs_f64())
}

/// The probabilities written by a program, one number per symbol of the
/// test set: `PREFIX.lp` (32-bit floats: the natural logarithm of the
/// probability given to the symbol), `PREFIX.arg` (bytes: the most probable
/// symbol) and, for binary sequences, `PREFIX.odds` (32-bit floats: the
/// natural logarithm of the odds given to a 1).
struct Program {
    name: String,
    log_probability: Vec<f32>,
    most_probable: Vec<u8>,
    log_odds: Option<Vec<f32>>,
    micros: Option<f64>,
    note: String,
}

impl Program {
    /// Opens `NAME=PREFIX`.
    fn open(spec: &str, symbols: usize) -> Self {
        let (name, prefix) = spec.rsplit_once('=').unwrap_or_else(|| panic!("{spec}: expected NAME=PREFIX"));
        let read = |extension: &str| {
            let path = format!("{prefix}.{extension}");
            fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
        };
        let floats = |bytes: Vec<u8>| -> Vec<f32> {
            let (floats, rest) = bytes.as_chunks::<4>();
            assert!(rest.is_empty(), "{prefix}: a file of 32-bit floats, four bytes each");
            floats.iter().map(|&b| f32::from_le_bytes(b)).collect()
        };
        let log_probability = floats(read("lp"));
        let most_probable = read("arg");
        let log_odds = fs::read(format!("{prefix}.odds")).ok().map(floats);
        assert!(
            log_probability.len() == symbols
                && most_probable.len() == symbols
                && log_odds.as_ref().is_none_or(|odds| odds.len() == symbols),
            "{prefix}: {} probabilities and {} guesses for {symbols} symbols",
            log_probability.len(),
            most_probable.len()
        );
        // What the program says about its run, if it does.
        let info: BTreeMap<String, String> = fs::read_to_string(format!("{prefix}.info"))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| line.split_once(' ').map(|(key, value)| (key.to_owned(), value.to_owned())))
            .collect();
        let micros = info.get("cpu_seconds").and_then(|s| s.parse::<f64>().ok()).map(|s| 1e6 * s / symbols as f64);
        let note = info.get("parameters").map(|p| format!("{p} parameters")).unwrap_or_default();
        Program { name: name.to_owned(), log_probability, most_probable, log_odds, micros, note }
    }
}

fn pm(moments: &Moments) -> String {
    format!("{:.2} ± {:.2}", moments.mean(), moments.error())
}

/// `regret TEST_PREFIX [--at N,N...] [--own NAMES|none] [--threads N] [--csv PREFIX] [--title TEXT] [-- NAME=PREFIX...]`.
///
/// The times per symbol of the crate's predictors are those of the threads
/// that ran them: they mean something when the machine has a free
/// processor for every thread.
pub fn command(args: &[String]) {
    let cut = args.iter().position(|a| a == "--").unwrap_or(args.len());
    let Some(prefix) = args.first().filter(|_| cut >= 1) else {
        eprintln!(
            "usage: strpred-bench regret TEST_PREFIX [--at N,N...] [--own NAMES|none] [--threads N] [--csv PREFIX] [--title TEXT] [-- NAME=PREFIX...]"
        );
        std::process::exit(2);
    };
    let mut at: Option<Vec<usize>> = None;
    let mut own = OWN.to_owned();
    let mut csv = None;
    let mut title = None;
    let mut threads = 1;
    for pair in args[1..cut].chunks(2) {
        match pair {
            [flag, value] if flag == "--at" => {
                at = Some(value.split(',').map(|l| l.parse().expect("a length")).collect());
            }
            [flag, value] if flag == "--own" => own = value.clone(),
            [flag, value] if flag == "--csv" => csv = Some(value.clone()),
            [flag, value] if flag == "--title" => title = Some(value.clone()),
            [flag, value] if flag == "--threads" => threads = value.parse().expect("a number of threads"),
            _ => panic!("regret: unknown option {}", pair[0]),
        }
    }
    let set = TestSet::read(prefix);
    let programs: Vec<Program> = args.iter().skip(cut + 1).map(|spec| Program::open(spec, set.symbols())).collect();
    let experts: Vec<&str> = if own == "none" { Vec::new() } else { own.split(',').collect() };
    let report = Report::run(&set, &experts, &programs, at, threads);
    report.print(&title.unwrap_or_else(|| prefix.clone()), &mut std::io::stdout().lock());
    if let Some(csv) = csv {
        report.write_csv(&set, &csv);
    }
}

/// The results on a test set.
struct Report {
    lengths: Vec<usize>,
    grid: Vec<usize>,
    /// "all", then the families.
    groups: Vec<String>,
    sequences: Vec<f64>,
    stochastic: bool,
    tallies: Vec<Tally>,
    /// For the outputs of programs: the paper's bound on the loss of
    /// Solomonoff induction, `log2 7` bits per instruction of the shortened
    /// program.
    program_bound: Option<Moments>,
}

impl Report {
    fn run(set: &TestSet, experts: &[&str], programs: &[Program], at: Option<Vec<usize>>, threads: usize) -> Report {
        let longest = set.rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut lengths = at.unwrap_or_else(|| vec![longest]);
        lengths.sort_unstable();
        let grid = grid(longest, &lengths);
        let mut groups = vec!["all".to_owned()];
        let mut families: Vec<&String> = set.family.iter().collect();
        families.sort_unstable();
        families.dedup();
        groups.extend(families.into_iter().cloned());
        let stochastic = set.theta.is_some();
        assert!(!stochastic || set.alphabet == 2, "probabilities of the source are for binary sequences");
        let with_vote = experts == OWN.split(',').collect::<Vec<_>>();
        let with_blend = experts.len() > 1;
        let mut offsets = vec![0];
        for x in &set.rows {
            offsets.push(offsets.last().expect("an offset") + x.len());
        }

        // One sequence: the sums of every row of the tables, in the order
        // of the tables; the regret of the experts with the plain code; the
        // time of the experts and of the vote.
        let score = |i: usize| -> (Vec<Sums>, Vec<Vec<f64>>, Vec<f64>) {
            let x = &set.rows[i];
            let theta = set.theta.as_ref().map(|theta| theta[i].as_slice());
            let sums = |steps: &Steps| Sums::of(steps, &lengths, &grid);
            let bits = f64::from(set.alphabet).log2();
            let mut rows = vec![sums(&Steps {
                regret: (0..x.len()).map(|t| theta.map_or(bits, |theta| divergence(theta[t], 0.5))).collect(),
                wrong: vec![true; x.len()],
            })];
            if let Some(theta) = theta {
                // The best that can be done: the likelier symbol.
                let wrong = x.iter().zip(theta).map(|(&c, &p)| Symbol::from(p > 0.5) != c).collect();
                rows.push(sums(&Steps { regret: vec![0.0; x.len()], wrong }));
            }
            let mut all: Vec<Vec<Option<Symbol>>> = Vec::with_capacity(experts.len());
            let mut plain = Vec::with_capacity(experts.len());
            let mut seconds = Vec::with_capacity(experts.len() + 1);
            for name in experts {
                let (guesses, time) = own_guesses(name, set.alphabet, x);
                seconds.push(time);
                rows.push(sums(&mixture(&[&guesses], &HALF_LIVES, x, set.alphabet, theta, true)));
                let steps = mixture(&[&guesses], &HALF_LIVES[..1], x, set.alphabet, theta, true);
                plain.push(cumulative(steps.regret.iter().copied(), &lengths));
                all.push(guesses);
            }
            if with_vote {
                let (guesses, time) = own_guesses("vote5", set.alphabet, x);
                seconds.push(time);
                rows.push(sums(&mixture(&[&guesses], &HALF_LIVES, x, set.alphabet, theta, true)));
            }
            if with_blend {
                let all: Vec<&[Option<Symbol>]> = all.iter().map(Vec::as_slice).collect();
                rows.push(sums(&mixture(&all, &HALF_LIVES, x, set.alphabet, theta, false)));
            }
            for program in programs {
                let range = offsets[i]..offsets[i + 1];
                let stochastic = theta.map(|theta| {
                    let odds = program.log_odds.as_ref().unwrap_or_else(|| panic!("{}: no odds", program.name));
                    (theta, &odds[range.clone()])
                });
                rows.push(sums(&external(
                    &program.log_probability[range.clone()],
                    &program.most_probable[range],
                    x,
                    stochastic,
                )));
            }
            (rows, plain, seconds)
        };
        let scored = in_parallel(set.rows.len(), threads, score);

        // The rows of the tables: the references, the predictors of the
        // crate and what is made of them, the programs.
        let tally = |name: &str| Tally::new(name, groups.len(), lengths.len(), grid.len());
        let mut tallies = vec![tally("uniform distribution")];
        tallies[0].guesses = false;
        if stochastic {
            tallies.push(tally("the source itself"));
        }
        let first_expert = tallies.len();
        for name in experts {
            let mut expert = tally(&display(name));
            expert.plain = Some(vec![Moments::default(); lengths.len()]);
            tallies.push(expert);
        }
        if with_vote {
            tallies.push(tally(&display("vote5")));
        }
        if with_blend {
            tallies.push(tally("Bayes mixture of the above"));
        }
        tallies.extend(programs.iter().map(|program| tally(&program.name)));
        let mut seconds = vec![0.0; experts.len() + usize::from(with_vote)];
        let mut program_bound = Moments::default();
        for (i, (rows, plain, times)) in scored.iter().enumerate() {
            let group = 1 + groups[1..].iter().position(|g| *g == set.family[i]).expect("a family");
            for (tally, sums) in tallies.iter_mut().zip(rows) {
                tally.add(sums, group, &lengths);
            }
            for (e, sums) in plain.iter().enumerate() {
                let moments = tallies[first_expert + e].plain.as_mut().expect("the plain code");
                for (m, &sum) in moments.iter_mut().zip(sums) {
                    m.add(sum);
                }
            }
            for (total, time) in seconds.iter_mut().zip(times) {
                *total += time;
            }
            if set.family[i] == "utm" {
                program_bound.add(set.knob[i] as f64 * 7f64.log2());
            }
        }
        let symbols = set.symbols().max(1) as f64;
        for (e, time) in seconds.iter().enumerate() {
            tallies[first_expert + e].micros = Some(1e6 * time / symbols);
        }
        if with_blend {
            let blend = first_expert + experts.len() + usize::from(with_vote);
            tallies[blend].micros = Some(1e6 * seconds[..experts.len()].iter().sum::<f64>() / symbols);
        }
        let first_program = tallies.len() - programs.len();
        for (program, tally) in programs.iter().zip(&mut tallies[first_program..]) {
            tally.micros = program.micros;
            tally.note = program.note.clone();
        }
        let sequences = (0..groups.len())
            .map(
                |g| if g == 0 { set.rows.len() } else { set.family.iter().filter(|f| **f == groups[g]).count() } as f64,
            )
            .collect();
        Report {
            lengths,
            grid,
            groups,
            sequences,
            stochastic,
            tallies,
            program_bound: (program_bound.n > 0.0).then_some(program_bound),
        }
    }

    fn print(&self, title: &str, out: &mut impl Write) {
        let what = if self.stochastic { "regret" } else { "log-loss" };
        for (i, length) in self.lengths.iter().enumerate() {
            writeln!(out, "### {title}: the first {length} symbols of {} sequences", self.sequences[0]).unwrap();
            writeln!(out).unwrap();
            writeln!(out, "| predictor | mistakes | right, % | {what}, bits | with the plain code | µs per symbol | |")
                .unwrap();
            writeln!(out, "|---|--:|--:|--:|--:|--:|---|").unwrap();
            for tally in &self.tallies {
                let cell = &tally.cells[0][i];
                let (mistakes, right) = if tally.guesses {
                    (pm(&cell.mistakes), format!("{:.2}", 100.0 * cell.accuracy()))
                } else {
                    (String::new(), String::new())
                };
                writeln!(
                    out,
                    "| {} | {mistakes} | {right} | {} | {} | {} | {} |",
                    tally.name,
                    pm(&cell.regret),
                    tally.plain.as_ref().map(|plain| pm(&plain[i])).unwrap_or_default(),
                    tally.micros.map(|m| format!("{m:.2}")).unwrap_or_default(),
                    tally.note,
                )
                .unwrap();
            }
            writeln!(out).unwrap();
            if let Some(bound) = &self.program_bound {
                writeln!(
                    out,
                    "The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: {} bits.",
                    pm(bound)
                )
                .unwrap();
                writeln!(out).unwrap();
            }
            if self.groups.len() > 2 {
                for (label, show) in [(format!("{what}, bits"), true), ("right, %".to_owned(), false)] {
                    writeln!(out, "By family, {label}:").unwrap();
                    writeln!(out).unwrap();
                    writeln!(out, "| predictor | {} |", self.groups[1..].join(" | ")).unwrap();
                    writeln!(out, "|---|{}", "--:|".repeat(self.groups.len() - 1)).unwrap();
                    writeln!(
                        out,
                        "| *sequences* | {} |",
                        self.sequences[1..].iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" | ")
                    )
                    .unwrap();
                    for tally in self.tallies.iter().filter(|t| show || t.guesses) {
                        let cells: Vec<String> = (1..self.groups.len())
                            .map(|g| {
                                let cell = &tally.cells[g][i];
                                if show {
                                    format!("{:.1}", cell.regret.mean())
                                } else {
                                    format!("{:.1}", 100.0 * cell.accuracy())
                                }
                            })
                            .collect();
                        writeln!(out, "| {} | {} |", tally.name, cells.join(" | ")).unwrap();
                    }
                    writeln!(out).unwrap();
                }
            }
        }
    }

    /// Writes `PREFIX.summary.csv` (a line per predictor, group and length),
    /// `PREFIX.curves.csv` (the mean cumulative regret and mistakes along
    /// the sequence) and `PREFIX.sequences.csv` (a line per predictor and
    /// sequence).
    fn write_csv(&self, set: &TestSet, prefix: &str) {
        let create = |name: &str| {
            let path = format!("{prefix}.{name}.csv");
            BufWriter::new(File::create(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
        };
        let quoted = |name: &str| format!("\"{}\"", name.replace('"', "'"));
        let mut out = create("summary");
        writeln!(
            out,
            "predictor,group,length,sequences,regret,regret_error,regret_plain,mistakes,mistakes_error,accuracy,micros_per_symbol"
        )
        .unwrap();
        for tally in &self.tallies {
            for (g, group) in self.groups.iter().enumerate() {
                for (i, length) in self.lengths.iter().enumerate() {
                    let cell = &tally.cells[g][i];
                    writeln!(
                        out,
                        "{},{group},{length},{},{:.4},{:.4},{},{:.4},{:.4},{:.6},{}",
                        quoted(&tally.name),
                        cell.regret.n,
                        cell.regret.mean(),
                        cell.regret.error(),
                        tally
                            .plain
                            .as_ref()
                            .filter(|_| g == 0)
                            .map(|p| format!("{:.4}", p[i].mean()))
                            .unwrap_or_default(),
                        cell.mistakes.mean(),
                        cell.mistakes.error(),
                        cell.accuracy(),
                        tally.micros.map(|m| format!("{m:.3}")).unwrap_or_default(),
                    )
                    .unwrap();
                }
            }
        }
        let mut out = create("curves");
        writeln!(out, "predictor,length,regret,mistakes").unwrap();
        for tally in &self.tallies {
            for (&length, (regret, mistakes)) in self.grid.iter().zip(&tally.curve) {
                let n = self.sequences[0];
                writeln!(out, "{},{length},{:.4},{:.4}", quoted(&tally.name), regret / n, mistakes / n).unwrap();
            }
        }
        let mut out = create("sequences");
        let columns: Vec<String> = self.lengths.iter().map(|l| format!("regret_{l},mistakes_{l}")).collect();
        writeln!(out, "predictor,sequence,family,knob,n,z,{}", columns.join(",")).unwrap();
        for tally in &self.tallies {
            for (i, row) in tally.rows.iter().enumerate() {
                let values: Vec<String> = row.iter().map(|(r, m)| format!("{r:.3},{m}")).collect();
                writeln!(
                    out,
                    "{},{i},{},{},{},{},{}",
                    quoted(&tally.name),
                    set.family[i],
                    set.knob[i],
                    set.rows[i].len(),
                    set.z[i],
                    values.join(",")
                )
                .unwrap();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::MistakeCode;
    use crate::sources::{self, Source};

    fn some(guesses: &[Symbol]) -> Vec<Option<Symbol>> {
        guesses.iter().map(|&g| Some(g)).collect()
    }

    #[test]
    fn the_plain_code_is_the_code_of_the_mistakes() {
        // With a single estimate that forgets nothing, the bits are those
        // of `MistakeCode`: the estimate of Krichevsky and Trofimov for
        // right or wrong, and the symbol among the others when wrong.
        let x: Vec<Symbol> = (0..300u32).map(|t| (t * t / 7) % 5).collect();
        let guesses: Vec<Option<Symbol>> =
            (0..300u32).map(|t| Some(if t % 3 == 0 { 4 } else { (t * t / 7) % 5 })).collect();
        let steps = mixture(&[&guesses], &[f64::INFINITY], &x, 5, None, true);
        let mut code = MistakeCode::new(5);
        for (g, c) in guesses.iter().zip(&x) {
            code.record(true, *g == Some(*c));
        }
        let bits: f64 = steps.regret.iter().sum();
        assert!((bits - code.bits()).abs() < 1e-6, "{bits} and {}", code.bits());
        let mistakes = steps.wrong.iter().filter(|&&w| w).count();
        assert_eq!(mistakes, guesses.iter().zip(&x).filter(|(g, c)| **g != Some(**c)).count());
        // No guess: every symbol is equally likely, and nothing is learnt.
        let silent = mixture(&[&[None, None, Some(1)]], &[f64::INFINITY], &[1, 0, 1], 4, None, true);
        assert!((silent.regret[0] - 2.0).abs() < 1e-12 && (silent.regret[1] - 2.0).abs() < 1e-12);
        assert!((silent.regret[2] - 1.0).abs() < 1e-12);
        assert_eq!(silent.wrong, [true, true, false]);
    }

    #[test]
    fn forgetting_pays_when_the_mistakes_come_early() {
        // Wrong half of the time for 40 rounds, then always right.
        let x = vec![1; 256];
        let guesses: Vec<Option<Symbol>> = (0..256).map(|t| Some(Symbol::from(t >= 40 || t % 2 == 0))).collect();
        let total =
            |half_lives: &[f64]| -> f64 { mixture(&[&guesses], half_lives, &x, 2, None, true).regret.iter().sum() };
        let plain = total(&[f64::INFINITY]);
        let adaptive = total(&HALF_LIVES);
        // About log2 (256 choose 20) = 98 bits, and a few more for not
        // knowing the 20, against some 60.
        assert!(plain > 95.0 && plain < 110.0, "{plain}");
        assert!(adaptive < plain - 30.0, "{adaptive} against {plain}");
        // A mixture is at most the logarithm of the number of its parts
        // worse than any part.
        for half_life in HALF_LIVES {
            assert!(adaptive <= total(&[half_life]) + 2.0 + 1e-9);
        }
        // Several experts: at most log2 of their number more than the best.
        let bad: Vec<Option<Symbol>> = vec![Some(0); 256];
        let good = some(&vec![1; 256]);
        let both = mixture(&[&bad, &good, &guesses], &HALF_LIVES, &x, 2, None, false);
        let best: f64 = mixture(&[&good], &HALF_LIVES, &x, 2, None, true).regret.iter().sum();
        let bits: f64 = both.regret.iter().sum();
        assert!(bits <= best + 3f64.log2() + 1e-9 && bits >= best - 1e-9, "{bits} against {best}");
        // The mixture soon guesses what the good expert guesses.
        assert!(both.wrong[8..].iter().all(|&w| !w));
    }

    #[test]
    fn the_mixture_is_a_probability_distribution() {
        // Over three symbols, with experts that are worse than chance: the
        // probabilities of the symbols sum to one at every step, so the
        // losses of the three possible continuations satisfy Kraft.
        let guesses = [some(&[0, 0, 1, 2, 0]), some(&[1, 1, 1, 0, 2])];
        let all: Vec<&[Option<Symbol>]> = guesses.iter().map(Vec::as_slice).collect();
        let past = [2, 2, 0, 1];
        let mut sum = 0.0;
        let mut best = (0.0, 0);
        for next in 0..3 {
            let mut x = past.to_vec();
            x.push(next);
            let steps = mixture(&all, &HALF_LIVES, &x, 3, None, false);
            let p = 2f64.powf(-steps.regret[4]);
            sum += p;
            if p > best.0 {
                best = (p, next);
            }
            // Wrong exactly when the symbol is not the most probable one.
            assert_eq!(steps.wrong[4], next != 1, "{next}: {p}");
        }
        assert!((sum - 1.0).abs() < 1e-12, "{sum}");
        // Both experts were always wrong, and now guess 0 and 2: the
        // symbol that nobody guesses is the most probable.
        assert_eq!(best.1, 1);
    }

    #[test]
    fn regret_against_a_stochastic_source() {
        // A coin that shows 1 with probability 0.9, predicted with 0.5:
        // 1 - H(0.9) bits per step, whatever comes.
        let expected = 1.0 + 0.9 * 0.9f64.log2() + 0.1 * 0.1f64.log2();
        assert!((divergence(0.9, 0.5) - expected).abs() < 1e-12);
        assert!(divergence(0.3, 0.3).abs() < 1e-12);
        assert!((divergence_from_odds(0.9, 0.0) - expected).abs() < 1e-12);
        // Sure of a 1 that the source is sure of too: nothing lost, even
        // when the odds are infinite.
        assert_eq!(divergence_from_odds(1.0, f64::INFINITY), 0.0);
        assert_eq!(divergence_from_odds(0.0, f64::NEG_INFINITY), 0.0);
        assert!((divergence_from_odds(1.0, 50.0) - 50f64.exp().recip().ln_1p() / std::f64::consts::LN_2).abs() < 1e-30);
        assert!((divergence(1.0, 0.25) - 2.0).abs() < 1e-12 && (divergence(0.0, 0.75) - 2.0).abs() < 1e-12);
        assert!(divergence(0.5, 0.0) > 100.0);
        let theta = [0.9, 0.9, 0.2];
        let x = [1, 0, 0];
        // A program that gave 0.8, 0.8 and 0.2 to a 1.
        let lp = [0.8f32.ln(), 0.2f32.ln(), 0.8f32.ln()];
        let odds = [4f32.ln(), 4f32.ln(), 0.25f32.ln()];
        let steps = external(&lp, &[1, 1, 0], &x, Some((&theta, &odds)));
        assert!((steps.regret[0] - divergence(0.9, 0.8)).abs() < 1e-6);
        assert!((steps.regret[1] - divergence(0.9, 0.8)).abs() < 1e-6);
        assert!(steps.regret[2].abs() < 1e-6);
        assert_eq!(steps.wrong, [false, true, false]);
        // Without the probabilities of the source: the log-loss.
        let steps = external(&lp, &[1, 1, 0], &x, None);
        assert!((steps.regret[1] + 0.2f64.log2()).abs() < 1e-6);
        // A predictor of the crate against the coin: the same divergence,
        // with the probability that its code gives to a 1.
        let steps = mixture(&[&[Some(1), Some(1), Some(0)]], &[f64::INFINITY], &x, 2, Some(&theta), true);
        assert!((steps.regret[0] - divergence(0.9, 0.5)).abs() < 1e-12);
        // After one right guess the confidence is 3/4.
        assert!((steps.regret[1] - divergence(0.9, 0.75)).abs() < 1e-12);
        // After a right and a wrong one it is 1/2: the guess 0 gives 1/2 to a 1.
        assert!((steps.regret[2] - divergence(0.2, 0.5)).abs() < 1e-12);
    }

    #[test]
    fn sums_along_a_sequence() {
        let values = [1.0, 2.0, 4.0, 8.0];
        assert_eq!(cumulative(values.iter().copied(), &[0, 1, 3, 4, 9]), [0.0, 1.0, 7.0, 15.0, 15.0]);
        assert_eq!(cumulative(std::iter::empty(), &[2, 5]), [0.0, 0.0]);
        assert_eq!(in_parallel(50, 4, |i| i * i), (0..50).map(|i| i * i).collect::<Vec<_>>());
        assert_eq!(in_parallel(0, 4, |i| i), Vec::<usize>::new());
        let g = grid(1000, &[256, 5000]);
        assert!(g.starts_with(&[1, 2, 3]) && g.contains(&256) && g.last() == Some(&1000) && !g.contains(&5000));
        assert!(g.windows(2).all(|w| w[0] < w[1]) && g.len() < 90);
        assert_eq!(grid(5, &[5]), [1, 2, 3, 4, 5]);
        let mut m = Moments::default();
        for v in [1.0, 2.0, 3.0, 4.0] {
            m.add(v);
        }
        // Mean 2.5, sample variance 5/3: standard error sqrt(5/12).
        assert!((m.mean() - 2.5).abs() < 1e-12 && (m.error() - (5.0f64 / 12.0).sqrt()).abs() < 1e-12);
    }

    #[test]
    fn a_report_on_a_test_set() {
        let dir = std::env::temp_dir().join(format!("strpred-regret-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("a directory");
        let prefix = dir.join("classes").to_string_lossy().into_owned();
        sources::write_test_set(Source::Classes, 3, 60, 200, &prefix);
        let set = TestSet::read(&prefix);
        assert_eq!((set.alphabet, set.rows.len(), set.symbols()), (2, 60, 60 * 200));
        // A program that is always sure of the truth, and one that tosses a coin.
        let symbols = set.symbols();
        let truth: Vec<u8> = set.rows.iter().flatten().map(|&c| c as u8).collect();
        fs::write(format!("{prefix}.oracle.lp"), vec![0u8; 4 * symbols]).unwrap();
        fs::write(format!("{prefix}.oracle.arg"), &truth).unwrap();
        fs::write(format!("{prefix}.oracle.info"), format!("parameters 12\ncpu_seconds {}\n", symbols as f64 * 2e-6))
            .unwrap();
        let half: Vec<u8> = std::iter::repeat_n(0.5f32.ln().to_le_bytes(), symbols).flatten().collect();
        fs::write(format!("{prefix}.coin.lp"), half).unwrap();
        fs::write(format!("{prefix}.coin.arg"), vec![0u8; symbols]).unwrap();
        let programs = vec![
            Program::open(&format!("oracle={prefix}.oracle"), symbols),
            Program::open(&format!("coin={prefix}.coin"), symbols),
        ];
        let experts: Vec<&str> = OWN.split(',').collect();
        let report = Report::run(&set, &experts, &programs, Some(vec![64, 200]), 3);
        // The same with one thread.
        let single = Report::run(&set, &experts, &programs, Some(vec![64, 200]), 1);
        for (a, b) in report.tallies.iter().zip(&single.tallies) {
            assert_eq!((&a.name, &a.rows, &a.curve), (&b.name, &b.rows, &b.curve));
        }
        let names: Vec<&str> = report.tallies.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "uniform distribution",
                "LZP",
                "TP(2)",
                "TP(3)",
                "P³({2, 3})",
                "Berlekamp-Massey",
                "weighted majority of the five",
                "Bayes mixture of the above",
                "oracle",
                "coin"
            ]
        );
        assert_eq!(report.groups.len(), 7);
        assert_eq!(report.sequences.iter().skip(1).sum::<f64>(), 60.0);
        let by_name = |name: &str| report.tallies.iter().find(|t| t.name == name).expect("a row");
        // The uniform distribution and the coin lose a bit per symbol.
        for name in ["uniform distribution", "coin"] {
            let cells = &by_name(name).cells[0];
            assert!((cells[0].regret.mean() - 64.0).abs() < 1e-4 && (cells[1].regret.mean() - 200.0).abs() < 1e-4);
        }
        let oracle = by_name("oracle");
        assert_eq!((oracle.cells[0][1].regret.mean(), oracle.cells[0][1].mistakes.sum), (0.0, 0.0));
        assert!((oracle.micros.unwrap() - 2.0).abs() < 1e-9 && oracle.note == "12 parameters");
        assert_eq!(oracle.cells[0][1].accuracy(), 1.0);
        // The predictors of the crate: the mistakes are those of `evaluate`.
        for (name, shown) in [("lzp", "LZP"), ("bm", "Berlekamp-Massey")] {
            let mistakes: u64 =
                set.rows.iter().map(|x| crate::eval::evaluate(&mut *versus::named(name, 2), x, 2).mistakes).sum();
            let tally = by_name(shown);
            assert_eq!(tally.cells[0][1].mistakes.sum, mistakes as f64);
            // The adaptive code is at most two bits behind the plain one.
            let plain = tally.plain.as_ref().unwrap()[1].mean();
            assert!(tally.cells[0][1].regret.mean() <= plain + 2.0);
            assert!(tally.micros.unwrap() > 0.0);
        }
        // The mixture is within log2(5 * 4) bits of every expert, on
        // average as on every sequence.
        let blend = by_name("Bayes mixture of the above");
        for shown in ["LZP", "TP(2)", "TP(3)", "P³({2, 3})", "Berlekamp-Massey"] {
            let expert = by_name(shown);
            assert!(blend.cells[0][1].regret.mean() <= expert.cells[0][1].regret.mean() + 5f64.log2() + 1e-9);
            for (ours, theirs) in blend.rows.iter().zip(&expert.rows) {
                assert!(ours[1].0 <= theirs[1].0 + 5f64.log2() + 1e-6);
            }
        }
        // Every family counts in the whole, and the registers are for
        // Berlekamp-Massey.
        let register = report.groups.iter().position(|g| g == "lfsr").expect("the family");
        let bm = by_name("Berlekamp-Massey");
        assert!(bm.cells[register][1].accuracy() > by_name("LZP").cells[register][1].accuracy() + 0.05);
        for tally in &report.tallies {
            let parts: f64 = (1..7).map(|g| tally.cells[g][1].regret.sum).sum();
            assert!((parts - tally.cells[0][1].regret.sum).abs() < 1e-6);
            // The curve ends where the table is.
            let last = tally.curve.last().unwrap();
            assert!((last.0 - tally.cells[0][1].regret.sum).abs() < 1e-6);
            assert!((last.1 - tally.cells[0][1].mistakes.sum).abs() < 1e-6);
            let at_64 = report.grid.iter().position(|&l| l == 64).unwrap();
            assert!((tally.curve[at_64].0 - tally.cells[0][0].regret.sum).abs() < 1e-6);
        }
        // The tables and the files.
        let mut text = Vec::new();
        report.print("a test", &mut text);
        let text = String::from_utf8(text).unwrap();
        assert!(text.contains("### a test: the first 64 symbols of 60 sequences"));
        assert!(text.contains("| oracle | 0.00 ± 0.00 | 100.00 | 0.00 ± 0.00 |  | 2.00 | 12 parameters |"));
        assert!(text.contains("By family, log-loss, bits:") && text.contains("| *sequences* |"));
        report.write_csv(&set, &prefix);
        let summary = fs::read_to_string(format!("{prefix}.summary.csv")).unwrap();
        assert_eq!(summary.lines().count(), 1 + 10 * 7 * 2);
        let curves = fs::read_to_string(format!("{prefix}.curves.csv")).unwrap();
        assert_eq!(curves.lines().count(), 1 + 10 * report.grid.len());
        let sequences = fs::read_to_string(format!("{prefix}.sequences.csv")).unwrap();
        assert_eq!(sequences.lines().count(), 1 + 10 * 60);
        assert!(sequences.lines().nth(1).unwrap().starts_with("\"uniform distribution\",0,"));
        fs::remove_dir_all(&dir).expect("removing the directory");
    }

    #[test]
    fn a_stochastic_test_set() {
        let dir = std::env::temp_dir().join(format!("strpred-regret-voms-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("a directory");
        let prefix = dir.join("voms").to_string_lossy().into_owned();
        sources::write_test_set(Source::Voms { as_released: true }, 3, 80, 128, &prefix);
        let set = TestSet::read(&prefix);
        let theta = set.theta.as_ref().expect("the probabilities");
        // A program that knows the source: its regret is zero and it is as
        // often right as the source lets anyone be.
        let symbols = set.symbols();
        let mut lp = Vec::new();
        let mut arg = Vec::new();
        let mut odds = Vec::new();
        for (x, theta) in set.rows.iter().zip(theta) {
            for (&c, &p) in x.iter().zip(theta) {
                let given = if c == 1 { p } else { 1.0 - p };
                lp.extend((given.ln() as f32).to_le_bytes());
                arg.push(u8::from(p > 0.5));
                odds.extend(((p / (1.0 - p)).ln() as f32).to_le_bytes());
            }
        }
        fs::write(format!("{prefix}.knows.lp"), lp).unwrap();
        fs::write(format!("{prefix}.knows.arg"), arg).unwrap();
        fs::write(format!("{prefix}.knows.odds"), odds).unwrap();
        let programs = vec![Program::open(&format!("knows={prefix}.knows"), symbols)];
        let report = Report::run(&set, &["lzp"], &programs, None, 1);
        let names: Vec<&str> = report.tallies.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["uniform distribution", "the source itself", "LZP", "knows"]);
        let (uniform, source, lzp, knows) =
            (&report.tallies[0], &report.tallies[1], &report.tallies[2], &report.tallies[3]);
        assert!(knows.cells[0][0].regret.mean().abs() < 1e-3, "{}", knows.cells[0][0].regret.mean());
        assert_eq!(knows.cells[0][0].mistakes.sum, source.cells[0][0].mistakes.sum);
        assert_eq!(source.cells[0][0].regret.sum, 0.0);
        // The regret of the uniform distribution is 128 bits minus the
        // entropy of the source.
        let entropy: f64 = theta
            .iter()
            .flatten()
            .map(|&p| -[p, 1.0 - p].iter().filter(|&&q| q > 0.0).map(|q| q * q.log2()).sum::<f64>())
            .sum();
        assert!((uniform.cells[0][0].regret.sum - (80.0 * 128.0 - entropy)).abs() < 1e-6);
        // Nobody is more often right than the source on average, and a
        // predictor that only guesses loses many bits to it.
        assert!(lzp.cells[0][0].mistakes.sum > source.cells[0][0].mistakes.sum);
        assert!(lzp.cells[0][0].regret.mean() > 5.0);
        let mut text = Vec::new();
        report.print("voms", &mut text);
        assert!(String::from_utf8(text).unwrap().contains("| regret, bits |"));
        fs::remove_dir_all(&dir).expect("removing the directory");
    }
}
