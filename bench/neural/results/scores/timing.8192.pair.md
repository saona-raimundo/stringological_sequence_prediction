### Time per symbol, 8192 symbols: LZP and Berlekamp-Massey alone: the first 8192 symbols of 50 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| LZP | 234.58 ± 89.21 | 97.14 | 843.36 ± 196.13 | 1033.39 ± 217.29 | 0.71 |  |
| Berlekamp-Massey | 1696.64 ± 267.64 | 79.29 | 3339.75 ± 536.07 | 3835.45 ± 532.37 | 2.56 |  |
| Bayes mixture of the above | 135.18 ± 33.37 | 98.35 | 644.62 ± 127.04 |  | 3.26 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 6 | 11 | 9 | 8 | 7 | 9 |
| uniform distribution | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 |
| LZP | 1021.3 | 989.5 | 365.0 | 131.4 | 221.8 | 2140.8 |
| Berlekamp-Massey | 6835.4 | 85.8 | 4824.6 | 167.6 | 1040.9 | 8109.2 |
| Bayes mixture of the above | 1022.0 | 82.9 | 365.8 | 132.4 | 222.8 | 2141.8 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 6 | 11 | 9 | 8 | 7 | 9 |
| LZP | 97.8 | 94.2 | 99.3 | 99.8 | 99.7 | 93.8 |
| Berlekamp-Massey | 58.2 | 99.9 | 71.8 | 99.6 | 88.5 | 50.4 |
| Bayes mixture of the above | 97.7 | 99.9 | 99.3 | 99.7 | 99.7 | 93.6 |

