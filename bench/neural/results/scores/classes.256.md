### The classes: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| LZP | 37.28 ± 0.48 | 85.44 | 112.82 ± 1.01 | 125.23 ± 1.03 | 0.64 |  |
| TP(2) | 71.62 ± 0.59 | 72.02 | 183.27 ± 1.07 | 187.70 ± 1.06 | 0.89 |  |
| TP(3) | 70.37 ± 0.58 | 72.51 | 183.83 ± 1.06 | 187.12 ± 1.06 | 0.71 |  |
| P³({2, 3}) | 70.14 ± 0.60 | 72.60 | 178.17 ± 1.11 | 184.11 ± 1.09 | 100.13 |  |
| Berlekamp-Massey | 62.45 ± 0.67 | 75.60 | 141.04 ± 1.24 | 162.88 ± 1.22 | 0.12 |  |
| weighted majority of the five | 25.98 ± 0.29 | 89.85 | 95.62 ± 0.82 |  | 105.89 |  |
| Bayes mixture of the above | 26.55 ± 0.30 | 89.63 | 91.30 ± 0.82 |  | 102.49 |  |
| CTW, depth 24 (DeepMind) | 41.08 ± 0.49 | 83.95 | 117.07 ± 1.04 |  | 149.98 |  |
| Transformer S (rate 0.003), 1000 steps | 75.01 ± 0.58 | 70.70 | 186.12 ± 1.09 |  | 2.73 | 6498 parameters |
| Transformer S (rate 0.003), 3000 steps | 64.89 ± 0.60 | 74.65 | 164.61 ± 1.22 |  | 2.50 | 6498 parameters |
| Transformer S (rate 0.003), 6000 steps | 63.87 ± 0.59 | 75.05 | 160.83 ± 1.23 |  | 2.71 | 6498 parameters |
| Transformer S (rate 0.003), 8000 steps | 63.22 ± 0.60 | 75.31 | 159.50 ± 1.25 |  | 2.59 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 1000 steps | 74.98 ± 0.57 | 70.71 | 194.02 ± 1.30 |  | 2.68 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 3000 steps | 56.31 ± 0.54 | 78.00 | 148.38 ± 1.16 |  | 2.70 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 6000 steps | 40.87 ± 0.49 | 84.04 | 119.43 ± 1.16 |  | 2.69 | 6498 parameters |
| Transformer S (rate 0.01, then falling), 8000 steps | 39.27 ± 0.48 | 84.66 | 113.90 ± 1.16 |  | 2.83 | 6498 parameters |
| Transformer S trained on Markov sources | 58.26 ± 0.56 | 77.24 | 154.63 ± 1.12 |  | 3.12 | 6498 parameters |
| Transformer S trained on outputs of programs | 60.16 ± 0.57 | 76.50 | 175.57 ± 1.43 |  | 3.00 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| LZP | 145.1 | 144.2 | 84.6 | 64.9 | 62.3 | 177.9 |
| TP(2) | 173.3 | 211.7 | 136.5 | 217.1 | 157.7 | 200.7 |
| TP(3) | 175.4 | 216.4 | 136.5 | 222.8 | 162.6 | 186.3 |
| P³({2, 3}) | 180.2 | 207.2 | 136.2 | 210.0 | 169.7 | 162.9 |
| Berlekamp-Massey | 203.2 | 41.0 | 147.3 | 89.4 | 122.6 | 246.7 |
| weighted majority of the five | 143.1 | 46.5 | 87.5 | 73.2 | 68.5 | 156.3 |
| Bayes mixture of the above | 139.1 | 42.7 | 84.6 | 66.9 | 64.2 | 151.7 |
| CTW, depth 24 (DeepMind) | 139.1 | 161.4 | 73.4 | 98.2 | 54.6 | 176.1 |
| Transformer S (rate 0.003), 1000 steps | 184.6 | 232.8 | 124.0 | 236.9 | 132.8 | 201.7 |
| Transformer S (rate 0.003), 3000 steps | 178.6 | 213.7 | 111.1 | 221.0 | 65.6 | 193.4 |
| Transformer S (rate 0.003), 6000 steps | 177.8 | 208.8 | 109.5 | 216.4 | 56.3 | 191.9 |
| Transformer S (rate 0.003), 8000 steps | 179.2 | 206.4 | 109.9 | 213.0 | 51.6 | 192.8 |
| Transformer S (rate 0.01, then falling), 1000 steps | 194.0 | 238.3 | 130.3 | 232.9 | 159.0 | 206.3 |
| Transformer S (rate 0.01, then falling), 3000 steps | 164.9 | 190.7 | 96.6 | 176.8 | 66.1 | 192.6 |
| Transformer S (rate 0.01, then falling), 6000 steps | 144.6 | 172.8 | 76.5 | 88.7 | 51.5 | 183.5 |
| Transformer S (rate 0.01, then falling), 8000 steps | 141.8 | 166.5 | 73.5 | 75.4 | 47.4 | 180.2 |
| Transformer S trained on Markov sources | 162.4 | 196.6 | 98.3 | 196.4 | 85.4 | 185.4 |
| Transformer S trained on outputs of programs | 195.9 | 227.3 | 112.4 | 212.9 | 83.5 | 218.1 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| LZP | 83.0 | 72.6 | 91.7 | 92.2 | 95.6 | 77.3 |
| TP(2) | 74.4 | 60.5 | 79.9 | 63.1 | 83.2 | 71.8 |
| TP(3) | 74.8 | 61.2 | 79.9 | 62.1 | 82.4 | 75.5 |
| P³({2, 3}) | 73.2 | 61.0 | 79.1 | 62.1 | 80.0 | 81.1 |
| Berlekamp-Massey | 62.0 | 96.6 | 73.2 | 87.6 | 79.2 | 54.2 |
| weighted majority of the five | 83.0 | 95.8 | 91.4 | 91.1 | 95.0 | 82.8 |
| Bayes mixture of the above | 82.4 | 95.6 | 91.0 | 91.3 | 94.9 | 82.4 |
| CTW, depth 24 (DeepMind) | 81.5 | 70.8 | 91.1 | 88.3 | 95.1 | 76.8 |
| Transformer S (rate 0.003), 1000 steps | 72.2 | 57.2 | 81.9 | 58.5 | 84.0 | 71.4 |
| Transformer S (rate 0.003), 3000 steps | 73.3 | 61.7 | 84.7 | 63.5 | 93.4 | 72.2 |
| Transformer S (rate 0.003), 6000 steps | 73.6 | 62.0 | 84.8 | 64.3 | 93.8 | 72.6 |
| Transformer S (rate 0.003), 8000 steps | 73.5 | 62.6 | 84.9 | 65.1 | 94.2 | 72.4 |
| Transformer S (rate 0.01, then falling), 1000 steps | 70.8 | 59.7 | 82.0 | 60.9 | 83.3 | 68.3 |
| Transformer S (rate 0.01, then falling), 3000 steps | 76.3 | 66.4 | 86.8 | 73.5 | 92.6 | 72.8 |
| Transformer S (rate 0.01, then falling), 6000 steps | 81.1 | 72.3 | 90.5 | 89.5 | 94.6 | 76.1 |
| Transformer S (rate 0.01, then falling), 8000 steps | 81.6 | 72.9 | 90.8 | 90.9 | 95.0 | 76.6 |
| Transformer S trained on Markov sources | 76.8 | 64.0 | 86.9 | 69.7 | 91.5 | 75.3 |
| Transformer S trained on outputs of programs | 74.8 | 64.8 | 86.1 | 69.1 | 91.6 | 73.3 |

