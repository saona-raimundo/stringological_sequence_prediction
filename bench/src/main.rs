//! Benchmarks of the strpred predictors on external data.
//!
//! ```text
//! strpred-bench corpus TITLE FILE...        byte files: error rates, induced code, compressors
//! strpred-bench large TITLE FILE...         large byte files: LZM alone, with the size of its state
//! strpred-bench synthetic [EXP]             the crate's own sequences against the compressors
//! strpred-bench oeis SEQ_DIR [MIN_TERMS [CSV]]   the sequences of the OEIS over small alphabets
//! strpred-bench export SUITE...             the sequences of a suite, for other people's predictors
//! strpred-bench versus SUITE... -- NAME=GUESSES...   the suite, with the guesses those predictors made
//! strpred-bench guess PREDICTOR SUITE...    the guesses of one of the crate's predictors, in the same format
//! strpred-bench sampled CONTEXT [--own A,B] SUITE... -- NAME=GUESSES...   the same at the positions the programs answered
//! strpred-bench agree GUESSES GUESSES [SKIP]         whether two files hold the same guesses
//! strpred-bench sample [--test PREFIX | --trace] SOURCE SEED COUNT LENGTH   random sequences of a source
//! strpred-bench regret TEST_PREFIX [options] [-- NAME=PREFIX...]   regret and accuracy on a test set
//! ```
//!
//! A suite is `synthetic EXP [SKIP...]`, `small EXP`, `noisy EXP RATE SEED`, `files FILE...`,
//! `head BYTES FILE...`, `oeis SEQ_DIR MIN_TERMS`, `lists DIR MIN LIMIT` or `lines FILE`; see
//! `versus.rs`.
//!
//! Every predictor is run online from an empty state: it guesses the next
//! symbol, then sees it. See BENCHMARKS.md at the root of the repository
//! for where the data comes from and for the results, and NEURAL.md for the
//! last two commands: the comparison with neural sequence models
//! (`sources.rs`, `regret.rs`).
#![forbid(unsafe_code)]

mod eval;
mod oeis;
mod regret;
mod sources;
mod synthetic;
mod tools;
mod versus;
mod yardstick;

use std::collections::BTreeMap;
use std::path::Path;

use eval::{Outcome, evaluate};
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::p3::P3;
use strpred::tp::Tp;
use strpred::wm::WeightedMajority;
use strpred::{Predictor, Symbol, lz77};
use tools::COMPRESSORS;
use yardstick::{Backoff, Last, Majority};

/// The number of distinct symbols of a sequence.
fn distinct(x: &[Symbol]) -> u32 {
    let mut seen: Vec<Symbol> = x.to_vec();
    seen.sort_unstable();
    seen.dedup();
    seen.len() as u32
}

/// The back-off yardstick of the best order up to `max_order`, chosen in
/// hindsight: its order and what it did.
fn best_backoff(x: &[Symbol], alphabet: u32, max_order: usize) -> (usize, Outcome) {
    (1..=max_order)
        .map(|k| (k, evaluate(&mut Backoff::new(k), x, alphabet)))
        .min_by_key(|(_, outcome)| outcome.mistakes)
        .expect("at least one order")
}

fn percent(outcome: &Outcome) -> String {
    format!("{:.2}", 100.0 * outcome.error_rate())
}

/// A rate with `decimals` decimals, or with as many as it takes to show two
/// significant digits when it is smaller than that.
fn small(x: f64, decimals: usize) -> String {
    let needed = if x > 0.0 { (-x.log10()).ceil().max(0.0) as usize + 1 } else { 0 };
    format!("{x:.*}", decimals.max(needed.min(12)))
}

