### voms, up to 1024: another seed: the first 256 symbols of 2000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 120.96 ± 1.75 |  |  |  |
| the source itself | 43.08 ± 0.77 | 83.17 | 0.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 46.66 ± 0.82 | 81.78 | 9.66 ± 0.22 |  | 5.25 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 46.58 ± 0.81 | 81.81 | 9.64 ± 0.22 |  | 6.17 | 6498 parameters |

### voms, up to 1024: another seed: the first 512 symbols of 2000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 242.08 ± 3.50 |  |  |  |
| the source itself | 86.25 ± 1.53 | 83.16 | 0.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 91.50 ± 1.60 | 82.13 | 14.64 ± 0.39 |  | 5.25 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 91.44 ± 1.60 | 82.14 | 14.62 ± 0.38 |  | 6.17 | 6498 parameters |

### voms, up to 1024: another seed: the first 1024 symbols of 2000 sequences

| predictor | mistakes | right, % | regret, bits | with the plain code | µs per symbol | |
|---|--:|--:|--:|--:|--:|---|
| uniform distribution |  |  | 484.57 ± 7.00 |  |  |  |
| the source itself | 172.12 ± 3.05 | 83.19 | 0.00 ± 0.00 |  |  |  |
| Transformer S, seed 0, a window of 256 | 180.61 ± 3.17 | 82.36 | 24.51 ± 0.73 |  | 5.25 | 6498 parameters |
| Transformer S, seed 1, a window of 256 | 180.62 ± 3.17 | 82.36 | 24.51 ± 0.72 |  | 6.17 | 6498 parameters |

