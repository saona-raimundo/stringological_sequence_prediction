### utm2: LZP and Berlekamp-Massey alone: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 74.98 ± 1.21 |  |  |  |
| LZP | 4.71 ± 0.06 | 93.71 | 16.19 ± 0.20 | 18.61 ± 0.26 | 0.34 |  |
| Berlekamp-Massey | 5.53 ± 0.10 | 92.62 | 19.28 ± 0.27 | 23.60 ± 0.38 | 0.03 |  |
| Bayes mixture of the above | 4.76 ± 0.06 | 93.66 | 16.41 ± 0.20 |  | 0.37 |  |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 89.49 ± 1.10 bits.

