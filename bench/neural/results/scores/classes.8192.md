### The classes, up to 8192: the first 256 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 34.48 ± 2.13 | 86.53 | 106.31 ± 4.42 | 117.85 ± 4.51 | 0.69 |  |
| TP(2) | 68.20 ± 2.59 | 73.36 | 178.13 ± 4.78 | 183.36 ± 4.75 | 47.92 |  |
| TP(3) | 66.97 ± 2.60 | 73.84 | 177.72 ± 4.79 | 181.06 ± 4.78 | 36.36 |  |
| P³({2, 3}) | 66.67 ± 2.70 | 73.96 | 171.42 ± 5.03 | 177.86 ± 4.95 | 335.84 |  |
| Berlekamp-Massey | 61.11 ± 2.94 | 76.13 | 139.24 ± 5.58 | 161.29 ± 5.51 | 2.50 |  |
| weighted majority of the five | 24.03 ± 1.25 | 90.61 | 91.02 ± 3.58 |  | 439.56 |  |
| Bayes mixture of the above | 24.64 ± 1.27 | 90.38 | 87.03 ± 3.55 |  | 423.30 |  |
| CTW, depth 24 (DeepMind) | 37.97 ± 2.11 | 85.17 | 110.31 ± 4.59 |  | 133.98 |  |
| Transformer S, a window of 256 | 36.41 ± 2.10 | 85.78 | 107.21 ± 5.06 |  | 6.65 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 143.5 | 135.5 | 72.9 | 65.8 | 61.4 | 167.9 |
| TP(2) | 170.8 | 206.1 | 114.4 | 227.6 | 158.8 | 201.6 |
| TP(3) | 169.2 | 213.3 | 116.1 | 224.7 | 171.5 | 179.3 |
| P³({2, 3}) | 179.2 | 199.5 | 110.4 | 218.4 | 172.1 | 155.1 |
| Berlekamp-Massey | 206.5 | 39.8 | 133.8 | 91.8 | 121.4 | 247.2 |
| weighted majority of the five | 142.6 | 45.0 | 71.9 | 73.0 | 67.2 | 152.7 |
| Bayes mixture of the above | 138.3 | 41.5 | 69.6 | 67.8 | 63.7 | 147.3 |
| CTW, depth 24 (DeepMind) | 137.7 | 151.9 | 64.4 | 100.0 | 53.7 | 166.8 |
| Transformer S, a window of 256 | 139.7 | 156.2 | 63.1 | 77.6 | 47.4 | 171.6 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 83.3 | 73.9 | 93.2 | 92.2 | 95.7 | 79.1 |
| TP(2) | 74.5 | 61.8 | 84.1 | 61.6 | 83.2 | 72.3 |
| TP(3) | 75.2 | 62.1 | 83.9 | 61.4 | 80.9 | 77.5 |
| P³({2, 3}) | 72.5 | 62.4 | 84.3 | 60.7 | 79.7 | 82.4 |
| Berlekamp-Massey | 61.7 | 96.8 | 75.9 | 87.1 | 79.6 | 54.9 |
| weighted majority of the five | 83.3 | 96.0 | 93.4 | 91.0 | 95.1 | 83.7 |
| Bayes mixture of the above | 82.4 | 95.9 | 93.1 | 91.2 | 94.9 | 83.7 |
| CTW, depth 24 (DeepMind) | 81.3 | 73.0 | 92.4 | 88.3 | 95.1 | 78.8 |
| Transformer S, a window of 256 | 81.7 | 75.2 | 92.3 | 90.8 | 94.8 | 78.2 |

