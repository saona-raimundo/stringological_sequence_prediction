### Outputs of random programs, 2 symbols: other seeds: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 74.98 ± 1.21 |  |  |  |
| Transformer S, seed 0, 8000 steps | 3.96 ± 0.06 | 94.72 | 11.20 ± 0.18 |  | 9.98 | 6498 parameters |
| Transformer S, seed 1, 8000 steps | 4.05 ± 0.07 | 94.60 | 11.41 ± 0.20 |  | 13.83 | 6498 parameters |
| Transformer S trained on the classes, seed 0 | 5.03 ± 0.11 | 93.29 | 16.66 ± 0.34 |  | 9.87 | 6498 parameters |
| Transformer S trained on the classes, seed 1 | 4.34 ± 0.06 | 94.21 | 15.84 ± 0.29 |  | 12.14 | 6498 parameters |
| Transformer S trained on the classes, seed 2 | 4.74 ± 0.09 | 93.68 | 19.14 ± 0.38 |  | 10.87 | 6498 parameters |
| Transformer S trained on the classes, seed 3 | 4.28 ± 0.06 | 94.29 | 17.53 ± 0.32 |  | 12.63 | 6498 parameters |
| Transformer S trained on Markov sources, seed 0 | 4.41 ± 0.07 | 94.12 | 14.93 ± 0.23 |  | 10.40 | 6498 parameters |
| Transformer S trained on Markov sources, seed 1 | 4.42 ± 0.07 | 94.11 | 14.90 ± 0.23 |  | 13.72 | 6498 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 89.49 ± 1.10 bits.

