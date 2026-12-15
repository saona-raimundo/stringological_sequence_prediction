### The classes, up to 1024: LZP and Berlekamp-Massey alone: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 36.96 ± 0.84 | 85.56 | 112.38 ± 1.74 | 124.56 ± 1.76 | 1.36 |  |
| Berlekamp-Massey | 62.67 ± 1.15 | 75.52 | 141.72 ± 2.14 | 163.86 ± 2.11 | 0.70 |  |
| Bayes mixture of the above | 28.36 ± 0.59 | 88.92 | 95.51 ± 1.54 |  | 2.06 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 145.1 | 142.0 | 87.7 | 64.5 | 62.5 | 176.7 |
| Berlekamp-Massey | 205.2 | 40.7 | 156.8 | 88.7 | 122.4 | 247.0 |
| Bayes mixture of the above | 145.5 | 41.1 | 88.4 | 65.2 | 63.5 | 177.7 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 83.1 | 73.0 | 91.5 | 92.3 | 95.6 | 77.6 |
| Berlekamp-Massey | 61.9 | 96.6 | 71.5 | 87.6 | 79.3 | 54.0 |
| Bayes mixture of the above | 81.9 | 96.0 | 91.0 | 91.7 | 95.1 | 76.4 |

### The classes, up to 1024: LZP and Berlekamp-Massey alone: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 512.00 ± 0.00 |  |  |  |
| LZP | 55.03 ± 1.55 | 89.25 | 172.61 ± 3.27 | 195.87 ± 3.37 | 1.36 |  |
| Berlekamp-Massey | 117.81 ± 2.40 | 76.99 | 250.99 ± 4.60 | 298.73 ± 4.51 | 0.70 |  |
| Bayes mixture of the above | 38.24 ± 0.95 | 92.53 | 140.58 ± 2.73 |  | 2.06 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 |
| LZP | 229.8 | 235.4 | 126.0 | 71.8 | 83.5 | 296.0 |
| Berlekamp-Massey | 406.4 | 47.1 | 303.5 | 96.7 | 188.9 | 486.6 |
| Bayes mixture of the above | 229.9 | 47.3 | 126.8 | 72.5 | 84.5 | 297.0 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 87.9 | 77.0 | 94.5 | 96.2 | 97.3 | 82.5 |
| Berlekamp-Massey | 61.7 | 98.3 | 71.4 | 93.8 | 80.7 | 54.0 |
| Bayes mixture of the above | 87.3 | 98.0 | 94.3 | 95.9 | 97.1 | 81.7 |

### The classes, up to 1024: LZP and Berlekamp-Massey alone: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| LZP | 79.27 ± 2.67 | 92.26 | 258.54 ± 5.79 | 302.87 ± 6.25 | 1.36 |  |
| Berlekamp-Massey | 226.06 ± 4.92 | 77.92 | 460.18 ± 9.63 | 557.02 ± 9.52 | 0.70 |  |
| Bayes mixture of the above | 51.32 ± 1.48 | 94.99 | 204.97 ± 4.61 |  | 2.06 |  |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| LZP | 345.5 | 367.1 | 174.8 | 83.8 | 108.7 | 483.1 |
| Berlekamp-Massey | 804.9 | 55.1 | 591.7 | 109.9 | 290.3 | 960.0 |
| Bayes mixture of the above | 345.4 | 55.2 | 175.5 | 84.5 | 109.7 | 484.1 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| LZP | 91.8 | 82.0 | 96.6 | 98.1 | 98.4 | 86.6 |
| Berlekamp-Massey | 61.7 | 99.2 | 71.7 | 96.9 | 81.7 | 54.2 |
| Bayes mixture of the above | 91.4 | 99.0 | 96.4 | 97.9 | 98.3 | 86.1 |

