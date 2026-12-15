## When the network passes the predictors that are not trained

The regret of the network is read from the log of its training: the mean loss on the 12 800
sequences of a hundred steps, which it had not seen before, less the entropy of the source;
a level is passed at the first line from which the mean of five lines stays below it.

| run | steps | minutes of one core | regret at the end of the log | predictor | its regret | passed after steps | minutes |
|---|---|---|---|---|---|---|---|
| `classes.S.lr3e-3` | 8000 | 60.8 | 161.7 | LZP | 112.8 | not passed | |
| `classes.S.lr3e-3` | 8000 | 60.8 | 161.7 | LZP and Berlekamp-Massey, mixed | 96.2 | not passed | |
| `classes.S.lr3e-3` | 8000 | 60.8 | 161.7 | the five, mixed | 91.3 | not passed | |
| `classes.S.lr3e-3` | 8000 | 60.8 | 161.7 | Context Tree Weighting | 117.1 | not passed | |
| `classes.S.lr1e-2` | 8000 | 60.7 | 115.1 | LZP | 112.8 | not passed | |
| `classes.S.lr1e-2` | 8000 | 60.7 | 115.1 | LZP and Berlekamp-Massey, mixed | 96.2 | not passed | |
| `classes.S.lr1e-2` | 8000 | 60.7 | 115.1 | the five, mixed | 91.3 | not passed | |
| `classes.S.lr1e-2` | 8000 | 60.7 | 115.1 | Context Tree Weighting | 117.1 | 7200 | 54.8 |
| `classes.S.seed1` | 8000 | 58.1 | 108.7 | LZP | 112.8 | 6200 | 44.9 |
| `classes.S.seed1` | 8000 | 58.1 | 108.7 | LZP and Berlekamp-Massey, mixed | 96.2 | not passed | |
| `classes.S.seed1` | 8000 | 58.1 | 108.7 | the five, mixed | 91.3 | not passed | |
| `classes.S.seed1` | 8000 | 58.1 | 108.7 | Context Tree Weighting | 117.1 | 4300 | 30.2 |
| `classes.S.seed2` | 8000 | 58.0 | 113.4 | LZP | 112.8 | not passed | |
| `classes.S.seed2` | 8000 | 58.0 | 113.4 | LZP and Berlekamp-Massey, mixed | 96.2 | not passed | |
| `classes.S.seed2` | 8000 | 58.0 | 113.4 | the five, mixed | 91.3 | not passed | |
| `classes.S.seed2` | 8000 | 58.0 | 113.4 | Context Tree Weighting | 117.1 | 6200 | 45.0 |
| `classes.S.seed3` | 8000 | 58.4 | 109.6 | LZP | 112.8 | 6600 | 47.4 |
| `classes.S.seed3` | 8000 | 58.4 | 109.6 | LZP and Berlekamp-Massey, mixed | 96.2 | not passed | |
| `classes.S.seed3` | 8000 | 58.4 | 109.6 | the five, mixed | 91.3 | not passed | |
| `classes.S.seed3` | 8000 | 58.4 | 109.6 | Context Tree Weighting | 117.1 | 4800 | 34.8 |
| `classes.S.long` | 16000 | 119.0 | 107.0 | LZP | 112.8 | 11500 | 85.6 |
| `classes.S.long` | 16000 | 119.0 | 107.0 | LZP and Berlekamp-Massey, mixed | 96.2 | not passed | |
| `classes.S.long` | 16000 | 119.0 | 107.0 | the five, mixed | 91.3 | not passed | |
| `classes.S.long` | 16000 | 119.0 | 107.0 | Context Tree Weighting | 117.1 | 8400 | 62.4 |
| `voms.S.lr3e-3` | 6000 | 44.6 | 11.2 | LZP | 29.6 | 600 | 4.5 |
| `voms.S.lr3e-3` | 6000 | 44.6 | 11.2 | LZP and Berlekamp-Massey, mixed | 30.4 | 600 | 4.5 |
| `voms.S.lr3e-3` | 6000 | 44.6 | 11.2 | the five, mixed | 27.8 | 800 | 5.9 |
| `voms.S.lr3e-3` | 6000 | 44.6 | 11.2 | Context Tree Weighting | 8.4 | not passed | |
| `voms.S.lr1e-2` | 8000 | 58.0 | 9.5 | LZP | 29.6 | 500 | 3.7 |
| `voms.S.lr1e-2` | 8000 | 58.0 | 9.5 | LZP and Berlekamp-Massey, mixed | 30.4 | 500 | 3.7 |
| `voms.S.lr1e-2` | 8000 | 58.0 | 9.5 | the five, mixed | 27.8 | 600 | 4.4 |
| `voms.S.lr1e-2` | 8000 | 58.0 | 9.5 | Context Tree Weighting | 8.4 | not passed | |
| `voms.S.seed1` | 8000 | 60.1 | 9.5 | LZP | 29.6 | 400 | 3.0 |
| `voms.S.seed1` | 8000 | 60.1 | 9.5 | LZP and Berlekamp-Massey, mixed | 30.4 | 400 | 3.0 |
| `voms.S.seed1` | 8000 | 60.1 | 9.5 | the five, mixed | 27.8 | 500 | 3.7 |
| `voms.S.seed1` | 8000 | 60.1 | 9.5 | Context Tree Weighting | 8.4 | not passed | |
| `utm2.S.lr3e-3` | 6000 | 45.8 | 14.8 | LZP | 16.2 | 3800 | 28.9 |
| `utm2.S.lr3e-3` | 6000 | 45.8 | 14.8 | LZP and Berlekamp-Massey, mixed | 16.4 | 3600 | 27.4 |
| `utm2.S.lr3e-3` | 6000 | 45.8 | 14.8 | the five, mixed | 15.5 | 4400 | 33.6 |
| `utm2.S.lr3e-3` | 6000 | 45.8 | 14.8 | Context Tree Weighting | 13.5 | not passed | |
| `utm2.S.lr1e-2` | 8000 | 58.2 | 11.2 | LZP | 16.2 | 1300 | 9.7 |
| `utm2.S.lr1e-2` | 8000 | 58.2 | 11.2 | LZP and Berlekamp-Massey, mixed | 16.4 | 1300 | 9.7 |
| `utm2.S.lr1e-2` | 8000 | 58.2 | 11.2 | the five, mixed | 15.5 | 1400 | 10.4 |
| `utm2.S.lr1e-2` | 8000 | 58.2 | 11.2 | Context Tree Weighting | 13.5 | 4500 | 33.4 |
| `utm2.S.seed1` | 8000 | 58.7 | 11.3 | LZP | 16.2 | 1100 | 8.2 |
| `utm2.S.seed1` | 8000 | 58.7 | 11.3 | LZP and Berlekamp-Massey, mixed | 16.4 | 1100 | 8.2 |
| `utm2.S.seed1` | 8000 | 58.7 | 11.3 | the five, mixed | 15.5 | 1200 | 8.9 |
| `utm2.S.seed1` | 8000 | 58.7 | 11.3 | Context Tree Weighting | 13.5 | 2300 | 16.8 |
| `utm17.S.lr1e-2` | 8000 | 58.3 | 24.7 | LZP | 41.6 | 1900 | 14.6 |
| `utm17.S.lr1e-2` | 8000 | 58.3 | 24.7 | LZP and Berlekamp-Massey, mixed | 39.5 | 2000 | 15.3 |
| `utm17.S.lr1e-2` | 8000 | 58.3 | 24.7 | the five, mixed | 37.8 | 2000 | 15.3 |
| `utm17.S.seed1` | 8000 | 61.0 | 23.2 | LZP | 41.6 | 1600 | 11.9 |
| `utm17.S.seed1` | 8000 | 61.0 | 23.2 | LZP and Berlekamp-Massey, mixed | 39.5 | 1700 | 12.6 |
| `utm17.S.seed1` | 8000 | 61.0 | 23.2 | the five, mixed | 37.8 | 1800 | 13.3 |

## The time of a step of training

128 sequences of 256 symbols, on four cores with nothing else running; the first step, which
compiles the network, is left out.

| size | seconds | seconds of processor | core-hours for 8 000 steps | for 500 000 steps |
|---|---|---|---|---|
| S | 0.18 | 0.51 | 1.1 | 71 |
| M | 1.02 | 3.03 | 6.7 | 421 |
| L | 6.12 | 19.80 | 44.0 | 2750 |
