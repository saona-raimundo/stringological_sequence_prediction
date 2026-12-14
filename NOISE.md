# Noise

Every guarantee of the papers bounds the mistakes of a predictor by a
complexity of the sequence *as it is*, and every experiment of
[RESULTS.md](RESULTS.md) is on a sequence without noise. This document is
about sequences in which a few symbols are wrong. It measures what that does
to the predictors (§1), describes a predictor that is made for it and says
what is proved about it (§2), measures what it recovers (§3), runs the
earlier approaches and two pretrained forecasting models on the same noisy
sequences (§4), says how all of this is checked (§5) and what is left (§6).

The predictor is `strpred::noise::Tolerant`: a weighted vote among copies of
any predictor of the crate that disagree about which of the observed symbols
to believe. The proofs are in the documentation of
[`src/noise.rs`](src/noise.rs).

## In short

* **A changed symbol costs the predictors of the papers several mistakes**
  (§1). With 1% of the symbols changed, LZP pays 2.9 to 7.4 mistakes for
  each of them. TP pays about two on the sequences of its class, but keeps
  a state for every one. P³ pays two to ten, and becomes slow.
  Berlekamp-Massey is lost until the sequence is twice as long.
* **`Tolerant` is a weighted vote among copies of a predictor that differ
  in which symbols they believe** (§2). Two things are proved. Whatever
  the number of copies, it makes at most `3.3 M + 3.3` mistakes where its
  base makes `M`. And if no copy is dropped, it makes at most
  `5.8 (m + k) + 1.7 log₂(m + k + 1)` on a sequence that differs at `k`
  positions from one on which the base makes `m` mistakes. For the 16
  copies that are kept there is no bound in `m + k`.
* **Measured with 16 copies of LZP** (§3.1, §3.2): 1.47 times `m + k`
  mistakes at 1% and 1.64 times at 5% on the eight sequences on which the
  rule was designed, where LZP makes 3.2 and 3.0 times `m + k`; 1.05 and
  1.31 times on nine sequences that had no part in it. Without noise
  nothing is lost.
* **Berlekamp-Massey is repaired for short registers** (§3.3): 1.0 to 1.1
  mistakes for a changed symbol at 1% and 5%, on registers of length up to
  16. A register has to be found between two changed symbols: one of
  linear complexity 61 is found at 1%, and at 5% with one seed of the noise
  in eight.
* **TP and P³ are not repaired** (§3.4): the vote adds little to TP, which
  does not need it for its mistakes, and helps P³ only when changed symbols
  are rare.
* **In the vote of the crate, the tolerant experts replace the plain ones**
  (§3.5), and that vote is ahead of PPM-C, CTW and LZ78 on the same noisy
  sequences, each with its best parameter in hindsight (§4.1): 1.2 to 2.4
  times fewer mistakes than the best of them at 1%, and 1.2 to 1.5 times
  fewer at 5%. LZP alone, which is ahead of them without noise, is behind
  the best of them on seven of the eight sequences at 1%.
* **Against Chronos-2 and TimesFM 3.0** (§4.2), asked at 1 280 positions
  with a window of 2 048 symbols: without noise the vote that has read the
  whole past makes 7 mistakes where they make 91 and 157, and at 1% it
  makes 30 against 120 and 176. At 5% it makes 128 against 175 and 257, but
  that lead is one shift register: on the other nine sequences Chronos-2 is
  level with it, 111 against 118. A changed symbol costs that model less
  than it costs the vote.
* **The price is the copies** (§3.7): with 16 of them the tolerant LZP
  takes 14 to 21 µs for a symbol where LZP takes 0.6 to 1.3.
* **What is left** (§6): a bound for the vote that keeps 16 copies; what a
  changed symbol costs at higher rates; noise inside TP and P³; registers
  that have no clean stretch; insertions and deletions; and, towards the
  forecasting benchmarks, real values.

## 1. What a few wrong symbols do

**The noise.** `seq::with_noise` replaces each symbol, independently and
with a given probability, by another symbol of the alphabet, each of the
others being equally likely. The rates are 0, 0.1%, 1% and 5%. The sequences
have 2¹⁴ = 16 384 symbols, of which 12, 168 and 837 are changed with the
seed of the tables. Nothing marks a changed symbol, and it stays in what the
predictor has seen.

**The sequences.** Three that are automatic in base 2 (Thue-Morse,
Rudin-Shapiro, period-doubling), two morphic ones (the Fibonacci word, and
the Tribonacci word over three symbols), two periodic ones (period 7, and
period 100 over five symbols), and the irregular mixed-radix sequence of the
[README](README.md), which P³ predicts and LZP does not.

### What noise does to the predictors

Mistakes on 16384 symbols of which the given share was changed. The tolerant LZP is the vote of `strpred::noise` over at most 16 hypotheses. TP is stopped when one of its depths holds more than 4000 states. The time is that of P³({2,3}) alone, in seconds, with one run on every core.

| sequence | changed | symbols changed | LZP | LZM | TP(2) | P³({2}) | P³({2,3}) | its time | tolerant LZP |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 0 | 0 | 116 | 119 | 28 | 51 | 62 | 0.1 s | 117 |
| Thue-Morse | 0.1% | 12 | 218 | 224 | 59 | 141 | 294 | 0.2 s | 159 |
| Thue-Morse | 1% | 168 | 1133 | 1142 | 318 | 599 | 1252 | 1.9 s | 360 |
| Thue-Morse | 5% | 837 | 3157 | 3165 | 1283 | 1875 | 3015 | 31.1 s | 1632 |
| Rudin-Shapiro | 0 | 0 | 187 | 184 | 57 | 104 | 142 | 0.1 s | 186 |
| Rudin-Shapiro | 0.1% | 12 | 329 | 321 | 105 | 210 | 366 | 0.2 s | 239 |
| Rudin-Shapiro | 1% | 168 | 1435 | 1443 | 430 | 801 | 1853 | 2.9 s | 659 |
| Rudin-Shapiro | 5% | 837 | 3899 | 3883 | 1594 | 2309 | 4187 | 36.3 s | 2493 |
| period-doubling | 0 | 0 | 150 | 151 | 26 | 33 | 47 | 0.1 s | 75 |
| period-doubling | 0.1% | 12 | 210 | 213 | 53 | 152 | 224 | 0.3 s | 149 |
| period-doubling | 1% | 168 | 1055 | 1061 | 316 | 474 | 610 | 1.2 s | 439 |
| period-doubling | 5% | 837 | 2744 | 2780 | 1283 | 1527 | 1496 | 8.3 s | 1190 |
| Fibonacci | 0 | 0 | 84 | 85 | 682 | 1259 | 621 | 1.0 s | 85 |
| Fibonacci | 0.1% | 12 | 148 | 151 | 729 | 1296 | 662 | 1.2 s | 108 |
| Fibonacci | 1% | 168 | 931 | 949 | 1259 | 1975 | 967 | 6.2 s | 377 |
| Fibonacci | 5% | 837 | 2722 | 2764 | 2767 | 3641 | 1943 | 32.6 s | 1240 |
| Tribonacci, 3 symbols | 0 | 0 | 42 | 51 | 2826 | 4052 | 2861 | 45.8 s | 42 |
| Tribonacci, 3 symbols | 0.1% | 12 | 122 | 136 | 2858 | 4045 | 2823 | 49.0 s | 87 |
| Tribonacci, 3 symbols | 1% | 168 | 769 | 810 | 3218 | 4312 | 3386 | 43.7 s | 361 |
| Tribonacci, 3 symbols | 5% | 837 | 2446 | 2555 | 4713 | 5627 | 4455 | 116.6 s | 1180 |
| period 7 | 0 | 0 | 6 | 5 | 124 | 142 | 73 | 0.5 s | 6 |
| period 7 | 0.1% | 12 | 54 | 53 | 158 | 352 | 212 | 0.7 s | 19 |
| period 7 | 1% | 168 | 493 | 494 | 543 | 929 | 588 | 2.4 s | 175 |
| period 7 | 5% | 837 | 2025 | 2009 | 1932 | 2470 | 1712 | 29.6 s | 846 |
| period 100, 5 symbols | 0 | 0 | 86 | 85 | 1658 | 2145 | 1470 | 38.7 s | 86 |
| period 100, 5 symbols | 0.1% | 12 | 153 | 154 | 1711 | 2180 | 1493 | 43.5 s | 110 |
| period 100, 5 symbols | 1% | 168 | 951 | 946 | 2337 | 3878 | 2563 | 119.7 s | 267 |
| period 100, 5 symbols | 5% | 837 | 3584 | 3633 | 4874 | 6858 | 5019 | 451.4 s | 1535 |
| mixed radix, irregular 2s and 3s, width 6 | 0 | 0 | 679 | 664 | 5815 | 4993 | 200 | 0.2 s | 715 |
| mixed radix, irregular 2s and 3s, width 6 | 0.1% | 12 | 780 | 762 | 5840 | 5009 | 347 | 0.5 s | 766 |
| mixed radix, irregular 2s and 3s, width 6 | 1% | 168 | 1802 | 1760 | 6012 | 5307 | 936 | 4.8 s | 1330 |
| mixed radix, irregular 2s and 3s, width 6 | 5% | 837 | 3793 | 3729 | 6559 | 5923 | 2386 | 44.9 s | 3111 |

### What a changed symbol costs

From the same runs: the mistakes on the sequence with noise minus those on the sequence without, for each changed symbol. One is the least that can be expected: a changed symbol cannot be foreseen. A dash where the predictor is wrong more than one time in ten without any noise, or was stopped. The means are over the sequences that have no dash.

