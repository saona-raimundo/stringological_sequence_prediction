### The classes, up to 8192: LZP and Berlekamp-Massey alone: the first 256 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 34.48 ± 2.13 | 86.53 | 106.31 ± 4.42 | 117.85 ± 4.51 | 1.39 |  |
| Berlekamp-Massey | 61.11 ± 2.94 | 76.13 | 139.24 ± 5.58 | 161.29 ± 5.51 | 4.94 |  |
| Bayes mixture of the above | 26.74 ± 1.48 | 89.56 | 91.44 ± 3.88 |  | 6.33 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 143.5 | 135.5 | 72.9 | 65.8 | 61.4 | 167.9 |
| Berlekamp-Massey | 206.5 | 39.8 | 133.8 | 91.8 | 121.4 | 247.2 |
| Bayes mixture of the above | 144.3 | 40.2 | 73.5 | 66.6 | 62.3 | 168.9 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 83.3 | 73.9 | 93.2 | 92.2 | 95.7 | 79.1 |
| Berlekamp-Massey | 61.7 | 96.8 | 75.9 | 87.1 | 79.6 | 54.9 |
| Bayes mixture of the above | 82.1 | 96.1 | 92.9 | 91.6 | 95.2 | 78.1 |

### The classes, up to 8192: LZP and Berlekamp-Massey alone: the first 1024 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| LZP | 71.28 ± 6.39 | 93.04 | 238.18 ± 13.97 | 282.12 ± 15.60 | 1.39 |  |
| Berlekamp-Massey | 218.65 ± 12.50 | 78.65 | 451.18 ± 24.79 | 546.15 ± 24.74 | 4.94 |  |
| Bayes mixture of the above | 47.79 ± 3.63 | 95.33 | 194.34 ± 11.49 |  | 6.33 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| LZP | 340.1 | 326.7 | 140.3 | 85.3 | 108.9 | 454.2 |
| Berlekamp-Massey | 810.0 | 53.8 | 500.7 | 113.9 | 285.5 | 966.7 |
| Bayes mixture of the above | 341.0 | 54.0 | 140.9 | 86.1 | 109.9 | 455.2 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 91.9 | 83.8 | 97.3 | 98.1 | 98.4 | 87.7 |
| Berlekamp-Massey | 61.7 | 99.2 | 76.3 | 96.8 | 82.4 | 55.1 |
| Bayes mixture of the above | 91.6 | 99.0 | 97.2 | 97.9 | 98.3 | 87.2 |

### The classes, up to 8192: LZP and Berlekamp-Massey alone: the first 4096 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 4096.00 ± 0.00 |  |  |  |
| LZP | 128.45 ± 16.70 | 96.86 | 474.40 ± 37.53 | 601.03 ± 44.22 | 1.39 |  |
| Berlekamp-Massey | 847.17 ± 51.39 | 79.32 | 1606.23 ± 103.50 | 2023.91 ± 105.01 | 4.94 |  |
| Bayes mixture of the above | 80.17 ± 7.52 | 98.04 | 381.75 ± 28.08 |  | 6.33 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 |
| LZP | 668.3 | 645.2 | 240.9 | 113.3 | 175.9 | 1067.9 |
| Berlekamp-Massey | 3202.2 | 74.6 | 1964.6 | 150.0 | 676.6 | 3679.1 |
| Bayes mixture of the above | 669.2 | 73.9 | 241.5 | 113.8 | 176.8 | 1068.9 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 96.7 | 92.2 | 99.0 | 99.5 | 99.5 | 93.7 |
| Berlekamp-Massey | 61.5 | 99.8 | 76.4 | 99.2 | 83.3 | 55.3 |
| Bayes mixture of the above | 96.7 | 99.8 | 99.0 | 99.5 | 99.4 | 93.5 |

### The classes, up to 8192: LZP and Berlekamp-Massey alone: the first 8192 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| LZP | 171.03 ± 27.40 | 97.91 | 656.37 ± 59.15 | 851.39 ± 73.14 | 1.39 |  |
| Berlekamp-Massey | 1663.70 ± 103.04 | 79.69 | 3109.30 ± 209.22 | 3940.76 ± 212.55 | 4.94 |  |
| Bayes mixture of the above | 101.95 ± 10.50 | 98.76 | 528.25 ± 42.16 |  | 6.33 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 |
| LZP | 897.5 | 880.5 | 310.8 | 140.9 | 227.9 | 1577.7 |
| Berlekamp-Massey | 6372.5 | 93.0 | 3853.8 | 179.2 | 1032.4 | 7372.8 |
| Bayes mixture of the above | 898.4 | 92.0 | 311.4 | 141.4 | 228.9 | 1578.7 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| LZP | 98.0 | 94.5 | 99.4 | 99.8 | 99.7 | 95.7 |
| Berlekamp-Massey | 61.7 | 99.9 | 76.4 | 99.6 | 85.1 | 54.8 |
| Bayes mixture of the above | 98.0 | 99.9 | 99.4 | 99.7 | 99.7 | 95.6 |

