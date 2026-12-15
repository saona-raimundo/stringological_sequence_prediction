### The classes, up to 8192: other seeds, and a longer run: the first 256 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 36.41 ± 2.10 | 85.78 | 107.21 ± 5.06 |  | 6.65 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 35.63 ± 2.08 | 86.08 | 101.59 ± 4.95 |  | 8.55 | 6498 parameters |
| Transformer S, seed 2, a window of 256 | 36.32 ± 2.11 | 85.81 | 105.63 ± 5.06 |  | 7.74 | 6498 parameters |
| Transformer S, seed 3, a window of 256 | 36.13 ± 2.14 | 85.89 | 102.15 ± 4.98 |  | 7.01 | 6498 parameters |
| Transformer S, twice as long, a window of 256 | 35.09 ± 2.08 | 86.29 | 100.11 ± 4.94 |  | 7.06 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| Transformer S, seed 0, a window of 256 | 139.7 | 156.2 | 63.1 | 77.6 | 47.4 | 171.6 |
| Transformer S, seed 1, a window of 256 | 138.3 | 144.5 | 62.3 | 61.8 | 45.7 | 168.1 |
| Transformer S, seed 2, a window of 256 | 140.3 | 154.2 | 62.7 | 73.6 | 46.9 | 168.1 |
| Transformer S, seed 3, a window of 256 | 138.0 | 147.0 | 61.6 | 65.1 | 46.4 | 166.1 |
| Transformer S, twice as long, a window of 256 | 136.3 | 143.0 | 60.8 | 59.3 | 43.5 | 169.2 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| Transformer S, seed 0, a window of 256 | 81.7 | 75.2 | 92.3 | 90.8 | 94.8 | 78.2 |
| Transformer S, seed 1, a window of 256 | 82.4 | 75.1 | 92.4 | 91.5 | 94.9 | 78.5 |
| Transformer S, seed 2, a window of 256 | 82.4 | 74.6 | 92.3 | 90.8 | 94.7 | 78.3 |
| Transformer S, seed 3, a window of 256 | 82.3 | 74.4 | 92.3 | 91.4 | 94.8 | 78.4 |
| Transformer S, twice as long, a window of 256 | 82.5 | 75.6 | 92.6 | 91.7 | 95.2 | 78.4 |

### The classes, up to 8192: other seeds, and a longer run: the first 1024 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1024.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 113.93 ± 8.12 | 88.87 | 351.23 ± 20.16 |  | 6.65 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 110.36 ± 8.08 | 89.22 | 327.97 ± 19.46 |  | 8.55 | 6498 parameters |
| Transformer S, seed 2, a window of 256 | 113.13 ± 8.12 | 88.95 | 344.24 ± 20.13 |  | 7.74 | 6498 parameters |
| Transformer S, seed 3, a window of 256 | 111.47 ± 8.14 | 89.11 | 331.58 ± 19.74 |  | 7.01 | 6498 parameters |
| Transformer S, twice as long, a window of 256 | 107.58 ± 8.04 | 89.49 | 320.90 ± 19.56 |  | 7.06 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 | 1024.0 |
| Transformer S, seed 0, a window of 256 | 497.8 | 565.4 | 207.2 | 167.3 | 149.0 | 558.2 |
| Transformer S, seed 1, a window of 256 | 482.8 | 517.8 | 200.8 | 112.7 | 143.0 | 543.8 |
| Transformer S, seed 2, a window of 256 | 497.6 | 553.5 | 203.0 | 151.4 | 147.7 | 548.4 |
| Transformer S, seed 3, a window of 256 | 484.6 | 530.7 | 197.3 | 126.9 | 145.3 | 538.6 |
| Transformer S, twice as long, a window of 256 | 473.1 | 514.4 | 192.4 | 102.2 | 131.9 | 545.3 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| Transformer S, seed 0, a window of 256 | 84.8 | 78.0 | 93.8 | 96.2 | 96.0 | 83.4 |
| Transformer S, seed 1, a window of 256 | 85.5 | 78.2 | 94.0 | 96.9 | 96.0 | 83.6 |
| Transformer S, seed 2, a window of 256 | 85.2 | 78.0 | 93.8 | 96.4 | 95.7 | 83.5 |
| Transformer S, seed 3, a window of 256 | 85.3 | 78.1 | 93.9 | 96.7 | 95.9 | 83.7 |
| Transformer S, twice as long, a window of 256 | 85.7 | 78.7 | 94.2 | 97.3 | 96.3 | 83.6 |