### The classes, up to 8192: the first 1024 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| LZP | 71.28 ± 6.39 | 93.04 | 238.18 ± 13.97 | 282.12 ± 15.60 | 0.69 |  |
| TP(2) | 207.98 ± 9.88 | 79.69 | 575.98 ± 19.54 | 610.48 ± 19.74 | 47.92 |  |
| TP(3) | 201.41 ± 9.64 | 80.33 | 572.21 ± 19.44 | 600.96 ± 19.71 | 36.36 |  |
| P³({2, 3}) | 191.08 ± 10.16 | 81.34 | 527.62 ± 20.54 | 562.46 ± 20.49 | 335.84 |  |
| Berlekamp-Massey | 218.65 ± 12.50 | 78.65 | 451.18 ± 24.79 | 546.15 ± 24.74 | 2.50 |  |
| weighted majority of the five | 38.99 ± 2.56 | 96.19 | 178.95 ± 9.48 |  | 439.56 |  |
| Bayes mixture of the above | 39.54 ± 2.59 | 96.14 | 172.26 ± 9.36 |  | 423.30 |  |
| CTW, depth 24 (DeepMind) | 88.35 ± 7.04 | 91.37 | 266.07 ± 15.70 |  | 133.98 |  |
| Transformer S, a window of 256 | 113.93 ± 8.12 | 88.87 | 351.23 ± 20.16 |  | 6.65 | 6498 parameters |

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
| CTW, depth 24 (DeepMind) | 340.2 | 447.1 | 134.7 | 126.7 | 110.6 | 469.6 |
| Transformer S, a window of 256 | 497.8 | 565.4 | 207.2 | 167.3 | 149.0 | 558.2 |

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
| CTW, depth 24 (DeepMind) | 89.8 | 80.2 | 96.2 | 97.1 | 97.6 | 86.3 |
| Transformer S, a window of 256 | 84.8 | 78.0 | 93.8 | 96.2 | 96.0 | 83.4 |

### The classes, up to 8192: the first 4096 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 4096.00 ± 0.00 |  |  |  |
| LZP | 128.45 ± 16.70 | 96.86 | 474.40 ± 37.53 | 601.03 ± 44.22 | 0.69 |  |
| TP(2) | 611.78 ± 37.71 | 85.06 | 1734.35 ± 77.50 | 1919.64 ± 79.85 | 47.92 |  |
| TP(3) | 580.77 ± 35.60 | 85.82 | 1721.93 ± 75.07 | 1885.65 ± 77.63 | 36.36 |  |
| P³({2, 3}) | 488.35 ± 34.99 | 88.08 | 1435.22 ± 73.63 | 1618.44 ± 76.16 | 335.84 |  |
| Berlekamp-Massey | 847.17 ± 51.39 | 79.32 | 1606.23 ± 103.50 | 2023.91 ± 105.01 | 2.50 |  |
| weighted majority of the five | 55.58 ± 4.02 | 98.64 | 309.28 ± 18.61 |  | 439.56 |  |
| Bayes mixture of the above | 56.14 ± 4.06 | 98.63 | 300.85 ± 18.53 |  | 423.30 |  |
| CTW, depth 24 (DeepMind) | 186.94 ± 18.36 | 95.44 | 596.77 ± 43.50 |  | 133.98 |  |
| Transformer S, a window of 256 | 408.29 ± 31.89 | 90.03 | 1273.05 ± 79.09 |  | 6.65 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 |
| LZP | 668.3 | 645.2 | 240.9 | 113.3 | 175.9 | 1067.9 |
| TP(2) | 1895.8 | 2168.6 | 1562.8 | 1355.2 | 1217.3 | 2291.0 |
| TP(3) | 1961.5 | 2189.4 | 1574.1 | 1518.9 | 1366.5 | 1770.5 |
| P³({2, 3}) | 1710.4 | 2160.3 | 1366.1 | 1303.1 | 1426.9 | 612.1 |
| Berlekamp-Massey | 3202.2 | 74.6 | 1964.6 | 150.0 | 676.6 | 3679.1 |
| weighted majority of the five | 652.1 | 82.8 | 226.9 | 124.9 | 183.7 | 612.1 |
| Bayes mixture of the above | 644.1 | 75.2 | 222.1 | 115.1 | 178.2 | 596.4 |
| CTW, depth 24 (DeepMind) | 715.1 | 1027.0 | 288.0 | 152.8 | 292.1 | 1173.8 |
| Transformer S, a window of 256 | 1938.0 | 2197.6 | 778.4 | 524.5 | 555.8 | 1761.5 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 96.7 | 92.2 | 99.0 | 99.5 | 99.5 | 93.7 |
| TP(2) | 82.9 | 74.1 | 86.4 | 90.3 | 94.3 | 81.3 |
| TP(3) | 83.2 | 75.3 | 86.3 | 88.9 | 93.4 | 87.2 |
| P³({2, 3}) | 87.2 | 73.6 | 88.9 | 88.9 | 92.6 | 97.1 |
| Berlekamp-Massey | 61.5 | 99.8 | 76.4 | 99.2 | 83.3 | 55.3 |
| weighted majority of the five | 96.8 | 99.7 | 99.1 | 99.4 | 99.4 | 97.2 |
| Bayes mixture of the above | 96.7 | 99.7 | 99.1 | 99.4 | 99.4 | 97.2 |
| CTW, depth 24 (DeepMind) | 95.0 | 89.7 | 97.7 | 99.3 | 98.2 | 92.2 |
| Transformer S, a window of 256 | 85.4 | 78.6 | 94.2 | 97.6 | 96.2 | 87.2 |

