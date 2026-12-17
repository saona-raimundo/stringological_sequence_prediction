//! Mutation testing: does the test-suite notice a bug?
//!
//! Copies the crate to a scratch directory, injects one deliberate bug at a
//! time (a one-line change to the data structure, to the predictors or to a
//! test oracle), runs the tests, and reports whether they fail. A mutant
//! that survives points at something the tests do not check.
//!
//! ```text
//! cargo run --release --example mutation_testing            # fast subsets of the tests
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
const P3: &str = "src/p3.rs";
const EXACT: &str = "src/exact.rs";
const WM: &str = "src/wm.rs";
const BM: &str = "src/bm.rs";
const NOISE: &str = "src/noise.rs";
const SEQ: &str = "src/seq.rs";
const ACP: &str = "src/acp/mod.rs";
const ACP_SETS: &str = "src/acp/sets.rs";
const ACP_RLBWT: &str = "src/acp/rlbwt.rs";

/// Seconds after which a test run is abandoned (the fast subset takes about
/// 20 seconds on the unmodified crate, the full suite about two minutes).
const TIMEOUT_QUICK: u64 = 240;
const TIMEOUT_FULL: u64 = 900;

/// The fast subset for the Lempel-Ziv code: all unit tests, the structure
/// tests, the exhaustive short-word tests of both predictors, and the tests
/// of taking symbols back.
const QUICK_LZ: &[&str] = &[
    "--lib",
    "--test",
    "rle_structure",
    "--test",
    "lzp_equivalence",
    "--test",
    "lzm",
    "--test",
    "undo",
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
    "undo",
    "pops_",
    "drafting_on",
    "exhaustive_on_short",
    "the_share",
];

/// The fast subset for TP: all unit tests and the TP tests.
const QUICK_TP: &[&str] = &["--lib", "--test", "tp"];

/// The tests of the vote: its own suite. (The unit tests are left out on
/// purpose: they catch every mutant too, and would hide what this suite
/// catches.)
const QUICK_WM: &[&str] = &["--test", "wm"];

/// The fast subset for P³ and its arithmetic: all unit tests, and the P³
/// tests except the slowest exhaustive one.
const QUICK_P3: &[&str] = &[
    "--lib",
    "--test",
    "p3",
    "--",
    "tests::",
    "a_single_arity",
    "random_layered",
    "automatic_sequences_in",
    "arbitrary_structured",
    "with_room",
];

/// The fast subset of the tests that exercises `file`.
/// The fast subset for Berlekamp-Massey: its unit tests and its tests
/// against the definition.
const QUICK_BM: &[&str] = &[
    "--lib",
    "--test",
    "bm",
    "--",
    "bm::",
    "every_",
    "long_registers",
    "a_cap",
    "a_register",
    "the_state",
    "in_a_vote",
    "a_copy",
];

/// The fast subset for the noise-tolerant vote: its unit tests, those of the
/// generator of noise, and its tests against the definition.
const QUICK_NOISE: &[&str] = &[
    "--lib",
    "--test",
    "noise",
    "--",
    "noise",
    "every_short",
    "the_hypotheses",
    "with_a_width",
    "the_bounds_hold",
    "a_choice",
    "what_it_is_for",
    "in_a_vote_it_is",
    "a_copy_goes",
];

/// The fast subset for ACP: all unit tests, and its own tests except the
/// slowest ones.
const QUICK_ACP: &[&str] = &["--lib", "--test", "acp", "--", "--skip", "longer_words", "--skip", "on_lz77_phrases"];

