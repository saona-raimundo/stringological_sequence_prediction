//! Mutation testing: does the test-suite notice a bug?
//!
//! Copies the crate to a scratch directory, injects one deliberate bug at a
//! time (a one-line change to the data structure, to the predictors or to a
//! test oracle), runs the tests, and reports whether they fail. A mutant
//! that survives points at something the tests do not check.
//!
//! ```text
//! cargo run --release --example mutation_testing            # a fast subset of the tests
//! cargo run --release --example mutation_testing -- --full  # the whole suite, about an hour
//! cargo run --release --example mutation_testing -- --only tp   # only the mutants of one file
//! ```
//!
//! The mutants are tied to the exact text of the sources: when a pattern no
//! longer matches, the tool says so and the mutant has to be updated.
#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const BTREE: &str = "src/rle/btree.rs";
const RLBWT: &str = "src/lzp/rlbwt.rs";
const REFERENCE: &str = "src/lzp/reference.rs";
const LZ77: &str = "src/lz77.rs";
const TP: &str = "src/tp.rs";

/// Seconds after which a test run is abandoned (the fast subset takes about
/// 20 seconds on the unmodified crate, the full suite about two minutes).
const TIMEOUT_QUICK: u64 = 240;
const TIMEOUT_FULL: u64 = 900;

/// The fast subset: all unit tests, the structure tests, the exhaustive
/// short-word tests of the Lempel-Ziv predictors, and the TP tests.
const QUICK: &[&str] = &[
    "--lib",
    "--test",
    "rle_structure",
    "--test",
    "lzp_equivalence",
    "--test",
    "lzm",
    "--test",
    "tp",
    "--",
    "tests::",
    "uniformly",
    "insertions",
    "hammering",
    "candidate",
    "augmentation",
    "every_ternary",
    "every_short_word",
    "majority_respecting_on_every",
    "random_automata",
    "classic_automatic",
    "example_d1",
    "arbitrary_structured",
];

/// A deliberate bug: in `file`, the text `from` (which must occur exactly
/// once) is replaced by `to`.
struct Mutant {
    name: &'static str,
    file: &'static str,
    from: &'static str,
    to: &'static str,
}

