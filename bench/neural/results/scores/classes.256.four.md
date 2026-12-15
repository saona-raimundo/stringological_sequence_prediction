### classes: the predictors without P³: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 37.28 ± 0.48 | 85.44 | 112.82 ± 1.01 | 125.23 ± 1.03 | 0.68 |  |
| TP(2) | 71.62 ± 0.59 | 72.02 | 183.27 ± 1.07 | 187.70 ± 1.06 | 0.97 |  |
| TP(3) | 70.37 ± 0.58 | 72.51 | 183.83 ± 1.06 | 187.12 ± 1.06 | 0.77 |  |
| Berlekamp-Massey | 62.45 ± 0.67 | 75.60 | 141.04 ± 1.24 | 162.88 ± 1.22 | 0.12 |  |
| Bayes mixture of the above | 27.44 ± 0.32 | 89.28 | 93.00 ± 0.85 |  | 2.54 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 145.1 | 144.2 | 84.6 | 64.9 | 62.3 | 177.9 |
| TP(2) | 173.3 | 211.7 | 136.5 | 217.1 | 157.7 | 200.7 |
| TP(3) | 175.4 | 216.4 | 136.5 | 222.8 | 162.6 | 186.3 |
| Berlekamp-Massey | 203.2 | 41.0 | 147.3 | 89.4 | 122.6 | 246.7 |
| Bayes mixture of the above | 139.1 | 42.4 | 84.7 | 66.6 | 63.9 | 163.0 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| LZP | 83.0 | 72.6 | 91.7 | 92.2 | 95.6 | 77.3 |
| TP(2) | 74.4 | 60.5 | 79.9 | 63.1 | 83.2 | 71.8 |
| TP(3) | 74.8 | 61.2 | 79.9 | 62.1 | 82.4 | 75.5 |
| Berlekamp-Massey | 62.0 | 96.6 | 73.2 | 87.6 | 79.2 | 54.2 |
| Bayes mixture of the above | 82.5 | 95.7 | 91.1 | 91.4 | 94.9 | 79.9 |

