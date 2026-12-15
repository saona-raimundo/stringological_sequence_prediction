### utm17: the predictors without P³: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 296.50 ± 4.99 |  |  |  |
| LZP | 6.56 ± 0.12 | 90.96 | 41.62 ± 0.69 | 46.88 ± 0.84 | 0.82 |  |
| TP(2) | 11.83 ± 0.27 | 83.69 | 75.15 ± 1.54 | 80.27 ± 1.65 | 0.78 |  |
| TP(3) | 12.26 ± 0.30 | 83.09 | 76.72 ± 1.66 | 81.70 ± 1.76 | 0.66 |  |
| Berlekamp-Massey | 9.61 ± 0.22 | 86.76 | 56.52 ± 1.10 | 68.55 ± 1.39 | 0.05 |  |
| Bayes mixture of the above | 5.93 ± 0.11 | 91.82 | 39.10 ± 0.63 |  | 2.30 |  |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 67.20 ± 0.78 bits.

