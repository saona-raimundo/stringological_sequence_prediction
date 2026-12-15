### The classes, up to 8192: the predictors without P³: the first 256 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 34.48 ± 2.13 | 86.53 | 106.31 ± 4.42 | 117.85 ± 4.51 | 1.37 |  |
| TP(2) | 68.20 ± 2.59 | 73.36 | 178.13 ± 4.78 | 183.36 ± 4.75 | 92.79 |  |
| TP(3) | 66.97 ± 2.60 | 73.84 | 177.72 ± 4.79 | 181.06 ± 4.78 | 75.63 |  |
| Berlekamp-Massey | 61.11 ± 2.94 | 76.13 | 139.24 ± 5.58 | 161.29 ± 5.51 | 4.87 |  |
| Bayes mixture of the above | 25.41 ± 1.34 | 90.07 | 88.27 ± 3.65 |  | 174.66 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 143.5 | 135.5 | 72.9 | 65.8 | 61.4 | 167.9 |
| TP(2) | 170.8 | 206.1 | 114.4 | 227.6 | 158.8 | 201.6 |
| TP(3) | 169.2 | 213.3 | 116.1 | 224.7 | 171.5 | 179.3 |
| Berlekamp-Massey | 206.5 | 39.8 | 133.8 | 91.8 | 121.4 | 247.2 |
| Bayes mixture of the above | 138.4 | 41.2 | 69.9 | 67.5 | 63.3 | 155.7 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 83.3 | 73.9 | 93.2 | 92.2 | 95.7 | 79.1 |
| TP(2) | 74.5 | 61.8 | 84.1 | 61.6 | 83.2 | 72.3 |
| TP(3) | 75.2 | 62.1 | 83.9 | 61.4 | 80.9 | 77.5 |
| Berlekamp-Massey | 61.7 | 96.8 | 75.9 | 87.1 | 79.6 | 54.9 |
| Bayes mixture of the above | 82.5 | 95.9 | 93.2 | 91.0 | 95.0 | 81.6 |

### The classes, up to 8192: the predictors without P³: the first 1024 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| LZP | 71.28 ± 6.39 | 93.04 | 238.18 ± 13.97 | 282.12 ± 15.60 | 1.37 |  |
| TP(2) | 207.98 ± 9.88 | 79.69 | 575.98 ± 19.54 | 610.48 ± 19.74 | 92.79 |  |
| TP(3) | 201.41 ± 9.64 | 80.33 | 572.21 ± 19.44 | 600.96 ± 19.71 | 75.63 |  |
| Berlekamp-Massey | 218.65 ± 12.50 | 78.65 | 451.18 ± 24.79 | 546.15 ± 24.74 | 4.87 |  |
| Bayes mixture of the above | 44.90 ± 3.24 | 95.62 | 186.44 ± 10.92 |  | 174.66 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| LZP | 340.1 | 326.7 | 140.3 | 85.3 | 108.9 | 454.2 |
| TP(2) | 565.3 | 677.6 | 413.6 | 671.5 | 471.6 | 691.0 |
| TP(3) | 573.8 | 690.9 | 410.8 | 698.4 | 512.0 | 573.1 |
| Berlekamp-Massey | 810.0 | 53.8 | 500.7 | 113.9 | 285.5 | 966.7 |
| Bayes mixture of the above | 327.5 | 55.0 | 131.0 | 87.0 | 110.9 | 426.8 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 91.9 | 83.8 | 97.3 | 98.1 | 98.4 | 87.7 |
| TP(2) | 79.7 | 67.9 | 85.4 | 76.8 | 89.4 | 77.1 |
| TP(3) | 79.9 | 68.8 | 85.8 | 75.1 | 88.2 | 82.7 |
| Berlekamp-Massey | 61.7 | 99.2 | 76.3 | 96.8 | 82.4 | 55.1 |
| Bayes mixture of the above | 91.7 | 99.0 | 97.4 | 97.8 | 98.3 | 88.9 |

