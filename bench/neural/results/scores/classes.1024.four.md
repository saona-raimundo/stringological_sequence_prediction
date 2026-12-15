### The classes, up to 1024: the predictors without P³: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 36.96 ± 0.84 | 85.56 | 112.38 ± 1.74 | 124.56 ± 1.76 | 1.40 |  |
| TP(2) | 71.53 ± 1.02 | 72.06 | 183.40 ± 1.82 | 187.93 ± 1.81 | 5.36 |  |
| TP(3) | 70.75 ± 0.99 | 72.36 | 185.03 ± 1.80 | 188.35 ± 1.79 | 4.61 |  |
| Berlekamp-Massey | 62.67 ± 1.15 | 75.52 | 141.72 ± 2.14 | 163.86 ± 2.11 | 0.70 |  |
| Bayes mixture of the above | 26.85 ± 0.54 | 89.51 | 92.22 ± 1.45 |  | 12.07 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 145.1 | 142.0 | 87.7 | 64.5 | 62.5 | 176.7 |
| TP(2) | 170.8 | 213.4 | 139.6 | 216.6 | 159.1 | 201.9 |
| TP(3) | 177.1 | 219.9 | 139.3 | 222.9 | 165.5 | 185.5 |
| Berlekamp-Massey | 205.2 | 40.7 | 156.8 | 88.7 | 122.4 | 247.0 |
| Bayes mixture of the above | 138.5 | 42.1 | 87.3 | 66.2 | 64.2 | 162.5 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 83.1 | 73.0 | 91.5 | 92.3 | 95.6 | 77.6 |
| TP(2) | 74.9 | 59.6 | 79.7 | 63.1 | 83.0 | 71.8 |
| TP(3) | 74.3 | 60.5 | 79.7 | 62.0 | 81.9 | 75.7 |
| Berlekamp-Massey | 61.9 | 96.6 | 71.5 | 87.6 | 79.3 | 54.0 |
| Bayes mixture of the above | 82.7 | 95.9 | 90.9 | 91.5 | 94.9 | 80.2 |

### The classes, up to 1024: the predictors without P³: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 512.00 ± 0.00 |  |  |  |
| LZP | 55.03 ± 1.55 | 89.25 | 172.61 ± 3.27 | 195.87 ± 3.37 | 1.40 |  |
| TP(2) | 126.30 ± 2.01 | 75.33 | 333.41 ± 3.74 | 346.37 ± 3.73 | 5.36 |  |
| TP(3) | 124.76 ± 1.97 | 75.63 | 336.20 ± 3.72 | 346.21 ± 3.70 | 4.61 |  |
| Berlekamp-Massey | 117.81 ± 2.40 | 76.99 | 250.99 ± 4.60 | 298.73 ± 4.51 | 0.70 |  |
| Bayes mixture of the above | 35.87 ± 0.86 | 92.99 | 134.81 ± 2.57 |  | 12.07 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 |
| LZP | 229.8 | 235.4 | 126.0 | 71.8 | 83.5 | 296.0 |
| TP(2) | 312.0 | 392.9 | 261.5 | 387.6 | 276.1 | 373.2 |
| TP(3) | 326.2 | 399.3 | 262.4 | 410.1 | 288.1 | 332.3 |
| Berlekamp-Massey | 406.4 | 47.1 | 303.5 | 96.7 | 188.9 | 486.6 |
| Bayes mixture of the above | 219.7 | 48.3 | 124.6 | 73.5 | 85.3 | 270.7 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 87.9 | 77.0 | 94.5 | 96.2 | 97.3 | 82.5 |
| TP(2) | 77.4 | 62.7 | 81.2 | 69.6 | 86.5 | 74.3 |
| TP(3) | 77.0 | 63.9 | 81.0 | 67.4 | 85.6 | 78.7 |
| Berlekamp-Massey | 61.7 | 98.3 | 71.4 | 93.8 | 80.7 | 54.0 |
| Bayes mixture of the above | 87.6 | 97.9 | 94.2 | 95.7 | 97.0 | 84.5 |

### The classes, up to 1024: the predictors without P³: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| LZP | 79.27 ± 2.67 | 92.26 | 258.54 ± 5.79 | 302.87 ± 6.25 | 1.40 |  |
| TP(2) | 219.76 ± 3.92 | 78.54 | 595.68 ± 7.55 | 630.66 ± 7.62 | 5.36 |  |
| TP(3) | 215.03 ± 3.79 | 79.00 | 599.10 ± 7.45 | 628.82 ± 7.51 | 4.61 |  |
| Berlekamp-Massey | 226.06 ± 4.92 | 77.92 | 460.18 ± 9.63 | 557.02 ± 9.52 | 0.70 |  |
| Bayes mixture of the above | 47.77 ± 1.34 | 95.33 | 195.85 ± 4.35 |  | 12.07 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| LZP | 345.5 | 367.1 | 174.8 | 83.8 | 108.7 | 483.1 |
| TP(2) | 571.1 | 715.8 | 495.2 | 642.3 | 467.3 | 688.9 |
| TP(3) | 598.2 | 723.6 | 500.9 | 689.2 | 489.2 | 596.6 |
| Berlekamp-Massey | 804.9 | 55.1 | 591.7 | 109.9 | 290.3 | 960.0 |
| Bayes mixture of the above | 330.5 | 56.2 | 171.9 | 85.4 | 110.6 | 442.8 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 91.8 | 82.0 | 96.6 | 98.1 | 98.4 | 86.6 |
| TP(2) | 79.4 | 65.9 | 82.3 | 77.3 | 89.5 | 76.5 |
| TP(3) | 79.4 | 67.1 | 82.0 | 75.5 | 88.8 | 81.1 |
| Berlekamp-Massey | 61.7 | 99.2 | 71.7 | 96.9 | 81.7 | 54.2 |
| Bayes mixture of the above | 91.7 | 99.0 | 96.4 | 97.9 | 98.3 | 88.2 |