### The classes, up to 8192: other seeds, and a longer run: the first 4096 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 4096.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 408.29 ± 31.89 | 90.03 | 1273.05 ± 79.09 |  | 6.65 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 393.25 ± 31.74 | 90.40 | 1182.26 ± 76.24 |  | 8.55 | 6498 parameters |
| Transformer S, seed 2, a window of 256 | 406.50 ± 32.14 | 90.08 | 1245.98 ± 79.02 |  | 7.74 | 6498 parameters |
| Transformer S, seed 3, a window of 256 | 399.06 ± 32.11 | 90.26 | 1197.46 ± 77.32 |  | 7.01 | 6498 parameters |
| Transformer S, twice as long, a window of 256 | 381.84 ± 31.60 | 90.68 | 1153.37 ± 76.61 |  | 7.06 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 | 4096.0 |
| Transformer S, seed 0, a window of 256 | 1938.0 | 2197.6 | 778.4 | 524.5 | 555.8 | 1761.5 |
| Transformer S, seed 1, a window of 256 | 1864.8 | 2009.3 | 747.2 | 315.0 | 532.0 | 1727.2 |
| Transformer S, seed 2, a window of 256 | 1927.8 | 2150.0 | 757.9 | 460.8 | 551.0 | 1741.4 |
| Transformer S, seed 3, a window of 256 | 1876.1 | 2058.8 | 733.7 | 373.7 | 541.7 | 1706.0 |
| Transformer S, twice as long, a window of 256 | 1828.2 | 1999.1 | 710.3 | 274.1 | 486.7 | 1727.1 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| Transformer S, seed 0, a window of 256 | 85.4 | 78.6 | 94.2 | 97.6 | 96.2 | 87.2 |
| Transformer S, seed 1, a window of 256 | 86.2 | 79.0 | 94.5 | 98.3 | 96.2 | 87.4 |
| Transformer S, seed 2, a window of 256 | 85.7 | 78.7 | 94.3 | 97.8 | 96.0 | 87.2 |
| Transformer S, seed 3, a window of 256 | 85.9 | 78.8 | 94.4 | 98.1 | 96.2 | 87.4 |
| Transformer S, twice as long, a window of 256 | 86.5 | 79.4 | 94.7 | 98.7 | 96.6 | 87.3 |

### The classes, up to 8192: other seeds, and a longer run: the first 8192 symbols of 300 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 8192.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 787.86 ± 63.33 | 90.38 | 2456.50 ± 156.36 |  | 6.65 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 757.91 ± 62.90 | 90.75 | 2273.29 ± 150.26 |  | 8.55 | 6498 parameters |
| Transformer S, seed 2, a window of 256 | 785.18 ± 63.82 | 90.42 | 2402.24 ± 156.15 |  | 7.74 | 6498 parameters |
| Transformer S, seed 3, a window of 256 | 771.00 ± 63.85 | 90.59 | 2308.93 ± 152.89 |  | 7.01 | 6498 parameters |
| Transformer S, twice as long, a window of 256 | 735.75 ± 62.81 | 91.02 | 2217.46 ± 151.15 |  | 7.06 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| uniform distribution | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 | 8192.0 |
| Transformer S, seed 0, a window of 256 | 3813.1 | 4373.3 | 1542.6 | 1000.8 | 1097.9 | 3119.9 |
| Transformer S, seed 1, a window of 256 | 3665.2 | 3980.4 | 1478.9 | 585.2 | 1051.3 | 3056.3 |
| Transformer S, seed 2, a window of 256 | 3788.1 | 4275.8 | 1498.6 | 874.2 | 1089.5 | 3087.3 |
| Transformer S, seed 3, a window of 256 | 3687.3 | 4103.8 | 1452.0 | 703.7 | 1070.7 | 3021.1 |
| Transformer S, twice as long, a window of 256 | 3596.6 | 3977.3 | 1403.7 | 503.2 | 959.6 | 3048.8 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 49 | 49 | 53 | 47 | 55 | 47 |
| Transformer S, seed 0, a window of 256 | 85.7 | 78.7 | 94.3 | 97.8 | 96.3 | 88.7 |
| Transformer S, seed 1, a window of 256 | 86.5 | 79.2 | 94.5 | 98.5 | 96.3 | 88.8 |
| Transformer S, seed 2, a window of 256 | 86.0 | 78.7 | 94.3 | 98.0 | 96.0 | 88.7 |
| Transformer S, seed 3, a window of 256 | 86.2 | 78.8 | 94.4 | 98.3 | 96.2 | 88.9 |
| Transformer S, twice as long, a window of 256 | 86.7 | 79.5 | 94.7 | 98.9 | 96.6 | 88.9 |

