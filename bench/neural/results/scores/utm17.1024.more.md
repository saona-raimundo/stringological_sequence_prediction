### utm17, up to 1024: another seed: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 410.86 ± 10.79 |  |  |  |
| Transformer S, seed 0, a window of 256 | 6.61 ± 0.27 | 93.42 | 31.18 ± 1.28 |  | 9.31 | 6993 parameters |
| Transformer S, seed 1, a window of 256 | 6.05 ± 0.23 | 93.98 | 28.74 ± 1.11 |  | 8.46 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 71.96 ± 1.44 bits.

### utm17, up to 1024: another seed: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 729.75 ± 20.69 |  |  |  |
| Transformer S, seed 0, a window of 256 | 9.12 ± 0.49 | 94.89 | 45.60 ± 2.34 |  | 9.31 | 6993 parameters |
| Transformer S, seed 1, a window of 256 | 7.92 ± 0.39 | 95.56 | 39.95 ± 1.90 |  | 8.46 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 71.96 ± 1.44 bits.

### utm17, up to 1024: another seed: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 1123.39 ± 35.29 |  |  |  |
| Transformer S, seed 0, a window of 256 | 11.52 ± 0.72 | 95.81 | 59.15 ± 3.50 |  | 9.31 | 6993 parameters |
| Transformer S, seed 1, a window of 256 | 9.95 ± 0.60 | 96.38 | 51.03 ± 2.89 |  | 8.46 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 71.96 ± 1.44 bits.

