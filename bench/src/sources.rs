// This file ports to Rust parts of `data/ctw_data_generator.py` and `data/utms.py` of
// https://github.com/google-deepmind/neural_networks_solomonoff_induction, at commit
// d938e6343e7780f086df63772dbfcff262a73e4a. Both files carry this notice:
//
//     Copyright 2024 DeepMind Technologies Limited
//
//     Licensed under the Apache License, Version 2.0 (the "License");
//     you may not use this file except in compliance with the License.
//     You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
//     Unless required by applicable law or agreed to in writing, software
//     distributed under the License is distributed on an "AS IS" BASIS,
//     WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//     See the License for the specific language governing permissions and
//     limitations under the License.
//
// `ContextTree`, `voms` and `emit` follow the first file; `INSTRUCTIONS`, `Status`, `Run`,
// `brainphoque`, `random_run` and `utm` the second. They were changed: they are written in Rust
// and draw their random numbers from `strpred::rng::SplitMix64`; `ContextTree` can also match its
// leaves against the suffixes of the history, as the paper describes; and `brainphoque` draws the
// program while it runs it, without the input instruction.
//
// Because of these ports, this file is distributed under the Apache License, Version 2.0 only,
// and not under the other licences that the rest of the repository may be used under. The
// licence is in LICENSE-APACHE, at the root of the repository.

//! Random sources of sequences, for the comparison with neural sequence
//! models in the design of Grau-Moya et al., "Learning Universal
//! Predictors" (ICML 2024). See NEURAL.md.
//!
//! Two of the sources are that paper's own, ported from the code its
//! authors released (`bench/neural/check.sh` compares the ports with it):
//!
//! * `voms`: binary variable-order Markov sources, with a context tree
//!   drawn from the prior of Context Tree Weighting;
//! * `utm17`, `utm2`: the outputs of random programs on BrainPhoque, the
//!   paper's universal machine, over an alphabet of 17 or 2 symbols.
//!
//! The others are the classes of sequences that the predictors of the crate
//! are made for, each with a random member: `periodic`, `automatic`,
//! `sturmian`, `morphic`, `zipline`, `lfsr`, and `classes`, which picks one
//! of the six at random.
//!
//! Sequence number `i` of a source with a given seed is a function of the
//! seed and of `i` alone; asking for more symbols extends it (for the
//! outputs of programs: as long as the step limit is the same).

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, ErrorKind, Write};

use strpred::rng::SplitMix64;
use strpred::seq::{self, LayeredZlp};
use strpred::{Symbol, lz77};

/// The largest depth of a context tree, as in the paper.
pub const VOMS_DEPTH: u32 = 24;

/// The number of memory cells of the universal machine, as in the paper.
pub const UTM_MEMORY: usize = 200;

/// Up to where the sequences of the classes are defined.
pub const HORIZON: u64 = 1 << 20;

/// The byte that fills a sequence that ended early, in a stream of
/// training data.
pub const PADDING: u8 = 255;

/// A source of sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A variable-order Markov source. `as_released`: with the context tree
    /// read as the released code reads it (see [`ContextTree`]).
    Voms {
        as_released: bool,
    },
    /// The output of a random program, over an alphabet of this size.
    Utm {
        alphabet: u32,
    },
    Periodic,
    Automatic,
    Sturmian,
    Morphic,
    Zipline,
    Lfsr,
    /// One of the six classes above, each with probability 1/6.
    Classes,
}

/// The classes that `classes` draws from.
pub const CLASSES: [Source; 6] =
    [Source::Periodic, Source::Automatic, Source::Sturmian, Source::Morphic, Source::Zipline, Source::Lfsr];

impl Source {
    /// The source with this name.
    pub fn parse(name: &str) -> Option<Source> {
        Some(match name {
            "voms" => Source::Voms { as_released: true },
            "voms-text" => Source::Voms { as_released: false },
            "utm17" => Source::Utm { alphabet: 17 },
            "utm2" => Source::Utm { alphabet: 2 },
            "periodic" => Source::Periodic,
            "automatic" => Source::Automatic,
            "sturmian" => Source::Sturmian,
            "morphic" => Source::Morphic,
            "zipline" => Source::Zipline,
            "lfsr" => Source::Lfsr,
            "classes" => Source::Classes,
            _ => return None,
        })
    }

    /// The names that [`Source::parse`] knows.
    pub const NAMES: &'static str =
        "voms | voms-text | utm17 | utm2 | periodic | automatic | sturmian | morphic | zipline | lfsr | classes";

    /// The size of the alphabet.
    pub fn alphabet(self) -> u32 {
        match self {
            Source::Utm { alphabet } => alphabet,
            _ => 2,
        }
    }
}

/// One sequence of a source, with what is known about it.
#[derive(Debug, Clone)]
pub struct Sample {
    /// What kind of sequence this is.
    pub family: &'static str,
    /// A measure of how complicated it is, within its family: the period,
    /// the number of states or letters, the order of the recurrence, the
    /// width of the program, the depth of the context tree, the length of
    /// the shortened program.
    pub knob: u64,
    /// The rest of its parameters, for the record.
    pub detail: String,
    /// The symbols. The output of a program may be shorter than asked.
    pub x: Vec<Symbol>,
    /// For a stochastic source: the probability that the source gave to the
    /// symbol 1 at every step, given the symbols before.
    pub theta: Option<Vec<f64>>,
}

/// The generator of sequence number `index` of a stream.
fn sequence_rng(seed: u64, index: u64) -> SplitMix64 {
    // The output function of SplitMix64 is a bijection that mixes well:
    // different (seed, index) give unrelated streams.
    let mut mixer = SplitMix64::new(seed.wrapping_mul(0xD6E8_FEB8_6659_FD93) ^ index);
    let state = mixer.next_u64() ^ seed.rotate_left(32);
    SplitMix64::new(state)
}

/// A number in `[0, 1)`, uniform over the multiples of `2^-53`.
fn unit(rng: &mut SplitMix64) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// A draw from Beta(1/2, 1/2), the arcsine law: `sin^2(pi U / 2)`.
fn arcsine(rng: &mut SplitMix64) -> f64 {
    (std::f64::consts::FRAC_PI_2 * unit(rng)).sin().powi(2)
}