| sequence | changed | LZP | LZM | TP(2) | P³({2}) | P³({2,3}) | tolerant LZP |
|---|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 0.1% | 8.50 | 8.75 | 2.58 | 7.50 | 19.33 | 3.50 |
| Thue-Morse | 1% | 6.05 | 6.09 | 1.73 | 3.26 | 7.08 | 1.45 |
| Thue-Morse | 5% | 3.63 | 3.64 | 1.50 | 2.18 | 3.53 | 1.81 |
| Rudin-Shapiro | 0.1% | 11.83 | 11.42 | 4.00 | 8.83 | 18.67 | 4.42 |
| Rudin-Shapiro | 1% | 7.43 | 7.49 | 2.22 | 4.15 | 10.18 | 2.82 |
| Rudin-Shapiro | 5% | 4.43 | 4.42 | 1.84 | 2.63 | 4.83 | 2.76 |
| period-doubling | 0.1% | 5.00 | 5.17 | 2.25 | 9.92 | 14.75 | 6.17 |
| period-doubling | 1% | 5.39 | 5.42 | 1.73 | 2.62 | 3.35 | 2.17 |
| period-doubling | 5% | 3.10 | 3.14 | 1.50 | 1.78 | 1.73 | 1.33 |
| Fibonacci | 0.1% | 5.33 | 5.50 | 3.92 | 3.08 | 3.42 | 1.92 |
| Fibonacci | 1% | 5.04 | 5.14 | 3.43 | 4.26 | 2.06 | 1.74 |
| Fibonacci | 5% | 3.15 | 3.20 | 2.49 | 2.85 | 1.58 | 1.38 |
| Tribonacci, 3 symbols | 0.1% | 6.67 | 7.08 | - | - | - | 3.75 |
| Tribonacci, 3 symbols | 1% | 4.33 | 4.52 | - | - | - | 1.90 |
| Tribonacci, 3 symbols | 5% | 2.87 | 2.99 | - | - | - | 1.36 |
| period 7 | 0.1% | 4.00 | 4.00 | 2.83 | 17.50 | 11.58 | 1.08 |
| period 7 | 1% | 2.90 | 2.91 | 2.49 | 4.68 | 3.07 | 1.01 |
| period 7 | 5% | 2.41 | 2.39 | 2.16 | 2.78 | 1.96 | 1.00 |
| period 100, 5 symbols | 0.1% | 5.58 | 5.75 | - | - | 1.92 | 2.00 |
| period 100, 5 symbols | 1% | 5.15 | 5.12 | - | - | 6.51 | 1.08 |
| period 100, 5 symbols | 5% | 4.18 | 4.24 | - | - | 4.24 | 1.73 |
| mixed radix, irregular 2s and 3s, width 6 | 0.1% | 8.42 | 8.17 | - | - | 12.25 | 4.25 |
| mixed radix, irregular 2s and 3s, width 6 | 1% | 6.68 | 6.52 | - | - | 4.38 | 3.66 |
| mixed radix, irregular 2s and 3s, width 6 | 5% | 3.72 | 3.66 | - | - | 2.61 | 2.86 |
| **mean of 5** | 0.1% | **6.93** | **6.97** | **3.12** | **9.37** | **13.55** | **3.42** |
| **mean of 5** | 1% | **5.36** | **5.41** | **2.32** | **3.80** | **5.15** | **1.83** |
| **mean of 5** | 5% | **3.35** | **3.36** | **1.90** | **2.45** | **2.73** | **1.66** |

* **LZP and LZM pay several mistakes for every changed symbol**: 2.9 to 7.5
  at 1%, and 2.4 to 4.4 at 5%, where the damage of neighbouring changes
  overlaps. The changed symbol itself is a mistake that nobody can avoid;
  the others come after it. The phrase that LZP was extending ends there and
  a new one begins, with little context behind it; and the changed symbol
  stays in the history, where later phrases find it among their earlier
  occurrences.
* **TP is robust as it is — in mistakes.** On the three sequences that are
  automatic in its base it pays 1.7 to 2.2 mistakes for a changed symbol at
  1% and 1.5 to 1.8 at 5%. Its theorem does not say so, and its memory is
  not robust at all: see §3.4.
* **P³ is fragile, and it gets slow.** Over {2} it is TP inside a wrapper
  that starts again with twice the capacity, and on the same three
  sequences a changed symbol costs it 2.6 to 4.2 mistakes at 1%; over
  {2, 3}, 3.4 to 10.2. Twelve changed symbols in 16 384 take it from 51
  mistakes to 141 on Thue-Morse over {2}, and from 62 to 294 over {2, 3}.
  Every restart doubles its capacity, and its time follows: over {2, 3},
  the 16 384 symbols of Thue-Morse take it 0.1 s without noise, 1.9 s at
  1% and 31 s at 5%, and those of the period of 100 take 39 s, 120 s and
  451 s.
* **Berlekamp-Massey is lost after a changed symbol until the sequence is
  twice as long** (§3.3): it is left out of this table.
* **The tolerant LZP of §2 pays 1.0 to 3.7 at 1% and 1.0 to 2.9 at 5%.** On
  the five sequences that have no dash it pays 1.8 and 1.7 on average, TP
  2.3 and 1.9, and LZP 5.4 and 3.3.
* **At 0.1% there are twelve changed symbols in all, and each one is
  dearer**: 4 to 12 mistakes for LZP, 1.1 to 6.2 for the tolerant LZP,
  which has to meet noise a few times before it counts on it (§2, point 4).

## 2. A vote over what the sequence might have been

`Tolerant<A>` runs several copies of a predictor `A`, its *base*. Each copy
belongs to a *hypothesis*, which feeds it a *believed sequence* of its own
and has a cost in bits; its weight in the vote is `2^(-cost)`. In every
round:

1. every hypothesis asks its copy of `A` for a guess, and the guess of
   `Tolerant` is the outcome of the weighted vote among them;
2. the symbol is observed. A hypothesis whose guess it was *agrees*: it
   believes the symbol and pays nothing. Any other one *disagrees* and pays
   `b = 2` bits;
3. a hypothesis that disagrees normally *learns*: it believes the observed
   symbol, as `A` alone would. But if it is *settled* — its copy of `A` has
   guessed what the hypothesis believed in each of the last 8 rounds — it
   splits in two: one hypothesis that learns, and one that *trusts* its
   guess and believes that instead. For the second one the observation was
   noise;
4. the two share the weight of their parent according to its record. If it
   has trusted `T` times so far, and learned `L` times when it could have
   trusted, then to trust gets the share `(T + 1) / (T + L + 2)` — Laplace's
   rule of succession — as a whole number of bits, at most 3. After a few
   choices to learn and none to trust, learning again is free and trusting
   costs 3 bits; for a hypothesis that has met much noise it is the other
   way round;
5. only the 16 hypotheses of least cost are kept, and always the *raw* one,
   which has never trusted: it believes the observed sequence, and its copy
   of `A` is `A` alone.

This is the construction by which Ben-David, Pál and Shalev-Shwartz
(*Agnostic online learning*, COLT 2009) turn a learner with a mistake bound
into one that tolerates noise: a Weighted Majority vote over the runs of the
learner that are corrected at chosen rounds. Three things are different
here: the runs are created when they first differ, and share the weight of
their parent; the shares are not equal; and all but a few runs are dropped.

**What is proved.** `M_A(u)` is the number of mistakes of `A` on a sequence
`u`, `d(u, v)` the number of positions at which two sequences differ, and
`λ = log₂(2 / (1 + (5/4) 2^(-b)))`, which is 0.608 for `b = 2`.

> **Theorem 1.** A hypothesis that believes `x̂` when `y` was observed has
> disagreed exactly `D = M_A(x̂) + d(x̂, y)` times. Its cost is at least
> `b D`, and at most `b D + min(3 n, 3n/2 + log₂(n + 1))` if it had the
> choice `n ≤ D` times.
>
> **Theorem 2.** Whatever the number of hypotheses that are kept, the
> number of mistakes of the vote is at most `cost / λ` for the cost of
> every hypothesis that is left.
>
> **Corollary 1 (never much worse than the base).** On every sequence `y`
> the vote makes at most `(b M_A(y) + 2) / λ` mistakes: `3.3 M_A(y) + 3.3`
> for `b = 2`.
>
> **Corollary 2 (noise on a simple sequence).** With nothing dropped: if
> `y` differs at `k` positions from a sequence `x` on which `A` makes `m`
> mistakes, and each of these positions is one that `A` guesses right on
> `x`, after 8 right guesses in a row, then the vote makes at most
> `((b + 3/2)(m + k) + log₂(m + k + 1)) / λ` mistakes on `y`: at most
> `5.8 (m + k) + 1.7 log₂(m + k + 1)`, and about `3.3 (m + k)` when one of
> `m` and `k` is much larger than the other.

With LZP as the base, `m ≤ z (log₂ n + 1)` for the number `z` of LZ77
phrases of the sequence *without* its noise: the theorem of the papers,
carried over to noisy sequences, at the price of the constant.
`Tolerant::certificate()` is the bound of Theorem 2 for the cheapest
hypothesis that is left, a statement about the run that was made which can
be read off the predictor at any time.

**What is not proved.** Corollary 2 is about a vote that drops nothing, and
whose size can double in every round. With 16 hypotheses, the one that
believes the sequence without its noise may be dropped: it takes later
symbols to tell the two children of a split apart, and until then both have
to be kept. What 16 hypotheses do is therefore measured, not proved. The
yardstick is `m + k`: the number of disagreements of that hypothesis, and
at most what LZP would pay if somebody told it which symbols to ignore.

## 3. What it recovers

All tables are printed by `cargo run --release --bin noise_report`. In every
run behind every table the report asserts Theorem 2 and Corollary 1, and
that the raw hypothesis has paid for exactly the mistakes of the base alone.
A *width* is the number of hypotheses that are kept.

### 3.1 The tolerant LZP

`k` symbols of 16384 are changed, and `m` is the number of mistakes of LZP on the sequence without its noise: the hypothesis that believes that sequence disagrees `m + k` times. The certificate is the bound of Theorem 2 for the run at width 16, `cost / λ` for the cheapest hypothesis that is left; the last column is the bound of Corollary 1, `(2 M + 2) / λ` for the `M` mistakes of LZP. Both are asserted, at every width.

