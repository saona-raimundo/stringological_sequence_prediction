//! Head to head with other people's predictors.
//!
//! Their implementations are not part of this crate and are not linked into
//! it: they run as separate programs (see `bench/drivers`) that read
//! sequences and write guesses, one line of text per sequence:
//!
//! ```text
//! sequences:  SIGMA N s_0 s_1 ... s_{N-1}        symbols are 0 .. SIGMA-1
//! guesses:    g_0 g_1 ... g_{N-1}                g_t made from s_0 .. s_{t-1}; -1 = no guess;
//!                                                ? = the program was not asked (see `sampled`)
//!             # bits B failures F                optional: log-loss in bits, failures of the program
//! ```
//!
//! `export` writes the sequences of a suite, `versus` reads the guesses back
//! and scores them exactly as it scores the crate's own predictors, and
//! `agree` checks that two files of guesses are the same.
//!
//! A column of `versus` is `NAME=FILE`, or `NAME=LABEL:FILE,LABEL:FILE,...`
//! for a program run with several values of a parameter: every sequence
//! then gets the run with the fewest mistakes on it, chosen in hindsight,
//! and its label is shown in brackets.
//!
//! `sampled` is for programs too slow to be asked at every position: they
//! answer at some positions only, from a bounded number of symbols before
//! each, and are compared there with the crate's predictors, run both on
//! the whole past and on what the programs were given.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Lines, Write};
use std::iter::Peekable;
use std::path::Path;

use strpred::bm::{self, BerlekampMassey};
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::noise::Tolerant;
use strpred::p3::P3;
use strpred::tp::Tp;
use strpred::wm::WeightedMajority;
use strpred::{Predictor, Symbol, seq};

use crate::eval::{MistakeCode, Outcome, evaluate};
use crate::yardstick::{Backoff, Majority};
use crate::{oeis, synthetic};

/// One sequence of a suite.
pub struct Row {
    pub name: String,
    /// A sequence that nobody can predict, there to catch a predictor that
    /// can: it is left out of the totals.
    pub control: bool,
    /// The column of the summary this sequence counts in.
    pub group: usize,
    pub alphabet: u32,
    pub x: Vec<Symbol>,
}

/// A set of sequences and how its results are shown.
pub struct Suite {
    pub title: String,
    pub rows: Vec<Row>,
    /// The names of the groups; a single one for suites shown row by row.
    pub groups: Vec<String>,
    /// Whether every sequence gets a row (otherwise only the groups do).
    pub by_row: bool,
    /// Whether mistakes are shown as shares of the length.
    pub percent: bool,
    /// The crate's own predictors to run next to the others; like the
    /// programs, one may come with several values of a parameter, the best
    /// one for each sequence being chosen in hindsight.
    pub own: Vec<(&'static str, Vec<Own>)>,
    /// The largest order of the back-off yardstick, chosen in hindsight.
    pub backoff: usize,
}

impl Suite {
    /// Keeps, of the crate's own predictors, those with the given names.
    pub fn keep_own(&mut self, names: &[&str]) {
        for name in names {
            assert!(self.own.iter().any(|(own, _)| own == name), "the suite has no predictor called {name}");
        }
        self.own.retain(|(own, _)| names.contains(own));
    }
}

/// A predictor of the crate: the label of its parameter and a way to make
/// one for an alphabet of the given size.
pub type Own = (&'static str, fn(u32) -> Box<dyn Predictor>);

/// Renames the symbols `0, 1, 2, ...` in increasing order of value.
fn dense(x: &[Symbol]) -> (u32, Vec<Symbol>) {
    let mut values: Vec<Symbol> = x.to_vec();
    values.sort_unstable();
    values.dedup();
    let renamed = x.iter().map(|c| values.binary_search(c).expect("a value of the sequence") as Symbol).collect();
    (values.len() as u32, renamed)
}

fn lzp(_: u32) -> Box<dyn Predictor> {
    Box::new(RlbwtLzp::new())
}

fn lzm(_: u32) -> Box<dyn Predictor> {
    Box::new(RlbwtLzm::new())
}

fn tp2(_: u32) -> Box<dyn Predictor> {
    Box::new(Tp::new(2))
}

fn tp3(_: u32) -> Box<dyn Predictor> {
    Box::new(Tp::new(3))
}

fn tp6(_: u32) -> Box<dyn Predictor> {
    Box::new(Tp::new(6))
}

fn alone(name: &'static str, make: fn(u32) -> Box<dyn Predictor>) -> (&'static str, Vec<Own>) {
    (name, vec![("", make)])
}

fn p3(_: u32) -> Box<dyn Predictor> {
    Box::new(P3::new(&[2, 3]))
}

fn vote(_: u32) -> Box<dyn Predictor> {
    Box::new(WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3])))
}

/// The cap on the register of Berlekamp-Massey in the tolerant vote, as in
/// `noise_report`.
const NOISE_BM_CAP: usize = 64;

/// LZP that may doubt what it sees (`strpred::noise`).
fn tolerant_lzp(_: u32) -> Box<dyn Predictor> {
    Box::new(Tolerant::new(RlbwtLzp::new()))
}

/// Berlekamp-Massey that may doubt what it sees, over the smallest field
/// that holds the alphabet.
fn tolerant_bm(alphabet: u32) -> Box<dyn Predictor> {
    Box::new(Tolerant::new(BerlekampMassey::with_cap(field(alphabet), NOISE_BM_CAP)))
}

/// The vote over the tolerant LZP, P³ and the tolerant Berlekamp-Massey.
fn tolerant_vote(alphabet: u32) -> Box<dyn Predictor> {
    Box::new(
        WeightedMajority::new()
            .with(Tolerant::new(RlbwtLzp::new()))
            .with(P3::new(&[2, 3]))
            .with(Tolerant::new(BerlekampMassey::with_cap(field(alphabet), NOISE_BM_CAP))),
    )
}

