### Time per symbol, 1024 symbols: the first 1024 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| LZP | 71.28 ± 6.39 | 93.04 | 238.18 ± 13.97 | 282.12 ± 15.60 | 0.64 |  |
| TP(2) | 207.98 ± 9.88 | 79.69 | 575.98 ± 19.54 | 610.48 ± 19.74 | 2.43 |  |
| TP(3) | 201.41 ± 9.64 | 80.33 | 572.21 ± 19.44 | 600.96 ± 19.71 | 2.01 |  |
| P³({2, 3}) | 191.08 ± 10.16 | 81.34 | 527.62 ± 20.54 | 562.46 ± 20.49 | 63.71 |  |
| Berlekamp-Massey | 218.65 ± 12.50 | 78.65 | 451.18 ± 24.79 | 546.15 ± 24.74 | 0.33 |  |
| weighted majority of the five | 38.99 ± 2.56 | 96.19 | 178.95 ± 9.48 |  | 72.47 |  |
| Bayes mixture of the above | 39.54 ± 2.59 | 96.14 | 172.26 ± 9.36 |  | 69.11 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| LZP | 340.1 | 326.7 | 140.3 | 85.3 | 108.9 | 454.2 |
| TP(2) | 565.3 | 677.6 | 413.6 | 671.5 | 471.6 | 691.0 |
| TP(3) | 573.8 | 690.9 | 410.8 | 698.4 | 512.0 | 573.1 |
| P³({2, 3}) | 580.0 | 662.2 | 371.2 | 687.7 | 527.1 | 349.6 |
| Berlekamp-Massey | 810.0 | 53.8 | 500.7 | 113.9 | 285.5 | 966.7 |
| weighted majority of the five | 333.4 | 60.5 | 134.0 | 94.1 | 116.2 | 350.4 |
| Bayes mixture of the above | 327.3 | 55.3 | 130.5 | 87.3 | 111.2 | 336.0 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 91.9 | 83.8 | 97.3 | 98.1 | 98.4 | 87.7 |
| TP(2) | 79.7 | 67.9 | 85.4 | 76.8 | 89.4 | 77.1 |
| TP(3) | 79.9 | 68.8 | 85.8 | 75.1 | 88.2 | 82.7 |
| P³({2, 3}) | 80.5 | 68.4 | 87.5 | 71.5 | 87.0 | 92.0 |
| Berlekamp-Massey | 61.7 | 99.2 | 76.3 | 96.8 | 82.4 | 55.1 |
| weighted majority of the five | 92.0 | 99.0 | 97.5 | 97.8 | 98.3 | 92.2 |
| Bayes mixture of the above | 91.7 | 99.0 | 97.4 | 97.8 | 98.2 | 92.3 |

