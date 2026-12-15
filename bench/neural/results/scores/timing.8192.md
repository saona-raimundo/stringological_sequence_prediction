### Time per symbol, 8192 symbols: the first 8192 symbols of 50 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| LZP | 234.58 ± 89.21 | 97.14 | 843.36 ± 196.13 | 1033.39 ± 217.29 | 0.69 |  |
| TP(2) | 1190.06 ± 183.42 | 85.47 | 3273.97 ± 404.43 | 3709.15 ± 419.79 | 50.89 |  |
| TP(3) | 988.94 ± 166.66 | 87.93 | 2913.99 ± 364.68 | 3304.71 ± 387.92 | 35.29 |  |
| P³({2, 3}) | 743.20 ± 155.58 | 90.93 | 2176.31 ± 344.38 | 2567.87 ± 371.60 | 358.54 |  |
| Berlekamp-Massey | 1696.64 ± 267.64 | 79.29 | 3339.75 ± 536.07 | 3835.45 ± 532.37 | 2.38 |  |
| weighted majority of the five | 70.00 ± 12.21 | 99.15 | 421.77 ± 62.74 |  | 462.71 |  |
| Bayes mixture of the above | 70.42 ± 12.26 | 99.14 | 411.83 ± 62.62 |  | 447.79 |  |
| CTW, depth 24 (DeepMind) | 327.18 ± 89.12 | 96.01 | 1034.55 ± 209.10 |  | 111.87 |  |
| Transformer S, not trained, a window of 256 | 3892.20 ± 102.81 | 52.49 | 8784.22 ± 123.84 |  | 6.81 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 6 | 11 | 9 | 8 | 7 | 9 |
| uniform distribution | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 |
| LZP | 1021.3 | 989.5 | 365.0 | 131.4 | 221.8 | 2140.8 |
| TP(2) | 5280.1 | 2759.9 | 3305.0 | 1696.6 | 1850.5 | 5043.1 |
| TP(3) | 3076.2 | 2755.9 | 3448.1 | 1814.0 | 1938.6 | 4201.4 |
| P³({2, 3}) | 3549.8 | 2753.3 | 2536.1 | 1405.1 | 2126.6 | 919.9 |
| Berlekamp-Massey | 6835.4 | 85.8 | 4824.6 | 167.6 | 1040.9 | 8109.2 |
| weighted majority of the five | 1028.6 | 93.9 | 293.7 | 146.7 | 231.2 | 938.7 |
| Bayes mixture of the above | 1023.2 | 84.2 | 287.8 | 133.4 | 224.1 | 922.2 |
| CTW, depth 24 (DeepMind) | 1256.6 | 1261.8 | 459.9 | 152.9 | 467.2 | 2408.3 |
| Transformer S, not trained, a window of 256 | 8885.1 | 9093.4 | 8541.5 | 8558.7 | 8997.9 | 8616.0 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 6 | 11 | 9 | 8 | 7 | 9 |
| LZP | 97.8 | 94.2 | 99.3 | 99.8 | 99.7 | 93.8 |
| TP(2) | 73.5 | 83.8 | 85.7 | 94.3 | 96.0 | 79.2 |
| TP(3) | 88.6 | 84.2 | 83.8 | 93.9 | 95.7 | 84.8 |
| P³({2, 3}) | 87.4 | 83.3 | 89.4 | 94.4 | 94.9 | 97.9 |
| Berlekamp-Massey | 58.2 | 99.9 | 71.8 | 99.6 | 88.5 | 50.4 |
| weighted majority of the five | 97.7 | 99.9 | 99.5 | 99.7 | 99.7 | 97.9 |
| Bayes mixture of the above | 97.7 | 99.9 | 99.5 | 99.7 | 99.7 | 97.9 |
| CTW, depth 24 (DeepMind) | 95.8 | 93.6 | 97.8 | 99.6 | 98.7 | 92.0 |
| Transformer S, not trained, a window of 256 | 51.9 | 49.4 | 54.7 | 54.7 | 50.8 | 53.7 |