| sequence | changed | k | m + k | LZP | width 2 | width 4 | width 16 | width 64 | width 16 over m + k | certificate | Corollary 1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 0 | 0 | 116 | 116 | 116 | 113 | 117 | 115 | 1.01 | 347 | 385 |
| Thue-Morse | 0.1% | 12 | 128 | 218 | 203 | 157 | 159 | 155 | 1.24 | 457 | 721 |
| Thue-Morse | 1% | 168 | 284 | 1133 | 1145 | 514 | 360 | 351 | 1.27 | 1195 | 3732 |
| Thue-Morse | 5% | 837 | 953 | 3157 | 3159 | 2045 | 1632 | 2159 | 1.71 | 5098 | 10394 |
| Rudin-Shapiro | 0 | 0 | 187 | 187 | 187 | 187 | 186 | 186 | 0.99 | 614 | 619 |
| Rudin-Shapiro | 0.1% | 12 | 199 | 329 | 328 | 260 | 239 | 240 | 1.20 | 762 | 1086 |
| Rudin-Shapiro | 1% | 168 | 355 | 1435 | 1438 | 722 | 659 | 618 | 1.86 | 2278 | 4726 |
| Rudin-Shapiro | 5% | 837 | 1024 | 3899 | 3906 | 3004 | 2493 | 2368 | 2.43 | 7583 | 12836 |
| period-doubling | 0 | 0 | 150 | 150 | 131 | 119 | 75 | 71 | 0.50 | 257 | 497 |
| period-doubling | 0.1% | 12 | 162 | 210 | 210 | 148 | 149 | 131 | 0.92 | 485 | 694 |
| period-doubling | 1% | 168 | 318 | 1055 | 515 | 515 | 439 | 287 | 1.38 | 1443 | 3475 |
| period-doubling | 5% | 837 | 987 | 2744 | 1937 | 1968 | 1190 | 1036 | 1.21 | 3874 | 9034 |
| Fibonacci | 0 | 0 | 84 | 84 | 87 | 97 | 85 | 82 | 1.01 | 258 | 280 |
| Fibonacci | 0.1% | 12 | 96 | 148 | 154 | 127 | 108 | 103 | 1.12 | 324 | 490 |
| Fibonacci | 1% | 168 | 252 | 931 | 936 | 675 | 377 | 281 | 1.50 | 1196 | 3067 |
| Fibonacci | 5% | 837 | 921 | 2722 | 2692 | 1368 | 1240 | 1337 | 1.35 | 3912 | 8962 |
| Tribonacci, 3 symbols | 0 | 0 | 42 | 42 | 42 | 42 | 42 | 42 | 1.00 | 142 | 142 |
| Tribonacci, 3 symbols | 0.1% | 12 | 54 | 122 | 111 | 90 | 87 | 87 | 1.61 | 258 | 405 |
| Tribonacci, 3 symbols | 1% | 168 | 210 | 769 | 767 | 379 | 361 | 274 | 1.72 | 1201 | 2534 |
| Tribonacci, 3 symbols | 5% | 837 | 879 | 2446 | 2441 | 1639 | 1180 | 1149 | 1.34 | 3811 | 8054 |
| period 7 | 0 | 0 | 6 | 6 | 6 | 6 | 6 | 6 | 1.00 | 20 | 23 |
| period 7 | 0.1% | 12 | 18 | 54 | 19 | 19 | 19 | 19 | 1.06 | 63 | 181 |
| period 7 | 1% | 168 | 174 | 493 | 175 | 175 | 175 | 175 | 1.01 | 576 | 1626 |
| period 7 | 5% | 837 | 843 | 2025 | 844 | 847 | 846 | 846 | 1.00 | 2778 | 6668 |
| period 100, 5 symbols | 0 | 0 | 86 | 86 | 86 | 86 | 86 | 86 | 1.00 | 283 | 286 |
| period 100, 5 symbols | 0.1% | 12 | 98 | 153 | 153 | 113 | 110 | 110 | 1.12 | 365 | 507 |
| period 100, 5 symbols | 1% | 168 | 254 | 951 | 418 | 418 | 267 | 267 | 1.05 | 879 | 3133 |
| period 100, 5 symbols | 5% | 837 | 923 | 3584 | 1689 | 1690 | 1535 | 1302 | 1.66 | 4965 | 11799 |
| mixed radix, irregular 2s and 3s, width 6 | 0 | 0 | 679 | 679 | 688 | 711 | 715 | 724 | 1.05 | 2222 | 2238 |
| mixed radix, irregular 2s and 3s, width 6 | 0.1% | 12 | 691 | 780 | 771 | 806 | 766 | 781 | 1.11 | 2391 | 2570 |
| mixed radix, irregular 2s and 3s, width 6 | 1% | 168 | 847 | 1802 | 1798 | 1782 | 1330 | 1885 | 1.57 | 4135 | 5934 |
| mixed radix, irregular 2s and 3s, width 6 | 5% | 837 | 1516 | 3793 | 3797 | 3200 | 3111 | 3034 | 2.05 | 9136 | 12487 |
| **all eight** | 0 | **0** | **1350** | **1350** | **1343** | **1361** | **1312** | **1312** | **0.97** | | |
| **all eight** | 0.1% | **96** | **1446** | **2014** | **1949** | **1720** | **1637** | **1626** | **1.13** | | |
| **all eight** | 1% | **1344** | **2694** | **8569** | **7192** | **5180** | **3968** | **4138** | **1.47** | | |
| **all eight** | 5% | **6696** | **8046** | **24370** | **20465** | **15761** | **13227** | **13231** | **1.64** | | |

* **At 1%, 3 968 mistakes in all against the 8 569 of LZP; at 5%, 13 227
  against 24 370.** That is 1.47 and 1.64 times `m + k`, where LZP alone is
  at 3.2 and 3.0 times. Over three seeds of the noise (§3.6) the ratios are
  1.50 and 1.65. Single rows move more with the seed than the totals:
  Thue-Morse at 1% costs 360, 433 and 459 mistakes with three seeds.
* **Short periods are repaired completely**: 175 mistakes on period 7 at
  1%, where `m + k` is 174, and 846 for 843 at 5%. Period 100 is, at 1% (267
  for 254), and is not at 5% (1 535 for 923), where five symbols of every
  period are changed on average. The worst rows are Rudin-Shapiro, with
  1.86 and 2.43 times `m + k`, and the mixed-radix sequence, which LZP
  predicts badly to begin with (1.57 and 2.05).
* **Nothing is lost without noise**: 1 312 mistakes against 1 350, where
  Corollary 1 would allow 3.3 times as many. The largest loss is on the
  mixed-radix sequence, 715 for 679. On the period-doubling word the vote
  makes half the mistakes of its base, 75 against 150: a hypothesis that
  does not believe the symbol that broke its match is another predictor,
  and sometimes a better one.
* **Two hypotheses are not enough, and more than 16 do not always help.**
  At width 2 the vote gains little (7 192 mistakes at 1%); at width 4 it
  makes 5 180, at 16 3 968, and at 64 4 138. On Thue-Morse at 5% the width
  64 costs 2 159 mistakes where 16 costs 1 632.
* **The certificate is about three times the mistakes** (2.9 to 3.5 times;
  1 195 for 360 on Thue-Morse at 1%): it charges `2 / λ = 3.3` mistakes
  for each disagreement of the cheapest hypothesis, which disagrees about
  as often as the vote errs.

### 3.2 Sequences that had no part in the design

The rule of §2 and its four parameters were chosen by looking at the
sequences of the first table (the mixed-radix sequence joined them late, in
the place of one that turned out to be constant). These nine had no part in
it: the paperfolding sequence, the Cantor word and the sum of digits in
base 6 (automatic), the Chacon word, two Sturmian words, the word `u` of
Kosoy II, Example D.1, the quadratic-growth word of the README, and a
period of 31 over three symbols.

The table above, for nine sequences that were not looked at while the rule of `strpred::noise` and its parameters were chosen. `k` symbols of 16384 are changed, and `m` is the number of mistakes of LZP on the sequence without its noise: the hypothesis that believes that sequence disagrees `m + k` times. The certificate is the bound of Theorem 2 for the run at width 16, `cost / λ` for the cheapest hypothesis that is left; the last column is the bound of Corollary 1, `(2 M + 2) / λ` for the `M` mistakes of LZP. Both are asserted, at every width.

