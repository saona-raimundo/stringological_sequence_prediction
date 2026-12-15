### utm2, up to 1024: another seed: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 101.74 ± 2.64 |  |  |  |
| Transformer S, seed 0, a window of 256 | 4.69 ± 0.15 | 95.39 | 13.98 ± 0.46 |  | 7.13 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 4.81 ± 0.16 | 95.28 | 14.19 ± 0.48 |  | 9.01 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 98.01 ± 2.14 bits.

### utm2, up to 1024: another seed: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 179.80 ± 5.05 |  |  |  |
| Transformer S, seed 0, a window of 256 | 5.62 ± 0.24 | 96.88 | 17.71 ± 0.77 |  | 7.13 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 5.80 ± 0.27 | 96.77 | 18.09 ± 0.84 |  | 9.01 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 98.01 ± 2.14 bits.

### utm2, up to 1024: another seed: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 270.78 ± 8.46 |  |  |  |
| Transformer S, seed 0, a window of 256 | 6.18 ± 0.31 | 97.72 | 19.94 ± 0.98 |  | 7.13 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 6.38 ± 0.36 | 97.64 | 20.35 ± 1.10 |  | 9.01 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 98.01 ± 2.14 bits.

