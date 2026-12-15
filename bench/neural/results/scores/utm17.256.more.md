### Outputs of random programs, 17 symbols: another seed: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | log-loss, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 296.50 ± 4.99 |  |  |  |
| Transformer S, seed 0, 8000 steps | 5.48 ± 0.13 | 92.44 | 24.50 ± 0.60 |  | 15.28 | 6993 parameters |
| Transformer S, seed 1, 8000 steps | 5.10 ± 0.11 | 92.97 | 23.06 ± 0.51 |  | 11.79 | 6993 parameters |

The paper's upper bound on the loss of Solomonoff induction, log2(7) bits per instruction of the shortened program: 67.20 ± 0.78 bits.