fn bytes_of(path: &str, limit: usize) -> Row {
    let data = fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let name = Path::new(path).file_name().map_or_else(|| path.to_owned(), |f| f.to_string_lossy().into_owned());
    Row {
        name,
        control: false,
        group: 0,
        alphabet: 256,
        x: data.iter().take(limit).map(|&b| Symbol::from(b)).collect(),
    }
}

/// The suite named by the arguments:
///
/// ```text
/// synthetic EXP [SKIP...]   the crate's sequences at length 2^EXP, without those whose name contains a SKIP
/// small EXP                 the same with three shift-register sequences, and with TP among the predictors
/// files FILE...             byte files
/// head BYTES FILE...        the first BYTES bytes of byte files
/// oeis SEQ_DIR MIN_TERMS    the OEIS sequences with 2 to 10 values among at least MIN_TERMS terms
/// lists DIR MIN LIMIT       OEIS term lists (b-files), the first LIMIT terms of each: those with
///                           at least MIN terms and 2 to 10 values
/// lines FILE                sequences in the exchange format, as they are
/// ```
pub fn suite(args: &[String]) -> Suite {
    let one = vec![String::new()];
    match args.first().map(String::as_str) {
        Some("synthetic") if args.len() >= 2 => {
            let exp: u32 = args[1].parse().expect("an exponent");
            let rows = synthetic::sequences(exp)
                .into_iter()
                .filter(|(name, _, _)| !args[2..].iter().any(|skip| name.contains(skip.as_str())))
                .map(|(name, kind, x)| {
                    let (alphabet, x) = dense(&x);
                    Row { name, control: kind == "control", group: 0, alphabet, x }
                })
                .collect();
            Suite {
                title: format!("The crate's sequences, 2^{exp} symbols"),
                rows,
                groups: one,
                by_row: true,
                percent: false,
                own: vec![alone("LZP", lzp), alone("P³({2,3})", p3), alone("vote", vote)],
                backoff: 16,
            }
        }
        Some("small") if args.len() == 2 => {
            let exp: u32 = args[1].parse().expect("an exponent");
            let rows = synthetic::sequences(exp)
                .into_iter()
                .chain(synthetic::registers(1 << exp))
                .map(|(name, kind, x)| {
                    let (alphabet, x) = dense(&x);
                    Row { name, control: kind == "control", group: 0, alphabet, x }
                })
                .collect();
            Suite {
                title: format!("The crate's sequences and three shift-register sequences, 2^{exp} symbols"),
                rows,
                groups: one,
                by_row: true,
                percent: false,
                own: vec![
                    alone("LZP", lzp),
                    ("TP(k)", vec![("2", tp2), ("3", tp3), ("6", tp6)]),
                    alone("P³({2,3})", p3),
                    alone("vote", vote),
                ],
                backoff: 16,
            }
        }
        Some("noisy") if args.len() == 4 => {
            let exp: u32 = args[1].parse().expect("an exponent");
            let rate: f64 = args[2].parse().expect("the share of the symbols that is changed");
            let seed: u64 = args[3].parse().expect("a seed");
            let rows = synthetic::for_noise(exp)
                .into_iter()
                .map(|(name, alphabet, clean)| Row {
                    name,
                    control: false,
                    group: 0,
                    alphabet,
                    x: seq::with_noise(&clean, alphabet, rate, seed),
                })
                .collect();
            Suite {
                title: format!(
                    "The sequences of NOISE.md, 2^{exp} symbols, {}% of them changed",
                    (rate * 1e4).round() / 100.0
                ),
                rows,
                groups: one,
                by_row: true,
                percent: false,
                own: vec![
                    alone("LZP", lzp),
                    alone("P³({2,3})", p3),
                    alone("tolerant LZP", tolerant_lzp),
                    alone("tolerant BM", tolerant_bm),
                    alone("tolerant vote", tolerant_vote),
                ],
                backoff: 16,
            }
        }
        Some("files") if args.len() >= 2 => Suite {
            title: "Byte files".into(),
            rows: args[1..].iter().map(|f| bytes_of(f, usize::MAX)).collect(),
            groups: one,
            by_row: true,
            percent: true,
            own: vec![alone("LZP", lzp), alone("LZM", lzm)],
            backoff: 6,
        },
        Some("head") if args.len() >= 3 => {
            let limit: usize = args[1].parse().expect("a number of bytes");
            Suite {
                title: format!("Byte files, the first {limit} bytes"),
                rows: args[2..].iter().map(|f| bytes_of(f, limit)).collect(),
                groups: one,
                by_row: true,
                percent: true,
                own: vec![alone("LZP", lzp), alone("LZM", lzm)],
                backoff: 6,
            }
        }
        Some("oeis") if args.len() >= 3 => {
            let min_terms: usize = args[2].parse().expect("a number of terms");
            let rows = oeis::entries(Path::new(&args[1]))
                .into_iter()
                .filter(|e| e.terms.len() >= min_terms && (2..=10).contains(&e.alphabet))
                .map(|e| {
                    let group = match e.alphabet {
                        2 => 0,
                        3 | 4 => 1,
                        _ => 2,
                    };
                    Row { name: e.id, control: false, group, alphabet: e.alphabet, x: e.terms }
                })
                .collect();
            Suite {
                title: format!("The OEIS sequences over small alphabets, at least {min_terms} terms"),
                rows,
                groups: vec!["2 values".into(), "3 or 4 values".into(), "5 to 10 values".into()],
                by_row: false,
                percent: true,
                own: vec![
                    alone("LZP", lzp),
                    alone("LZM", lzm),
                    alone("TP(2)", tp2),
                    alone("P³({2,3})", p3),
                    alone("vote(LZP, P³)", vote),
                ],
                backoff: 8,
            }
        }
        Some("lists") if args.len() == 4 => {
            let min_terms: usize = args[2].parse().expect("a number of terms");
            let limit: usize = args[3].parse().expect("a number of terms");
            let mut files: Vec<_> = fs::read_dir(&args[1])
                .unwrap_or_else(|e| panic!("{}: {e}", args[1]))
                .flatten()
                .map(|f| f.path())
                .collect();
            files.sort();
            let rows: Vec<Row> = files
                .iter()
                .filter_map(|path| {
                    let (x, alphabet) = oeis::term_list(path, limit)?;
                    let group = match alphabet {
                        2 => 0,
                        3 | 4 => 1,
                        5..=10 => 2,
                        _ => return None,
                    };
                    let name = path.file_stem().map_or_else(String::new, |f| f.to_string_lossy().into_owned());
                    (x.len() >= min_terms).then_some(Row { name, control: false, group, alphabet, x })
                })
                .collect();
            Suite {
                title: format!(
                    "OEIS term lists: {} of the {} files, those with at least {min_terms} terms and 2 to 10 values; the first {limit} terms",
                    rows.len(),
                    files.len()
                ),
                rows,
                groups: vec!["2 values".into(), "3 or 4 values".into(), "5 to 10 values".into()],
                by_row: false,
                percent: true,
                own: vec![
                    alone("LZP", lzp),
                    alone("LZM", lzm),
                    alone("TP(2)", tp2),
                    alone("P³({2,3})", p3),
                    alone("vote(LZP, P³)", vote),
                ],
                backoff: 8,
            }
        }
        Some("lines") if args.len() == 2 => {
            let text = fs::read_to_string(&args[1]).unwrap_or_else(|e| panic!("{}: {e}", args[1]));
            let rows = text
                .lines()
                .enumerate()
                .map(|(i, line)| {
                    let mut fields = line.split_whitespace().map(|f| f.parse::<u64>().expect("a number"));
                    let alphabet = fields.next().expect("an alphabet size") as u32;
                    let n = fields.next().expect("a length") as usize;
                    let x: Vec<Symbol> = fields.map(|c| c as Symbol).collect();
                    assert_eq!(x.len(), n, "line {}", i + 1);
                    Row { name: format!("sequence {}", i + 1), control: false, group: 0, alphabet, x }
                })
                .collect();
            Suite {
                title: format!("The sequences of {}", args[1]),
                rows,
                groups: one,
                by_row: true,
                percent: false,
                own: vec![alone("LZP", lzp)],
                backoff: 8,
            }
        }
        _ => {
            eprintln!(
                "a suite: synthetic EXP [SKIP...] | small EXP | files FILE... | head BYTES FILE... | oeis SEQ_DIR MIN_TERMS | lists DIR MIN LIMIT | lines FILE"
            );
            std::process::exit(2);
        }
    }
}

