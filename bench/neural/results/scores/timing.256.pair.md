### Time per symbol, 256 symbols: LZP and Berlekamp-Massey alone: the first 256 symbols of 1000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 38.23 ± 1.21 | 85.07 | 115.20 ± 2.49 | 126.98 ± 2.52 | 0.68 |  |
| Berlekamp-Massey | 63.40 ± 1.62 | 75.24 | 143.32 ± 3.03 | 165.47 ± 2.95 | 0.13 |  |
| Bayes mixture of the above | 29.02 ± 0.84 | 88.67 | 97.19 ± 2.19 |  | 0.81 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 166 | 172 | 166 | 157 | 179 | 160 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 148.5 | 150.5 | 87.0 | 66.4 | 62.1 | 179.3 |
| Berlekamp-Massey | 209.6 | 41.4 | 154.6 | 92.4 | 120.6 | 247.8 |
| Bayes mixture of the above | 149.3 | 41.7 | 87.7 | 67.1 | 63.0 | 180.3 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 166 | 172 | 166 | 157 | 179 | 160 |
| LZP | 82.7 | 71.1 | 91.5 | 92.1 | 95.6 | 77.2 |
| Berlekamp-Massey | 61.1 | 96.5 | 71.7 | 87.0 | 79.9 | 54.0 |
| Bayes mixture of the above | 81.5 | 95.9 | 91.0 | 91.4 | 95.1 | 76.0 |