/// Sequence number `index` of the stream of `source` with this seed: its
/// first `n` symbols.
pub fn sample(source: Source, seed: u64, index: u64, n: usize) -> Sample {
    let mut rng = sequence_rng(seed, index);
    let source = if source == Source::Classes { CLASSES[rng.below(6) as usize] } else { source };
    match source {
        Source::Voms { as_released } => voms(as_released, &mut rng, n),
        Source::Utm { alphabet } => utm(alphabet, &mut rng, n),
        Source::Periodic => periodic(&mut rng, n),
        Source::Automatic => automatic(&mut rng, n),
        Source::Sturmian => sturmian(&mut rng, n),
        Source::Morphic => morphic(&mut rng, n),
        Source::Zipline => zipline(&mut rng, n),
        Source::Lfsr => lfsr(&mut rng, n),
        Source::Classes => unreachable!("replaced by one of the classes"),
    }
}

// ---------------------------------------------------------------------------
// Variable-order Markov sources
// ---------------------------------------------------------------------------

/// A context tree with a probability of the symbol 1 at every leaf, drawn
/// as the paper's generator draws it: a node splits in two with probability
/// 1/2 until the largest depth, and every leaf gets a Beta(1/2, 1/2)
/// probability.
///
/// The paper describes the tree of Context Tree Weighting: the root splits
/// on the last symbol, its children on the one before, and so on, so that
/// the leaves are the contexts -- a complete set of suffixes, exactly one
/// of which ends every history. That is this tree with `as_released` false,
/// and for it Context Tree Weighting is the Bayes mixture.
///
/// The released code (`ctw_data_generator.py`) builds the same tree but
/// names a leaf by the bits of its path from the root, first split first,
/// and then looks for the shortest *suffix* of the history that is such a
/// name: the first split is matched with the oldest symbol of the suffix,
/// not with the last one. The names are a complete set of prefixes, not of
/// suffixes: some histories end with several of them (the shortest wins)
/// and some with none, and those get the probability that was drawn for
/// the root before the tree was grown. The result is still a Markov source
/// of order at most the depth, with a different law. That is this tree
/// with `as_released` true.
#[derive(Debug, Clone)]
pub struct ContextTree {
    max_depth: u32,
    as_released: bool,
    /// The probability of a 1 for the histories that no leaf matches.
    root: f64,
    /// `(length, bits)` of a leaf, the bits being those of the suffix of
    /// the history that it matches, last symbol in bit 0.
    leaves: HashMap<(u32, u32), f64>,
}

impl ContextTree {
    /// A random tree.
    pub fn random(max_depth: u32, as_released: bool, rng: &mut SplitMix64) -> Self {
        assert!(max_depth <= 31);
        // The released code draws a probability for the root first, and
        // replaces it if the root turns out to be a leaf.
        let root = arcsine(rng);
        let mut tree = ContextTree { max_depth, as_released, root, leaves: HashMap::new() };
        tree.grow(0, 0, rng);
        tree
    }

    /// The bits that match the child `bit` of the node `bits` of this level.
    fn child(&self, level: u32, bits: u32, bit: u32) -> u32 {
        if self.as_released { (bits << 1) | bit } else { bits | (bit << level) }
    }

    fn grow(&mut self, level: u32, bits: u32, rng: &mut SplitMix64) {
        // As in the released code, the coin is tossed at the largest depth
        // too, where it decides nothing.
        let split = unit(rng) < 0.5;
        if split && level < self.max_depth {
            for bit in 0..2 {
                self.grow(level + 1, self.child(level, bits, bit), rng);
            }
        } else {
            let theta = arcsine(rng);
            if level == 0 {
                self.root = theta;
            } else {
                self.leaves.insert((level, bits), theta);
            }
        }
    }

    /// The tree with these leaves, each named by its path from the root,
    /// and this probability for the root.
    #[cfg(test)]
    pub fn from_paths(max_depth: u32, as_released: bool, root: f64, paths: &[(&str, f64)]) -> Self {
        let mut tree = ContextTree { max_depth, as_released, root, leaves: HashMap::new() };
        for &(path, theta) in paths {
            let mut bits = 0;
            for (level, c) in path.bytes().enumerate() {
                bits = tree.child(level as u32, bits, u32::from(c - b'0'));
            }
            tree.leaves.insert((path.len() as u32, bits), theta);
        }
        tree
    }

    /// The leaves by their paths from the root, as the released code names
    /// them, with their probabilities; the root, under the empty name,
    /// comes first.
    pub fn paths(&self) -> Vec<(String, f64)> {
        let mut out: Vec<(String, f64)> = self
            .leaves
            .iter()
            .map(|(&(len, bits), &theta)| {
                let path = (0..len)
                    .map(|level| {
                        let at = if self.as_released { len - 1 - level } else { level };
                        if (bits >> at) & 1 == 1 { '1' } else { '0' }
                    })
                    .collect();
                (path, theta)
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out.insert(0, (String::new(), self.root));
        out
    }

    /// The number of leaves.
    pub fn leaves(&self) -> usize {
        self.leaves.len().max(1)
    }

    /// The depth of the deepest leaf.
    pub fn depth(&self) -> u32 {
        self.leaves.keys().map(|&(len, _)| len).max().unwrap_or(0)
    }

    /// The probability of a 1 after a history whose last symbols are the
    /// bits of `recent`, the last one in bit 0 (zeros before the first
    /// symbol, as in the released code), and the length of the context
    /// that decided.
    pub fn theta(&self, recent: u32) -> (f64, u32) {
        for len in 1..=self.max_depth {
            if let Some(&theta) = self.leaves.get(&(len, recent & ((1u32 << len) - 1))) {
                return (theta, len);
            }
        }
        (self.root, 0)
    }
}

fn voms(as_released: bool, rng: &mut SplitMix64, n: usize) -> Sample {
    let tree = ContextTree::random(VOMS_DEPTH, as_released, rng);
    emit(&tree, rng, n)
}

/// The first `n` symbols of a source with this context tree.
fn emit(tree: &ContextTree, rng: &mut SplitMix64, n: usize) -> Sample {
    let mask = (1u32 << VOMS_DEPTH) - 1;
    let mut recent = 0u32;
    let mut x = Vec::with_capacity(n);
    let mut thetas = Vec::with_capacity(n);
    for _ in 0..n {
        let (theta, _) = tree.theta(recent);
        // As in the released code: a 1 when the uniform draw exceeds 1 - theta.
        let bit = Symbol::from(unit(rng) > 1.0 - theta);
        x.push(bit);
        thetas.push(theta);
        recent = ((recent << 1) | bit) & mask;
    }
    Sample {
        family: "voms",
        knob: u64::from(tree.depth()),
        detail: format!("leaves {}", tree.leaves()),
        x,
        theta: Some(thetas),
    }
}

// ---------------------------------------------------------------------------
// The outputs of random programs
// ---------------------------------------------------------------------------

/// The instructions that a program is drawn from, in the order of the
/// released code. An opening bracket met when the datum is zero is written
/// `{`.
pub const INSTRUCTIONS: [u8; 7] = *b"+-><[].";

/// Why a run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Timeout,
    OutputLimit,
}

/// A run of BrainPhoque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub status: Status,
    /// The symbols that the program printed.
    pub output: Vec<Symbol>,
    /// The instructions that were evaluated, in the order they were drawn.
    pub program: Vec<u8>,
    /// The same program without what did not contribute to the output: the
    /// paper's bound on the loss of Solomonoff induction is `log 7` times
    /// its length.
    pub short: Vec<u8>,
    pub steps: u64,
}