fn quick_suite(file: &str) -> &'static [&'static str] {
    match file {
        TP => QUICK_TP,
        P3 | EXACT => QUICK_P3,
        WM => QUICK_WM,
        BM => QUICK_BM,
        NOISE | SEQ => QUICK_NOISE,
        ACP | ACP_SETS | ACP_RLBWT => QUICK_ACP,
        _ => QUICK_LZ,
    }
}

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
            "self.fold_range(runs, e.id, lo.saturating_sub(start), hi.min(end) - start)",
            "self.fold_range(runs, e.id, lo, hi.min(end) - start)",
        ),
        m(
            "majority: partial run counted in full",
            BTREE,
            "let overlap = end.min(hi) - start.max(lo);",
            "let overlap = e.w;",
        ),
        // --- visiting the runs of a range ---
        m(
            "runs of a range: wrong offset in the recursion",
            BTREE,
            "self.scan_range(e.id, lo.saturating_sub(start), hi.min(end) - start, most, f)",
            "self.scan_range(e.id, lo, hi.min(end) - start, most, f)",
        ),
        m("runs of a range: the ends are not cut", BTREE, "f(e.id, end.min(hi) - start.max(lo));", "f(e.id, e.w);"),
        m("runs of a range: one too few", BTREE, "} else if *most == 0 {", "} else if *most <= 1 {"),
        m(
            "LZP: only the last run of a symbol votes",
            RLBWT,
            "kept.1 += if same { next.1 } else { 0 };",
            "kept.1 = if same { next.1 } else { kept.1 };",
        ),
        m("LZP: runs cut short pass for all", RLBWT, "all.then_some(votes)", "Some(votes)"),
        m(
            "LZP: no guess without votes",
            RLBWT,
            "Some(_) => self.candidates.iter().for_each(|&c| count(c, 0)),",
            "Some(_) => {}",
        ),
        // --- undoing insertions in the run-length structure ---
        m("undo: the old root is not restored", BTREE, "self.root = step.root;", ""),
        m("undo: a stale total length", BTREE, "self.total = step.total;", ""),
        m(
            "undo: links restored in the wrong order",
            BTREE,
            "for &(run, prev, next) in step.links.iter().rev() {",
            "for &(run, prev, next) in step.links.iter() {",
        ),
        m("undo: relabelled runs keep their new labels", BTREE, "self.keep_label(cur);", ""),
        m(
            "undo: the old contents of the root are not kept",
            BTREE,
            "for &x in &path.node[..path.len] {",
            "for &x in &path.node[1..path.len] {",
        ),
        m("undo: nodes made by the insertion stay", BTREE, "self.nodes.truncate(step.nodes);", ""),
        m("undo: runs made by the insertion stay", BTREE, "self.sym.truncate(step.len);", ""),
        m(
            "undo: one insertion too many kept",
            BTREE,
            "if self.steps.len() == self.undo_depth {",
            "if self.steps.len() > self.undo_depth {",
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
        // --- taking symbols back ---
        m(
            "pop: the phrase count is not restored",
            RLBWT,
            "(self.p_end, self.a, self.b, self.phrases, self.phrase_len) = (u.p_end, u.a, u.b, u.phrases, u.phrase_len);",
            "(self.p_end, self.a, self.b, self.phrase_len) = (u.p_end, u.a, u.b, u.phrase_len);",
        ),
        m(
            "pop: the interval keeps its new end",
            RLBWT,
            "(self.p_end, self.a, self.b, self.phrases, self.phrase_len) = (u.p_end, u.a, u.b, u.phrases, u.phrase_len);",
            "(self.p_end, self.a, self.phrases, self.phrase_len) = (u.p_end, u.a, u.phrases, u.phrase_len);",
        ),
        m(
            "pop: the symbol is removed at the new row of the sentinel",
            RLBWT,
            "self.rle.undo_insert(u.p_end);",
            "self.rle.undo_insert(self.p_end);",
        ),
        m(
            "LZP pop: a vanished symbol stays a candidate",
            RLBWT,
            "let last = self.candidates.pop();",
            "let last = self.candidates.last().copied();",
        ),
        m(
            "LZM pop: the fallback symbol is not restored",
            RLBWT,
            "self.last = self.lasts.pop_back().expect(\"one fallback kept per update\");",
            "self.lasts.pop_back().expect(\"one fallback kept per update\");",
        ),
        m(
            "undo stack: one push too many kept",
            RLBWT,
            "if self.undo.len() == self.undo_depth {",
            "if self.undo.len() > self.undo_depth {",
        ),
        m(
            "share: the sentinel row counted as a vote",
            RLBWT,
            "Some((guess, self.state.votes_for(guess), self.state.total_votes()))",
            "Some((guess, self.state.votes_for(guess), self.state.total_votes() + 1))",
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
        // --- P³ ---
        m(
            "P3 Diverge: wrong base case at the sinks",
            P3,
            "let mut best = if scale.is_sink() { 0 } else { INF };",
            "let mut best = if scale.is_sink() { 1 } else { INF };",
        ),
        m("P3 Diverge: the digit is dropped", P3, "best = best.min(r * d + i as u64);", "best = best.min(r * d);"),
        m(
            "P3 Preprocess: the digit 0 does not keep the state",
            P3,
            "                table[p * r as usize] =\n",
            "                table[p * r as usize + 1] =\n",
        ),
        m(
            "P3 Update: reroute must agree one row too far",
            P3,
            "if tables[&m][pt * size + p1] >= row",
            "if tables[&m][pt * size + p1] > row",
        ),
        m(
            "P3 Update: reroute ignores the new symbol",
            P3,
            "                            && self.eval(m * row + qt) == a\n",
            "",
        ),
        m(
            "P3 Update: no output recorded just beyond the horizon",
            P3,
            "scale.tau.push((m > n).then_some(a));",
            "scale.tau.push((m > n + 1).then_some(a));",
        ),
        m(
            "P3 Update: a new state does not inherit transitions",
            P3,
            "let inherited = table[p1 * r..(p1 + 1) * r].to_vec();",
            "let inherited = vec![0u32; r];",
        ),
        m(
            "P3 Update: the other edges are examined after a creation",
            P3,
            "                        // Line 15.\n                        break;\n",
            "                        // Line 15.\n",
        ),
        m("P3 Update: routing equality is not restored", P3, "                        *entry = pm;\n", ""),
        m(
            "P3 Post-process: deletion at the capacity",
            P3,
            "s.states.len() > self.capacity",
            "s.states.len() >= self.capacity",
        ),
        m(
            "P3 Post-process: sinks below the horizon are kept",
            P3,
            "unreachable || (m <= n && scale.is_sink())",
            "unreachable",
        ),
        m("P3 Post-process: the capacity is not doubled", P3, "            self.capacity *= 2;\n", ""),
        m(
            "P3 Predict: edges into the state 0 are never leaf edges",
            P3,
            "if above.states[p1] == residue {",
            "if above.states[p1] == residue || p1 == 0 {",
        ),
        m("P3 Predict: the current residue is counted", P3, "if i * m + qh < residue {", "if i * m + qh <= residue {"),
        m(
            "P3 Predict: candidates must agree one row too far",
            P3,
            ".filter(|&pt| tables[&(m * r)][p1 * size + pt] >= row)",
            ".filter(|&pt| tables[&(m * r)][p1 * size + pt] > row)",
        ),
        m("P3 Predict: ties go to the largest state", P3, "if c.1 > winner.1 {", "if c.1 >= winner.1 {"),
        m(
            "P3 Predict: the forecast is read at row 0",
            P3,
            "let forecast = self.eval(m * r * row + winner.0);",
            "let forecast = self.eval(winner.0);",
        ),
        m(
            "P3 vote: sinks carry no mass",
            P3,
            "            let mass = if scale.is_sink() {\n                weights.one()\n",
            "            let mass = if scale.is_sink() {\n                Nat::zero()\n",
        ),
        m(
            "P3 vote: a leaf edge votes with the full mass of its target",
            P3,
            "let share = weights.scale(j, &theta[&target]);",
            "let share = theta[&target].clone();",
        ),
        m(
            "P3 vote: votes are not discounted on the way down",
            P3,
            "let share = weights.scale(j, mass);",
            "let share = mass.clone();",
        ),
        m(
            "P3 vote: the smallest mass wins",
            P3,
            "if !mass.is_zero() && best.is_none_or(|(most, _)| mass > most) {",
            "if !mass.is_zero() && best.is_none_or(|(most, _)| mass < most) {",
        ),
        m("P3: stale divergence tables after a change", P3, "if changed || pruned || fresh {", "if pruned || fresh {"),
        m(
            "P3: stale divergence tables after preprocessing",
            P3,
            "let tables = if self.cached && !grew {",
            "let tables = if self.cached {",
        ),
        // --- the exact arithmetic ---
        m(
            "exact: products lose their carry",
            EXACT,
            "out[i + other.0.len()] = carry as u64;",
            "out[i + other.0.len()] = 0;",
        ),
        m(
            "exact: upper bounds of products rounded down",
            EXACT,
            "hi: a.hi.mul(&b.hi).shr_ceil(self.p) }",
            "hi: a.hi.mul(&b.hi).shr(self.p) }",
        ),
        m("exact: wrong signs in the exponential series", EXACT, "if order % 2 == 1 {", "if order % 2 == 0 {"),
        m(
            "exact: upper bounds of quotients rounded down",
            EXACT,
            "hi: if rem == 0 { hi } else { hi.add(&Nat::from_u64(1)) }",
            "hi",
        ),
        m(
            "exact: the tail of the logarithm series is dropped",
            EXACT,
            "                sum.hi = sum.hi.add(&Nat::from_u64(2));\n",
            "",
        ),
        m(
            "exact: the tail of the exponential series is dropped",
            EXACT,
            "let hi = plus.hi.add(&unit).sub(&minus.lo).min(one);",
            "let hi = plus.hi.sub(&minus.lo).min(one);",
        ),
        m(
            "exact: one halving too few",
            EXACT,
            "let halvings = (w.hi.bit_len() + 1).saturating_sub(u64::from(self.p)) as u32;",
            "let halvings = w.hi.bit_len().saturating_sub(u64::from(self.p)) as u32;",
        ),
        m(
            "exact: Bisect keeps the wrong half",
            EXACT,
            "if f.lo.add(&f.hi) >= Nat::power_of_two(fx.p + 1) {",
            "if f.lo.add(&f.hi) < Nat::power_of_two(fx.p + 1) {",
        ),
        m(
            "exact: the exponent is not shifted by 3ε",
            EXACT,
            "let three_epsilon = Interval { lo: epsilon.lo.mul(&Nat::from_u64(3)), hi: epsilon.hi.mul(&Nat::from_u64(3)) };",
            "let three_epsilon = Interval { lo: Nat::zero(), hi: Nat::zero() };",
        ),
        m(
            "exact: the precision F is one bit short",
            EXACT,
            "* ceil_log2(2 * u128::from(r_max) * u128::from(n)) + 2",
            "* ceil_log2(2 * u128::from(r_max) * u128::from(n)) + 1",
        ),
        // --- the weighted majority vote ---
        m("WM: equal weights do not carry", WM, "carry = Some((e - 1, count / 2));", "carry = None;"),
        m(
            "WM: a carry goes to the digit below",
            WM,
            "carry = Some((e - 1, count / 2));",
            "carry = Some((e + 1, count / 2));",
        ),
        m("WM: a pair of equal weights vanishes", WM, "if count >= 2 {", "if count > 2 {"),
        m(
            "WM: the weights are added from the largest",
            WM,
            "exponents.sort_unstable_by(|a, b| b.cmp(a));",
            "exponents.sort_unstable();",
        ),
        m("WM: the larger exponent wins a comparison", WM, "return b.cmp(a);", "return a.cmp(b);"),
        m(
            "WM: a sum is smaller than what extends it",
            WM,
            "self.exponents.len().cmp(&other.exponents.len())",
            "other.exponents.len().cmp(&self.exponents.len())",
        ),
        m(
            "WM: the weights ignore the penalty",
            WM,
            "(symbol, i128::from(self.penalty_bits) * i128::from(m))",
            "(symbol, i128::from(m))",
        ),
        m("WM: ties go to the largest symbol", WM, "candidate.1 > w.1", "candidate.1 >= w.1"),
        m("WM: the smallest mass wins", WM, "candidate.1 > w.1", "candidate.1 < w.1"),
        m(
            "WM: abstentions are not charged",
            WM,
            "if *vote != Some(symbol) {",
            "if vote.is_some() && *vote != Some(symbol) {",
        ),
        m(
            "WM: the experts that were right are charged",
            WM,
            "if *vote != Some(symbol) {",
            "if *vote == Some(symbol) {",
        ),
        m(
            "WM: the experts are shown the vote, not the truth",
            WM,
            "expert.update(symbol);",
            "expert.update(self.winner.unwrap_or(symbol));",
        ),
        m("WM: the experts are not asked again", WM, "            *vote = expert.predict();\n", ""),
        m(
            "WM: the outcome of the vote is not refreshed",
            WM,
            "        self.rounds += 1;\n        self.winner = self.tally().1;\n",
            "        self.rounds += 1;\n",
        ),
        m(
            "WM: the first vote is not taken",
            WM,
            "        self.experts.push(Box::new(expert));\n        self.winner = self.tally().1;\n",
            "        self.experts.push(Box::new(expert));\n",
        ),
        m(
            "WM: the vote counts its right predictions",
            WM,
            "if self.winner != Some(symbol) {",
            "if self.winner == Some(symbol) {",
        ),
        m("WM bound: the number of experts is ignored", WM, "((experts as f64).log2() + ", "(0.0 + "),
        m("WM bound: two experts, 2 m", WM, "    2 * best + 1\n", "    2 * best\n"),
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
        // --- Berlekamp-Massey ---
        m("primality: stop before the square root", BM, "while d * d <= n {", "while d * d < n {"),
        m("inverse: one power too many", BM, "(u64::from(a) % p, p - 2, 1u64)", "(u64::from(a) % p, p - 1, 1u64)"),
        m("register output: the sign", BM, "((p - sum % p) % p) as u32", "(sum % p) as u32"),
        m(
            "register output: the symbols in the wrong order",
            BM,
            ".zip(self.history.iter().rev())",
            ".zip(self.history.iter())",
        ),
        m(
            "register output: the coefficients shifted by one",
            BM,
            "let sum: u128 = self.connection[1..]",
            "let sum: u128 = self.connection[0..]",
        ),
        m(
            "correction: the shift off by one",
            BM,
            "self.connection[self.shift..].iter_mut()",
            "self.connection[self.shift - 1..].iter_mut()",
        ),
        m(
            "correction: added instead of subtracted",
            BM,
            "(u64::from(*c) + p - factor * u64::from(b) % p) % p",
            "(u64::from(*c) + factor * u64::from(b) % p) % p",
        ),
        m(
            "correction: the polynomial is not made longer",
            BM,
            "let needed = self.shift + self.previous.len();",
            "let needed = self.previous.len();",
        ),
        m(
            "length change: strict comparison",
            BM,
            "} else if 2 * self.length <= self.seen {",
            "} else if 2 * self.length < self.seen {",
        ),
        m(
            "length change: the new length off by one",
            BM,
            "let length = self.seen + 1 - self.length;",
            "let length = self.seen - self.length;",
        ),
        m(
            "length change: the old discrepancy is kept",
            BM,
            "            self.previous_discrepancy = discrepancy;\n            self.shift = 1;",
            "            self.shift = 1;",
        ),
        m(
            "length change: the shift is not reset",
            BM,
            "            self.previous_discrepancy = discrepancy;\n            self.shift = 1;",
            "            self.previous_discrepancy = discrepancy;\n            self.shift += 1;",
        ),
        m(
            "length change: the previous polynomial is the new one",
            BM,
            "            let old = self.connection.clone();\n            self.correct(discrepancy);",
            "            self.correct(discrepancy);\n            let old = self.connection.clone();",
        ),
        m(
            "no length change: the shift does not advance",
            BM,
            "            self.correct(discrepancy);\n            self.shift += 1;",
            "            self.correct(discrepancy);",
        ),
        m(
            "no discrepancy: the shift does not advance",
            BM,
            "        if discrepancy == 0 {\n            self.shift += 1;",
            "        if discrepancy == 0 {",
        ),
        m(
            "discrepancy: the sign",
            BM,
            "(u64::from(s) + u64::from(p) - u64::from(self.next))",
            "(u64::from(s) + u64::from(self.next))",
        ),
        m(
            "cap: a register of exactly the cap is refused",
            BM,
            "self.cap.is_some_and(|cap| length > cap)",
            "self.cap.is_some_and(|cap| length >= cap)",
        ),
        m(
            "cap: the symbol that did not fit is dropped",
            BM,
            "                self.restart();\n                return self.absorb(s);",
            "                self.restart();\n                return;",
        ),
        m(
            "cap: one symbol too few is remembered",
            BM,
            "if self.history.len() > cap {",
            "if self.history.len() >= cap {",
        ),
        m("restart: not counted", BM, "        self.next = 0;\n        self.restarts += 1;", "        self.next = 0;"),
        m("the bound: L instead of 2 L", BM, "    2 * linear_complexity\n", "    linear_complexity\n"),
        // --- Arithmetic-Copy Plurality ---
        m(
            "ACP: sources that start do not share the weight",
            ACP,
            "let share = MASS / u128::from(count);",
            "let share = MASS;",
        ),
        m("ACP: a start replaces the weight there is", ACP, "level.weight += share;", "level.weight = share;"),
        m("ACP: equal sets stay apart", ACP, "let stays = count > inner;", "let stays = count > 0;"),
        m(
            "ACP: only the first start adds sources",
            ACP,
            "if self.levels.last().is_none_or(|outer| outer.count < count) {",
            "if self.levels.is_empty() {",
        ),
        m(
            "ACP: the votes of the losers are lost",
            ACP,
            "(total << FRACTION).checked_div(right).unwrap_or(0)",
            "if right == 0 { 0 } else { 1 << FRACTION }",
        ),
        m(
            "ACP: the gain is rounded to an integer",
            ACP,
            "(level.weight * gain) >> FRACTION",
            "level.weight * (gain >> FRACTION)",
        ),
        m("ACP: the part of a level skips the next one", ACP, "self.levels.get(k + 1)", "self.levels.get(k + 2)"),
        m(
            "ACP: doubling starts one target too early",
            ACP,
            "since >= 2 && since.is_power_of_two()",
            "since.is_power_of_two()",
        ),
        m(
            "ACP: a tie goes to the symbol that voted last",
            ACP,
            "            .max()\n            .map(|(_, std::cmp::Reverse(symbol))| symbol)",
            "            .max_by_key(|&(votes, _)| votes)\n            .map(|(_, std::cmp::Reverse(symbol))| symbol)",
        ),
        m(
            "ACP: without votes, the newest symbol",
            ACP,
            "            .or(self.smallest)",
            "            .or(self.names.last().copied())",
        ),
        m("ACP: a symbol is listed at every vote", ACP, "if *sum == 0 {", "if *sum < u128::MAX {"),
        m(
            "ACP pop: a vanished symbol may stay the smallest",
            ACP,
            "        self.smallest = self.names.iter().copied().min();\n",
            "",
        ),
        m("ACP: no equal powers among the steps", ACP, "powers[..=j].iter()", "powers[..j].iter()"),
        m("ACP: the largest product is missing", ACP, ".filter(|&d| d <= max);", ".filter(|&d| d < max);"),
        m(
            "ACP: the bound forgets the last mistake of an equation",
            ACP,
            "(1.0 + (pairs * rounds * (n + 1.0)).log2())",
            "(pairs * rounds * (n + 1.0)).log2()",
        ),
        m(
            "ACP: the bound for more starts is that for few",
            ACP,
            "if starts == Starts::Mistakes {",
            "if starts != Starts::Doubling {",
        ),
        m(
            "ACP sets: a source may catch up with its target",
            ACP_SETS,
            "right && (*i as usize) < limit",
            "right && (*i as usize) <= limit",
        ),
        m(
            "ACP sets: a source starts where its target is",
            ACP_SETS,
            "i as usize + step < limit",
            "i as usize + step <= limit",
        ),
        m("ACP sets: bits are lost between words", ACP_SETS, "*word |= both >> (64 - up);", "*word |= both >> up;"),
        m("ACP sets: shifted beyond the limit", ACP_SETS, "*last &= (1 << (limit % 64)) - 1;", "*last &= u64::MAX;"),
        m(
            "ACP sets: rare sources beyond the limit",
            ACP_SETS,
            "                        .take_while(|&i| (i as usize) < limit)\n",
            "",
        ),
        m("ACP sets: rare symbols get no votes", ACP_SETS, "if self.rare > 0 {", "if self.rare > usize::MAX - 1 {"),
        m(
            "ACP sets: the last symbol gets the votes of the others too",
            ACP_SETS,
            "                    left -= common;\n",
            "",
        ),
        m(
            "ACP sets: the last symbol gets the votes of the rare ones too",
            ACP_SETS,
            "                                left -= 1;\n",
            "",
        ),
        m(
            "ACP sets: votes of a frequent symbol count once",
            ACP_SETS,
            "tally.add(number, part * u128::from(common));",
            "tally.add(number, part * u128::from(common.min(1)));",
        ),
        m(
            "ACP sets: the votes of the last round stay in the total",
            ACP_SETS,
            "        self.alive -= self.tally.total;\n",
            "",
        ),
        m(
            "ACP sets: a class does not notice its mistakes",
            ACP_SETS,
            "*since = if mistake { 0 } else { *since + 1 };",
            "*since += 1;",
        ),
        m(
            "ACP sets: the next round asks the class of this one",
            ACP_SETS,
            "        self.forward();\n        self.tally.clear();\n",
            "        self.tally.clear();\n",
        ),
        m(
            "ACP sets pop: the bit of the last position stays",
            ACP_SETS,
            "            self.bits[c][j / 64] &= !(1 << (j % 64));\n",
            "            let _ = j;\n",
        ),
        m("ACP sets pop: a class put back in the wrong place", ACP_SETS, "        self.back();\n", ""),
        m(
            "ACP sets: a set of bits counts for an eighth of its bytes",
            ACP_SETS,
            "        Set::Bits(bits) => 8 * bits.len(),\n    };\n    sources",
            "        Set::Bits(bits) => bits.len(),\n    };\n    sources",
        ),
        m(
            "ACP sets: one pair too many is dropped",
            ACP_SETS,
            "while self.budget().0 > self.budget().1 && self.steps.len() > 1 {",
            "while self.budget().0 > self.budget().1 && !self.steps.is_empty() {",
        ),
        m(
            "ACP sets: one pair is dropped where more should be",
            ACP_SETS,
            "while self.budget().0 > self.budget().1 && self.steps.len() > 1 {",
            "if self.budget().0 > self.budget().1 && self.steps.len() > 1 {",
        ),
        m(
            "ACP sets: the budget does not grow with the history",
            ACP_SETS,
            "self.budget.1.saturating_mul(self.len()).saturating_add(self.budget.0)",
            "self.budget.1.saturating_add(self.budget.0)",
        ),
        m(
            "ACP sets: the weight of a dropped pair still counts",
            ACP_SETS,
            "            self.alive -= sources.weight();\n",
            "",
        ),
        m(
            "ACP sets: the bytes of a dropped pair still count",
            ACP_SETS,
            "            self.stored -= size(sources);\n            self.alive",
            "            self.alive",
        ),
        m(
            "ACP sets: the classes of a dropped pair stay",
            ACP_SETS,
            "let classes = self.classes.split_off(first);",
            "let classes = self.classes[first..].to_vec();",
        ),
        m(
            "ACP sets pop: a dropped pair is not brought back",
            ACP_SETS,
            "            undo.dropped.push(Dropped { steps, classes, since });\n",
            "            let _ = (undo, Dropped { steps, classes, since });\n",
        ),
        m(
            "ACP sets pop: dropped pairs are brought back in the wrong order",
            ACP_SETS,
            "in undo.dropped.into_iter().rev() {",
            "in undo.dropped.into_iter() {",
        ),
        m(
            "ACP sets pop: a pair brought back asks the wrong class",
            ACP_SETS,
            "self.next.push(self.classes.len() + (self.len() + 1) % steps.target);",
            "self.next.push(self.classes.len() + self.len() % steps.target);",
        ),
        m("ACP sets pop: the bytes there were are not put back", ACP_SETS, "        self.stored = undo.stored;\n", ""),
        m("ACP sets pop: the weight there was is not put back", ACP_SETS, "        self.alive = undo.alive;\n", ""),
        m("ACP BWT: an interval misses the new suffix", ACP_RLBWT, "*rows = (a, b + 1);", "*rows = (a, b);"),
        m(
            "ACP BWT: row of the new suffix off by one",
            ACP_RLBWT,
            "let row = self.rle.lf(symbol, self.p_end) + 1;",
            "let row = self.rle.lf(symbol, self.p_end);",
        ),
        m(
            "ACP BWT: the whole text is a source",
            ACP_RLBWT,
            "contexts.start(rows, rows.1 - rows.0 - 1)",
            "contexts.start(rows, rows.1 - rows.0)",
        ),
        m(
            "ACP BWT: the shared weight is counted twice",
            ACP_RLBWT,
            "let common = levels.get(complete).map_or(0, |level| level.weight);",
            "let common = levels.get(complete).map_or(0, |level| level.weight / 2);",
        ),
        m(
            "ACP BWT: the runs after the inner interval are not visited",
            ACP_RLBWT,
            "visit(k, a, inner_a) && visit(k, inner_b, b)",
            "visit(k, a, inner_a) && visit(k, b, b)",
        ),
        m("ACP BWT pop: the row of the sentinel is not put back", ACP_RLBWT, "        self.p_end = undo.p_end;\n", ""),
        m(
            "ACP BWT pop: a vanished symbol stays",
            ACP_RLBWT,
            "if self.rle.rank(undo.symbol, self.rle.len()) == 0 {",
            "if self.rle.rank(undo.symbol, self.rle.len()) == u64::MAX {",
        ),
        m("ACP BWT pop: the intervals are not put back", ACP_RLBWT, "        self.contexts = undo.contexts;\n", ""),
        // --- noise ---
        m(
            "a hypothesis that follows does not pay",
            NOISE,
            "                _ => heirs.push((h.cost + penalty, index, Fate::Follows)),",
            "                _ => heirs.push((h.cost, index, Fate::Follows)),",
        ),
        m(
            "trust: the bits of the choice are not paid",
            NOISE,
            "let trusts = (h.cost + penalty + u64::from(trust), index, Fate::Trusts(guess));",
            "let trusts = (h.cost + penalty, index, Fate::Trusts(guess));",
        ),
        m(
            "learn: pays what trusting costs",
            NOISE,
            "let learns = (h.cost + penalty + u64::from(learn), index, Fate::Learns);",
            "let learns = (h.cost + penalty + u64::from(trust), index, Fate::Learns);",
        ),
        m(
            "choice: the disagreement itself is not paid",
            NOISE,
            "let learns = (h.cost + penalty + u64::from(learn), index, Fate::Learns);",
            "let learns = (h.cost + u64::from(learn), index, Fate::Learns);",
        ),
        m(
            "settled: one round too early",
            NOISE,
            "Some(guess) if h.run >= self.patience => {",
            "Some(guess) if h.run + 1 >= self.patience => {",
        ),
        m(
            "settled: one round too late",
            NOISE,
            "Some(guess) if h.run >= self.patience => {",
            "Some(guess) if h.run > self.patience => {",
        ),
        m(
            "split: between equals, the one that trusts comes first",
            NOISE,
            "                    if h.trusts > h.learns {",
            "                    if h.trusts >= h.learns {",
        ),
        m(
            "the heirs are not put in order of cost",
            NOISE,
            "        heirs.sort_by_key(|&(cost, _, _)| cost);\n",
            "        heirs.sort_by_key(|&(_, index, _)| index);\n",
        ),
        m(
            "width: the raw hypothesis may be dropped",
            NOISE,
            "            if raw >= self.width {\n                heirs.swap(self.width - 1, raw);\n            }\n",
            "",
        ),
        m(
            "width: the raw hypothesis takes the first place",
            NOISE,
            "                heirs.swap(self.width - 1, raw);",
            "                heirs.swap(0, raw);",
        ),
        m(
            "width: any hypothesis that learns passes for the raw one",
            NOISE,
            ".position(|&(_, index, fate)| self.hypotheses[index].trusts == 0 && !matches!(fate, Fate::Trusts(_)))",
            ".position(|&(_, _, fate)| !matches!(fate, Fate::Trusts(_)))",
        ),
        m(
            "width: one hypothesis too many is kept",
            NOISE,
            "        if heirs.len() > self.width {\n",
            "        if heirs.len() > self.width + 1 {\n",
        ),
        m(
            "agree: the run does not grow",
            NOISE,
            "Fate::Agrees => (symbol, disagreements, trusts, learns, run.saturating_add(1)),",
            "Fate::Agrees => (symbol, disagreements, trusts, learns, run),",
        ),
        m(
            "follow: the run is kept",
            NOISE,
            "Fate::Follows => (symbol, disagreements + 1, trusts, learns, 0),",
            "Fate::Follows => (symbol, disagreements + 1, trusts, learns, run),",
        ),
        m(
            "learn: the run is kept",
            NOISE,
            "Fate::Learns => (symbol, disagreements + 1, trusts, learns + 1, 0),",
            "Fate::Learns => (symbol, disagreements + 1, trusts, learns + 1, run),",
        ),
        m(
            "learn: not entered in the record",
            NOISE,
            "Fate::Learns => (symbol, disagreements + 1, trusts, learns + 1, 0),",
            "Fate::Learns => (symbol, disagreements + 1, trusts, learns, 0),",
        ),
        m(
            "trust: the run starts again",
            NOISE,
            "Fate::Trusts(guess) => (guess, disagreements + 1, trusts + 1, learns, run.saturating_add(1)),",
            "Fate::Trusts(guess) => (guess, disagreements + 1, trusts + 1, learns, 0),",
        ),
        m(
            "trust: the symbol is believed all the same",
            NOISE,
            "Fate::Trusts(guess) => (guess, disagreements + 1, trusts + 1, learns, run.saturating_add(1)),",
            "Fate::Trusts(_) => (symbol, disagreements + 1, trusts + 1, learns, run.saturating_add(1)),",
        ),
        m(
            "trust: not counted as a disagreement",
            NOISE,
            "Fate::Trusts(guess) => (guess, disagreements + 1, trusts + 1, learns, run.saturating_add(1)),",
            "Fate::Trusts(guess) => (guess, disagreements, trusts + 1, learns, run.saturating_add(1)),",
        ),
        m(
            "vote: between equal masses, the later hypothesis",
            NOISE,
            "mass > *most || (mass == *most && first < *earliest)",
            "mass > *most || (mass == *most && first > *earliest)",
        ),
        m(
            "vote: the smallest mass wins",
            NOISE,
            "mass > *most || (mass == *most && first < *earliest)",
            "mass < *most || (mass == *most && first < *earliest)",
        ),
        m(
            "vote: one hypothesis, one vote",
            NOISE,
            ".filter_map(|(rank, h)| h.guess.map(|g| (g, i128::from(h.cost), rank)))",
            ".filter_map(|(rank, h)| h.guess.map(|g| (g, 0, rank)))",
        ),
        m(
            "vote: the guess of the first hypothesis",
            NOISE,
            "        self.winner = self.tally();\n",
            "        self.winner = self.hypotheses[0].guess;\n",
        ),
        m(
            "mistakes: those of the first hypothesis",
            NOISE,
            "self.own_mistakes += u64::from(self.winner != Some(symbol));",
            "self.own_mistakes += u64::from(self.hypotheses[0].guess != Some(symbol));",
        ),
        m(
            "bits: rounded down",
            NOISE,
            "let (square, shift) = (count * count, 2 * e + 1);",
            "let (square, shift) = (count * count, 2 * e + 2);",
        ),
        m(
            "bits: the cap is one too high",
            NOISE,
            "    (0..cap).find(|&e| !above(e)).unwrap_or(cap)\n",
            "    (0..=cap).find(|&e| !above(e)).unwrap_or(cap + 1)\n",
        ),
        m(
            "bits: the two choices exchanged",
            NOISE,
            "(rounded_log2(total, trusts + 1, cap), rounded_log2(total, learns + 1, cap))",
            "(rounded_log2(total, learns + 1, cap), rounded_log2(total, trusts + 1, cap))",
        ),
        m(
            "bits: the rule of succession without its two",
            NOISE,
            "    let total = trusts + learns + 2;\n    (rounded_log2(",
            "    let total = trusts + learns + 1;\n    (rounded_log2(",
        ),
        m(
            "a cap of one bit is accepted",
            NOISE,
            "assert!((2..=60).contains(&cap),",
            "assert!((1..=60).contains(&cap),",
        ),
        m(
            "with_width: the width is not passed on",
            NOISE,
            "Self::with_parameters(base, width, DEFAULT_PENALTY_BITS, DEFAULT_PATIENCE, DEFAULT_CAP)",
            "Self::with_parameters(base, DEFAULT_WIDTH, DEFAULT_PENALTY_BITS, DEFAULT_PATIENCE, DEFAULT_CAP)",
        ),
        m(
            "beliefs: settled one round late",
            NOISE,
            "                settled: h.run >= self.patience,",
            "                settled: h.run > self.patience,",
        ),
        m(
            "best: the largest cost",
            NOISE,
            "        self.hypotheses[0].cost\n",
            "        self.hypotheses[self.hypotheses.len() - 1].cost\n",
        ),
        m(
            "raw: the first hypothesis",
            NOISE,
            "self.beliefs().into_iter().find(Belief::is_raw).expect(",
            "self.beliefs().into_iter().next().expect(",
        ),
        m(
            "the rate: without the five quarters",
            NOISE,
            "let beta = 1.25 * 0.5f64.powi(penalty_bits as i32);",
            "let beta = 0.5f64.powi(penalty_bits as i32);",
        ),
        m(
            "the bound of the base: without the two bits",
            NOISE,
            "cost_bound(penalty_bits, u64::from(penalty_bits) * mistakes + 2)",
            "cost_bound(penalty_bits, u64::from(penalty_bits) * mistakes)",
        ),
        m(
            "the bound for noise: one bit for a choice",
            NOISE,
            "((f64::from(penalty_bits) + 1.5) * d + (d + 1.0).log2()) / rate(penalty_bits)",
            "((f64::from(penalty_bits) + 1.0) * d + (d + 1.0).log2()) / rate(penalty_bits)",
        ),
        m(
            "noise: the symbol may stay",
            SEQ,
            "(c + 1 + rng.below(u64::from(sigma) - 1) as Symbol) % sigma",
            "(c + rng.below(u64::from(sigma)) as Symbol) % sigma",
        ),
        m(
            "noise: the rate is read as its complement",
            SEQ,
            "if rng.next_u64() >> 11 < threshold {",
            "if rng.next_u64() >> 11 >= threshold {",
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
    let limit = if full { TIMEOUT_FULL } else { TIMEOUT_QUICK };
    let suite = |file: &str| -> &'static [&'static str] { if full { &[] } else { quick_suite(file) } };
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

    let only = std::env::args().skip_while(|a| a != "--only").nth(1);
    let mutants: Vec<Mutant> = mutants()
        .into_iter()
        .filter(|m| only.as_deref().is_none_or(|o| m.file.contains(o) || m.name.contains(o)))
        .collect();

    // The unmodified crate has to pass every suite that will be used.
    let mut suites: Vec<&'static [&'static str]> = mutants.iter().map(|m| suite(m.file)).collect();
    suites.sort_unstable();
    suites.dedup();
    for args in suites {
        let started = Instant::now();
        match run_tests(&work, args, limit)? {
            Outcome::Passed => {
                println!("unmodified crate: `cargo test {}` passes ({:.0?})", args.join(" "), started.elapsed())
            }
            _ => {
                eprintln!("the unmodified crate does not pass `cargo test {}`; nothing to measure", args.join(" "));
                std::process::exit(2);
            }
        }
    }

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
        let outcome = run_tests(&work, suite(mutant.file), limit)?;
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
