### classes: LZP and Berlekamp-Massey alone: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 37.28 ± 0.48 | 85.44 | 112.82 ± 1.01 | 125.23 ± 1.03 | 0.65 |  |
| Berlekamp-Massey | 62.45 ± 0.67 | 75.60 | 141.04 ± 1.24 | 162.88 ± 1.22 | 0.12 |  |
| Bayes mixture of the above | 28.95 ± 0.35 | 88.69 | 96.25 ± 0.90 |  | 0.76 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 145.1 | 144.2 | 84.6 | 64.9 | 62.3 | 177.9 |
| Berlekamp-Massey | 203.2 | 41.0 | 147.3 | 89.4 | 122.6 | 246.7 |
| Bayes mixture of the above | 144.9 | 41.5 | 85.4 | 65.7 | 63.3 | 178.9 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| LZP | 83.0 | 72.6 | 91.7 | 92.2 | 95.6 | 77.3 |
| Berlekamp-Massey | 62.0 | 96.6 | 73.2 | 87.6 | 79.2 | 54.2 |
| Bayes mixture of the above | 82.0 | 96.0 | 91.2 | 91.6 | 95.1 | 76.1 |

