### Variable-order Markov sources: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 120.41 ± 1.02 |  |  |  |
| the source itself | 43.54 ± 0.45 | 82.99 | 0.00 ± 0.00 |  |  |  |
| LZP | 54.56 ± 0.50 | 78.69 | 29.58 ± 0.24 | 29.71 ± 0.25 | 0.75 |  |
| TP(2) | 67.33 ± 0.57 | 73.70 | 44.79 ± 0.47 | 46.43 ± 0.49 | 0.91 |  |
| TP(3) | 65.64 ± 0.57 | 74.36 | 42.23 ± 0.49 | 43.82 ± 0.51 | 0.73 |  |
| P³({2, 3}) | 66.49 ± 0.57 | 74.03 | 43.00 ± 0.44 | 45.32 ± 0.47 | 112.90 |  |
| Berlekamp-Massey | 102.25 ± 0.54 | 60.06 | 84.29 ± 0.71 | 90.92 ± 0.80 | 0.19 |  |
| weighted majority of the five | 55.19 ± 0.52 | 78.44 | 30.18 ± 0.26 |  | 119.48 |  |
| Bayes mixture of the above | 56.70 ± 0.52 | 77.85 | 27.81 ± 0.25 |  | 115.49 |  |
| CTW, depth 24 (DeepMind) | 46.49 ± 0.47 | 81.84 | 8.37 ± 0.09 |  | 173.26 |  |
| Transformer S (rate 0.003), 1000 steps | 52.23 ± 0.51 | 79.60 | 20.08 ± 0.38 |  | 2.63 | 6498 parameters |
| Transformer S (rate 0.003), 3000 steps | 48.15 ± 0.48 | 81.19 | 12.23 ± 0.20 |  | 2.78 | 6498 parameters |
| Transformer S (rate 0.003), 6000 steps | 47.75 ± 0.48 | 81.35 | 11.33 ± 0.17 |  | 2.64 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 1000 steps | 48.38 ± 0.49 | 81.10 | 12.94 ± 0.21 |  | 3.06 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 3000 steps | 47.43 ± 0.48 | 81.47 | 10.77 ± 0.15 |  | 2.99 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 6000 steps | 47.20 ± 0.48 | 81.56 | 10.09 ± 0.14 |  | 3.12 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 8000 steps | 47.08 ± 0.48 | 81.61 | 9.68 ± 0.13 |  | 2.98 | 6498 parameters |
| Transformer S trained on the classes | 53.72 ± 0.53 | 79.02 | 31.75 ± 0.23 |  | 2.64 | 6498 parameters |
| Transformer S trained on outputs of programs | 55.00 ± 0.53 | 78.52 | 50.20 ± 0.40 |  | 3.04 | 6498 parameters |