/// Runs BrainPhoque (Grau-Moya et al., Appendix E) on a program whose
/// instructions are drawn by `next` as they are needed: a port of
/// `BrainPhoqueUTM.run_program` of the released code (`utms.py`) for the
/// case where the program is sampled while it is evaluated, without the
/// input instruction that the paper does not use.
///
/// The machine has `memory` cells holding numbers modulo `alphabet`, all
/// zero at first. `+` and `-` change the current cell, `<` and `>` move
/// along the cells (the ends are joined), `.` prints the current cell and
/// the brackets loop while it is not zero. New instructions are only ever
/// appended: the body of a loop that is skipped when it is first met (`{`)
/// is written later, at the end of the program, if it is ever entered.
pub fn brainphoque(
    mut next: impl FnMut() -> u8,
    alphabet: u32,
    memory: usize,
    max_steps: u64,
    max_output: usize,
) -> Run {
    const NONE: usize = usize::MAX;
    let mut cells = vec![0u32; memory];
    let mut cell = 0usize;
    let mut program: Vec<u8> = Vec::new();
    // Where the brackets jump to, by position in the program.
    let mut jumps: Vec<usize> = Vec::new();
    let mut unmatched: Vec<usize> = Vec::new();
    let mut output: Vec<Symbol> = Vec::new();
    let mut at = 0usize;
    let mut steps = 0u64;
    // The first instruction drawn after the last one that printed.
    let mut first_after_print = 0usize;
    let status = loop {
        let datum = cells[cell];
        let fresh = at == program.len();
        if fresh {
            let mut instruction = next();
            if instruction == b'[' && datum == 0 {
                instruction = b'{';
            }
            program.push(instruction);
            jumps.push(NONE);
        }
        // Where to go after this instruction.
        let mut then = at + 1;
        match program[at] {
            b'+' => cells[cell] = (datum + 1) % alphabet,
            b'-' => cells[cell] = (datum + alphabet - 1) % alphabet,
            b'.' => {
                output.push(datum);
                first_after_print = program.len();
            }
            b'<' => cell = (cell + memory - 1) % memory,
            b'>' => cell = (cell + 1) % memory,
            b'[' => {
                if fresh {
                    // The datum is not zero: the body follows.
                    unmatched.push(at);
                } else if datum == 0 {
                    if jumps[at] == NONE {
                        // The loop is over and what comes after it was
                        // never written: it goes at the end.
                        jumps[at] = program.len() - 1;
                    }
                    then = jumps[at] + 1;
                }
            }
            b'{' => {
                // When fresh, the datum is zero: what follows is what comes
                // after the loop.
                if !fresh && datum != 0 {
                    if jumps[at] == NONE {
                        // The body was never written: it goes at the end.
                        jumps[at] = program.len() - 1;
                        unmatched.push(at);
                    }
                    then = jumps[at] + 1;
                }
            }
            b']' => {
                if fresh {
                    match unmatched.pop() {
                        Some(open) => {
                            jumps[at] = open;
                            then = open;
                        }
                        // Nothing to close: skipped.
                        None => jumps[at] = at,
                    }
                } else {
                    then = jumps[at];
                }
            }
            other => panic!("{} is not an instruction", char::from(other)),
        }
        at = then;
        steps += 1;
        if steps == max_steps {
            break Status::Timeout;
        }
        if output.len() >= max_output {
            break Status::OutputLimit;
        }
    };
    // The shortened program: without the instructions first evaluated after
    // the last print, the brackets that do nothing and the pairs that
    // cancel.
    let mut short: Vec<u8> = Vec::new();
    for (i, &instruction) in program.iter().enumerate() {
        if i == first_after_print {
            break;
        }
        let dropped = match instruction {
            b'[' => unmatched.contains(&i),
            b'{' => jumps[i] == NONE,
            b']' => jumps[i] == i,
            _ => false,
        };
        if dropped {
            continue;
        }
        let cancels = match instruction {
            b'+' => b'-',
            b'-' => b'+',
            b'<' => b'>',
            b'>' => b'<',
            _ => 0,
        };
        if short.last() == Some(&cancels) {
            short.pop();
        } else {
            short.push(instruction);
        }
    }
    Run { status, output, program, short, steps }
}

/// The number of steps a program gets to print `n` symbols: 1000 for 256,
/// as in the paper, and in proportion for other lengths.
pub fn utm_steps(n: usize) -> u64 {
    (1000 * n as u64).div_ceil(256)
}

/// The run of a random program that may print `n` symbols.
fn random_run(alphabet: u32, rng: &mut SplitMix64, n: usize) -> Run {
    brainphoque(|| INSTRUCTIONS[rng.below(7) as usize], alphabet, UTM_MEMORY, utm_steps(n), n)
}

fn utm(alphabet: u32, rng: &mut SplitMix64, n: usize) -> Sample {
    let run = random_run(alphabet, rng, n);
    Sample {
        family: "utm",
        knob: run.short.len() as u64,
        detail: format!(
            "{} steps {} program {}",
            if run.status == Status::Timeout { "timeout" } else { "full" },
            run.steps,
            run.program.len()
        ),
        x: run.output,
        theta: None,
    }
}