### The classes, up to 8192: the first 8192 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| LZP | 171.03 ± 27.40 | 97.91 | 656.37 ± 59.15 | 851.39 ± 73.14 | 0.69 |  |
| TP(2) | 1063.08 ± 73.87 | 87.02 | 3012.92 ± 155.09 | 3385.89 ± 160.77 | 47.92 |  |
| TP(3) | 1001.55 ± 69.57 | 87.77 | 2983.58 ± 148.46 | 3317.08 ± 154.27 | 36.36 |  |
| P³({2, 3}) | 771.34 ± 65.14 | 90.58 | 2305.40 ± 140.03 | 2653.73 ± 145.49 | 335.84 |  |
| Berlekamp-Massey | 1663.70 ± 103.04 | 79.69 | 3109.30 ± 209.22 | 3940.76 ± 212.55 | 2.50 |  |
| weighted majority of the five | 64.29 ± 4.82 | 99.22 | 398.02 ± 24.51 |  | 439.56 |  |
| Bayes mixture of the above | 64.95 ± 4.88 | 99.21 | 388.51 ± 24.49 |  | 423.30 |  |
| CTW, depth 24 (DeepMind) | 277.99 ± 30.65 | 96.61 | 893.54 ± 71.19 |  | 133.98 |  |
| Transformer S, a window of 256 | 787.86 ± 63.33 | 90.38 | 2456.50 ± 156.36 |  | 6.65 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 |
| LZP | 897.5 | 880.5 | 310.8 | 140.9 | 227.9 | 1577.7 |
| TP(2) | 3516.0 | 3765.2 | 3062.2 | 1781.0 | 1915.6 | 4164.6 |
| TP(3) | 3601.8 | 3761.0 | 3118.3 | 2059.1 | 2199.7 | 3218.5 |
| P³({2, 3}) | 2749.5 | 3752.5 | 2686.5 | 1516.5 | 2250.6 | 757.1 |
| Berlekamp-Massey | 6372.5 | 93.0 | 3853.8 | 179.2 | 1032.4 | 7372.8 |
| weighted majority of the five | 876.3 | 104.2 | 290.7 | 154.1 | 237.7 | 758.2 |
| Bayes mixture of the above | 868.3 | 93.3 | 285.7 | 142.7 | 230.3 | 743.0 |
| CTW, depth 24 (DeepMind) | 1043.8 | 1481.7 | 456.9 | 165.7 | 520.9 | 1780.1 |
| Transformer S, a window of 256 | 3813.1 | 4373.3 | 1542.6 | 1000.8 | 1097.9 | 3119.9 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 98.0 | 94.5 | 99.4 | 99.8 | 99.7 | 95.7 |
| TP(2) | 84.0 | 77.5 | 86.7 | 94.2 | 95.9 | 83.0 |
| TP(3) | 84.6 | 78.6 | 86.3 | 93.1 | 95.1 | 88.4 |
| P³({2, 3}) | 90.1 | 77.2 | 89.1 | 94.1 | 94.7 | 98.4 |
| Berlekamp-Massey | 61.7 | 99.9 | 76.4 | 99.6 | 85.1 | 54.8 |
| weighted majority of the five | 98.0 | 99.9 | 99.5 | 99.7 | 99.7 | 98.4 |
| Bayes mixture of the above | 98.0 | 99.9 | 99.5 | 99.7 | 99.7 | 98.4 |
| CTW, depth 24 (DeepMind) | 96.3 | 92.8 | 98.0 | 99.6 | 98.3 | 94.3 |
| Transformer S, a window of 256 | 85.7 | 78.7 | 94.3 | 97.8 | 96.3 | 88.7 |

