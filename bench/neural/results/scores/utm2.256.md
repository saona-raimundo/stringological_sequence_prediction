### Outputs of random programs, 2 symbols: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 74.98 ± 1.21 |  |  |  |
| LZP | 4.71 ± 0.06 | 93.71 | 16.19 ± 0.20 | 18.61 ± 0.26 | 0.41 |  |
| TP(2) | 7.60 ± 0.13 | 89.86 | 25.86 ± 0.44 | 28.34 ± 0.49 | 0.39 |  |
| TP(3) | 7.78 ± 0.14 | 89.62 | 26.13 ± 0.46 | 28.64 ± 0.51 | 0.29 |  |
| P³({2, 3}) | 5.91 ± 0.11 | 92.12 | 19.33 ± 0.33 | 22.05 ± 0.39 | 95.92 |  |
| Berlekamp-Massey | 5.53 ± 0.10 | 92.62 | 19.28 ± 0.27 | 23.60 ± 0.38 | 0.04 |  |
| weighted majority of the five | 4.16 ± 0.06 | 94.45 | 16.79 ± 0.21 |  | 99.10 |  |
| Bayes mixture of the above | 4.57 ± 0.06 | 93.90 | 15.54 ± 0.19 |  | 97.04 |  |
| CTW, depth 24 (DeepMind) | 4.14 ± 0.06 | 94.48 | 13.46 ± 0.17 |  | 138.71 |  |
| Transformer S (rate 0.003), 1000 steps | 6.96 ± 0.20 | 90.71 | 19.78 ± 0.51 |  | 9.62 | 6498 parameters |
| Transformer S (rate 0.003), 3000 steps | 5.84 ± 0.15 | 92.20 | 16.86 ± 0.42 |  | 8.69 | 6498 parameters |
| Transformer S (rate 0.003), 6000 steps | 4.93 ± 0.12 | 93.42 | 14.63 ± 0.35 |  | 10.34 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 1000 steps | 5.12 ± 0.11 | 93.18 | 15.36 ± 0.33 |  | 10.45 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 3000 steps | 4.50 ± 0.09 | 94.00 | 13.08 ± 0.26 |  | 10.49 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 6000 steps | 4.08 ± 0.07 | 94.56 | 11.63 ± 0.19 |  | 10.76 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 8000 steps | 3.96 ± 0.06 | 94.72 | 11.20 ± 0.18 |  | 9.98 | 6498 parameters |
| Transformer S trained on the classes | 5.03 ± 0.11 | 93.29 | 16.66 ± 0.34 |  | 9.87 | 6498 parameters |
| Transformer S trained on Markov sources | 4.41 ± 0.07 | 94.12 | 14.93 ± 0.23 |  | 10.40 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 89.49 ± 1.10 bits.