// ---------------------------------------------------------------------------
// The classes of the stringological predictors
// ---------------------------------------------------------------------------

fn bits(rng: &mut SplitMix64, n: usize) -> Vec<Symbol> {
    (0..n).map(|_| rng.below(2) as Symbol).collect()
}

/// A random pattern of period 1 to 64, repeated.
fn periodic(rng: &mut SplitMix64, n: usize) -> Sample {
    let period = 1 + rng.below(64) as usize;
    let pattern = bits(rng, period);
    Sample {
        family: "periodic",
        knob: period as u64,
        detail: String::new(),
        x: seq::periodic(&pattern, n),
        theta: None,
    }
}

/// The fixed point of the morphism `images`, which is prolongable on 0,
/// read through a random map from its letters to bits.
fn coded_fixed_point(images: &[Vec<Symbol>], rng: &mut SplitMix64, n: usize) -> Vec<Symbol> {
    let coding = bits(rng, images.len());
    let images: Vec<&[Symbol]> = images.iter().map(Vec::as_slice).collect();
    seq::code(&seq::fixed_point(&images, 0, n), &coding)
}

/// A random automatic sequence: the fixed point of a random `k`-uniform
/// morphism over 2 to 16 letters, `k` being 2 or 3, read through a random
/// map from the letters to bits. In other words, a random automaton with
/// that many states reads the digits of the position in base `k`, most
/// significant first, and its state decides the bit.
fn automatic(rng: &mut SplitMix64, n: usize) -> Sample {
    let k = 2 + rng.below(2) as usize;
    let letters = 2 + rng.below(15);
    let mut images: Vec<Vec<Symbol>> =
        (0..letters).map(|_| (0..k).map(|_| rng.below(letters) as Symbol).collect()).collect();
    images[0][0] = 0;
    Sample {
        family: "automatic",
        knob: letters,
        detail: format!("base {k}"),
        x: coded_fixed_point(&images, rng, n),
        theta: None,
    }
}

/// The symbol at `t` of the mechanical word of slope `slope / 2^64` and
/// intercept `intercept / 2^64`:
/// `floor((t + 1) slope + intercept) - floor(t slope + intercept)`.
pub fn mechanical(slope: u64, intercept: u64, t: u64) -> Symbol {
    let at = |t: u64| (u128::from(t) * u128::from(slope) + u128::from(intercept)) >> 64;
    (at(t + 1) - at(t)) as Symbol
}

/// A Sturmian word of uniformly random slope and intercept. (The slope is
/// a multiple of `2^-64`, so the word is periodic in the end, with a period
/// that is out of reach.)
fn sturmian(rng: &mut SplitMix64, n: usize) -> Sample {
    let slope = rng.next_u64();
    let intercept = rng.next_u64();
    // The longest run of the more frequent symbol is about this long.
    let rare = slope.min(slope.wrapping_neg()).max(1);
    let runs = (u64::MAX / rare).min(HORIZON);
    Sample {
        family: "sturmian",
        knob: runs,
        detail: format!("slope {:.6}", slope as f64 / 2f64.powi(64)),
        x: (0..n as u64).map(|t| mechanical(slope, intercept, t)).collect(),
        theta: None,
    }
}

/// A random morphic sequence: the fixed point of a random morphism over 2
/// to 8 letters whose images have 1 to 3 letters, read through a random map
/// from the letters to bits.
fn morphic(rng: &mut SplitMix64, n: usize) -> Sample {
    let letters = 2 + rng.below(7);
    let mut images: Vec<Vec<Symbol>> = (0..letters)
        .map(|a| {
            // The image of the first letter starts with it and goes on.
            let len = if a == 0 { 2 + rng.below(2) } else { 1 + rng.below(3) };
            (0..len).map(|_| rng.below(letters) as Symbol).collect()
        })
        .collect();
    images[0][0] = 0;
    Sample {
        family: "morphic",
        knob: letters,
        detail: String::new(),
        x: coded_fixed_point(&images, rng, n),
        theta: None,
    }
}

/// The value of a random layered zipline program of width 2 to 8 whose
/// arities are 2 and 3 in a random order: a mixed-radix sequence.
fn zipline(rng: &mut SplitMix64, n: usize) -> Sample {
    let width = 2 + rng.below(7) as u32;
    let mut arities = Vec::new();
    let mut length = 1u64;
    while length < HORIZON {
        let arity = 2 + rng.below(2);
        arities.push(arity);
        length *= arity;
    }
    let program = LayeredZlp::random_stable(&arities, width, 2, rng);
    Sample {
        family: "zipline",
        knob: u64::from(width),
        detail: format!("arities {}", arities.iter().map(u64::to_string).collect::<String>()),
        x: (0..n as u64).map(|t| program.at(t)).collect(),
        theta: None,
    }
}

/// The output of a random linear feedback shift register over two elements,
/// of order 2 to 16: `s(t) = a_1 s(t-1) + ... + a_L s(t-L)` with `a_L = 1`,
/// started from a random state that is not zero.
fn lfsr(rng: &mut SplitMix64, n: usize) -> Sample {
    let order = 2 + rng.below(15) as usize;
    let mut coefficients = bits(rng, order);
    coefficients[order - 1] = 1;
    let initial = loop {
        let state = bits(rng, order);
        if state.contains(&1) {
            break state;
        }
    };
    Sample {
        family: "lfsr",
        knob: order as u64,
        detail: String::new(),
        x: seq::linear_recurrence(&coefficients, &initial, 2, n),
        theta: None,
    }
}

// ---------------------------------------------------------------------------
// Streams of training data and test sets
// ---------------------------------------------------------------------------

/// Writes the sequences `0 .. count` of a stream (all of them, without end,
/// if `count` is 0) as bytes, `length` per sequence, one symbol per byte; a
/// sequence that ended early is filled with [`PADDING`]. Stops quietly when
/// the reader goes away.
pub fn write_stream(source: Source, seed: u64, count: u64, length: usize, out: &mut impl Write) {
    let mut index = 0;
    let mut row = vec![0u8; length];
    while count == 0 || index < count {
        let sample = sample(source, seed, index, length);
        row.fill(PADDING);
        for (byte, &c) in row.iter_mut().zip(&sample.x) {
            *byte = c as u8;
        }
        match out.write_all(&row) {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::BrokenPipe => return,
            Err(e) => panic!("the output: {e}"),
        }
        index += 1;
    }
    match out.flush() {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::BrokenPipe => {}
        Err(e) => panic!("the output: {e}"),
    }
}