fn mutants() -> Vec<Mutant> {
    let m = |name, file, from, to| Mutant { name, file, from, to };
    vec![
        // --- the run-length structure ---
        m(
            "rank off by one inside a run of c",
            BTREE,
            "{ before + offset + 1 } else { before }",
            "{ before + offset } else { before }",
        ),
        m(
            "F-tree leaf: count the run itself",
            BTREE,
            "let k = node.e.partition_point(|e| runs.key(e.id) < key);\n                return acc",
            "let k = node.e.partition_point(|e| runs.key(e.id) <= key);\n                return acc",
        ),
        m(
            "F-tree inner: count the child we descend into",
            BTREE,
            "acc += node.e[..k - 1].iter()",
            "acc += node.e[..k].iter()",
        ),
        m(
            "F-tree search: strict comparison of first keys",
            BTREE,
            "runs.key(e.first) <= key).max(1) - 1",
            "runs.key(e.first) < key).max(1) - 1",
        ),
        m("L-tree search: wrong boundary", BTREE, "while pos >= node.e[s].w {", "while pos > node.e[s].w {"),
        m("split even at a run boundary", BTREE, "if offset + 1 < e.w {", "if offset < e.w {"),
        m("split: F-tree keeps the old length", BTREE, "        self.f_set(e.id, tau);\n", ""),
        m(
            "split: tail inserted before the new run",
            BTREE,
            "self.l_tree.insert_leaf(&path.after(), Self::leaf_entry(tail, sym, e.w - tau));",
            "self.l_tree.insert_leaf(&path, Self::leaf_entry(tail, sym, e.w - tau));",
        ),
        m("split: new run not added to the F-tree", BTREE, "        self.f_insert(middle, 1);\n", ""),
        m("grow: F-tree not updated", BTREE, "        self.f_set(e.id, e.w + 1);\n", ""),
        m(
            "no growth of the run on the right",
            BTREE,
            "            if self.runs.sym[e.id as usize] == c {\n                return self.grow(&path);\n            }\n        }\n        self.new_run(",
            "        }\n        self.new_run(",
        ),
        m(
            "relabelling gives equal labels",
            BTREE,
            "                    label += step;",
            "                    label += 0;",
        ),
        m(
            "missing back link",
            BTREE,
            "        if next != NIL {\n            self.prev[next as usize] = id;\n        }\n",
            "",
        ),
        m("insert: parent summary not refreshed", BTREE, "            self.nodes[parent].e[s] = left_entry;\n", ""),
        m(
            "set_leaf: ancestors not refreshed",
            BTREE,
            "        entry.aug = aug;\n        self.refresh(path);",
            "        entry.aug = aug;",
        ),
        m(
            "node split: upper half loses its first entry",
            BTREE,
            "let mut upper = self.nodes[x as usize].e.split_off(mid);",
            "let mut upper = self.nodes[x as usize].e.split_off(mid); upper.remove(0);",
        ),
        // --- the majority augmentation ---
        m(
            "majority: equal symbols do not add up",
            BTREE,
            "Majority { sym: self.sym, count: self.count + rhs.count }",
            "Majority { sym: self.sym, count: self.count }",
        ),
        m(
            "majority: the smaller side wins",
            BTREE,
            "Majority { sym: self.sym, count: self.count - rhs.count }",
            "Majority { sym: rhs.sym, count: self.count - rhs.count }",
        ),
        m(
            "majority: wrong offset in the recursion",
            BTREE,
            "lo.saturating_sub(start), hi.min(end) - start",
            "lo, hi.min(end) - start",
        ),
        m(
            "majority: partial run counted in full",
            BTREE,
            "let overlap = end.min(hi) - start.max(lo);",
            "let overlap = e.w;",
        ),
        // --- the predictors ---
        m("sentinel shift off by one", RLBWT, "i - u64::from(i > self.p_end)", "i - u64::from(i >= self.p_end)"),
        m("extended interval misses the new suffix", RLBWT, "self.b = b1 + 1;", "self.b = b1;"),
        m(
            "row of the new suffix off by one",
            RLBWT,
            "let s = self.rle.lf(c, self.p_end) + 1;",
            "let s = self.rle.lf(c, self.p_end);",
        ),
        m(
            "votes include a row outside the interval",
            RLBWT,
            "self.rle.lf(c, self.b - 1) - self.rle.lf(c, self.a)",
            "self.rle.lf(c, self.b.min(self.rle.len())) - self.rle.lf(c, self.a)",
        ),
        m("new phrase: interval too short", RLBWT, "self.b = self.lf(c, self.n + 1);", "self.b = self.lf(c, self.n);"),
        m("phrase always extended", RLBWT, "if b1 > a1 {", "if b1 >= a1 {"),
        m(
            "ties broken towards the largest symbol",
            RLBWT,
            "v > most || (v == most && c < sym)",
            "v > most || (v == most && c > sym)",
        ),
        m(
            "declared alphabet: boundary symbol never competes",
            RLBWT,
            "if is_new && symbol >= self.sigma {",
            "if is_new && symbol > self.sigma {",
        ),
        m(
            "LZM: majority over the wrong range",
            RLBWT,
            "self.state.rle().candidate(a, b - 1).or(self.last)",
            "self.state.rle().candidate(0, b - 1).or(self.last)",
        ),
        // --- Tabular Plurality ---
        m(
            "TP Diverge: the digit is dropped",
            TP,
            "best = best.min(self.k * below + i as u64);",
            "best = best.min(self.k * below);",
        ),
        m("TP Diverge: wrong base case", TP, "{ INF } else { 0 }", "{ INF } else { 1 }"),
        m(
            "TP Predict: the walk stops one depth early",
            TP,
            "while m + 1 < depth && self.levels[m + 1].states[p1] == n % self.pow[m + 1] {",
            "while m + 2 < depth && self.levels[m + 1].states[p1] == n % self.pow[m + 1] {",
        ),
        m(
            "TP Predict: the current residue is counted",
            TP,
            "if self.pow[m] * i as u64 + qh < residue {",
            "if self.pow[m] * i as u64 + qh <= residue {",
        ),
        m(
            "TP Predict: candidates must agree one row too far",
            TP,
            ".filter(|&pt| tables[m + 1][p1 * size + pt] >= row)",
            ".filter(|&pt| tables[m + 1][p1 * size + pt] > row)",
        ),
        m("TP Predict: ties go to the largest state", TP, "if c.1 > winner.1 {", "if c.1 >= winner.1 {"),
        m("TP Preprocess: the digit 0 does not keep the state", TP, "            delta[p * k] = p as u32;\n", ""),
        m(
            "TP Update: repair even when the residue is a state",
            TP,
            "if q1 == n % self.pow[m + 1] || self.eval(self.pow[m + 1] * row + q1) == a {",
            "if self.eval(self.pow[m + 1] * row + q1) == a {",
        ),
        m(
            "TP Update: reroute must agree one row too far",
            TP,
            "if tables[m + 1][pt * size + p1] >= row\n",
            "if tables[m + 1][pt * size + p1] > row\n",
        ),
        m(
            "TP Update: reroute ignores the new symbol",
            TP,
            "                    && self.eval(self.pow[m + 1] * row + qt) == a\n",
            "",
        ),
        m(
            "TP Update: a new state does not inherit transitions",
            TP,
            "let inherited = self.levels[m + 1].delta[p1 * k..(p1 + 1) * k].to_vec();",
            "let inherited = vec![0u32; k];",
        ),
        m("TP Update: a new state gets the old output", TP, "self.tau.push(a);", "self.tau.push(self.tau[p1]);"),
        m(
            "TP: stale divergence tables after a change",
            TP,
            "            if changed {\n                self.diverge_calls += 1;\n                self.div = self.diverge();\n            } else {\n                self.div = tables;\n            }",
            "            let _ = changed;\n            self.div = tables;",
        ),
        m(
            "TP: stale divergence tables after a new depth",
            TP,
            "let tables = if self.cached && !grew {",
            "let tables = if self.cached {",
        ),
        m(
            "TP Eval: the digits are read from the wrong end",
            TP,
            "let digit = ((t / self.pow[m]) % self.k) as usize;",
            "let digit = ((t / self.pow[self.depth() - 1 - m]) % self.k) as usize;",
        ),
        // --- the oracles: a bug in one must be caught by the others ---
        m(
            "oracle: the current phrase votes for itself",
            REFERENCE,
            "self.voters = (0..t).filter(",
            "self.voters = (0..=t).filter(",
        ),
        m(
            "oracle: LZ77 without overlapping sources",
            LZ77,
            "            while i + l < n && x[j + l] == x[i + l] {",
            "            while i + l < n && j + l < i && x[j + l] == x[i + l] {",
        ),
        m(
            "suffix automaton: source may start at the phrase",
            LZ77,
            "if (first_end[to] as usize) < i + l {",
            "if (first_end[to] as usize) <= i + l {",
        ),
    ]
}