| sequence | changed | k | m + k | LZP | width 2 | width 4 | width 16 | width 64 | width 16 over m + k | certificate | Corollary 1 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| paperfolding | 0 | 0 | 148 | 148 | 153 | 133 | 129 | 122 | 0.87 | 406 | 490 |
| paperfolding | 0.1% | 12 | 160 | 249 | 231 | 160 | 179 | 175 | 1.12 | 548 | 823 |
| paperfolding | 1% | 168 | 316 | 1213 | 696 | 696 | 496 | 470 | 1.57 | 1601 | 3996 |
| paperfolding | 5% | 837 | 985 | 3283 | 1807 | 1852 | 1562 | 1169 | 1.59 | 5040 | 10808 |
| Cantor | 0 | 0 | 19 | 19 | 19 | 19 | 19 | 19 | 1.00 | 66 | 66 |
| Cantor | 0.1% | 12 | 31 | 77 | 57 | 41 | 43 | 42 | 1.39 | 143 | 257 |
| Cantor | 1% | 168 | 187 | 376 | 375 | 253 | 210 | 208 | 1.12 | 716 | 1241 |
| Cantor | 5% | 837 | 856 | 1341 | 1345 | 1257 | 1208 | 1167 | 1.41 | 3880 | 4417 |
| digit sum base 6, mod 2 | 0 | 0 | 42 | 42 | 42 | 45 | 47 | 47 | 1.12 | 142 | 142 |
| digit sum base 6, mod 2 | 0.1% | 12 | 54 | 129 | 123 | 77 | 77 | 74 | 1.43 | 221 | 428 |
| digit sum base 6, mod 2 | 1% | 168 | 210 | 808 | 797 | 281 | 243 | 246 | 1.16 | 805 | 2663 |
| digit sum base 6, mod 2 | 5% | 837 | 879 | 2589 | 2595 | 2471 | 1467 | 1277 | 1.67 | 4593 | 8524 |
| Chacon | 0 | 0 | 73 | 73 | 69 | 73 | 80 | 73 | 1.10 | 229 | 244 |
| Chacon | 0.1% | 12 | 85 | 164 | 161 | 102 | 102 | 99 | 1.20 | 301 | 543 |
| Chacon | 1% | 168 | 241 | 871 | 878 | 381 | 321 | 319 | 1.33 | 1063 | 2870 |
| Chacon | 5% | 837 | 910 | 2697 | 2694 | 1541 | 1707 | 1115 | 1.88 | 5315 | 8880 |
| Sturmian √2-1 | 0 | 0 | 36 | 36 | 36 | 36 | 36 | 36 | 1.00 | 122 | 122 |
| Sturmian √2-1 | 0.1% | 12 | 48 | 126 | 118 | 89 | 75 | 71 | 1.56 | 224 | 418 |
| Sturmian √2-1 | 1% | 168 | 204 | 824 | 818 | 724 | 254 | 242 | 1.25 | 836 | 2715 |
| Sturmian √2-1 | 5% | 837 | 873 | 2437 | 2423 | 1358 | 1054 | 1009 | 1.21 | 3334 | 8024 |
| Sturmian e-2 | 0 | 0 | 36 | 36 | 37 | 40 | 38 | 38 | 1.06 | 122 | 122 |
| Sturmian e-2 | 0.1% | 12 | 48 | 131 | 118 | 68 | 65 | 65 | 1.35 | 184 | 434 |
| Sturmian e-2 | 1% | 168 | 204 | 828 | 821 | 457 | 252 | 216 | 1.24 | 806 | 2728 |
| Sturmian e-2 | 5% | 837 | 873 | 2362 | 2369 | 1569 | 1056 | 1092 | 1.21 | 3331 | 7777 |
| Example D.1, u | 0 | 0 | 22 | 22 | 22 | 22 | 22 | 22 | 1.00 | 76 | 76 |
| Example D.1, u | 0.1% | 12 | 34 | 86 | 82 | 52 | 51 | 51 | 1.50 | 156 | 286 |
| Example D.1, u | 1% | 168 | 190 | 716 | 718 | 265 | 233 | 233 | 1.23 | 731 | 2360 |
| Example D.1, u | 5% | 837 | 859 | 2309 | 2308 | 1331 | 1097 | 1005 | 1.28 | 3513 | 7603 |
| quadratic growth, 3 symbols | 0 | 0 | 537 | 537 | 544 | 547 | 205 | 205 | 0.38 | 670 | 1771 |
| quadratic growth, 3 symbols | 0.1% | 12 | 549 | 536 | 547 | 231 | 221 | 219 | 0.40 | 716 | 1767 |
| quadratic growth, 3 symbols | 1% | 168 | 705 | 587 | 579 | 385 | 375 | 373 | 0.53 | 1223 | 1935 |
| quadratic growth, 3 symbols | 5% | 837 | 1374 | 1362 | 1363 | 1055 | 1028 | 1029 | 0.75 | 3375 | 4486 |
| period 31, 3 symbols | 0 | 0 | 21 | 21 | 21 | 21 | 21 | 21 | 1.00 | 69 | 72 |
| period 31, 3 symbols | 0.1% | 12 | 33 | 84 | 34 | 34 | 34 | 34 | 1.03 | 112 | 280 |
| period 31, 3 symbols | 1% | 168 | 189 | 756 | 190 | 190 | 190 | 190 | 1.01 | 625 | 2491 |
| period 31, 3 symbols | 5% | 837 | 858 | 2974 | 1843 | 1854 | 884 | 881 | 1.03 | 2896 | 9791 |
| **all nine** | 0 | **0** | **934** | **934** | **943** | **936** | **597** | **583** | **0.64** | | |
| **all nine** | 0.1% | **108** | **1042** | **1582** | **1471** | **854** | **847** | **830** | **0.81** | | |
| **all nine** | 1% | **1512** | **2446** | **6979** | **5872** | **3632** | **2574** | **2497** | **1.05** | | |
| **all nine** | 5% | **7533** | **8467** | **21354** | **18747** | **14288** | **11063** | **9744** | **1.31** | | |

* **The result holds up**: 1.05 times `m + k` at 1% and 1.31 times at 5%
  in all, where LZP is at 2.9 and 2.5; on single sequences, between 1.01
  and 1.88 times, and less than once on the quadratic-growth word. Without
  that word the totals are 1.26 and 1.41 times `m + k`.
* **The quadratic-growth word** is the sequence of the README on which the
  Lempel-Ziv bound is weak: `z = Θ(√n)`, and LZP makes 537 mistakes on it.
  The vote over its beliefs makes 205 without any noise, and with 5% of the
  symbols changed fewer mistakes (1 028) than LZP does (1 362).

### 3.3 Berlekamp-Massey with noise

The outputs of registers over the field of `p` elements, 16384 symbols. After a changed symbol at position `t`, the shortest register for what Berlekamp-Massey (BM) has read is longer than `t`, and BM has found it only at position `2 t`; the next changed symbol usually comes before that. With a cap of 64 cells it starts again when the register gets longer than that. The tolerant one is the vote of `strpred::noise` over the capped one, at most 16 hypotheses. The last three columns are its mistakes beyond those without noise, for each changed symbol: with the noise of the other columns, and then the mean and the worst of 8 seeds of the noise.

| register | p | changed | symbols changed | LZP | BM | BM, cap 64 | tolerant BM | certificate | for each changed symbol | mean of 8 seeds | worst |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| x^8 + x^4 + x^3 + x^2 + 1, period 255 | 2 | 0 | 0 | 168 | 6 | 6 | 6 | 20 | - | - | - |
| x^8 + x^4 + x^3 + x^2 + 1, period 255 | 2 | 0.1% | 12 | 284 | 4083 | 127 | 19 | 63 | 1.08 | 1.07 | 1.10 |
| x^8 + x^4 + x^3 + x^2 + 1, period 255 | 2 | 1% | 168 | 1571 | 8101 | 2277 | 175 | 576 | 1.01 | 1.04 | 1.28 |
| x^8 + x^4 + x^3 + x^2 + 1, period 255 | 2 | 5% | 837 | 4871 | 8126 | 7015 | 845 | 2778 | 1.00 | 1.07 | 1.23 |
| x^16 + x^5 + x^3 + x^2 + 1, period 65 535 | 2 | 0 | 0 | 8508 | 6 | 6 | 6 | 23 | - | - | - |
| x^16 + x^5 + x^3 + x^2 + 1, period 65 535 | 2 | 0.1% | 12 | 8506 | 4190 | 221 | 24 | 76 | 1.50 | 1.33 | 1.50 |
| x^16 + x^5 + x^3 + x^2 + 1, period 65 535 | 2 | 1% | 168 | 8325 | 7967 | 3312 | 177 | 589 | 1.02 | 1.08 | 1.39 |
| x^16 + x^5 + x^3 + x^2 + 1, period 65 535 | 2 | 5% | 837 | 8236 | 8136 | 7565 | 961 | 3099 | 1.14 | 1.11 | 1.29 |
| random register of length 32 | 2 | 0 | 0 | 8200 | 28 | 28 | 28 | 92 | - | - | - |
| random register of length 32 | 2 | 0.1% | 12 | 8184 | 4376 | 393 | 41 | 135 | 1.08 | 1.59 | 4.44 |
| random register of length 32 | 2 | 1% | 168 | 8127 | 8068 | 4771 | 197 | 648 | 1.01 | 1.28 | 1.68 |
| random register of length 32 | 2 | 5% | 837 | 8314 | 8148 | 8082 | 1009 | 3281 | 1.17 | 1.78 | 2.57 |
| random register of length 64 | 2 | 0 | 0 | 8206 | 66 | 66 | 66 | 217 | - | - | - |
| random register of length 64 | 2 | 0.1% | 12 | 8239 | 4707 | 803 | 144 | 474 | 6.50 | 3.20 | 6.50 |
| random register of length 64 | 2 | 1% | 168 | 8381 | 8130 | 6794 | 685 | 2254 | 3.68 | 1.81 | 3.68 |
| random register of length 64 | 2 | 5% | 837 | 8167 | 8155 | 8211 | 2773 | 8149 | 3.23 | 9.09 | 10.23 |
| random register of length 8, three symbols | 3 | 0 | 0 | 2282 | 10 | 10 | 10 | 33 | - | - | - |
| random register of length 8, three symbols | 3 | 0.1% | 12 | 2422 | 7424 | 154 | 23 | 76 | 1.08 | 1.07 | 1.10 |
| random register of length 8, three symbols | 3 | 1% | 168 | 4042 | 10849 | 3560 | 179 | 589 | 1.01 | 1.06 | 1.42 |
| random register of length 8, three symbols | 3 | 5% | 837 | 8022 | 10917 | 9758 | 849 | 2791 | 1.00 | 1.13 | 1.35 |
| random register of length 4, 251 symbols | 251 | 0 | 0 | 16315 | 7 | 7 | 7 | 23 | - | - | - |
| random register of length 4, 251 symbols | 251 | 0.1% | 12 | 16315 | 11081 | 127 | 20 | 66 | 1.08 | 1.07 | 1.10 |
| random register of length 4, 251 symbols | 251 | 1% | 168 | 16313 | 16184 | 3923 | 176 | 579 | 1.01 | 1.01 | 1.01 |
| random register of length 4, 251 symbols | 251 | 5% | 837 | 16326 | 16284 | 13339 | 845 | 2781 | 1.00 | 1.06 | 1.43 |

* **Alone, Berlekamp-Massey recovers from one changed symbol only when the
  sequence has doubled.** A register that produces a prefix with a wrong
  symbol at position `t` has to hold everything before it: its length is
  `t + L + 1`, and Berlekamp-Massey has it at position `2 (t + L + 1)`.
  With one symbol changed at position 1 000 of the output of the register
  of length 8, it makes 269 mistakes, the last one at position 2 015. With
  noise at a constant rate the next changed symbol comes first: 4 083
  mistakes for 12 changed symbols, and chance from 1% on.
* **A cap on the register makes it start again**, which is enough when
  changed symbols are rare (127 mistakes for 12 of them: ten for each) and
  not when they are not: 2 277 mistakes at 1%, and 7 015 at 5%, not far
  from chance.
* **The vote over beliefs repairs short registers**: for registers of
  length 4, 8 and 16 over fields of 2, 3 and 251 elements, 1.01 to 1.13
  mistakes for a changed symbol at 1% and 5% on average over eight seeds of
  the noise — the changed symbols themselves and little else — and 1.4 at
  worst. Once a hypothesis holds the right register it is settled, and the
  equation contradicts every changed symbol at once.
