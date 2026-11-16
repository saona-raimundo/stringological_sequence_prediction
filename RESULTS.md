# Results: Lempel-Ziv prediction on noiseless sequences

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
