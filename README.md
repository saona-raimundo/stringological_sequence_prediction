# strpred — stringological sequence prediction

[![Download](https://img.shields.io/crates/d/strpred)](https://crates.io/crates/strpred)
[![License](https://img.shields.io/crates/l/strpred)](https://github.com/saona-raimundo/stringological_sequence_prediction)
[![Docs](https://docs.rs/strpred/badge.svg)](https://docs.rs/strpred/)
[![Crate](https://img.shields.io/crates/v/strpred.svg)](https://crates.io/crates/strpred)

Online next-symbol predictors with **provable mistake bounds** on highly
repetitive sequences, in safe Rust with no dependencies.

The algorithms come from

* V. Kosoy, *Stringological sequence prediction I–III*
  ([arXiv:2603.26852](https://arxiv.org/abs/2603.26852),
  [2607.17369](https://arxiv.org/abs/2607.17369),
  [2609.19940](https://arxiv.org/abs/2609.19940)), and
* O. Avnery, *Efficient Lempel-Ziv Prediction with the Run-Length BWT*
  ([arXiv:2611.01874](https://arxiv.org/abs/2611.01874)).

One predictor, ACP, is our own. It is made from ideas of Kosoy II and of M. G.
Mayer, *Copying along Arithmetic Progressions Cannot Simulate Interleaving
with Polylogarithmic Loss* ([arXiv:2611.20980](https://arxiv.org/abs/2611.20980)).

Those papers are theory only. This crate is an implementation that stays as
close to them as possible, built to answer one question first: **do the
guarantees show up in practice on noiseless deterministic sequences?**

They do ([Results](#results)). The next question is what is left of them
when a few symbols are wrong: [NOISE.md](NOISE.md) measures it, and adds a
predictor that is made for that case. And the one after: what a network
that is *trained* buys over predictors that are not, and what it costs.
[NEURAL.md](NEURAL.md) puts them next to the Transformer of *Learning
Universal Predictors* (Grau-Moya et al., ICML 2024), in the design of that
paper.

**⚠ Notice:** This is an AI-coder project, i.e.: the AI is the main coder,
while I set the research direction.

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

## The claims

A predictor reads a sequence one symbol at a time; before each symbol it
guesses it. Nothing is assumed about the sequence and nothing is random. Each
predictor comes with a theorem of the form: *if the sequence is simple in a
specific sense, the number of wrong guesses is small* — for the classical
families below, polylogarithmic in the length, so that the error rate goes to
zero.

**LZP and LZM** look at the past. They keep the LZ77 factorization of what
they have seen, find the earlier occurrences of the current phrase, and
predict the symbol that most often followed them.

> **Theorem** (Kosoy I, Thm 4.6; Avnery, Thm 5). On every sequence of length
> `n ≥ 1` with `z` LZ77 phrases, LZP and LZM make at most `z (log₂ n + 1)`
> mistakes.

Automatic sequences, Sturmian words and most morphic sequences have
`z = O(log n)`. Avnery's contribution is that the predictor's whole state can
be a run-length encoded BWT of the reversed history, updated in `O(log r)`
time per symbol with `r = O(z log z log n)` runs.

**TP** looks at the position. It assumes that the symbol at position `t` is
computed from the base-`k` digits of `t` by a small automaton that reads them
from the least significant one, and it learns that automaton. Positions that
share their `m` lowest digits leave the automaton in the same state, so TP
groups the residues modulo `k^m` whose subsequences
`x[q], x[q + k^m], x[q + 2k^m], …` agree on everything seen so far, and lets
the groups that are compatible with the current position vote.

> **Theorem** (Kosoy II, Thm 3.4 and Lemma A.8, with the constants of the
> proof). If an automaton with `s` states computes the first `n ≥ 2` symbols
> from `M = ⌈log_k n⌉` base-`k` digits of the position, least significant
> first, then TP makes at most `(M + 1) + M (3 k s log₂(k s) + s)` mistakes
> and keeps at most `s` states per digit.

**P³** drops the fixed base. Given a set `R` of *arities*, it keeps TP's
tables along every chain of moduli `1 | r₁ | r₁r₂ | …` with `rᵢ ∈ R` that is
still affordable, and combines the forecasts of the chains in a weighted vote.
It is made for sequences generated by a *layered zipline program*: an
automaton over a mixed-radix number system whose radices come from `R` in any
order, with a different transition table at every digit.

> **Theorem** (Kosoy III, Thm 17 and Lemma 44). If a layered zipline program
> of width `s` with arities in `R` generates the first `n ≥ 2` symbols, then
> P³ makes `O(r log r · (s + σ) log(r (s + σ)) · log n · log(r n))` mistakes,
> where `r = max R` and `σ` is the size of the alphabet, and it keeps fewer
> than `4 (s + σ)` states per modulus.

**ACP** looks at the past again, for copies along arithmetic progressions:
equations `x[σ + a t] = x[σ' + b t]` for `t = 0, 1, …, ℓ - 1`, whose *source*
moves by `a` while their *target* moves by `b`. With `a = b = 1` an equation
copies a substring, as LZ77 does. `x[2t] = x[t]` and `x[4t + 1] = x[2t + 1]`
are two of the three equations that make the Thue-Morse sequence; `(2, 2)`
copies within two interleaved sequences and `(12, 12)` within the columns of
records of 12 symbols. ACP is given a finite set of step pairs `(a, b)` and
follows all equations with these steps at once. Each votes for the next
symbol with a weight; one that is wrong is dropped, and its weight is shared
among those that were right. After a mistake, all equations start that would
have been right.

> **Theorem** (proved in `src/acp/mod.rs`, after Kosoy II, Thm 4.11). Let `l`
> literals and `e` equations with steps among the `p` pairs of ACP determine
> the first `n < 2²⁸` symbols, each equation copying from earlier positions.
> Then the number `M` of mistakes satisfies
> `M ≤ l + e (1 + log₂(p M (n + 1)))`.

One theorem covers several classes, and sequences that are made of pieces
from different ones:

* the LZ77 phrases of a sequence are such literals and equations, with steps
  `(1, 1)`;
* a synchronous zipline program `P` gives `|P|` of them, with equal steps
  `(d, d)` (Kosoy II, Prop. 4.9): interleaved sequences and records;
* the class of P³: with the steps `(d, d)` for the products `d` of the arities
  in `R`, at most `r ⌈log₂ n⌉ (s + σ)` of them for `s = LZLC_R` (Kosoy III,
  Cor. 12), so `O(r (s + σ) log² n)` mistakes, as Kosoy notes for ARC-MUWU
  after Thm 17. That is less than the bound of P³ by logarithmic factors;
* a `k`-automatic sequence whose `k`-kernel has `s` elements has `s (k - 1) +
  1` literals and as many equations, with steps `(kⁱ, kʲ)`, for every prefix
  (Proposition 2 in `src/acp/mod.rs`): `O(s k log n)` mistakes, in any base
  whose powers are among the steps, and wherever the sequence starts;
* a zipline program whose arities are powers of one integer, synchronous or
  not, has `2 |P|` (Mayer, Remark A.6).

The limit of the idea is in Mayer's paper too. With *all* steps, `l + e` can
be as small as the arithmetic repetition complexity `ARC`, and that is at
most `2 n^(1/4)` times the size of the smallest zipline program; but the
exponent `1/4` cannot be improved (Thm 1.1 and Cor. 1.3). So no predictor
whose guarantee goes through `ARC` is within polylogarithmic factors of the
smallest zipline program on every sequence. And ACP keeps the whole history,
where TP and P³ keep a state of polylogarithmic size on their classes: that,
and no smaller number of mistakes, is what Kosoy III adds to ARC-MUWU.

By default ACP has 323 pairs: all `(a, b)` in which `a` divides `b ≤ 32`; the
pairs of powers of one base up to 4 096, for every base up to 16; and `(d, d)`
for the products `d ≤ 4 096` of twos and threes. Its equations have a budget of
memory. On a sequence that it does not understand it runs into that budget,
and then drops its longest steps, for which the theorem holds no more.
**LZ-ACP** is ACP for the pair `(1, 1)` alone, on the run-length BWT of Avnery:
a second Lempel-Ziv predictor, with the bound above for the phrases.

**BM**, Berlekamp-Massey, is the one predictor here that has nothing to do
with the papers. The head-to-head of [BENCHMARKS.md](BENCHMARKS.md) found a class
of simple sequences on which all of the above are at chance, the outputs of
shift registers, and a classical algorithm that learns them. BM reads the
symbols as elements of a prime field, keeps the shortest linear recurrence
`s(t) = c₁ s(t-1) + … + c_L s(t-L)` that produces everything seen so far
(Massey 1969), and predicts what that recurrence gives next. The smallest
such `L` is the *linear complexity* of the sequence.

> **Theorem** (from Lemma 1 of Massey 1969; proved in `src/bm.rs`). On a
> sequence of linear complexity `L`, BM makes at most `2 L` mistakes, all of
> them among the first `2 L` symbols. If it may only keep a register of at
> most `c` cells — its state is then `O(c)` field elements on every
> sequence — the same holds whenever `L ≤ c`; and if the sequence obeys a
> recurrence of length `L ≤ c` only from position `m` on, it makes at most
> `m + 2 c + 2 L + 1` mistakes.

**WM**, the weighted majority vote, does not look at the sequence itself: it
runs other predictors, its *experts*, and lets them vote. An expert that has
been wrong `m` times so far votes with the weight `2^(-m)`, and the symbol
with the largest total weight is predicted.

> **Theorem** (Littlestone and Warmuth 1994; for two experts, a direct
> argument given in `src/wm.rs`). If one of `N` experts makes `m` mistakes on
> a sequence, the vote over them makes at most `2.41 (m + log₂ N)` mistakes
> on it; with two experts, at most `2 m + 1`.

So the vote over LZP and P³ makes at most `2 min(z (log₂ n + 1), B) + 1`
mistakes on a sequence on which P³ is guaranteed `B`: it has the better of
the two guarantees on every sequence, up to the factor 2. With BM as a third
expert it makes at most `2.41 (min(z (log₂ n + 1), B, 2 L) + log₂ 3)`.

**Tolerant** is for sequences in which a few symbols are wrong. All the
theorems above are about the sequence as it is, and one changed symbol in a
hundred leaves little of them. `Tolerant` runs copies of another predictor,
its *base*, that disagree about which of the observed symbols to believe.
When a copy that has been guessing right is contradicted, it splits in two:
one takes the symbol as it is, the other takes its own guess instead, as if
the symbol were noise. The copies vote, each with a weight that is divided
by four or more whenever it is contradicted, and only the 16 heaviest are
kept.

> **Theorem** (after Ben-David, Pál and Shalev-Shwartz 2009; proved in
> `src/noise.rs`). On every sequence on which its base makes `M` mistakes,
> the tolerant predictor makes at most `3.3 M + 3.3`, however many copies it
> keeps. If it keeps all of them, and the sequence differs at `k` positions
> from one on which the base makes `m` mistakes — each of them a position
> that the base guesses right after eight right guesses in a row — it makes
> at most `5.8 (m + k) + 1.7 log₂(m + k + 1)`.

With LZP as the base, `m ≤ z (log₂ n + 1)` for the phrases of the sequence
*without* its noise. The second half of the theorem is not proved for 16
copies; what they do is measured below.

## Results

Release build, one core. Every number was produced by running the predictor
online from an empty state. All tables, with every prefix length, are in
[RESULTS.md](RESULTS.md).

### Which predictor handles what

Mistakes on the first 65 536 symbols (4 096 for the random bits) of twelve
sequences; `z` is the number of LZ77 phrases. TP is run in bases 2, 3 and 6,
P³ over the arities {2, 3}, ACP with its default steps, which were chosen with
most of these sequences in view, and the last column is the weighted majority
vote over LZP and P³. A cell `stopped at t (p% wrong)` means that after
`t` symbols TP held more than 200 states for one digit — which proves that no
automaton with 200 states computes that prefix in that base (Kosoy II,
Lemma A.8) — having mispredicted `p`% of the symbols until then.

| sequence | structure | n | z | LZP | TP(2) | TP(3) | TP(6) | P³({2,3}) | ACP | vote |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | periodic | 65536 | 7 | 8 | 143 | 171 | 249 | 86 | 9 | 9 |
| Fibonacci | Sturmian | 65536 | 23 | 113 | stopped at 57978 (2% wrong) | stopped at 34901 (4% wrong) | 1589 | 1688 | 59 | 113 |
| Thue-Morse | 2-automatic | 65536 | 32 | 149 | 32 | stopped at 2540 (45% wrong) | stopped at 64769 (6% wrong) | 70 | 7 | 72 |
| Rudin-Shapiro | 2-automatic | 65536 | 54 | 255 | 67 | stopped at 2367 (49% wrong) | stopped at 11233 (25% wrong) | 164 | 16 | 167 |
| Cantor | 3-automatic | 65536 | 21 | 21 | stopped at 44245 (2% wrong) | 21 | 98 | 41 | 7 | 23 |
| digit sum base 6, mod 2 | 6-automatic | 65536 | 19 | 50 | stopped at 2793 (45% wrong) | stopped at 7147 (22% wrong) | 46 | 50 | 14 | 51 |
| Example D.1, v_8 | small automaton, digits read right to left | 65536 | 484 | 2079 | 84 | stopped at 5134 (20% wrong) | stopped at 39427 (6% wrong) | 348 | 27 | 348 |
| Example D.1, u_8 | small automaton, digits read left to right | 65536 | 17 | 25 | stopped at 32969 (2% wrong) | stopped at 8807 (12% wrong) | stopped at 32965 (8% wrong) | 230 | 11 | 25 |
| random automaton, base 2, 8 states | automaton, digits read right to left | 65536 | 214 | 888 | 109 | stopped at 3627 (31% wrong) | stopped at 20577 (13% wrong) | 291 | 142 | 297 |
| mixed radix 2, 3, 2, 3, ..., width 6 | layered zipline program | 65536 | 329 | 1464 | stopped at 4004 (27% wrong) | stopped at 4574 (25% wrong) | 149 | 239 | 259 | 245 |
| mixed radix, irregular 2s and 3s, width 6 | layered zipline program | 65536 | 340 | 1493 | stopped at 5357 (24% wrong) | stopped at 3972 (27% wrong) | 797 | 242 | 243 | 243 |
| random bits | control | 4096 | 385 | 2008 | stopped at 2372 (49% wrong) | stopped at 2304 (50% wrong) | stopped at 2305 (50% wrong) | 2082 | 2041 | 2013 |

* **Each theorem holds where it applies, and each predictor is the right one
  somewhere.** LZP needs 8 mistakes for a periodic sequence and 113 for the
  Fibonacci word, where the digit-based predictors need 86 to 1 688. TP in the
  right base needs 32 mistakes for Thue-Morse and 67 for Rudin-Shapiro, a
  quarter of LZP's. On the word `v_8` of Kosoy II, Example D.1, which has a
  small right-to-left automaton but 484 LZ77 phrases, TP makes 84 mistakes and
  LZP 2 079; on its counterpart `u_8`, built the same way from the other end
  of the digits, it is the other way round: 25 for LZP, while TP gives up.
* **The base matters for TP**, as Example D.2 of Kosoy II says it must. In
  base 3, TP is still at chance on Thue-Morse (45% wrong) when its state
  passes 200 states per digit, after 2 540 symbols.
* **P³ does not need the base.** Over {2, 3} it is never stopped, and on
  every row that some TP handles it makes at most 4.2 times the mistakes of
  the best one (70 against 32 on Thue-Morse, 41 against 21 on the Cantor
  word, 50 against 46 on the base-6 digit sum, 348 against 84 on `v_8`).
* **Mixed radices need P³.** When the radices 2 and 3 alternate regularly,
  pairs of digits are base-6 digits and TP in base 6 applies (149 mistakes;
  P³ 239). When they come in an irregular order no fixed base fits: TP(6)
  makes 797 mistakes, LZP 1 493, P³ 242. Over eight random programs of each
  kind ([RESULTS.md](RESULTS.md)), P³ stays between 211 and 314 mistakes
  whatever the order; TP(6) makes 136 to 152 when the radices alternate and
  121 to 1 071 when they do not, depending on how many powers of 6 are
  partial products of the radices. ACP, below, learns these sequences too.
* **ACP, which is told nothing, makes fewer mistakes than both LZP and P³ on
  eight of the eleven that are not random**, and at most 20 more on the others:
  the steps they need, 1, powers of 2, 3 and 6 and products of 2 and 3, are
  among its own ([below](#acp)).
* **Nobody predicts random bits**: every predictor is at chance on the control.
* **The vote gets the best of both.** It makes 9 mistakes on the periodic
  sequence (LZP 8, P³ 86), 113 on the Fibonacci word (LZP 113, P³ 1 688), 72
  on Thue-Morse (P³ 70, LZP 149), 348 on `v_8` (P³ 348, LZP 2 079) and 243 on
  the irregular mixed-radix sequence (P³ 242, LZP 1 493). On every row of
  this table and on the sixteen random mixed-radix programs of
  [RESULTS.md](RESULTS.md) it is at most 10 mistakes above the better of its
  two experts; its guarantee would allow it twice that expert's count, plus
  one.

Reproduce with `cargo run --release --bin digits_report` (five and a half
minutes).

### TP on sequences that are automatic in its base

`s` is the number of states of the generating automaton; the bound is that of
the theorem above; "states per digit" is the largest number of states TP held
for one digit; the state is measured in the encoding of the paper (§A.3.4).

| sequence | k | s | mistakes at n = 10³ | 10⁴ | 10⁵ | 10⁶ | 10⁷ | bound at 10⁷ | states per digit | state at 10⁷ | ns/symbol at 10⁷ |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 2 | 2 | 20 | 28 | 34 | 40 | 48 | 649 | 2 | 1403 bits | 599 |
| Rudin-Shapiro | 2 | 4 | 37 | 53 | 70 | 87 | 103 | 1849 | 4 | 2673 bits | 641 |
| paperfolding | 2 | 4 | 19 | 26 | 33 | 39 | 46 | 1849 | 4 | 2675 bits | 650 |
| Cantor | 3 | 2 | 13 | 17 | 21 | 25 | 30 | 744 | 2 | 937 bits | 408 |
| digit sum base 10, mod 7 | 10 | 7 | 133 | 195 | 257 | 319 | 381 | 9067 | 7 | 2617 bits | 289 |
| random automaton, 20 states | 2 | 20 | 103 | 199 | 303 | 404 | 493 | 15832 | 16 | 9587 bits | 693 |
| random automaton, 12 states | 3 | 12 | 125 | 209 | 281 | 371 | 436 | 8571 | 12 | 5512 bits | 481 |

* **The guarantee holds with a factor 13 to spare or more**: the mistakes are
  between 1.6% and 7.4% of the bound in every row of the full table.
* **The growth is logarithmic**, as the theorem says: a constant number of
  mistakes per decade, the same from 10⁶ to 10⁷ as from 10³ to 10⁴ (6 to 8 for
  Thue-Morse, 16 or 17 for Rudin-Shapiro, 62 for the base-10 digit sum).
* **TP finds the automaton.** It never holds more states per digit than the
  generating automaton has, which is Lemma A.8; for the classical sequences
  it holds exactly as many, and 16 for the random automaton with 20 states.
* **The state is a few kilobits.** Ten million symbols of the Thue-Morse
  sequence are summarized in 1 403 bits.
* **Time**: 0.2 to 0.7 µs per symbol.

### P³ on sequences of small layered zipline complexity

`s` bounds the width of a layered zipline program for the sequence over the
arities `R` (for a `k`-automatic sequence with `k` a product of arities,
`k / 2` times the size of the automaton, by Corollary 15 of Kosoy III).
"Capacity" is the number of states P³ allows per modulus at the end, after
the given number of restarts; Lemma 44 says that it stays below `4 (s + σ)`.

| sequence | R | s | mistakes at n = 10³ | 10⁴ | 10⁵ | 10⁶ | restarts | capacity | 4(s+σ) | moduli at 10⁶ | µs/symbol at 10⁶ |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | {2,3} | 2 | 46 | 60 | 74 | 86 | 2 | 4 | 16 | 26 | 7.2 |
| Cantor | {2,3} | 2 | 21 | 31 | 41 | 56 | 2 | 4 | 16 | 45 | 15.0 |
| digit sum base 6, mod 2 | {2,3} | 6 | 32 | 43 | 52 | 60 | 2 | 4 | 32 | 32 | 11.2 |
| digit sum base 10, mod 4 | {2,5} | 20 | 63 | 82 | 100 | 118 | 3 | 8 | 96 | 31 | 11.7 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 89 | 117 | 158 | 192 | 3 | 8 | 24 | 24 | 5.7 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 164 | 265 | 349 | 418 | 4 | 16 | 40 | 25 | 9.8 |
| Rudin-Shapiro | {2,3,5} | 4 | 136 | 190 | 243 | 296 | 3 | 8 | 24 | 37 | 10.0 |

* **Slow growth.** The mistakes grow by a roughly constant or shrinking
  amount per decade: 12 to 14 for Thue-Morse, 53 or 54 for Rudin-Shapiro over
  three arities. At 10⁶ symbols the error rate is between 6·10⁻⁵ and 4·10⁻⁴.
* **Not knowing the base costs a factor 2 to 3.5**: at 10⁶ symbols, 86
  mistakes against TP's 40 on Thue-Morse, 56 against 25 on the Cantor word,
  and 296 against 87 on Rudin-Shapiro when the arities are {2, 3, 5}.
* **The capacity settles early and low**: after 2 to 4 restarts, all within
  the first thousand symbols, at 8% to 40% of the `4 (s + σ)` that Lemma 44
  allows.
* **The explicit bound is very loose.** The bound of Lemma 57, asserted at
  every row, is between 3.8·10⁵ and 2.8·10⁶ at `n = 10⁶`: 4 500 to 15 000
  times the measured number of mistakes, and for four of the seven sequences
  still larger than `n` itself. The experiments confirm the shape of the
  theorem, not its constants.
* **Time**: 6 to 15 µs per symbol at 10⁶ symbols, about two thirds of it in
  the vote, which is evaluated at every round in certified fixed-point
  arithmetic over all chains of moduli. Nothing has been tuned for speed.

### The vote over LZP and P³

One run of the vote per sequence: the mistakes of its two experts and its
own at the end of the run, what the theorem guarantees then (`2 min + 1`),
and how far the vote was above the better expert after 10³, 10⁴, … symbols.

| sequence | n | LZP | P³({2,3}) | vote | guaranteed at most | vote − better expert, at 10³, 10⁴, … | µs/symbol |
|---|--:|--:|--:|--:|--:|---|--:|
| period 7 | 10⁶ | 8 | 88 | 9 | 17 | 1, 1, 1, 1 | 71.4 |
| Fibonacci | 10⁵ | 124 | 2130 | 124 | 249 | 0, 0, 0 | 443.8 |
| Thue-Morse | 10⁶ | 227 | 86 | 88 | 173 | 2, 2, 2, 2 | 8.4 |
| Rudin-Shapiro | 10⁶ | 427 | 208 | 211 | 417 | 0, 3, 3, 3 | 9.2 |
| Example D.1, v_10 | 10⁶ | 9786 | 827 | 827 | 1655 | 0, 0, 0, 0 | 14.6 |
| random automaton, base 2, 8 states | 10⁶ | 1501 | 379 | 385 | 759 | 6, 6, 6, 6 | 10.4 |
| mixed radix, irregular 2s and 3s, width 6 | 10⁶ | 2449 | 300 | 303 | 601 | 3, 3, 3, 3 | 15.4 |

* **The vote stays within a handful of mistakes of the better expert**, at
  every length and on every sequence: 0 to 6 more, where its guarantee
  `2 min + 1` allows twice the better expert's count. The distance is
  settled within the first 10⁴ symbols and does not grow after that.
* **It is not told which expert to trust, and it may change its mind.** On
  Rudin-Shapiro LZP is ahead after 10³ symbols (87 mistakes against 98) and
  P³ from 10⁴ on; the vote makes 87, then stays 3 above P³. On `v_10`, where
  LZP ends with 9 786 mistakes and P³ with 827, the vote makes 827.
* **The price is time.** The vote runs both experts on every symbol: 8 to 15
  µs per symbol where P³ is at home, but 71 µs on the periodic sequence and
  444 µs on the first 10⁵ symbols of the Fibonacci word, where P³ loses. P³
  is slowest exactly on the sequences it cannot predict, because its capacity
  keeps doubling; this is why the Fibonacci row stops at 10⁵ symbols.

### ACP

Least, mean and largest number of mistakes on the first 65 536 symbols, over
eight random members of each class that were first looked at after the step
pairs of ACP were fixed. TP is told the base and P³ the arities, for
interleaved automata those of their number and 2; ACP is told nothing.
[RESULTS.md](RESULTS.md) has all twenty classes.

| class | LZP | TP or P³, told | LZ-ACP | ACP |
|---|--:|--:|--:|--:|
| automaton, base 2, 12 states | 475, 1 581, 3 255 | 75, 135, 195 | 456, 1 455, 2 907 | 50, 143, 371 |
| automaton, base 3, 6 states | 498, 704, 1 401 | 73, 91, 119 | 465, 663, 1 229 | 30, 97, 197 |
| automaton, base 5, 6 states | 586, 1 410, 2 010 | 98, 120, 156 | 583, 1 296, 1 794 | 158, 217, 296 |
| automaton, base 7, 6 states | 941, 1 784, 2 343 | 102, 154, 168 | 840, 1 639, 2 223 | 126, 262, 371 |
| automaton, base 10, 6 states | 798, 2 079, 2 701 | 110, 170, 202 | 757, 1 859, 2 507 | 179, 337, 437 |
| automaton, base 16, 6 states | 2 168, 3 200, 4 224 | 171, 231, 284 | 1 903, 2 765, 3 675 | 272, 447, 661 |
| automaton, base 17, 6 states | 2 229, 3 126, 3 637 | 218, 241, 268 | 1 946, 2 742, 3 274 | 1 653, 2 131, 2 552 |
| 3 automata, base 2, 4 states, interleaved | 575, 1 151, 1 956 | 261, 377, 657 | 565, 1 067, 1 798 | 62, 98, 134 |
| 12 automata, base 2, 4 states, interleaved | 7 488, 12 479, 18 283 | 1 197, 1 309, 1 449 | 5 809, 10 099, 14 677 | 486, 591, 679 |
| 40 automata, base 2, 4 states, interleaved | 18 311, 22 153, 24 257 | 5 398, 5 755, 6 175 | 14 626, 18 861, 21 021 | 4 549, 5 530, 6 431 |
| mixed radix 2 and 3, alternating, width 6 | 765, 1 227, 1 756 | 196, 231, 257 | 735, 1 141, 1 725 | 193, 237, 261 |
| mixed radix 2 and 3, irregular, width 6 | 1 095, 1 284, 1 561 | 203, 257, 289 | 1 040, 1 187, 1 407 | 218, 243, 258 |
| mixed radix 3 and 5, alternating, width 6 | 1 352, 1 582, 1 840 | 277, 297, 328 | 1 214, 1 464, 1 686 | 505, 560, 612 |
| mixed radix 5 and 7, irregular, width 6 | 1 655, 2 131, 2 452 | 329, 375, 405 | 1 549, 1 965, 2 227 | 374, 1 778, 2 668 |
| Sturmian, random slope | 29, 38, 41 | - | 27, 32, 35 | 35, 40, 43 |

* **In bases 2 and 3 and on programs of twos and threes ACP is about level
  with the predictor that is made for the class and told its parameter.** In
  bases 5 to 16 it makes between 1.4 and 2 times the mistakes of TP.
* **Interleaved sequences are where it gains most**: on twelve automata in turn
  it makes 591 mistakes on average, where P³, told 2 and 3, makes 1 309 and
  LZP 12 479.
* **Outside its steps it falls back to little more than LZ-ACP**: base 17, and
  the radices 5 and 7. `Acp::with_steps` takes other steps.
* **The classical automatic sequences have small kernels, and cost it next to
  nothing**: 7 mistakes on the first 10⁶ symbols of Thue-Morse and 16 on
  Rudin-Shapiro, all of them among the first 10³, where TP, told the base,
  makes 40 and 87.

Single sequences of other kinds, 65 536 symbols each. Most of them were on the
list on which the step pairs were chosen, so this table shows what the steps
are for, and the one above how far they reach. P³ is told the prime factors of
the number of columns, and 2; on the Tribonacci word it has 2 and 3.

| sequence | z | LZP | P³ | LZ-ACP | ACP |
|---|--:|--:|--:|--:|--:|
| Thue-Morse and Fibonacci, interleaved | 460 | 2 733 | 2 087 | 1 830 | 65 |
| periods 3, 5, 7, 11, 13, interleaved | 2 865 | 18 197 | 1 085 | 14 645 | 52 |
| a counter in records of 12 bits | 3 625 | 24 820 | 505 | 17 477 | 89 |
| a counter in records of 40 bits | 1 967 | 11 441 | 539 | 12 165 | 82 |
| binary Champernowne | 4 329 | 30 905 | 17 457 | 26 625 | 807 |
| 100 random bits, then Thue-Morse | 48 | 199 | 142 | 116 | 67 |
| Thue-Morse, Rudin-Shapiro, Fibonacci, paperfolding, a quarter each | 112 | 604 | 1 584 | 484 | 122 |
| Tribonacci | 20 | 53 | 8 138 | 54 | 81 |

* **A copy with steps `(d, d)` stays within one column of records of `d`
  symbols, or within one of `d` interleaved sequences.** The counters need no
  more than that, nor does the binary Champernowne word, whose records grow; an
  interleaving needs the steps of its sequences times `d`. Told the width, ACP
  with that one pair makes 63 and 53 mistakes on the counters in records of 12
  and 40 bits. Its default pairs, which have no `(40, 40)`, make 26 and 29
  more.
* **A sequence may start late, or change to another.** On Thue-Morse after a
  hundred random bits ACP makes 67 mistakes, 50 of them on the bits themselves,
  and P³, told base 2, makes 142. On a quarter each of four sequences it makes
  122, where LZP makes 604 and P³ 1 584.
* **It is behind LZP where its extra steps have nothing to say**, as on the
  Tribonacci word.

**LZ-ACP**, the pair `(1, 1)` alone, is a predictor for the sequences of LZP, at
0.9 to 1.4 times its time on them. Mistakes of LZP and of LZ-ACP, without and
with the extra starts of `Starts::Doubling`:

| sequence | n | LZP | LZ-ACP | doubling starts |
|---|--:|--:|--:|--:|
| Thue-Morse | 10⁴ | 102 | 57 | 57 |
|  | 10⁶ | 227 | 91 | 91 |
|  | 10⁸ | 388 | 123 | 123 |
| period-doubling | 10⁴ | 135 | 60 | 25 |
|  | 10⁶ | 317 | 118 | 38 |
|  | 10⁸ | 561 | 206 | 51 |
| Rudin-Shapiro | 10⁴ | 161 | 147 | 100 |
|  | 10⁶ | 427 | 355 | 211 |
|  | 10⁸ | 778 | 616 | 347 |
| paperfolding | 10⁴ | 129 | 107 | 76 |
|  | 10⁶ | 283 | 240 | 181 |
|  | 10⁸ | 458 | 398 | 311 |
| Cantor | 10⁴ | 18 | 20 | 27 |
|  | 10⁶ | 26 | 28 | 40 |
|  | 10⁸ | 35 | 37 | 57 |
| Fibonacci | 10⁴ | 75 | 32 | 31 |
|  | 10⁶ | 184 | 51 | 50 |
|  | 10⁸ | 327 | 70 | 69 |
| Sturmian √2-1 | 10⁴ | 35 | 33 | 19 |
|  | 10⁶ | 72 | 67 | 29 |
|  | 10⁸ | 121 | 113 | 37 |

* **On Thue-Morse and the Fibonacci word the mistakes of LZ-ACP grow like
  `log n`**: from 10⁴ to 10⁶ symbols and from there to 10⁸ it adds 34 and 32,
  and 19 and 19, where LZP adds 125 and 161, and 109 and 143. LZP forgets its
  matches at the end of every phrase; LZ-ACP goes on with those that have not
  failed, and there are one to three intervals of them.
* **On text** it makes 7% to 10% fewer mistakes than LZP, for 1.0 to 1.8 times
  the time. The files are the documents of this crate, its Rust code, and all
  versions of four of its files, at commit `193cf4a`; the table has the share of
  the bytes that was not predicted, and µs for a byte.

| file | bytes | LZP | µs | LZM | µs | LZ-ACP | µs | doubling starts | µs | every start | µs |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| documents | 301 261 | 38.19% | 7.1 | 40.85% | 1.6 | 35.32% | 10.5 | 34.64% | 19.2 | 34.31% | 36.6 |
| code | 598 117 | 29.85% | 6.6 | 31.90% | 1.5 | 26.89% | 11.9 | 25.97% | 29.9 | 25.51% | 64.2 |
| versions | 1 716 134 | 4.11% | 1.6 | 4.36% | 1.3 | 3.80% | 1.6 | 3.69% | 2.8 | 3.64% | 41.2 |

* **The price of ACP** is the whole history, 11 to 17 bytes for a symbol of an
  automatic sequence, and time on what it does not understand: 1.2 ms for a
  symbol on 65 536 random bits, where it has dropped 186 of its 323 pairs to
  stay within its budget. On automatic sequences a symbol takes 1.1 to 1.4 µs.

Reproduce with `cargo run --release --bin acp_report` (about an hour on 8 cores).

### Linear recurrences, and the vote with Berlekamp-Massey

`L` is the linear complexity of the prefix over the field of `p` elements and `2 L` the bound of Berlekamp-Massey (BM). The vote of three is over LZP, P³({2,3}) and BM with a register of at most 1 024 cells; its bound is `2.41 (min + log₂ 3)`. On the three rows with large alphabets P³ is left out and the votes are LZP alone and LZP with BM (bound `2 min + 1`). The outputs of registers and the two rows over the field of 65 521 elements are cut at 4 096 symbols: P³ takes half a millisecond per symbol on the former, and so does LZP on the latter, where every symbol is new to it. The time is for the vote with BM, experts included.

| sequence | p | n | L | LZP | P³({2,3}) | BM | 2 L | vote without BM | vote with BM | its bound | µs/symbol |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| shift register x^8 + x^4 + x^3 + x^2 + 1, period 255 | 2 | 4096 | 8 | 168 | 2408 | 6 | 16 | 170 | 8 | 18 | 541.4 |
| shift register x^16 + x^5 + x^3 + x^2 + 1, period 65 535 | 2 | 4096 | 16 | 2089 | 2058 | 6 | 32 | 2061 | 7 | 18 | 553.5 |
| random register of length 32 | 2 | 4096 | 30 | 2070 | 2044 | 28 | 60 | 2054 | 33 | 71 | 605.8 |
| random register of length 64 | 2 | 4096 | 61 | 2025 | 1998 | 66 | 122 | 2020 | 70 | 162 | 577.3 |
| random register of length 128 | 2 | 4096 | 128 | 2048 | 2018 | 121 | 256 | 2023 | 126 | 295 | 556.3 |
| random register of length 8, three symbols | 3 | 4096 | 8 | 192 | 2798 | 11 | 16 | 204 | 12 | 30 | 764.2 |
| random register of length 4, five symbols | 5 | 4096 | 4 | 58 | 780 | 7 | 8 | 59 | 10 | 20 | 1014.4 |
| t modulo 251 | 251 | 65536 | 2 | 251 | - | 3 | 4 | 251 | 3 | 7 | 46.2 |
| t² modulo 65 521 | 65521 | 4096 | 3 | 4096 | - | 5 | 6 | 4096 | 5 | 11 | 587.7 |
| Fibonacci numbers modulo 65 521 | 65521 | 4096 | 2 | 4095 | - | 2 | 4 | 4095 | 2 | 5 | 585.6 |
| Thue-Morse | 2 | 65536 | 32768 | 149 | 70 | 28348 | 65536 | 72 | 72 | 172 | 7.2 |
| Fibonacci word | 2 | 65536 | 28656 | 113 | 1688 | 11862 | 57312 | 113 | 115 | 276 | 174.2 |
| mixed radix, irregular 2s and 3s, width 6 | 2 | 65536 | 32769 | 1493 | 242 | 28181 | 65538 | 243 | 244 | 586 | 13.6 |

* **BM stays under `2 L` in every field.** 6 mistakes on the maximal-length
  registers of length 8 and 16, whose periods are 255 and 65 535; 28, 66 and
  121 on random registers of length 32, 64 and 128 — about `L`, because a
  bit that the register does not determine yet is guessed right half of the
  time; 5 on the squares and 2 on the Fibonacci numbers modulo 65 521.
* **Nothing else here predicts these sequences.** LZP has to see a whole
  period first: 168 mistakes for the register of period 255, 251 for
  `t mod 251`, and nothing right before that — every one of the first 4 096
  squares modulo 65 521 is new to it. P³ is at chance on six of the seven
  registers.
* **With BM among its experts the vote has a third class.** It makes 7 to
  126 mistakes on the registers, at most 5 more than BM, where the vote of
  LZP and P³ makes 59 to 2 061.
* **It costs nothing on the other two.** On Thue-Morse, the Fibonacci word
  and the irregular mixed-radix sequence, where BM is wrong on 18% to 43% of
  the symbols, the vote of three makes 0, 2 and 1 mistakes more than the
  vote of two.
* **BM is cheap.** On a sequence that it predicts it takes 10 to 20 ns per
  symbol. On one that it does not, its register grows to the cap of 1 024
  cells and a symbol costs 1.2 µs; without a cap the register grows with
  the sequence, 40 µs per symbol by 65 536 symbols of Thue-Morse. The times
  of the table are those of P³ and of LZP.

Reproduce with `cargo run --release --bin digits_report -- --table 6` (a
minute and a half).

### LZP and LZM at scale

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

### With a few symbols changed

Everything above is on sequences without noise. Here each symbol is replaced
by another one with probability 1% or 5%, and nothing marks the changed
ones: 168 and 837 of 16 384 symbols. The yardstick is `m + k`: the `k`
changed symbols, which nobody can foresee, plus the `m` mistakes of LZP on
the sequence without them. The tolerant LZP is `Tolerant` around LZP, with
its 16 copies. [NOISE.md](NOISE.md) has every table, the proofs, the earlier
approaches on the same noise, and the limits.

| sequence | no noise: LZP | tolerant LZP | 1% changed: `m + k` | LZP | tolerant LZP | 5% changed: `m + k` | LZP | tolerant LZP |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 116 | 117 | 284 | 1133 | 360 | 953 | 3157 | 1632 |
| Rudin-Shapiro | 187 | 186 | 355 | 1435 | 659 | 1024 | 3899 | 2493 |
| period-doubling | 150 | 75 | 318 | 1055 | 439 | 987 | 2744 | 1190 |
| Fibonacci | 84 | 85 | 252 | 931 | 377 | 921 | 2722 | 1240 |
| Tribonacci, 3 symbols | 42 | 42 | 210 | 769 | 361 | 879 | 2446 | 1180 |
| period 7 | 6 | 6 | 174 | 493 | 175 | 843 | 2025 | 846 |
| period 100, 5 symbols | 86 | 86 | 254 | 951 | 267 | 923 | 3584 | 1535 |
| mixed radix, irregular 2s and 3s, width 6 | 679 | 715 | 847 | 1802 | 1330 | 1516 | 3793 | 3111 |
| **these eight** | 1350 | 1312 | 2694 | 8569 | 3968 | 8046 | 24370 | 13227 |
| **nine other sequences** | 934 | 597 | 2446 | 6979 | 2574 | 8467 | 21354 | 11063 |

* **A changed symbol costs LZP three to seven mistakes at 1%**, and two to
  four at 5%: the symbol itself, and then the match that it broke. In all
  LZP makes 3.2 times `m + k` mistakes at 1% and 3.0 times at 5%.
* **The tolerant LZP makes 1.47 and 1.64 times `m + k`** on the eight
  sequences on which its rule and its parameters were chosen, and 1.05 and
  1.31 times on nine others. This is measured, not proved: the bound
  `5.8 (m + k)` is for a vote that keeps every copy.
* **Nothing is lost without noise**: 1 312 mistakes where LZP makes 1 350,
  and 597 for 934 on the nine others.
* **Around ACP `Tolerant` does better still** ([NOISE.md](NOISE.md) §3.8):
  2 123 mistakes at 1% and 11 704 at 5% on the eight sequences, and 2 011 and
  9 247 on the nine others. Most of these had a part in the choice of ACP's
  steps. On random members of eight classes, first looked at afterwards, it
  makes 2.1 times fewer mistakes than the tolerant LZP at 1%, but only 1.1 times
  fewer at 5%, and TP, told the base, is ahead of it on random automata.
* **Berlekamp-Massey is repaired for short registers.** Alone, it is lost
  from a changed symbol at position `t` until position `2 t`. Its tolerant
  version makes 1.0 to 1.1 mistakes for a changed symbol at 1% and 5% on
  registers of length up to 16, on average over eight seeds of the noise.
  But a register has to be found between two changed symbols: one of
  linear complexity 61 is found at 1%, and at 5% with one seed in eight.
* **TP and P³ are not repaired**, and the vote adds little to them. TP pays
  about two mistakes for a changed symbol as it is, but remembers every
  one: on Thue-Morse it holds 29 states without noise and 1 091 with 5% of
  it. P³ pays two to ten at 1%, and gets slow: over {2, 3}, the 16 384
  symbols of Thue-Morse take it 0.1 s without noise and 31 s with 5% of
  it.
* **In the vote of the crate** the tolerant LZP and the tolerant
  Berlekamp-Massey take the place of the plain ones: 361 mistakes instead
  of 1 135 on Thue-Morse at 1%, 966 instead of 7 581 on a shift register at
  5%. The tolerant ACP is worth a place next to them: on the random members of
  the eight classes the vote makes 46% fewer mistakes with it at 1%, and 8%
  fewer at 5%.
* **Against PPM-C, CTW and LZ78 on the same noisy sequences**, each with
  its best parameter for each sequence: LZP alone, which is ahead of them
  without noise, is behind the best of them on seven of the eight sequences
  at 1% and on all eight at 5%. The vote with the tolerant experts makes
  1.2 to 2.4 times fewer mistakes than the best of them at 1%, and 1.2 to
  1.5 times fewer at 5%. With the tolerant ACP as a fourth expert it makes 1.2
  to 5.3 times fewer at 1%, and 1.2 to 2.5 times fewer at 5%.
* **Against Chronos-2 and TimesFM 3.0**, asked at 1 280 positions of ten
  sequences with a window of 2 048 symbols: they make 91 and 157 mistakes
  without noise, 120 and 176 at 1%, and 175 and 257 at 5%, where the vote
  that has read the whole past makes 7, 30 and 128. At 5% that lead is one
  shift register: on the other nine sequences Chronos-2 is level with the
  vote, 111 mistakes against 118. Noise costs that model less than it
  costs the vote. With the tolerant ACP as a fourth expert the vote makes 2, 25
  and 106 mistakes at these positions, and starting afresh from the same window
  as the models 5, 27 and 111. On those nine sequences at 5% it makes 96 with the
  whole past and 101 from the window: level with Chronos-2, or a little ahead.
* **The price is 16 copies of the base**: 14 to 21 µs for a symbol on
  Thue-Morse, where LZP takes 0.6 to 1.3. LZP counts its votes run by run
  since then, and the 16 copies take 8 to 14 µs now. Those of ACP take 48 to
  540 µs there, and 4 to 9 ms on a shift register, which ACP does not
  understand.

Reproduce with `cargo run --release --bin noise_report` (a quarter of an
hour, most of it for P³).

### On external data, and against earlier approaches

[BENCHMARKS.md](BENCHMARKS.md) surveys the benchmarks that exist and the
earlier approaches, runs the predictors on outside data, and runs the earlier
approaches, in the implementations of their authors, on the same sequences.
In short:

* **Against PPM, CTW and LZ78** (the Java code of the JAIR study of
  Begleiter, El-Yaniv and Yona; DeepMind's CTW; the LZ78 assignment of Sagan
  and Weissman), on the sequences of this README at 65 536 symbols: the vote
  makes 2.2 to 9 times fewer mistakes than the best of them, each with its
  best parameter chosen in hindsight for each sequence (72 against 617 on
  Thue-Morse, 243 against 1 637 on the irregular mixed radix). PPM-C at its
  customary order 5 makes 11 340 mistakes on Thue-Morse.
* **Against algorithms with a class of their own**, at 4 096 symbols: told
  the base, RPNI (automata learning) needs 4 mistakes on Thue-Morse, where TP
  needs 24 and the vote 56, and is lost on mixed radices and on the Fibonacci
  word; Berlekamp-Massey needs 5 on any shift register, where every
  predictor of this crate is at chance.
* **Real, highly repetitive data**: on the Fibonacci word of the Pizza&Chili
  corpus, 268 million symbols, LZM makes 366 mistakes; on 93 MB of versions
  of a Wikipedia article it is wrong once in 850 bytes. On the releases of
  one file, one after the other, LZP makes five times fewer mistakes than
  PPM-C.
* **Ordinary files** (the Calgary corpus, far outside the class): LZP is
  wrong on 38.7% of the bytes, PPM-C on 36.7%.
* **The OEIS** (integer sequences over at most ten values): with a hundred
  terms LZP is level with PPM-C and a point behind CTW; with ten thousand it
  is level with the deepest CTW and ahead of PPM-C. TP and P³ alone are
  behind on these sequences, and the vote does not suffer from it.
* **Pretrained forecasting models**, zero-shot on the sequences of this
  README: given a window of 2 048 symbols, Chronos-2 is wrong at 2.8% of the
  positions and TimesFM 3.0 at 4.3%; LZP given the same window, at 2.8%, the
  vote at 1.5%. Read from their beginning, the sequences cost the vote 0.3%,
  at about a ten-thousandth of the computing time.

### Against a trained Transformer

[NEURAL.md](NEURAL.md) sets the predictors against a network that is
*trained first*, in the design of *Learning Universal Predictors* (Grau-Moya
et al., ICML 2024): that paper's Transformer, trained by its released code
on sequences drawn from a source, then tested on fresh sequences of the
source by the number of bits it loses per sequence. The runs are
preliminary: the smallest of the paper's three networks, one or two hours of
one processor core for a training run, no GPU. In short, on sequences of 256
symbols:

* **On the classes of this README** (a random periodic, Sturmian, morphic,
  automatic or zipline sequence, or the output of a random shift register):
  LZP, TP(2), TP(3), P³ and Berlekamp-Massey, mixed, lose 91.3 bits per
  sequence with no training. The network loses 110.5 after an hour (four
  seeds: 107.4 to 113.9) and 106.3 after two. By then it is ahead of every
  predictor of the crate on four of the six classes, and behind on the whole
  because of the shift registers (154 bits against 41 for Berlekamp-Massey)
  and the zipline sequences.
* **On the paper's own sources the network is ahead**: 11.3 bits against
  15.5 on the outputs of random programs with two symbols, 23.8 against 37.8
  with seventeen, and 9.7 against 27.8 on variable-order Markov sources,
  which are random, and for which the predictors of this crate are not made.
  It passes them after 4 to 15 minutes of training. LZP, which is not
  trained, is level with the smallest LSTM that the paper trained on the
  outputs of programs.
* **Away from the source it was trained on**, a network is worse than the
  mixture in five cases of six.
* **Beyond the length of training** the predictors go on learning a sequence
  and the network does not: after 8 192 symbols of the classes the mixture
  has lost 389 bits, and the network, read through a window of the length it
  was trained on, 2 360.
* **The time of a symbol**: 0.8 µs for LZP and Berlekamp-Massey together,
  which lose 96.2 bits on the classes; 4.5 µs for the network; 104 µs for
  the five.

What the paper's larger networks do on the classes after its 500 000 steps
of training is open, and takes a GPU to find out.

## How it is checked

No predictor is trusted on its own. The Lempel-Ziv predictors and ACP have a
definition, so they are compared with slow implementations of it. TP and P³
do not — their state depends on the order in which they met the data — so
every statement that the papers prove about their state and their vote is
re-derived by brute force from the raw history, after every symbol.
Berlekamp-Massey has a definition again, the shortest register, and a second
implementation by somebody else. The noise-tolerant vote is compared with a
reference in which a hypothesis is nothing but the sequence that it believes.

### The Lempel-Ziv predictors

| What | Against | Coverage |
|---|---|---|
| Votes and prediction of `RlbwtLzp` at every round | `DefinitionLzp`: refactorize the history from scratch, find all earlier occurrences of the last phrase by brute force | every binary word of length 15, ternary 9, 4 letters 7, 5 letters 6 (and all their prefixes); with a declared alphabet, binary 12 and ternary 8; 19 structured and 9 unstructured families at n ≈ 250; 600 random words |
| Maintained BWT, sentinel row, suffix-array interval | brute-force suffix sort of the reversed history | same inputs, every round |
| Phrase count and phrase length | independent LZ77 (definition; suffix automaton for long inputs) | same inputs, every round; structured families to n = 150 000, unstructured ones to n = 20 000 |
| Votes and prediction on long inputs | `VoterListLzp` (explicit voter list) | all structured families to n = 150 000, seven of them to n = 4 000 000 (`--ignored`) |
| `BTreeRle` queries (`rank`, `C_L`, `lf`, `get`, runs, the runs of a range) | `NaiveRle` (a plain `Vec`) | random, run-extending, end-only and single-position insertion patterns, fan-outs 4–32, alphabets up to `u32::MAX`; tree invariants after every insertion; every range of strings of up to 40 symbols, random ranges of longer ones |
| The votes of `RlbwtLzp` counted run by run | the votes by rank queries | every round on random words of 400 symbols over 2, 3 and 30 letters, with any number of runs allowed, exactly enough, one too few, and none |
| `candidate` (range majority) | exact majority by counting | every range `[a, b)` of strings built by 500 insertions, fan-outs 4–32 |
| `BTreeRle` undoing its last insertions | a copy taken before the insertion, equal node for node and label for label; `NaiveRle` for every query | drafts of up to 1–33 insertions with their last ones undone, fan-outs 4–32, both augmentations, alphabets of 1–40 letters; new runs at one place, which use up the labels |
| `pop` of `RlbwtState`, `RlbwtLzp` and `RlbwtLzm` | the same predictor built from scratch on the history that remains: every field, the BWT, the trees node for node, predictions and votes | every binary word to length 9 and ternary to 7, cut at every point, popped one symbol at a time and pushed again; drafting loops of 1–16 guesses (its own or random) on the 19 structured and 9 unstructured families at n = 1 500 and 700 |
| `RlbwtLzm::guess_with_share` | the votes of `VoterListLzp` | the same 28 families at n = 2 000 and 1 000, every round |
| LZM is majority-respecting (Avnery Def. 4) | exact votes | every binary word of length 14, ternary 9, 4 letters 7; all families to n = 100 000 |
| **Mistake bound** `z (log₂ n + 1)`, asserted after every symbol | — | every binary word up to length 20, ternary to 12, 4/5/6 letters to 9/8/7, for LZP and LZM; and every run above |

Small fan-outs (4–7) are used throughout the tests so that node splits,
multi-level trees and label reassignment happen on short inputs.

### TP

| What | How | Coverage |
|---|---|---|
| The invariants of Lemma A.7 — data consistency, minimality, distinguishability — and the routing properties (14) and (15) of its proof | recomputed from the history after every symbol | every binary word of length 16 in base 2, 15 in base 3, 14 in base 4, 13 in base 7; every ternary word of length 10 in bases 2 and 3; 4 letters, length 8, base 5; 5 letters, length 7, base 2 (and all their prefixes); 660 random automata; 9 classical automatic sequences; arbitrary inputs (Sturmian, periodic, random) in bases 2, 3, 4 |
| The vote: the depth where knowledge becomes tentative, the candidate states and their populations (Lemmas A.12, A.13, A.17, A.18) | recomputed from subsequences of the history | same inputs, every round |
| Keeping the divergence tables changes nothing | `Tp::new` in lockstep with `Tp::strict`, which recomputes them at every call as Algorithm 2 is written | same inputs, and five sequences of half a million to a million symbols |
| At most `s` states per digit (Lemma A.8) and the **mistake bound** of Theorem 3.4, per digit and in total | asserted against the size of the generating automaton | 660 random automata with up to 24 states in bases 2 to 10; the classical sequences, five of them to a million symbols; `v_n` of Example D.1 for n ≤ 7, with an automaton of 2n + 4 states |
| The wrong base is expensive (Example D.2) | the period-doubling word in base 3 needs at least `√n / 2` states | n = 6 561 |

### P³

| What | How | Coverage |
|---|---|---|
| The four invariants of Lemma 16 — data consistency along every chain, routing and heredity, distinguishability, the moduli beyond the horizon — and the shape of the set of moduli after post-processing | recomputed from the history of the current epoch after every symbol | every binary word of length 10 for R = {2,3}, {2}, {3}, {2,4} and of length 9 for {3,4}, {2,3,5}, {2,3,6}; ternary, length 7, {2,3}; 4 letters, length 5, {2,5} — all from capacity 1, so with restarts and deletions — and three such sweeps with a capacity that is never reached; 150 random layered programs over 5 sets of arities; 9 automatic sequences; 32 arbitrary inputs. With `--ignored`: the same up to length 13 (11 minutes) |
| The forecast of every chain: candidates, populations, winner | recomputed from subsequences of the history | same inputs, every round |
| The vote in fixed point (Algorithm 7) | against the ideal masses `m^(-η)` obtained by enumerating all chains, within the tolerance of Lemma 47; unblocked mass at least `(r n)^(-η)` (Lemma 49) | same inputs, every round |
| Keeping the divergence tables changes nothing | `P3::new` in lockstep with `P3::strict` | same inputs, and five sequences of 46 656 to 150 000 symbols |
| `P³({k})` is TP in base `k` inside the capacity-doubling wrapper | same prediction in every round, same tables; a fresh TP at every restart | every binary word of length 13 (k = 2) and 11 (k = 5), every ternary word of length 8 (k = 3); 120 random automata in bases 2, 3, 4, 7 |
| Capacity below `4 (s + σ)` (Lemma 44); no restart from a capacity of `2 (s + σ)` (Lemma 43); wrong forecasts per chain link (Lemma 54); mistakes per epoch (Lemma 56) and in total (**Lemma 57**) | asserted; Lemmas 43, 44 and 57 against the width of the generating program | Lemmas 54 and 56 in every run above; the others on the random layered programs, on automatic sequences through Proposition 14 and Corollary 15, and on the five long sequences |

### ACP

| What | How | Coverage |
|---|---|---|
| The sources of `Acp`, the weight of every one, the votes and the prediction | `Definition`: the equation of a source is followed back to its first start, and the rounds since then are replayed on one number. It keeps neither sets nor weights | every binary word of length 10, ternary 6, 4 letters 5 (and all their prefixes), for six sets of step pairs, some with sources that move faster than their targets, and for each of the three rules of starting; the 28 structured and unstructured families at n = 260 and 200; steps of 63 to 130, around the width of a machine word; alphabets that mix frequent and rare symbols |
| `RlbwtAcp` does what `Acp` does with the pair `(1, 1)` | votes, weights and predictions, in lockstep | every binary word of length 12, ternary 8, 4 letters 6, for each rule of starting, counting by runs, by rank queries and by both; the 28 families at n = 1 500 and 700, on the trees and on `NaiveRle` |
| **Theorem 1**, at every round, and every step of its proof for every equation: the source starts at the first mistake on the equation, is never dropped, its weight never falls and doubles at every further mistake | representations that are built for the word and checked against it: its LZ77 phrases, and subsequences compared across the scales of several lists of arities | every binary word of length 9 and ternary 6; the 28 families at n = 1 200 and 300; a mixed-radix program, interleaved sequences, records, Thue-Morse |
| **Proposition 2**: at most `s (k - 1) + 1` literals and as many equations, with steps `(kⁱ, kʲ)`, `i ≤ j ≤ s` | the representation of its proof is built from the automaton | 8 classical automata in bases 2, 3, 6 and 10, and 18 random ones in bases 2, 3 and 5, for five lengths up to 1 500; the steps of the classical ones are among the default pairs |
| The budget: the sources are never counted for more than it allows while there is a pair to drop, the pair with the longest steps goes first, and a dropped pair is forgotten | `Definition` for the pairs that are left; the count is recomputed from the sets | every binary word of length 8 with four budgets, and the 28 families at n = 150 with three; the runs end with every number of pairs from one to all 14 |
| `pop` of `Acp` and `RlbwtAcp` | the same predictor built on the history that remains | 72 random sequences of 250 pushes and pops, with depths 1 to 8, three sets of pairs and the three rules of starting; half of them with a budget that drops pairs, which a pop brings back |

### The arithmetic of P³'s vote

P³ needs the root `η` of `Σ r^(-η) = 1` and the weights `r^(-η)` to a
precision that grows with `n`; a prediction must not depend on floating-point
rounding. `exact.rs` has arbitrary-precision natural numbers and interval
arithmetic with outward rounding, and nothing else.

| What | Against |
|---|---|
| Natural numbers | `u128`; algebraic identities on numbers of many limbs |
| Every interval operation encloses the exact result | exact rational arithmetic on random operands, at 10 to 257 bits |
| `ln r`, `exp(-v)`, `r^(-t)` enclose the true values | 60-digit constants from an independent arbitrary-precision library, at 64 to 260 bits; the standard library's values for all small arguments at every precision from 2 to 30 bits; enclosures at 70 and at 330 bits always intersect |
| The weights satisfy Lemma 36: `0 ≤ η̂ - η ≤ 6ε` and `0 ≤ r^(-η) - ρ_r ≤ 2^(-F)` | `η` known exactly (`R = {2,3,6}`: 1; one arity: 0) or to 60 digits (`{2,3}`, `{2,4}`), for `F` from 6 to 300 bits |

### Berlekamp-Massey

| What | How | Coverage |
|---|---|---|
| After every symbol the register generates what has been seen, its length is the linear complexity of that prefix, and the guess is its next output | the definition: for each length, Gaussian elimination decides whether the equations that a register of that length has to satisfy have a solution. It shares nothing with Massey's algorithm | every sequence of 12 symbols over the field of 2 elements, of 7 over 3, of 5 over 5 and of 4 over 7; every register of length up to 5 over 2 elements, 3 over 3, 2 over 5 and over 7, from every initial state; random registers of length 1 to 150 over nine fields, from 2 to 4 294 967 291 elements |
| Massey's rule: a register that fails grows to `max(L, n + 1 - L)`; and it is the only shortest register as soon as `2 L ≤ n` | asserted at every symbol; the solution of the equations is unique | same sequences |
| At most `2 L` mistakes, all among the first `2 L` symbols | asserted | every small register above; the random registers |
| With a cap: a restart exactly when a longer register would be needed, the guesses of an uncapped predictor on the symbols since the restart, at most `2 c + 1` mistakes between two restarts | a reference that runs a new predictor over the current epoch before every guess, and elimination for its linear complexity | 400 sequences of 60 symbols over 2 and 3 elements, caps 1 to 5; 1 500 random bits with a cap of 16 |
| A cap that is large enough changes nothing; after `m` arbitrary symbols, at most `m + 2 c + 2 L + 1` mistakes, the last before position `2 m + 4 L`; the state never exceeds the cap | asserted | registers of length up to 16 over 2, 5 and 251 elements; 270 registers behind random starts of up to 50 symbols |
| In a vote it brings its class and takes nothing away | the vote of LZP, P³ and BM | 40 mistakes at most on 4 096 outputs of registers of length 12 and 16, within the bound of the vote; on Thue-Morse at most 8 more than the vote of two |
| The guesses are those of another implementation | `galois.berlekamp_massey`, run from scratch before every guess (`bench/drivers`) | the fifteen sequences of [BENCHMARKS.md](BENCHMARKS.md) §5.4, 4 096 symbols each: identical from the third symbol on |

### The weighted majority vote

| What | How | Coverage |
|---|---|---|
| The mass behind every symbol, and the winner | against the definition, evaluated with big integers | every play — every way to vote or abstain, against every outcome — of 2 experts over 5 rounds, 3 experts over 3 rounds, 4 and 5 experts over 2 rounds, with `β` = 1/2, 1/4, 1/8, 1/32 and 2⁻⁶⁴; 400 random plays of up to 9 experts and 400 rounds. With `--ignored`: 72 million plays of up to 6 rounds (one minute) |
| The proof of the bound, step by step: after `M` mistakes of the vote the total weight is at most `N ((1 + β) / 2)^M` | an exact integer inequality, at every round | same plays |
| The bound of Littlestone and Warmuth against every expert; `2 m + 1` for two experts, which is attained and so cannot be improved; with two experts the vote follows the one with fewer mistakes | asserted | same plays |
| The sparse binary sums that hold the masses, and their order | integer arithmetic | 3 000 random pairs of sums with repeated terms, which carry |
| Inside the vote an expert votes, and errs, exactly as it predicts alone | LZP, LZM, TP and P³ run next to the vote, compared at every round | 28 sequences with LZP and P³; 15 with five experts; five longer runs |
| The vote over LZP and P³ inherits the Lempel-Ziv bound: at most `2 z (log₂ n + 1) + 1` mistakes | `z` from the independent LZ77 factorization | the 28 sequences |
| A copy of a vote is independent of the original | a clone is rolled forward on its own forecasts in the middle of a run | — |

### The noise-tolerant vote

`Tolerant` keeps, for every hypothesis, a copy of the base and a few
counters. The reference of `tests/noise.rs` keeps the believed sequence and
nothing else: the cost of a hypothesis, its record, whether it may split and
what it guesses are recomputed in every round by running a new base over
that sequence from its start, and the vote is counted in big integers.

| What | How | Coverage |
|---|---|---|
| The hypotheses are exactly the sequences that the definition admits | every sequence over the alphabet is tried as a believed sequence and replayed from the definition | every binary word of length 11 and every ternary word of length 7, for three bases and five settings of the parameters: 413 113 hypotheses |
| Costs, records and guesses of all hypotheses, their order, and the outcome of the vote | against the reference, after every symbol | every binary word of length 14 and every ternary word of length 8, nothing dropped, and at widths 1 to 5; 160 random sequences over four bases, LZP and Berlekamp-Massey among them |
| The two theorems and the two corollaries of `src/noise.rs` | asserted for every hypothesis of the reference; the bound of the vote also as an inequality between integers | every short word above; Theorem 2 and Corollary 1 also after every symbol of long runs with 3 to 16 copies, over LZP at four rates of noise, and over Berlekamp-Massey and ACP at three |
| In a vote of `wm` a tolerant predictor errs as it does alone | asserted | two sequences of 5 000 symbols |

The whole table is in [NOISE.md](NOISE.md), §5.

### Do the tests have teeth?

`examples/mutation_testing.rs` injects 228 deliberate one-line bugs, one at a
time, and re-runs a fast subset of the tests: 53 in the Lempel-Ziv code
(off-by-one errors in `rank`, in the sentinel shift and in the interval
update, stale tree summaries, a wrong split order, broken labels, wrong
cancellation, three bugs in the test oracles themselves; and in taking
symbols back, an undo that leaves the old root or a stale length, links put
back in the wrong order, labels not put back, a pop that keeps a vanished
candidate or forgets the fallback symbol), 15 in TP and 23 in
P³ (a dropped digit, a walk that stops one level early, votes that count the
wrong residues, stale tables, wrong tie-breaks, a capacity that is not
doubled, votes that are not discounted along a chain), 10 in the arithmetic
(lost carries, bounds rounded the wrong way, dropped series tails, one bit of
precision too few), 18 in the weighted majority vote (weights that do not
carry, comparisons the wrong way round, abstentions that are not charged,
experts that are shown the vote instead of the truth, stale votes), 21 in
Berlekamp-Massey (a wrong sign or a shifted coefficient in the register, a
correction that is added, off by one in the new length or in the shift, a
strict comparison in Massey's rule, a cap that is off by one, a restart
that forgets the symbol that caused it), and 38 in the noise-tolerant vote
and in the generator of the noise (a hypothesis that follows without
paying, choices that cost nothing, a split one round early or late, a raw
hypothesis that is dropped, a width that is off by one, bits rounded down,
the three bound formulas, a changed symbol that may stay the same). The
other 50 are in ACP: sources that start without sharing their weight, votes
of the losers that are lost, sets cut at the wrong limit, pairs that are
dropped too late or that a pop does not bring back. All 228 are caught,
three of them because the tests no longer finish.

Two of the arithmetic bugs survived at first: dropping the bound on the
neglected tail of a series changes nothing at the precisions P³ works with,
where the outward rounding of the other terms hides it. A sweep of the
elementary functions at 2 to 30 bits of precision now catches both. One
candidate for Berlekamp-Massey was dropped because it is not a bug: not
clearing the history at a restart changes nothing, since only the symbols
since the restart are read.

Run everything with `cargo test` (about four minutes), the long comparisons
with `cargo test -- --ignored`, and the mutants with
`cargo run --release --example mutation_testing`.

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
  two modes side by side. The state sizes reported above count the persistent
  tables only.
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

Symbols are `u32`; the alphabet does not have to be declared. TP takes its
base, P³ its set of arities, ACP a set of step pairs if the default one does
not fit, BM a prime that is larger than every symbol (and, in a vote, a cap),
the vote its experts, and `Tolerant` its base; nothing else is configured. See
`examples/quickstart.rs`.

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
   (the row `u_8` of the first table). The vote pays `log₂ N` for them.
   Berlekamp-Massey, the candidate that the head-to-head suggested, is in;
   its relatives for other kinds of equations (recurrences with polynomial
   coefficients, as the guessers of computer algebra find them) are not.
3. **Speed of P³** on the sequences it does predict: its vote is recomputed
   from scratch at every round, in exact arithmetic, although the set of
   chains changes rarely.
4. Speed of LZP: queries that do not build root-to-leaf paths, and shared
   lookups across the symbols of a prediction. Counting votes by scanning the
   runs of the interval is done: a byte of 301 KB of text takes 7.2 µs instead
   of 44.1. The times of LZP in the other tables are from before that, but for
   those next to ACP.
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
   nothing here has. Then multi-step forecasts, by rolling a clone of the
   predictor forward (the predictors are `Clone` and their state is small),
   and probabilities, for which the weights of the votes are candidates.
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
