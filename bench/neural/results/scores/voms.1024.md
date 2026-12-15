### Variable-order Markov sources, up to 1024: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 120.96 ± 1.75 |  |  |  |
| the source itself | 43.08 ± 0.77 | 83.17 | 0.00 ± 0.00 |  |  |  |
| LZP | 54.09 ± 0.86 | 78.87 | 29.87 ± 0.42 | 30.04 ± 0.44 | 0.95 |  |
| TP(2) | 66.97 ± 0.98 | 73.84 | 45.32 ± 0.82 | 47.06 ± 0.85 | 3.60 |  |
| TP(3) | 65.11 ± 0.98 | 74.56 | 42.51 ± 0.84 | 44.16 ± 0.88 | 3.32 |  |
| P³({2, 3}) | 66.04 ± 0.98 | 74.20 | 43.34 ± 0.76 | 45.66 ± 0.81 | 83.05 |  |
| Berlekamp-Massey | 102.76 ± 0.92 | 59.86 | 85.58 ± 1.24 | 92.04 ± 1.38 | 0.67 |  |
| weighted majority of the five | 54.70 ± 0.89 | 78.63 | 30.35 ± 0.44 |  | 96.55 |  |
| Bayes mixture of the above | 56.21 ± 0.90 | 78.04 | 27.96 ± 0.43 |  | 91.59 |  |
| CTW, depth 24 (DeepMind) | 45.99 ± 0.80 | 82.04 | 8.41 ± 0.16 |  | 154.26 |  |
| Transformer S, the whole sequence | 46.66 ± 0.82 | 81.78 | 9.66 ± 0.22 |  | 15.01 | 6498 parameters |
| Transformer S, a window of 256 | 46.66 ± 0.82 | 81.78 | 9.66 ± 0.22 |  | 5.25 | 6498 parameters |

### Variable-order Markov sources, up to 1024: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 242.08 ± 3.50 |  |  |  |
| the source itself | 86.25 ± 1.53 | 83.16 | 0.00 ± 0.00 |  |  |  |
| LZP | 104.50 ± 1.68 | 79.59 | 51.07 ± 0.76 | 51.27 ± 0.78 | 0.95 |  |
| TP(2) | 132.22 ± 1.95 | 74.18 | 86.17 ± 1.63 | 89.17 ± 1.69 | 3.60 |  |
| TP(3) | 128.98 ± 1.95 | 74.81 | 80.32 ± 1.69 | 83.31 ± 1.75 | 3.32 |  |
| P³({2, 3}) | 128.28 ± 1.94 | 74.95 | 79.48 ± 1.52 | 83.11 ± 1.59 | 83.05 |  |
| Berlekamp-Massey | 216.82 ± 1.66 | 57.65 | 183.88 ± 2.66 | 196.74 ± 2.93 | 0.67 |  |
| weighted majority of the five | 105.65 ± 1.73 | 79.36 | 51.57 ± 0.79 |  | 96.55 |  |
| Bayes mixture of the above | 107.64 ± 1.74 | 78.98 | 48.52 ± 0.78 |  | 91.59 |  |
| CTW, depth 24 (DeepMind) | 89.72 ± 1.57 | 82.48 | 10.29 ± 0.21 |  | 154.26 |  |
| Transformer S, the whole sequence | 94.74 ± 1.61 | 81.50 | 22.86 ± 0.80 |  | 15.01 | 6498 parameters |
| Transformer S, a window of 256 | 91.50 ± 1.60 | 82.13 | 14.64 ± 0.39 |  | 5.25 | 6498 parameters |

### Variable-order Markov sources, up to 1024: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 484.57 ± 7.00 |  |  |  |
| the source itself | 172.12 ± 3.05 | 83.19 | 0.00 ± 0.00 |  |  |  |
| LZP | 203.30 ± 3.34 | 80.15 | 89.31 ± 1.41 | 89.98 ± 1.46 | 0.95 |  |
| TP(2) | 261.73 ± 3.89 | 74.44 | 165.89 ± 3.31 | 171.45 ± 3.42 | 3.60 |  |
| TP(3) | 253.84 ± 3.86 | 75.21 | 153.27 ± 3.38 | 159.37 ± 3.53 | 3.32 |  |
| P³({2, 3}) | 249.51 ± 3.86 | 75.63 | 146.18 ± 3.07 | 152.76 ± 3.19 | 83.05 |  |
| Berlekamp-Massey | 452.46 ± 2.95 | 55.81 | 391.34 ± 5.67 | 414.93 ± 6.17 | 0.67 |  |
| weighted majority of the five | 204.76 ± 3.40 | 80.00 | 89.62 ± 1.45 |  | 96.55 |  |
| Bayes mixture of the above | 207.46 ± 3.42 | 79.74 | 85.81 ± 1.44 |  | 91.59 |  |
| CTW, depth 24 (DeepMind) | 176.23 ± 3.10 | 82.79 | 12.23 ± 0.27 |  | 154.26 |  |
| Transformer S, the whole sequence | 196.98 ± 3.31 | 80.76 | 63.35 ± 2.55 |  | 15.01 | 6498 parameters |
| Transformer S, a window of 256 | 180.61 ± 3.17 | 82.36 | 24.51 ± 0.73 |  | 5.25 | 6498 parameters |

