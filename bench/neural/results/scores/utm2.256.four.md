### utm2: the predictors without P³: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 74.98 ± 1.21 |  |  |  |
| LZP | 4.71 ± 0.06 | 93.71 | 16.19 ± 0.20 | 18.61 ± 0.26 | 0.41 |  |
| TP(2) | 7.60 ± 0.13 | 89.86 | 25.86 ± 0.44 | 28.34 ± 0.49 | 0.36 |  |
| TP(3) | 7.78 ± 0.14 | 89.62 | 26.13 ± 0.46 | 28.64 ± 0.51 | 0.28 |  |
| Berlekamp-Massey | 5.53 ± 0.10 | 92.62 | 19.28 ± 0.27 | 23.60 ± 0.38 | 0.03 |  |
| Bayes mixture of the above | 4.74 ± 0.06 | 93.68 | 16.17 ± 0.20 |  | 1.09 |  |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 89.49 ± 1.10 bits.

