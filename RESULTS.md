# Results on noiseless sequences

Everything below was produced on one core of a cloud VM (rustc 1.97, release
profile) by running each predictor online from an empty state: guess the next
symbol, see it, update.

1. [Lempel-Ziv prediction: LZP and LZM](#lempel-ziv-prediction-lzp-and-lzm)
2. [Prediction from the digits of the position: TP and P³](#prediction-from-the-digits-of-the-position-tp-and-p)

## Lempel-Ziv prediction: LZP and LZM

Output of

```text
cargo run --release --bin lzp_report -- --max-exp 8 --verify-exp 7
```

on one core of a cloud VM (rustc 1.97, release profile), 18 min 46 s in total.
Each sequence is fed symbol by symbol to a fresh `RlbwtLzp` and a fresh
`RlbwtLzm`; a row is the state of that run after `n` symbols.

* **z** — number of LZ77 phrases of the prefix.
* **bound** — the guarantee `z (log₂ n + 1)` on the number of mistakes.
* **runs r** — number of runs of the BWT of the reversed prefix: the size of
  the predictor's state, in runs.
* **state** — heap memory of the run-length structure.
* **ns/symbol** — one prediction plus one update, averaged over the prefix.
  Timings of the shortest prefixes are dominated by warm-up noise.

| sequence | family | n | z | LZP mistakes | LZM mistakes | bound z(log₂n+1) | LZP error rate | runs r | state | LZP ns/symbol | LZM ns/symbol |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| constant | periodic | 10^3 | 2 | 1 | 1 | 22 | 1.0e-3 | 1 | 1 KiB | 318 | 170 |
| constant | periodic | 10^4 | 2 | 1 | 1 | 29 | 1.0e-4 | 1 | 1 KiB | 323 | 169 |
| constant | periodic | 10^5 | 2 | 1 | 1 | 35 | 1.0e-5 | 1 | 1 KiB | 308 | 169 |
| constant | periodic | 10^6 | 2 | 1 | 1 | 42 | 1.0e-6 | 1 | 1 KiB | 280 | 155 |
| constant | periodic | 10^7 | 2 | 1 | 1 | 49 | 1.0e-7 | 1 | 1 KiB | 253 | 177 |
| constant | periodic | 10^8 | 2* | 1 | 1 | 55 | 1.0e-8 | 1 | 1 KiB | 247 | 179 |
| period 7 | periodic | 10^3 | 7 | 8 | 8 | 77 | 8.0e-3 | 7 | 1 KiB | 535 | 220 |
| period 7 | periodic | 10^4 | 7 | 8 | 8 | 100 | 8.0e-4 | 7 | 1 KiB | 559 | 661 |
| period 7 | periodic | 10^5 | 7 | 8 | 8 | 123 | 8.0e-5 | 7 | 1 KiB | 569 | 276 |
| period 7 | periodic | 10^6 | 7 | 8 | 8 | 147 | 8.0e-6 | 7 | 1 KiB | 550 | 256 |
| period 7 | periodic | 10^7 | 7 | 8 | 8 | 170 | 8.0e-7 | 7 | 1 KiB | 495 | 271 |
| period 7 | periodic | 10^8 | 7* | 8 | 8 | 193 | 8.0e-8 | 7 | 1 KiB | 532 | 257 |
| Thue-Morse | 2-automatic | 10^3 | 20 | 62 | 60 | 219 | 6.2e-2 | 27 | 2 KiB | 621 | 365 |
| Thue-Morse | 2-automatic | 10^4 | 26 | 102 | 102 | 371 | 1.0e-2 | 35 | 5 KiB | 685 | 421 |
| Thue-Morse | 2-automatic | 10^5 | 33 | 159 | 166 | 581 | 1.6e-3 | 45 | 5 KiB | 839 | 491 |
| Thue-Morse | 2-automatic | 10^6 | 40 | 227 | 245 | 837 | 2.3e-4 | 57 | 5 KiB | 799 | 456 |
| Thue-Morse | 2-automatic | 10^7 | 46 | 297 | 322 | 1116 | 3.0e-5 | 65 | 8 KiB | 789 | 505 |
| Thue-Morse | 2-automatic | 10^8 | 53* | 388 | 430 | 1461 | 3.9e-6 | 75 | 8 KiB | 748 | 510 |
| period-doubling | 2-automatic | 10^3 | 19 | 72 | 73 | 208 | 7.2e-2 | 17 | 2 KiB | 527 | 249 |
| period-doubling | 2-automatic | 10^4 | 26 | 135 | 136 | 371 | 1.3e-2 | 23 | 2 KiB | 479 | 262 |
| period-doubling | 2-automatic | 10^5 | 33 | 217 | 218 | 581 | 2.2e-3 | 31 | 2 KiB | 473 | 280 |
| period-doubling | 2-automatic | 10^6 | 39 | 317 | 318 | 816 | 3.2e-4 | 37 | 5 KiB | 690 | 365 |
| period-doubling | 2-automatic | 10^7 | 46 | 440 | 441 | 1116 | 4.4e-5 | 43 | 5 KiB | 747 | 487 |
| period-doubling | 2-automatic | 10^8 | 52* | 561 | 562 | 1434 | 5.6e-6 | 51 | 5 KiB | 735 | 501 |
| Rudin-Shapiro | 2-automatic | 10^3 | 30 | 87 | 86 | 329 | 8.7e-2 | 39 | 5 KiB | 802 | 386 |
| Rudin-Shapiro | 2-automatic | 10^4 | 43 | 161 | 157 | 614 | 1.6e-2 | 59 | 5 KiB | 769 | 403 |
| Rudin-Shapiro | 2-automatic | 10^5 | 56 | 269 | 265 | 986 | 2.7e-3 | 79 | 8 KiB | 781 | 394 |
| Rudin-Shapiro | 2-automatic | 10^6 | 70 | 427 | 421 | 1465 | 4.3e-4 | 99 | 9 KiB | 793 | 542 |
| Rudin-Shapiro | 2-automatic | 10^7 | 83 | 591 | 582 | 2013 | 5.9e-5 | 119 | 9 KiB | 794 | 464 |
| Rudin-Shapiro | 2-automatic | 10^8 | 95* | 778 | 770 | 2620 | 7.8e-6 | 137 | 15 KiB | 797 | 499 |
| paperfolding | 2-automatic | 10^3 | 25 | 78 | 78 | 274 | 7.8e-2 | 36 | 5 KiB | 700 | 431 |
| paperfolding | 2-automatic | 10^4 | 34 | 129 | 129 | 486 | 1.3e-2 | 48 | 5 KiB | 749 | 479 |
| paperfolding | 2-automatic | 10^5 | 45 | 204 | 204 | 792 | 2.0e-3 | 62 | 5 KiB | 755 | 481 |
| paperfolding | 2-automatic | 10^6 | 55 | 283 | 283 | 1151 | 2.8e-4 | 76 | 8 KiB | 760 | 494 |
| paperfolding | 2-automatic | 10^7 | 64 | 364 | 364 | 1552 | 3.6e-5 | 88 | 9 KiB | 761 | 501 |
| paperfolding | 2-automatic | 10^8 | 74* | 458 | 458 | 2041 | 4.6e-6 | 100 | 10 KiB | 775 | 511 |
| Cantor | 3-automatic | 10^3 | 14 | 14 | 29 | 154 | 1.4e-2 | 24 | 2 KiB | 480 | 287 |
| Cantor | 3-automatic | 10^4 | 18 | 18 | 46 | 257 | 1.8e-3 | 32 | 2 KiB | 465 | 274 |
| Cantor | 3-automatic | 10^5 | 22 | 22 | 67 | 387 | 2.2e-4 | 40 | 5 KiB | 574 | 360 |
| Cantor | 3-automatic | 10^6 | 26 | 26 | 92 | 544 | 2.6e-5 | 48 | 5 KiB | 693 | 505 |
| Cantor | 3-automatic | 10^7 | 31 | 31 | 134 | 752 | 3.1e-6 | 57 | 6 KiB | 744 | 469 |
| Cantor | 3-automatic | 10^8 | 35* | 35 | 170 | 965 | 3.5e-7 | 65 | 8 KiB | 771 | 509 |
| Fibonacci | Sturmian, morphic | 10^3 | 15 | 42 | 43 | 164 | 4.2e-2 | 15 | 1 KiB | 533 | 330 |
| Fibonacci | Sturmian, morphic | 10^4 | 19 | 75 | 76 | 271 | 7.5e-3 | 19 | 2 KiB | 553 | 324 |
| Fibonacci | Sturmian, morphic | 10^5 | 24 | 124 | 125 | 423 | 1.2e-3 | 23 | 2 KiB | 596 | 331 |
| Fibonacci | Sturmian, morphic | 10^6 | 29 | 184 | 185 | 607 | 1.8e-4 | 29 | 2 KiB | 497 | 336 |
| Fibonacci | Sturmian, morphic | 10^7 | 34 | 257 | 258 | 825 | 2.6e-5 | 33 | 5 KiB | 603 | 388 |
| Fibonacci | Sturmian, morphic | 10^8 | 38* | 327 | 328 | 1048 | 3.3e-6 | 37 | 5 KiB | 684 | 438 |
| Sturmian √2-1 | Sturmian, morphic | 10^3 | 9 | 20 | 21 | 99 | 2.0e-2 | 9 | 1 KiB | 483 | 222 |
| Sturmian √2-1 | Sturmian, morphic | 10^4 | 12 | 35 | 36 | 171 | 3.5e-3 | 11 | 1 KiB | 486 | 228 |
| Sturmian √2-1 | Sturmian, morphic | 10^5 | 14 | 49 | 50 | 247 | 4.9e-4 | 13 | 1 KiB | 485 | 236 |
| Sturmian √2-1 | Sturmian, morphic | 10^6 | 17 | 72 | 73 | 356 | 7.2e-5 | 17 | 2 KiB | 530 | 263 |
| Sturmian √2-1 | Sturmian, morphic | 10^7 | 20 | 98 | 99 | 485 | 9.8e-6 | 19 | 2 KiB | 530 | 323 |
| Sturmian √2-1 | Sturmian, morphic | 10^8 | 22* | 121 | 122 | 607 | 1.2e-6 | 21 | 2 KiB | 541 | 316 |
| Sturmian e-2 | Sturmian, not morphic | 10^3 | 11 | 22 | 20 | 121 | 2.2e-2 | 10 | 1 KiB | 494 | 263 |
| Sturmian e-2 | Sturmian, not morphic | 10^4 | 13 | 35 | 33 | 186 | 3.5e-3 | 12 | 1 KiB | 500 | 305 |
| Sturmian e-2 | Sturmian, not morphic | 10^5 | 15 | 48 | 47 | 264 | 4.8e-4 | 14 | 1 KiB | 511 | 304 |
| Sturmian e-2 | Sturmian, not morphic | 10^6 | 18 | 70 | 68 | 377 | 7.0e-5 | 16 | 1 KiB | 526 | 305 |
| Sturmian e-2 | Sturmian, not morphic | 10^7 | 19 | 79 | 78 | 461 | 7.9e-6 | 18 | 2 KiB | 508 | 318 |
| Sturmian e-2 | Sturmian, not morphic | 10^8 | 21* | 97 | 96 | 579 | 9.7e-7 | 20 | 2 KiB | 528 | 313 |
| Tribonacci | morphic | 10^3 | 13 | 21 | 28 | 143 | 2.1e-2 | 18 | 2 KiB | 682 | 266 |
| Tribonacci | morphic | 10^4 | 17 | 37 | 46 | 243 | 3.7e-3 | 25 | 2 KiB | 705 | 262 |
| Tribonacci | morphic | 10^5 | 21 | 59 | 69 | 370 | 5.9e-4 | 31 | 2 KiB | 701 | 281 |
| Tribonacci | morphic | 10^6 | 25 | 86 | 97 | 523 | 8.6e-5 | 36 | 5 KiB | 867 | 348 |
| Tribonacci | morphic | 10^7 | 28 | 111 | 123 | 679 | 1.1e-5 | 43 | 5 KiB | 854 | 449 |
| Chacon | morphic | 10^3 | 19 | 41 | 42 | 208 | 4.1e-2 | 23 | 2 KiB | 461 | 341 |
| Chacon | morphic | 10^4 | 25 | 72 | 73 | 357 | 7.2e-3 | 31 | 2 KiB | 463 | 340 |
| Chacon | morphic | 10^5 | 31 | 110 | 111 | 546 | 1.1e-3 | 39 | 5 KiB | 547 | 438 |
| Chacon | morphic | 10^6 | 37 | 156 | 157 | 774 | 1.6e-4 | 47 | 5 KiB | 689 | 502 |
| Chacon | morphic | 10^7 | 44 | 211 | 212 | 1067 | 2.1e-5 | 55 | 6 KiB | 763 | 464 |
| quadratic growth | morphic, z = Θ(√n) | 10^3 | 47 | 129 | 89 | 515 | 1.3e-1 | 88 | 9 KiB | 890 | 612 |
| quadratic growth | morphic, z = Θ(√n) | 10^4 | 143 | 417 | 281 | 2043 | 4.2e-2 | 280 | 31 KiB | 959 | 645 |
| quadratic growth | morphic, z = Θ(√n) | 10^5 | 449 | 1335 | 893 | 7907 | 1.3e-2 | 892 | 87 KiB | 1199 | 816 |
| quadratic growth | morphic, z = Θ(√n) | 10^6 | 1416 | 4236 | 2827 | 29639 | 4.2e-3 | 2826 | 294 KiB | 1494 | 745 |
| quadratic growth | morphic, z = Θ(√n) | 10^7 | 4474 | 13410 | 8943 | 108510 | 1.3e-3 | 8942 | 1015 KiB | 1709 | 921 |
| Champernowne (base 2) | control | 10^3 | 127 | 520 | 509 | 1393 | 5.2e-1 | 466 | 34 KiB | 1273 | 949 |
| Champernowne (base 2) | control | 10^4 | 832 | 4788 | 4707 | 11887 | 4.8e-1 | 3902 | 289 KiB | 1795 | 1288 |
| Champernowne (base 2) | control | 10^5 | 6160 | 44656 | 44563 | 108475 | 4.5e-1 | 32316 | 2375 KiB | 1827 | 1937 |
| Champernowne (base 2) | control | 10^6 | 49144 | 432475 | 433813 | 1028661 | 4.3e-1 | 277836 | 25123 KiB | 3241 | 3244 |
| random bits | control | 10^3 | 118 | 488 | 504 | 1294 | 4.9e-1 | 506 | 37 KiB | 1682 | 934 |
| random bits | control | 10^4 | 836 | 4961 | 4950 | 11945 | 5.0e-1 | 5034 | 426 KiB | 1914 | 1347 |
| random bits | control | 10^5 | 6522 | 50084 | 50026 | 114850 | 5.0e-1 | 50082 | 4023 KiB | 2703 | 1920 |
| random bits | control | 10^6 | 53522 | 499128 | 499170 | 1120299 | 5.0e-1 | 500332 | 37198 KiB | 5639 | 4437 |

z: number of LZ77 phrases, checked against an independent suffix-automaton factorization up to n = 10^7 (beyond that, marked *, it is the predictors' own count).
The mistake bound z(log₂n+1) was asserted at every row, for both predictors.

## Prediction from the digits of the position: TP and P³

Output of

```text
cargo run --release --bin digits_report
```

2 min 34 s in total. The program asserts every bound it prints.

### Which predictor handles what

Mistakes on the first `n` symbols; `z` is the number of LZ77 phrases. TP(k) is
Tabular Plurality in base `k`; P³ is run over the arities {2, 3}.

`stopped at t (p% wrong)`: after `t` symbols TP held more than 200 states for
one digit, which proves that no automaton with 200 states computes that prefix
in that base (Kosoy II, Lemma A.8: the states are pairwise distinguishable
residues); until then it had mispredicted `p`% of the symbols.

| sequence | structure | n | z | LZP | TP(2) | TP(3) | TP(6) | P³({2,3}) |
|---|---|--:|--:|--:|--:|--:|--:|--:|
| period 7 | periodic | 65536 | 7 | 8 | 143 | 171 | 249 | 86 |
| Fibonacci | Sturmian | 65536 | 23 | 113 | stopped at 57978 (2% wrong) | stopped at 34901 (4% wrong) | 1589 | 1688 |
| Thue-Morse | 2-automatic | 65536 | 32 | 149 | 32 | stopped at 2540 (45% wrong) | stopped at 64769 (6% wrong) | 70 |
| Rudin-Shapiro | 2-automatic | 65536 | 54 | 255 | 67 | stopped at 2367 (49% wrong) | stopped at 11233 (25% wrong) | 164 |
| Cantor | 3-automatic | 65536 | 21 | 21 | stopped at 44245 (2% wrong) | 21 | 98 | 41 |
| digit sum base 6, mod 2 | 6-automatic | 65536 | 19 | 50 | stopped at 2793 (45% wrong) | stopped at 7147 (22% wrong) | 46 | 50 |
| Example D.1, v_8 | small automaton, digits read right to left | 65536 | 484 | 2079 | 84 | stopped at 5134 (20% wrong) | stopped at 39427 (6% wrong) | 348 |
| Example D.1, u_8 | small automaton, digits read left to right | 65536 | 17 | 25 | stopped at 32969 (2% wrong) | stopped at 8807 (12% wrong) | stopped at 32965 (8% wrong) | 230 |
| random automaton, base 2, 8 states | automaton, digits read right to left | 65536 | 214 | 888 | 109 | stopped at 3627 (31% wrong) | stopped at 20577 (13% wrong) | 291 |
| mixed radix 2, 3, 2, 3, ..., width 6 | layered zipline program | 65536 | 329 | 1464 | stopped at 4004 (27% wrong) | stopped at 4574 (25% wrong) | 149 | 239 |
| mixed radix, irregular 2s and 3s, width 6 | layered zipline program | 65536 | 340 | 1493 | stopped at 5357 (24% wrong) | stopped at 3972 (27% wrong) | 797 | 242 |
| random bits | control | 4096 | 385 | 2008 | stopped at 2372 (49% wrong) | stopped at 2304 (50% wrong) | stopped at 2305 (50% wrong) | 2082 |

The sequences:

* **period 7** — `0110210` repeated.
* **Fibonacci** — the Sturmian word of slope `1/φ²`.
* **Thue-Morse**, **Rudin-Shapiro** — parity of the number of `1`, resp. of
  `11`, in the binary expansion of the position.
* **Cantor** — 1 iff the ternary expansion of the position contains a 1.
* **digit sum base 6, mod 2** — parity of the sum of the base-6 digits.
* **Example D.1** (Kosoy II) — `v_8[t]` is the binary digit of `t` 8 places
  above its lowest 1: an automaton with 20 states reading the digits from the
  least significant end computes it, while one reading from the other end
  needs `Ω(2⁸)` states. `u_8` is the same with the two ends exchanged.
* **random automaton** — 8 states, base 2, digits read least significant
  first, random transitions and outputs.
* **mixed radix** — a random layered zipline program with 6 vertices per
  layer: an automaton over the number system whose successive radices are
  2, 3, 2, 3, ... or an irregular sequence of 2s and 3s, with a different
  random transition table at every digit. Leading zeros leave the state
  unchanged, so the sequence does not degenerate on its prefixes.
* **random bits** — the control; 4 096 symbols are enough to see that no
  predictor does better than chance.

### Mixed radices: eight random programs of each kind

The two mixed-radix rows of the table above for the seeds 0 to 7 (seed 0 is
the one shown there): 6 vertices per layer, the first 65 536 symbols. The
radices are listed from the least significant digit.

| radices | seed | z | LZP | TP(6) | P³({2,3}) |
|---|--:|--:|--:|--:|--:|
| 2323232323232 | 0 | 329 | 1464 | 149 | 239 |
| 2323232323232 | 1 | 275 | 1209 | 152 | 233 |
| 2323232323232 | 2 | 283 | 1183 | 145 | 221 |
| 2323232323232 | 3 | 326 | 1518 | 150 | 225 |
| 2323232323232 | 4 | 304 | 1311 | 148 | 254 |
| 2323232323232 | 5 | 245 | 1079 | 152 | 211 |
| 2323232323232 | 6 | 285 | 1260 | 146 | 240 |
| 2323232323232 | 7 | 281 | 1272 | 136 | 232 |
| 3223222323233 | 0 | 340 | 1493 | 797 | 242 |
| 333223332323 | 1 | 245 | 1003 | 611 | 234 |
| 333322332322 | 2 | 244 | 1063 | 749 | 314 |
| 233223232333 | 3 | 188 | 734 | 121 | 234 |
| 233223322333 | 4 | 315 | 1401 | 144 | 264 |
| 23222233232232 | 5 | 235 | 922 | 944 | 261 |
| 32223322232223 | 6 | 353 | 1567 | 389 | 262 |
| 22332222222333 | 7 | 229 | 976 | 1071 | 245 |

P³ makes between 211 and 314 mistakes whatever the order of the radices. TP
in base 6 makes 136 to 152 when the radices alternate, so that every power
of 6 is a partial product of the radices. In the irregular programs it makes
121 and 144 where the powers of 6 up to 6⁵ still are partial products (seeds
3 and 4), and 389 to 1 071 elsewhere.

### TP on sequences that are automatic in its base

One run of `Tp::new(k)` per sequence; a row is its state after `n` symbols.

* **s** — number of states of the generating automaton (digits read least
  significant first): an upper bound on the right-to-left automaticity of
  every prefix.
* **bound** — `(M + 1) + M (3 k s log₂(k s) + s)` with `M = ⌈log_k n⌉`: the
  mistake bound of Kosoy II, Theorem 3.4, with the constants of its proof.
* **most states at a depth** — the largest number of states TP holds for one
  digit; at most `s` by Lemma A.8.
* **state (bits)** — size of TP's state under the encoding of Kosoy II,
  §A.3.4.
* **ns/symbol** — one prediction plus one update, averaged over the prefix.

| sequence | k | s | n | mistakes | bound | most states at a depth | state (bits) | ns/symbol |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 2 | 2 | 10^3 | 20 | 271 | 2 | 309 | 294 |
| Thue-Morse | 2 | 2 | 10^4 | 28 | 379 | 2 | 541 | 353 |
| Thue-Morse | 2 | 2 | 10^5 | 34 | 460 | 2 | 759 | 452 |
| Thue-Morse | 2 | 2 | 10^6 | 40 | 541 | 2 | 1011 | 513 |
| Thue-Morse | 2 | 2 | 10^7 | 48 | 649 | 2 | 1403 | 581 |
| Rudin-Shapiro | 2 | 4 | 10^3 | 37 | 771 | 4 | 563 | 376 |
| Rudin-Shapiro | 2 | 4 | 10^4 | 53 | 1079 | 4 | 981 | 432 |
| Rudin-Shapiro | 2 | 4 | 10^5 | 70 | 1310 | 4 | 1454 | 501 |
| Rudin-Shapiro | 2 | 4 | 10^6 | 87 | 1541 | 4 | 1955 | 615 |
| Rudin-Shapiro | 2 | 4 | 10^7 | 103 | 1849 | 4 | 2673 | 619 |
| paperfolding | 2 | 4 | 10^3 | 19 | 771 | 4 | 565 | 331 |
| paperfolding | 2 | 4 | 10^4 | 26 | 1079 | 4 | 983 | 376 |
| paperfolding | 2 | 4 | 10^5 | 33 | 1310 | 4 | 1456 | 445 |
| paperfolding | 2 | 4 | 10^6 | 39 | 1541 | 4 | 1957 | 532 |
| paperfolding | 2 | 4 | 10^7 | 46 | 1849 | 4 | 2675 | 617 |
| Cantor | 3 | 2 | 10^3 | 13 | 348 | 2 | 241 | 212 |
| Cantor | 3 | 2 | 10^4 | 17 | 447 | 2 | 383 | 233 |
| Cantor | 3 | 2 | 10^5 | 21 | 546 | 2 | 532 | 408 |
| Cantor | 3 | 2 | 10^6 | 25 | 645 | 2 | 705 | 353 |
| Cantor | 3 | 2 | 10^7 | 30 | 744 | 2 | 937 | 361 |
| digit sum base 10, mod 7 | 10 | 7 | 10^3 | 133 | 3886 | 7 | 739 | 301 |
| digit sum base 10, mod 7 | 10 | 7 | 10^4 | 195 | 5182 | 7 | 1150 | 213 |
| digit sum base 10, mod 7 | 10 | 7 | 10^5 | 257 | 6477 | 7 | 1579 | 216 |
| digit sum base 10, mod 7 | 10 | 7 | 10^6 | 319 | 7772 | 7 | 2050 | 229 |
| digit sum base 10, mod 7 | 10 | 7 | 10^7 | 381 | 9067 | 7 | 2617 | 271 |
| random automaton, 20 states | 2 | 20 | 10^3 | 103 | 6597 | 16 | 1379 | 525 |
| random automaton, 20 states | 2 | 20 | 10^4 | 199 | 9236 | 16 | 2955 | 471 |
| random automaton, 20 states | 2 | 20 | 10^5 | 303 | 11215 | 16 | 4731 | 498 |
| random automaton, 20 states | 2 | 20 | 10^6 | 404 | 13194 | 16 | 6799 | 572 |
| random automaton, 20 states | 2 | 20 | 10^7 | 493 | 15832 | 16 | 9587 | 665 |
| random automaton, 12 states | 3 | 12 | 10^3 | 125 | 4000 | 12 | 1168 | 504 |
| random automaton, 12 states | 3 | 12 | 10^4 | 209 | 5143 | 12 | 2129 | 360 |
| random automaton, 12 states | 3 | 12 | 10^5 | 281 | 6286 | 12 | 3012 | 411 |
| random automaton, 12 states | 3 | 12 | 10^6 | 371 | 7429 | 12 | 4229 | 441 |
| random automaton, 12 states | 3 | 12 | 10^7 | 436 | 8571 | 12 | 5512 | 480 |

### P³ on sequences of small layered zipline complexity

One run of `P3::new(R)` per sequence, from capacity 1; a row is its state
after `n` symbols.

* **s** — an upper bound on the layered zipline complexity over `R` of every
  prefix: the width of the generating program, or, for a `k`-automatic
  sequence, the number of states of the automaton times `k / 2` when `k` is a
  product of two or more arities (Kosoy III, Corollary 15) and times 1 when
  `k ∈ R` (Proposition 14).
* **bound** — the mistake bound of Lemma 57 for the observed number of
  restarts. Its constants are large: it exceeds `n` in most rows.
* **restarts**, **capacity** — P³ starts with room for one state per
  modulus. Tables that outgrow the capacity are deleted; when none is left the
  capacity is doubled and P³ restarts on the rest of the input. Lemma 44: the
  capacity stays below `4 (s + σ)`.
* **scales** — the number of moduli for which P³ currently holds a table.
* **most states at a scale** — the largest table so far.
* **ns/symbol** — one prediction plus one update, averaged over the prefix.
  The first rows include the calibration of the weights at every doubling of
  the time index.

| sequence | R | s | n | mistakes | bound | restarts | capacity | 4(s+σ) | scales | most states at a scale | ns/symbol |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | {2,3} | 2 | 10^3 | 46 | 108018 | 2 | 4 | 16 | 16 | 4 | 17031 |
| Thue-Morse | {2,3} | 2 | 10^4 | 60 | 190410 | 2 | 4 | 16 | 22 | 4 | 6733 |
| Thue-Morse | {2,3} | 2 | 10^5 | 74 | 278793 | 2 | 4 | 16 | 23 | 4 | 5732 |
| Thue-Morse | {2,3} | 2 | 10^6 | 86 | 383971 | 2 | 4 | 16 | 26 | 4 | 6799 |
| Cantor | {2,3} | 2 | 10^3 | 21 | 108018 | 2 | 4 | 16 | 25 | 4 | 28679 |
| Cantor | {2,3} | 2 | 10^4 | 31 | 190410 | 2 | 4 | 16 | 31 | 4 | 12108 |
| Cantor | {2,3} | 2 | 10^5 | 41 | 278793 | 2 | 4 | 16 | 37 | 4 | 11635 |
| Cantor | {2,3} | 2 | 10^6 | 56 | 383971 | 2 | 4 | 16 | 45 | 4 | 14000 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^3 | 32 | 108018 | 2 | 4 | 32 | 22 | 4 | 26521 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^4 | 43 | 190410 | 2 | 4 | 32 | 24 | 4 | 11865 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^5 | 52 | 278793 | 2 | 4 | 32 | 28 | 4 | 9472 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^6 | 60 | 383971 | 2 | 4 | 32 | 32 | 4 | 10525 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^3 | 63 | 508545 | 3 | 8 | 96 | 22 | 8 | 33404 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^4 | 82 | 882687 | 3 | 8 | 96 | 25 | 8 | 12309 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^5 | 100 | 1279141 | 3 | 8 | 96 | 28 | 8 | 10143 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^6 | 118 | 1748762 | 3 | 8 | 96 | 31 | 8 | 11174 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^3 | 89 | 293476 | 3 | 8 | 24 | 16 | 7 | 25258 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^4 | 117 | 517330 | 3 | 8 | 24 | 19 | 8 | 6858 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^5 | 158 | 757464 | 3 | 8 | 24 | 18 | 8 | 4777 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^6 | 192 | 1043226 | 3 | 8 | 24 | 24 | 8 | 5439 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^3 | 164 | 744488 | 4 | 16 | 40 | 22 | 16 | 42822 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^4 | 265 | 1312360 | 4 | 16 | 40 | 23 | 14 | 11960 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^5 | 349 | 1921531 | 4 | 16 | 40 | 22 | 16 | 9558 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^6 | 418 | 2646449 | 4 | 16 | 40 | 25 | 16 | 9497 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^3 | 136 | 786846 | 3 | 8 | 24 | 25 | 8 | 54063 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^4 | 190 | 1377639 | 3 | 8 | 24 | 30 | 8 | 13886 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^5 | 243 | 2008058 | 3 | 8 | 24 | 32 | 8 | 8947 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^6 | 296 | 2756786 | 3 | 8 | 24 | 37 | 8 | 9760 |

The Rudin-Shapiro sequence is predicted over {2, 3, 5}, two arities more
than it needs: 296 mistakes at 10⁶ symbols, against 87 for TP in base 2 in the
previous table.
