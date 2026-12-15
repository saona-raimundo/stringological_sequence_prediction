### Time per symbol, 8192 symbols: morphic sequences: the first 8192 symbols of 12 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| Berlekamp-Massey | 2049.42 ± 617.77 | 74.98 | 4110.09 ± 1233.11 | 4108.09 ± 1233.11 | 2.99 |  |
| LZP | 62.50 ± 20.39 | 99.24 | 398.02 ± 122.58 | 465.11 ± 146.23 | 0.54 |  |
| TP(2) | 863.25 ± 334.97 | 89.46 | 2681.38 ± 972.36 | 2725.04 ± 975.52 | 42.71 |  |
| TP(3) | 915.08 ± 314.49 | 88.83 | 3007.73 ± 943.77 | 3024.29 ± 946.79 | 37.80 |  |
| P³({2, 3}) | 831.17 ± 306.86 | 89.85 | 2713.31 ± 953.16 | 2735.08 ± 956.92 | 389.19 |  |
| Bayes mixture of the above | 58.08 ± 21.02 | 99.29 | 360.52 ± 120.90 |  | 473.22 |  |

