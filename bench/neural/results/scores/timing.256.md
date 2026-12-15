### Time per symbol, 256 symbols: the first 256 symbols of 1000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 38.23 ± 1.21 | 85.07 | 115.20 ± 2.49 | 126.98 ± 2.52 | 0.65 |  |
| TP(2) | 72.97 ± 1.42 | 71.50 | 186.51 ± 2.55 | 190.93 ± 2.53 | 0.92 |  |
| TP(3) | 71.30 ± 1.40 | 72.15 | 186.32 ± 2.54 | 189.49 ± 2.53 | 0.72 |  |
| P³({2, 3}) | 71.22 ± 1.45 | 72.18 | 180.71 ± 2.65 | 186.71 ± 2.60 | 101.98 |  |
| Berlekamp-Massey | 63.40 ± 1.62 | 75.24 | 143.32 ± 3.03 | 165.47 ± 2.95 | 0.12 |  |
| weighted majority of the five | 25.98 ± 0.70 | 89.85 | 96.28 ± 1.99 |  | 107.79 |  |
| Bayes mixture of the above | 26.56 ± 0.72 | 89.62 | 92.22 ± 1.98 |  | 104.39 |  |
| CTW, depth 24 (DeepMind) | 42.03 ± 1.22 | 83.58 | 118.73 ± 2.57 |  | 155.00 |  |
| Transformer S, not trained | 123.59 ± 0.42 | 51.72 | 274.94 ± 0.52 |  | 4.49 | 6498 parameters |
| Transformer M, not trained | 96.56 ± 1.40 | 62.28 | 237.94 ± 1.11 |  | 27.11 | 199170 parameters |
| Transformer L, not trained | 101.62 ± 1.50 | 60.30 | 241.96 ± 2.00 |  | 181.17 | 4733442 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 166 | 172 | 166 | 157 | 179 | 160 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 148.5 | 150.5 | 87.0 | 66.4 | 62.1 | 179.3 |
| TP(2) | 177.4 | 213.2 | 140.2 | 223.2 | 162.0 | 206.8 |
| TP(3) | 178.6 | 220.9 | 139.7 | 227.6 | 167.2 | 186.3 |
| P³({2, 3}) | 183.9 | 210.7 | 138.0 | 216.3 | 173.0 | 163.2 |
| Berlekamp-Massey | 209.6 | 41.4 | 154.6 | 92.4 | 120.6 | 247.8 |
| weighted majority of the five | 146.6 | 47.0 | 89.0 | 73.4 | 68.1 | 158.5 |
| Bayes mixture of the above | 142.9 | 43.0 | 86.4 | 68.3 | 64.1 | 153.5 |
| CTW, depth 24 (DeepMind) | 141.2 | 166.6 | 75.9 | 101.1 | 54.3 | 177.8 |
| Transformer S, not trained | 273.1 | 281.5 | 266.6 | 279.1 | 275.4 | 273.9 |
| Transformer M, not trained | 230.5 | 257.5 | 209.0 | 254.2 | 231.7 | 245.7 |
| Transformer L, not trained | 228.3 | 275.6 | 192.9 | 268.1 | 230.2 | 258.5 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 166 | 172 | 166 | 157 | 179 | 160 |
| LZP | 82.7 | 71.1 | 91.5 | 92.1 | 95.6 | 77.2 |
| TP(2) | 73.4 | 60.0 | 79.5 | 61.6 | 82.6 | 70.9 |
| TP(3) | 74.1 | 60.3 | 79.7 | 60.6 | 81.6 | 75.8 |
| P³({2, 3}) | 72.4 | 60.0 | 79.0 | 60.7 | 79.3 | 81.2 |
| Berlekamp-Massey | 61.1 | 96.5 | 71.7 | 87.0 | 79.9 | 54.0 |
| weighted majority of the five | 82.7 | 95.7 | 91.2 | 90.9 | 95.0 | 82.7 |
| Bayes mixture of the above | 81.9 | 95.6 | 90.9 | 91.0 | 94.9 | 82.5 |
| CTW, depth 24 (DeepMind) | 80.9 | 69.4 | 90.9 | 88.1 | 95.1 | 76.8 |
| Transformer S, not trained | 52.2 | 50.0 | 53.9 | 50.6 | 51.8 | 51.9 |
| Transformer M, not trained | 66.5 | 51.4 | 75.7 | 53.5 | 66.2 | 60.0 |
| Transformer L, not trained | 63.8 | 50.0 | 73.3 | 52.0 | 65.8 | 56.3 |