/// Writes the sequences of a suite, one per line.
pub fn export(suite: &Suite, out: &mut impl Write) {
    for row in &suite.rows {
        let mut line = format!("{} {}", row.alphabet, row.x.len());
        for c in &row.x {
            line.push(' ');
            line.push_str(&c.to_string());
        }
        writeln!(out, "{line}").expect("the output");
    }
}

/// The largest register that Berlekamp-Massey keeps in the vote of three.
const BM_CAP: usize = 1024;

/// The smallest prime that is at least `alphabet`: the field in which
/// Berlekamp-Massey reads the symbols `0 .. alphabet - 1`.
fn field(alphabet: u32) -> u32 {
    (alphabet.max(2)..).find(|&p| bm::is_prime(p)).expect("a prime")
}

/// One of the crate's predictors or yardsticks, by name: `lzp`, `lzm`,
/// `tp2`, `tp3`, `tp6`, `p3`, `vote`, `bm` (Berlekamp-Massey over the
/// smallest field that holds the alphabet), `vote3` (the vote with it as a
/// third expert), `vote5` (the vote over LZP, TP(2), TP(3), P³ and
/// Berlekamp-Massey), `tlzp`, `tbm` and `tvote` (the tolerant LZP, the
/// tolerant Berlekamp-Massey and the vote over them and P³), `majority`
/// (the most frequent symbol so far), or `backoff:K`.
pub fn named(name: &str, alphabet: u32) -> Box<dyn Predictor> {
    match name {
        "bm" => Box::new(BerlekampMassey::new(field(alphabet))),
        "vote5" => Box::new(
            WeightedMajority::new()
                .with(RlbwtLzp::new())
                .with(Tp::new(2))
                .with(Tp::new(3))
                .with(P3::new(&[2, 3]))
                .with(BerlekampMassey::with_cap(field(alphabet), BM_CAP)),
        ),
        "majority" => Box::new(Majority::default()),
        "vote3" => Box::new(
            WeightedMajority::new()
                .with(RlbwtLzp::new())
                .with(P3::new(&[2, 3]))
                .with(BerlekampMassey::with_cap(field(alphabet), BM_CAP)),
        ),
        "tlzp" => tolerant_lzp(alphabet),
        "tbm" => tolerant_bm(alphabet),
        "tvote" => tolerant_vote(alphabet),
        "lzp" => lzp(alphabet),
        "lzm" => lzm(alphabet),
        "tp2" => tp2(alphabet),
        "tp3" => tp3(alphabet),
        "tp6" => tp6(alphabet),
        "p3" => p3(alphabet),
        "vote" => vote(alphabet),
        _ => match name.strip_prefix("backoff:").and_then(|k| k.parse().ok()) {
            Some(k) => Box::new(Backoff::new(k)),
            None => {
                eprintln!(
                    "a predictor: lzp | lzm | tp2 | tp3 | tp6 | p3 | vote | bm | vote3 | vote5 | tlzp | tbm | tvote | majority | backoff:K"
                );
                std::process::exit(2);
            }
        },
    }
}

