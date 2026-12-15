### Time per symbol, 8192 symbols: periodic sequences: the first 8192 symbols of 12 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| Berlekamp-Massey | 34.75 ± 5.34 | 99.58 | 184.78 ± 16.98 | 323.38 ± 42.88 | 0.06 |  |
| LZP | 20.42 ± 2.58 | 99.75 | 147.33 ± 9.23 | 202.37 ± 22.44 | 0.61 |  |
| TP(2) | 539.17 ± 90.30 | 93.42 | 1978.72 ± 271.22 | 2714.88 ± 379.43 | 1.99 |  |
| TP(3) | 617.08 ± 84.07 | 92.47 | 2312.51 ± 243.28 | 3056.68 ± 314.25 | 1.96 |  |
| P³({2, 3}) | 562.25 ± 93.02 | 93.14 | 1763.16 ± 254.82 | 2796.50 ± 389.17 | 283.98 |  |
| Bayes mixture of the above | 23.08 ± 2.99 | 99.72 | 146.85 ± 11.26 |  | 288.60 |  |

