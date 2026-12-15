### Outputs of random programs, 2 symbols, up to 1024: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 101.74 ± 2.64 |  |  |  |
| LZP | 5.20 ± 0.12 | 94.89 | 18.79 ± 0.43 | 21.86 ± 0.57 | 0.40 |  |
| TP(2) | 8.85 ± 0.28 | 91.31 | 31.38 ± 0.94 | 35.18 ± 1.08 | 0.36 |  |
| TP(3) | 9.24 ± 0.31 | 90.92 | 32.43 ± 1.02 | 35.96 ± 1.14 | 0.28 |  |
| P³({2, 3}) | 6.71 ± 0.23 | 93.41 | 22.98 ± 0.71 | 26.75 ± 0.87 | 45.94 |  |
| Berlekamp-Massey | 7.26 ± 0.27 | 92.87 | 24.30 ± 0.71 | 30.82 ± 0.99 | 0.06 |  |
| weighted majority of the five | 4.63 ± 0.12 | 95.45 | 19.53 ± 0.45 |  | 48.37 |  |
| Bayes mixture of the above | 5.06 ± 0.12 | 95.03 | 18.08 ± 0.42 |  | 47.04 |  |
| CTW, depth 24 (DeepMind) | 4.62 ± 0.12 | 95.46 | 15.64 ± 0.38 |  | 131.67 |  |
| Transformer S, the whole sequence | 4.69 ± 0.15 | 95.39 | 13.98 ± 0.46 |  | 54.79 | 6498 parameters |
| Transformer S, a window of 256 | 4.69 ± 0.15 | 95.39 | 13.98 ± 0.46 |  | 7.13 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 98.01 ± 2.14 bits.

### Outputs of random programs, 2 symbols, up to 1024: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 179.80 ± 5.05 |  |  |  |
| LZP | 5.53 ± 0.13 | 96.93 | 21.78 ± 0.55 | 25.60 ± 0.73 | 0.40 |  |
| TP(2) | 10.70 ± 0.41 | 94.05 | 40.77 ± 1.42 | 46.54 ± 1.66 | 0.36 |  |
| TP(3) | 11.11 ± 0.45 | 93.82 | 41.50 ± 1.52 | 47.22 ± 1.75 | 0.28 |  |
| P³({2, 3}) | 7.77 ± 0.33 | 95.68 | 28.33 ± 1.06 | 33.79 ± 1.32 | 45.94 |  |
| Berlekamp-Massey | 10.80 ± 0.55 | 93.99 | 33.60 ± 1.29 | 45.02 ± 1.86 | 0.06 |  |
| weighted majority of the five | 5.00 ± 0.14 | 97.22 | 22.76 ± 0.58 |  | 48.37 |  |
| Bayes mixture of the above | 5.43 ± 0.14 | 96.98 | 20.94 ± 0.55 |  | 47.04 |  |
| CTW, depth 24 (DeepMind) | 4.95 ± 0.13 | 97.25 | 17.65 ± 0.48 |  | 131.67 |  |
| Transformer S, the whole sequence | 10.16 ± 0.51 | 94.35 | 42.91 ± 2.44 |  | 54.79 | 6498 parameters |
| Transformer S, a window of 256 | 5.62 ± 0.24 | 96.88 | 17.71 ± 0.77 |  | 7.13 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 98.01 ± 2.14 bits.

### Outputs of random programs, 2 symbols, up to 1024: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 270.78 ± 8.46 |  |  |  |
| LZP | 5.68 ± 0.14 | 97.90 | 23.57 ± 0.64 | 27.67 ± 0.84 | 0.40 |  |
| TP(2) | 11.75 ± 0.49 | 95.66 | 46.82 ± 1.75 | 53.68 ± 2.05 | 0.36 |  |
| TP(3) | 12.28 ± 0.55 | 95.47 | 47.89 ± 1.91 | 54.84 ± 2.22 | 0.28 |  |
| P³({2, 3}) | 8.15 ± 0.37 | 96.99 | 30.94 ± 1.23 | 37.17 ± 1.55 | 45.94 |  |
| Berlekamp-Massey | 13.83 ± 0.82 | 94.89 | 41.37 ± 1.87 | 56.75 ± 2.74 | 0.06 |  |
| weighted majority of the five | 5.15 ± 0.15 | 98.10 | 24.61 ± 0.67 |  | 48.37 |  |
| Bayes mixture of the above | 5.59 ± 0.15 | 97.94 | 22.57 ± 0.63 |  | 47.04 |  |
| CTW, depth 24 (DeepMind) | 5.09 ± 0.14 | 98.12 | 18.60 ± 0.55 |  | 131.67 |  |
| Transformer S, the whole sequence | 32.32 ± 1.45 | 88.06 | 112.02 ± 5.88 |  | 54.79 | 6498 parameters |
| Transformer S, a window of 256 | 6.18 ± 0.31 | 97.72 | 19.94 ± 0.98 |  | 7.13 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 98.01 ± 2.14 bits.