* **The register has to be found first, and between two changed symbols.**
  That takes at least `2 L` symbols in a row without a change, and then 8
  right guesses. A changed symbol that comes earlier sends every hypothesis
  back to the start, and the extra mistakes of the table are these. For
  the register of linear complexity 30 they are 1.3 to 1.8 for a changed
  symbol on average, and up to 4.4 at 0.1%.
* **A long register is rarely found at 5%.** The random register of length 64
  has linear complexity 61, so the stretch is 122 symbols; with one symbol
  in twenty changed, one position in five hundred starts such a stretch.
  The 2 773 mistakes of the table are the one seed of eight in which it is
  found; in the other seven the vote makes 8 126 to 8 279, as many as a
  coin. At 1% it is found with every seed (243 to 685 mistakes for 149 to
  180 changed symbols).

### 3.4 TP and P³ as the base

Sequences of 16384 symbols that are automatic in base 2, with TP in base 2 and P³ over {2} alone and as the base of the vote of `strpred::noise`, at most 4 and at most 16 hypotheses. The states are those that TP alone holds at the end, over all its depths. The last two columns are the mistakes beyond those without noise, for each changed symbol, of TP alone and of the tolerant LZP of the first table.

| sequence | changed | symbols changed | TP(2) | tolerant, width 4 | width 16 | states of TP(2) | P³({2}) | tolerant, width 4 | width 16 | TP(2), for each changed symbol | tolerant LZP |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 0 | 0 | 28 | 31 | 32 | 29 | 51 | 51 | 51 | - | - |
| Thue-Morse | 0.1% | 12 | 59 | 54 | 54 | 126 | 141 | 70 | 70 | 2.58 | 3.50 |
| Thue-Morse | 1% | 168 | 318 | 309 | 288 | 494 | 599 | 570 | 467 | 1.73 | 1.45 |
| Thue-Morse | 5% | 837 | 1283 | 1262 | 1243 | 1091 | 1875 | 1776 | 1875 | 1.50 | 1.81 |
| Rudin-Shapiro | 0 | 0 | 57 | 57 | 57 | 52 | 104 | 104 | 104 | - | - |
| Rudin-Shapiro | 0.1% | 12 | 105 | 101 | 102 | 143 | 210 | 212 | 157 | 4.00 | 4.42 |
| Rudin-Shapiro | 1% | 168 | 430 | 416 | 428 | 574 | 801 | 740 | 829 | 2.22 | 2.82 |
| Rudin-Shapiro | 5% | 837 | 1594 | 1577 | 1599 | 1214 | 2309 | 2200 | 2168 | 1.84 | 2.76 |
| period-doubling | 0 | 0 | 26 | 26 | 26 | 41 | 33 | 33 | 33 | - | - |
| period-doubling | 0.1% | 12 | 53 | 55 | 45 | 126 | 152 | 71 | 59 | 2.25 | 6.17 |
| period-doubling | 1% | 168 | 316 | 309 | 280 | 487 | 474 | 418 | 287 | 1.73 | 2.17 |
| period-doubling | 5% | 837 | 1283 | 1258 | 1262 | 1084 | 1527 | 1538 | 1047 | 1.50 | 1.33 |

* **The vote adds little to TP**: at 16 hypotheses, between 11% fewer
  mistakes and 0.3% more at 1% and 5%. A wrong belief has to be
  contradicted soon for the vote to tell the hypotheses apart. LZP follows
  a match and Berlekamp-Massey an equation, and both are contradicted by
  the next symbols; in TP a symbol that is believed or not changes an entry
  of a table that is read again much later.
* **TP does not need it, for mistakes**: 1.5 to 2.2 for a changed symbol,
  less than the tolerant LZP on Rudin-Shapiro, and now more, now less on
  the other two.
* **But TP keeps every changed symbol.** Thue-Morse is computed by an
  automaton with two states, and TP holds 29 over all its depths; with 12
  changed symbols it holds 126, with 168 of them 494, and with 837 of them
  1 091. No small automaton computes the noisy sequence, so the bound on
  the states is gone, and with it the bound on the time: a tolerant TP
  would have to forget, which is another algorithm.
* **For P³ the vote helps when changed symbols are rare, and is a lottery
  when they are not.** With twelve of them it halves the mistakes on
  Thue-Morse and on the period-doubling word (70 for 141, 59 for 152). At
  1% and 5% the outcome goes from 39% fewer mistakes (the period-doubling
  word at 1%: 287 against 474) over none fewer (Thue-Morse at 5%) to a few
  more (Rudin-Shapiro at 1%: 829 against 801).

### 3.5 Votes

The vote of `strpred::wm` over LZP, P³({2,3}) and Berlekamp-Massey (BM) with a register of at most 64 cells, and the vote over the tolerant LZP, the same P³ and the tolerant BM, on 16384 symbols. The bound is that of the second vote, `2.41 (min + log₂ 3)` for the least number of mistakes among its three experts; it is asserted.

| sequence | changed | symbols changed | LZP | P³({2,3}) | BM | their vote | tolerant LZP | tolerant BM | vote with the tolerant ones | its bound |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 0 | 0 | 116 | 62 | 7132 | 64 | 117 | 7132 | 64 | 153 |
| Thue-Morse | 0.1% | 12 | 218 | 294 | 7884 | 221 | 159 | 7056 | 160 | 387 |
| Thue-Morse | 1% | 168 | 1133 | 1252 | 8980 | 1135 | 360 | 7270 | 361 | 871 |
| Thue-Morse | 5% | 837 | 3157 | 3015 | 8413 | 3017 | 1632 | 8021 | 1634 | 3936 |
| Fibonacci | 0 | 0 | 84 | 621 | 3944 | 86 | 85 | 4494 | 87 | 209 |
| Fibonacci | 0.1% | 12 | 148 | 662 | 4081 | 150 | 108 | 4565 | 110 | 264 |
| Fibonacci | 1% | 168 | 931 | 967 | 6049 | 933 | 377 | 5971 | 379 | 912 |
| Fibonacci | 5% | 837 | 2722 | 1943 | 7974 | 1945 | 1240 | 7119 | 1242 | 2992 |
| period 7 | 0 | 0 | 6 | 73 | 4 | 5 | 6 | 4 | 5 | 13 |
| period 7 | 0.1% | 12 | 54 | 212 | 102 | 56 | 19 | 17 | 18 | 45 |
| period 7 | 1% | 168 | 493 | 588 | 1886 | 494 | 175 | 173 | 174 | 421 |
| period 7 | 5% | 837 | 2025 | 1712 | 6575 | 1722 | 846 | 843 | 844 | 2035 |
| mixed radix, irregular 2s and 3s, width 6 | 0 | 0 | 679 | 200 | 6628 | 204 | 715 | 5279 | 204 | 486 |
| mixed radix, irregular 2s and 3s, width 6 | 0.1% | 12 | 780 | 347 | 6647 | 350 | 766 | 5261 | 348 | 840 |
| mixed radix, irregular 2s and 3s, width 6 | 1% | 168 | 1802 | 936 | 7005 | 939 | 1330 | 5213 | 937 | 2259 |
| mixed radix, irregular 2s and 3s, width 6 | 5% | 837 | 3793 | 2386 | 7441 | 2399 | 3111 | 5705 | 2407 | 5753 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 0 | 0 | 8508 | 8295 | 6 | 7 | 8212 | 6 | 7 | 18 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 0.1% | 12 | 8506 | 8322 | 221 | 222 | 8239 | 24 | 25 | 62 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 1% | 168 | 8325 | 8255 | 3312 | 3313 | 8188 | 177 | 178 | 430 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 5% | 837 | 8236 | 8164 | 7565 | 7581 | 8150 | 961 | 966 | 2319 |

* **The vote is only as good as its best expert, and with noise the plain
  experts are bad.** The vote over LZP, P³ and Berlekamp-Massey makes 1 135
  mistakes on Thue-Morse at 1% and 7 581 on the shift register at 5%.
* **With the tolerant experts in their place it makes 361 and 966.** In the
  twenty rows it is at most 21 mistakes above the best of its three
  experts; the bound of the vote allows 2.41 times that expert's count.
* **Each class keeps its expert.** On the mixed-radix sequence P³, as it
  is, remains the best one at every rate (936 mistakes at 1%, where the
  tolerant LZP makes 1 330), and the vote follows it; on the register it
  follows the tolerant Berlekamp-Massey, and on Thue-Morse and the
  Fibonacci word, once there is noise, the tolerant LZP. On period 7 the
  two tolerant experts are within three mistakes of each other.

### 3.6 The parameters

Mistakes of the tolerant LZP on the eight sequences of the tables above, 16384 symbols each, summed over three seeds of the noise. The first row is what the hypothesis that believes the sequence without its noise pays, `m + k`; in bold, the parameters of `Tolerant::new`; every other row changes one of them.

| | no noise | 0.1% | 1% | 5% |
|---|--:|--:|--:|--:|
| m + k | 4050 | 4330 | 8018 | 23882 |
| LZP | 4050 (1.00) | 6029 (1.39) | 25708 (3.21) | 71624 (3.00) |
| **width 16, 2 bits, patience 8, cap 3** | 3936 (0.97) | 4970 (1.15) | 11991 (1.50) | 39449 (1.65) |
| width 2 | 4029 (0.99) | 5776 (1.33) | 22174 (2.77) | 60410 (2.53) |
| width 4 | 4083 (1.01) | 5217 (1.20) | 14414 (1.80) | 44412 (1.86) |
| width 8 | 4128 (1.02) | 5055 (1.17) | 13313 (1.66) | 41841 (1.75) |
| width 32 | 3933 (0.97) | 4861 (1.12) | 11836 (1.48) | 37579 (1.57) |
| width 64 | 3936 (0.97) | 4828 (1.12) | 11839 (1.48) | 37786 (1.58) |
| 1 bit for a disagreement | 3939 (0.97) | 5147 (1.19) | 13480 (1.68) | 41847 (1.75) |
| 3 bits for a disagreement | 3999 (0.99) | 5004 (1.16) | 12254 (1.53) | 38889 (1.63) |
| patience 0 | 3996 (0.99) | 5018 (1.16) | 12337 (1.54) | 43260 (1.81) |
| patience 2 | 4152 (1.03) | 5058 (1.17) | 11991 (1.50) | 38300 (1.60) |
| patience 4 | 4146 (1.02) | 5053 (1.17) | 12673 (1.58) | 39118 (1.64) |
| patience 16 | 4101 (1.01) | 5081 (1.17) | 12613 (1.57) | 43368 (1.82) |
| patience 32 | 3873 (0.96) | 4814 (1.11) | 13062 (1.63) | 49921 (2.09) |
| cap 2 | 3957 (0.98) | 5006 (1.16) | 12123 (1.51) | 39592 (1.66) |
| cap 4 | 3912 (0.97) | 4939 (1.14) | 11995 (1.50) | 39370 (1.65) |
| cap 6 | 3897 (0.96) | 4943 (1.14) | 12012 (1.50) | 39347 (1.65) |

