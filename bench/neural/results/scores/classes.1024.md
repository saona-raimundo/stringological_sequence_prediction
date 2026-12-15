### The classes, up to 1024: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 36.96 ± 0.84 | 85.56 | 112.38 ± 1.74 | 124.56 ± 1.76 | 0.70 |  |
| TP(2) | 71.53 ± 1.02 | 72.06 | 183.40 ± 1.82 | 187.93 ± 1.81 | 2.80 |  |
| TP(3) | 70.75 ± 0.99 | 72.36 | 185.03 ± 1.80 | 188.35 ± 1.79 | 2.37 |  |
| P³({2, 3}) | 70.08 ± 1.03 | 72.63 | 178.46 ± 1.89 | 184.60 ± 1.85 | 73.03 |  |
| Berlekamp-Massey | 62.67 ± 1.15 | 75.52 | 141.72 ± 2.14 | 163.86 ± 2.11 | 0.37 |  |
| weighted majority of the five | 25.43 ± 0.50 | 90.07 | 94.70 ± 1.40 |  | 82.68 |  |
| Bayes mixture of the above | 25.98 ± 0.51 | 89.85 | 90.53 ± 1.39 |  | 79.26 |  |
| CTW, depth 24 (DeepMind) | 40.62 ± 0.84 | 84.13 | 115.96 ± 1.79 |  | 149.71 |  |
| Transformer S, the whole sequence | 38.90 ± 0.83 | 84.80 | 112.82 ± 1.98 |  | 15.34 | 6498 parameters |
| Transformer S, a window of 256 | 38.90 ± 0.83 | 84.80 | 112.82 ± 1.98 |  | 5.56 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 145.1 | 142.0 | 87.7 | 64.5 | 62.5 | 176.7 |
| TP(2) | 170.8 | 213.4 | 139.6 | 216.6 | 159.1 | 201.9 |
| TP(3) | 177.1 | 219.9 | 139.3 | 222.9 | 165.5 | 185.5 |
| P³({2, 3}) | 179.2 | 210.1 | 139.2 | 209.3 | 170.2 | 161.7 |
| Berlekamp-Massey | 205.2 | 40.7 | 156.8 | 88.7 | 122.4 | 247.0 |
| weighted majority of the five | 142.4 | 46.1 | 90.1 | 72.2 | 68.6 | 155.8 |
| Bayes mixture of the above | 138.5 | 42.4 | 87.2 | 66.5 | 64.5 | 151.0 |
| CTW, depth 24 (DeepMind) | 137.5 | 160.1 | 75.4 | 97.2 | 54.7 | 175.2 |
| Transformer S, the whole sequence | 140.7 | 163.2 | 75.3 | 74.9 | 48.1 | 179.1 |
| Transformer S, a window of 256 | 140.7 | 163.2 | 75.3 | 74.9 | 48.1 | 179.1 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 83.1 | 73.0 | 91.5 | 92.3 | 95.6 | 77.6 |
| TP(2) | 74.9 | 59.6 | 79.7 | 63.1 | 83.0 | 71.8 |
| TP(3) | 74.3 | 60.5 | 79.7 | 62.0 | 81.9 | 75.7 |
| P³({2, 3}) | 73.4 | 60.3 | 78.8 | 62.4 | 79.8 | 81.3 |
| Berlekamp-Massey | 61.9 | 96.6 | 71.5 | 87.6 | 79.3 | 54.0 |
| weighted majority of the five | 83.3 | 95.8 | 91.2 | 91.2 | 95.0 | 82.9 |
| Bayes mixture of the above | 82.6 | 95.8 | 90.8 | 91.4 | 94.9 | 82.6 |
| CTW, depth 24 (DeepMind) | 81.6 | 71.2 | 91.0 | 88.5 | 95.1 | 77.0 |
| Transformer S, the whole sequence | 81.6 | 73.5 | 90.6 | 91.0 | 94.9 | 76.8 |
| Transformer S, a window of 256 | 81.6 | 73.5 | 90.6 | 91.0 | 94.9 | 76.8 |

