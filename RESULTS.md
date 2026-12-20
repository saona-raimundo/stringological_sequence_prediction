# Results on noiseless sequences

Everything below was produced on one core of a cloud VM (rustc 1.97, release
profile) by running each predictor online from an empty state: guess the next
symbol, see it, update. What a few wrong symbols do to these results, and
the predictor that is made for them, is in [NOISE.md](NOISE.md).

1. [Lempel-Ziv prediction: LZP and LZM](#lempel-ziv-prediction-lzp-and-lzm)
2. [Prediction from the digits of the position, and the vote: TP, P³ and WM](#prediction-from-the-digits-of-the-position-and-the-vote-tp-p-and-wm)
   (with [linear recurrences and Berlekamp-Massey](#linear-recurrences-and-the-vote-with-berlekamp-massey) at the end)
3. [Copies along arithmetic progressions: ACP](#copies-along-arithmetic-progressions-acp) (made on another machine, as said there)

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

## Prediction from the digits of the position, and the vote: TP, P³ and WM

Output of

```text
cargo run --release --bin digits_report
```

5 min 36 s for the first five tables, and a minute and a half for the sixth,
on linear recurrences, which was added with Berlekamp-Massey (`--table 6`
prints it alone). The program asserts every bound it prints.

### Which predictor handles what

Mistakes on the first `n` symbols; `z` is the number of LZ77 phrases. TP(k) is
Tabular Plurality in base `k`; P³ is run over the arities {2, 3}; the vote is
the weighted majority vote over LZP and P³, with `β = 1/2`.

`stopped at t (p% wrong)`: after `t` symbols TP held more than 200 states for
one digit, which proves that no automaton with 200 states computes that prefix
in that base (Kosoy II, Lemma A.8: the states are pairwise distinguishable
residues); until then it had mispredicted `p`% of the symbols.

| sequence | structure | n | z | LZP | TP(2) | TP(3) | TP(6) | P³({2,3}) | vote |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | periodic | 65536 | 7 | 8 | 143 | 171 | 249 | 86 | 9 |
| Fibonacci | Sturmian | 65536 | 23 | 113 | stopped at 57978 (2% wrong) | stopped at 34901 (4% wrong) | 1589 | 1688 | 113 |
| Thue-Morse | 2-automatic | 65536 | 32 | 149 | 32 | stopped at 2540 (45% wrong) | stopped at 64769 (6% wrong) | 70 | 72 |
| Rudin-Shapiro | 2-automatic | 65536 | 54 | 255 | 67 | stopped at 2367 (49% wrong) | stopped at 11233 (25% wrong) | 164 | 167 |
| Cantor | 3-automatic | 65536 | 21 | 21 | stopped at 44245 (2% wrong) | 21 | 98 | 41 | 23 |
| digit sum base 6, mod 2 | 6-automatic | 65536 | 19 | 50 | stopped at 2793 (45% wrong) | stopped at 7147 (22% wrong) | 46 | 50 | 51 |
| Example D.1, v_8 | small automaton, digits read right to left | 65536 | 484 | 2079 | 84 | stopped at 5134 (20% wrong) | stopped at 39427 (6% wrong) | 348 | 348 |
| Example D.1, u_8 | small automaton, digits read left to right | 65536 | 17 | 25 | stopped at 32969 (2% wrong) | stopped at 8807 (12% wrong) | stopped at 32965 (8% wrong) | 230 | 25 |
| random automaton, base 2, 8 states | automaton, digits read right to left | 65536 | 214 | 888 | 109 | stopped at 3627 (31% wrong) | stopped at 20577 (13% wrong) | 291 | 297 |
| mixed radix 2, 3, 2, 3, ..., width 6 | layered zipline program | 65536 | 329 | 1464 | stopped at 4004 (27% wrong) | stopped at 4574 (25% wrong) | 149 | 239 | 245 |
| mixed radix, irregular 2s and 3s, width 6 | layered zipline program | 65536 | 340 | 1493 | stopped at 5357 (24% wrong) | stopped at 3972 (27% wrong) | 797 | 242 | 243 |
| random bits | control | 4096 | 385 | 2008 | stopped at 2372 (49% wrong) | stopped at 2304 (50% wrong) | stopped at 2305 (50% wrong) | 2082 | 2013 |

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

| radices | seed | z | LZP | TP(6) | P³({2,3}) | vote |
|---|--:|--:|--:|--:|--:|--:|
| 2323232323232 | 0 | 329 | 1464 | 149 | 239 | 245 |
| 2323232323232 | 1 | 275 | 1209 | 152 | 233 | 237 |
| 2323232323232 | 2 | 283 | 1183 | 145 | 221 | 222 |
| 2323232323232 | 3 | 326 | 1518 | 150 | 225 | 227 |
| 2323232323232 | 4 | 304 | 1311 | 148 | 254 | 255 |
| 2323232323232 | 5 | 245 | 1079 | 152 | 211 | 213 |
| 2323232323232 | 6 | 285 | 1260 | 146 | 240 | 240 |
| 2323232323232 | 7 | 281 | 1272 | 136 | 232 | 233 |
| 3223222323233 | 0 | 340 | 1493 | 797 | 242 | 243 |
| 333223332323 | 1 | 245 | 1003 | 611 | 234 | 236 |
| 333322332322 | 2 | 244 | 1063 | 749 | 314 | 315 |
| 233223232333 | 3 | 188 | 734 | 121 | 234 | 235 |
| 233223322333 | 4 | 315 | 1401 | 144 | 264 | 265 |
| 23222233232232 | 5 | 235 | 922 | 944 | 261 | 262 |
| 32223322232223 | 6 | 353 | 1567 | 389 | 262 | 272 |
| 22332222222333 | 7 | 229 | 976 | 1071 | 245 | 246 |

P³ makes between 211 and 314 mistakes whatever the order of the radices. TP
in base 6 makes 136 to 152 when the radices alternate, so that every power
of 6 is a partial product of the radices. In the irregular programs it makes
121 and 144 where the powers of 6 up to 6⁵ still are partial products (seeds
3 and 4), and 389 to 1 071 elsewhere. The vote over LZP and P³ follows P³,
at most 10 mistakes behind it.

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
| Thue-Morse | 2 | 2 | 10^3 | 20 | 271 | 2 | 309 | 321 |
| Thue-Morse | 2 | 2 | 10^4 | 28 | 379 | 2 | 541 | 355 |
| Thue-Morse | 2 | 2 | 10^5 | 34 | 460 | 2 | 759 | 541 |
| Thue-Morse | 2 | 2 | 10^6 | 40 | 541 | 2 | 1011 | 524 |
| Thue-Morse | 2 | 2 | 10^7 | 48 | 649 | 2 | 1403 | 599 |
| Rudin-Shapiro | 2 | 4 | 10^3 | 37 | 771 | 4 | 563 | 335 |
| Rudin-Shapiro | 2 | 4 | 10^4 | 53 | 1079 | 4 | 981 | 369 |
| Rudin-Shapiro | 2 | 4 | 10^5 | 70 | 1310 | 4 | 1454 | 467 |
| Rudin-Shapiro | 2 | 4 | 10^6 | 87 | 1541 | 4 | 1955 | 548 |
| Rudin-Shapiro | 2 | 4 | 10^7 | 103 | 1849 | 4 | 2673 | 641 |
| paperfolding | 2 | 4 | 10^3 | 19 | 771 | 4 | 565 | 438 |
| paperfolding | 2 | 4 | 10^4 | 26 | 1079 | 4 | 983 | 484 |
| paperfolding | 2 | 4 | 10^5 | 33 | 1310 | 4 | 1456 | 459 |
| paperfolding | 2 | 4 | 10^6 | 39 | 1541 | 4 | 1957 | 539 |
| paperfolding | 2 | 4 | 10^7 | 46 | 1849 | 4 | 2675 | 650 |
| Cantor | 3 | 2 | 10^3 | 13 | 348 | 2 | 241 | 214 |
| Cantor | 3 | 2 | 10^4 | 17 | 447 | 2 | 383 | 246 |
| Cantor | 3 | 2 | 10^5 | 21 | 546 | 2 | 532 | 312 |
| Cantor | 3 | 2 | 10^6 | 25 | 645 | 2 | 705 | 354 |
| Cantor | 3 | 2 | 10^7 | 30 | 744 | 2 | 937 | 408 |
| digit sum base 10, mod 7 | 10 | 7 | 10^3 | 133 | 3886 | 7 | 739 | 285 |
| digit sum base 10, mod 7 | 10 | 7 | 10^4 | 195 | 5182 | 7 | 1150 | 212 |
| digit sum base 10, mod 7 | 10 | 7 | 10^5 | 257 | 6477 | 7 | 1579 | 215 |
| digit sum base 10, mod 7 | 10 | 7 | 10^6 | 319 | 7772 | 7 | 2050 | 253 |
| digit sum base 10, mod 7 | 10 | 7 | 10^7 | 381 | 9067 | 7 | 2617 | 289 |
| random automaton, 20 states | 2 | 20 | 10^3 | 103 | 6597 | 16 | 1379 | 529 |
| random automaton, 20 states | 2 | 20 | 10^4 | 199 | 9236 | 16 | 2955 | 474 |
| random automaton, 20 states | 2 | 20 | 10^5 | 303 | 11215 | 16 | 4731 | 507 |
| random automaton, 20 states | 2 | 20 | 10^6 | 404 | 13194 | 16 | 6799 | 624 |
| random automaton, 20 states | 2 | 20 | 10^7 | 493 | 15832 | 16 | 9587 | 693 |
| random automaton, 12 states | 3 | 12 | 10^3 | 125 | 4000 | 12 | 1168 | 461 |
| random automaton, 12 states | 3 | 12 | 10^4 | 209 | 5143 | 12 | 2129 | 357 |
| random automaton, 12 states | 3 | 12 | 10^5 | 281 | 6286 | 12 | 3012 | 361 |
| random automaton, 12 states | 3 | 12 | 10^6 | 371 | 7429 | 12 | 4229 | 417 |
| random automaton, 12 states | 3 | 12 | 10^7 | 436 | 8571 | 12 | 5512 | 481 |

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
| Thue-Morse | {2,3} | 2 | 10^3 | 46 | 108018 | 2 | 4 | 16 | 16 | 4 | 17159 |
| Thue-Morse | {2,3} | 2 | 10^4 | 60 | 190410 | 2 | 4 | 16 | 22 | 4 | 6976 |
| Thue-Morse | {2,3} | 2 | 10^5 | 74 | 278793 | 2 | 4 | 16 | 23 | 4 | 6717 |
| Thue-Morse | {2,3} | 2 | 10^6 | 86 | 383971 | 2 | 4 | 16 | 26 | 4 | 7209 |
| Cantor | {2,3} | 2 | 10^3 | 21 | 108018 | 2 | 4 | 16 | 25 | 4 | 22790 |
| Cantor | {2,3} | 2 | 10^4 | 31 | 190410 | 2 | 4 | 16 | 31 | 4 | 11688 |
| Cantor | {2,3} | 2 | 10^5 | 41 | 278793 | 2 | 4 | 16 | 37 | 4 | 12336 |
| Cantor | {2,3} | 2 | 10^6 | 56 | 383971 | 2 | 4 | 16 | 45 | 4 | 14999 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^3 | 32 | 108018 | 2 | 4 | 32 | 22 | 4 | 22043 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^4 | 43 | 190410 | 2 | 4 | 32 | 24 | 4 | 12157 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^5 | 52 | 278793 | 2 | 4 | 32 | 28 | 4 | 10883 |
| digit sum base 6, mod 2 | {2,3} | 6 | 10^6 | 60 | 383971 | 2 | 4 | 32 | 32 | 4 | 11225 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^3 | 63 | 508545 | 3 | 8 | 96 | 22 | 8 | 37608 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^4 | 82 | 882687 | 3 | 8 | 96 | 25 | 8 | 13790 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^5 | 100 | 1279141 | 3 | 8 | 96 | 28 | 8 | 10468 |
| digit sum base 10, mod 4 | {2,5} | 20 | 10^6 | 118 | 1748762 | 3 | 8 | 96 | 31 | 8 | 11722 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^3 | 89 | 293476 | 3 | 8 | 24 | 16 | 7 | 33489 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^4 | 117 | 517330 | 3 | 8 | 24 | 19 | 8 | 9729 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^5 | 158 | 757464 | 3 | 8 | 24 | 18 | 8 | 5669 |
| mixed radix, irregular 2s and 3s, width 4 | {2,3} | 4 | 10^6 | 192 | 1043226 | 3 | 8 | 24 | 24 | 8 | 5698 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^3 | 164 | 744488 | 4 | 16 | 40 | 22 | 16 | 42854 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^4 | 265 | 1312360 | 4 | 16 | 40 | 23 | 14 | 12038 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^5 | 349 | 1921531 | 4 | 16 | 40 | 22 | 16 | 8790 |
| mixed radix, irregular 2s and 3s, width 8 | {2,3} | 8 | 10^6 | 418 | 2646449 | 4 | 16 | 40 | 25 | 16 | 9785 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^3 | 136 | 786846 | 3 | 8 | 24 | 25 | 8 | 60067 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^4 | 190 | 1377639 | 3 | 8 | 24 | 30 | 8 | 17031 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^5 | 243 | 2008058 | 3 | 8 | 24 | 32 | 8 | 10869 |
| Rudin-Shapiro | {2,3,5} | 4 | 10^6 | 296 | 2756786 | 3 | 8 | 24 | 37 | 8 | 10042 |

The Rudin-Shapiro sequence is predicted over {2, 3, 5}, two arities more
than it needs: 296 mistakes at 10⁶ symbols, against 87 for TP in base 2 in the
previous table.

### The vote over LZP and P³

One run of `WeightedMajority::new().with(RlbwtLzp::new()).with(P3::new(&[2, 3]))`
per sequence; a row is its state after `n` symbols.

* **LZP**, **P³({2,3})** — the mistakes of the two experts. Inside the vote
  they predict exactly as they do alone.
* **vote** — the mistakes of the vote, and **vote - min** its distance to the
  better expert.
* **bound** — `2 min + 1`, the guarantee of a vote between two experts.
* **ns/symbol** — the vote and its two experts, averaged over the prefix.

| sequence | n | LZP | P³({2,3}) | vote | vote - min | bound 2 min + 1 | ns/symbol |
|---|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 10^3 | 8 | 70 | 9 | 1 | 17 | 43725 |
| period 7 | 10^4 | 8 | 79 | 9 | 1 | 17 | 35204 |
| period 7 | 10^5 | 8 | 87 | 9 | 1 | 17 | 53092 |
| period 7 | 10^6 | 8 | 88 | 9 | 1 | 17 | 71435 |
| Fibonacci | 10^3 | 42 | 120 | 42 | 0 | 85 | 47268 |
| Fibonacci | 10^4 | 75 | 439 | 75 | 0 | 151 | 54622 |
| Fibonacci | 10^5 | 124 | 2130 | 124 | 0 | 249 | 443798 |
| Thue-Morse | 10^3 | 62 | 46 | 48 | 2 | 93 | 25200 |
| Thue-Morse | 10^4 | 102 | 60 | 62 | 2 | 121 | 9727 |
| Thue-Morse | 10^5 | 159 | 74 | 76 | 2 | 149 | 7595 |
| Thue-Morse | 10^6 | 227 | 86 | 88 | 2 | 173 | 8429 |
| Rudin-Shapiro | 10^3 | 87 | 98 | 87 | 0 | 175 | 26445 |
| Rudin-Shapiro | 10^4 | 161 | 135 | 138 | 3 | 271 | 8842 |
| Rudin-Shapiro | 10^5 | 269 | 173 | 176 | 3 | 347 | 8673 |
| Rudin-Shapiro | 10^6 | 427 | 208 | 211 | 3 | 417 | 9236 |
| Example D.1, v_10 | 10^3 | 1 | 1 | 1 | 0 | 3 | 30007 |
| Example D.1, v_10 | 10^4 | 49 | 93 | 49 | 0 | 99 | 32117 |
| Example D.1, v_10 | 10^5 | 765 | 335 | 335 | 0 | 671 | 14186 |
| Example D.1, v_10 | 10^6 | 9786 | 827 | 827 | 0 | 1655 | 14606 |
| random automaton, base 2, 8 states | 10^3 | 195 | 168 | 174 | 6 | 337 | 39339 |
| random automaton, base 2, 8 states | 10^4 | 475 | 243 | 249 | 6 | 487 | 12903 |
| random automaton, base 2, 8 states | 10^5 | 967 | 317 | 323 | 6 | 635 | 10112 |
| random automaton, base 2, 8 states | 10^6 | 1501 | 379 | 385 | 6 | 759 | 10426 |
| mixed radix, irregular 2s and 3s, width 6 | 10^3 | 190 | 105 | 108 | 3 | 211 | 51351 |
| mixed radix, irregular 2s and 3s, width 6 | 10^4 | 622 | 171 | 174 | 3 | 343 | 20199 |
| mixed radix, irregular 2s and 3s, width 6 | 10^5 | 1406 | 236 | 239 | 3 | 473 | 14027 |
| mixed radix, irregular 2s and 3s, width 6 | 10^6 | 2449 | 300 | 303 | 3 | 601 | 15369 |

The Fibonacci row stops at 10⁵ symbols: P³ cannot predict that word, its
capacity keeps doubling, and by then it takes about a millisecond per symbol
(444 µs on average over the whole prefix). The vote pays for every expert,
also for the one it does not follow.

The mixed-radix program of this table is drawn for 10⁶ symbols; it is not
the program of the first table, which is drawn for 65 536.

### Linear recurrences, and the vote with Berlekamp-Massey

`L` is the linear complexity of the prefix over the field of `p` elements and `2 L` the bound of Berlekamp-Massey (BM). The vote of three is over LZP, P³({2,3}) and BM with a register of at most 1 024 cells; its bound is `2.41 (min + log₂ 3)`. On the three rows with large alphabets P³ is left out and the votes are LZP alone and LZP with BM (bound `2 min + 1`). The outputs of registers and the two rows over the field of 65 521 elements are cut at 4 096 symbols: P³ takes half a millisecond per symbol on the former, and so does LZP on the latter, where every symbol is new to it. The time is for the vote with BM, experts included.

* **LZP**, **P³({2,3})**, **BM** — the mistakes of the experts inside the
  vote of three. BM reads the symbols in the field of `p` elements.
* **L**, **2 L** — the linear complexity of the prefix and the bound of BM,
  which holds when a register of length `L` fits under the cap.
* **vote without BM**, **vote with BM** — the mistakes of the vote over LZP
  and P³, and of the vote over LZP, P³ and BM.
* **its bound** — what the vote with BM is guaranteed, from the mistakes of
  its best expert.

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

Berlekamp-Massey alone takes 10 to 20 ns per symbol on the sequences that it
predicts. On the last three it does not, its register grows to the cap, and
a symbol costs 1.2 µs; without the cap the register would hold half of the
sequence (the column `L`), at 40 µs per symbol over the 65 536 symbols of
Thue-Morse.

## Copies along arithmetic progressions: ACP

Output of

```text
cargo run --release --bin acp_report -- --max-exp 8
```

table by table, with rustc 1.98 on a machine with an AMD Ryzen 7 7840HS
processor (8 cores), and no other experiment beside it. Mistakes do not depend
on the machine; the times are of one run at a time, except in the table on
LZ-ACP at scale, where four ran side by side. Table 3 goes to 10⁶ symbols. The tables
with noise are in [NOISE.md](NOISE.md) §3.8.

### The kinds of sequences

Mistakes on the first 2^16 symbols (fewer for the random bits). P³ has the arities of the third column: 2 and 3 for the first twelve and the last two, and for the others the prime factors of the number of columns, and 2. The time is that of ACP alone, one run at a time, and the last column the pairs that it did not drop.

| sequence | n | arities of P³ | z | LZP | P³ | LZ-ACP | LZ-ACP, doubling starts | **ACP** | vote of LZP and P³ | vote of ACP and P³ | ACP, µs/symbol | pairs left |
|---|--:|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 65536 | 2, 3 | 7 | 8 | 86 | 8 | 8 | 9 | 9 | 9 | 1.5 | 323 |
| Fibonacci | 65536 | 2, 3 | 23 | 113 | 1688 | 40 | 39 | 59 | 113 | 59 | 4.6 | 323 |
| Thue-Morse | 65536 | 2, 3 | 32 | 149 | 70 | 71 | 71 | 7 | 72 | 9 | 1.2 | 323 |
| Rudin-Shapiro | 65536 | 2, 3 | 54 | 255 | 164 | 223 | 141 | 16 | 167 | 16 | 1.3 | 323 |
| Cantor | 65536 | 2, 3 | 21 | 21 | 41 | 23 | 33 | 7 | 23 | 8 | 1.2 | 323 |
| digit sum base 6, mod 2 | 65536 | 2, 3 | 19 | 50 | 50 | 41 | 40 | 14 | 51 | 14 | 1.1 | 323 |
| Example D.1, v_8 | 65536 | 2, 3 | 484 | 2079 | 348 | 1835 | 1754 | 27 | 348 | 27 | 3.4 | 323 |
| Example D.1, u_8 | 65536 | 2, 3 | 17 | 25 | 230 | 26 | 36 | 11 | 25 | 11 | 1.6 | 323 |
| random automaton, base 2, 8 states | 65536 | 2, 3 | 214 | 888 | 291 | 844 | 809 | 142 | 297 | 146 | 2.2 | 323 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 65536 | 2, 3 | 329 | 1464 | 239 | 1395 | 1349 | 259 | 245 | 247 | 7.7 | 323 |
| mixed radix, irregular 2s and 3s, width 6 | 65536 | 2, 3 | 340 | 1493 | 242 | 1383 | 1329 | 243 | 243 | 244 | 6.5 | 323 |
| random bits | 4096 | 2, 3 | 385 | 2008 | 2082 | 2011 | 2026 | 2041 | 2013 | 2048 | 241.1 | 211 |
| Thue-Morse and Fibonacci, interleaved | 65536 | 2 | 460 | 2733 | 2087 | 1830 | 1414 | 65 | 2090 | 67 | 2.9 | 323 |
| Thue-Morse, Rudin-Shapiro and paperfolding, interleaved | 65536 | 2, 3 | 121 | 630 | 340 | 479 | 428 | 61 | 345 | 66 | 1.6 | 323 |
| periods 3, 5, 7, 11, 13, interleaved | 65536 | 2, 5 | 2865 | 18197 | 1085 | 14645 | 14237 | 52 | 1091 | 53 | 1.3 | 323 |
| 100 random bits, then Thue-Morse | 65536 | 2 | 48 | 199 | 142 | 116 | 118 | 67 | 147 | 67 | 2.3 | 323 |
| 100 random bits, then Rudin-Shapiro | 65536 | 2 | 71 | 329 | 193 | 280 | 190 | 80 | 195 | 80 | 2.3 | 323 |
| Thue-Morse with 8 insertions | 65536 | 2 | 39 | 199 | 577 | 124 | 123 | 76 | 203 | 78 | 9.2 | 323 |
| Rudin-Shapiro with 8 insertions | 65536 | 2 | 60 | 279 | 1029 | 239 | 180 | 74 | 286 | 76 | 6.4 | 323 |
| Thue-Morse, Rudin-Shapiro, Fibonacci, paperfolding, a quarter each | 65536 | 2 | 112 | 604 | 1584 | 484 | 330 | 122 | 608 | 124 | 8.7 | 323 |
| a counter in records of 12 bits | 65536 | 2, 3 | 3625 | 24820 | 505 | 17477 | 13508 | 89 | 506 | 90 | 3.2 | 323 |
| a counter in records of 16 bits | 65536 | 2 | 4447 | 30325 | 275 | 28785 | 27625 | 104 | 276 | 106 | 6.8 | 323 |
| a counter in records of 40 bits | 65536 | 2, 5 | 1967 | 11441 | 539 | 12165 | 12205 | 82 | 544 | 83 | 4.6 | 323 |
| binary Champernowne | 65536 | 2 | 4329 | 30905 | 17457 | 26625 | 25200 | 807 | 17458 | 812 | 26.4 | 188 |
| Tribonacci | 65536 | 2, 3 | 20 | 53 | 8138 | 54 | 29 | 81 | 53 | 81 | 2.7 | 323 |
| quadratic growth, a b bc bcc ... | 65536 | 2, 3 | 364 | 1080 | 399 | 1080 | 723 | 163 | 403 | 165 | 21.1 | 323 |

Most of these sequences were on the list on which the step pairs of ACP were
chosen. The table shows what each kind of step is for; how far the choice
reaches is in the next one.

* **On the first twelve ACP makes fewer mistakes than both LZP and P³ on eight
  of the eleven that are not random**: 7 on Thue-Morse and 16 on
  Rudin-Shapiro, where the better of the two makes 70 and 164, and 27 on `v_8`,
  where it makes 348. On the period of 7 and the irregular mixed-radix sequence
  it makes one more, and 20 more on the alternating one.
* **On records it is far ahead**: 89, 104 and 82 mistakes on counters in
  records of 12, 16 and 40 bits, where P³, told arities that fit each width,
  makes 505, 275 and 539, and LZP 24 820, 30 325 and 11 441. The pair `(d, d)`
  for the width `d` of the records would be enough: alone it makes 63, 57 and
  53 (`records` in `experiments/arithmetic-copying/`, a probe outside this
  repository). A width of 40 is not among the steps: there `(8, 8)` alone makes
  118, and all the pairs together 82.
* **So it is on interleaved sequences and the Champernowne word**, whose
  records grow: 65, 61 and 52 mistakes on the three interleavings, where P³
  makes 2 087, 340 and 1 085, and 807 on the Champernowne word, where P³ makes
  17 457 and LZP 30 905.
* **Sequences that start late or are broken and joined**: 100 random bits
  and then Thue-Morse or Rudin-Shapiro cost it 67 and 80 mistakes, about 50 of
  them on the bits themselves, where P³, told base 2, makes 142 and 193. Eight
  inserted symbols cost 76 and 74, where LZP makes 199 and 279 and P³ 577 and
  1 029. A quarter each of Thue-Morse, Rudin-Shapiro, the Fibonacci word and the
  paperfolding sequence cost 122, where LZP makes 604 and P³ 1 584.
* **It is behind where its extra steps have nothing to say**: 81 mistakes on
  the Tribonacci word, where LZP makes 53. On the Fibonacci word it is ahead of
  LZP, 59 against 113, but LZ-ACP alone makes 40.
* **The vote of ACP and P³ is within 8 mistakes of the better of the two on every
  row.** LZP is better than both on two rows only: by one mistake on the period
  of 7, and by 28 on the Tribonacci word.
* **Time**: 1.1 to 9.2 µs for a symbol, but 21 µs on the quadratic-growth word,
  26 µs on the Champernowne word, where it drops 135 of its pairs, and 241 µs on
  the 4 096 random bits, where it drops 112.

### Random members of classes

Least, mean and largest number of mistakes on the first 2^16 symbols over eight random members of each class. None of them was looked at before the step pairs of ACP were chosen. TP is told the base and P³ the arities, for interleaved automata those of their number and 2; a dash where it does not apply. ACP is told nothing. Its steps above 32 are powers of the bases up to 16 and products of 2 and 3: base 17 and the radices 3, 5 and 7 would need others.

| class | LZP | TP, told the base | P³, told the arities | LZ-ACP | **ACP** |
|---|--:|--:|--:|--:|--:|
| automaton, base 2, 6 states | 44, 382, 795 | 16, 66, 113 | - | 45, 374, 737 | 9, 45, 95 |
| automaton, base 2, 12 states | 475, 1581, 3255 | 75, 135, 195 | - | 456, 1455, 2907 | 50, 143, 371 |
| automaton, base 3, 6 states | 498, 704, 1401 | 73, 91, 119 | - | 465, 663, 1229 | 30, 97, 197 |
| automaton, base 5, 6 states | 586, 1410, 2010 | 98, 120, 156 | - | 583, 1296, 1794 | 158, 217, 296 |
| automaton, base 6, 6 states | 818, 1456, 2469 | 90, 129, 169 | - | 800, 1325, 2105 | 97, 187, 256 |
| automaton, base 7, 6 states | 941, 1784, 2343 | 102, 154, 168 | - | 840, 1639, 2223 | 126, 262, 371 |
| automaton, base 10, 6 states | 798, 2079, 2701 | 110, 170, 202 | - | 757, 1859, 2507 | 179, 337, 437 |
| automaton, base 12, 6 states | 1652, 2605, 3147 | 150, 205, 238 | - | 1479, 2321, 2859 | 195, 321, 436 |
| automaton, base 16, 6 states | 2168, 3200, 4224 | 171, 231, 284 | - | 1903, 2765, 3675 | 272, 447, 661 |
| automaton, base 17, 6 states | 2229, 3126, 3637 | 218, 241, 268 | - | 1946, 2742, 3274 | 1653, 2131, 2552 |
| 3 automata, base 2, 4 states, interleaved | 575, 1151, 1956 | - | 261, 377, 657 | 565, 1067, 1798 | 62, 98, 134 |
| 6 automata, base 2, 4 states, interleaved | 2298, 5343, 11253 | - | 499, 768, 1387 | 2004, 4462, 9659 | 108, 244, 402 |
| 12 automata, base 2, 4 states, interleaved | 7488, 12479, 18283 | - | 1197, 1309, 1449 | 5809, 10099, 14677 | 486, 591, 679 |
| 24 automata, base 2, 4 states, interleaved | 15082, 20193, 23443 | - | 2468, 2731, 3089 | 11994, 17118, 20579 | 1084, 1342, 1486 |
| 40 automata, base 2, 4 states, interleaved | 18311, 22153, 24257 | - | 5398, 5755, 6175 | 14626, 18861, 21021 | 4549, 5530, 6431 |
| mixed radix 2 and 3, alternating, width 6 | 765, 1227, 1756 | - | 196, 231, 257 | 735, 1141, 1725 | 193, 237, 261 |
| mixed radix 2 and 3, irregular, width 6 | 1095, 1284, 1561 | - | 203, 257, 289 | 1040, 1187, 1407 | 218, 243, 258 |
| mixed radix 3 and 5, alternating, width 6 | 1352, 1582, 1840 | - | 277, 297, 328 | 1214, 1464, 1686 | 505, 560, 612 |
| mixed radix 5 and 7, irregular, width 6 | 1655, 2131, 2452 | - | 329, 375, 405 | 1549, 1965, 2227 | 374, 1778, 2668 |
| Sturmian, random slope | 29, 38, 41 | - | - | 27, 32, 35 | 35, 40, 43 |

* **In bases 2 and 3, and on programs of twos and threes, ACP is level with the
  predictor that is made for the class and told its parameter**: on average it
  makes 0.7 to 1.1 times the mistakes of TP or P³.
* **In bases 5 to 16 it makes 1.4 to 2.0 times the mistakes of TP**, and 6 to 8
  times fewer than LZP.
* **Interleaved automata are where it gains most.** For 3 to 24 automata it makes
  2.0 to 3.8 times fewer mistakes than P³, told 2 and 3, and 12 to 22 times
  fewer than LZP. For 40, whose steps, multiples of 40, are not among its pairs,
  it is level with P³ told 2 and 5, and makes 4 times fewer than LZP.
* **Outside its steps it falls back towards LZ-ACP**: base 17, and the radices 5
  and 7.

### ACP on automatic sequences

`s` is the number of elements of the `k`-kernel. The bounds are those of Theorem 1 of `src/acp/mod.rs` at the last length: from the kernel (Proposition 2) and from the LZ77 phrases. `sets` is the number of sets of sources, over the 323 pairs, at the end.

| sequence | k | s | mistakes at 10³ | mistakes at 10⁴ | mistakes at 10⁵ | mistakes at 10⁶ | bound from the kernel | from LZ77 | sets | memory | µs/symbol |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| Thue-Morse | 2 | 2 | 7 | 7 | 7 | 7 | 111 | 1515 | 27 | 10.8 MB | 1.3 |
| Rudin-Shapiro | 2 | 4 | 16 | 16 | 16 | 16 | 189 | 2769 | 25 | 10.8 MB | 1.3 |
| period-doubling | 2 | 4 | 8 | 8 | 8 | 8 | 189 | 1474 | 23 | 12.9 MB | 1.4 |
| paperfolding | 2 | 4 | 7 | 7 | 7 | 7 | 189 | 2139 | 26 | 10.8 MB | 1.4 |
| Cantor | 3 | 2 | 7 | 7 | 7 | 7 | 189 | 941 | 13 | 10.7 MB | 1.2 |
| digit sum base 3, mod 5 | 3 | 5 | 26 | 26 | 26 | 26 | 429 | 2604 | 11 | 12.2 MB | 1.1 |
| digit sum base 6, mod 2 | 6 | 2 | 14 | 14 | 14 | 14 | 429 | 860 | 6 | 10.8 MB | 1.1 |
| digit sum base 10, mod 7 | 10 | 7 | 27 | 32 | 37 | 42 | 2665 | 2690 | 14 | 16.5 MB | 1.4 |

The last columns are for 10⁶ symbols.

* **Seven of the eight are learned for good within the first 10³ symbols**:
  7 to 26 mistakes there and none after them, up to 10⁶ symbols. On the digit
  sum in base 10 modulo 7 every further decade costs five more.
* **ACP is not told the base.** TP, which is, makes 40 mistakes on 10⁶ symbols
  of Thue-Morse where ACP makes 7, 87 on Rudin-Shapiro where ACP makes 16, and
  319 on the last sequence where ACP makes 42. These sequences have small
  kernels. On random automata in bases 5 to 16 TP is ahead, as the table
  before this one shows.
* **The bounds hold with room**, as asserted: the mistakes are between 1.6% and
  8.5% of the bound from the kernel, which is up to 15 times smaller than the
  one from the phrases.
* **The state is the history**: 10.7 to 16.5 MB for 10⁶ symbols, where TP
  keeps a few kilobits. The sets of sources are few, 6 to 27.

### LZ-ACP at scale

LZ-ACP is ACP for the pair (1, 1) alone, on the run-length BWT; its bound is that of Theorem 1 for the LZ77 phrases. `contexts` is the length of its chain of intervals at the end.

| sequence | n | z | LZP | LZ-ACP | its bound | doubling starts | contexts | BWT runs | ns/symbol: LZP | LZ-ACP | doubling starts |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 10⁴ | 7 | 8 | 8 | 128 | 8 | 1 | 7 | 263 | 257 | 1293 |
| period 7 | 10⁶ | 7 | 8 | 8 | 171 | 8 | 1 | 7 | 293 | 276 | 2179 |
| period 7 | 10⁸ | 7 | 8 | 8 | 212 | 8 | 1 | 7 | 289 | 279 | 3012 |
| Thue-Morse | 10⁴ | 26 | 102 | 57 | 588 | 57 | 2 | 35 | 396 | 507 | 830 |
| Thue-Morse | 10⁶ | 40 | 227 | 91 | 1217 | 91 | 2 | 57 | 427 | 580 | 927 |
| Thue-Morse | 10⁸ | 53 | 388 | 123 | 2005 | 123 | 2 | 75 | 426 | 588 | 927 |
| period-doubling | 10⁴ | 26 | 135 | 60 | 588 | 25 | 2 | 23 | 348 | 416 | 561 |
| period-doubling | 10⁶ | 39 | 317 | 118 | 1184 | 38 | 1 | 37 | 399 | 503 | 694 |
| period-doubling | 10⁸ | 52 | 561 | 206 | 1965 | 51 | 2 | 51 | 419 | 556 | 737 |
| Rudin-Shapiro | 10⁴ | 43 | 161 | 147 | 1020 | 100 | 2 | 59 | 433 | 466 | 815 |
| Rudin-Shapiro | 10⁶ | 70 | 427 | 355 | 2211 | 211 | 3 | 99 | 452 | 509 | 831 |
| Rudin-Shapiro | 10⁸ | 95 | 778 | 616 | 3707 | 347 | 1 | 137 | 460 | 512 | 844 |
| paperfolding | 10⁴ | 34 | 129 | 107 | 790 | 76 | 1 | 48 | 434 | 498 | 754 |
| paperfolding | 10⁶ | 55 | 283 | 240 | 1711 | 181 | 1 | 76 | 443 | 529 | 781 |
| paperfolding | 10⁸ | 74 | 458 | 398 | 2851 | 311 | 2 | 100 | 454 | 535 | 784 |
| Cantor | 10⁴ | 18 | 18 | 20 | 366 | 27 | 1 | 32 | 369 | 345 | 1181 |
| Cantor | 10⁶ | 26 | 26 | 28 | 763 | 40 | 1 | 48 | 467 | 415 | 2163 |
| Cantor | 10⁸ | 35 | 35 | 37 | 1289 | 57 | 1 | 65 | 484 | 431 | 2585 |
| Fibonacci | 10⁴ | 19 | 75 | 32 | 414 | 31 | 2 | 19 | 333 | 457 | 894 |
| Fibonacci | 10⁶ | 29 | 184 | 51 | 860 | 50 | 2 | 29 | 341 | 470 | 880 |
| Fibonacci | 10⁸ | 38 | 327 | 70 | 1408 | 69 | 2 | 37 | 405 | 558 | 1017 |
| Sturmian √2-1 | 10⁴ | 12 | 35 | 33 | 245 | 19 | 2 | 11 | 315 | 397 | 651 |
| Sturmian √2-1 | 10⁶ | 17 | 72 | 67 | 478 | 29 | 2 | 17 | 325 | 419 | 672 |
| Sturmian √2-1 | 10⁸ | 22 | 121 | 113 | 781 | 37 | 1 | 21 | 336 | 411 | 657 |

* **At 10⁸ symbols LZ-ACP makes fewer mistakes than LZP on six of the eight
  sequences**: 123 against 388 on Thue-Morse, 70 against 327 on the Fibonacci
  word, 206 against 561 on the period-doubling word. On the period they are
  equal, and on the Cantor word it makes two more.
* **On some sequences the mistakes grow like `log n`.** From 10⁴ to 10⁶ symbols
  and from there to 10⁸ LZ-ACP adds 19 and 19 mistakes on the Fibonacci word,
  and 34 and 32 on Thue-Morse. LZP adds 109 and 143, and 125 and 161. With
  doubling starts it is so on the period-doubling word (13 and 13) and on the
  Sturmian word (10 and 8) too. On Rudin-Shapiro and the paperfolding sequence
  a factor of 100 still costs more each time.
* **Doubling starts** make 51 mistakes instead of 206 on the period-doubling
  word, 37 instead of 113 on the Sturmian word and 347 instead of 616 on
  Rudin-Shapiro, but 20 more on the Cantor word. They take 0.6 to 3.0 µs for a
  symbol.
* **There are one to three intervals to follow**, and a symbol takes 0.26 to
  0.59 µs, 0.9 to 1.4 times the time of LZP.
* **The bound holds with room**, as asserted: the mistakes are at 3% to 17% of
  it.

### The worst case: random symbols

ACP drops its longest steps when its sources take more than 32 MiB and 1 KiB for every symbol.

| symbols | n | ACP, µs/symbol | memory | pairs left | LZ-ACP, µs/symbol | memory | LZP, µs/symbol |
|---|--:|--:|--:|--:|--:|--:|--:|
| 2 | 1024 | 79.1 | 35.8 MB | 323 | 2.4 | 0.0 MB | 0.9 |
| 2 | 4096 | 239.2 | 48.4 MB | 212 | 3.9 | 0.2 MB | 1.2 |
| 2 | 16384 | 535.7 | 72.0 MB | 165 | 5.1 | 0.8 MB | 1.3 |
| 2 | 65536 | 1226.0 | 153.9 MB | 137 | 6.7 | 2.4 MB | 1.7 |
| 256 | 1024 | 21.7 | 16.5 MB | 323 | 0.9 | 0.1 MB | 1.0 |
| 256 | 4096 | 42.5 | 40.6 MB | 323 | 1.2 | 0.3 MB | 1.3 |
| 256 | 16384 | 101.5 | 65.2 MB | 297 | 1.9 | 1.2 MB | 1.9 |
| 256 | 65536 | 210.0 | 159.1 MB | 268 | 4.2 | 4.9 MB | 4.4 |

* **ACP is slow on what it does not understand**: 1.2 ms for a symbol on
  65 536 random bits, against 1.1 to 1.4 µs on the automatic sequences above.
  By then it has dropped 186 of its 323 pairs.
* **The budget counts the sources only.** The memory in the table has the
  history and the spare room of the vectors too: 154 MB where the budget is
  101 MB.
* **LZ-ACP stays cheap**: 6.7 µs for a symbol, four times LZP, and as fast as
  LZP on random bytes.

### Files

The share of the bytes that was not predicted, and µs/byte. The files are made from the history of this repository up to commit `193cf4a`, by `experiments/arithmetic-copying/texts.sh`, a script outside this repository: its documents, its Rust code, and all versions of four of its files one after the other.

| file | bytes | LZP | µs | LZM | µs | LZ-ACP | µs | LZ-ACP, doubling starts | µs | LZ-ACP, every start | µs |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| documents.txt | 301261 | 38.19% | 7.1 | 40.85% | 1.6 | 35.32% | 10.5 | 34.64% | 19.2 | 34.31% | 36.6 |
| code.txt | 598117 | 29.85% | 6.6 | 31.90% | 1.5 | 26.89% | 11.9 | 25.97% | 29.9 | 25.51% | 64.2 |
| versions.txt | 1716134 | 4.11% | 1.6 | 4.36% | 1.3 | 3.80% | 1.6 | 3.69% | 2.8 | 3.64% | 41.2 |

* **LZ-ACP makes 7% to 10% fewer mistakes than LZP** on the three files, and
  with more starts 9% to 15% fewer.
* **The same guarantee costs a little more time**: 1.0 to 1.8 times that of
  LZP. Doubling starts take 1.8 to 4.5 times as long as LZP, and a start after
  every symbol 5 to 26 times.
