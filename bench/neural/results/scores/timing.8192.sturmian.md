### Time per symbol, 8192 symbols: sturmian sequences: the first 8192 symbols of 12 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| Berlekamp-Massey | 1531.92 ± 265.23 | 81.30 | 1015.52 ± 96.14 | 5163.19 ± 675.57 | 2.28 |  |
| LZP | 22.92 ± 1.81 | 99.72 | 219.41 ± 13.55 | 225.48 ± 15.55 | 0.47 |  |
| TP(2) | 331.42 ± 26.22 | 95.95 | 1887.66 ± 123.10 | 1987.29 ± 121.86 | 1.23 |  |
| TP(3) | 394.42 ± 36.47 | 95.19 | 2161.07 ± 157.54 | 2254.81 ± 161.52 | 1.13 |  |
| P³({2, 3}) | 423.50 ± 45.63 | 94.83 | 2159.23 ± 188.96 | 2365.46 ± 194.74 | 92.24 |  |
| Bayes mixture of the above | 24.92 ± 1.88 | 99.70 | 221.73 ± 13.55 |  | 97.34 |  |