/// Writes the guesses of one of the crate's predictors on a suite, in the
/// format of the programs, so that a long run is made once and its guesses
/// are read back by `versus` like anybody else's.
pub fn guesses(name: &str, suite: &Suite, out: &mut impl Write) {
    for row in &suite.rows {
        let mut predictor = named(name, row.alphabet);
        let mut line = String::with_capacity(2 * row.x.len());
        for &c in &row.x {
            if !line.is_empty() {
                line.push(' ');
            }
            match predictor.predict() {
                Some(guess) => line.push_str(&guess.to_string()),
                None => line.push_str("-1"),
            }
            predictor.update(c);
        }
        writeln!(out, "{line}").expect("the output");
        out.flush().expect("the output");
    }
}

/// Writes, for every sequence of a suite, the `horizon` symbols that come
/// next by one of the crate's predictors: it reads the sequence, then is
/// fed its own guesses. One line per sequence, as `guesses` writes them.
///
/// Panics if the predictor has no guess, which the predictors of the crate
/// only do before their first symbol: an empty sequence has no forecast.
pub fn rollout(name: &str, horizon: usize, suite: &Suite, out: &mut impl Write) {
    for row in &suite.rows {
        let mut predictor = named(name, row.alphabet);
        for &c in &row.x {
            predictor.update(c);
        }
        let mut line = String::with_capacity(2 * horizon);
        for step in 0..horizon {
            let guess = predictor
                .predict()
                .unwrap_or_else(|| panic!("{name} has no guess for {} after {} symbols", row.name, row.x.len() + step));
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(&guess.to_string());
            predictor.update(guess);
        }
        writeln!(out, "{line}").expect("the output");
        out.flush().expect("the output");
    }
}

/// What a program answered for one sequence.
pub struct Answer {
    pub guesses: Vec<Option<Symbol>>,
    /// The positions the program was asked about; `None` if all.
    pub asked: Option<Vec<bool>>,
    /// The log-loss it reports, in bits.
    pub bits: Option<f64>,
    /// The number of times it reports having failed to answer.
    pub failures: u64,
}

/// A file of guesses.
struct Reader {
    label: String,
    path: String,
    lines: Peekable<Lines<BufReader<File>>>,
}

impl Reader {
    /// The answer for the next sequence, which has `n` symbols; `None` when
    /// the file has no more.
    fn next(&mut self, n: usize) -> Option<Answer> {
        let line = loop {
            let line = self.lines.next()?.expect("a line of guesses");
            if !line.starts_with('#') {
                break line;
            }
        };
        let asked: Vec<bool> = line.split_whitespace().map(|g| g != "?").collect();
        let guesses: Vec<Option<Symbol>> = line
            .split_whitespace()
            .map(|g| {
                let g: i64 = if g == "?" {
                    -1
                } else {
                    g.parse().unwrap_or_else(|_| panic!("{}: {g} is not a guess", self.path))
                };
                Symbol::try_from(g).ok()
            })
            .collect();
        assert_eq!(
            guesses.len(),
            n,
            "{}: a line of {} guesses for a sequence of {n} symbols",
            self.path,
            guesses.len()
        );
        let asked = asked.contains(&false).then_some(asked);
        let mut answer = Answer { guesses, asked, bits: None, failures: 0 };
        while let Some(Ok(comment)) = self.lines.peek() {
            if !comment.starts_with('#') {
                break;
            }
            let words: Vec<&str> = comment.split_whitespace().collect();
            for pair in words[1..].chunks(2) {
                match pair {
                    ["bits", value] => answer.bits = value.parse().ok(),
                    ["failures", value] => answer.failures = value.parse().unwrap_or(0),
                    _ => {}
                }
            }
            self.lines.next();
        }
        Some(answer)
    }
}

/// The guesses of one program: one file, or one file per value of a
/// parameter.
pub struct Guesses {
    pub name: String,
    runs: Vec<Reader>,
}

impl Guesses {
    /// Opens `NAME=FILE` or `NAME=LABEL:FILE,LABEL:FILE,...`.
    pub fn open(spec: &str) -> Self {
        // The name may hold an equals sign; the files do not.
        let (name, files) = spec.rsplit_once('=').unwrap_or_else(|| panic!("{spec}: expected NAME=FILE"));
        let runs = files
            .split(',')
            .map(|file| {
                let (label, path) = file.split_once(':').unwrap_or(("", file));
                let reader = File::open(path).unwrap_or_else(|e| panic!("{path}: {e}"));
                Reader {
                    label: label.to_owned(),
                    path: path.to_owned(),
                    lines: BufReader::new(reader).lines().peekable(),
                }
            })
            .collect();
        Guesses { name: name.to_owned(), runs }
    }

    /// The answers of every run for the next sequence, with the labels of
    /// the runs; `None` when some file has no more.
    pub fn next(&mut self, n: usize) -> Option<Vec<(&str, Answer)>> {
        self.runs.iter_mut().map(|run| run.next(n).map(|answer| (run.label.as_str(), answer))).collect()
    }
}

/// Scores the guesses of a program as `evaluate` scores a predictor of the
/// crate. Before the first symbol there is nothing to go by: the crate's
/// predictors make no guess there, and none is accepted from anyone else.
pub fn score(answer: &Answer, x: &[Symbol], alphabet: u32) -> Outcome {
    assert!(answer.asked.is_none(), "guesses at some positions only: see `sampled`");
    let mut code = MistakeCode::new(alphabet);
    let mut out = Outcome { n: x.len() as u64, ..Outcome::default() };
    for (t, &c) in x.iter().enumerate() {
        let guess = if t == 0 { None } else { answer.guesses[t] };
        let right = guess == Some(c);
        out.mistakes += u64::from(!right);
        out.last_right = right;
        code.record(guess.is_some(), right);
    }
    out.bits = code.bits();
    out
}

/// One contender on one sequence: its outcome, the log-loss it reports and
/// the label of the run that was chosen.
type Cell = Option<(Outcome, Option<f64>, String)>;

/// The sums of a column of the summary.
#[derive(Default, Clone)]
struct Sum {
    sequences: u64,
    symbols: u64,
    mistakes: u64,
    error_rate: f64,
    last_right: u64,
    induced: f64,
    loss: f64,
    has_loss: bool,
    failures: u64,
    best: u64,
}

