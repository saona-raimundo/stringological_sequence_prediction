### Time per symbol, 8192 symbols: zipline sequences: the first 8192 symbols of 12 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| Berlekamp-Massey | 3805.92 ± 192.49 | 53.54 | 7616.29 ± 434.75 | 8017.65 ± 148.99 | 5.57 |  |
| LZP | 423.50 ± 90.10 | 94.83 | 1853.38 ± 322.89 | 2245.15 ± 370.80 | 1.07 |  |
| TP(2) | 1729.25 ± 290.05 | 78.89 | 4880.35 ± 602.66 | 5561.63 ± 612.90 | 73.15 |  |
| TP(3) | 1327.50 ± 289.09 | 83.80 | 3942.73 ± 606.44 | 4575.60 ± 732.34 | 38.04 |  |
| P³({2, 3}) | 153.83 ± 21.07 | 98.12 | 843.18 ± 97.48 | 1077.82 ± 124.77 | 16.39 |  |
| Bayes mixture of the above | 152.25 ± 20.99 | 98.14 | 845.50 ± 97.48 |  | 134.22 |  |