/// Byte files: the Lempel-Ziv predictors, the yardsticks and the
/// compressors.
fn corpus(title: &str, files: &[String]) {
    const MAX_ORDER: usize = 6;
    println!("### {title}");
    println!();
    println!(
        "| file | bytes | symbols | z | LZP | LZM | most frequent | back-off (order) | LZP code | back-off code | {} | LZP µs/byte | LZM µs/byte |",
        COMPRESSORS.map(|c| c.name).join(" | ")
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    // Totals: bytes, mistakes of the four predictors, code bits of two, compressed bytes.
    let mut total_bytes = 0u64;
    let mut total_mistakes = [0u64; 4];
    let mut total_bits = [0f64; 2];
    let mut total_compressed = [0u64; COMPRESSORS.len()];
    for path in files {
        let data = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let x: Vec<Symbol> = data.iter().map(|&b| Symbol::from(b)).collect();
        let alphabet = distinct(&x);
        let z = lz77::complexity(&x);
        let lzp = evaluate(&mut RlbwtLzp::new(), &x, alphabet);
        let lzm = evaluate(&mut RlbwtLzm::new(), &x, alphabet);
        let majority = evaluate(&mut Majority::default(), &x, alphabet);
        let (order, backoff) = best_backoff(&x, alphabet, MAX_ORDER);
        let compressed: Vec<u64> =
            COMPRESSORS.iter().map(|c| c.compressed_size(&data).expect("a system compressor")).collect();
        let n = data.len() as f64;
        let name = Path::new(path).file_name().map_or(path.clone(), |f| f.to_string_lossy().into_owned());
        println!(
            "| {name} | {} | {alphabet} | {z} | {} | {} | {} | {} ({order}) | {:.2} | {:.2} | {} | {:.1} | {:.1} |",
            data.len(),
            percent(&lzp),
            percent(&lzm),
            percent(&majority),
            percent(&backoff),
            lzp.bits_per_symbol(),
            backoff.bits_per_symbol(),
            compressed.iter().map(|&c| format!("{:.2}", 8.0 * c as f64 / n)).collect::<Vec<_>>().join(" | "),
            1e6 * lzp.seconds / n,
            1e6 * lzm.seconds / n,
        );
        total_bytes += data.len() as u64;
        for (total, outcome) in total_mistakes.iter_mut().zip([&lzp, &lzm, &majority, &backoff]) {
            *total += outcome.mistakes;
        }
        total_bits[0] += lzp.bits;
        total_bits[1] += backoff.bits;
        for (total, size) in total_compressed.iter_mut().zip(&compressed) {
            *total += size;
        }
    }
    if files.len() > 1 {
        let n = total_bytes as f64;
        println!(
            "| **all {} files** | {total_bytes} | | | {} | {:.2} | {:.2} | {} | | |",
            files.len(),
            total_mistakes.iter().map(|&m| format!("{:.2}", 100.0 * m as f64 / n)).collect::<Vec<_>>().join(" | "),
            total_bits[0] / n,
            total_bits[1] / n,
            total_compressed.iter().map(|&c| format!("{:.2}", 8.0 * c as f64 / n)).collect::<Vec<_>>().join(" | "),
        );
        println!();
        println!(
            "Compressed size of all files in bytes: {}; the code induced by LZP: {:.0}, by the back-off yardstick: {:.0}.",
            COMPRESSORS
                .iter()
                .zip(&total_compressed)
                .map(|(c, size)| format!("{} {size}", c.name))
                .collect::<Vec<_>>()
                .join(", "),
            total_bits[0] / 8.0,
            total_bits[1] / 8.0
        );
    }
    println!();
}

/// Large byte files: LZM alone, with the size of its state. One row per
/// file, printed as soon as it is ready.
fn large_files(title: &str, files: &[String]) {
    use std::io::Write;
    use strpred::rle::IncrementalRle;
    println!("### {title}");
    println!();
    println!(
        "| file | bytes | symbols | z | bound z (log₂ n + 1), % of n | LZM mistakes | LZM | LZM code | {} | BWT runs | state | µs/byte |",
        COMPRESSORS.map(|c| c.name).join(" | ")
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for path in files {
        let data = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut present = [false; 256];
        for &b in &data {
            present[usize::from(b)] = true;
        }
        let alphabet = present.iter().filter(|&&p| p).count() as u32;
        let mut lzm = RlbwtLzm::new();
        let mut code = eval::MistakeCode::new(alphabet);
        let mut mistakes = 0u64;
        let started = std::time::Instant::now();
        for &b in &data {
            let c = Symbol::from(b);
            let guess = lzm.predict();
            let right = guess == Some(c);
            mistakes += u64::from(!right);
            code.record(guess.is_some(), right);
            lzm.update(c);
        }
        let seconds = started.elapsed().as_secs_f64();
        let n = data.len() as f64;
        let z = lzm.state().phrases();
        let bound = z as f64 * (n.log2() + 1.0);
        assert!(mistakes as f64 <= bound, "{path}: the Lempel-Ziv bound fails");
        let compressed: Vec<u64> =
            COMPRESSORS.iter().map(|c| c.compressed_size(&data).expect("a system compressor")).collect();
        let name = Path::new(path).file_name().map_or(path.clone(), |f| f.to_string_lossy().into_owned());
        println!(
            "| {name} | {} | {alphabet} | {z} | {} | {mistakes} | {} | {} | {} | {} | {:.1} MiB | {:.1} |",
            data.len(),
            small(100.0 * bound / n, 2),
            small(100.0 * mistakes as f64 / n, 3),
            small(code.bits() / n, 3),
            compressed.iter().map(|&c| small(8.0 * c as f64 / n, 3)).collect::<Vec<_>>().join(" | "),
            lzm.state().runs(),
            lzm.state().rle().heap_bytes() as f64 / (1 << 20) as f64,
            1e6 * seconds / n,
        );
        std::io::stdout().flush().expect("standard output");
    }
    println!();
}

/// The crate's own sequences: the predictors' induced codes against the
/// compressors, which see one ASCII digit per symbol.
fn synthetic_table(exp: u32) {
    const MAX_ORDER: usize = 16;
    println!("### The crate's sequences against the compressors");
    println!();
    println!(
        "| sequence | n | z | LZP | P³({{2,3}}) | vote | back-off (order) | vote code | back-off code | {} |",
        COMPRESSORS.map(|c| c.name).join(" | ")
    );
    println!("|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|");
    for (name, _, x) in synthetic::sequences(exp) {
        let alphabet = distinct(&x);
        let z = lz77::complexity(&x);
        let mut vote = WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3]));
        let outcome = evaluate(&mut vote, &x, alphabet);
        let (order, backoff) = best_backoff(&x, alphabet, MAX_ORDER);
        let ascii: Vec<u8> = x.iter().map(|&c| b'0' + c as u8).collect();
        let compressed: Vec<u64> =
            COMPRESSORS.iter().map(|c| c.compressed_size(&ascii).expect("a system compressor")).collect();
        println!(
            "| {name} | {} | {z} | {} | {} | {} | {} ({order}) | {:.0} | {:.0} | {} |",
            x.len(),
            vote.mistakes(0),
            vote.mistakes(1),
            outcome.mistakes,
            backoff.mistakes,
            (outcome.bits / 8.0).ceil(),
            (backoff.bits / 8.0).ceil(),
            compressed.iter().map(u64::to_string).collect::<Vec<_>>().join(" | "),
        );
    }
    println!();
}