These totals are over the sequences on which the parameters were chosen, so
they say how flat the choice is, not how good it is; §3.2 is the check.

* **Width**: most of the gain is there at 16. 32 or 64 hypotheses make 1%
  to 5% fewer mistakes for two to four times the work.
* **Bits for a disagreement**: 2 is better than 1 or 3 at 1%, and 3 is
  slightly better at 5%.
* **Patience**: letting every hypothesis trust at once (0) or making it
  wait long (16, 32) costs 10% to 27% at 5%. A patience of 2 gives the same
  total as 8 at 1% (by chance: the single runs differ), is 3% better at 5%
  and 5% worse without noise.
* **The cap** on the bits of a choice hardly matters.

### 3.7 Time

Microseconds per symbol on 16384 symbols, one run at a time. A round of the tolerant predictor costs `width` updates of the base, and a copy of its state for every hypothesis that splits and is kept.

| sequence | changed | LZP | tolerant LZP, width 4 | width 16 | width 64 | BM, cap 64 | tolerant BM, width 16 |
|---|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 0 | 0.59 | 3.30 | 13.96 | 58.98 | 0.09 | 0.22 |
| Thue-Morse | 0.1% | 0.68 | 3.58 | 14.60 | 61.71 | 0.09 | 0.84 |
| Thue-Morse | 1% | 0.95 | 4.24 | 16.53 | 64.53 | 0.10 | 2.47 |
| Thue-Morse | 5% | 1.31 | 5.65 | 21.00 | 84.39 | 0.10 | 2.61 |
| period 100, 5 symbols | 0 | 1.14 | 1.38 | 1.37 | 1.36 | 0.14 | 0.26 |
| period 100, 5 symbols | 0.1% | 1.27 | 5.94 | 22.40 | 85.02 | 0.14 | 0.26 |
| period 100, 5 symbols | 1% | 1.78 | 6.76 | 24.49 | 91.23 | 0.14 | 2.25 |
| period 100, 5 symbols | 5% | 2.25 | 7.77 | 27.42 | 98.76 | 0.14 | 3.24 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 0 | 1.61 | 7.60 | 41.69 | 204.02 | 0.02 | 1.30 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 0.1% | 1.61 | 3.54 | 34.51 | 197.12 | 0.02 | 1.16 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 1% | 1.64 | 8.98 | 35.82 | 249.63 | 0.06 | 1.39 |
| shift register x^16 + x^5 + x^3 + x^2 + 1 | 5% | 1.59 | 6.75 | 35.86 | 248.98 | 0.10 | 2.17 |

* **The cost is the width times the base, and a little more.** On
  Thue-Morse the 16 hypotheses take 14 to 21 µs for a symbol where LZP
  takes 0.6 to 1.3: 16 to 24 times as long. Four hypotheses take a quarter
  of that, and 64 four times as much.
* **Without noise it can cost next to nothing.** On the period of 100 LZP
  makes its 86 mistakes among the first 103 symbols, before it is ever
  settled; no hypothesis splits, and at every width the raw one is alone:
  1.4 µs for a symbol where LZP takes 1.1.
* **A base with a large state is dear to copy.** On the shift register LZP
  is at chance and its index does not compress. 16 hypotheses take 35 to
  42 µs for a symbol, and 64 take 200 to 250: 120 to 160 times LZP.
* **The tolerant Berlekamp-Massey takes 0.2 to 3.2 µs for a symbol**, for
  registers of at most 64 cells.
* **In the vote of §3.5 the slow expert is P³**, not the tolerant ones:
  with 5% of the symbols changed it takes 0.5 to 28 milliseconds for a
  symbol (§1).

## 4. The earlier approaches, on the same noise

### 4.1 PPM, CTW and LZ78

[BENCHMARKS.md](BENCHMARKS.md) §5 runs the earlier approaches, in the
implementations of their authors, on the sequences of the README. Here they
are run on the eight sequences of §1 and on two shift registers, with the
same changed symbols: PPM-C and binary CTW from the Java code of Begleiter,
El-Yaniv and Yona (JAIR 2004) and the LZ78 sequential probability assignment
of Sagan and Weissman, through the drivers of
[`bench/drivers`](bench/drivers/README.md), and the back-off yardstick of the
harness. PPM-C was run at fourteen orders from 1 to 64 and CTW at six depths
from 8 to 256; each cell shows the best of these runs, chosen in hindsight
for that sequence, with its parameter in brackets. The predictors of this
crate have nothing to choose. The tolerant vote is the vote of §3.5.

Wrong guesses among 16 384, with 1% of the symbols changed:

| sequence | n | LZP | P³({2,3}) | tolerant LZP | tolerant BM | tolerant vote | back-off (order ≤ 16) | PPM-C | BI-CTW | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 16384 | 1133 | 1252 | 360 | 7270 | 361 | 1088 (16) | 2964 (48) | 786 (64) | 3165 | 2606 |
| Rudin-Shapiro | 16384 | 1435 | 1853 | 659 | 6936 | 661 | 1472 (12) | 2970 (32) | 1010 (64) | 4430 | 3958 |
| period-doubling | 16384 | 1055 | 610 | 439 | 444 | 440 | 915 (16) | 1608 (19) | 588 (64) | 2224 | 2008 |
| Fibonacci | 16384 | 931 | 967 | 377 | 5971 | 379 | 800 (12) | 1691 (7) | 534 (128) | 1728 | 1381 |
| Tribonacci, 3 symbols | 16384 | 769 | 3386 | 361 | 9233 | 363 | 658 (15) | 1464 (32) | 637 (128) | 2067 | 1527 |
| period 7 | 16384 | 493 | 588 | 175 | 173 | 174 | 204 (12) | 295 (15) | 212 (16) | 1186 | 752 |
| period 100, 5 symbols | 16384 | 951 | 2563 | 267 | 13160 | 268 | 670 (6) | 655 (48) | 841 (32) | 5202 | 3149 |
| mixed radix, irregular 2s and 3s, width 6 | 16384 | 1802 | 936 | 1330 | 5213 | 937 | 1898 (16) | 3097 (7) | 1818 (32) | 3761 | 3164 |
| shift register of length 8, period 255 | 16384 | 1571 | 9588 | 485 | 175 | 177 | 1002 (14) | 8268 (1) | 1119 (8) | 7551 | 7496 |
| shift register of length 16, period 65535 | 16384 | 8325 | 8255 | 8188 | 177 | 178 | 8182 (4) | 8195 (9) | 8085 (8) | 8207 | 8173 |

With 5% changed:

| sequence | n | LZP | P³({2,3}) | tolerant LZP | tolerant BM | tolerant vote | back-off (order ≤ 16) | PPM-C | BI-CTW | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 16384 | 3157 | 3015 | 1632 | 8021 | 1634 | 2273 (15) | 3844 (19) | 2276 (32) | 4552 | 4070 |
| Rudin-Shapiro | 16384 | 3899 | 4187 | 2493 | 8014 | 2494 | 3019 (14) | 4533 (15) | 2876 (32) | 5742 | 5480 |
| period-doubling | 16384 | 2744 | 1496 | 1190 | 1190 | 1192 | 1852 (16) | 2507 (17) | 1814 (64) | 3366 | 3132 |
| Fibonacci | 16384 | 2722 | 1943 | 1240 | 7119 | 1242 | 1758 (13) | 2520 (15) | 1700 (64) | 3005 | 2625 |
| Tribonacci, 3 symbols | 16384 | 2446 | 4455 | 1180 | 10214 | 1182 | 1809 (15) | 2407 (25) | 1952 (64) | 3260 | 2762 |
| period 7 | 16384 | 2025 | 1712 | 846 | 843 | 844 | 1046 (14) | 1372 (9) | 1048 (32) | 2628 | 2124 |
| period 100, 5 symbols | 16384 | 3584 | 5019 | 1535 | 13122 | 1536 | 2354 (7) | 2366 (48) | 2886 (32) | 6549 | 4934 |
| mixed radix, irregular 2s and 3s, width 6 | 16384 | 3793 | 2386 | 3111 | 5705 | 2407 | 3744 (16) | 3959 (1) | 3506 (32) | 4707 | 4213 |
| shift register of length 8, period 255 | 16384 | 4871 | 8948 | 2889 | 845 | 847 | 3365 (15) | 8170 (3) | 3772 (16) | 7946 | 7954 |
| shift register of length 16, period 65535 | 16384 | 8236 | 8164 | 8150 | 961 | 966 | 8228 (6) | 8194 (19) | 8166 (8) | 8211 | 8287 |

* **For LZP alone, noise turns the comparison around.** Without noise it
  makes 1.3 to 4.2 times fewer mistakes than the best of the others on six
  of the eight sequences, and is level with them on the two periodic ones.
  With 1% of the symbols changed it makes more than the best of them on
  seven of the eight (1 133 against 786 on Thue-Morse), and with 5% on all
  eight. CTW, the best of the others on six of the eight at 1%, mixes over
  all the lengths of the context, so a changed symbol spoils one of its
  counts among many; LZP takes its longest match at its word.
* **The tolerant vote is ahead on every row**: at 1% it makes 1.2 to 2.4
  times fewer mistakes than the best of the others on the eight sequences
  (361 against 786 on Thue-Morse, 268 against 655 on period 100, 174
  against 204 on period 7), and at 5% 1.2 to 1.5 times fewer (1 634 against
  2 273 on Thue-Morse; 2 494 against 2 876 on Rudin-Shapiro, the closest
  row).
* **On the shift registers nothing else comes near**: 177 and 178 mistakes
  at 1% where the best of the others makes 1 002 and 8 085, and 847 and 966
  at 5% against 3 365 and 8 166. The register of length 16 is a coin for
  all of them at every rate.