### The classes, up to 1024: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 512.00 ± 0.00 |  |  |  |
| LZP | 55.03 ± 1.55 | 89.25 | 172.61 ± 3.27 | 195.87 ± 3.37 | 0.70 |  |
| TP(2) | 126.30 ± 2.01 | 75.33 | 333.41 ± 3.74 | 346.37 ± 3.73 | 2.80 |  |
| TP(3) | 124.76 ± 1.97 | 75.63 | 336.20 ± 3.72 | 346.21 ± 3.70 | 2.37 |  |
| P³({2, 3}) | 120.27 ± 2.06 | 76.51 | 316.25 ± 3.87 | 331.72 ± 3.80 | 73.03 |  |
| Berlekamp-Massey | 117.81 ± 2.40 | 76.99 | 250.99 ± 4.60 | 298.73 ± 4.51 | 0.37 |  |
| weighted majority of the five | 32.93 ± 0.74 | 93.57 | 134.93 ± 2.40 |  | 82.68 |  |
| Bayes mixture of the above | 33.49 ± 0.75 | 93.46 | 129.73 ± 2.38 |  | 79.26 |  |
| CTW, depth 24 (DeepMind) | 62.14 ± 1.56 | 87.86 | 181.39 ± 3.39 |  | 149.71 |  |
| Transformer S, the whole sequence | 114.76 ± 1.56 | 77.59 | 369.98 ± 3.87 |  | 15.34 | 6498 parameters |
| Transformer S, a window of 256 | 67.17 ± 1.65 | 86.88 | 200.19 ± 3.98 |  | 5.56 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 |
| LZP | 229.8 | 235.4 | 126.0 | 71.8 | 83.5 | 296.0 |
| TP(2) | 312.0 | 392.9 | 261.5 | 387.6 | 276.1 | 373.2 |
| TP(3) | 326.2 | 399.3 | 262.4 | 410.1 | 288.1 | 332.3 |
| P³({2, 3}) | 325.2 | 383.3 | 254.7 | 380.7 | 297.5 | 253.3 |
| Berlekamp-Massey | 406.4 | 47.1 | 303.5 | 96.7 | 188.9 | 486.6 |
| weighted majority of the five | 225.0 | 52.8 | 127.8 | 79.9 | 90.3 | 245.8 |
| Bayes mixture of the above | 219.7 | 48.6 | 124.4 | 73.8 | 85.7 | 238.1 |
| CTW, depth 24 (DeepMind) | 223.9 | 276.2 | 109.5 | 110.5 | 75.7 | 299.0 |
| Transformer S, the whole sequence | 374.9 | 483.6 | 249.4 | 426.4 | 275.6 | 413.6 |
| Transformer S, a window of 256 | 261.1 | 306.5 | 131.6 | 103.3 | 82.7 | 322.9 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 87.9 | 77.0 | 94.5 | 96.2 | 97.3 | 82.5 |
| TP(2) | 77.4 | 62.7 | 81.2 | 69.6 | 86.5 | 74.3 |
| TP(3) | 77.0 | 63.9 | 81.0 | 67.4 | 85.6 | 78.7 |
| P³({2, 3}) | 77.2 | 63.8 | 81.2 | 66.3 | 84.0 | 86.7 |
| Berlekamp-Massey | 61.7 | 98.3 | 71.4 | 93.8 | 80.7 | 54.0 |
| weighted majority of the five | 88.0 | 97.9 | 94.4 | 95.6 | 97.1 | 87.7 |
| Bayes mixture of the above | 87.6 | 97.9 | 94.2 | 95.7 | 97.0 | 87.6 |
| CTW, depth 24 (DeepMind) | 85.8 | 75.2 | 93.7 | 94.2 | 96.7 | 81.3 |
| Transformer S, the whole sequence | 76.3 | 66.5 | 85.7 | 77.3 | 86.3 | 73.2 |
| Transformer S, a window of 256 | 83.5 | 75.5 | 91.9 | 94.6 | 95.6 | 79.8 |

