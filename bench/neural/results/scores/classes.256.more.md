### The classes: other seeds, and a longer run: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 256.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, 8000 steps | 39.27 ± 0.48 | 84.66 | 113.90 ± 1.16 |  | 2.83 | 6498 parameters |
| Transformer S, seed 1, 8000 steps | 38.27 ± 0.48 | 85.05 | 107.38 ± 1.13 |  | 3.80 | 6498 parameters |
| Transformer S, seed 2, 8000 steps | 39.09 ± 0.48 | 84.73 | 112.29 ± 1.15 |  | 3.71 | 6498 parameters |
| Transformer S, seed 3, 8000 steps | 38.68 ± 0.48 | 84.89 | 108.40 ± 1.13 |  | 3.56 | 6498 parameters |
| Transformer S, twice as long, after 8000 steps | 40.22 ± 0.48 | 84.29 | 115.71 ± 1.15 |  | 3.34 | 6498 parameters |
| Transformer S, twice as long, 16000 steps | 37.95 ± 0.48 | 85.17 | 106.29 ± 1.13 |  | 3.18 | 6498 parameters |
| Transformer S trained on Markov sources, seed 0 | 58.26 ± 0.56 | 77.24 | 154.63 ± 1.12 |  | 3.12 | 6498 parameters |
| Transformer S trained on Markov sources, seed 1 | 58.06 ± 0.55 | 77.32 | 154.17 ± 1.12 |  | 3.75 | 6498 parameters |
| Transformer S trained on outputs of programs, seed 0 | 60.16 ± 0.57 | 76.50 | 175.57 ± 1.43 |  | 3.00 | 6498 parameters |
| Transformer S trained on outputs of programs, seed 1 | 65.19 ± 0.60 | 74.54 | 193.20 ± 1.55 |  | 3.80 | 6498 parameters |

By family, log-loss, bits:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| uniform distribution | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 | 256.0 |
| Transformer S, seed 0, 8000 steps | 141.8 | 166.5 | 73.5 | 75.4 | 47.4 | 180.2 |
| Transformer S, seed 1, 8000 steps | 138.2 | 154.3 | 71.5 | 60.3 | 45.5 | 176.5 |
| Transformer S, seed 2, 8000 steps | 142.3 | 163.1 | 73.5 | 71.4 | 46.8 | 178.2 |
| Transformer S, seed 3, 8000 steps | 139.0 | 157.1 | 71.6 | 63.2 | 46.2 | 175.1 |
| Transformer S, twice as long, after 8000 steps | 143.9 | 166.1 | 75.6 | 78.7 | 49.9 | 181.5 |
| Transformer S, twice as long, 16000 steps | 136.9 | 154.0 | 70.2 | 57.9 | 43.6 | 177.2 |
| Transformer S trained on Markov sources, seed 0 | 162.4 | 196.6 | 98.3 | 196.4 | 85.4 | 185.4 |
| Transformer S trained on Markov sources, seed 1 | 162.0 | 195.9 | 97.9 | 195.4 | 85.4 | 185.1 |
| Transformer S trained on outputs of programs, seed 0 | 195.9 | 227.3 | 112.4 | 212.9 | 83.5 | 218.1 |
| Transformer S trained on outputs of programs, seed 1 | 207.4 | 247.4 | 126.9 | 241.8 | 94.6 | 237.2 |

By family, right, %:

| predictor | automatic | lfsr | morphic | periodic | sturmian | zipline |
|---|--:|--:|--:|--:|--:|--:|
| *sequences* | 1004 | 999 | 978 | 1047 | 990 | 982 |
| Transformer S, seed 0, 8000 steps | 81.6 | 72.9 | 90.8 | 90.9 | 95.0 | 76.6 |
| Transformer S, seed 1, 8000 steps | 82.1 | 73.2 | 91.2 | 91.5 | 95.1 | 76.9 |
| Transformer S, seed 2, 8000 steps | 81.7 | 72.9 | 90.9 | 91.1 | 94.9 | 76.6 |
| Transformer S, seed 3, 8000 steps | 81.9 | 73.1 | 91.0 | 91.3 | 95.0 | 76.9 |
| Transformer S, twice as long, after 8000 steps | 81.1 | 72.7 | 90.6 | 90.3 | 94.7 | 76.2 |
| Transformer S, twice as long, 16000 steps | 82.2 | 73.3 | 91.4 | 91.8 | 95.3 | 76.7 |
| Transformer S trained on Markov sources, seed 0 | 76.8 | 64.0 | 86.9 | 69.7 | 91.5 | 75.3 |
| Transformer S trained on Markov sources, seed 1 | 76.9 | 64.0 | 86.8 | 70.0 | 91.5 | 75.4 |
| Transformer S trained on outputs of programs, seed 0 | 74.8 | 64.8 | 86.1 | 69.1 | 91.6 | 73.3 |
| Transformer S trained on outputs of programs, seed 1 | 72.5 | 64.2 | 83.8 | 65.3 | 90.4 | 71.8 |

