### Time per symbol, 256 symbols: the predictors without P³: the first 256 symbols of 1000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 38.23 ± 1.21 | 85.07 | 115.20 ± 2.49 | 126.98 ± 2.52 | 0.66 |  |
| TP(2) | 72.97 ± 1.42 | 71.50 | 186.51 ± 2.55 | 190.93 ± 2.53 | 0.92 |  |
| TP(3) | 71.30 ± 1.40 | 72.15 | 186.32 ± 2.54 | 189.49 ± 2.53 | 0.73 |  |
| Berlekamp-Massey | 63.40 ± 1.62 | 75.24 | 143.32 ± 3.03 | 165.47 ± 2.95 | 0.11 |  |
| Bayes mixture of the above | 27.48 ± 0.77 | 89.27 | 93.94 ± 2.07 |  | 2.42 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 166 | 172 | 166 | 157 | 179 | 160 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 148.5 | 150.5 | 87.0 | 66.4 | 62.1 | 179.3 |
| TP(2) | 177.4 | 213.2 | 140.2 | 223.2 | 162.0 | 206.8 |
| TP(3) | 178.6 | 220.9 | 139.7 | 227.6 | 167.2 | 186.3 |
| Berlekamp-Massey | 209.6 | 41.4 | 154.6 | 92.4 | 120.6 | 247.8 |
| Bayes mixture of the above | 143.0 | 42.7 | 86.6 | 68.0 | 63.8 | 164.9 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 166 | 172 | 166 | 157 | 179 | 160 |
| LZP | 82.7 | 71.1 | 91.5 | 92.1 | 95.6 | 77.2 |
| TP(2) | 73.4 | 60.0 | 79.5 | 61.6 | 82.6 | 70.9 |
| TP(3) | 74.1 | 60.3 | 79.7 | 60.6 | 81.6 | 75.8 |
| Berlekamp-Massey | 61.1 | 96.5 | 71.7 | 87.0 | 79.9 | 54.0 |
| Bayes mixture of the above | 81.9 | 95.8 | 90.9 | 91.2 | 94.9 | 79.9 |