/// Writes the sequences `0 .. count` of a stream as a test set:
///
/// ```text
/// PREFIX.seq     SIGMA N s_0 ... s_{N-1}, a line per sequence (the format of `versus`)
/// PREFIX.meta    family, knob, N, z, detail: a line per sequence, tab-separated, after a header
/// PREFIX.theta   for a stochastic source: the probability of a 1 at every step, 32-bit floats
/// ```
///
/// `z` is the number of phrases of the LZ77 factorization of the sequence.
pub fn write_test_set(source: Source, seed: u64, count: u64, length: usize, prefix: &str) {
    let create = |extension: &str| {
        let path = format!("{prefix}.{extension}");
        BufWriter::new(File::create(&path).unwrap_or_else(|e| panic!("{path}: {e}")))
    };
    let mut sequences = create("seq");
    let mut meta = create("meta");
    let mut thetas: Option<BufWriter<File>> = None;
    writeln!(meta, "# family\tknob\tn\tz\tdetail").expect("the output");
    for index in 0..count {
        let sample = sample(source, seed, index, length);
        let mut line = format!("{} {}", source.alphabet(), sample.x.len());
        for c in &sample.x {
            line.push(' ');
            line.push_str(&c.to_string());
        }
        writeln!(sequences, "{line}").expect("the output");
        let z = if sample.x.is_empty() { 0 } else { lz77::complexity(&sample.x) };
        writeln!(meta, "{}\t{}\t{}\t{z}\t{}", sample.family, sample.knob, sample.x.len(), sample.detail)
            .expect("the output");
        if let Some(theta) = &sample.theta {
            let out = thetas.get_or_insert_with(|| create("theta"));
            for &p in theta {
                out.write_all(&(p as f32).to_le_bytes()).expect("the output");
            }
        }
    }
    for out in [Some(sequences), Some(meta), thetas].into_iter().flatten() {
        out.into_inner().map_err(|e| e.into_error()).and_then(|file| file.sync_all()).expect("the output");
    }
}

/// One sequence of the paper's sources with what made it, for the
/// comparison with the released code (`bench/drivers/python/check_sources.py`):
///
/// ```text
/// utm ALPHABET MEMORY STEPS LIMIT | the program as evaluated | shortened | status | the output
/// voms DEPTH released|text | PATH:THETA ... (the root first, with no path) | the symbols | the probabilities
/// ```
pub fn trace(source: Source, seed: u64, index: u64, n: usize) -> String {
    let mut rng = sequence_rng(seed, index);
    let join = |x: &[Symbol]| x.iter().map(Symbol::to_string).collect::<Vec<_>>().join(" ");
    match source {
        Source::Utm { alphabet } => {
            let run = random_run(alphabet, &mut rng, n);
            format!(
                "utm {alphabet} {UTM_MEMORY} {} {n} | {} | {} | {} | {}",
                utm_steps(n),
                String::from_utf8_lossy(&run.program),
                String::from_utf8_lossy(&run.short),
                if run.status == Status::Timeout { "TIMEOUT" } else { "OUTPUT_LIMIT" },
                join(&run.output)
            )
        }
        Source::Voms { as_released } => {
            let tree = ContextTree::random(VOMS_DEPTH, as_released, &mut rng);
            let sample = emit(&tree, &mut rng, n);
            format!(
                "voms {VOMS_DEPTH} {} | {} | {} | {}",
                if as_released { "released" } else { "text" },
                tree.paths().iter().map(|(path, theta)| format!("{path}:{theta:?}")).collect::<Vec<_>>().join(" "),
                join(&sample.x),
                sample.theta.expect("probabilities").iter().map(|p| format!("{p:?}")).collect::<Vec<_>>().join(" ")
            )
        }
        _ => panic!("only the sources of the paper have a trace"),
    }
}

