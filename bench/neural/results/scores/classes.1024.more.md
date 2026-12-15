### The classes, up to 1024: other seeds, and a longer run: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 38.90 ± 0.83 | 84.80 | 112.82 ± 1.98 |  | 5.56 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 37.96 ± 0.83 | 85.17 | 106.53 ± 1.93 |  | 7.45 | 6498 parameters |
| Transformer S, seed 2, a window of 256 | 38.67 ± 0.83 | 84.90 | 111.20 ± 1.97 |  | 6.59 | 6498 parameters |
| Transformer S, seed 3, a window of 256 | 38.21 ± 0.83 | 85.07 | 107.49 ± 1.94 |  | 5.92 | 6498 parameters |
| Transformer S, twice as long, a window of 256 | 37.57 ± 0.83 | 85.33 | 105.30 ± 1.94 |  | 5.88 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| Transformer S, seed 0, a window of 256 | 140.7 | 163.2 | 75.3 | 74.9 | 48.1 | 179.1 |
| Transformer S, seed 1, a window of 256 | 137.2 | 151.4 | 73.2 | 60.0 | 46.0 | 175.7 |
| Transformer S, seed 2, a window of 256 | 140.9 | 160.0 | 75.2 | 71.2 | 47.4 | 176.8 |
| Transformer S, seed 3, a window of 256 | 138.0 | 153.9 | 73.4 | 63.0 | 46.8 | 174.1 |
| Transformer S, twice as long, a window of 256 | 136.0 | 150.4 | 71.8 | 57.3 | 44.1 | 176.5 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| Transformer S, seed 0, a window of 256 | 81.6 | 73.5 | 90.6 | 91.0 | 94.9 | 76.8 |
| Transformer S, seed 1, a window of 256 | 82.1 | 73.8 | 91.0 | 91.7 | 95.0 | 77.1 |
| Transformer S, seed 2, a window of 256 | 81.9 | 73.5 | 90.8 | 91.1 | 94.8 | 76.9 |
| Transformer S, seed 3, a window of 256 | 82.0 | 73.7 | 90.8 | 91.4 | 94.9 | 77.2 |
| Transformer S, twice as long, a window of 256 | 82.3 | 73.9 | 91.1 | 92.0 | 95.2 | 77.1 |

### The classes, up to 1024: other seeds, and a longer run: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 512.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 67.17 ± 1.65 | 86.88 | 200.19 ± 3.98 |  | 5.56 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 65.06 ± 1.63 | 87.29 | 187.67 ± 3.87 |  | 7.45 | 6498 parameters |
| Transformer S, seed 2, a window of 256 | 66.54 ± 1.64 | 87.00 | 196.77 ± 3.96 |  | 6.59 | 6498 parameters |
| Transformer S, seed 3, a window of 256 | 65.57 ± 1.64 | 87.19 | 189.75 ± 3.90 |  | 5.92 | 6498 parameters |
| Transformer S, twice as long, a window of 256 | 63.99 ± 1.64 | 87.50 | 184.54 ± 3.89 |  | 5.88 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 | 512.0 |
| Transformer S, seed 0, a window of 256 | 261.1 | 306.5 | 131.6 | 103.3 | 82.7 | 322.9 |
| Transformer S, seed 1, a window of 256 | 253.0 | 281.9 | 126.6 | 75.9 | 79.1 | 316.6 |
| Transformer S, seed 2, a window of 256 | 260.9 | 300.1 | 130.2 | 95.7 | 81.8 | 318.8 |
| Transformer S, seed 3, a window of 256 | 254.0 | 289.4 | 126.0 | 82.5 | 80.5 | 312.7 |
| Transformer S, twice as long, a window of 256 | 248.7 | 281.4 | 122.3 | 70.5 | 74.4 | 316.9 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| Transformer S, seed 0, a window of 256 | 83.5 | 75.5 | 91.9 | 94.6 | 95.6 | 79.8 |
| Transformer S, seed 1, a window of 256 | 84.2 | 75.8 | 92.4 | 95.2 | 95.7 | 80.2 |
| Transformer S, seed 2, a window of 256 | 83.9 | 75.5 | 92.2 | 94.7 | 95.5 | 80.0 |
| Transformer S, seed 3, a window of 256 | 84.1 | 75.7 | 92.3 | 95.0 | 95.6 | 80.2 |
| Transformer S, twice as long, a window of 256 | 84.6 | 76.0 | 92.6 | 95.6 | 95.9 | 80.1 |

### The classes, up to 1024: other seeds, and a longer run: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 122.20 ± 3.28 | 88.07 | 369.97 ± 7.96 |  | 5.56 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 118.00 ± 3.25 | 88.48 | 344.93 ± 7.72 |  | 7.45 | 6498 parameters |
| Transformer S, seed 2, a window of 256 | 120.91 ± 3.28 | 88.19 | 362.74 ± 7.91 |  | 6.59 | 6498 parameters |
| Transformer S, seed 3, a window of 256 | 119.01 ± 3.27 | 88.38 | 349.36 ± 7.78 |  | 5.92 | 6498 parameters |
| Transformer S, twice as long, a window of 256 | 115.47 ± 3.26 | 88.72 | 338.17 ± 7.78 |  | 5.88 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| Transformer S, seed 0, a window of 256 | 499.6 | 592.9 | 241.9 | 160.0 | 152.2 | 584.2 |
| Transformer S, seed 1, a window of 256 | 481.1 | 542.7 | 231.4 | 107.6 | 145.5 | 572.3 |
| Transformer S, seed 2, a window of 256 | 497.3 | 579.4 | 238.3 | 144.7 | 150.8 | 576.9 |
| Transformer S, seed 3, a window of 256 | 483.3 | 558.8 | 230.1 | 121.7 | 148.1 | 564.6 |
| Transformer S, twice as long, a window of 256 | 471.7 | 543.7 | 221.3 | 96.8 | 135.3 | 571.2 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 323 | 347 | 330 | 325 | 355 | 320 |
| Transformer S, seed 0, a window of 256 | 84.5 | 76.5 | 92.7 | 96.4 | 96.0 | 82.1 |
| Transformer S, seed 1, a window of 256 | 85.3 | 76.9 | 93.2 | 97.0 | 96.0 | 82.4 |
| Transformer S, seed 2, a window of 256 | 85.0 | 76.6 | 92.9 | 96.5 | 95.8 | 82.2 |
| Transformer S, seed 3, a window of 256 | 85.1 | 76.8 | 93.1 | 96.8 | 95.9 | 82.5 |
| Transformer S, twice as long, a window of 256 | 85.7 | 77.0 | 93.4 | 97.4 | 96.3 | 82.4 |

