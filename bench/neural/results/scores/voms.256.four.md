### voms: the predictors without P³: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 120.41 ± 1.02 |  |  |  |
| the source itself | 43.54 ± 0.45 | 82.99 | 0.00 ± 0.00 |  |  |  |
| LZP | 54.56 ± 0.50 | 78.69 | 29.58 ± 0.24 | 29.71 ± 0.25 | 0.75 |  |
| TP(2) | 67.33 ± 0.57 | 73.70 | 44.79 ± 0.47 | 46.43 ± 0.49 | 0.92 |  |
| TP(3) | 65.64 ± 0.57 | 74.36 | 42.23 ± 0.49 | 43.82 ± 0.51 | 0.73 |  |
| Berlekamp-Massey | 102.25 ± 0.54 | 60.06 | 84.29 ± 0.71 | 90.92 ± 0.80 | 0.18 |  |
| Bayes mixture of the above | 56.65 ± 0.52 | 77.87 | 28.13 ± 0.25 |  | 2.59 |  |

