### Variable-order Markov sources: other seeds: the first 256 symbols of 6000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 120.41 ± 1.02 |  |  |  |
| the source itself | 43.54 ± 0.45 | 82.99 | 0.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, 8000 steps | 47.08 ± 0.48 | 81.61 | 9.68 ± 0.13 |  | 2.98 | 6498 parameters |
| Transformer S, seed 1, 8000 steps | 47.09 ± 0.48 | 81.61 | 9.70 ± 0.13 |  | 3.99 | 6498 parameters |
| Transformer S trained on the classes, seed 0 | 53.72 ± 0.53 | 79.02 | 31.75 ± 0.23 |  | 2.64 | 6498 parameters |
| Transformer S trained on the classes, seed 1 | 53.62 ± 0.53 | 79.05 | 30.24 ± 0.22 |  | 3.35 | 6498 parameters |
| Transformer S trained on the classes, seed 2 | 54.55 ± 0.54 | 78.69 | 34.48 ± 0.26 |  | 3.21 | 6498 parameters |
| Transformer S trained on the classes, seed 3 | 54.87 ± 0.54 | 78.57 | 33.07 ± 0.24 |  | 3.42 | 6498 parameters |
| Transformer S trained on outputs of programs, seed 0 | 55.00 ± 0.53 | 78.52 | 50.20 ± 0.40 |  | 3.04 | 6498 parameters |
| Transformer S trained on outputs of programs, seed 1 | 58.34 ± 0.55 | 77.21 | 56.16 ± 0.46 |  | 3.93 | 6498 parameters |