/// A predictor of the OEIS benchmark: its name and a way to make one.
type Contender = (&'static str, fn() -> Box<dyn Predictor>);

fn contenders() -> Vec<Contender> {
    vec![
        ("LZP", || Box::new(RlbwtLzp::new())),
        ("LZM", || Box::new(RlbwtLzm::new())),
        ("TP(2)", || Box::new(Tp::new(2))),
        ("P³({2,3})", || Box::new(P3::new(&[2, 3]))),
        ("vote(LZP, P³)", || Box::new(WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3])))),
        ("most frequent", || Box::new(Majority::default())),
        ("last symbol", || Box::new(Last::default())),
        ("back-off, order 1", || Box::new(Backoff::new(1))),
        ("back-off, order 2", || Box::new(Backoff::new(2))),
        ("back-off, order 3", || Box::new(Backoff::new(3))),
        ("back-off, order 4", || Box::new(Backoff::new(4))),
        ("back-off, order 8", || Box::new(Backoff::new(8))),
    ]
}

/// What a set of sequences did to every contender.
#[derive(Default, Clone)]
struct Tally {
    sequences: u64,
    /// Per contender: the sum of the error rates, the mistakes, the number
    /// of last terms guessed right, the number of sequences on which no
    /// other contender made fewer mistakes.
    error_rates: Vec<f64>,
    mistakes: Vec<u64>,
    last_right: Vec<u64>,
    best: Vec<u64>,
    symbols: u64,
}

impl Tally {
    fn add(&mut self, outcomes: &[Outcome]) {
        if self.error_rates.is_empty() {
            let k = outcomes.len();
            (self.error_rates, self.mistakes, self.last_right, self.best) =
                (vec![0.0; k], vec![0; k], vec![0; k], vec![0; k]);
        }
        let fewest = outcomes.iter().map(|o| o.mistakes).min().unwrap_or(0);
        for (i, outcome) in outcomes.iter().enumerate() {
            self.error_rates[i] += outcome.error_rate();
            self.mistakes[i] += outcome.mistakes;
            self.last_right[i] += u64::from(outcome.last_right);
            self.best[i] += u64::from(outcome.mistakes == fewest);
        }
        self.sequences += 1;
        self.symbols += outcomes.first().map_or(0, |o| o.n);
    }
}

