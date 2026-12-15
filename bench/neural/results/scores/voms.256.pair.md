### voms: LZP and Berlekamp-Massey alone: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 120.41 ± 1.02 |  |  |  |
| the source itself | 43.54 ± 0.45 | 82.99 | 0.00 ± 0.00 |  |  |  |
| LZP | 54.56 ± 0.50 | 78.69 | 29.58 ± 0.24 | 29.71 ± 0.25 | 0.74 |  |
| Berlekamp-Massey | 102.25 ± 0.54 | 60.06 | 84.29 ± 0.71 | 90.92 ± 0.80 | 0.18 |  |
| Bayes mixture of the above | 56.70 ± 0.52 | 77.85 | 30.41 ± 0.25 |  | 0.92 |  |