### The classes, up to 1024: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| LZP | 79.27 ± 2.67 | 92.26 | 258.54 ± 5.79 | 302.87 ± 6.25 | 0.70 |  |
| TP(2) | 219.76 ± 3.92 | 78.54 | 595.68 ± 7.55 | 630.66 ± 7.62 | 2.80 |  |
| TP(3) | 215.03 ± 3.79 | 79.00 | 599.10 ± 7.45 | 628.82 ± 7.51 | 2.37 |  |
| P³({2, 3}) | 201.77 ± 3.98 | 80.30 | 550.69 ± 7.84 | 586.65 ± 7.76 | 73.03 |  |
| Berlekamp-Massey | 226.06 ± 4.92 | 77.92 | 460.18 ± 9.63 | 557.02 ± 9.52 | 0.37 |  |
| weighted majority of the five | 41.31 ± 1.02 | 95.97 | 187.51 ± 3.75 |  | 82.68 |  |
| Bayes mixture of the above | 41.90 ± 1.03 | 95.91 | 180.98 ± 3.72 |  | 79.26 |  |
| CTW, depth 24 (DeepMind) | 95.53 ± 2.86 | 90.67 | 282.74 ± 6.29 |  | 149.71 |  |
| Transformer S, the whole sequence | 310.65 ± 3.44 | 69.66 | 959.02 ± 9.58 |  | 15.34 | 6498 parameters |
| Transformer S, a window of 256 | 122.20 ± 3.28 | 88.07 | 369.97 ± 7.96 |  | 5.56 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| LZP | 345.5 | 367.1 | 174.8 | 83.8 | 108.7 | 483.1 |
| TP(2) | 571.1 | 715.8 | 495.2 | 642.3 | 467.3 | 688.9 |
| TP(3) | 598.2 | 723.6 | 500.9 | 689.2 | 489.2 | 596.6 |
| P³({2, 3}) | 583.1 | 697.9 | 474.9 | 661.8 | 512.1 | 366.5 |
| Berlekamp-Massey | 804.9 | 55.1 | 591.7 | 109.9 | 290.3 | 960.0 |
| weighted majority of the five | 336.7 | 62.1 | 175.8 | 92.7 | 116.7 | 359.9 |
| Bayes mixture of the above | 330.4 | 56.5 | 171.7 | 85.7 | 110.9 | 349.2 |
| CTW, depth 24 (DeepMind) | 344.3 | 473.2 | 155.8 | 123.4 | 110.3 | 498.2 |
| Transformer S, the whole sequence | 884.2 | 1148.8 | 630.8 | 1165.3 | 790.8 | 1144.5 |
| Transformer S, a window of 256 | 499.6 | 592.9 | 241.9 | 160.0 | 152.2 | 584.2 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 91.8 | 82.0 | 96.6 | 98.1 | 98.4 | 86.6 |
| TP(2) | 79.4 | 65.9 | 82.3 | 77.3 | 89.5 | 76.5 |
| TP(3) | 79.4 | 67.1 | 82.0 | 75.5 | 88.8 | 81.1 |
| P³({2, 3}) | 80.7 | 66.8 | 83.0 | 72.9 | 87.4 | 91.4 |
| Berlekamp-Massey | 61.7 | 99.2 | 71.7 | 96.9 | 81.7 | 54.2 |
| weighted majority of the five | 91.9 | 99.0 | 96.5 | 97.8 | 98.3 | 91.9 |
| Bayes mixture of the above | 91.6 | 98.9 | 96.4 | 97.9 | 98.2 | 91.8 |
| CTW, depth 24 (DeepMind) | 89.7 | 78.9 | 95.6 | 97.1 | 97.5 | 85.1 |
| Transformer S, the whole sequence | 71.4 | 59.4 | 81.0 | 65.5 | 76.8 | 63.7 |
| Transformer S, a window of 256 | 84.5 | 76.5 | 92.7 | 96.4 | 96.0 | 82.1 |