/// The sequences of the OEIS that take at most ten distinct values among
/// at least `min_terms` listed terms. With `csv`, what every predictor did
/// on every sequence is also written to that file.
fn oeis_tables(root: &str, min_terms: usize, csv: Option<&str>) {
    let contenders = contenders();
    let mut rows = String::new();
    if csv.is_some() {
        rows.push_str("id,values,terms,kind");
        for (name, _) in &contenders {
            rows.push_str(&format!(",\"{name}\""));
        }
        rows.push('\n');
    }
    let groups = ["2 values", "3 or 4 values", "5 to 10 values"];
    let mut by_group: Vec<Tally> = vec![Tally::default(); groups.len()];
    let mut by_category: BTreeMap<&'static str, Tally> = BTreeMap::new();
    let (mut read, mut constant) = (0u64, 0u64);
    for entry in oeis::entries(Path::new(root)) {
        read += 1;
        if entry.terms.len() < min_terms || entry.alphabet > 10 {
            continue;
        }
        if entry.alphabet < 2 {
            constant += 1;
            continue;
        }
        let outcomes: Vec<Outcome> =
            contenders.iter().map(|(_, make)| evaluate(&mut *make(), &entry.terms, entry.alphabet)).collect();
        let group = match entry.alphabet {
            2 => 0,
            3 | 4 => 1,
            _ => 2,
        };
        by_group[group].add(&outcomes);
        let kind = oeis::category(&entry);
        if group < 2 {
            by_category.entry(kind).or_default().add(&outcomes);
        }
        if csv.is_some() {
            rows.push_str(&format!(
                "{},{},{},\"{}\"",
                entry.id,
                entry.alphabet,
                entry.terms.len(),
                kind.replace('"', "'")
            ));
            for outcome in &outcomes {
                rows.push_str(&format!(",{}", outcome.mistakes));
            }
            rows.push('\n');
        }
    }
    if let Some(path) = csv {
        std::fs::write(path, rows).unwrap_or_else(|e| panic!("{path}: {e}"));
    }
    println!("### The OEIS sequences over small alphabets");
    println!();
    println!(
        "{read} entries read; {} of them list at least {min_terms} terms taking between 2 and 10 distinct values ({constant} more are constant). Mean error rate over the sequences, in percent; in brackets, the share of the sequences whose last listed term is guessed right.",
        by_group.iter().map(|t| t.sequences).sum::<u64>()
    );
    println!();
    println!(
        "| predictor | {} |",
        groups
            .iter()
            .zip(&by_group)
            .map(|(g, t)| format!(
                "{g} ({} sequences, {:.0} terms each)",
                t.sequences,
                t.symbols as f64 / t.sequences.max(1) as f64
            ))
            .collect::<Vec<_>>()
            .join(" | ")
    );
    println!("|---|{}", "--:|".repeat(groups.len()));
    for (i, (name, _)) in contenders.iter().enumerate() {
        let cells: Vec<String> = by_group
            .iter()
            .map(|t| {
                if t.sequences == 0 {
                    return "-".to_owned();
                }
                let n = t.sequences as f64;
                format!("{:.1} ({:.1})", 100.0 * t.error_rates[i] / n, 100.0 * t.last_right[i] as f64 / n)
            })
            .collect();
        println!("| {name} | {} |", cells.join(" | "));
    }
    println!();
    println!(
        "The sequences with 2 to 4 values, by what their name says they are: mean error rate in percent, and in brackets the share of the sequences on which no other predictor of the table makes fewer mistakes."
    );
    println!();
    let chosen: Vec<usize> = [0, 3, 4, 5, 7, 9, 11].to_vec();
    println!("| kind | sequences | {} |", chosen.iter().map(|&i| contenders[i].0).collect::<Vec<_>>().join(" | "));
    println!("|---|--:|{}", "--:|".repeat(chosen.len()));
    for (category, tally) in &by_category {
        let n = tally.sequences as f64;
        println!(
            "| {category} | {} | {} |",
            tally.sequences,
            chosen
                .iter()
                .map(|&i| format!("{:.1} ({:.0})", 100.0 * tally.error_rates[i] / n, 100.0 * tally.best[i] as f64 / n))
                .collect::<Vec<_>>()
                .join(" | ")
        );
    }
    println!();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("corpus") if args.len() >= 3 => corpus(&args[1], &args[2..]),
        Some("large") if args.len() >= 3 => large_files(&args[1], &args[2..]),
        Some("synthetic") => synthetic_table(args.get(1).map_or(16, |e| e.parse().expect("an exponent"))),
        Some("oeis") if args.len() >= 2 => oeis_tables(
            &args[1],
            args.get(2).map_or(64, |m| m.parse().expect("a number of terms")),
            args.get(3).map(String::as_str),
        ),
        Some("export") => {
            let out = std::io::stdout();
            versus::export(&versus::suite(&args[1..]), &mut std::io::BufWriter::new(out.lock()));
        }
        Some("versus") => {
            let cut = args.iter().position(|a| a == "--").unwrap_or(args.len());
            let mut programs: Vec<versus::Guesses> =
                args.iter().skip(cut + 1).map(|spec| versus::Guesses::open(spec)).collect();
            let programs_only = args.get(1).is_some_and(|a| a == "--programs-only");
            let suite = versus::suite(&args[1 + usize::from(programs_only)..cut]);
            versus::versus(&suite, &mut programs, programs_only);
        }
        Some("guess") if args.len() >= 3 => {
            let out = std::io::stdout();
            versus::guesses(&args[1], &versus::suite(&args[2..]), &mut std::io::BufWriter::new(out.lock()));
        }
        Some("rollout") if args.len() >= 4 => {
            let horizon: usize = args[2].parse().expect("a horizon: a number of symbols");
            let out = std::io::stdout();
            let suite = versus::suite(&args[3..]);
            versus::rollout(&args[1], horizon, &suite, &mut std::io::BufWriter::new(out.lock()));
        }
        Some("sampled") if args.len() >= 3 => {
            let context: usize = args[1].parse().expect("a number of symbols");
            let cut = args.iter().position(|a| a == "--").unwrap_or(args.len());
            let mut programs: Vec<versus::Guesses> =
                args.iter().skip(cut + 1).map(|spec| versus::Guesses::open(spec)).collect();
            // `--own A,B`: only these predictors of the crate. One that is
            // slow on a sequence is slow at every position that is asked.
            let only = (args[2] == "--own").then(|| args.get(3).expect("--own takes names").as_str());
            let mut suite = versus::suite(&args[2 + 2 * usize::from(only.is_some())..cut]);
            if let Some(names) = only {
                suite.keep_own(&names.split(',').collect::<Vec<_>>());
            }
            versus::sampled(&suite, context, &mut programs);
        }
        Some("sample") => sources::command(&args[1..]),
        Some("regret") => regret::command(&args[1..]),
        Some("agree") if args.len() >= 3 => {
            let skip = args.get(3).map_or(0, |s| s.parse().expect("a position"));
            if !versus::agree(&args[1], &args[2], skip) {
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!(
                "usage: strpred-bench corpus TITLE FILE... | large TITLE FILE... | synthetic [EXP] | oeis SEQ_DIR [MIN_TERMS [CSV]] | export SUITE... | guess PREDICTOR SUITE... | rollout PREDICTOR HORIZON SUITE... | versus [--programs-only] SUITE... -- NAME=GUESSES... | sampled CONTEXT [--own A,B] SUITE... -- NAME=GUESSES... | agree GUESSES GUESSES [SKIP] | sample [--test PREFIX | --trace] SOURCE SEED COUNT LENGTH | regret TEST_PREFIX [options] [-- NAME=PREFIX...]"
            );
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_rates_keep_two_digits() {
        assert_eq!(small(15.127, 3), "15.127");
        assert_eq!(small(0.117, 3), "0.117");
        assert_eq!(small(0.0211, 3), "0.021");
        assert_eq!(small(0.000137, 3), "0.00014");
        assert_eq!(small(0.0, 3), "0.000");
        assert_eq!(small(51.18, 2), "51.18");
        assert_eq!(small(0.00044, 2), "0.00044");
    }

    #[test]
    fn the_code_of_a_good_predictor_is_short() {
        // LZP on a periodic word: 8 mistakes, a code of a few dozen bytes.
        let x: Vec<Symbol> = (0..10_000).map(|t| [0, 1, 1, 0, 2, 1, 0][t % 7]).collect();
        let outcome = evaluate(&mut RlbwtLzp::new(), &x, distinct(&x));
        assert_eq!(outcome.mistakes, 8);
        assert!(outcome.bits < 150.0, "{} bits", outcome.bits);
        // The code accounts for every round.
        let mut code = eval::MistakeCode::new(3);
        for t in 0..10_000 {
            code.record(true, t >= 8);
        }
        assert!(code.bits() > 60.0 && code.bits() < 150.0);
        // The best back-off order for this word is found.
        let (order, backoff) = best_backoff(&x, 3, 6);
        assert!((2..=6).contains(&order) && backoff.mistakes < 20, "order {order}, {} mistakes", backoff.mistakes);
    }
}
