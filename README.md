# strpred — stringological sequence prediction

Online next-symbol predictors with **provable mistake bounds** on highly
repetitive sequences, in safe Rust with no dependencies.

The algorithms come from

* V. Kosoy, *Stringological sequence prediction I–III*
  ([arXiv:2603.26852](https://arxiv.org/abs/2603.26852),
  [2607.17369](https://arxiv.org/abs/2607.17369),
  [2609.19940](https://arxiv.org/abs/2609.19940)), and
* O. Avnery, *Efficient Lempel-Ziv Prediction with the Run-Length BWT*
  ([arXiv:2611.01874](https://arxiv.org/abs/2611.01874)).

Those papers are theory only. This crate is an implementation that stays as
close to them as possible, built to answer one question first: **do the
guarantees show up in practice on noiseless deterministic sequences?**

## Status

| Algorithm | Paper | State |
|---|---|---|
| **LZP**, Lempel-Ziv Plurality | Kosoy I §4.3; Avnery Alg. 1 | implemented and checked |
| **LZM**, Lempel-Ziv Majority | Avnery Alg. 2 | implemented and checked |
| TP, Tabular Plurality (right-to-left automaticity) | Kosoy II §3 | next |
| P³, Path Plurality of Pluralities (layered ziplines) | Kosoy III §4 | after TP |

## The claim

A predictor reads a sequence one symbol at a time; before each symbol it
guesses it. Nothing is assumed about the sequence. LZP keeps the LZ77
factorization of what it has seen, finds the earlier occurrences of the
current phrase, and predicts the symbol that most often followed them.

> **Theorem** (Kosoy I, Thm 4.6; Avnery, Thm 5). On every sequence of length
> `n ≥ 1` with `z` LZ77 phrases, LZP and LZM make at most `z (log₂ n + 1)`
> mistakes.

Automatic sequences, Sturmian words and most morphic sequences have
`z = O(log n)`, so the theorem promises `O(log² n)` mistakes in total: the
error rate goes to zero. Avnery's contribution is that the predictor's whole
state can be a run-length encoded BWT of the reversed history, updated in
`O(log r)` time per symbol with `r = O(z log z log n)` runs.

## Results

Release build, one core. Every row was produced by running the predictor
online from an empty state; `n` is the prefix length.

| sequence | family | n | z | LZP mistakes | LZM mistakes | bound | BWT runs | state | ns/symbol (LZP, LZM) |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| constant | periodic | 10^4 | 2 | 1 | 1 | 29 | 1 | 1 KiB | 323, 169 |
|  |  | 10^6 | 2 | 1 | 1 | 42 | 1 | 1 KiB | 280, 155 |
|  |  | 10^8 | 2* | 1 | 1 | 55 | 1 | 1 KiB | 247, 179 |
| period 7 | periodic | 10^4 | 7 | 8 | 8 | 100 | 7 | 1 KiB | 559, 661 |
|  |  | 10^6 | 7 | 8 | 8 | 147 | 7 | 1 KiB | 550, 256 |
|  |  | 10^8 | 7* | 8 | 8 | 193 | 7 | 1 KiB | 532, 257 |
| Thue-Morse | 2-automatic | 10^4 | 26 | 102 | 102 | 371 | 35 | 5 KiB | 685, 421 |
|  |  | 10^6 | 40 | 227 | 245 | 837 | 57 | 5 KiB | 799, 456 |
|  |  | 10^8 | 53* | 388 | 430 | 1461 | 75 | 8 KiB | 748, 510 |
| period-doubling | 2-automatic | 10^4 | 26 | 135 | 136 | 371 | 23 | 2 KiB | 479, 262 |
|  |  | 10^6 | 39 | 317 | 318 | 816 | 37 | 5 KiB | 690, 365 |
|  |  | 10^8 | 52* | 561 | 562 | 1434 | 51 | 5 KiB | 735, 501 |
| Rudin-Shapiro | 2-automatic | 10^4 | 43 | 161 | 157 | 614 | 59 | 5 KiB | 769, 403 |
|  |  | 10^6 | 70 | 427 | 421 | 1465 | 99 | 9 KiB | 793, 542 |
|  |  | 10^8 | 95* | 778 | 770 | 2620 | 137 | 15 KiB | 797, 499 |
| paperfolding | 2-automatic | 10^4 | 34 | 129 | 129 | 486 | 48 | 5 KiB | 749, 479 |
|  |  | 10^6 | 55 | 283 | 283 | 1151 | 76 | 8 KiB | 760, 494 |
|  |  | 10^8 | 74* | 458 | 458 | 2041 | 100 | 10 KiB | 775, 511 |
| Cantor | 3-automatic | 10^4 | 18 | 18 | 46 | 257 | 32 | 2 KiB | 465, 274 |
|  |  | 10^6 | 26 | 26 | 92 | 544 | 48 | 5 KiB | 693, 505 |
|  |  | 10^8 | 35* | 35 | 170 | 965 | 65 | 8 KiB | 771, 509 |
| Fibonacci | Sturmian, morphic | 10^4 | 19 | 75 | 76 | 271 | 19 | 2 KiB | 553, 324 |
|  |  | 10^6 | 29 | 184 | 185 | 607 | 29 | 2 KiB | 497, 336 |
|  |  | 10^8 | 38* | 327 | 328 | 1048 | 37 | 5 KiB | 684, 438 |
| Sturmian √2-1 | Sturmian, morphic | 10^4 | 12 | 35 | 36 | 171 | 11 | 1 KiB | 486, 228 |
|  |  | 10^6 | 17 | 72 | 73 | 356 | 17 | 2 KiB | 530, 263 |
|  |  | 10^8 | 22* | 121 | 122 | 607 | 21 | 2 KiB | 541, 316 |
| Sturmian e-2 | Sturmian, not morphic | 10^4 | 13 | 35 | 33 | 186 | 12 | 1 KiB | 500, 305 |
|  |  | 10^6 | 18 | 70 | 68 | 377 | 16 | 1 KiB | 526, 305 |
|  |  | 10^8 | 21* | 97 | 96 | 579 | 20 | 2 KiB | 528, 313 |
| Tribonacci | morphic | 10^4 | 17 | 37 | 46 | 243 | 25 | 2 KiB | 705, 262 |
|  |  | 10^6 | 25 | 86 | 97 | 523 | 36 | 5 KiB | 867, 348 |
|  |  | 10^7 | 28 | 111 | 123 | 679 | 43 | 5 KiB | 854, 449 |
| Chacon | morphic | 10^4 | 25 | 72 | 73 | 357 | 31 | 2 KiB | 463, 340 |
|  |  | 10^6 | 37 | 156 | 157 | 774 | 47 | 5 KiB | 689, 502 |
|  |  | 10^7 | 44 | 211 | 212 | 1067 | 55 | 6 KiB | 763, 464 |
| quadratic growth | morphic, z = Θ(√n) | 10^4 | 143 | 417 | 281 | 2043 | 280 | 31 KiB | 959, 645 |
|  |  | 10^6 | 1416 | 4236 | 2827 | 29639 | 2826 | 294 KiB | 1494, 745 |
|  |  | 10^7 | 4474 | 13410 | 8943 | 108510 | 8942 | 1015 KiB | 1709, 921 |
| Champernowne (base 2) | control | 10^4 | 832 | 4788 | 4707 | 11887 | 3902 | 289 KiB | 1795, 1288 |
|  |  | 10^6 | 49144 | 432475 | 433813 | 1028661 | 277836 | 25123 KiB | 3241, 3244 |
| random bits | control | 10^4 | 836 | 4961 | 4950 | 11945 | 5034 | 426 KiB | 1914, 1347 |
|  |  | 10^6 | 53522 | 499128 | 499170 | 1120299 | 500332 | 37198 KiB | 5639, 4437 |

`z*`: beyond 10⁷ symbols the phrase count is the predictor's own; up to 10⁷ it
is checked against an independent suffix-automaton factorization. The bound
was asserted at every row. The full table, with every prefix length and the
error rates, is in [RESULTS.md](RESULTS.md).

What the numbers show:

* **The guarantee holds, with room to spare.** On every structured sequence
  the mistakes are at most 40% of the bound, and they grow like `log² n`:
  Thue-Morse costs 102, 227 and 388 mistakes at 10⁴, 10⁶ and 10⁸ symbols. At
  10⁸ symbols the error rate is below 10⁻⁵ on every sequence.
* **Periodic sequences are learned outright**: one mistake for a constant,
  eight for period 7, for ever.
* **The state is tiny.** The whole history of 10⁸ symbols is held in 20–137
  BWT runs (2–15 KiB). On structured sequences the number of runs stays
  within a factor 2 of `z`, far below the `O(z log z log n)` worst case of
  Avnery's Lemma 20.
* **Time per symbol does not grow with `n`**: roughly 0.25–0.85 µs for LZP
  and 0.2–0.5 µs for LZM on the low-complexity sequences, i.e. 1–5 million
  symbols per second on one core. The code has not been tuned for speed.
* **LZM is not simply a weaker LZP.** On most sequences the two are within
  about 10% of each other, in either direction. They part where ties are
  frequent: on the Cantor word LZP makes exactly one mistake per phrase (35)
  and LZM five times as many (170), while on the quadratic-growth word LZM
  makes a third fewer.
* **The bound is only as good as `z`.** The quadratic-growth word is morphic
  but has `z = Θ(√n)`, and its error rate only falls like `1/√n`. The controls
  (random bits; the Champernowne word, which is deterministic but contains
  every block) have `z = Θ(n / log n)`: both predictors are at chance on
  them, as they must be.

Reproduce with `cargo run --release --bin lzp_report -- --max-exp 8 --verify-exp 7`.

## How it is checked

The efficient predictors are never trusted on their own. They are compared,
round by round, with slow implementations written directly from the
definitions and sharing no code with them.

| What | Against | Coverage |
|---|---|---|
| Votes and prediction of `RlbwtLzp` at every round | `DefinitionLzp`: refactorize the history from scratch, find all earlier occurrences of the last phrase by brute force | every binary word of length 15, ternary 9, 4 letters 7, 5 letters 6 (and all their prefixes); with a declared alphabet, binary 12 and ternary 8; 19 structured and 9 unstructured families at n ≈ 250; 600 random words |
| Maintained BWT, sentinel row, suffix-array interval | brute-force suffix sort of the reversed history | same inputs, every round |
| Phrase count and phrase length | independent LZ77 (definition; suffix automaton for long inputs) | same inputs, every round; structured families to n = 150 000, unstructured ones to n = 20 000 |
| Votes and prediction on long inputs | `VoterListLzp` (explicit voter list) | all structured families to n = 150 000, seven of them to n = 4 000 000 (`--ignored`) |
| `BTreeRle` queries (`rank`, `C_L`, `lf`, `get`, runs) | `NaiveRle` (a plain `Vec`) | random, run-extending, end-only and single-position insertion patterns, fan-outs 4–32, alphabets up to `u32::MAX`; tree invariants after every insertion |
| `candidate` (range majority) | exact majority by counting | every range `[a, b)` of strings built by 500 insertions, fan-outs 4–32 |
| LZM is majority-respecting (Avnery Def. 4) | exact votes | every binary word of length 14, ternary 9, 4 letters 7; all families to n = 100 000 |
| **Mistake bound** `z (log₂ n + 1)`, asserted after every symbol | — | every binary word up to length 20, ternary to 12, 4/5/6 letters to 9/8/7, for LZP and LZM; and every run above |

Small fan-outs (4–7) are used throughout the tests so that node splits,
multi-level trees and label reassignment happen on short inputs.

**Do the tests have teeth?** `examples/mutation_testing.rs` injects 32
deliberate one-line bugs, one at a time — off-by-one errors in `rank`, in the
sentinel shift and in the interval update, stale tree summaries, a wrong split
order, broken labels, wrong cancellation, and three bugs in the test oracles
themselves — and re-runs a fast subset of the tests. All 32 are caught.

Run everything with `cargo test` (about two minutes), and the long comparison
with `cargo test --test lzp_equivalence -- --ignored`.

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
| Kosoy I App. G; II Ex. D.2 | automatic, morphic, Sturmian test sequences | `seq.rs` |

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
* **Not implemented:** the alphabet-indexed structure for small fixed
  alphabets (Avnery §3.2, Lemma 13), and prediction caching (§2.2).
* **Choices the papers leave open.** LZP breaks ties towards the smallest
  symbol; with `RlbwtLzp::with_alphabet(σ)` this makes it Kosoy's
  Algorithm 7 exactly. When LZM has no candidate it predicts the most recent
  symbol. Before the first symbol of an undeclared alphabet there is no
  prediction, which counts as a mistake.

## Using it

```rust
use strpred::lzp::RlbwtLzp;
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
```

Symbols are `u32`; the alphabet does not have to be declared. See
`examples/quickstart.rs`.

## Layout

```
src/predictor.rs     the Predictor trait and the mistake-counting harness
src/lzp/rlbwt.rs     RLBWT-LZP and RLBWT-LZM (Avnery, Algorithms 1 and 2)
src/lzp/reference.rs LZP from the definition (test oracles)
src/rle/btree.rs     the dynamic run-length string: B+-trees, labels, majority
src/rle/mod.rs       the IncrementalRle / AugmentedRle interface, NaiveRle
src/lz77.rs          LZ77 factorization (test oracle)
src/bwt.rs           brute-force BWT (test oracle)
src/seq.rs           exact sequence generators
src/bin/lzp_report.rs  the experiments
tests/               differential, exhaustive and bound tests
```

`unsafe` is forbidden crate-wide (`#![forbid(unsafe_code)]` and
`[lints.rust] unsafe_code = "forbid"`), and there are no dependencies.

## Next

1. **TP** (Kosoy II §3): sequences generated by an automaton reading the
   position least-significant digit first, in a fixed base `k`. The proof
   gives explicit constants, so its mistake bound can be asserted the same way.
2. **P³** (Kosoy III §4): several bases at once (layered zipline programs).
   `P³({k})` must agree with TP except at the positions `kʲ`.
3. A deterministic weighted-majority vote over LZP and P³, which keeps the
   better of the two guarantees up to a constant factor.
4. Speed: queries that do not build root-to-leaf paths, shared lookups across
   the symbols of a prediction, and counting votes by scanning the runs of
   the interval so that LZP stops paying for the alphabet size.
5. Towards forecasting benchmarks: quantization of real-valued series,
   multi-step forecasts by rolling a clone of the predictor forward (the
   predictors are `Clone` and their state is small), and vote counts as
   probabilities. Noise is outside the current theory: on a sequence with
   noise `z` grows linearly and the bound says nothing.
