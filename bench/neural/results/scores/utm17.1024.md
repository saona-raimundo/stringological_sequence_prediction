### Outputs of random programs, 17 symbols, up to 1024: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 410.86 ± 10.79 |  |  |  |
| LZP | 7.38 ± 0.24 | 92.66 | 48.37 ± 1.38 | 54.96 ± 1.68 | 0.86 |  |
| TP(2) | 13.63 ± 0.52 | 86.44 | 89.07 ± 3.05 | 96.99 ± 3.36 | 1.19 |  |
| TP(3) | 14.68 ± 0.59 | 85.40 | 94.62 ± 3.40 | 102.26 ± 3.68 | 1.01 |  |
| P³({2, 3}) | 10.11 ± 0.43 | 89.95 | 64.59 ± 2.43 | 72.20 ± 2.76 | 66.40 |  |
| Berlekamp-Massey | 14.73 ± 0.61 | 85.35 | 82.31 ± 2.97 | 104.28 ± 3.88 | 0.11 |  |
| weighted majority of the five | 6.40 ± 0.22 | 93.63 | 46.55 ± 1.33 |  | 71.55 |  |
| Bayes mixture of the above | 6.45 ± 0.21 | 93.58 | 44.31 ± 1.27 |  | 69.58 |  |
| Transformer S, the whole sequence | 6.61 ± 0.27 | 93.42 | 31.18 ± 1.28 |  | 65.57 | 6993 parameters |
| Transformer S, a window of 256 | 6.61 ± 0.27 | 93.42 | 31.18 ± 1.28 |  | 9.31 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 71.96 ± 1.44 bits.

### Outputs of random programs, 17 symbols, up to 1024: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 729.75 ± 20.69 |  |  |  |
| LZP | 8.27 ± 0.31 | 95.37 | 57.33 ± 1.85 | 65.59 ± 2.22 | 0.86 |  |
| TP(2) | 17.84 ± 0.80 | 90.00 | 120.25 ± 4.74 | 133.34 ± 5.34 | 1.19 |  |
| TP(3) | 19.00 ± 0.89 | 89.36 | 125.79 ± 5.20 | 139.13 ± 5.81 | 1.01 |  |
| P³({2, 3}) | 12.06 ± 0.57 | 93.24 | 80.26 ± 3.37 | 92.05 ± 3.98 | 66.40 |  |
| Berlekamp-Massey | 26.43 ± 1.27 | 85.20 | 139.41 ± 6.01 | 182.44 ± 7.98 | 0.11 |  |
| weighted majority of the five | 7.25 ± 0.26 | 95.94 | 55.27 ± 1.72 |  | 71.55 |  |
| Bayes mixture of the above | 7.28 ± 0.25 | 95.92 | 52.71 ± 1.63 |  | 69.58 |  |
| Transformer S, the whole sequence | 16.74 ± 0.79 | 90.62 | 81.71 ± 4.00 |  | 65.57 | 6993 parameters |
| Transformer S, a window of 256 | 9.12 ± 0.49 | 94.89 | 45.60 ± 2.34 |  | 9.31 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 71.96 ± 1.44 bits.

### Outputs of random programs, 17 symbols, up to 1024: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1123.39 ± 35.29 |  |  |  |
| LZP | 8.78 ± 0.33 | 96.81 | 62.86 ± 2.10 | 72.26 ± 2.56 | 0.86 |  |
| TP(2) | 21.12 ± 1.06 | 92.32 | 144.53 ± 6.36 | 161.72 ± 7.24 | 1.19 |  |
| TP(3) | 22.30 ± 1.15 | 91.89 | 150.04 ± 6.84 | 168.07 ± 7.81 | 1.01 |  |
| P³({2, 3}) | 13.35 ± 0.69 | 95.14 | 91.17 ± 4.19 | 105.43 ± 4.96 | 66.40 |  |
| Berlekamp-Massey | 37.87 ± 2.04 | 86.22 | 194.03 ± 9.54 | 255.67 ± 12.65 | 0.11 |  |
| weighted majority of the five | 7.77 ± 0.29 | 97.17 | 60.97 ± 2.00 |  | 71.55 |  |
| Bayes mixture of the above | 7.81 ± 0.28 | 97.16 | 58.17 ± 1.91 |  | 69.58 |  |
| Transformer S, the whole sequence | 33.46 ± 1.89 | 87.82 | 158.65 ± 9.34 |  | 65.57 | 6993 parameters |
| Transformer S, a window of 256 | 11.52 ± 0.72 | 95.81 | 59.15 ± 3.50 |  | 9.31 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 71.96 ± 1.44 bits.