/// Copies a directory tree. The copies get fresh modification times, which
/// is what makes cargo rebuild them.
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::write(&target, fs::read(entry.path())?)?;
        }
    }
    Ok(())
}

enum Outcome {
    Passed,
    /// The names of the tests that failed.
    Failed(Vec<String>),
    DoesNotCompile,
    TimedOut,
}

/// Runs `cargo test` in `work` under a time limit. `timeout(1)` puts the
/// command in its own process group, so a runaway test binary is killed too.
fn run_tests(work: &Path, args: &[&str], limit: u64) -> io::Result<Outcome> {
    let output = Command::new("timeout")
        .arg(limit.to_string())
        .args(["cargo", "test", "--quiet"])
        .args(args)
        .current_dir(work)
        .env_remove("CARGO_TARGET_DIR")
        .output()?;
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    Ok(match output.status.code() {
        Some(0) => Outcome::Passed,
        Some(124) => Outcome::TimedOut,
        _ if text.contains("could not compile") => Outcome::DoesNotCompile,
        _ => Outcome::Failed(
            text.lines()
                .filter_map(|l| l.trim().strip_prefix("---- ")?.strip_suffix(" stdout ----"))
                .map(str::to_owned)
                .collect(),
        ),
    })
}

fn main() -> io::Result<()> {
    let full = std::env::args().any(|a| a == "--full");
    let (args, limit): (&[&str], u64) = if full { (&[], TIMEOUT_FULL) } else { (QUICK, TIMEOUT_QUICK) };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let work = std::env::temp_dir().join(format!("strpred-mutants-{}", std::process::id()));

    // Start from nothing, build artefacts included: cargo decides what to
    // rebuild from file timestamps, and a stale artefact of an earlier
    // mutant would silently be tested in place of the next one.
    if work.exists() {
        fs::remove_dir_all(&work)?;
    }
    fs::create_dir_all(&work)?;
    fs::write(work.join("Cargo.toml"), fs::read(root.join("Cargo.toml"))?)?;
    for dir in ["src", "tests", "examples"] {
        copy_tree(&root.join(dir), &work.join(dir))?;
    }

    let started = Instant::now();
    match run_tests(&work, args, limit)? {
        Outcome::Passed => println!("unmodified crate: tests pass ({:.0?})", started.elapsed()),
        _ => {
            eprintln!("the unmodified crate does not pass its tests; nothing to measure");
            std::process::exit(2);
        }
    }

    let only = std::env::args().skip_while(|a| a != "--only").nth(1);
    let mutants: Vec<Mutant> = mutants()
        .into_iter()
        .filter(|m| only.as_deref().is_none_or(|o| m.file.contains(o) || m.name.contains(o)))
        .collect();
    let mut not_killed = Vec::new();
    for (k, mutant) in mutants.iter().enumerate() {
        let path = work.join(mutant.file);
        let original = fs::read_to_string(root.join(mutant.file))?;
        let occurrences = original.matches(mutant.from).count();
        if occurrences != 1 {
            println!("{:2}. {}: NOT APPLIED, the pattern occurs {occurrences} times", k + 1, mutant.name);
            not_killed.push(mutant.name);
            continue;
        }
        fs::write(&path, original.replace(mutant.from, mutant.to))?;
        let started = Instant::now();
        let outcome = run_tests(&work, args, limit)?;
        fs::write(&path, &original)?;
        let verdict = match outcome {
            Outcome::Passed => {
                not_killed.push(mutant.name);
                "SURVIVED".to_owned()
            }
            Outcome::DoesNotCompile => {
                not_killed.push(mutant.name);
                "does not compile".to_owned()
            }
            Outcome::TimedOut => format!("killed (the tests no longer finish within {limit}s)"),
            Outcome::Failed(tests) => {
                format!("killed by {} test(s), e.g. {}", tests.len(), tests.first().map_or("?", |t| t.as_str()))
            }
        };
        println!("{:2}. {}: {verdict} ({:.0?})", k + 1, mutant.name, started.elapsed());
    }

    println!("\n{} of {} mutants killed", mutants.len() - not_killed.len(), mutants.len());
    for name in &not_killed {
        println!("  not killed: {name}");
    }
    fs::remove_dir_all(&work)?;
    if !not_killed.is_empty() {
        std::process::exit(1);
    }
    Ok(())
}