/// The sums of a column that saw every sequence of its group.
fn full(columns: &[Sum]) -> &Sum {
    columns.iter().max_by_key(|s| s.sequences).expect("a column")
}

fn mistakes_cell(outcome: &Outcome, percent: bool) -> String {
    if percent { format!("{:.2}", 100.0 * outcome.error_rate()) } else { outcome.mistakes.to_string() }
}

fn size_cell(bits: f64, n: u64, percent: bool) -> String {
    // Bits per symbol for data, bytes for the crate's sequences.
    if percent { format!("{:.3}", bits / n.max(1) as f64) } else { format!("{:.0}", (bits / 8.0).ceil()) }
}

/// Runs the crate's predictors on a suite and prints them next to the
/// guesses of the programs. With `programs_only`, the crate's predictors
/// are not run: their guesses are expected among the programs' (see
/// `guesses`).
pub fn versus(suite: &Suite, programs: &mut [Guesses], programs_only: bool) {
    let own = if programs_only { 0 } else { suite.own.len() + 1 };
    let mut names: Vec<String> = Vec::new();
    if !programs_only {
        names.extend(suite.own.iter().map(|(name, _)| (*name).to_owned()));
        names.push(if suite.by_row {
            format!("back-off (order ≤ {})", suite.backoff)
        } else {
            format!("back-off, order {}", suite.backoff)
        });
    }
    names.extend(programs.iter().map(|p| p.name.clone()));
    let columns = names.len();
    let mut sums = vec![vec![Sum::default(); columns]; suite.groups.len()];
    let mut mistakes_rows = Vec::new();
    let mut code_rows = Vec::new();
    for row in &suite.rows {
        let mut cells: Vec<Cell> = Vec::with_capacity(columns);
        if !programs_only {
            for (_, runs) in &suite.own {
                let (label, outcome) = runs
                    .iter()
                    .map(|(label, make)| (*label, evaluate(&mut *make(row.alphabet), &row.x, row.alphabet)))
                    .min_by_key(|(_, outcome)| outcome.mistakes)
                    .expect("a predictor");
                cells.push(Some((outcome, None, label.to_owned())));
            }
            cells.push(Some(if suite.by_row {
                let (order, outcome) = (1..=suite.backoff)
                    .map(|k| (k, evaluate(&mut Backoff::new(k), &row.x, row.alphabet)))
                    .min_by_key(|(_, o)| o.mistakes)
                    .expect("an order");
                (outcome, None, order.to_string())
            } else {
                (evaluate(&mut Backoff::new(suite.backoff), &row.x, row.alphabet), None, String::new())
            }));
        }
        let mut failures = vec![0u64; columns];
        for (i, program) in programs.iter_mut().enumerate() {
            cells.push(program.next(row.x.len()).map(|answers| {
                let (label, answer, outcome) = answers
                    .into_iter()
                    .map(|(label, answer)| {
                        let outcome = score(&answer, &row.x, row.alphabet);
                        (label, answer, outcome)
                    })
                    .min_by_key(|(_, _, outcome)| outcome.mistakes)
                    .expect("a run");
                failures[own + i] = answer.failures;
                (outcome, answer.bits, label.to_owned())
            }));
        }
        let fewest = cells.iter().flatten().map(|(o, _, _)| o.mistakes).min().unwrap_or(0);
        for (i, cell) in cells.iter().enumerate() {
            let Some((outcome, loss, _)) = cell else { continue };
            let sum = &mut sums[row.group][i];
            sum.sequences += 1;
            sum.symbols += outcome.n;
            sum.mistakes += outcome.mistakes;
            sum.error_rate += outcome.error_rate();
            sum.last_right += u64::from(outcome.last_right);
            sum.induced += outcome.bits;
            sum.loss += loss.unwrap_or(0.0);
            sum.has_loss |= loss.is_some();
            sum.failures += failures[i];
            sum.best += u64::from(outcome.mistakes == fewest);
        }
        if suite.by_row {
            let n = row.x.len() as u64;
            mistakes_rows.push(format!(
                "| {} | {} | {} |",
                row.name,
                n,
                cells
                    .iter()
                    .map(|c| match c {
                        None => "-".to_owned(),
                        Some((o, _, label)) if label.is_empty() => mistakes_cell(o, suite.percent),
                        Some((o, _, label)) => format!("{} ({label})", mistakes_cell(o, suite.percent)),
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            ));
            code_rows.push(format!(
                "| {} | {} |",
                row.name,
                cells
                    .iter()
                    .map(|c| match c {
                        None => "-".to_owned(),
                        Some((o, None, _)) => size_cell(o.bits, n, suite.percent),
                        Some((o, Some(loss), _)) => {
                            format!("{} / {}", size_cell(o.bits, n, suite.percent), size_cell(*loss, n, suite.percent))
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            ));
        }
    }
    println!("### {}", suite.title);
    println!();
    let failures: Vec<String> = sums
        .iter()
        .flat_map(|group| group.iter().zip(&names))
        .filter(|(sum, _)| sum.failures > 0)
        .map(|(sum, name)| format!("{name}: {}", sum.failures))
        .collect();
    if suite.by_row {
        let total = &sums[0];
        let all = full(total);
        println!("{}.", if suite.percent { "Wrong guesses, in percent of the length" } else { "Wrong guesses" });
        println!();
        println!("| sequence | n | {} |", names.join(" | "));
        println!("|---|--:|{}", "--:|".repeat(columns));
        for line in &mistakes_rows {
            println!("{line}");
        }
        if suite.percent {
            println!(
                "| **all** | {} | {} |",
                all.symbols,
                total
                    .iter()
                    .map(|s| {
                        if s.sequences == all.sequences {
                            format!("{:.2}", 100.0 * s.mistakes as f64 / s.symbols.max(1) as f64)
                        } else {
                            "-".to_owned()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
        }
        println!();
        println!(
            "The length of the code that the guesses induce, in {}; after the stroke, the log-loss that the program reports for its probabilities.",
            if suite.percent { "bits per symbol" } else { "bytes" }
        );
        println!();
        println!("| sequence | {} |", names.join(" | "));
        println!("|---|{}", "--:|".repeat(columns));
        for line in &code_rows {
            println!("{line}");
        }
        if suite.percent {
            println!(
                "| **all** | {} |",
                total
                    .iter()
                    .map(|s| {
                        if s.sequences != all.sequences {
                            "-".to_owned()
                        } else if s.has_loss {
                            format!("{:.3} / {:.3}", s.induced / s.symbols as f64, s.loss / s.symbols as f64)
                        } else {
                            format!("{:.3}", s.induced / s.symbols as f64)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" | ")
            );
        }
    } else {
        println!(
            "Mean error rate over the sequences, in percent; in brackets, the share of the sequences on which no other predictor of the table makes fewer mistakes."
        );
        println!();
        // The groups that have sequences.
        let shown: Vec<(&String, &Vec<Sum>)> =
            suite.groups.iter().zip(&sums).filter(|(_, s)| full(s).sequences > 0).collect();
        println!(
            "| predictor | {} |",
            shown
                .iter()
                .map(|(g, s)| format!(
                    "{g} ({} sequences, {:.0} terms each)",
                    full(s).sequences,
                    full(s).symbols as f64 / full(s).sequences as f64
                ))
                .collect::<Vec<_>>()
                .join(" | ")
        );
        println!("|---|{}", "--:|".repeat(shown.len()));
        for (i, name) in names.iter().enumerate() {
            let cells: Vec<String> = shown
                .iter()
                .map(|(_, group)| {
                    let s = &group[i];
                    if s.sequences != full(group).sequences {
                        return "-".to_owned();
                    }
                    let n = s.sequences as f64;
                    format!("{:.1} ({:.0})", 100.0 * s.error_rate / n, 100.0 * s.best as f64 / n)
                })
                .collect();
            println!("| {name} | {} |", cells.join(" | "));
        }
    }
    println!();
    if !failures.is_empty() {
        println!("Guesses that a program failed to make (counted as wrong): {}.", failures.join("; "));
        println!();
    }
}

/// The number of wrong guesses of a predictor at the asked positions, when
/// it sees the whole sequence.
fn wrong_with_whole_past(predictor: &mut dyn Predictor, x: &[Symbol], asked: &[bool]) -> u64 {
    let mut wrong = 0;
    for (t, &c) in x.iter().enumerate() {
        wrong += u64::from(asked[t] && predictor.predict() != Some(c));
        predictor.update(c);
    }
    wrong
}

/// The number of wrong guesses at the asked positions of a predictor that
/// starts afresh for each of them and sees only the `context` symbols before
/// it.
fn wrong_with_context(
    make: fn(u32) -> Box<dyn Predictor>,
    alphabet: u32,
    x: &[Symbol],
    asked: &[bool],
    context: usize,
) -> u64 {
    let mut wrong = 0;
    for t in (0..x.len()).filter(|&t| asked[t]) {
        let mut predictor = make(alphabet);
        for &c in &x[t.saturating_sub(context)..t] {
            predictor.update(c);
        }
        wrong += u64::from(predictor.predict() != Some(x[t]));
    }
    wrong
}

/// Compares, at the positions that the programs were asked about, their
/// guesses with those of the crate's predictors. The programs were given
/// the `context` symbols before each position.
pub fn sampled(suite: &Suite, context: usize, programs: &mut [Guesses]) {
    let mut names: Vec<String> = Vec::new();
    for (name, _) in &suite.own {
        names.push(format!("{name}, whole past"));
    }
    for (name, _) in &suite.own {
        names.push(format!("{name}, same context"));
    }
    names.push("most frequent symbol of the context".to_owned());
    names.extend(programs.iter().map(|p| p.name.clone()));
    let mut totals = vec![0u64; names.len()];
    let mut complete = vec![true; names.len()];
    let mut total_asked = 0u64;
    println!("### {}: guesses at sampled positions", suite.title);
    println!();
    println!(
        "Wrong guesses among the positions that every program was asked about. \"Same context\": the predictor starts afresh at every position and is given the {context} symbols before it, like the programs."
    );
    println!();
    println!("| sequence | asked | {} |", names.join(" | "));
    println!("|---|--:|{}", "--:|".repeat(names.len()));
    for row in &suite.rows {
        let answers: Vec<Option<Answer>> =
            programs.iter_mut().map(|p| p.next(row.x.len()).map(|mut runs| runs.remove(0).1)).collect();
        // The positions that every program was asked about.
        let mut asked = vec![true; row.x.len()];
        for answer in answers.iter().flatten() {
            if let Some(mask) = &answer.asked {
                for (a, &m) in asked.iter_mut().zip(mask) {
                    *a &= m;
                }
            }
        }
        if !asked.contains(&false) {
            continue;
        }
        let count = asked.iter().filter(|&&a| a).count() as u64;
        let mut cells: Vec<Option<u64>> = Vec::new();
        for (_, runs) in &suite.own {
            cells.push(Some(wrong_with_whole_past(&mut *(runs[0].1)(row.alphabet), &row.x, &asked)));
        }
        for (_, runs) in &suite.own {
            cells.push(Some(wrong_with_context(runs[0].1, row.alphabet, &row.x, &asked, context)));
        }
        cells.push(Some(wrong_with_context(
            |_| Box::new(crate::yardstick::Majority::default()),
            row.alphabet,
            &row.x,
            &asked,
            context,
        )));
        for answer in &answers {
            cells.push(
                answer
                    .as_ref()
                    .map(|a| (0..row.x.len()).filter(|&t| asked[t] && a.guesses[t] != Some(row.x[t])).count() as u64),
            );
        }
        if !row.control {
            for (i, cell) in cells.iter().enumerate() {
                match cell {
                    Some(wrong) => totals[i] += wrong,
                    None => complete[i] = false,
                }
            }
            total_asked += count;
        }
        println!(
            "| {} | {count} | {} |",
            row.name,
            cells.iter().map(|c| c.map_or_else(|| "-".to_owned(), |w| w.to_string())).collect::<Vec<_>>().join(" | ")
        );
    }
    let all = if suite.rows.iter().any(|row| row.control) { "all but the random bits" } else { "all" };
    println!(
        "| **{all}, in percent** | {total_asked} | {} |",
        totals
            .iter()
            .zip(&complete)
            .map(|(&wrong, &complete)| {
                if complete {
                    format!("{:.1}", 100.0 * wrong as f64 / total_asked.max(1) as f64)
                } else {
                    "-".to_owned()
                }
            })
            .collect::<Vec<_>>()
            .join(" | ")
    );
    println!();
}

/// Whether two files of guesses hold the same guesses from position `skip`
/// of every sequence on; prints where they differ.
pub fn agree(a: &str, b: &str, skip: usize) -> bool {
    let read = |path: &str| -> Vec<String> {
        fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("{path}: {e}"))
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(str::to_owned)
            .collect()
    };
    let (a, b) = (read(a), read(b));
    let mut same = a.len() == b.len();
    if !same {
        println!("{} sequences against {}", a.len(), b.len());
    }
    for (i, (x, y)) in a.iter().zip(&b).enumerate() {
        let (x, y): (Vec<&str>, Vec<&str>) = (x.split_whitespace().collect(), y.split_whitespace().collect());
        let differ = x.len() != y.len() || (skip..x.len()).any(|t| x[t] != y[t]);
        if differ {
            let first = (skip..x.len().min(y.len())).find(|&t| x[t] != y[t]);
            println!("sequence {}: lengths {} and {}, first difference at {first:?}", i + 1, x.len(), y.len());
            same = false;
        }
    }
    println!("{} sequences, guesses from position {skip} on: {}", a.len(), if same { "the same" } else { "DIFFERENT" });
    same
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::yardstick::Last;

    #[test]
    fn guesses_are_scored_like_predictors() {
        // The "last symbol" yardstick, once run here and once read back
        // from the guesses it would have written.
        let x: Vec<Symbol> = vec![0, 0, 1, 1, 1, 0, 2, 2, 0];
        let ours = evaluate(&mut Last::default(), &x, 3);
        let mut guesses = vec![None];
        guesses.extend(x[..x.len() - 1].iter().map(|&c| Some(c)));
        let theirs = score(&Answer { guesses, asked: None, bits: None, failures: 0 }, &x, 3);
        assert_eq!((ours.mistakes, ours.last_right), (theirs.mistakes, theirs.last_right));
        assert!((ours.bits - theirs.bits).abs() < 1e-9);
        // A guess before the first symbol is not accepted.
        let lucky = Answer { guesses: x.iter().map(|&c| Some(c)).collect(), asked: None, bits: None, failures: 0 };
        assert_eq!(score(&lucky, &x, 3).mistakes, 1);
    }

    #[test]
    fn written_guesses_score_like_the_predictor_itself() {
        // LZP on a suite of two sequences: its guesses go to a file, come
        // back through the reader, and give the mistakes and the code of a
        // direct run.
        let rows = vec![
            Row {
                name: "a".into(),
                control: false,
                group: 0,
                alphabet: 3,
                x: (0..300).map(|t| [0, 1, 1, 0, 2][t % 5]).collect(),
            },
            Row {
                name: "b".into(),
                control: false,
                group: 0,
                alphabet: 2,
                x: (0..200u32).map(|t| t.count_ones() % 2).collect(),
            },
        ];
        let suite = Suite {
            title: String::new(),
            rows,
            groups: vec![String::new()],
            by_row: true,
            percent: false,
            own: Vec::new(),
            backoff: 2,
        };
        let mut written = Vec::new();
        guesses("lzp", &suite, &mut written);
        let path = std::env::temp_dir().join(format!("strpred-bench-guesses-{}", std::process::id()));
        fs::write(&path, &written).unwrap();
        let mut program = Guesses::open(&format!("LZP={}", path.display()));
        for row in &suite.rows {
            let direct = evaluate(&mut *lzp(row.alphabet), &row.x, row.alphabet);
            let mut answers = program.next(row.x.len()).expect("an answer");
            let read = score(&answers.remove(0).1, &row.x, row.alphabet);
            assert_eq!((direct.mistakes, direct.last_right), (read.mistakes, read.last_right));
            assert!((direct.bits - read.bits).abs() < 1e-9);
        }
        assert!(program.next(1).is_none());
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_fresh_predictor_on_a_context_is_scored_at_the_asked_positions() {
        // The "last symbol" rule on 0 0 1 1 0 0 1 1 ...: wrong at every odd
        // position, whatever the context length; with the whole past, the same.
        let x: Vec<Symbol> = (0..40).map(|t| (t / 2) % 2).collect();
        let asked: Vec<bool> = (0..40).map(|t| t >= 8 && t % 3 == 0).collect();
        let expected = (0..40).filter(|&t| asked[t] && x[t] != x[t - 1]).count() as u64;
        assert_eq!(wrong_with_context(|_| Box::new(Last::default()), 2, &x, &asked, 4), expected);
        assert_eq!(wrong_with_whole_past(&mut Last::default(), &x, &asked), expected);
        // Nothing is asked: nothing is wrong.
        assert_eq!(wrong_with_whole_past(&mut Last::default(), &x, &[false; 40]), 0);
    }

    #[test]
    fn the_noisy_suite_is_the_one_of_the_noise_report() {
        // The numbers of the second table of `noise_report`, at 2^14 symbols
        // and one symbol in a hundred: 168 changed, and LZP wrong 1 133 times
        // on the Thue-Morse sequence.
        let args = ["noisy", "14", "0.01", "1"].map(String::from);
        let noisy = suite(&args);
        let clean = synthetic::for_noise(14);
        assert_eq!(noisy.rows.len(), 10);
        for (row, (name, alphabet, x)) in noisy.rows.iter().zip(&clean) {
            assert_eq!((&row.name, row.alphabet, row.x.len()), (name, *alphabet, 1 << 14));
            assert_eq!(row.x.iter().zip(x).filter(|(a, b)| a != b).count(), 168, "{name}");
            assert!(row.x.iter().all(|&c| c < row.alphabet));
        }
        assert_eq!(noisy.rows[0].name, "Thue-Morse");
        assert_eq!(evaluate(&mut *lzp(2), &noisy.rows[0].x, 2).mistakes, 1133);
        // Without noise it is the sequences themselves.
        let args = ["noisy", "14", "0", "1"].map(String::from);
        assert!(suite(&args).rows.iter().zip(&clean).all(|(row, (_, _, x))| row.x == *x));
    }

    #[test]
    fn symbols_are_renamed_in_order() {
        assert_eq!(dense(&[7, 3, 7, 9, 3]), (3, vec![1, 0, 1, 2, 0]));
    }

    #[test]
    fn exported_sequences_come_back() {
        let suite = Suite {
            title: String::new(),
            rows: vec![Row { name: "a".into(), control: false, group: 0, alphabet: 3, x: vec![0, 2, 1, 1] }],
            groups: vec![String::new()],
            by_row: true,
            percent: false,
            own: Vec::new(),
            backoff: 2,
        };
        let mut out = Vec::new();
        export(&suite, &mut out);
        assert_eq!(String::from_utf8(out).unwrap(), "3 4 0 2 1 1\n");
    }

    /// A suite of the given sequences, each with its alphabet.
    fn suite_of(sequences: Vec<(u32, Vec<Symbol>)>) -> Suite {
        let rows = sequences
            .into_iter()
            .enumerate()
            .map(|(i, (alphabet, x))| Row {
                name: format!("sequence {}", i + 1),
                control: false,
                group: 0,
                alphabet,
                x,
            })
            .collect();
        Suite {
            title: String::new(),
            rows,
            groups: vec![String::new()],
            by_row: true,
            percent: false,
            own: Vec::new(),
            backoff: 2,
        }
    }

    /// The lines of a written output, as numbers.
    fn numbers(out: Vec<u8>) -> Vec<Vec<i64>> {
        let text = String::from_utf8(out).unwrap();
        text.lines().map(|line| line.split_whitespace().map(|t| t.parse().unwrap()).collect()).collect()
    }

    #[test]
    fn a_rollout_is_what_the_predictor_guesses_when_fed_its_own_guesses() {
        // Against `guesses`, another path: on the sequence followed by its
        // rollout, the guesses at the rollout's positions are the rollout.
        let mut state = 12345u64;
        let mut random = |alphabet: u32, n: usize| -> Vec<Symbol> {
            (0..n)
                .map(|_| {
                    state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    ((state >> 33) % u64::from(alphabet)) as Symbol
                })
                .collect()
        };
        let mut sequences = vec![
            (3, (0..90).map(|t| [0, 1, 1, 0, 2][t % 5]).collect::<Vec<Symbol>>()),
            (2, (0..64u32).map(|t| t.count_ones() % 2).collect()),
            (1, vec![0]),
        ];
        sequences.push((4, random(4, 70)));
        sequences.push((2, random(2, 50)));
        let horizon = 24;
        for name in ["lzp", "lzm", "tlzp", "bm", "tp2", "p3", "vote", "tvote", "majority"] {
            let suite = suite_of(sequences.clone());
            let mut out = Vec::new();
            rollout(name, horizon, &suite, &mut out);
            let rolled = numbers(out);
            assert_eq!(rolled.len(), sequences.len(), "{name}: one line per sequence");
            let extended = suite_of(
                sequences
                    .iter()
                    .zip(&rolled)
                    .map(|((alphabet, x), r)| {
                        let mut y = x.clone();
                        y.extend(r.iter().map(|&c| c as Symbol));
                        (*alphabet, y)
                    })
                    .collect(),
            );
            let mut out = Vec::new();
            guesses(name, &extended, &mut out);
            for (((_, x), r), g) in sequences.iter().zip(&rolled).zip(numbers(out)) {
                assert_eq!(r.len(), horizon, "{name}");
                assert_eq!(&g[x.len()..], &r[..], "{name}: the rollout is not what the predictor guesses");
            }
        }
    }

    #[test]
    fn a_shorter_rollout_is_the_start_of_a_longer_one() {
        let suite = suite_of(vec![(3, vec![2, 0, 1, 2, 2, 0, 1]), (2, vec![1, 1, 0])]);
        let (mut short, mut long) = (Vec::new(), Vec::new());
        rollout("tvote", 5, &suite, &mut short);
        rollout("tvote", 17, &suite, &mut long);
        for (s, l) in numbers(short).iter().zip(numbers(long)) {
            assert_eq!(s[..], l[..5]);
        }
    }

    #[test]
    fn lzp_rolls_a_period_out() {
        let period = [0, 1, 1, 0, 2];
        let x: Vec<Symbol> = (0..40).map(|t| period[t % 5]).collect();
        let mut out = Vec::new();
        rollout("lzp", 13, &suite_of(vec![(3, x)]), &mut out);
        let expected: Vec<i64> = (40..53).map(|t| i64::from(period[t % 5])).collect();
        assert_eq!(numbers(out), vec![expected]);
    }

    #[test]
    #[should_panic(expected = "lzp has no guess for sequence 1 after 0 symbols")]
    fn an_empty_sequence_has_no_rollout() {
        rollout("lzp", 3, &suite_of(vec![(2, Vec::new())]), &mut Vec::new());
    }
}