### The classes, up to 8192: the predictors without P³: the first 4096 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 4096.00 ± 0.00 |  |  |  |
| LZP | 128.45 ± 16.70 | 96.86 | 474.40 ± 37.53 | 601.03 ± 44.22 | 1.37 |  |
| TP(2) | 611.78 ± 37.71 | 85.06 | 1734.35 ± 77.50 | 1919.64 ± 79.85 | 92.79 |  |
| TP(3) | 580.77 ± 35.60 | 85.82 | 1721.93 ± 75.07 | 1885.65 ± 77.63 | 75.63 |  |
| Berlekamp-Massey | 847.17 ± 51.39 | 79.32 | 1606.23 ± 103.50 | 2023.91 ± 105.01 | 4.87 |  |
| Bayes mixture of the above | 75.51 ± 6.95 | 98.16 | 366.24 ± 27.09 |  | 174.66 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 |
| LZP | 668.3 | 645.2 | 240.9 | 113.3 | 175.9 | 1067.9 |
| TP(2) | 1895.8 | 2168.6 | 1562.8 | 1355.2 | 1217.3 | 2291.0 |
| TP(3) | 1961.5 | 2189.4 | 1574.1 | 1518.9 | 1366.5 | 1770.5 |
| Berlekamp-Massey | 3202.2 | 74.6 | 1964.6 | 150.0 | 676.6 | 3679.1 |
| Bayes mixture of the above | 644.4 | 74.9 | 223.0 | 114.8 | 177.8 | 1013.4 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 96.7 | 92.2 | 99.0 | 99.5 | 99.5 | 93.7 |
| TP(2) | 82.9 | 74.1 | 86.4 | 90.3 | 94.3 | 81.3 |
| TP(3) | 83.2 | 75.3 | 86.3 | 88.9 | 93.4 | 87.2 |
| Berlekamp-Massey | 61.5 | 99.8 | 76.4 | 99.2 | 83.3 | 55.3 |
| Bayes mixture of the above | 96.7 | 99.7 | 99.1 | 99.4 | 99.4 | 94.2 |

### The classes, up to 8192: the predictors without P³: the first 8192 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| LZP | 171.03 ± 27.40 | 97.91 | 656.37 ± 59.15 | 851.39 ± 73.14 | 1.37 |  |
| TP(2) | 1063.08 ± 73.87 | 87.02 | 3012.92 ± 155.09 | 3385.89 ± 160.77 | 92.79 |  |
| TP(3) | 1001.55 ± 69.57 | 87.77 | 2983.58 ± 148.46 | 3317.08 ± 154.27 | 75.63 |  |
| Berlekamp-Massey | 1663.70 ± 103.04 | 79.69 | 3109.30 ± 209.22 | 3940.76 ± 212.55 | 4.87 |  |
| Bayes mixture of the above | 96.93 ± 9.99 | 98.82 | 509.37 ± 41.39 |  | 174.66 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 |
| LZP | 897.5 | 880.5 | 310.8 | 140.9 | 227.9 | 1577.7 |
| TP(2) | 3516.0 | 3765.2 | 3062.2 | 1781.0 | 1915.6 | 4164.6 |
| TP(3) | 3601.8 | 3761.0 | 3118.3 | 2059.1 | 2199.7 | 3218.5 |
| Berlekamp-Massey | 6372.5 | 93.0 | 3853.8 | 179.2 | 1032.4 | 7372.8 |
| Bayes mixture of the above | 868.8 | 93.0 | 286.6 | 142.4 | 229.9 | 1513.8 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 98.0 | 94.5 | 99.4 | 99.8 | 99.7 | 95.7 |
| TP(2) | 84.0 | 77.5 | 86.7 | 94.2 | 95.9 | 83.0 |
| TP(3) | 84.6 | 78.6 | 86.3 | 93.1 | 95.1 | 88.4 |
| Berlekamp-Massey | 61.7 | 99.9 | 76.4 | 99.6 | 85.1 | 54.8 |
| Bayes mixture of the above | 98.0 | 99.9 | 99.5 | 99.7 | 99.7 | 95.9 |

