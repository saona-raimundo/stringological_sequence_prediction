# strpred — stringological sequence prediction

[![Download](https://img.shields.io/crates/d/strpred)](https://crates.io/crates/strpred)
[![License](https://img.shields.io/crates/l/strpred)](https://github.com/saona-raimundo/stringological_sequence_prediction)
[![Docs](https://docs.rs/strpred/badge.svg)](https://docs.rs/strpred/)
[![Crate](https://img.shields.io/crates/v/strpred.svg)](https://crates.io/crates/strpred)

Algorithms for online next-symbol predictors with **provable mistake bounds** on highly
repetitive sequences.

Implementation is in safe Rust with no dependencies, and based on the following research papers:

- V. Kosoy, *Stringological sequence prediction I–III*
  ([arXiv:2603.26852](https://arxiv.org/abs/2603.26852),
  [2607.17369](https://arxiv.org/abs/2607.17369),
  [2609.19940](https://arxiv.org/abs/2609.19940)).
- O. Avnery, *Efficient Lempel-Ziv Prediction with the Run-Length BWT*
  ([arXiv:2611.01874](https://arxiv.org/abs/2611.01874)).
- M. G. Mayer, *Copying along Arithmetic Progressions Cannot Simulate Interleaving
with Polylogarithmic Loss* 
  ([arXiv:2611.20980](https://arxiv.org/abs/2611.20980)).

**⚠ Notice:** This is an AI-coder project, i.e.: the AI is the main coder,
while I set the research direction.

## Using it

Add it with `cargo add strpred`. It needs Rust 1.88 or later.

```rust
use strpred::acp::Acp;
use strpred::bm::BerlekampMassey;
use strpred::lzp::{RlbwtLzm, RlbwtLzp};
use strpred::noise::Tolerant;
use strpred::p3::P3;
use strpred::tp::Tp;
use strpred::wm::WeightedMajority;
use strpred::{Predictor, seq};

let mut predictor = RlbwtLzp::new();
let mut mistakes = 0;
for t in 0..100_000 {
    let symbol = seq::thue_morse(t);
    if predictor.predict() != Some(symbol) {   // guess first ...
        mistakes += 1;
    }
    predictor.update(symbol);                  // ... then see the truth
}
assert_eq!(mistakes, 159);                     // the theorem allows 581

// The same loop, packaged, for the predictors that read the digits.
let stats = strpred::run(&mut Tp::new(2), (0..100_000).map(seq::thue_morse));
assert_eq!(stats.mistakes, 34);                // the theorem allows 460
let stats = strpred::run(&mut P3::new(&[2, 3]), (0..10_000).map(seq::thue_morse));
assert_eq!(stats.mistakes, 60);

// Copies along arithmetic progressions need no base, and no position zero:
// the same sequence after 100 random bits.
let late = [seq::random(2, 5, 100), seq::take(seq::thue_morse, 10_000)].concat();
let stats = strpred::run(&mut Acp::new(), late.iter().copied());
assert_eq!(stats.mistakes, 67);                // 50 of them in the 100 bits; LZP 150, P³({2}) 125

// A counter in records of 12 bits. Nobody says how long the records are.
let counter = (0..12_000).map(|t| ((1000 + t / 12) >> (11 - t % 12) & 1) as u32);
let stats = strpred::run(&mut Acp::new(), counter);
assert_eq!(stats.mistakes, 80);                // LZP 5 981, P³({2, 3}) 367

// One predictor for several kinds of sequences: the vote.
let mut vote = WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3]));
let stats = strpred::run(&mut vote, (0..10_000).map(seq::thue_morse));
assert_eq!(stats.mistakes, 62);                // LZP 102, P³ 60; at most 2 · 60 + 1

// A third expert for a third kind: the Fibonacci numbers modulo 65 521.
let fibonacci = seq::linear_recurrence(&[1, 1], &[0, 1], 65_521, 1000);
let mut vote = WeightedMajority::new()
    .with(RlbwtLzp::new())
    .with(P3::new(&[2, 3]))
    .with(BerlekampMassey::with_cap(65_521, 64));
let stats = strpred::run(&mut vote, fibonacci.iter().copied());
assert_eq!(stats.mistakes, 3);                 // BM 2, LZP 1 000, P³ 999

// A few wrong symbols: Thue-Morse with 204 of 20 000 symbols changed.
let clean = seq::take(seq::thue_morse, 20_000);
let noisy = seq::with_noise(&clean, 2, 0.01, 1);
let stats = strpred::run(&mut Tolerant::new(RlbwtLzp::new()), noisy.iter().copied());
assert_eq!(stats.mistakes, 411);               // LZP alone 1 351; without the noise 117

// Drafting, as in speculative decoding: guess 8 symbols ahead by feeding
// LZM its own guesses, keep those that a pass of the verifier confirms,
// take back the rest, and add the symbol that the pass computes after them.
let word = seq::take(seq::thue_morse, 100_000);
let mut lzm = RlbwtLzm::new().with_undo(8);
let (mut t, mut passes) = (0, 0);
while t < word.len() {
    passes += 1;
    let mut draft = Vec::new();
    for _ in 0..8 {
        let guess = lzm.predict().unwrap_or(0);
        lzm.update(guess);
        draft.push(guess);
    }
    let right = draft.iter().zip(&word[t..]).take_while(|(g, s)| g == s).count();
    for _ in right..8 {
        lzm.pop();
    }
    t += right;
    if t < word.len() {
        lzm.update(word[t]);
        t += 1;
    }
}
assert_eq!(passes, 11_203);                    // at most ⌈100 000 / 9⌉ + LZM's 166 mistakes
```

- Symbols are `u32`; the alphabet does not have to be declared. 
- TP takes its base.
- P³ its set of arities.
- ACP a set of step pairs if the default one does
not fit.
- BM a prime that is larger than every symbol (and, in a vote, a cap),
the vote its experts, and `Tolerant` its base.

See `examples/quickstart.rs`.

## Status

| Algorithm | Predicts sequences with | Paper | State |
|---|---|---|---|
| **LZP**, Lempel-Ziv Plurality | few LZ77 phrases | Kosoy I §4.3; Avnery Alg. 1 | implemented and checked |
| **LZM**, Lempel-Ziv Majority | few LZ77 phrases | Avnery Alg. 2 | implemented and checked |
| **TP**, Tabular Plurality | a small automaton reading the digits of the position in a given base, least significant first | Kosoy II §3 | implemented and checked |
| **P³**, Path Plurality of Pluralities | the same over mixed radices from a given set, in an unknown order | Kosoy III §4 | implemented and checked |
| **ACP**, Arithmetic-Copy Plurality | few copies along arithmetic progressions whose steps come from a given set: few LZ77 phrases, a small automaton in any of many bases, interleaved sequences and records, and pieces of these one after the other | after Kosoy II §4 and Mayer 2026 — the predictor and its theorem are ours | implemented and checked |
| **BM**, Berlekamp-Massey | a short linear recurrence over a prime field: the output of a shift register | Massey 1969 — not from the papers | implemented and checked |
| **WM**, Weighted Majority vote over any of the above | whatever one of its experts predicts well | Littlestone & Warmuth 1994 (see Kosoy III §D.2) | implemented and checked |
| **Tolerant**, a vote over what the sequence might have been, around any one of the above | what its base predicts well, with a few symbols changed | after Ben-David, Pál & Shalev-Shwartz 2009 — not from the papers | implemented and checked |
| HDP, Hierarchical Dictionary Plurality | a small automaton reading the digits most significant first | Kosoy I §3 | not implemented |
| ARC-MUWU | small arithmetic repetition complexity: copies with any steps | Kosoy II §4 | not implemented; ACP is its idea over a finite set of steps |

## From the papers to the code

| Paper | Object | Code |
|---|---|---|
| Kosoy I §2.2 | prediction protocol, mistake count | `predictor.rs` |
| Kosoy I Def. 4.4; Avnery Def. 1 | LZ77 factorization (overlapping sources) | `lz77.rs` — test oracle only |
| Kosoy I §4.3, Alg. 6–7; Avnery Def. 3 | LZP, from the definition | `lzp::DefinitionLzp`, `lzp::VoterListLzp` — test oracles |
| Avnery §2.4 | BWT, suffix-array intervals | `bwt.rs` — test oracle only |
| Avnery Def. 6, Lemma 8, Lemma 11 | incremental run-length structure | `rle::IncrementalRle`, `rle::BTreeRle` |
| Avnery Def. 7, Eq. (3), Lemmas 14–15, Alg. B.1 | range majority by Boyer-Moore cancellation | `rle::Majority`, `BTreeRle<Majority>::candidate` |
| Avnery Lemma 16 | BWT with the sentinel kept outside | `lzp::RlbwtState` |
| Avnery Alg. 1, Lemma 17, Thm 18 | RLBWT-LZP | `lzp::RlbwtLzp` |
| Avnery Alg. 2, Thm 19 | RLBWT-LZM | `lzp::RlbwtLzm` |
| Kosoy II §3, Alg. 1–2 | `Eval`, `Diverge` | `Tp::eval`, `Tp::divergence_tables` |
| Kosoy II Alg. 3 | `Predict`: the plurality vote | `Tp::ballot`, `Tp::predict` |
| Kosoy II Alg. 4–6 | `Initialize`, `Preprocess`, `Update` | `Tp::update` |
| Kosoy II Thm 3.4, Lemma A.8 | mistake bound with explicit constants, state bound | `tp::mistake_bound`, `Tp::width` |
| Kosoy II Def. 4.1, Thm 4.11, Alg. 7–8; Mayer Lemma B.1, Remark A.6 | equations between arithmetic progressions; a multiplicative vote over them, here for a finite set of steps | `acp::Acp`, `acp::Steps`, `acp::mistake_bound` |
| Avnery Alg. 1, Lemma 17, for a chain of contexts | the same vote for the steps `(1, 1)` on the run-length BWT | `acp::RlbwtAcp` |
| Kosoy III Def. 5 and 9, Lemma 18 | layered zipline programs | `seq::LayeredZlp` |
| Kosoy III Alg. 1–4, 8–9 | `Eval`, `Diverge`, `Initialize`, `Preprocess`, `Update`, `Post-process` | `P3::eval`, `P3::divergence_tables`, `P3::update` |
| Kosoy III Alg. 5, Lemma 36 | `Bisect`, the exponent `η̂` and the weights `ρ_r` | `exact::Weights` |
| Kosoy III Alg. 6–7 | `Predict` and its fixed-point evaluation | `P3::vote`, `P3::predict` |
| Kosoy III Lemmas 44, 54, 56, 57 | capacity, per-link, per-epoch and total bounds | `P3::capacity`, `p3::edge_budget`, `p3::epoch_mistake_bound`, `p3::mistake_bound` |
| Littlestone & Warmuth 1994 (cited in Kosoy III §D.2) | the Weighted Majority algorithm, as a plurality vote with abstentions; its mistake bounds | `wm::WeightedMajority`, `wm::mistake_bound`, `wm::pair_mistake_bound` |
| Massey 1969, Lemma 1 and the algorithm of §IV (not in the papers) | shortest linear recurrence, online; its mistake bounds | `bm::BerlekampMassey`, `bm::mistake_bound`, `bm::linear_complexity` |
| Ben-David, Pál & Shalev-Shwartz 2009 (not in the papers) | a vote over the runs of a learner that are corrected at chosen rounds; its bounds | `noise::Tolerant`, `noise::base_bound`, `noise::noise_bound`, `Tolerant::certificate` |
| Kosoy I App. G; II Ex. D.1–D.2 | automatic, morphic, Sturmian test sequences | `seq.rs` |

### Where the code departs from the papers

* **Kosoy's own LZP implementation is not reproduced.** It stores the LZ77
  factorization and rebuilds a δ-SA index every round (`O(z log⁷ n)` time);
  the index has no known implementation. Avnery's RLBWT version computes the
  same predictions and is what is implemented here.
* **The balanced-tree structure uses different trees for the same job.**
  The paper combines partial-sum trees `A`, `A_c`, a dictionary `F` and a
  dynamic `rank` structure over the run heads (Navarro–Nekrich). Here there
  are two B+-trees — the runs in BWT order, and the same runs in F-column
  order — tied together by order-maintenance labels (Bender et al. 2002), in
  the spirit of the practical online RLBWT of Ohno et al. (2018). The
  interface, the `O(log r)` time and the `O(r)` words are the same.
* **Amortized, not worst-case.** Label reassignment (`O(log r)` amortized per
  new run) and the growth of the arenas are amortized; the paper's bounds are
  worst-case.
* **TP and P³ keep their divergence tables.** The papers recompute them from
  the transition tables at every call, to keep them out of the persistent
  state (Kosoy II, Remark A.6). They only change when a transition table
  does, so by default they are kept and recomputed after a change;
  `Tp::strict` and `P3::strict` do it the paper's way, and the tests run the
  two modes side by side. The state sizes in [CLAIMS.md](CLAIMS.md) count the
  persistent tables only.
* **P³'s weights are kept too.** They depend only on `R` and on the precision
  `F`, and are recomputed when `F` changes, that is when the time index
  doubles, instead of at every prediction.
* **Choices the papers leave open.** LZP breaks ties towards the smallest
  symbol; with `RlbwtLzp::with_alphabet(σ)` this makes it Kosoy's
  Algorithm 7 exactly. When LZM has no candidate it predicts the most recent
  symbol. Before the first symbol of an undeclared alphabet there is no
  prediction, which counts as a mistake. In TP and P³, ties in a vote go to
  the smallest state or symbol and a rerouted transition goes to the smallest
  compatible state; P³'s `Eval` follows the smallest arity; and when no chain
  has a forecast (the time index is itself a modulus) P³ predicts its model's
  own value, which is what makes `P³({k})` agree with TP round by round.
* **LZP counts its votes by runs first.** Avnery's Algorithm 1 asks two rank
  queries for every symbol of the alphabet. `RlbwtLzp::predict` first walks
  over the runs of the interval, and turns to the rank queries only if there
  are more than four runs per symbol. The votes are the same and the bound on
  the time is too; on texts, where the interval is short and the alphabet is
  not, it is several times faster.
* **ACP is not ARC-MUWU.** Kosoy II gives each of the up to `n⁴` equations
  (Lemma C.3) a weight, doubles the weights of those that were right when the
  vote was wrong (Algorithm 7, after Joshi et al.), and is of theoretical
  interest. ACP differs in four ways. It takes a finite set of step pairs, so
  that a source and the class of its target determine the equation. Equations
  start only after a mistake, when their first symbol has just been seen, so
  there are no equations that have never been right. The equations of one
  start share a fixed weight, whatever their number. And after every round,
  mistake or not, the weight of those that were wrong goes to those that were
  right, which is at least a doubling after a mistake. The theorem is proved
  for this version, in `src/acp/mod.rs`; a finite set of steps gives up the
  guarantee in terms of `ARC`.
* **The vote is not from the papers.** It is the Weighted Majority
  algorithm of Littlestone and Warmuth, which Kosoy III §D.2 compares the
  vote inside P³ with, adapted in three ways: with more than two symbols the
  vote is a plurality; an expert that abstains is charged like one that is
  wrong, as in the papers; and `β` is a power of `1/2`, so that the weights
  are compared exactly however far apart they are. The bound `2 m + 1` for
  two experts is proved in `src/wm.rs`.
* **Noise is not in the papers.** `Tolerant` follows the construction
  of Ben-David, Pál and Shalev-Shwartz for agnostic online learning, with
  three changes: a run of the base is created when it first differs from
  another, and shares the weight of its parent; the shares follow Laplace's
  rule on what the run has done so far, instead of being equal; and all but
  16 runs are dropped, which their analysis does not cover. The first bound
  of the theorem survives the third change, the second does not.
* **Taking symbols back is not in the papers.** A drafter guesses several
  symbols ahead by feeding a predictor its own guesses, and then takes back
  the wrong ones. `with_undo(depth)` makes `RlbwtState`, `RlbwtLzp` and
  `RlbwtLzm` keep what their last `depth` updates overwrote, and `pop`
  writes it back. The run-length structure keeps a journal for this: the
  old contents of the tree nodes that an insertion touched, the old links
  and labels of its runs, and the sizes of its arenas. Writing them back
  makes the structure exactly what it was, down to the shape of the trees.
  That matters for LZM: without a strict majority its range query answers
  arbitrarily, and after a pop it must answer as before the push. A pop
  costs what the push did; the journal holds `O(log r)` node copies per
  kept update, and nothing at the default depth 0.
  `RlbwtLzm::guess_with_share` returns the votes for the guess and in all
  (Lemma 17), so that a drafter can stop when its guess has no majority.
* **Not implemented:** the alphabet-indexed structure for small fixed
  alphabets (Avnery §3.2, Lemma 13); prediction caching (Avnery §2.2); and a
  bit-level encoding of P³'s state, so the compression bound (6) of
  Theorem 17 is not measured — only its main ingredient, the number of states
  per modulus.

## Layout

```
src/predictor.rs       the Predictor trait and the mistake-counting harness
src/lzp/rlbwt.rs       RLBWT-LZP and RLBWT-LZM (Avnery, Algorithms 1 and 2)
src/lzp/reference.rs   LZP from the definition (test oracles)
src/rle/btree.rs       the dynamic run-length string: B+-trees, labels, majority
src/rle/mod.rs         the IncrementalRle / AugmentedRle interface, NaiveRle
src/tp.rs              Tabular Plurality (Kosoy II, Algorithms 1-6)
src/p3.rs              Path Plurality of Pluralities (Kosoy III, Algorithms 1-9)
src/acp/mod.rs         Arithmetic-Copy Plurality: the predictor, its theorem and the proofs
src/acp/sets.rs        ACP for any step pairs, on sets of positions
src/acp/rlbwt.rs       LZ-ACP: the pair (1, 1), on the run-length BWT
src/exact.rs           big naturals, interval arithmetic, the weights of P³
src/bm.rs              Berlekamp-Massey as an online predictor
src/wm.rs              the Weighted Majority vote over any of the predictors
src/noise.rs           the vote over beliefs, which makes a predictor tolerate noise
src/lz77.rs            LZ77 factorization (test oracle)
src/bwt.rs             brute-force BWT (test oracle)
src/seq.rs             exact sequence generators
src/rng.rs             a small deterministic random generator, for tests and controls
src/bin/lzp_report.rs      the experiments on LZP and LZM
src/bin/digits_report.rs   the experiments on TP, P³, BM and the vote
src/bin/acp_report.rs      the experiments on ACP
src/bin/noise_report.rs    the experiments with noise (NOISE.md)
tests/                 differential, exhaustive, invariant and bound tests
examples/              quickstart, mutation testing
bench/                 a separate crate: the harness of BENCHMARKS.md and NEURAL.md
bench/drivers/         thin drivers for other people's predictors (not part of any crate here)
bench/neural/          the runs of NEURAL.md, their logs, tables and trained parameters
figures/               the figures of NEURAL.md
```

`unsafe` is forbidden crate-wide (`#![forbid(unsafe_code)]` and
`[lints.rust] unsafe_code = "forbid"`), and there are no dependencies.

## Claims and results

[CLAIMS.md](CLAIMS.md) states the theorems, gives the results of running the
predictors, and says how both are checked. The theorems:

| Predictor | At most this many mistakes on the first `n` symbols | when | Theorem |
|---|---|---|---|
| LZP, LZM | `z (log₂ n + 1)` | the sequence has `z` LZ77 phrases | Kosoy I, Thm 4.6; Avnery, Thm 5 |
| TP | `(M + 1) + M (3 k s log₂(k s) + s)`, with `M = ⌈log_k n⌉` | an automaton with `s` states computes it from the base-`k` digits of the position, least significant first | Kosoy II, Thm 3.4 and Lemma A.8 |
| P³ | `O(r log r · (s + σ) log(r (s + σ)) · log n · log(r n))` | a layered zipline program of width `s` with arities in `R`, `r = max R`, generates it over `σ` symbols | Kosoy III, Thm 17 and Lemma 44 |
| ACP | `M`, where `M ≤ l + e (1 + log₂(p M (n + 1)))` and `n < 2²⁸` | `l` literals and `e` copies along arithmetic progressions, with steps among its `p` pairs, determine it | ours, in `src/acp/mod.rs`, after Kosoy II, Thm 4.11 |
| BM | `2 L` | its linear complexity over a prime field is `L` | Massey 1969, Lemma 1; `src/bm.rs` |
| WM | `2.41 (m + log₂ N)`, and `2 m + 1` with two experts | one of its `N` experts makes `m` | Littlestone & Warmuth 1994; `src/wm.rs` |
| Tolerant | `3.3 M + 3.3` | its base makes `M` | after Ben-David, Pál & Shalev-Shwartz 2009; `src/noise.rs` |

What running them shows:

* **Without noise the bounds hold where they apply, with room.** LZP and LZM
  stay at or below 40% of theirs on every structured sequence, up to 10⁸
  symbols; TP between 1.6% and 7.4% of its own. The explicit bound of P³ is
  4 500 to 15 000 times its mistakes at 10⁶ symbols: the runs confirm the
  shape of that theorem, not its constants.
* **Each predictor is the right one somewhere, and the vote gets the best of
  them.** On the twelve sequences of
  [the first table of CLAIMS.md](CLAIMS.md#which-predictor-handles-what) the
  vote over LZP and P³ is at most 10 mistakes above the better of the two.
  Shift registers need BM: with it the vote makes 7 to 126 mistakes on them
  instead of 59 to 2 061.
* **ACP is told nothing**, and is about level with TP told the base and P³
  told the arities in bases 2 and 3 and on programs of twos and threes. In
  bases 5 to 16 it makes 1.4 to 2 times the mistakes of TP. It gains most on
  interleaved sequences: 591 mistakes on average, where P³ makes 1 309 and
  LZP 12 479.
* **With 1% or 5% of the symbols changed** ([NOISE.md](NOISE.md)) LZP makes
  3.2 and 3.0 times `m + k` mistakes, `k` being the changed symbols and `m`
  its mistakes without them; `Tolerant` around LZP makes 1.05 to 1.64 times
  `m + k`. That is measured, not proved: the bound in `m + k` is for a vote
  that keeps every copy, and it keeps 16.
* **Against PPM-C, CTW and LZ78** ([BENCHMARKS.md](BENCHMARKS.md)), each with
  its best parameter chosen in hindsight, the vote makes 2.2 to 9 times fewer
  mistakes on the sequences of the first table. On ordinary files, far
  outside the class, LZP is wrong on 38.7% of the bytes and PPM-C on 36.7%.
* **Against Chronos-2 and TimesFM 3.0** ([NOISE.md](NOISE.md) §4.2),
  zero-shot at 1 280 positions of ten sequences, which they see through a
  window of 2 048 symbols: they make 91 and 157 mistakes without noise, 120
  and 176 at 1%, and 175 and 257 at 5%.
  The vote with the tolerant ACP as a fourth expert, started afresh on the
  same window, makes 5, 27 and 111. At 5%, on the nine sequences other than
  one shift register, it makes 101 and Chronos-2 111.
* **Against a trained Transformer** ([NEURAL.md](NEURAL.md), in the design of
  Grau-Moya et al., ICML 2024; the smallest network, one or two hours of one
  core): on 256 symbols of a random periodic, Sturmian, morphic, automatic or
  zipline sequence or shift register, the predictors, mixed and untrained,
  lose 91.3 bits per sequence and the network 110.5 after an hour. On that
  paper's own sources the network is ahead.
* **How it is checked.** Each predictor is compared with a slow
  implementation of its definition or, for TP and P³, which have none, with
  every statement that the papers prove about their state, re-derived from
  the raw history after every symbol. The bounds are asserted along the runs,
  and the tests catch all 228 one-line bugs that
  `examples/mutation_testing.rs` injects.

## Next

1. **The cost of a losing expert.** The vote runs every expert on every
   symbol, and P³ is slowest exactly where it loses: on the Fibonacci word
   its capacity keeps doubling, its tables are recomputed after every change,
   and it takes about a millisecond per symbol by 10⁵ symbols. Either the
   divergence tables are maintained incrementally, or P³ gets a cap on its
   capacity: by Lemma 43 of Kosoy III it never restarts on a program that
   fits under the cap, so it keeps its guarantee for those and stays cheap
   on everything else.
2. **More experts**: TP and P³ over several sets of arities, and HDP (Kosoy
   I §3) for automata that read the digits from the most significant end
   (the row `u_8` of the first table of [CLAIMS.md](CLAIMS.md)). The vote
   pays `log₂ N` for them. Berlekamp-Massey, the candidate that the
   head-to-head suggested, is in; its relatives for other kinds of equations
   (recurrences with polynomial coefficients, as the guessers of computer
   algebra find them) are not.
3. **Speed of P³** on the sequences it does predict: its vote is recomputed
   from scratch at every round, in exact arithmetic, although the set of
   chains changes rarely.
4. Speed of LZP: queries that do not build root-to-leaf paths, and shared
   lookups across the symbols of a prediction. Counting votes by scanning the
   runs of the interval is done: a byte of 301 KB of text takes 7.2 µs instead
   of 44.1. The times of LZP in the tables of [CLAIMS.md](CLAIMS.md) are from
   before that, but for those next to ACP.
5. **Noise inside the predictors.** `Tolerant` handles a few wrong symbols
   from the outside, for LZP and for short linear recurrences
   ([NOISE.md](NOISE.md)). Open on that side: a rule for the copies to keep
   under which the bound in `m + k` survives; what a changed symbol costs
   when there are many, which is 1.7 mistakes on average at 5% and more
   than it costs Chronos-2; TP and P³, whose state and time grow with every
   changed symbol and which would have to forget (on random automata with 5%
   changed TP, told the base, is ahead of the tolerant ACP as it is, so this
   is the promising way there); copies that start afresh
   at later positions, for bases that need a clean stretch to learn;
   insertions and deletions.
6. **Towards forecasting benchmarks**: real values. Cut into symbols, a
   noisy real-valued series has most of its symbols moved to a neighbouring
   one, which is not a few wrong symbols and needs a notion of *near* that
   nothing here has. Multi-step forecasts are made by feeding a predictor its
   own guesses, as the harness's `rollout` command does; probabilities are
   not, and the weights of the votes are candidates for them.
   The comparisons with TimesFM and Chronos (BENCHMARKS.md §5.7 and
   NOISE.md §4.2) say where the distance is. Without noise, and with 1% of
   the symbols changed, the vote that reads the whole past is well ahead
   of both. With 5% changed, Chronos-2 with a window of 2 048 symbols is
   level with it on everything but shift registers. So the distance is in
   noise at higher rates and in real values on this side, and in memory,
   cost and guarantees on theirs.
7. **Against trained networks, at scale** ([NEURAL.md](NEURAL.md) §7): the
   paper's three sizes of Transformer for its 500 000 steps on the classes,
   from several seeds, which takes a GPU; the same networks on longer
   sequences, and an LSTM; then the paper's tasks of the Chomsky hierarchy,
   and the OEIS. The comparison also shows what is missing on this side: a
   prior for the start of a sequence, which a trained network has and the
   predictors do not (about two thirds of what they lose on the outputs of
   programs is lost on the first 16 symbols), and TP and P³ at a bounded
   cost on long sequences outside their class (item 1).
8. **ACP**: steps that grow with the sequence. A pair has nothing to predict
   before the sequence is longer than its larger step, so a pair that is added
   then costs nothing until then, and the theorem holds with the number of
   pairs that were added; what is open is the time. Less time and memory on
   sequences that it does not understand: random bits cost 1.2 ms a symbol, and
   with noise the 16 copies of the tolerant one cost 4 to 9 ms. The
   vote should have it as an expert: on the 36 sequences of 2¹⁴ symbols of
   `experiments/arithmetic-copying/`, a probe outside this repository, the vote
   of LZP, P³ and Berlekamp-Massey makes 18 619 mistakes, and 5 660 with ACP as
   a fourth. On random members of eight classes that had no part in the choice
   of its steps the means add up to 3 585 without it and 1 074 with it
   ([NOISE.md](NOISE.md) §3.8, where the vote has the tolerant experts).

## Licence

Any of MIT, Apache-2.0, CC0-1.0 or the Unlicense, at your option.

One file is the exception: [`bench/src/sources.rs`](bench/src/sources.rs), part of
the benchmark harness and not of the crate, ports code of DeepMind
Technologies Limited that is under Apache-2.0, and is under Apache-2.0 only.
Its first lines say which code, and how it was changed.