* These are single runs with one seed of the noise; for the predictors of
  this crate, §3.3 and §3.6 say how much a seed matters.

With 0.1% changed, and without noise:

| sequence | n | LZP | P³({2,3}) | tolerant LZP | tolerant BM | tolerant vote | back-off (order ≤ 16) | PPM-C | BI-CTW | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 16384 | 218 | 294 | 159 | 7056 | 160 | 788 (16) | 2737 (64) | 361 (128) | 2872 | 2276 |
| Rudin-Shapiro | 16384 | 329 | 366 | 239 | 7014 | 244 | 1089 (9) | 2572 (32) | 386 (128) | 4154 | 3580 |
| period-doubling | 16384 | 210 | 224 | 149 | 430 | 150 | 818 (12) | 1262 (64) | 236 (128) | 1878 | 1624 |
| Fibonacci | 16384 | 148 | 662 | 108 | 4565 | 110 | 603 (13) | 1507 (9) | 181 (256) | 1469 | 1091 |
| Tribonacci, 3 symbols | 16384 | 122 | 2823 | 87 | 8670 | 89 | 400 (15) | 1231 (13) | 223 (128) | 1809 | 1211 |
| period 7 | 16384 | 54 | 212 | 19 | 17 | 18 | 32 (6) | 36 (5) | 34 (16) | 961 | 521 |
| period 100, 5 symbols | 16384 | 153 | 1493 | 110 | 12949 | 111 | 130 (6) | 126 (32) | 241 (32) | 4937 | 2783 |
| mixed radix, irregular 2s and 3s, width 6 | 16384 | 780 | 347 | 766 | 5261 | 348 | 1291 (16) | 2806 (7) | 1150 (32) | 3500 | 2937 |
| shift register of length 8, period 255 | 16384 | 284 | 9910 | 189 | 19 | 21 | 250 (8) | 8380 (1) | 363 (8) | 7588 | 7559 |
| shift register of length 16, period 65535 | 16384 | 8506 | 8322 | 8239 | 24 | 25 | 8176 (3) | 8219 (7) | 8124 (16) | 8198 | 8177 |

| sequence | n | LZP | P³({2,3}) | tolerant LZP | tolerant BM | tolerant vote | back-off (order ≤ 16) | PPM-C | BI-CTW | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 16384 | 116 | 62 | 117 | 7132 | 64 | 1049 (13) | 2632 (25) | 319 (128) | 2802 | 2147 |
| Rudin-Shapiro | 16384 | 187 | 142 | 186 | 8128 | 143 | 1041 (9) | 2544 (25) | 329 (128) | 4081 | 3570 |
| period-doubling | 16384 | 150 | 47 | 75 | 202 | 48 | 866 (12) | 1198 (64) | 194 (256) | 1835 | 1601 |
| Fibonacci | 16384 | 84 | 621 | 85 | 4494 | 87 | 573 (12) | 1482 (5) | 133 (256) | 1459 | 1087 |
| Tribonacci, 3 symbols | 16384 | 42 | 2861 | 42 | 8609 | 44 | 363 (15) | 1205 (13) | 177 (128) | 1827 | 1197 |
| period 7 | 16384 | 6 | 73 | 6 | 4 | 5 | 6 (5) | 5 (5) | 7 (8) | 949 | 510 |
| period 100, 5 symbols | 16384 | 86 | 1470 | 86 | 12928 | 88 | 82 (6) | 78 (48) | 191 (32) | 4896 | 2749 |
| mixed radix, irregular 2s and 3s, width 6 | 16384 | 679 | 200 | 715 | 5279 | 204 | 1239 (16) | 2785 (7) | 1095 (32) | 3505 | 2933 |
| shift register of length 8, period 255 | 16384 | 168 | 6862 | 168 | 6 | 8 | 189 (8) | 8403 (1) | 311 (8) | 7697 | 7722 |
| shift register of length 16, period 65535 | 16384 | 8508 | 8295 | 8212 | 6 | 7 | 8192 (4) | 8199 (3) | 8167 (16) | 8205 | 8134 |

With twelve changed symbols the tolerant vote makes 1.1 to 3.3 times fewer
mistakes than the best of the others on the eight sequences; the closest
row is period 100, with 111 against 126. Without noise it is the vote of
[BENCHMARKS.md](BENCHMARKS.md) with two of its experts replaced, and makes
the same mistakes within one (§3.5). PPM-C is then level with it on period
7, with 5 mistakes each, and PPM-C and the back-off yardstick are ahead on
period 100, with 78 and 82 against 88: the one row of the four tables on
which another predictor wins.

### 4.2 Two pretrained forecasting models

[BENCHMARKS.md](BENCHMARKS.md) §5.7 gives the sequences of the README,
without noise, to pretrained forecasting models. The symbols are read as
numbers; a model sees a window of them and forecasts one step; the symbol
nearest to its median forecast is its guess. Here the two best models of
that comparison, Chronos-2 and TimesFM 3.0, get the ten sequences of §4.1
with their noise, and a window of 2 048 symbols (fewer near the beginning
of a sequence). They are asked at 128 random positions of every sequence,
the same for both and at every rate.

The predictors of this crate are scored at these positions twice: having
read the whole sequence up to there, and starting afresh from the 2 048
symbols of the window. The vote of §3.5 is scored with the whole past only:
P³ is too slow on noisy sequences (§1) to be started afresh at 1 280
positions. Of the 1 280 positions, 19 hold a changed symbol at 1% and 66 at
5%, and nobody can foresee those.

Wrong guesses among the 128 positions of every sequence, with 1% of the
symbols changed:

| sequence | asked | LZP, whole past | tolerant LZP, whole past | tolerant BM, whole past | LZP, same context | tolerant LZP, same context | tolerant BM, same context | most frequent symbol of the context | tolerant vote, whole past | Chronos-2 | TimesFM 3.0 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 128 | 13 | 2 | 59 | 9 | 7 | 62 | 66 | 2 | 10 | 5 |
| Rudin-Shapiro | 128 | 14 | 5 | 54 | 20 | 8 | 52 | 63 | 5 | 20 | 14 |
| period-doubling | 128 | 10 | 2 | 5 | 8 | 3 | 5 | 46 | 2 | 2 | 9 |
| Fibonacci | 128 | 13 | 4 | 44 | 12 | 4 | 45 | 46 | 4 | 3 | 4 |
| Tribonacci, 3 symbols | 128 | 5 | 2 | 76 | 5 | 3 | 79 | 59 | 2 | 4 | 16 |
| period 7 | 128 | 9 | 6 | 6 | 7 | 6 | 6 | 50 | 6 | 6 | 6 |
| period 100, 5 symbols | 128 | 7 | 1 | 106 | 7 | 1 | 103 | 97 | 1 | 0 | 2 |
| mixed radix, irregular 2s and 3s, width 6 | 128 | 12 | 10 | 37 | 13 | 14 | 33 | 52 | 4 | 8 | 14 |
| shift register of length 8, period 255 | 128 | 13 | 6 | 3 | 15 | 5 | 3 | 69 | 3 | 4 | 52 |
| shift register of length 16, period 65535 | 128 | 60 | 62 | 1 | 65 | 62 | 1 | 61 | 1 | 63 | 54 |
| **all, in percent** | 1280 | 12.2 | 7.8 | 30.5 | 12.6 | 8.8 | 30.4 | 47.6 | 2.3 | 9.4 | 13.8 |

With 5% changed:

| sequence | asked | LZP, whole past | tolerant LZP, whole past | tolerant BM, whole past | LZP, same context | tolerant LZP, same context | tolerant BM, same context | most frequent symbol of the context | tolerant vote, whole past | Chronos-2 | TimesFM 3.0 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 128 | 21 | 11 | 66 | 24 | 16 | 65 | 63 | 11 | 16 | 15 |
| Rudin-Shapiro | 128 | 32 | 29 | 58 | 30 | 27 | 59 | 61 | 29 | 27 | 34 |
| period-doubling | 128 | 22 | 9 | 9 | 26 | 10 | 5 | 50 | 9 | 3 | 5 |
| Fibonacci | 128 | 13 | 9 | 48 | 23 | 8 | 56 | 52 | 9 | 7 | 7 |
| Tribonacci, 3 symbols | 128 | 15 | 5 | 75 | 18 | 7 | 75 | 58 | 5 | 8 | 14 |
| period 7 | 128 | 19 | 13 | 13 | 18 | 13 | 13 | 57 | 13 | 13 | 13 |
| period 100, 5 symbols | 128 | 38 | 15 | 104 | 36 | 21 | 96 | 95 | 15 | 8 | 10 |
| mixed radix, irregular 2s and 3s, width 6 | 128 | 32 | 28 | 44 | 36 | 32 | 44 | 48 | 21 | 18 | 31 |
| shift register of length 8, period 255 | 128 | 33 | 27 | 6 | 39 | 12 | 6 | 55 | 6 | 11 | 64 |
| shift register of length 16, period 65535 | 128 | 72 | 64 | 10 | 74 | 65 | 10 | 64 | 10 | 64 | 64 |
| **all, in percent** | 1280 | 23.2 | 16.4 | 33.8 | 25.3 | 16.5 | 33.5 | 47.1 | 10.0 | 13.7 | 20.1 |

Without noise:

