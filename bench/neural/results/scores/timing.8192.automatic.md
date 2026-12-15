### Time per symbol, 8192 symbols: automatic sequences: the first 8192 symbols of 12 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| Berlekamp-Massey | 2848.17 ± 549.45 | 65.23 | 5794.12 ± 1066.35 | 5886.93 ± 1054.97 | 4.02 |  |
| LZP | 155.42 ± 33.44 | 98.10 | 861.69 ± 174.70 | 1034.59 ± 205.29 | 0.73 |  |
| TP(2) | 972.42 ± 397.85 | 88.13 | 2834.13 ± 912.61 | 2967.74 ± 898.30 | 51.63 |  |
| TP(3) | 1293.00 ± 385.33 | 84.22 | 3792.42 ± 971.94 | 3899.52 ± 972.23 | 48.25 |  |
| P³({2, 3}) | 717.67 ± 196.09 | 91.24 | 2614.02 ± 650.36 | 2952.13 ± 704.03 | 120.12 |  |
| Bayes mixture of the above | 146.92 ± 36.07 | 98.21 | 799.42 ± 182.10 |  | 224.75 |  |

