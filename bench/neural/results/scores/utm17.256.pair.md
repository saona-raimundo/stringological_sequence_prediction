### utm17: LZP and Berlekamp-Massey alone: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 296.50 ± 4.99 |  |  |  |
| LZP | 6.56 ± 0.12 | 90.96 | 41.62 ± 0.69 | 46.88 ± 0.84 | 0.63 |  |
| Berlekamp-Massey | 9.61 ± 0.22 | 86.76 | 56.52 ± 1.10 | 68.55 ± 1.39 | 0.04 |  |
| Bayes mixture of the above | 5.84 ± 0.11 | 91.95 | 39.47 ± 0.63 |  | 0.67 |  |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 67.20 ± 0.78 bits.