/// `sample [--test PREFIX | --trace] SOURCE SEED COUNT LENGTH`.
pub fn command(args: &[String]) {
    if args.first().is_some_and(|a| a == "--trace") {
        let parsed = match &args[1..] {
            [source, seed, count, length] => {
                Source::parse(source).zip(seed.parse().ok()).zip(count.parse::<u64>().ok()).zip(length.parse().ok())
            }
            _ => None,
        };
        let (((source, seed), count), length) = parsed.expect("sample --trace SOURCE SEED COUNT LENGTH");
        let out = std::io::stdout();
        let mut out = BufWriter::new(out.lock());
        for index in 0..count {
            writeln!(out, "{}", trace(source, seed, index, length)).expect("the output");
        }
        return;
    }
    let (test, rest) = match args.first().map(String::as_str) {
        Some("--test") if args.len() >= 2 => (Some(args[1].as_str()), &args[2..]),
        _ => (None, args),
    };
    let parsed = match rest {
        [source, seed, count, length] => {
            Source::parse(source).zip(seed.parse().ok()).zip(count.parse().ok()).zip(length.parse().ok())
        }
        _ => None,
    };
    let Some((((source, seed), count), length)) = parsed else {
        eprintln!("usage: strpred-bench sample [--test PREFIX] SOURCE SEED COUNT LENGTH");
        eprintln!("a source: {}", Source::NAMES);
        std::process::exit(2);
    };
    match test {
        Some(prefix) => write_test_set(source, seed, count, length, prefix),
        None => {
            let out = std::io::stdout();
            write_stream(source, seed, count, length, &mut BufWriter::with_capacity(1 << 16, out.lock()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strpred::Predictor;
    use strpred::bm::BerlekampMassey;
    use strpred::seq::Sturmian;

    /// BrainPhoque on a written program, followed by `rest` forever.
    fn run(program: &str, rest: u8, alphabet: u32, max_steps: u64, max_output: usize) -> Run {
        let mut instructions = program.bytes();
        brainphoque(|| instructions.next().unwrap_or(rest), alphabet, 10, max_steps, max_output)
    }

    #[test]
    fn a_loop_that_counts() {
        // Print and increment until the cell is back at zero, then print
        // zeros: 1, 2, ..., 16, 0, 0, ...
        let out = run("+[.+]", b'.', 17, 1000, 20);
        assert_eq!(out.status, Status::OutputLimit);
        let expected: Vec<Symbol> = (1..=16).chain([0, 0, 0, 0]).collect();
        assert_eq!(out.output, expected);
        assert_eq!(out.program, b"+[.+]....");
        // Everything took part in the output.
        assert_eq!(out.short, b"+[.+]....");
        // 1 step for +, 16 rounds of [ . + ] and a 17th visit of [, 4 prints.
        assert_eq!(out.steps, 1 + 16 * 4 + 1 + 4);
    }

    #[test]
    fn a_program_is_shortened_to_what_printed() {
        // An opening bracket on a zero cell is written {, and what follows
        // is what comes after the loop; a closing bracket with nothing to
        // close is skipped. Neither is kept, and neither is what was drawn
        // after the last print.
        let out = run("[+].<<", b'>', 17, 12, 100);
        assert_eq!(out.status, Status::Timeout);
        assert_eq!(out.output, [1]);
        assert_eq!(&out.program[..6], b"{+].<<");
        assert_eq!(out.short, b"+.");
        assert_eq!(out.steps, 12);
        // Pairs that cancel go, also when removing one brings two others
        // together.
        let out = run("+<+->-.", b'>', 17, 9, 100);
        assert_eq!(out.output, [0]);
        assert_eq!(out.short, b".");
        // Without a print, nothing is left.
        assert_eq!(run("+-+[>]", b'+', 17, 50, 100).short, b"");
    }

    #[test]
    fn the_body_of_a_skipped_loop_is_written_when_it_is_entered() {
        // + [ > { < - ]: the inner bracket is met on a zero cell.  The
        // closing bracket closes the outer loop. The outer loop runs once.
        let out = run("+[>[<-]", b'.', 5, 100, 3);
        assert_eq!(&out.program[..7], b"+[>{<-]");
        assert_eq!(out.output, [0, 0, 0]);
        // A loop whose body moves between two cells: + > + [ < . > - ] prints
        // the first cell once.
        let out = run("+>+[<.>-]", b'<', 5, 100, 4);
        assert_eq!(out.output[0], 1);
    }

    #[test]
    fn programs_are_random_and_their_outputs_are_reproducible() {
        let mut lengths = Vec::new();
        for index in 0..300 {
            let a = sample(Source::Utm { alphabet: 17 }, 5, index, 256);
            assert_eq!(a.x, sample(Source::Utm { alphabet: 17 }, 5, index, 256).x);
            assert!(a.x.len() <= 256 && a.x.iter().all(|&c| c < 17));
            lengths.push(a.x.len());
            // With the same step limit, a longer output extends a shorter one.
            let mut rng = sequence_rng(5, index);
            let short = brainphoque(|| INSTRUCTIONS[rng.below(7) as usize], 17, UTM_MEMORY, 1000, 16);
            assert_eq!(short.output[..], a.x[..short.output.len()]);
            let b = sample(Source::Utm { alphabet: 2 }, 5, index, 64);
            assert!(b.x.iter().all(|&c| c < 2));
        }
        // Some programs print nothing, some fill the output.
        assert!(lengths.contains(&0) && lengths.contains(&256), "{lengths:?}");
        assert_eq!(utm_steps(256), 1000);
        assert_eq!(utm_steps(1024), 4000);
    }

    #[test]
    fn exactly_one_context_ends_every_history_of_a_context_tree() {
        let mut rng = SplitMix64::new(1);
        for _ in 0..200 {
            let tree = ContextTree::random(12, false, &mut rng);
            for _ in 0..50 {
                let recent = rng.next_u64() as u32 & 0xFFF;
                let matching =
                    (1..=12).filter(|&len| tree.leaves.contains_key(&(len, recent & ((1 << len) - 1)))).count();
                assert_eq!(matching, usize::from(tree.depth() > 0));
            }
            // The paths are those of a full binary tree.
            let kraft: f64 = tree.paths().iter().skip(1).map(|(path, _)| 0.5f64.powi(path.len() as i32)).sum();
            assert!(tree.depth() == 0 || (kraft - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn the_released_code_reads_the_tree_from_the_other_end() {
        // The root splits, its child 1 splits again: the leaves 0, 10, 11.
        let paths = [("0", 0.1), ("10", 0.2), ("11", 0.3)];
        // As the paper says: the first split is on the last symbol. After
        // ...0: the leaf 0; after ...01 (0, then 1): the leaf 10; after
        // ...11: the leaf 11. The value of the root is never used.
        let tree = ContextTree::from_paths(24, false, 0.9, &paths);
        assert_eq!(tree.theta(0b00), (0.1, 1));
        assert_eq!(tree.theta(0b10), (0.1, 1));
        assert_eq!(tree.theta(0b01), (0.2, 2));
        assert_eq!(tree.theta(0b11), (0.3, 2));
        // As released: the shortest suffix of the history that is a name.
        // After ...0 that is "0"; after ...11 it is "11"; "10" is never
        // reached, since "0" is shorter; and ...01 ends with no name at
        // all, however far back one looks: the value of the root.
        let tree = ContextTree::from_paths(24, true, 0.9, &paths);
        assert_eq!(tree.theta(0b00), (0.1, 1));
        assert_eq!(tree.theta(0b10), (0.1, 1));
        assert_eq!(tree.theta(0b11), (0.3, 2));
        assert_eq!(tree.theta(0b01), (0.9, 0));
        assert_eq!(tree.theta(0b1101), (0.9, 0));
        // The names come back as they were given, the root first.
        let names: Vec<String> = tree.paths().into_iter().map(|(path, _)| path).collect();
        assert_eq!(names, ["", "0", "10", "11"]);
        // A deeper tree, where it is the order of the bits that matters:
        // the leaf reached by 1, then 0, then 0.
        let paths = [("0", 0.1), ("100", 0.2), ("101", 0.3), ("11", 0.4)];
        // As the paper says, it follows the histories ...001 (the last
        // symbol is the first split).
        assert_eq!(ContextTree::from_paths(24, false, 0.9, &paths).theta(0b001), (0.2, 3));
        assert_eq!(ContextTree::from_paths(24, false, 0.9, &paths).theta(0b101), (0.3, 3));
        // As released, it would follow ...100, but "0" is found first.
        assert_eq!(ContextTree::from_paths(24, true, 0.9, &paths).theta(0b100), (0.1, 1));
        assert_eq!(ContextTree::from_paths(24, true, 0.9, &paths).theta(0b101), (0.3, 3));
    }

    #[test]
    fn trees_have_the_law_of_the_prior() {
        // Half of the trees are a single leaf, and a tree has depth / 2 + 1
        // leaves on average: every level holds one node on average, half of
        // which split.
        let mut rng = SplitMix64::new(7);
        let (mut single, mut leaves, mut deep) = (0u32, 0usize, 0u32);
        let trees = 20_000;
        for i in 0..trees {
            let tree = ContextTree::random(VOMS_DEPTH, i % 2 == 0, &mut rng);
            single += u32::from(tree.depth() == 0);
            leaves += tree.leaves();
            deep += u32::from(tree.depth() == VOMS_DEPTH);
            assert_eq!(tree.paths().len(), tree.leaves.len() + 1);
        }
        assert!((single as f64 / trees as f64 - 0.5).abs() < 0.015, "{single}");
        let mean = leaves as f64 / trees as f64;
        assert!((mean - 13.0).abs() < 1.5, "{mean}");
        // Some trees reach the largest depth: about 2 / 24 of them.
        assert!(deep > trees / 30 && deep < trees / 6, "{deep}");
    }

    #[test]
    fn a_markov_source_follows_its_probabilities() {
        // The share of ones after each context is the probability of its leaf.
        let mut ones = [0u32; 2];
        let mut seen = [0u32; 2];
        let mut close = 0;
        for index in 0..400 {
            let s = sample(Source::Voms { as_released: index % 2 == 0 }, 3, index, 256);
            let theta = s.theta.expect("a stochastic source");
            assert_eq!((s.x.len(), theta.len(), s.family), (256, 256, "voms"));
            for (&bit, &p) in s.x.iter().zip(&theta) {
                assert!((0.0..=1.0).contains(&p));
                let likely = usize::from(p > 0.5);
                seen[likely] += 1;
                ones[likely] += bit;
            }
            // A longer sequence extends a shorter one.
            let longer = sample(Source::Voms { as_released: index % 2 == 0 }, 3, index, 300);
            assert_eq!(longer.x[..256], s.x[..]);
            // The mean of the probabilities is close to the share of ones.
            let expected: f64 = theta.iter().sum();
            let got: f64 = s.x.iter().map(|&b| f64::from(b)).sum();
            close += u32::from((expected - got).abs() < 24.0);
        }
        assert!(close >= 398, "{close}");
        // Where a 1 is the likelier symbol it is the more frequent one, and
        // the other way around: the arcsine law puts most probabilities
        // near 0 and 1.
        assert!(f64::from(ones[1]) / f64::from(seen[1]) > 0.75, "{ones:?} {seen:?}");
        assert!(f64::from(ones[0]) / f64::from(seen[0]) < 0.25, "{ones:?} {seen:?}");
    }

    #[test]
    fn the_arcsine_law() {
        let mut rng = SplitMix64::new(11);
        let draws: Vec<f64> = (0..100_000).map(|_| arcsine(&mut rng)).collect();
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        let variance = draws.iter().map(|d| (d - 0.5).powi(2)).sum::<f64>() / draws.len() as f64;
        // Beta(1/2, 1/2): mean 1/2, variance 1/8, a quarter of the mass
        // below sin^2(pi / 8).
        assert!((mean - 0.5).abs() < 0.005 && (variance - 0.125).abs() < 0.003, "{mean} {variance}");
        let low = draws.iter().filter(|&&d| d < (std::f64::consts::PI / 8.0).sin().powi(2)).count();
        assert!((low as f64 / draws.len() as f64 - 0.25).abs() < 0.006);
        assert!(draws.iter().all(|d| (0.0..=1.0).contains(d)));
    }

    #[test]
    fn the_classes_are_what_they_say() {
        for index in 0..300 {
            let s = sample(Source::Periodic, 1, index, 300);
            let period = s.knob as usize;
            assert!((1..=64).contains(&period));
            assert!((period..300).all(|t| s.x[t] == s.x[t - period]));

            // The output of a register of order L: Berlekamp-Massey makes at
            // most 2 L mistakes on it.
            let s = sample(Source::Lfsr, 1, index, 300);
            let order = s.knob;
            assert!((2..=16).contains(&order) && s.x[..order as usize].contains(&1));
            let mut bm = BerlekampMassey::new(2);
            let mut mistakes = 0;
            for &c in &s.x {
                mistakes += u64::from(bm.predict() != Some(c));
                bm.update(c);
            }
            assert!(mistakes <= 2 * order, "{mistakes} mistakes for order {order}");

            // A Sturmian word is balanced: two windows of the same length
            // differ by at most one in their number of ones.
            let s = sample(Source::Sturmian, 1, index, 300);
            for len in [1usize, 2, 3, 5, 8, 13, 50] {
                let counts: Vec<u32> = s.x.windows(len).map(|w| w.iter().sum()).collect();
                let (lo, hi) = (counts.iter().min().unwrap(), counts.iter().max().unwrap());
                assert!(hi - lo <= 1, "window {len}: {lo} to {hi}");
            }
        }
    }

    #[test]
    fn mechanical_words_agree_with_the_characteristic_words_of_the_crate() {
        // With the intercept equal to the slope, the mechanical word is the
        // characteristic word: compare with the crate's own, built from the
        // continued fraction of slope / 2^64.
        let mut rng = SplitMix64::new(9);
        for _ in 0..40 {
            let slope = rng.next_u64() | 1;
            let mut quotients = Vec::new();
            let (mut a, mut b) = (1u128 << 64, u128::from(slope));
            while b != 0 {
                quotients.push((a / b) as u64);
                (a, b) = (b, a % b);
            }
            let horizon = 5000;
            let word = Sturmian::new(|j| quotients[j - 1], horizon);
            assert!((0..horizon).all(|t| mechanical(slope, slope, t) == word.at(t)), "slope {slope}");
        }
        // Slope 1/2, intercept 0: 0 1 0 1 ...; slope 1/4: 0 0 0 1 ...
        assert_eq!((0..6).map(|t| mechanical(1 << 63, 0, t)).collect::<Vec<_>>(), [0, 1, 0, 1, 0, 1]);
        assert_eq!((0..8).map(|t| mechanical(1 << 62, 0, t)).collect::<Vec<_>>(), [0, 0, 0, 1, 0, 0, 0, 1]);
    }

    #[test]
    fn automatic_and_morphic_sequences_are_fixed_points() {
        // Rebuild the morphism of a sample from the generator and check the
        // fixed-point equation on the letters.
        for index in 0..100 {
            let mut rng = sequence_rng(2, index);
            let k = 2 + rng.below(2) as usize;
            let letters = 2 + rng.below(15);
            let mut images: Vec<Vec<Symbol>> =
                (0..letters).map(|_| (0..k).map(|_| rng.below(letters) as Symbol).collect()).collect();
            images[0][0] = 0;
            let coding = bits(&mut rng, images.len());
            let refs: Vec<&[Symbol]> = images.iter().map(Vec::as_slice).collect();
            let w = seq::fixed_point(&refs, 0, 600);
            // w[k i + j] is the j-th letter of the image of w[i].
            assert!((0..600).all(|t| w[t] == images[w[t / k] as usize][t % k]));
            let s = sample(Source::Automatic, 2, index, 600);
            assert_eq!(s.x, seq::code(&w, &coding));
            assert_eq!((s.knob, s.detail), (letters, format!("base {k}")));
        }
        for index in 0..100 {
            let s = sample(Source::Morphic, 2, index, 2000);
            assert!(s.x.len() == 2000 && (2..=8).contains(&s.knob));
        }
    }

    #[test]
    fn streams_and_test_sets_hold_the_same_sequences() {
        let mut stream = Vec::new();
        write_stream(Source::Utm { alphabet: 17 }, 8, 40, 32, &mut stream);
        assert_eq!(stream.len(), 40 * 32);
        let dir = std::env::temp_dir().join(format!("strpred-sources-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a directory");
        let prefix = dir.join("utm").to_string_lossy().into_owned();
        write_test_set(Source::Utm { alphabet: 17 }, 8, 40, 32, &prefix);
        let sequences = std::fs::read_to_string(format!("{prefix}.seq")).expect("the sequences");
        let meta = std::fs::read_to_string(format!("{prefix}.meta")).expect("the description");
        assert_eq!((sequences.lines().count(), meta.lines().count()), (40, 41));
        let mut padded = 0;
        for ((line, row), described) in sequences.lines().zip(stream.chunks(32)).zip(meta.lines().skip(1)) {
            let numbers: Vec<u32> = line.split(' ').map(|w| w.parse().expect("a number")).collect();
            let n = numbers[1] as usize;
            assert_eq!((numbers[0], numbers.len()), (17, n + 2));
            // The stream holds the same symbols, then the padding.
            assert!(row[..n].iter().zip(&numbers[2..]).all(|(&byte, &c)| u32::from(byte) == c));
            assert!(row[n..].iter().all(|&byte| byte == PADDING));
            padded += usize::from(n < 32);
            let fields: Vec<&str> = described.split('\t').collect();
            assert_eq!((fields.len(), fields[0], fields[2]), (5, "utm", n.to_string().as_str()));
        }
        assert!(padded > 0);
        assert!(!std::path::Path::new(&format!("{prefix}.theta")).exists());
        // A stochastic source comes with its probabilities.
        let prefix = dir.join("voms").to_string_lossy().into_owned();
        write_test_set(Source::Voms { as_released: true }, 8, 5, 64, &prefix);
        let thetas = std::fs::read(format!("{prefix}.theta")).expect("the probabilities");
        assert_eq!(thetas.len(), 5 * 64 * 4);
        let first = f32::from_le_bytes(thetas[..4].try_into().expect("four bytes"));
        let expected = sample(Source::Voms { as_released: true }, 8, 0, 64).theta.expect("probabilities")[0];
        assert_eq!(first, expected as f32);
        std::fs::remove_dir_all(&dir).expect("removing the directory");
    }

    #[test]
    fn every_source_is_reproducible_and_extends_itself() {
        let mut families = std::collections::BTreeMap::new();
        for index in 0..1200 {
            let s = sample(Source::Classes, 4, index, 256);
            assert_eq!(s.x.len(), 256);
            assert!(s.x.iter().all(|&c| c < 2) && s.theta.is_none());
            let longer = sample(Source::Classes, 4, index, 400);
            assert_eq!((longer.family, longer.knob), (s.family, s.knob));
            assert_eq!(longer.x[..256], s.x[..]);
            *families.entry(s.family).or_insert(0u32) += 1;
        }
        // The six classes, about a sixth each.
        assert_eq!(families.len(), 6);
        assert!(families.values().all(|&count| (150..=250).contains(&count)), "{families:?}");
        // The trace of a sequence holds the sequence.
        let traced = trace(Source::Utm { alphabet: 17 }, 4, 3, 256);
        let output = sample(Source::Utm { alphabet: 17 }, 4, 3, 256).x;
        let shown = output.iter().map(Symbol::to_string).collect::<Vec<_>>().join(" ");
        assert!(traced.starts_with("utm 17 200 1000 256 | ") && traced.ends_with(&format!(" | {shown}")), "{traced}");
        let traced = trace(Source::Voms { as_released: true }, 4, 3, 16);
        let fields: Vec<&str> = traced.split(" | ").collect();
        assert_eq!((fields.len(), fields[0]), (4, "voms 24 released"));
        assert!(fields[1].starts_with(':'));
        let symbols = sample(Source::Voms { as_released: true }, 4, 3, 16).x;
        assert_eq!(fields[2], symbols.iter().map(Symbol::to_string).collect::<Vec<_>>().join(" "));
        assert_eq!(fields[3].split(' ').count(), 16);
        // Another seed or another index: another sequence.
        let a = sample(Source::Zipline, 4, 0, 256);
        assert_ne!(a.x, sample(Source::Zipline, 5, 0, 256).x);
        assert_ne!(a.x, sample(Source::Zipline, 4, 1, 256).x);
        // The names.
        for name in Source::NAMES.split(" | ") {
            let source = Source::parse(name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(source.alphabet(), if name == "utm17" { 17 } else { 2 });
        }
        assert_eq!(Source::parse("nothing"), None);
    }
}
