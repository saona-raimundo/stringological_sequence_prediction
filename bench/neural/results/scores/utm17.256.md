### Outputs of random programs, 17 symbols: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 296.50 ± 4.99 |  |  |  |
| LZP | 6.56 ± 0.12 | 90.96 | 41.62 ± 0.69 | 46.88 ± 0.84 | 0.86 |  |
| TP(2) | 11.83 ± 0.27 | 83.69 | 75.15 ± 1.54 | 80.27 ± 1.65 | 0.90 |  |
| TP(3) | 12.26 ± 0.30 | 83.09 | 76.72 ± 1.66 | 81.70 ± 1.76 | 0.79 |  |
| P³({2, 3}) | 9.20 ± 0.23 | 87.32 | 57.00 ± 1.30 | 62.16 ± 1.41 | 131.00 |  |
| Berlekamp-Massey | 9.61 ± 0.22 | 86.76 | 56.52 ± 1.10 | 68.55 ± 1.39 | 0.07 |  |
| weighted majority of the five | 5.63 ± 0.11 | 92.24 | 39.77 ± 0.66 |  | 135.72 |  |
| Bayes mixture of the above | 5.66 ± 0.11 | 92.19 | 37.81 ± 0.61 |  | 133.62 |  |
| Transformer S (rate 0.01, then falling), 1000 steps | 12.36 ± 0.37 | 82.96 | 49.99 ± 1.43 |  | 11.12 | 6993 parameters |
| Transformer S (rate 0.01, then falling), 3000 steps | 7.08 ± 0.19 | 90.25 | 31.56 ± 0.87 |  | 10.78 | 6993 parameters |
| Transformer S (rate 0.01, then falling), 6000 steps | 6.05 ± 0.15 | 91.66 | 26.78 ± 0.69 |  | 14.70 | 6993 parameters |
| Transformer S (rate 0.01, then falling), 8000 steps | 5.48 ± 0.13 | 92.44 | 24.50 ± 0.60 |  | 15.28 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 67.20 ± 0.78 bits.

