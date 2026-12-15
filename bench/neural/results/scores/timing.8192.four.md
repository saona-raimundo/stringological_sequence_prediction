### Time per symbol, 8192 symbols: the predictors without P³: the first 8192 symbols of 50 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| LZP | 234.58 ± 89.21 | 97.14 | 843.36 ± 196.13 | 1033.39 ± 217.29 | 0.71 |  |
| TP(2) | 1190.06 ± 183.42 | 85.47 | 3273.97 ± 404.43 | 3709.15 ± 419.79 | 51.08 |  |
| TP(3) | 988.94 ± 166.66 | 87.93 | 2913.99 ± 364.68 | 3304.71 ± 387.92 | 34.22 |  |
| Berlekamp-Massey | 1696.64 ± 267.64 | 79.29 | 3339.75 ± 536.07 | 3835.45 ± 532.37 | 2.52 |  |
| Bayes mixture of the above | 128.70 ± 31.39 | 98.43 | 631.31 ± 127.52 |  | 88.53 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 6 | 11 | 9 | 8 | 7 | 9 |
| uniform distribution | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 |
| LZP | 1021.3 | 989.5 | 365.0 | 131.4 | 221.8 | 2140.8 |
| TP(2) | 5280.1 | 2759.9 | 3305.0 | 1696.6 | 1850.5 | 5043.1 |
| TP(3) | 3076.2 | 2755.9 | 3448.1 | 1814.0 | 1938.6 | 4201.4 |
| Berlekamp-Massey | 6835.4 | 85.8 | 4824.6 | 167.6 | 1040.9 | 8109.2 |
| Bayes mixture of the above | 1022.9 | 83.9 | 287.6 | 133.2 | 223.8 | 2142.8 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 6 | 11 | 9 | 8 | 7 | 9 |
| LZP | 97.8 | 94.2 | 99.3 | 99.8 | 99.7 | 93.8 |
| TP(2) | 73.5 | 83.8 | 85.7 | 94.3 | 96.0 | 79.2 |
| TP(3) | 88.6 | 84.2 | 83.8 | 93.9 | 95.7 | 84.8 |
| Berlekamp-Massey | 58.2 | 99.9 | 71.8 | 99.6 | 88.5 | 50.4 |
| Bayes mixture of the above | 97.7 | 99.9 | 99.5 | 99.7 | 99.7 | 94.0 |