| sequence | asked | LZP, whole past | tolerant LZP, whole past | tolerant BM, whole past | LZP, same context | tolerant LZP, same context | tolerant BM, same context | most frequent symbol of the context | tolerant vote, whole past | Chronos-2 | TimesFM 3.0 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 128 | 0 | 1 | 49 | 2 | 2 | 39 | 84 | 0 | 3 | 3 |
| Rudin-Shapiro | 128 | 1 | 1 | 50 | 3 | 3 | 42 | 60 | 1 | 14 | 8 |
| period-doubling | 128 | 0 | 0 | 1 | 0 | 0 | 3 | 47 | 0 | 0 | 14 |
| Fibonacci | 128 | 1 | 2 | 33 | 1 | 1 | 45 | 48 | 2 | 0 | 2 |
| Tribonacci, 3 symbols | 128 | 0 | 0 | 74 | 0 | 0 | 76 | 57 | 0 | 2 | 11 |
| period 7 | 128 | 0 | 0 | 0 | 0 | 0 | 0 | 50 | 0 | 0 | 0 |
| period 100, 5 symbols | 128 | 1 | 1 | 95 | 1 | 1 | 92 | 97 | 1 | 0 | 1 |
| mixed radix, irregular 2s and 3s, width 6 | 128 | 4 | 6 | 35 | 9 | 12 | 34 | 51 | 3 | 7 | 13 |
| shift register of length 8, period 255 | 128 | 0 | 0 | 0 | 0 | 0 | 0 | 68 | 0 | 1 | 45 |
| shift register of length 16, period 65535 | 128 | 68 | 64 | 0 | 69 | 71 | 0 | 63 | 0 | 64 | 60 |
| **all, in percent** | 1280 | 5.9 | 5.9 | 26.3 | 6.6 | 7.0 | 25.9 | 48.8 | 0.5 | 7.1 | 12.3 |

* **Without noise the vote makes 7 mistakes at the 1 280 positions,
  Chronos-2 91 and TimesFM 3.0 157.** The shift register of length 16 has
  a period that is longer than the window: it is a coin for both models,
  as it is for LZP, and the vote has it from Berlekamp-Massey. On the other
  nine sequences the three make 7, 27 and 97 mistakes.
* **With 1% of the symbols changed the vote makes a quarter of the mistakes
  of Chronos-2**: 30 against 120, and 176 for TimesFM 3.0, where 19 of the
  positions hold a changed symbol. On the nine sequences: 29, 57 and 122.
* **With 5% changed, Chronos-2 is level with the vote on those nine
  sequences**: 111 mistakes against 118 at 1 152 positions, 60 of which
  hold a changed symbol. The long register makes the totals 175 against
  128 (and 257 for TimesFM 3.0). Chronos-2 is ahead on the period-doubling
  word (3 mistakes, as many as there are changed symbols, against 9) and
  on period 100 (8 against 15); the vote on Thue-Morse (11 against 16) and
  on both registers (6 against 11, 10 against 64).
* **Noise costs Chronos-2 less than it costs the vote.** From no noise to
  5%, on the nine sequences, Chronos-2 goes from 27 mistakes to 111 and the
  vote from 7 to 118: 84 more and 111 more, where 60 of the positions hold
  a changed symbol. The vote has read the whole past, and its lead is gone
  all the same.
* **Given the same window, the tolerant LZP is level with Chronos-2 at 1%
  and behind at 5%.** Started afresh on the 2 048 symbols it makes 51
  mistakes on the nine sequences at 1%, where Chronos-2 makes 57, and 146
  at 5%, where Chronos-2 makes 111. Without noise LZP makes 16 from the
  window, and Chronos-2 27.
* **TimesFM 3.0 is behind Chronos-2 at every rate**, and close to a coin
  on the register of length 8, whose period of 255 Chronos-2 reads off the
  window: 45, 52 and 64 mistakes against 1, 4 and 11.
* **These are 128 positions for a sequence**, one seed of the noise and one
  draw of the positions. A difference of a few mistakes in a row says
  nothing; the statements above are about sums over nine or ten rows, and
  the two that are close (51 against 57, 111 against 118) are called level.
* **What it says about the distance.** The forecasting models were trained
  on noisy series, and this noise troubles them little. The predictors of
  this crate remember the whole sequence and match it exactly: that puts
  them well ahead without noise, and the tolerant vote keeps the lead at
  1%. At 5% the lead is used up by what a changed symbol costs, and what
  is left is the class: a register is predicted by its equation or not at
  all. The costs are those of BENCHMARKS.md §5.7 — tenths of a second for
  a forecast, against microseconds for a symbol — except that P³ takes
  milliseconds on noisy sequences (§1).

## 5. How it is checked

`Tolerant` keeps, for every hypothesis, a copy of the base and a few
counters, and updates them symbol by symbol. In the reference of
`tests/noise.rs` a hypothesis is nothing but the sequence that it believes:
its cost, its record, whether it is settled and what it guesses are
recomputed in every round by running a new base over the believed sequence
from its start, and the vote is counted in big integers.

| What | How | Coverage |
|---|---|---|
| The hypotheses are exactly the admissible sequences of §2 | every sequence over the alphabet is tried as a believed sequence and replayed from the definition; the set that passes is compared with the hypotheses of `Tolerant`, nothing dropped | every binary word of length 11 and every ternary word of length 7, for three bases (the last symbol; what followed the last occurrence of the last one or two symbols) and five settings of the parameters: 63 525 runs, 413 113 hypotheses |
| Costs, records, settledness and guesses of all hypotheses, their order, and the outcome of the vote, after every symbol | against the reference | every binary word of length 14 and every ternary word of length 8, same bases and settings, nothing dropped (up to 610 hypotheses side by side) |
| With a width, what is dropped is what the definition drops | the reference keeps the same number of hypotheses, the raw one always | the same words at widths 1 to 5 (more than 50 000 hypotheses dropped); 160 random sequences with random parameters and widths up to 13, over four bases, two of them LZP and Berlekamp-Massey with a cap |
| Theorem 1, Theorem 2 for every hypothesis and Corollaries 1 and 2 for every admissible sequence | asserted on the reference; Theorem 2 also as an inequality between integers, on the total weight | every short word above |
| On long runs with a width: one raw hypothesis, which guesses and errs as the base alone and has paid at most `b M + 2` bits; the order; the certificate; Theorem 2 in integers | asserted after every symbol | LZP on four sequences of 6 000 symbols at four rates of noise, widths and penalties; Berlekamp-Massey with a cap on the output of a register at three rates |
| Corollary 2 on noise that is planted where it applies | up to three symbols of a periodic sequence are changed where the base is settled and right; the sequence without them is among the beliefs, with `m + k` disagreements and `k` trusts, and bounds the vote | 60 random periodic sequences of 40 symbols; those that have such a place, more than half of them |
| A choice that was made two and a half times as often as the other is free; the raw hypothesis pays twice one bit | the bits of all records up to 300 choices of each kind, caps 2, 3 and 8 | — |
| In a vote of `strpred::wm` a tolerant predictor errs as it does alone, and the vote keeps its bound; a copy is independent of the original | asserted | two sequences of 5 000 symbols; one of 600 |
| Without noise little is lost; with noise it does what it is for | at most a tenth more mistakes than LZP, and 5; with 2% of the symbols changed, less than half of the mistakes of LZP and less than twice `m + k` on Thue-Morse, and the changed symbols and fewer than 80 more on a register | five sequences of 6 000 symbols; two of 8 000 |
| The mutants | 38 one-line bugs in `src/noise.rs` and in the generator of the noise: a hypothesis that follows without paying, choices that cost nothing or the wrong thing, a settled state reached one round early or late, heirs in the wrong order, a raw hypothesis that is dropped or mistaken for another, a width that is off by one, votes counted by head or won by the smallest mass, bits rounded down, a cap that is off by one, the three bound formulas, a changed symbol that may stay the same | all 38 are caught; the whole crate now has 157 mutants, all caught |

The report asserts Theorem 2, Corollary 1 and the bound of the weighted
majority vote in every run behind every table of §3, and the benchmark
harness has a test that its noisy suite is the one of this document.

## 6. What it does not do

1. **No bound in `m + k` for a vote that keeps 16 hypotheses.** Corollary 2
   needs every hypothesis; the measured ratios, up to 2.4 times `m + k` at
   1% and 5% on seventeen sequences, are observations. A bound would need
   a rule that provably keeps the hypothesis of the clean sequence, or a
   proof that the kept ones are as good.
2. **A changed symbol still costs more than one mistake**: 1.0 to 2.9 for
   the tolerant LZP at 5% (§1), and at that rate a forecasting model that
   sees a window is level with the vote that has read everything (§4.2).
   LZP takes its longest match at its word, and a vote over copies of LZP
   inherits that; a base for which a match with a few wrong symbols is
   still a match would be another predictor, with another proof.
3. **The cost is the width times the base**, plus a copy of the state of
   the base when a hypothesis splits and both children are kept: 16
   predictors instead of one. Sharing the state between hypotheses that
   differ in a few symbols would be the next step for LZP.
4. **A base has to learn between two changed symbols** (§3.3).
   Berlekamp-Massey needs at least `2 L` clean symbols for a register of
   length `L`, and every hypothesis starts from the same symbols: one
   changed symbol in the wrong place sends all of them back. Hypotheses
   that start afresh at later positions would make that cheaper, and are
   not there. Finding a register from a sequence that has no clean stretch
   of that length is another problem, and a hard one: it is close to
   learning parity with noise.
5. **TP and P³ are not repaired by it** (§3.4). TP does not need it for
   its mistakes, but its state grows with every changed symbol; P³ pays
   more mistakes and much more time. For them noise has to be dealt with
   inside the predictor — states that are forgotten, votes that are
   discounted — and the papers have no such rule.
6. **One kind of noise.** Symbols replaced independently, at rates up to
   5%. Insertions and deletions, which shift everything after them, were
   not tried: a hypothesis can replace a symbol, not skip one. Nor were
   bursts, or rates at which two changed symbols often fall within one
   patience.
7. **Towards the forecasting benchmarks**, three more things are left. A
   real-valued series has to be cut into symbols, and then additive noise
   moves most symbols to a neighbouring one: that is not a few wrong
   symbols but nearly all of them a little wrong, and it needs a notion of
   *near* that neither the base predictors nor this vote have. A forecast
   there is a distribution, and the weights of the hypotheses are a
   natural one over their guesses, but nothing is proved about it. And a
   forecast is many steps ahead, which a copy of the predictor rolled
   forward on its own guesses can give (the predictors are `Clone`), again
   without a bound.

## Reproducing

```bash
cargo run --release --bin noise_report
```

prints the eight tables of §1 and §3: a quarter of an hour on four cores,
most of it for P³. `--table K` prints one of them, `--exp E` takes
sequences of `2^E` symbols, and `--seed S` another noise. The mistakes are
the same on every machine; the times are not.

```bash
cargo test --test noise
```

runs the checks of §5, and `cargo run --release --example mutation_testing`
the mutants. For §4, see [`bench/README.md`](bench/README.md): the suite is
`noisy 14 RATE 1`.
