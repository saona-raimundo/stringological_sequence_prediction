## The networks against the predictors that are not trained, sequence by sequence

Every cell is the mean, over the test sequences, of what the network loses less what the
other predictor loses on the same sequence, with the standard error of that mean: below
zero, the network is ahead. Bits of regret, then mistakes, at the lengths of each table.
The networks are Transformer S after an hour of training (8 000 steps), by the seed of
their initial parameters, unless the row says otherwise; the run of two hours ("twice as
long") is also set against each run of one hour. A mistake is what NEURAL.md, §3, says:
for LZP and for the vote an abstention is one, and the others always guess.

### The classes, 256 symbols

Regret, bits, after 256 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | +22.59 ± 0.91 | +2.38 ± 0.37 | +8.47 ± 0.47 | -16.87 ± 0.60 | -11.14 ± 0.73 | +2.67 ± 0.66 | +123.76 ± 3.72 | +28.47 ± 0.84 |
| Transformer S, seed 0, 8000 steps | LZP | +1.08 ± 0.33 | -3.17 ± 0.31 | +10.49 ± 0.48 | -14.92 ± 0.59 | -11.17 ± 0.73 | -3.33 ± 0.77 | +22.34 ± 0.96 | +2.26 ± 0.50 |
| Transformer S, seed 0, 8000 steps | the vote of the five | +18.28 ± 0.91 | -2.04 ± 0.37 | +2.24 ± 0.48 | -21.16 ± 0.59 | -14.07 ± 0.73 | -1.30 ± 0.67 | +120.02 ± 3.70 | +23.87 ± 0.87 |
| Transformer S, seed 0, 8000 steps | Context Tree Weighting | -3.17 ± 0.27 | -4.83 ± 0.22 | -22.73 ± 0.46 | -7.22 ± 0.26 | +0.12 ± 0.30 | +2.69 ± 0.37 | +5.13 ± 1.17 | +4.05 ± 0.38 |
| Transformer S, seed 1, 8000 steps | the five, mixed | +16.08 ± 0.86 | -3.00 ± 0.35 | -6.66 ± 0.34 | -18.77 ± 0.60 | -13.14 ± 0.73 | -0.90 ± 0.61 | +111.56 ± 3.58 | +24.76 ± 0.80 |
| Transformer S, seed 1, 8000 steps | LZP | -5.44 ± 0.28 | -8.55 ± 0.27 | -4.64 ± 0.34 | -16.83 ± 0.59 | -13.17 ± 0.73 | -6.90 ± 0.74 | +10.14 ± 0.77 | -1.45 ± 0.44 |
| Transformer S, seed 1, 8000 steps | the vote of the five | +11.76 ± 0.86 | -7.43 ± 0.36 | -12.89 ± 0.38 | -23.06 ± 0.60 | -16.07 ± 0.74 | -4.87 ± 0.62 | +107.81 ± 3.56 | +20.16 ± 0.84 |
| Transformer S, seed 1, 8000 steps | Context Tree Weighting | -9.69 ± 0.31 | -10.21 ± 0.28 | -37.86 ± 0.64 | -9.12 ± 0.27 | -1.88 ± 0.32 | -0.88 ± 0.37 | -7.07 ± 1.20 | +0.35 ± 0.38 |
| Transformer S, seed 2, 8000 steps | the five, mixed | +20.99 ± 0.89 | +1.15 ± 0.36 | +4.42 ± 0.46 | -17.46 ± 0.57 | -11.07 ± 0.72 | +3.18 ± 0.66 | +120.33 ± 3.70 | +26.51 ± 0.83 |
| Transformer S, seed 2, 8000 steps | LZP | -0.52 ± 0.31 | -4.40 ± 0.30 | +6.44 ± 0.47 | -15.52 ± 0.56 | -11.10 ± 0.73 | -2.82 ± 0.77 | +18.91 ± 0.94 | +0.30 ± 0.51 |
| Transformer S, seed 2, 8000 steps | the vote of the five | +16.68 ± 0.89 | -3.28 ± 0.36 | -1.80 ± 0.47 | -21.75 ± 0.57 | -14.00 ± 0.72 | -0.79 ± 0.67 | +116.58 ± 3.68 | +21.91 ± 0.86 |
| Transformer S, seed 2, 8000 steps | Context Tree Weighting | -4.77 ± 0.28 | -6.06 ± 0.24 | -26.78 ± 0.52 | -7.82 ± 0.30 | +0.19 ± 0.34 | +3.20 ± 0.40 | +1.70 ± 1.20 | +2.10 ± 0.36 |
| Transformer S, seed 3, 8000 steps | the five, mixed | +17.09 ± 0.88 | -2.34 ± 0.35 | -3.76 ± 0.40 | -18.09 ± 0.58 | -12.97 ± 0.71 | -0.16 ± 0.61 | +114.39 ± 3.66 | +23.39 ± 0.82 |
| Transformer S, seed 3, 8000 steps | LZP | -4.42 ± 0.29 | -7.89 ± 0.28 | -1.74 ± 0.41 | -16.14 ± 0.57 | -13.00 ± 0.71 | -6.16 ± 0.73 | +12.97 ± 0.87 | -2.83 ± 0.47 |
| Transformer S, seed 3, 8000 steps | the vote of the five | +12.78 ± 0.88 | -6.77 ± 0.35 | -9.98 ± 0.44 | -22.38 ± 0.58 | -15.90 ± 0.71 | -4.13 ± 0.62 | +110.64 ± 3.64 | +18.79 ± 0.86 |
| Transformer S, seed 3, 8000 steps | Context Tree Weighting | -8.67 ± 0.30 | -9.56 ± 0.26 | -34.96 ± 0.60 | -8.44 ± 0.30 | -1.71 ± 0.32 | -0.14 ± 0.38 | -4.24 ± 1.23 | -1.03 ± 0.36 |
| Transformer S, twice as long, after 8000 steps | the five, mixed | +24.41 ± 0.89 | +4.64 ± 0.37 | +11.71 ± 0.53 | -14.39 ± 0.60 | -9.04 ± 0.72 | +4.81 ± 0.65 | +123.35 ± 3.64 | +29.77 ± 0.82 |
| Transformer S, twice as long, after 8000 steps | LZP | +2.89 ± 0.32 | -0.91 ± 0.31 | +13.73 ± 0.54 | -12.45 ± 0.60 | -9.08 ± 0.72 | -1.19 ± 0.76 | +21.93 ± 0.92 | +3.56 ± 0.50 |
| Transformer S, twice as long, after 8000 steps | the vote of the five | +20.09 ± 0.89 | +0.22 ± 0.37 | +5.48 ± 0.52 | -18.68 ± 0.60 | -11.98 ± 0.72 | +0.83 ± 0.66 | +119.60 ± 3.63 | +25.17 ± 0.85 |
| Transformer S, twice as long, after 8000 steps | Context Tree Weighting | -1.36 ± 0.25 | -2.57 ± 0.21 | -19.50 ± 0.44 | -4.75 ± 0.29 | +2.21 ± 0.34 | +4.82 ± 0.37 | +4.72 ± 1.06 | +5.35 ± 0.38 |
| Transformer S, twice as long, 16000 steps | the five, mixed | +14.99 ± 0.87 | -4.24 ± 0.36 | -9.05 ± 0.31 | -20.62 ± 0.58 | -14.45 ± 0.72 | -2.23 ± 0.59 | +111.25 ± 3.61 | +25.52 ± 0.80 |
| Transformer S, twice as long, 16000 steps | LZP | -6.52 ± 0.28 | -9.79 ± 0.27 | -7.03 ± 0.31 | -18.67 ± 0.57 | -14.48 ± 0.73 | -8.23 ± 0.74 | +9.83 ± 0.79 | -0.69 ± 0.42 |
| Transformer S, twice as long, 16000 steps | the vote of the five | +10.68 ± 0.87 | -8.67 ± 0.36 | -15.28 ± 0.36 | -24.90 ± 0.58 | -17.38 ± 0.73 | -6.21 ± 0.60 | +107.50 ± 3.60 | +20.92 ± 0.84 |
| Transformer S, twice as long, 16000 steps | Context Tree Weighting | -10.77 ± 0.32 | -11.45 ± 0.29 | -40.26 ± 0.66 | -10.97 ± 0.28 | -3.19 ± 0.31 | -2.21 ± 0.38 | -7.38 ± 1.26 | +1.11 ± 0.40 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 0 | -7.60 ± 0.13 | -6.62 ± 0.13 | -17.53 ± 0.31 | -3.75 ± 0.13 | -3.31 ± 0.20 | -4.91 ± 0.27 | -12.51 ± 0.36 | -2.95 ± 0.25 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 1 | -1.09 ± 0.08 | -1.24 ± 0.08 | -2.39 ± 0.16 | -1.85 ± 0.12 | -1.31 ± 0.17 | -1.33 ± 0.24 | -0.31 ± 0.27 | +0.76 ± 0.20 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 2 | -6.00 ± 0.13 | -5.39 ± 0.14 | -13.48 ± 0.30 | -3.15 ± 0.16 | -3.38 ± 0.26 | -5.41 ± 0.33 | -9.08 ± 0.38 | -0.99 ± 0.28 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 3 | -2.10 ± 0.10 | -1.90 ± 0.11 | -5.30 ± 0.22 | -2.53 ± 0.14 | -1.48 ± 0.23 | -2.07 ± 0.26 | -3.14 ± 0.29 | +2.14 ± 0.23 |
| Transformer S trained on Markov sources, seed 0 | the five, mixed | +63.33 ± 0.95 | +45.24 ± 0.78 | +129.43 ± 1.51 | +21.14 ± 0.83 | +13.67 ± 0.93 | +23.22 ± 0.95 | +153.88 ± 2.71 | +33.72 ± 0.86 |
| Transformer S trained on Markov sources, seed 0 | LZP | +41.82 ± 0.77 | +39.69 ± 0.81 | +131.45 ± 1.52 | +23.09 ± 0.84 | +13.64 ± 0.92 | +17.22 ± 0.85 | +52.46 ± 2.17 | +7.51 ± 0.69 |
| Transformer S trained on Markov sources, seed 0 | the vote of the five | +59.02 ± 0.94 | +40.81 ± 0.77 | +123.20 ± 1.46 | +16.85 ± 0.83 | +10.74 ± 0.94 | +19.25 ± 0.93 | +150.14 ± 2.70 | +29.12 ± 0.88 |
| Transformer S trained on Markov sources, seed 0 | Context Tree Weighting | +37.57 ± 0.56 | +38.03 ± 0.58 | +98.23 ± 1.12 | +30.79 ± 0.74 | +24.92 ± 0.88 | +23.24 ± 0.74 | +35.25 ± 1.65 | +9.31 ± 0.40 |
| Transformer S trained on Markov sources, seed 1 | the five, mixed | +62.87 ± 0.94 | +44.83 ± 0.77 | +128.43 ± 1.49 | +21.13 ± 0.83 | +13.29 ± 0.92 | +22.90 ± 0.94 | +153.19 ± 2.72 | +33.43 ± 0.86 |
| Transformer S trained on Markov sources, seed 1 | LZP | +41.36 ± 0.76 | +39.28 ± 0.81 | +130.45 ± 1.51 | +23.07 ± 0.84 | +13.26 ± 0.91 | +16.90 ± 0.84 | +51.76 ± 2.15 | +7.22 ± 0.68 |
| Transformer S trained on Markov sources, seed 1 | the vote of the five | +58.56 ± 0.94 | +40.40 ± 0.76 | +122.20 ± 1.45 | +16.84 ± 0.83 | +10.36 ± 0.93 | +18.93 ± 0.92 | +149.44 ± 2.71 | +28.83 ± 0.87 |
| Transformer S trained on Markov sources, seed 1 | Context Tree Weighting | +37.11 ± 0.55 | +37.62 ± 0.57 | +97.23 ± 1.11 | +30.77 ± 0.74 | +24.54 ± 0.87 | +22.92 ± 0.73 | +34.56 ± 1.62 | +9.01 ± 0.40 |
| Transformer S trained on outputs of programs, seed 0 | the five, mixed | +84.27 ± 1.17 | +64.23 ± 0.94 | +145.94 ± 2.24 | +19.29 ± 0.95 | +27.76 ± 1.46 | +56.73 ± 1.44 | +184.59 ± 3.88 | +66.39 ± 1.22 |
| Transformer S trained on outputs of programs, seed 0 | LZP | +62.76 ± 0.90 | +58.68 ± 0.95 | +147.97 ± 2.26 | +21.23 ± 0.95 | +27.73 ± 1.48 | +50.73 ± 1.39 | +83.17 ± 2.45 | +40.18 ± 1.00 |
| Transformer S trained on outputs of programs, seed 0 | the vote of the five | +79.96 ± 1.16 | +59.80 ± 0.93 | +139.72 ± 2.20 | +15.00 ± 0.97 | +24.83 ± 1.47 | +52.76 ± 1.42 | +180.85 ± 3.87 | +61.79 ± 1.23 |
| Transformer S trained on outputs of programs, seed 0 | Context Tree Weighting | +58.51 ± 0.67 | +57.02 ± 0.72 | +114.74 ± 1.71 | +28.94 ± 0.84 | +39.01 ± 1.42 | +56.75 ± 1.25 | +65.96 ± 1.76 | +41.98 ± 0.78 |
| Transformer S trained on outputs of programs, seed 1 | the five, mixed | +101.89 ± 1.28 | +81.37 ± 1.10 | +174.84 ± 2.76 | +30.32 ± 0.80 | +42.33 ± 1.76 | +68.26 ± 1.65 | +204.62 ± 4.01 | +85.48 ± 1.57 |
| Transformer S trained on outputs of programs, seed 1 | LZP | +80.38 ± 1.03 | +75.82 ± 1.10 | +176.86 ± 2.78 | +32.27 ± 0.81 | +42.30 ± 1.77 | +62.26 ± 1.59 | +103.20 ± 2.67 | +59.26 ± 1.33 |
| Transformer S trained on outputs of programs, seed 1 | the vote of the five | +97.58 ± 1.27 | +76.95 ± 1.09 | +168.61 ± 2.72 | +26.03 ± 0.81 | +39.40 ± 1.77 | +64.29 ± 1.64 | +200.87 ± 3.99 | +80.87 ± 1.57 |
| Transformer S trained on outputs of programs, seed 1 | Context Tree Weighting | +76.13 ± 0.82 | +74.16 ± 0.89 | +143.63 ± 2.30 | +39.97 ± 0.77 | +53.59 ± 1.84 | +68.28 ± 1.48 | +85.99 ± 2.02 | +61.06 ± 1.16 |
| *sequences* | | *6000* | *5001* | *1047* | *990* | *978* | *1004* | *999* | *982* |

Mistakes, after 256 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | +12.72 ± 0.41 | +3.63 ± 0.15 | +1.10 ± 0.17 | -0.22 ± 0.16 | +0.50 ± 0.23 | +2.18 ± 0.30 | +58.22 ± 1.73 | +14.84 ± 0.47 |
| Transformer S, seed 0, 8000 steps | LZP | +1.99 ± 0.09 | +2.55 ± 0.10 | +3.35 ± 0.18 | +1.58 ± 0.16 | +2.25 ± 0.23 | +3.58 ± 0.28 | -0.78 ± 0.25 | +1.90 ± 0.25 |
| Transformer S, seed 0, 8000 steps | the vote of the five | +13.30 ± 0.41 | +4.26 ± 0.15 | +0.40 ± 0.18 | +0.15 ± 0.16 | +1.37 ± 0.23 | +3.76 ± 0.28 | +58.55 ± 1.72 | +15.90 ± 0.47 |
| Transformer S, seed 0, 8000 steps | Context Tree Weighting | -1.80 ± 0.12 | -1.11 ± 0.09 | -6.66 ± 0.21 | +0.34 ± 0.11 | +0.73 ± 0.14 | -0.20 ± 0.20 | -5.26 ± 0.55 | +0.55 ± 0.24 |
| Transformer S, seed 1, 8000 steps | the five, mixed | +11.72 ± 0.41 | +2.60 ± 0.15 | -0.43 ± 0.16 | -0.51 ± 0.16 | -0.51 ± 0.23 | +0.75 ± 0.29 | +57.37 ± 1.73 | +13.97 ± 0.46 |
| Transformer S, seed 1, 8000 steps | LZP | +0.99 ± 0.09 | +1.52 ± 0.09 | +1.82 ± 0.16 | +1.29 ± 0.15 | +1.24 ± 0.22 | +2.15 ± 0.25 | -1.62 ± 0.25 | +1.04 ± 0.23 |
| Transformer S, seed 1, 8000 steps | the vote of the five | +12.30 ± 0.41 | +3.23 ± 0.15 | -1.12 ± 0.16 | -0.14 ± 0.16 | +0.36 ± 0.22 | +2.33 ± 0.27 | +57.71 ± 1.72 | +15.03 ± 0.46 |
| Transformer S, seed 1, 8000 steps | Context Tree Weighting | -2.81 ± 0.13 | -2.15 ± 0.10 | -8.18 ± 0.23 | +0.06 ± 0.11 | -0.28 ± 0.14 | -1.63 ± 0.20 | -6.11 ± 0.60 | -0.32 ± 0.24 |
| Transformer S, seed 2, 8000 steps | the five, mixed | +12.54 ± 0.41 | +3.44 ± 0.15 | +0.71 ± 0.17 | -0.10 ± 0.17 | +0.23 ± 0.23 | +1.82 ± 0.30 | +58.09 ± 1.75 | +14.76 ± 0.46 |
| Transformer S, seed 2, 8000 steps | LZP | +1.81 ± 0.09 | +2.35 ± 0.10 | +2.97 ± 0.18 | +1.70 ± 0.16 | +1.99 ± 0.23 | +3.23 ± 0.26 | -0.91 ± 0.25 | +1.83 ± 0.26 |
| Transformer S, seed 2, 8000 steps | the vote of the five | +13.11 ± 0.41 | +4.06 ± 0.15 | +0.02 ± 0.18 | +0.27 ± 0.17 | +1.11 ± 0.23 | +3.40 ± 0.28 | +58.42 ± 1.73 | +15.83 ± 0.46 |
| Transformer S, seed 2, 8000 steps | Context Tree Weighting | -1.99 ± 0.13 | -1.31 ± 0.10 | -7.04 ± 0.22 | +0.46 ± 0.12 | +0.47 ± 0.15 | -0.55 ± 0.20 | -5.39 ± 0.60 | +0.48 ± 0.25 |
| Transformer S, seed 3, 8000 steps | the five, mixed | +12.13 ± 0.41 | +3.01 ± 0.15 | +0.15 ± 0.17 | -0.27 ± 0.16 | +0.09 ± 0.23 | +1.43 ± 0.29 | +57.80 ± 1.75 | +13.87 ± 0.46 |
| Transformer S, seed 3, 8000 steps | LZP | +1.40 ± 0.09 | +1.92 ± 0.10 | +2.40 ± 0.17 | +1.52 ± 0.16 | +1.85 ± 0.23 | +2.83 ± 0.26 | -1.19 ± 0.25 | +0.94 ± 0.24 |
| Transformer S, seed 3, 8000 steps | the vote of the five | +12.70 ± 0.41 | +3.63 ± 0.15 | -0.54 ± 0.17 | +0.09 ± 0.16 | +0.97 ± 0.23 | +3.01 ± 0.27 | +58.14 ± 1.74 | +14.93 ± 0.46 |
| Transformer S, seed 3, 8000 steps | Context Tree Weighting | -2.40 ± 0.13 | -1.74 ± 0.10 | -7.61 ± 0.23 | +0.29 ± 0.12 | +0.33 ± 0.15 | -0.95 ± 0.21 | -5.68 ± 0.61 | -0.42 ± 0.24 |
| Transformer S, twice as long, after 8000 steps | the five, mixed | +13.67 ± 0.41 | +4.68 ± 0.15 | +2.69 ± 0.20 | +0.59 ± 0.18 | +1.16 ± 0.24 | +3.34 ± 0.30 | +58.64 ± 1.72 | +15.81 ± 0.47 |
| Transformer S, twice as long, after 8000 steps | LZP | +2.94 ± 0.10 | +3.60 ± 0.10 | +4.94 ± 0.20 | +2.39 ± 0.17 | +2.92 ± 0.24 | +4.75 ± 0.28 | -0.35 ± 0.26 | +2.88 ± 0.26 |
| Transformer S, twice as long, after 8000 steps | the vote of the five | +14.24 ± 0.40 | +5.31 ± 0.15 | +2.00 ± 0.19 | +0.96 ± 0.18 | +2.04 ± 0.24 | +4.92 ± 0.28 | +58.97 ± 1.71 | +16.87 ± 0.46 |
| Transformer S, twice as long, after 8000 steps | Context Tree Weighting | -0.86 ± 0.12 | -0.06 ± 0.09 | -5.07 ± 0.21 | +1.16 ± 0.13 | +1.40 ± 0.15 | +0.97 ± 0.20 | -4.84 ± 0.53 | +1.52 ± 0.24 |
| Transformer S, twice as long, 16000 steps | the five, mixed | +11.40 ± 0.41 | +2.28 ± 0.15 | -1.28 ± 0.14 | -1.07 ± 0.15 | -0.96 ± 0.22 | +0.59 ± 0.28 | +57.06 ± 1.73 | +14.42 ± 0.46 |
| Transformer S, twice as long, 16000 steps | LZP | +0.67 ± 0.09 | +1.19 ± 0.09 | +0.97 ± 0.14 | +0.72 ± 0.14 | +0.80 ± 0.21 | +2.00 ± 0.25 | -1.93 ± 0.26 | +1.49 ± 0.23 |
| Transformer S, twice as long, 16000 steps | the vote of the five | +11.98 ± 0.41 | +2.91 ± 0.15 | -1.98 ± 0.15 | -0.71 ± 0.15 | -0.08 ± 0.22 | +2.17 ± 0.26 | +57.39 ± 1.71 | +15.48 ± 0.46 |
| Transformer S, twice as long, 16000 steps | Context Tree Weighting | -3.13 ± 0.13 | -2.47 ± 0.10 | -9.04 ± 0.23 | -0.51 ± 0.10 | -0.72 ± 0.14 | -1.78 ± 0.20 | -6.42 ± 0.60 | +0.14 ± 0.25 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 0 | -1.32 ± 0.06 | -1.35 ± 0.06 | -2.38 ± 0.13 | -0.86 ± 0.08 | -1.46 ± 0.11 | -1.59 ± 0.15 | -1.16 ± 0.18 | -0.41 ± 0.17 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 1 | -0.32 ± 0.05 | -0.32 ± 0.05 | -0.86 ± 0.12 | -0.57 ± 0.08 | -0.44 ± 0.10 | -0.16 ± 0.13 | -0.32 ± 0.18 | +0.45 ± 0.15 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 2 | -1.14 ± 0.06 | -1.16 ± 0.06 | -2.00 ± 0.14 | -0.97 ± 0.10 | -1.19 ± 0.12 | -1.23 ± 0.16 | -1.03 ± 0.21 | -0.34 ± 0.18 |
| Transformer S, twice as long, 16000 steps | the network of an hour, seed 3 | -0.73 ± 0.06 | -0.72 ± 0.06 | -1.44 ± 0.13 | -0.80 ± 0.09 | -1.05 ± 0.12 | -0.84 ± 0.15 | -0.74 ± 0.19 | +0.55 ± 0.17 |
| Transformer S trained on Markov sources, seed 0 | the five, mixed | +31.71 ± 0.49 | +21.85 ± 0.35 | +55.39 ± 0.79 | +8.69 ± 0.30 | +10.69 ± 0.50 | +14.40 ± 0.54 | +81.07 ± 1.65 | +18.08 ± 0.54 |
| Transformer S trained on Markov sources, seed 0 | LZP | +20.98 ± 0.37 | +20.76 ± 0.36 | +57.64 ± 0.79 | +10.49 ± 0.30 | +12.44 ± 0.52 | +15.80 ± 0.50 | +22.08 ± 1.24 | +5.15 ± 0.36 |
| Transformer S trained on Markov sources, seed 0 | the vote of the five | +32.28 ± 0.49 | +22.47 ± 0.34 | +54.69 ± 0.76 | +9.06 ± 0.30 | +11.56 ± 0.50 | +15.98 ± 0.54 | +81.41 ± 1.64 | +19.15 ± 0.53 |
| Transformer S trained on Markov sources, seed 0 | Context Tree Weighting | +17.18 ± 0.30 | +17.10 ± 0.30 | +47.63 ± 0.66 | +9.25 ± 0.29 | +10.92 ± 0.44 | +12.03 ± 0.41 | +17.59 ± 0.97 | +3.80 ± 0.23 |
| Transformer S trained on Markov sources, seed 1 | the five, mixed | +31.51 ± 0.49 | +21.64 ± 0.35 | +54.63 ± 0.77 | +8.73 ± 0.30 | +10.82 ± 0.49 | +14.13 ± 0.53 | +80.90 ± 1.66 | +17.94 ± 0.53 |
| Transformer S trained on Markov sources, seed 1 | LZP | +20.78 ± 0.36 | +20.56 ± 0.36 | +56.89 ± 0.78 | +10.53 ± 0.30 | +12.57 ± 0.51 | +15.53 ± 0.50 | +21.91 ± 1.21 | +5.01 ± 0.36 |
| Transformer S trained on Markov sources, seed 1 | the vote of the five | +32.08 ± 0.48 | +22.27 ± 0.34 | +53.94 ± 0.74 | +9.10 ± 0.30 | +11.69 ± 0.49 | +15.71 ± 0.53 | +81.23 ± 1.65 | +19.01 ± 0.53 |
| Transformer S trained on Markov sources, seed 1 | Context Tree Weighting | +16.98 ± 0.29 | +16.89 ± 0.29 | +46.88 ± 0.64 | +9.30 ± 0.29 | +11.05 ± 0.43 | +11.76 ± 0.40 | +17.42 ± 0.93 | +3.66 ± 0.23 |
| Transformer S trained on outputs of programs, seed 0 | the five, mixed | +33.61 ± 0.49 | +24.55 ± 0.37 | +57.04 ± 0.88 | +8.31 ± 0.28 | +12.72 ± 0.55 | +19.59 ± 0.57 | +78.96 ± 1.62 | +23.12 ± 0.59 |
| Transformer S trained on outputs of programs, seed 0 | LZP | +22.88 ± 0.37 | +23.46 ± 0.38 | +59.29 ± 0.89 | +10.10 ± 0.28 | +14.48 ± 0.58 | +21.00 ± 0.55 | +19.97 ± 1.17 | +10.19 ± 0.43 |
| Transformer S trained on outputs of programs, seed 0 | the vote of the five | +34.18 ± 0.48 | +25.17 ± 0.36 | +56.34 ± 0.85 | +8.67 ± 0.28 | +13.59 ± 0.55 | +21.17 ± 0.57 | +79.29 ± 1.60 | +24.18 ± 0.59 |
| Transformer S trained on outputs of programs, seed 0 | Context Tree Weighting | +19.08 ± 0.30 | +19.80 ± 0.31 | +49.28 ± 0.74 | +8.87 ± 0.27 | +12.95 ± 0.49 | +17.22 ± 0.46 | +15.48 ± 0.90 | +8.84 ± 0.33 |
| Transformer S trained on outputs of programs, seed 1 | the five, mixed | +38.63 ± 0.51 | +30.27 ± 0.43 | +66.71 ± 1.05 | +11.43 ± 0.33 | +18.55 ± 0.75 | +25.36 ± 0.71 | +80.51 ± 1.55 | +27.11 ± 0.66 |
| Transformer S trained on outputs of programs, seed 1 | LZP | +27.91 ± 0.42 | +29.18 ± 0.44 | +68.96 ± 1.06 | +13.22 ± 0.34 | +20.30 ± 0.78 | +26.76 ± 0.70 | +21.52 ± 1.20 | +14.18 ± 0.53 |
| Transformer S trained on outputs of programs, seed 1 | the vote of the five | +39.21 ± 0.50 | +30.89 ± 0.43 | +66.01 ± 1.03 | +11.79 ± 0.33 | +19.42 ± 0.75 | +26.93 ± 0.71 | +80.85 ± 1.53 | +28.17 ± 0.66 |
| Transformer S trained on outputs of programs, seed 1 | Context Tree Weighting | +24.11 ± 0.36 | +25.52 ± 0.38 | +58.95 ± 0.94 | +11.99 ± 0.33 | +18.78 ± 0.72 | +22.98 ± 0.61 | +17.04 ± 0.97 | +12.82 ± 0.45 |
| *sequences* | | *6000* | *5001* | *1047* | *990* | *978* | *1004* | *999* | *982* |

### Markov sources, 256 symbols

Regret, bits, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | -18.14 ± 0.19 |
| Transformer S, seed 0, 8000 steps | LZP | -19.90 ± 0.19 |
| Transformer S, seed 0, 8000 steps | the vote of the five | -20.50 ± 0.19 |
| Transformer S, seed 0, 8000 steps | Context Tree Weighting | +1.30 ± 0.05 |
| Transformer S, seed 1, 8000 steps | the five, mixed | -18.12 ± 0.19 |
| Transformer S, seed 1, 8000 steps | LZP | -19.88 ± 0.19 |
| Transformer S, seed 1, 8000 steps | the vote of the five | -20.48 ± 0.19 |
| Transformer S, seed 1, 8000 steps | Context Tree Weighting | +1.32 ± 0.05 |
| Transformer S trained on the classes, seed 0 | the five, mixed | +3.94 ± 0.24 |
| Transformer S trained on the classes, seed 0 | LZP | +2.17 ± 0.25 |
| Transformer S trained on the classes, seed 0 | the vote of the five | +1.57 ± 0.25 |
| Transformer S trained on the classes, seed 0 | Context Tree Weighting | +23.38 ± 0.20 |
| Transformer S trained on the classes, seed 1 | the five, mixed | +2.42 ± 0.19 |
| Transformer S trained on the classes, seed 1 | LZP | +0.66 ± 0.21 |
| Transformer S trained on the classes, seed 1 | the vote of the five | +0.06 ± 0.21 |
| Transformer S trained on the classes, seed 1 | Context Tree Weighting | +21.86 ± 0.17 |
| Transformer S trained on the classes, seed 2 | the five, mixed | +6.66 ± 0.23 |
| Transformer S trained on the classes, seed 2 | LZP | +4.90 ± 0.25 |
| Transformer S trained on the classes, seed 2 | the vote of the five | +4.30 ± 0.24 |
| Transformer S trained on the classes, seed 2 | Context Tree Weighting | +26.10 ± 0.23 |
| Transformer S trained on the classes, seed 3 | the five, mixed | +5.25 ± 0.20 |
| Transformer S trained on the classes, seed 3 | LZP | +3.49 ± 0.22 |
| Transformer S trained on the classes, seed 3 | the vote of the five | +2.89 ± 0.22 |
| Transformer S trained on the classes, seed 3 | Context Tree Weighting | +24.69 ± 0.20 |
| Transformer S trained on outputs of programs, seed 0 | the five, mixed | +22.39 ± 0.36 |
| Transformer S trained on outputs of programs, seed 0 | LZP | +20.62 ± 0.38 |
| Transformer S trained on outputs of programs, seed 0 | the vote of the five | +20.02 ± 0.37 |
| Transformer S trained on outputs of programs, seed 0 | Context Tree Weighting | +41.83 ± 0.37 |
| Transformer S trained on outputs of programs, seed 1 | the five, mixed | +28.35 ± 0.41 |
| Transformer S trained on outputs of programs, seed 1 | LZP | +26.58 ± 0.43 |
| Transformer S trained on outputs of programs, seed 1 | the vote of the five | +25.98 ± 0.42 |
| Transformer S trained on outputs of programs, seed 1 | Context Tree Weighting | +47.79 ± 0.42 |
| *sequences* | | *6000* |

Mistakes, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | -9.63 ± 0.11 |
| Transformer S, seed 0, 8000 steps | LZP | -7.49 ± 0.09 |
| Transformer S, seed 0, 8000 steps | the vote of the five | -8.11 ± 0.10 |
| Transformer S, seed 0, 8000 steps | Context Tree Weighting | +0.59 ± 0.04 |
| Transformer S, seed 1, 8000 steps | the five, mixed | -9.62 ± 0.11 |
| Transformer S, seed 1, 8000 steps | LZP | -7.48 ± 0.09 |
| Transformer S, seed 1, 8000 steps | the vote of the five | -8.10 ± 0.10 |
| Transformer S, seed 1, 8000 steps | Context Tree Weighting | +0.60 ± 0.04 |
| Transformer S trained on the classes, seed 0 | the five, mixed | -2.98 ± 0.10 |
| Transformer S trained on the classes, seed 0 | LZP | -0.84 ± 0.10 |
| Transformer S trained on the classes, seed 0 | the vote of the five | -1.47 ± 0.09 |
| Transformer S trained on the classes, seed 0 | Context Tree Weighting | +7.23 ± 0.11 |
| Transformer S trained on the classes, seed 1 | the five, mixed | -3.08 ± 0.09 |
| Transformer S trained on the classes, seed 1 | LZP | -0.94 ± 0.09 |
| Transformer S trained on the classes, seed 1 | the vote of the five | -1.56 ± 0.09 |
| Transformer S trained on the classes, seed 1 | Context Tree Weighting | +7.13 ± 0.11 |
| Transformer S trained on the classes, seed 2 | the five, mixed | -2.15 ± 0.10 |
| Transformer S trained on the classes, seed 2 | LZP | -0.01 ± 0.10 |
| Transformer S trained on the classes, seed 2 | the vote of the five | -0.64 ± 0.09 |
| Transformer S trained on the classes, seed 2 | Context Tree Weighting | +8.06 ± 0.12 |
| Transformer S trained on the classes, seed 3 | the five, mixed | -1.83 ± 0.09 |
| Transformer S trained on the classes, seed 3 | LZP | +0.31 ± 0.10 |
| Transformer S trained on the classes, seed 3 | the vote of the five | -0.31 ± 0.09 |
| Transformer S trained on the classes, seed 3 | Context Tree Weighting | +8.38 ± 0.12 |
| Transformer S trained on outputs of programs, seed 0 | the five, mixed | -1.70 ± 0.10 |
| Transformer S trained on outputs of programs, seed 0 | LZP | +0.44 ± 0.10 |
| Transformer S trained on outputs of programs, seed 0 | the vote of the five | -0.19 ± 0.10 |
| Transformer S trained on outputs of programs, seed 0 | Context Tree Weighting | +8.51 ± 0.12 |
| Transformer S trained on outputs of programs, seed 1 | the five, mixed | +1.64 ± 0.14 |
| Transformer S trained on outputs of programs, seed 1 | LZP | +3.78 ± 0.14 |
| Transformer S trained on outputs of programs, seed 1 | the vote of the five | +3.15 ± 0.14 |
| Transformer S trained on outputs of programs, seed 1 | Context Tree Weighting | +11.85 ± 0.17 |
| *sequences* | | *6000* |

### Outputs of programs, 2 symbols, 256 symbols

Regret, bits, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | -4.33 ± 0.12 |
| Transformer S, seed 0, 8000 steps | LZP | -4.99 ± 0.13 |
| Transformer S, seed 0, 8000 steps | the vote of the five | -5.59 ± 0.13 |
| Transformer S, seed 0, 8000 steps | Context Tree Weighting | -2.25 ± 0.08 |
| Transformer S, seed 1, 8000 steps | the five, mixed | -4.13 ± 0.13 |
| Transformer S, seed 1, 8000 steps | LZP | -4.78 ± 0.14 |
| Transformer S, seed 1, 8000 steps | the vote of the five | -5.38 ± 0.14 |
| Transformer S, seed 1, 8000 steps | Context Tree Weighting | -2.05 ± 0.10 |
| Transformer S trained on the classes, seed 0 | the five, mixed | +1.13 ± 0.23 |
| Transformer S trained on the classes, seed 0 | LZP | +0.47 ± 0.24 |
| Transformer S trained on the classes, seed 0 | the vote of the five | -0.13 ± 0.23 |
| Transformer S trained on the classes, seed 0 | Context Tree Weighting | +3.21 ± 0.24 |
| Transformer S trained on the classes, seed 1 | the five, mixed | +0.31 ± 0.18 |
| Transformer S trained on the classes, seed 1 | LZP | -0.35 ± 0.19 |
| Transformer S trained on the classes, seed 1 | the vote of the five | -0.95 ± 0.17 |
| Transformer S trained on the classes, seed 1 | Context Tree Weighting | +2.39 ± 0.18 |
| Transformer S trained on the classes, seed 2 | the five, mixed | +3.60 ± 0.26 |
| Transformer S trained on the classes, seed 2 | LZP | +2.95 ± 0.27 |
| Transformer S trained on the classes, seed 2 | the vote of the five | +2.35 ± 0.26 |
| Transformer S trained on the classes, seed 2 | Context Tree Weighting | +5.69 ± 0.28 |
| Transformer S trained on the classes, seed 3 | the five, mixed | +1.99 ± 0.20 |
| Transformer S trained on the classes, seed 3 | LZP | +1.34 ± 0.21 |
| Transformer S trained on the classes, seed 3 | the vote of the five | +0.74 ± 0.20 |
| Transformer S trained on the classes, seed 3 | Context Tree Weighting | +4.07 ± 0.22 |
| Transformer S trained on Markov sources, seed 0 | the five, mixed | -0.61 ± 0.12 |
| Transformer S trained on Markov sources, seed 0 | LZP | -1.26 ± 0.13 |
| Transformer S trained on Markov sources, seed 0 | the vote of the five | -1.86 ± 0.12 |
| Transformer S trained on Markov sources, seed 0 | Context Tree Weighting | +1.47 ± 0.10 |
| Transformer S trained on Markov sources, seed 1 | the five, mixed | -0.64 ± 0.11 |
| Transformer S trained on Markov sources, seed 1 | LZP | -1.29 ± 0.13 |
| Transformer S trained on Markov sources, seed 1 | the vote of the five | -1.89 ± 0.12 |
| Transformer S trained on Markov sources, seed 1 | Context Tree Weighting | +1.44 ± 0.10 |
| *sequences* | | *6000* |

Mistakes, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | -0.61 ± 0.04 |
| Transformer S, seed 0, 8000 steps | LZP | -0.76 ± 0.04 |
| Transformer S, seed 0, 8000 steps | the vote of the five | -0.20 ± 0.03 |
| Transformer S, seed 0, 8000 steps | Context Tree Weighting | -0.18 ± 0.03 |
| Transformer S, seed 1, 8000 steps | the five, mixed | -0.52 ± 0.04 |
| Transformer S, seed 1, 8000 steps | LZP | -0.66 ± 0.04 |
| Transformer S, seed 1, 8000 steps | the vote of the five | -0.11 ± 0.04 |
| Transformer S, seed 1, 8000 steps | Context Tree Weighting | -0.09 ± 0.04 |
| Transformer S trained on the classes, seed 0 | the five, mixed | +0.46 ± 0.09 |
| Transformer S trained on the classes, seed 0 | LZP | +0.32 ± 0.09 |
| Transformer S trained on the classes, seed 0 | the vote of the five | +0.88 ± 0.09 |
| Transformer S trained on the classes, seed 0 | Context Tree Weighting | +0.90 ± 0.09 |
| Transformer S trained on the classes, seed 1 | the five, mixed | -0.23 ± 0.03 |
| Transformer S trained on the classes, seed 1 | LZP | -0.38 ± 0.02 |
| Transformer S trained on the classes, seed 1 | the vote of the five | +0.18 ± 0.02 |
| Transformer S trained on the classes, seed 1 | Context Tree Weighting | +0.20 ± 0.02 |
| Transformer S trained on the classes, seed 2 | the five, mixed | +0.17 ± 0.06 |
| Transformer S trained on the classes, seed 2 | LZP | +0.03 ± 0.06 |
| Transformer S trained on the classes, seed 2 | the vote of the five | +0.58 ± 0.06 |
| Transformer S trained on the classes, seed 2 | Context Tree Weighting | +0.60 ± 0.06 |
| Transformer S trained on the classes, seed 3 | the five, mixed | -0.29 ± 0.03 |
| Transformer S trained on the classes, seed 3 | LZP | -0.43 ± 0.03 |
| Transformer S trained on the classes, seed 3 | the vote of the five | +0.12 ± 0.03 |
| Transformer S trained on the classes, seed 3 | Context Tree Weighting | +0.14 ± 0.02 |
| Transformer S trained on Markov sources, seed 0 | the five, mixed | -0.16 ± 0.04 |
| Transformer S trained on Markov sources, seed 0 | LZP | -0.31 ± 0.04 |
| Transformer S trained on Markov sources, seed 0 | the vote of the five | +0.25 ± 0.04 |
| Transformer S trained on Markov sources, seed 0 | Context Tree Weighting | +0.27 ± 0.03 |
| Transformer S trained on Markov sources, seed 1 | the five, mixed | -0.15 ± 0.04 |
| Transformer S trained on Markov sources, seed 1 | LZP | -0.30 ± 0.04 |
| Transformer S trained on Markov sources, seed 1 | the vote of the five | +0.26 ± 0.04 |
| Transformer S trained on Markov sources, seed 1 | Context Tree Weighting | +0.28 ± 0.03 |
| *sequences* | | *6000* |

### Outputs of programs, 17 symbols, 256 symbols

Regret, bits, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | -13.32 ± 0.39 |
| Transformer S, seed 0, 8000 steps | LZP | -17.12 ± 0.38 |
| Transformer S, seed 0, 8000 steps | the vote of the five | -15.28 ± 0.40 |
| Transformer S, seed 1, 8000 steps | the five, mixed | -14.75 ± 0.34 |
| Transformer S, seed 1, 8000 steps | LZP | -18.56 ± 0.36 |
| Transformer S, seed 1, 8000 steps | the vote of the five | -16.72 ± 0.37 |
| *sequences* | | *6000* |

Mistakes, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, 8000 steps | the five, mixed | -0.18 ± 0.08 |
| Transformer S, seed 0, 8000 steps | LZP | -1.07 ± 0.08 |
| Transformer S, seed 0, 8000 steps | the vote of the five | -0.15 ± 0.08 |
| Transformer S, seed 1, 8000 steps | the five, mixed | -0.56 ± 0.06 |
| Transformer S, seed 1, 8000 steps | LZP | -1.46 ± 0.07 |
| Transformer S, seed 1, 8000 steps | the vote of the five | -0.53 ± 0.06 |
| *sequences* | | *6000* |

### The classes, up to 1 024 symbols

Regret, bits, after 256 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +22.29 ± 1.57 | +1.61 ± 0.65 | +8.40 ± 0.86 | -16.44 ± 0.98 | -11.90 ± 1.28 | +2.19 ± 1.14 | +120.82 ± 6.24 | +28.09 ± 1.45 |
| Transformer S, seed 0, a window of 256 | LZP | +0.44 ± 0.56 | -3.92 ± 0.53 | +10.41 ± 0.87 | -14.43 ± 0.97 | -12.38 ± 1.25 | -4.46 ± 1.31 | +21.22 ± 1.59 | +2.44 ± 0.86 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +18.12 ± 1.57 | -2.65 ± 0.65 | +2.69 ± 0.87 | -20.53 ± 0.97 | -14.79 ± 1.28 | -1.66 ± 1.19 | +117.09 ± 6.20 | +23.27 ± 1.50 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | -3.14 ± 0.46 | -4.46 ± 0.37 | -22.32 ± 0.82 | -6.66 ± 0.44 | -0.09 ± 0.54 | +3.17 ± 0.66 | +3.11 ± 1.98 | +3.93 ± 0.67 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +16.00 ± 1.50 | -3.52 ± 0.62 | -6.50 ± 0.62 | -18.52 ± 0.99 | -13.97 ± 1.29 | -1.29 ± 1.08 | +109.00 ± 6.03 | +24.66 ± 1.39 |
| Transformer S, seed 1, a window of 256 | LZP | -5.85 ± 0.48 | -9.05 ± 0.48 | -4.48 ± 0.63 | -16.51 ± 0.98 | -14.44 ± 1.27 | -7.93 ± 1.30 | +9.40 ± 1.29 | -0.99 ± 0.74 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +11.83 ± 1.50 | -7.78 ± 0.62 | -12.20 ± 0.71 | -22.61 ± 0.99 | -16.86 ± 1.29 | -5.14 ± 1.11 | +105.27 ± 5.99 | +19.84 ± 1.46 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | -9.44 ± 0.53 | -9.59 ± 0.48 | -37.21 ± 1.12 | -8.74 ± 0.46 | -2.15 ± 0.61 | -0.30 ± 0.68 | -8.72 ± 2.07 | +0.50 ± 0.67 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +20.67 ± 1.55 | +0.32 ± 0.63 | +4.75 ± 0.86 | -17.14 ± 0.94 | -12.01 ± 1.23 | +2.36 ± 1.14 | +117.65 ± 6.21 | +25.82 ± 1.43 |
| Transformer S, seed 2, a window of 256 | LZP | -1.18 ± 0.54 | -5.22 ± 0.52 | +6.76 ± 0.87 | -15.14 ± 0.93 | -12.48 ± 1.22 | -4.28 ± 1.35 | +18.04 ± 1.55 | +0.17 ± 0.88 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +16.50 ± 1.55 | -3.95 ± 0.63 | -0.96 ± 0.88 | -21.24 ± 0.94 | -14.90 ± 1.23 | -1.48 ± 1.19 | +113.91 ± 6.16 | +21.00 ± 1.49 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | -4.77 ± 0.49 | -5.75 ± 0.41 | -25.97 ± 0.95 | -7.37 ± 0.49 | -0.20 ± 0.64 | +3.35 ± 0.72 | -0.07 ± 2.02 | +1.66 ± 0.65 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +16.96 ± 1.52 | -2.88 ± 0.61 | -3.51 ± 0.76 | -17.70 ± 0.95 | -13.83 ± 1.23 | -0.45 ± 1.08 | +111.48 ± 6.14 | +23.04 ± 1.43 |
| Transformer S, seed 3, a window of 256 | LZP | -4.89 ± 0.50 | -8.41 ± 0.48 | -1.50 ± 0.77 | -15.70 ± 0.94 | -14.31 ± 1.21 | -7.10 ± 1.31 | +11.87 ± 1.45 | -2.60 ± 0.81 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +12.79 ± 1.52 | -7.15 ± 0.61 | -9.22 ± 0.82 | -21.80 ± 0.95 | -16.73 ± 1.23 | -4.30 ± 1.12 | +107.74 ± 6.10 | +18.22 ± 1.50 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | -8.48 ± 0.52 | -8.95 ± 0.46 | -34.23 ± 1.10 | -7.93 ± 0.50 | -2.02 ± 0.63 | +0.53 ± 0.69 | -6.24 ± 2.08 | -1.12 ± 0.64 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +14.78 ± 1.51 | -4.81 ± 0.62 | -9.17 ± 0.55 | -20.42 ± 0.95 | -15.40 ± 1.26 | -2.46 ± 1.03 | +108.06 ± 6.06 | +25.52 ± 1.39 |
| Transformer S, twice as long, a window of 256 | LZP | -7.08 ± 0.48 | -10.34 ± 0.47 | -7.16 ± 0.56 | -18.42 ± 0.94 | -15.88 ± 1.24 | -9.11 ± 1.28 | +8.46 ± 1.30 | -0.13 ± 0.71 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +10.60 ± 1.51 | -9.07 ± 0.63 | -14.88 ± 0.65 | -24.52 ± 0.94 | -18.30 ± 1.25 | -6.31 ± 1.08 | +104.33 ± 6.01 | +20.70 ± 1.46 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | -10.66 ± 0.55 | -10.87 ± 0.49 | -39.89 ± 1.15 | -10.65 ± 0.46 | -3.59 ± 0.54 | -1.48 ± 0.67 | -9.66 ± 2.14 | +1.35 ± 0.67 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -7.52 ± 0.22 | -6.42 ± 0.23 | -17.57 ± 0.55 | -3.99 ± 0.21 | -3.50 ± 0.35 | -4.65 ± 0.45 | -12.76 ± 0.62 | -2.57 ± 0.40 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -1.23 ± 0.14 | -1.29 ± 0.14 | -2.67 ± 0.28 | -1.91 ± 0.19 | -1.44 ± 0.32 | -1.17 ± 0.41 | -0.94 ± 0.47 | +0.86 ± 0.32 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -5.90 ± 0.23 | -5.12 ± 0.24 | -13.92 ± 0.54 | -3.28 ± 0.25 | -3.39 ± 0.46 | -4.83 ± 0.57 | -9.58 ± 0.67 | -0.30 ± 0.48 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -2.18 ± 0.18 | -1.92 ± 0.19 | -5.66 ± 0.42 | -2.72 ± 0.24 | -1.57 ± 0.46 | -2.01 ± 0.45 | -3.41 ± 0.52 | +2.47 ± 0.38 |
| *sequences* | | *2000* | *1653* | *325* | *355* | *330* | *323* | *347* | *320* |

Mistakes, after 256 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +12.93 ± 0.71 | +3.70 ± 0.26 | +0.94 ± 0.30 | -0.08 ± 0.27 | +0.67 ± 0.43 | +2.60 ± 0.52 | +56.88 ± 2.90 | +14.93 ± 0.82 |
| Transformer S, seed 0, a window of 256 | LZP | +1.95 ± 0.16 | +2.62 ± 0.17 | +3.26 ± 0.32 | +1.73 ± 0.26 | +2.46 ± 0.40 | +3.77 ± 0.45 | -1.28 ± 0.40 | +1.98 ± 0.42 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +13.47 ± 0.70 | +4.32 ± 0.26 | +0.30 ± 0.32 | +0.31 ± 0.27 | +1.58 ± 0.42 | +4.31 ± 0.48 | +57.05 ± 2.87 | +15.69 ± 0.81 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | -1.72 ± 0.21 | -0.83 ± 0.16 | -6.50 ± 0.37 | +0.44 ± 0.18 | +1.23 ± 0.27 | +0.02 ± 0.33 | -5.95 ± 0.95 | +0.53 ± 0.41 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +11.99 ± 0.71 | +2.69 ± 0.26 | -0.68 ± 0.27 | -0.23 ± 0.27 | -0.47 ± 0.41 | +1.20 ± 0.52 | +56.27 ± 2.91 | +14.12 ± 0.78 |
| Transformer S, seed 1, a window of 256 | LZP | +1.01 ± 0.15 | +1.61 ± 0.16 | +1.64 ± 0.28 | +1.58 ± 0.26 | +1.32 ± 0.37 | +2.38 ± 0.43 | -1.88 ± 0.41 | +1.17 ± 0.39 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +12.53 ± 0.70 | +3.31 ± 0.25 | -1.32 ± 0.30 | +0.16 ± 0.27 | +0.43 ± 0.40 | +2.92 ± 0.48 | +56.45 ± 2.88 | +14.88 ± 0.77 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | -2.66 ± 0.22 | -1.84 ± 0.16 | -8.12 ± 0.39 | +0.28 ± 0.18 | +0.08 ± 0.23 | -1.38 ± 0.33 | -6.56 ± 1.01 | -0.28 ± 0.41 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +12.69 ± 0.72 | +3.41 ± 0.26 | +0.87 ± 0.29 | +0.10 ± 0.28 | +0.15 ± 0.41 | +1.79 ± 0.52 | +56.92 ± 2.95 | +14.64 ± 0.79 |
| Transformer S, seed 2, a window of 256 | LZP | +1.71 ± 0.16 | +2.33 ± 0.17 | +3.19 ± 0.32 | +1.91 ± 0.27 | +1.94 ± 0.38 | +2.96 ± 0.44 | -1.24 ± 0.42 | +1.69 ± 0.45 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +13.23 ± 0.71 | +4.03 ± 0.25 | +0.23 ± 0.32 | +0.49 ± 0.28 | +1.05 ± 0.39 | +3.50 ± 0.48 | +57.09 ± 2.92 | +15.41 ± 0.78 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | -1.96 ± 0.23 | -1.13 ± 0.16 | -6.57 ± 0.40 | +0.62 ± 0.19 | +0.71 ± 0.27 | -0.80 ± 0.35 | -5.92 ± 1.03 | +0.25 ± 0.41 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +12.23 ± 0.71 | +2.97 ± 0.26 | -0.05 ± 0.29 | -0.12 ± 0.28 | -0.01 ± 0.40 | +1.58 ± 0.53 | +56.35 ± 2.93 | +13.96 ± 0.81 |
| Transformer S, seed 3, a window of 256 | LZP | +1.25 ± 0.16 | +1.90 ± 0.16 | +2.27 ± 0.31 | +1.68 ± 0.27 | +1.78 ± 0.36 | +2.75 ± 0.44 | -1.81 ± 0.41 | +1.01 ± 0.42 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +12.78 ± 0.71 | +3.59 ± 0.25 | -0.69 ± 0.32 | +0.26 ± 0.28 | +0.90 ± 0.38 | +3.29 ± 0.48 | +56.52 ± 2.91 | +14.72 ± 0.79 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | -2.41 ± 0.23 | -1.56 ± 0.16 | -7.49 ± 0.41 | +0.39 ± 0.19 | +0.55 ± 0.23 | -1.01 ± 0.35 | -6.49 ± 1.04 | -0.43 ± 0.41 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +11.59 ± 0.71 | +2.26 ± 0.26 | -1.51 ± 0.25 | -0.87 ± 0.25 | -0.84 ± 0.41 | +0.74 ± 0.51 | +56.04 ± 2.91 | +14.29 ± 0.81 |
| Transformer S, twice as long, a window of 256 | LZP | +0.61 ± 0.15 | +1.18 ± 0.15 | +0.81 ± 0.25 | +0.94 ± 0.24 | +0.95 ± 0.36 | +1.91 ± 0.41 | -2.12 ± 0.43 | +1.35 ± 0.38 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +12.13 ± 0.71 | +2.88 ± 0.26 | -2.15 ± 0.27 | -0.48 ± 0.25 | +0.06 ± 0.39 | +2.45 ± 0.46 | +56.21 ± 2.88 | +15.06 ± 0.79 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | -3.06 ± 0.23 | -2.27 ± 0.16 | -8.95 ± 0.40 | -0.36 ± 0.17 | -0.28 ± 0.22 | -1.85 ± 0.33 | -6.79 ± 1.03 | -0.10 ± 0.41 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -1.34 ± 0.10 | -1.44 ± 0.10 | -2.45 ± 0.24 | -0.79 ± 0.13 | -1.51 ± 0.20 | -1.86 ± 0.28 | -0.84 ± 0.28 | -0.63 ± 0.28 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -0.40 ± 0.09 | -0.43 ± 0.09 | -0.83 ± 0.21 | -0.64 ± 0.13 | -0.37 ± 0.16 | -0.47 ± 0.23 | -0.23 ± 0.29 | +0.18 ± 0.26 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -1.10 ± 0.11 | -1.15 ± 0.11 | -2.38 ± 0.23 | -0.97 ± 0.17 | -0.99 ± 0.20 | -1.05 ± 0.28 | -0.88 ± 0.34 | -0.34 ± 0.32 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -0.64 ± 0.10 | -0.71 ± 0.10 | -1.46 ± 0.24 | -0.75 ± 0.14 | -0.83 ± 0.18 | -0.84 ± 0.26 | -0.31 ± 0.32 | +0.34 ± 0.30 |
| *sequences* | | *2000* | *1653* | *325* | *355* | *330* | *323* | *347* | *320* |

Regret, bits, after 512 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +70.46 ± 3.26 | +31.10 ± 1.32 | +29.48 ± 1.95 | -2.96 ± 1.61 | +7.20 ± 2.35 | +41.42 ± 2.70 | +257.92 ± 13.86 | +84.78 ± 3.33 |
| Transformer S, seed 0, a window of 256 | LZP | +27.58 ± 1.30 | +18.43 ± 1.05 | +31.49 ± 1.97 | -0.86 ± 1.61 | +5.56 ± 2.32 | +31.30 ± 2.93 | +71.17 ± 4.96 | +26.86 ± 2.11 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +65.26 ± 3.26 | +25.70 ± 1.31 | +23.38 ± 1.94 | -7.62 ± 1.59 | +3.81 ± 2.36 | +36.14 ± 2.74 | +253.71 ± 13.83 | +77.08 ± 3.37 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +18.80 ± 0.84 | +16.39 ± 0.73 | -7.25 ± 1.17 | +6.99 ± 0.97 | +22.10 ± 1.64 | +37.22 ± 1.83 | +30.30 ± 3.28 | +23.90 ± 1.35 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +57.94 ± 3.11 | +21.13 ± 1.25 | +2.10 ± 1.34 | -6.51 ± 1.60 | +2.15 ± 2.25 | +33.26 ± 2.51 | +233.27 ± 13.34 | +78.44 ± 3.06 |
| Transformer S, seed 1, a window of 256 | LZP | +15.06 ± 1.13 | +8.46 ± 0.95 | +4.11 ± 1.36 | -4.40 ± 1.59 | +0.51 ± 2.25 | +23.14 ± 2.80 | +46.52 ± 4.29 | +20.52 ± 1.90 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +52.74 ± 3.11 | +15.73 ± 1.24 | -4.00 ± 1.39 | -11.17 ± 1.58 | -1.24 ± 2.25 | +27.98 ± 2.55 | +229.06 ± 13.32 | +70.73 ± 3.12 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +6.28 ± 0.86 | +6.41 ± 0.81 | -34.64 ± 1.40 | +3.45 ± 0.96 | +17.05 ± 1.51 | +29.06 ± 1.62 | +5.66 ± 3.15 | +17.56 ± 1.21 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +67.03 ± 3.22 | +28.31 ± 1.29 | +21.93 ± 1.88 | -3.87 ± 1.51 | +5.76 ± 2.30 | +41.22 ± 2.80 | +251.51 ± 13.75 | +80.71 ± 3.21 |
| Transformer S, seed 2, a window of 256 | LZP | +24.16 ± 1.27 | +15.64 ± 1.04 | +23.95 ± 1.90 | -1.77 ± 1.51 | +4.12 ± 2.31 | +31.10 ± 3.09 | +64.75 ± 4.83 | +22.79 ± 2.06 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +61.84 ± 3.22 | +22.91 ± 1.29 | +15.84 ± 1.89 | -8.53 ± 1.50 | +2.37 ± 2.30 | +35.94 ± 2.83 | +247.30 ± 13.73 | +73.00 ± 3.26 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +15.38 ± 0.86 | +13.59 ± 0.78 | -14.80 ± 1.36 | +6.08 ± 1.02 | +20.66 ± 1.66 | +37.02 ± 1.94 | +23.89 ± 3.26 | +19.83 ± 1.24 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +60.02 ± 3.17 | +22.08 ± 1.24 | +8.77 ± 1.64 | -5.17 ± 1.53 | +1.59 ± 2.16 | +34.30 ± 2.56 | +240.76 ± 13.61 | +74.62 ± 3.17 |
| Transformer S, seed 3, a window of 256 | LZP | +17.15 ± 1.19 | +9.41 ± 0.96 | +10.78 ± 1.65 | -3.07 ± 1.53 | -0.05 ± 2.16 | +24.18 ± 2.87 | +54.01 ± 4.64 | +16.70 ± 1.93 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +54.83 ± 3.17 | +16.68 ± 1.23 | +2.67 ± 1.66 | -9.83 ± 1.52 | -1.80 ± 2.16 | +29.02 ± 2.60 | +236.55 ± 13.59 | +66.91 ± 3.23 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +8.36 ± 0.86 | +7.36 ± 0.77 | -27.97 ± 1.45 | +4.78 ± 1.01 | +16.49 ± 1.45 | +30.10 ± 1.66 | +13.14 ± 3.28 | +13.74 ± 1.20 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +54.80 ± 3.14 | +17.44 ± 1.25 | -3.32 ± 1.16 | -11.22 ± 1.48 | -2.12 ± 2.10 | +29.01 ± 2.37 | +232.79 ± 13.48 | +78.83 ± 3.14 |
| Transformer S, twice as long, a window of 256 | LZP | +11.93 ± 1.12 | +4.77 ± 0.91 | -1.31 ± 1.17 | -9.12 ± 1.48 | -3.76 ± 2.10 | +18.89 ± 2.69 | +46.03 ± 4.36 | +20.90 ± 1.87 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +49.61 ± 3.14 | +12.04 ± 1.25 | -9.42 ± 1.20 | -15.88 ± 1.46 | -5.51 ± 2.10 | +23.73 ± 2.41 | +228.57 ± 13.46 | +71.12 ± 3.21 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +3.15 ± 0.88 | +2.73 ± 0.80 | -40.06 ± 1.38 | -1.27 ± 0.85 | +12.78 ± 1.23 | +24.81 ± 1.54 | +5.17 ± 3.35 | +17.94 ± 1.26 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -15.65 ± 0.42 | -13.66 ± 0.43 | -32.80 ± 1.16 | -8.26 ± 0.41 | -9.32 ± 0.71 | -12.42 ± 0.84 | -25.14 ± 1.26 | -5.96 ± 0.69 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -3.13 ± 0.24 | -3.69 ± 0.24 | -5.42 ± 0.54 | -4.71 ± 0.38 | -4.27 ± 0.58 | -4.25 ± 0.64 | -0.49 ± 0.77 | +0.39 ± 0.53 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -12.23 ± 0.43 | -10.87 ± 0.44 | -25.25 ± 1.11 | -7.35 ± 0.51 | -7.88 ± 0.88 | -12.22 ± 1.05 | -18.72 ± 1.27 | -1.88 ± 0.80 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -5.22 ± 0.32 | -4.64 ± 0.34 | -12.09 ± 0.85 | -6.05 ± 0.47 | -3.71 ± 0.72 | -5.29 ± 0.79 | -7.98 ± 0.92 | +4.21 ± 0.61 |
| *sequences* | | *2000* | *1653* | *325* | *355* | *330* | *323* | *347* | *320* |

Mistakes, after 512 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +33.69 ± 1.45 | +16.71 ± 0.54 | +5.55 ± 0.57 | +6.95 ± 0.50 | +11.58 ± 0.90 | +20.94 ± 1.03 | +114.55 ± 6.37 | +39.91 ± 1.67 |
| Transformer S, seed 0, a window of 256 | LZP | +12.15 ± 0.45 | +13.06 ± 0.39 | +7.88 ± 0.61 | +8.80 ± 0.50 | +13.22 ± 0.92 | +22.40 ± 1.08 | +7.79 ± 1.79 | +13.47 ± 0.88 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +34.25 ± 1.45 | +17.35 ± 0.55 | +4.90 ± 0.59 | +7.33 ± 0.50 | +12.54 ± 0.89 | +22.94 ± 1.03 | +114.72 ± 6.34 | +40.44 ± 1.66 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +5.03 ± 0.31 | +6.38 ± 0.29 | -1.89 ± 0.52 | +5.39 ± 0.44 | +9.28 ± 0.65 | +11.85 ± 0.70 | -1.39 ± 1.08 | +7.38 ± 0.65 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +31.57 ± 1.45 | +14.52 ± 0.52 | +2.37 ± 0.45 | +6.73 ± 0.51 | +9.12 ± 0.81 | +17.46 ± 0.95 | +112.79 ± 6.39 | +38.12 ± 1.60 |
| Transformer S, seed 1, a window of 256 | LZP | +10.03 ± 0.42 | +10.87 ± 0.35 | +4.70 ± 0.48 | +8.58 ± 0.51 | +10.77 ± 0.82 | +18.91 ± 0.97 | +6.03 ± 1.74 | +11.67 ± 0.80 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +32.13 ± 1.45 | +15.16 ± 0.52 | +1.72 ± 0.48 | +7.12 ± 0.51 | +10.08 ± 0.80 | +19.45 ± 0.94 | +112.96 ± 6.36 | +38.65 ± 1.59 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +2.92 ± 0.31 | +4.19 ± 0.27 | -5.07 ± 0.46 | +5.17 ± 0.45 | +6.82 ± 0.52 | +8.37 ± 0.60 | -3.16 ± 1.21 | +5.59 ± 0.63 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +33.05 ± 1.46 | +15.97 ± 0.53 | +5.08 ± 0.55 | +7.55 ± 0.53 | +10.36 ± 0.84 | +18.82 ± 0.98 | +114.44 ± 6.46 | +39.25 ± 1.61 |
| Transformer S, seed 2, a window of 256 | LZP | +11.51 ± 0.44 | +12.31 ± 0.36 | +7.41 ± 0.59 | +9.40 ± 0.53 | +12.00 ± 0.87 | +20.28 ± 1.01 | +7.68 ± 1.80 | +12.80 ± 0.85 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +33.61 ± 1.46 | +16.60 ± 0.53 | +4.43 ± 0.57 | +7.94 ± 0.53 | +11.32 ± 0.84 | +20.82 ± 0.97 | +114.61 ± 6.43 | +39.77 ± 1.60 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +4.40 ± 0.32 | +5.63 ± 0.28 | -2.36 ± 0.53 | +5.99 ± 0.47 | +8.06 ± 0.61 | +9.73 ± 0.65 | -1.50 ± 1.24 | +6.72 ± 0.64 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +32.09 ± 1.46 | +15.02 ± 0.52 | +3.68 ± 0.53 | +7.02 ± 0.51 | +9.80 ± 0.81 | +17.98 ± 0.98 | +113.37 ± 6.44 | +37.82 ± 1.62 |
| Transformer S, seed 3, a window of 256 | LZP | +10.54 ± 0.43 | +11.37 ± 0.36 | +6.00 ± 0.57 | +8.87 ± 0.51 | +11.45 ± 0.83 | +19.44 ± 1.00 | +6.61 ± 1.81 | +11.38 ± 0.82 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +32.64 ± 1.45 | +15.66 ± 0.52 | +3.02 ± 0.56 | +7.40 ± 0.51 | +10.76 ± 0.80 | +19.98 ± 0.96 | +113.54 ± 6.41 | +38.35 ± 1.61 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +3.43 ± 0.32 | +4.69 ± 0.27 | -3.76 ± 0.53 | +5.46 ± 0.45 | +7.50 ± 0.54 | +8.89 ± 0.64 | -2.57 ± 1.26 | +5.29 ± 0.65 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +30.50 ± 1.45 | +13.39 ± 0.53 | +0.54 ± 0.38 | +5.30 ± 0.46 | +8.06 ± 0.77 | +15.67 ± 0.90 | +112.02 ± 6.39 | +38.59 ± 1.66 |
| Transformer S, twice as long, a window of 256 | LZP | +8.96 ± 0.41 | +9.74 ± 0.33 | +2.86 ± 0.40 | +7.15 ± 0.45 | +9.70 ± 0.78 | +17.13 ± 0.92 | +5.26 ± 1.74 | +12.15 ± 0.79 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +31.06 ± 1.45 | +14.03 ± 0.53 | -0.11 ± 0.41 | +5.69 ± 0.46 | +9.02 ± 0.76 | +17.67 ± 0.89 | +112.19 ± 6.36 | +39.12 ± 1.66 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +1.85 ± 0.31 | +3.06 ± 0.26 | -6.90 ± 0.44 | +3.74 ± 0.40 | +5.75 ± 0.46 | +6.59 ± 0.59 | -3.92 ± 1.24 | +6.07 ± 0.63 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -3.19 ± 0.16 | -3.33 ± 0.17 | -5.01 ± 0.42 | -1.64 ± 0.25 | -3.52 ± 0.36 | -5.27 ± 0.44 | -2.53 ± 0.47 | -1.32 ± 0.41 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -1.07 ± 0.14 | -1.13 ± 0.14 | -1.83 ± 0.31 | -1.43 ± 0.26 | -1.07 ± 0.27 | -1.78 ± 0.33 | -0.77 ± 0.46 | +0.47 ± 0.36 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -2.55 ± 0.17 | -2.58 ± 0.18 | -4.54 ± 0.41 | -2.25 ± 0.33 | -2.30 ± 0.37 | -3.15 ± 0.41 | -2.42 ± 0.52 | -0.65 ± 0.46 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -1.59 ± 0.16 | -1.64 ± 0.16 | -3.14 ± 0.41 | -1.71 ± 0.27 | -1.75 ± 0.29 | -2.31 ± 0.39 | -1.35 ± 0.52 | +0.77 ± 0.40 |
| *sequences* | | *2000* | *1653* | *325* | *355* | *330* | *323* | *347* | *320* |

Regret, bits, after 1024 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +188.98 ± 6.69 | +116.04 ± 3.10 | +74.24 ± 4.13 | +41.33 ± 2.80 | +70.13 ± 5.76 | +169.21 ± 6.97 | +536.44 ± 29.16 | +235.07 ± 7.78 |
| Transformer S, seed 0, a window of 256 | LZP | +111.42 ± 3.61 | +87.42 ± 2.46 | +76.21 ± 4.15 | +43.53 ± 2.81 | +67.09 ± 5.74 | +154.09 ± 7.34 | +225.78 ± 15.81 | +101.14 ± 4.60 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +182.45 ± 6.69 | +109.31 ± 3.09 | +67.31 ± 4.12 | +35.51 ± 2.80 | +66.04 ± 5.78 | +162.90 ± 6.98 | +530.87 ± 29.13 | +224.36 ± 7.84 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +87.23 ± 2.27 | +80.40 ± 2.10 | +36.58 ± 2.88 | +41.99 ± 2.46 | +86.04 ± 5.07 | +155.32 ± 5.87 | +119.76 ± 8.26 | +86.07 ± 3.14 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +163.94 ± 6.37 | +96.29 ± 2.98 | +21.85 ± 2.80 | +34.62 ± 2.76 | +59.65 ± 5.40 | +150.72 ± 6.44 | +486.24 ± 28.03 | +223.13 ± 7.17 |
| Transformer S, seed 1, a window of 256 | LZP | +86.38 ± 3.28 | +67.66 ± 2.29 | +23.82 ± 2.82 | +36.82 ± 2.76 | +56.61 ± 5.41 | +135.60 ± 6.89 | +175.59 ± 14.54 | +89.20 ± 4.20 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +157.41 ± 6.36 | +89.55 ± 2.96 | +14.92 ± 2.83 | +28.80 ± 2.75 | +55.56 ± 5.42 | +144.41 ± 6.46 | +480.68 ± 28.00 | +212.43 ± 7.23 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +62.19 ± 2.11 | +60.64 ± 2.05 | -15.81 ± 2.28 | +35.28 ± 2.38 | +75.56 ± 4.69 | +136.82 ± 5.31 | +69.56 ± 7.26 | +74.13 ± 2.80 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +181.76 ± 6.61 | +110.15 ± 3.07 | +58.99 ± 3.94 | +39.87 ± 2.61 | +66.53 ± 5.67 | +166.91 ± 7.04 | +522.89 ± 28.86 | +227.77 ± 7.59 |
| Transformer S, seed 2, a window of 256 | LZP | +104.20 ± 3.55 | +81.52 ± 2.45 | +60.96 ± 3.96 | +42.08 ± 2.61 | +63.49 ± 5.70 | +151.78 ± 7.52 | +212.23 ± 15.59 | +93.84 ± 4.50 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +175.23 ± 6.60 | +103.42 ± 3.05 | +52.06 ± 3.95 | +34.06 ± 2.61 | +62.44 ± 5.69 | +160.60 ± 7.05 | +517.32 ± 28.82 | +217.07 ± 7.64 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +80.00 ± 2.26 | +74.50 ± 2.13 | +21.33 ± 2.93 | +40.53 ± 2.45 | +82.44 ± 5.03 | +153.01 ± 5.95 | +106.21 ± 8.03 | +78.77 ± 2.97 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +168.38 ± 6.49 | +98.27 ± 2.95 | +35.94 ± 3.39 | +37.14 ± 2.64 | +58.38 ± 5.28 | +152.86 ± 6.59 | +502.35 ± 28.55 | +215.46 ± 7.43 |
| Transformer S, seed 3, a window of 256 | LZP | +90.82 ± 3.41 | +69.65 ± 2.30 | +37.91 ± 3.41 | +39.34 ± 2.64 | +55.33 ± 5.30 | +137.73 ± 7.07 | +191.70 ± 15.17 | +81.53 ± 4.28 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +161.85 ± 6.49 | +91.54 ± 2.93 | +29.01 ± 3.41 | +31.32 ± 2.65 | +54.28 ± 5.30 | +146.55 ± 6.61 | +496.79 ± 28.51 | +204.75 ± 7.49 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +66.63 ± 2.15 | +62.63 ± 2.02 | -1.72 ± 2.65 | +37.79 ± 2.42 | +74.29 ± 4.58 | +138.96 ± 5.43 | +85.67 ± 7.78 | +66.46 ± 2.77 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +157.19 ± 6.46 | +87.92 ± 2.98 | +11.02 ± 2.38 | +24.43 ± 2.50 | +49.56 ± 4.89 | +141.34 ± 6.26 | +487.19 ± 28.44 | +222.08 ± 7.43 |
| Transformer S, twice as long, a window of 256 | LZP | +79.63 ± 3.29 | +59.29 ± 2.21 | +13.00 ± 2.40 | +26.63 ± 2.51 | +46.51 ± 4.91 | +126.22 ± 6.74 | +176.54 ± 14.73 | +88.15 ± 4.21 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +150.66 ± 6.46 | +81.18 ± 2.96 | +4.09 ± 2.42 | +18.61 ± 2.50 | +45.46 ± 4.91 | +135.03 ± 6.28 | +481.63 ± 28.40 | +211.37 ± 7.49 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +55.44 ± 2.09 | +52.27 ± 1.97 | -26.63 ± 2.00 | +25.08 ± 2.08 | +65.47 ± 4.04 | +127.45 ± 5.07 | +70.51 ± 7.55 | +73.08 ± 2.88 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -31.79 ± 0.83 | -28.13 ± 0.82 | -63.21 ± 2.40 | -16.90 ± 0.82 | -20.58 ± 1.43 | -27.87 ± 1.56 | -49.24 ± 2.62 | -12.99 ± 1.08 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -6.75 ± 0.47 | -8.37 ± 0.46 | -10.83 ± 1.09 | -10.19 ± 0.78 | -10.10 ± 1.16 | -9.38 ± 1.10 | +0.95 ± 1.53 | -1.05 ± 0.86 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -24.57 ± 0.82 | -22.23 ± 0.83 | -47.97 ± 2.28 | -15.45 ± 1.01 | -16.97 ± 1.70 | -25.56 ± 1.92 | -35.69 ± 2.53 | -5.69 ± 1.24 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -11.19 ± 0.61 | -10.36 ± 0.63 | -24.91 ± 1.74 | -12.71 ± 0.93 | -8.82 ± 1.27 | -11.52 ± 1.42 | -15.16 ± 1.82 | +6.62 ± 0.94 |
| *sequences* | | *2000* | *1653* | *325* | *355* | *330* | *323* | *347* | *320* |

Mistakes, after 1024 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +80.30 ± 2.98 | +48.88 ± 1.30 | +14.76 ± 1.21 | +22.92 ± 1.01 | +38.32 ± 2.26 | +72.62 ± 2.76 | +229.97 ± 13.38 | +99.26 ± 3.65 |
| Transformer S, seed 0, a window of 256 | LZP | +42.93 ± 1.42 | +40.00 ± 1.01 | +17.09 ± 1.25 | +24.79 ± 1.01 | +39.78 ± 2.31 | +74.04 ± 2.93 | +56.88 ± 6.60 | +46.02 ± 1.88 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +80.89 ± 2.98 | +49.56 ± 1.31 | +14.10 ± 1.22 | +23.30 ± 1.01 | +39.29 ± 2.26 | +75.11 ± 2.81 | +230.14 ± 13.35 | +99.53 ± 3.65 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +26.67 ± 0.92 | +27.01 ± 0.79 | +7.33 ± 1.09 | +15.77 ± 1.00 | +30.16 ± 1.81 | +52.79 ± 2.22 | +25.05 ± 3.73 | +30.22 ± 1.35 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +76.09 ± 2.97 | +44.67 ± 1.25 | +8.41 ± 0.91 | +22.83 ± 1.04 | +33.46 ± 2.03 | +65.36 ± 2.53 | +225.78 ± 13.43 | +96.42 ± 3.56 |
| Transformer S, seed 1, a window of 256 | LZP | +38.73 ± 1.37 | +35.80 ± 0.93 | +10.74 ± 0.95 | +24.71 ± 1.04 | +34.91 ± 2.07 | +66.79 ± 2.69 | +52.69 ± 6.49 | +43.18 ± 1.78 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +76.69 ± 2.97 | +45.35 ± 1.26 | +7.74 ± 0.93 | +23.21 ± 1.04 | +34.42 ± 2.03 | +67.85 ± 2.58 | +225.95 ± 13.40 | +96.68 ± 3.56 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +22.46 ± 0.88 | +22.80 ± 0.71 | +0.97 ± 0.83 | +15.68 ± 1.03 | +25.30 ± 1.53 | +45.53 ± 1.96 | +20.85 ± 3.75 | +27.37 ± 1.29 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +79.00 ± 2.99 | +47.51 ± 1.27 | +13.48 ± 1.13 | +24.54 ± 1.07 | +35.89 ± 2.14 | +68.20 ± 2.58 | +229.01 ± 13.53 | +98.67 ± 3.60 |
| Transformer S, seed 2, a window of 256 | LZP | +41.64 ± 1.42 | +38.64 ± 0.96 | +15.81 ± 1.17 | +26.42 ± 1.07 | +37.34 ± 2.19 | +69.63 ± 2.75 | +55.93 ± 6.74 | +45.43 ± 1.85 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +79.60 ± 2.99 | +48.19 ± 1.28 | +12.81 ± 1.15 | +24.92 ± 1.07 | +36.85 ± 2.14 | +70.70 ± 2.63 | +229.19 ± 13.51 | +98.93 ± 3.61 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +25.37 ± 0.91 | +25.64 ± 0.74 | +6.04 ± 1.04 | +17.39 ± 1.06 | +27.73 ± 1.69 | +48.37 ± 2.02 | +24.09 ± 3.89 | +29.62 ± 1.33 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +77.11 ± 2.99 | +45.62 ± 1.25 | +11.01 ± 1.09 | +23.55 ± 1.04 | +34.52 ± 2.06 | +66.45 ± 2.57 | +227.12 ± 13.51 | +95.71 ± 3.60 |
| Transformer S, seed 3, a window of 256 | LZP | +39.74 ± 1.40 | +36.75 ± 0.94 | +13.34 ± 1.13 | +25.43 ± 1.04 | +35.97 ± 2.11 | +67.87 ± 2.73 | +54.03 ± 6.66 | +42.47 ± 1.80 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +77.71 ± 2.98 | +46.30 ± 1.26 | +10.34 ± 1.11 | +23.93 ± 1.04 | +35.48 ± 2.06 | +68.94 ± 2.61 | +227.29 ± 13.48 | +95.97 ± 3.60 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +23.48 ± 0.90 | +23.75 ± 0.72 | +3.57 ± 1.01 | +16.40 ± 1.03 | +26.35 ± 1.58 | +46.62 ± 2.02 | +22.19 ± 3.88 | +26.66 ± 1.28 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +73.57 ± 2.98 | +41.95 ± 1.25 | +4.45 ± 0.72 | +19.82 ± 0.94 | +30.58 ± 1.89 | +61.19 ± 2.43 | +224.18 ± 13.43 | +96.89 ± 3.67 |
| Transformer S, twice as long, a window of 256 | LZP | +36.20 ± 1.35 | +33.07 ± 0.89 | +6.78 ± 0.75 | +21.70 ± 0.94 | +32.04 ± 1.93 | +62.62 ± 2.59 | +51.09 ± 6.47 | +43.66 ± 1.78 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +74.16 ± 2.98 | +42.63 ± 1.27 | +3.78 ± 0.75 | +20.20 ± 0.94 | +31.55 ± 1.89 | +63.68 ± 2.48 | +224.35 ± 13.40 | +97.16 ± 3.67 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +19.94 ± 0.85 | +20.08 ± 0.68 | -2.99 ± 0.70 | +12.67 ± 0.93 | +22.42 ± 1.37 | +41.36 ± 1.87 | +19.25 ± 3.72 | +27.85 ± 1.29 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -6.73 ± 0.31 | -6.93 ± 0.32 | -10.32 ± 0.83 | -3.10 ± 0.50 | -7.74 ± 0.69 | -11.42 ± 0.75 | -5.80 ± 0.92 | -2.37 ± 0.59 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -2.53 ± 0.25 | -2.72 ± 0.24 | -3.96 ± 0.57 | -3.01 ± 0.55 | -2.88 ± 0.49 | -4.17 ± 0.57 | -1.60 ± 0.84 | +0.48 ± 0.50 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -5.44 ± 0.31 | -5.56 ± 0.32 | -9.03 ± 0.83 | -4.72 ± 0.67 | -5.31 ± 0.69 | -7.01 ± 0.70 | -4.84 ± 0.97 | -1.77 ± 0.63 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -3.55 ± 0.29 | -3.67 ± 0.29 | -6.56 ± 0.80 | -3.73 ± 0.56 | -3.93 ± 0.52 | -5.25 ± 0.65 | -2.94 ± 0.97 | +1.19 ± 0.58 |
| *sequences* | | *2000* | *1653* | *325* | *355* | *330* | *323* | *347* | *320* |

### Markov sources, up to 1 024 symbols

Regret, bits, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -18.30 ± 0.33 |
| Transformer S, seed 0, a window of 256 | LZP | -20.21 ± 0.33 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -20.69 ± 0.34 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +1.25 ± 0.09 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -18.32 ± 0.33 |
| Transformer S, seed 1, a window of 256 | LZP | -20.23 ± 0.33 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -20.71 ± 0.34 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +1.23 ± 0.09 |
| *sequences* | | *2000* |

Mistakes, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -9.56 ± 0.19 |
| Transformer S, seed 0, a window of 256 | LZP | -7.44 ± 0.16 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -8.04 ± 0.17 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +0.67 ± 0.07 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -9.64 ± 0.18 |
| Transformer S, seed 1, a window of 256 | LZP | -7.52 ± 0.16 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -8.12 ± 0.17 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +0.59 ± 0.07 |
| *sequences* | | *2000* |

Regret, bits, after 512 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -33.88 ± 0.60 |
| Transformer S, seed 0, a window of 256 | LZP | -36.43 ± 0.60 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -36.93 ± 0.62 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +4.35 ± 0.22 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -33.91 ± 0.60 |
| Transformer S, seed 1, a window of 256 | LZP | -36.46 ± 0.60 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -36.95 ± 0.62 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +4.33 ± 0.22 |
| *sequences* | | *2000* |

Mistakes, after 512 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -16.14 ± 0.30 |
| Transformer S, seed 0, a window of 256 | LZP | -13.00 ± 0.27 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -14.15 ± 0.29 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +1.78 ± 0.13 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -16.19 ± 0.30 |
| Transformer S, seed 1, a window of 256 | LZP | -13.06 ± 0.26 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -14.21 ± 0.28 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +1.73 ± 0.13 |
| *sequences* | | *2000* |

Regret, bits, after 1024 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -61.30 ± 1.14 |
| Transformer S, seed 0, a window of 256 | LZP | -64.80 ± 1.13 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -65.12 ± 1.15 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +12.28 ± 0.52 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -61.30 ± 1.14 |
| Transformer S, seed 1, a window of 256 | LZP | -64.80 ± 1.13 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -65.12 ± 1.15 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +12.28 ± 0.51 |
| *sequences* | | *2000* |

Mistakes, after 1024 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -26.85 ± 0.50 |
| Transformer S, seed 0, a window of 256 | LZP | -22.69 ± 0.46 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -24.16 ± 0.48 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +4.37 ± 0.27 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -26.83 ± 0.50 |
| Transformer S, seed 1, a window of 256 | LZP | -22.67 ± 0.45 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -24.14 ± 0.48 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +4.39 ± 0.26 |
| *sequences* | | *2000* |

### Outputs of programs, 2 symbols, up to 1 024 symbols

Regret, bits, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -4.09 ± 0.28 |
| Transformer S, seed 0, a window of 256 | LZP | -4.81 ± 0.29 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -5.55 ± 0.29 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | -1.66 ± 0.23 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -3.89 ± 0.30 |
| Transformer S, seed 1, a window of 256 | LZP | -4.60 ± 0.32 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -5.34 ± 0.31 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | -1.45 ± 0.25 |
| *sequences* | | *2000* |

Mistakes, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -0.37 ± 0.09 |
| Transformer S, seed 0, a window of 256 | LZP | -0.51 ± 0.09 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +0.06 ± 0.09 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +0.07 ± 0.09 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -0.25 ± 0.10 |
| Transformer S, seed 1, a window of 256 | LZP | -0.39 ± 0.11 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +0.18 ± 0.10 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +0.19 ± 0.10 |
| *sequences* | | *2000* |

Regret, bits, after 512 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -3.23 ± 0.49 |
| Transformer S, seed 0, a window of 256 | LZP | -4.08 ± 0.51 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -5.06 ± 0.49 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +0.06 ± 0.43 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -2.85 ± 0.59 |
| Transformer S, seed 1, a window of 256 | LZP | -3.70 ± 0.60 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -4.68 ± 0.59 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +0.44 ± 0.54 |
| *sequences* | | *2000* |

Mistakes, after 512 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +0.18 ± 0.17 |
| Transformer S, seed 0, a window of 256 | LZP | +0.09 ± 0.17 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +0.62 ± 0.16 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +0.67 ± 0.16 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +0.37 ± 0.21 |
| Transformer S, seed 1, a window of 256 | LZP | +0.28 ± 0.21 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +0.80 ± 0.21 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +0.85 ± 0.20 |
| *sequences* | | *2000* |

Regret, bits, after 1024 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -2.63 ± 0.64 |
| Transformer S, seed 0, a window of 256 | LZP | -3.63 ± 0.66 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -4.67 ± 0.65 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +1.34 ± 0.59 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -2.22 ± 0.80 |
| Transformer S, seed 1, a window of 256 | LZP | -3.22 ± 0.82 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -4.26 ± 0.81 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +1.75 ± 0.76 |
| *sequences* | | *2000* |

Mistakes, after 1024 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +0.59 ± 0.23 |
| Transformer S, seed 0, a window of 256 | LZP | +0.50 ± 0.24 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +1.03 ± 0.23 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +1.09 ± 0.23 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +0.80 ± 0.29 |
| Transformer S, seed 1, a window of 256 | LZP | +0.70 ± 0.30 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +1.23 ± 0.29 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +1.30 ± 0.29 |
| *sequences* | | *2000* |

### Outputs of programs, 17 symbols, up to 1 024 symbols

Regret, bits, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -13.13 ± 0.79 |
| Transformer S, seed 0, a window of 256 | LZP | -17.20 ± 0.82 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -15.38 ± 0.81 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -15.57 ± 0.71 |
| Transformer S, seed 1, a window of 256 | LZP | -19.63 ± 0.75 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -17.81 ± 0.74 |
| *sequences* | | *2000* |

Mistakes, after 256 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +0.16 ± 0.17 |
| Transformer S, seed 0, a window of 256 | LZP | -0.77 ± 0.18 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +0.21 ± 0.17 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -0.40 ± 0.13 |
| Transformer S, seed 1, a window of 256 | LZP | -1.33 ± 0.15 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -0.35 ± 0.13 |
| *sequences* | | *2000* |

Regret, bits, after 512 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | -7.11 ± 1.52 |
| Transformer S, seed 0, a window of 256 | LZP | -11.74 ± 1.52 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -9.67 ± 1.51 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -12.75 ± 1.15 |
| Transformer S, seed 1, a window of 256 | LZP | -17.38 ± 1.18 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -15.32 ± 1.16 |
| *sequences* | | *2000* |

Mistakes, after 512 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +1.83 ± 0.36 |
| Transformer S, seed 0, a window of 256 | LZP | +0.85 ± 0.36 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +1.87 ± 0.36 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +0.64 ± 0.26 |
| Transformer S, seed 1, a window of 256 | LZP | -0.34 ± 0.27 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +0.68 ± 0.26 |
| *sequences* | | *2000* |

Regret, bits, after 1024 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +0.99 ± 2.49 |
| Transformer S, seed 0, a window of 256 | LZP | -3.71 ± 2.48 |
| Transformer S, seed 0, a window of 256 | the vote of the five | -1.82 ± 2.46 |
| Transformer S, seed 1, a window of 256 | the five, mixed | -7.13 ± 1.93 |
| Transformer S, seed 1, a window of 256 | LZP | -11.83 ± 1.94 |
| Transformer S, seed 1, a window of 256 | the vote of the five | -9.94 ± 1.92 |
| *sequences* | | *2000* |

Mistakes, after 1024 symbols:

| network | less | all |
|---|---|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +3.71 ± 0.58 |
| Transformer S, seed 0, a window of 256 | LZP | +2.75 ± 0.57 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +3.75 ± 0.57 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +2.14 ± 0.46 |
| Transformer S, seed 1, a window of 256 | LZP | +1.17 ± 0.46 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +2.18 ± 0.46 |
| *sequences* | | *2000* |

### The classes, up to 8 192 symbols

Regret, bits, after 256 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +20.19 ± 3.90 | +1.74 ± 1.46 | +9.82 ± 2.31 | -16.29 ± 2.13 | -6.52 ± 2.59 | +1.46 ± 2.78 | +114.68 ± 17.37 | +24.36 ± 3.24 |
| Transformer S, seed 0, a window of 256 | LZP | +0.91 ± 1.41 | -2.95 ± 1.30 | +11.87 ± 2.35 | -14.00 ± 2.13 | -9.81 ± 2.67 | -3.76 ± 3.13 | +20.69 ± 4.65 | +3.71 ± 2.70 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +16.19 ± 3.88 | -2.36 ± 1.43 | +4.62 ± 2.27 | -19.85 ± 2.11 | -8.83 ± 2.54 | -2.85 ± 2.86 | +111.20 ± 17.22 | +18.94 ± 3.32 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | -3.10 ± 1.16 | -4.55 ± 0.86 | -22.34 ± 1.81 | -6.29 ± 0.97 | -1.35 ± 0.93 | +2.00 ± 1.58 | +4.33 ± 5.45 | +4.85 ± 1.76 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +14.56 ± 3.68 | -2.69 ± 1.36 | -5.98 ± 1.58 | -18.00 ± 2.16 | -7.27 ± 2.52 | -0.01 ± 2.68 | +102.94 ± 16.55 | +20.87 ± 3.13 |
| Transformer S, seed 1, a window of 256 | LZP | -4.72 ± 1.21 | -7.39 ± 1.19 | -3.94 ± 1.59 | -15.70 ± 2.16 | -10.56 ± 2.82 | -5.23 ± 3.30 | +8.94 ± 3.72 | +0.23 ± 2.56 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +10.56 ± 3.67 | -6.79 ± 1.35 | -11.19 ± 1.61 | -21.55 ± 2.14 | -9.58 ± 2.48 | -4.32 ± 2.76 | +99.46 ± 16.39 | +15.45 ± 3.28 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | -8.72 ± 1.31 | -8.98 ± 1.17 | -38.14 ± 2.61 | -8.00 ± 1.02 | -2.10 ± 1.01 | +0.53 ± 1.78 | -7.41 ± 5.42 | +1.36 ± 1.65 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +18.61 ± 3.90 | +0.25 ± 1.43 | +5.76 ± 2.34 | -16.73 ± 2.11 | -6.93 ± 2.38 | +2.05 ± 3.17 | +112.65 ± 17.49 | +20.83 ± 3.33 |
| Transformer S, seed 2, a window of 256 | LZP | -0.67 ± 1.43 | -4.44 ± 1.32 | +7.80 ± 2.37 | -14.44 ± 2.11 | -10.21 ± 2.75 | -3.17 ± 3.57 | +18.65 ± 4.74 | +0.19 ± 2.86 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +14.61 ± 3.89 | -3.85 ± 1.41 | +0.55 ± 2.30 | -20.29 ± 2.11 | -9.24 ± 2.36 | -2.26 ± 3.26 | +109.16 ± 17.34 | +15.41 ± 3.43 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | -4.68 ± 1.24 | -6.04 ± 0.98 | -26.40 ± 2.37 | -6.73 ± 1.14 | -1.76 ± 1.04 | +2.59 ± 1.90 | +2.29 ± 5.67 | +1.32 ± 1.65 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +15.12 ± 3.78 | -2.51 ± 1.38 | -2.70 ± 2.07 | -17.28 ± 2.10 | -8.03 ± 2.47 | -0.30 ± 2.94 | +105.46 ± 17.09 | +18.89 ± 3.33 |
| Transformer S, seed 3, a window of 256 | LZP | -4.16 ± 1.31 | -7.20 ± 1.24 | -0.66 ± 2.09 | -14.99 ± 2.10 | -11.31 ± 2.83 | -5.52 ± 3.43 | +11.46 ± 4.25 | -1.76 ± 2.73 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +11.13 ± 3.77 | -6.61 ± 1.37 | -7.91 ± 2.07 | -20.84 ± 2.10 | -10.34 ± 2.44 | -4.61 ± 2.97 | +101.97 ± 16.94 | +13.47 ± 3.50 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | -8.16 ± 1.30 | -8.80 ± 1.11 | -34.86 ± 2.75 | -7.28 ± 1.15 | -2.86 ± 1.02 | +0.23 ± 1.78 | -4.90 ± 5.62 | -0.63 ± 1.70 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +13.09 ± 3.70 | -4.16 ± 1.37 | -8.54 ± 1.44 | -20.20 ± 2.00 | -8.77 ± 2.43 | -1.99 ± 2.53 | +101.45 ± 16.63 | +21.92 ± 3.15 |
| Transformer S, twice as long, a window of 256 | LZP | -6.19 ± 1.19 | -8.85 ± 1.15 | -6.50 ± 1.45 | -17.91 ± 1.99 | -12.05 ± 2.75 | -7.21 ± 3.20 | +7.45 ± 3.75 | +1.27 ± 2.31 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +9.09 ± 3.68 | -8.26 ± 1.36 | -13.75 ± 1.49 | -23.76 ± 1.98 | -11.08 ± 2.37 | -6.30 ± 2.61 | +97.97 ± 16.48 | +16.50 ± 3.28 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | -10.20 ± 1.37 | -10.45 ± 1.23 | -40.70 ± 2.80 | -10.20 ± 1.08 | -3.60 ± 1.20 | -1.45 ± 1.56 | -8.90 ± 5.64 | +2.40 ± 1.86 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -7.10 ± 0.58 | -5.90 ± 0.60 | -18.37 ± 1.55 | -3.91 ± 0.51 | -2.25 ± 0.83 | -3.45 ± 1.27 | -13.23 ± 1.52 | -2.44 ± 0.98 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -1.47 ± 0.36 | -1.47 ± 0.34 | -2.56 ± 0.72 | -2.20 ± 0.49 | -1.50 ± 0.70 | -1.98 ± 1.00 | -1.49 ± 1.34 | +1.04 ± 0.83 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -5.52 ± 0.58 | -4.41 ± 0.59 | -14.30 ± 1.47 | -3.47 ± 0.60 | -1.84 ± 0.77 | -4.04 ± 1.47 | -11.19 ± 1.62 | +1.08 ± 1.17 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -2.04 ± 0.44 | -1.65 ± 0.45 | -5.84 ± 1.22 | -2.92 ± 0.50 | -0.74 ± 0.71 | -1.69 ± 1.20 | -4.00 ± 1.36 | +3.03 ± 0.92 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |

Mistakes, after 256 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +11.77 ± 1.73 | +3.74 ± 0.64 | +1.11 ± 0.84 | +0.29 ± 0.69 | +2.25 ± 1.02 | +1.86 ± 1.31 | +52.88 ± 7.84 | +14.06 ± 2.11 |
| Transformer S, seed 0, a window of 256 | LZP | +1.92 ± 0.41 | +2.94 ± 0.43 | +3.79 ± 0.79 | +2.24 ± 0.66 | +2.49 ± 0.94 | +4.10 ± 1.12 | -3.31 ± 0.91 | +2.23 ± 1.23 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +12.37 ± 1.72 | +4.40 ± 0.63 | +0.70 ± 0.75 | +0.85 ± 0.69 | +3.00 ± 0.99 | +4.02 ± 1.24 | +53.20 ± 7.76 | +14.23 ± 2.15 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | -1.56 ± 0.53 | -0.78 ± 0.37 | -6.30 ± 0.79 | +0.84 ± 0.45 | +0.47 ± 0.53 | -1.04 ± 0.73 | -5.55 ± 2.60 | +1.70 ± 1.11 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +10.99 ± 1.74 | +2.77 ± 0.61 | -0.85 ± 0.73 | +0.09 ± 0.69 | +1.92 ± 0.97 | +0.00 ± 1.33 | +53.12 ± 7.84 | +13.36 ± 1.87 |
| Transformer S, seed 1, a window of 256 | LZP | +1.15 ± 0.41 | +1.97 ± 0.41 | +1.83 ± 0.63 | +2.04 ± 0.66 | +2.17 ± 0.90 | +2.24 ± 1.17 | -3.06 ± 1.19 | +1.53 ± 1.17 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +11.60 ± 1.73 | +3.43 ± 0.60 | -1.26 ± 0.72 | +0.65 ± 0.70 | +2.68 ± 0.92 | +2.16 ± 1.29 | +53.45 ± 7.77 | +13.53 ± 1.89 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | -2.33 ± 0.56 | -1.75 ± 0.41 | -8.26 ± 0.96 | +0.64 ± 0.50 | +0.15 ± 0.51 | -2.90 ± 0.93 | -5.31 ± 2.71 | +1.00 ± 1.00 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +11.68 ± 1.79 | +3.35 ± 0.63 | +1.09 ± 0.81 | +0.67 ± 0.74 | +2.11 ± 1.03 | -0.04 ± 1.38 | +54.37 ± 8.09 | +13.66 ± 1.99 |
| Transformer S, seed 2, a window of 256 | LZP | +1.84 ± 0.42 | +2.55 ± 0.46 | +3.77 ± 0.77 | +2.62 ± 0.71 | +2.36 ± 1.01 | +2.20 ± 1.21 | -1.82 ± 0.87 | +1.83 ± 1.34 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +12.29 ± 1.77 | +4.01 ± 0.62 | +0.68 ± 0.78 | +1.24 ± 0.75 | +2.87 ± 0.98 | +2.12 ± 1.32 | +54.69 ± 8.02 | +13.83 ± 2.04 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | -1.65 ± 0.55 | -1.18 ± 0.40 | -6.32 ± 0.94 | +1.22 ± 0.51 | +0.34 ± 0.65 | -2.94 ± 0.87 | -4.06 ± 2.69 | +1.30 ± 1.03 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +11.49 ± 1.81 | +3.04 ± 0.64 | -0.45 ± 0.74 | +0.40 ± 0.68 | +2.13 ± 1.04 | +0.35 ± 1.44 | +54.80 ± 8.20 | +13.45 ± 2.05 |
| Transformer S, seed 3, a window of 256 | LZP | +1.65 ± 0.40 | +2.24 ± 0.44 | +2.23 ± 0.71 | +2.35 ± 0.66 | +2.38 ± 1.04 | +2.59 ± 1.16 | -1.39 ± 0.77 | +1.62 ± 1.32 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +12.10 ± 1.80 | +3.70 ± 0.64 | -0.85 ± 0.73 | +0.96 ± 0.70 | +2.89 ± 1.01 | +2.51 ± 1.38 | +55.12 ± 8.13 | +13.62 ± 2.10 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | -1.83 ± 0.56 | -1.48 ± 0.42 | -7.85 ± 0.99 | +0.95 ± 0.49 | +0.36 ± 0.64 | -2.55 ± 0.93 | -3.63 ± 2.70 | +1.09 ± 1.03 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +10.45 ± 1.74 | +2.38 ± 0.64 | -1.28 ± 0.68 | -0.64 ± 0.57 | +1.34 ± 0.95 | -0.27 ± 1.40 | +51.78 ± 7.85 | +13.51 ± 2.03 |
| Transformer S, twice as long, a window of 256 | LZP | +0.61 ± 0.41 | +1.59 ± 0.40 | +1.40 ± 0.58 | +1.31 ± 0.57 | +1.58 ± 0.85 | +1.98 ± 1.20 | -4.41 ± 1.19 | +1.68 ± 1.20 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +11.06 ± 1.72 | +3.04 ± 0.62 | -1.68 ± 0.69 | -0.07 ± 0.60 | +2.09 ± 0.90 | +1.90 ± 1.31 | +52.10 ± 7.78 | +13.68 ± 2.05 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | -2.88 ± 0.58 | -2.14 ± 0.42 | -8.68 ± 1.00 | -0.09 ± 0.45 | -0.43 ± 0.52 | -3.16 ± 0.94 | -6.65 ± 2.79 | +1.15 ± 1.10 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -1.32 ± 0.25 | -1.36 ± 0.26 | -2.38 ± 0.66 | -0.93 ± 0.39 | -0.91 ± 0.39 | -2.12 ± 0.79 | -1.10 ± 0.70 | -0.55 ± 0.65 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -0.54 ± 0.22 | -0.39 ± 0.21 | -0.43 ± 0.52 | -0.73 ± 0.42 | -0.58 ± 0.26 | -0.27 ± 0.45 | -1.35 ± 0.79 | +0.15 ± 0.70 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -1.23 ± 0.26 | -0.96 ± 0.27 | -2.36 ± 0.60 | -1.31 ± 0.52 | -0.77 ± 0.36 | -0.22 ± 0.65 | -2.59 ± 0.78 | -0.15 ± 0.85 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -1.04 ± 0.24 | -0.66 ± 0.24 | -0.83 ± 0.65 | -1.04 ± 0.43 | -0.79 ± 0.37 | -0.61 ± 0.59 | -3.02 ± 0.79 | +0.06 ± 0.66 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |

Regret, bits, after 1024 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +178.97 ± 16.71 | +114.33 ± 7.79 | +79.98 ± 10.98 | +37.77 ± 6.44 | +76.66 ± 14.25 | +170.53 ± 18.46 | +510.09 ± 79.36 | +222.17 ± 20.48 |
| Transformer S, seed 0, a window of 256 | LZP | +113.05 ± 9.57 | +88.51 ± 6.41 | +82.00 ± 11.04 | +40.06 ± 6.45 | +66.88 ± 14.04 | +157.69 ± 18.93 | +238.72 ± 44.74 | +104.00 ± 13.70 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +172.27 ± 16.68 | +107.33 ± 7.70 | +73.20 ± 10.96 | +32.72 ± 6.41 | +73.21 ± 14.22 | +164.40 ± 18.46 | +504.92 ± 79.18 | +207.77 ± 20.64 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +85.16 ± 5.86 | +78.69 ± 5.38 | +40.62 ± 7.49 | +38.36 ± 5.90 | +72.53 ± 11.82 | +157.64 ± 15.97 | +118.29 ± 22.62 | +88.59 ± 7.92 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +155.71 ± 15.79 | +95.83 ± 7.42 | +25.39 ± 7.30 | +31.78 ± 6.45 | +70.31 ± 13.54 | +155.53 ± 17.67 | +462.46 ± 75.45 | +207.77 ± 18.26 |
| Transformer S, seed 1, a window of 256 | LZP | +89.79 ± 8.72 | +70.02 ± 6.08 | +27.42 ± 7.34 | +34.08 ± 6.45 | +60.53 ± 13.66 | +142.69 ± 18.32 | +191.09 ± 40.75 | +89.59 ± 12.52 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +149.02 ± 15.76 | +88.84 ± 7.34 | +18.61 ± 7.30 | +26.74 ± 6.40 | +66.86 ± 13.50 | +149.41 ± 17.67 | +457.29 ± 75.28 | +193.37 ± 18.53 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +61.90 ± 5.46 | +60.19 ± 5.31 | -13.96 ± 5.61 | +32.37 ± 5.66 | +66.19 ± 11.22 | +142.64 ± 14.95 | +70.66 ± 19.59 | +74.18 ± 6.43 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +171.99 ± 16.59 | +108.31 ± 7.78 | +64.02 ± 10.88 | +36.54 ± 6.35 | +72.44 ± 13.77 | +170.33 ± 19.56 | +498.15 ± 78.94 | +212.39 ± 19.92 |
| Transformer S, seed 2, a window of 256 | LZP | +106.06 ± 9.58 | +82.50 ± 6.60 | +66.04 ± 10.93 | +38.84 ± 6.35 | +62.66 ± 14.21 | +157.49 ± 20.14 | +226.78 ± 44.43 | +94.22 ± 14.05 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +165.29 ± 16.56 | +101.32 ± 7.71 | +57.24 ± 10.87 | +31.50 ± 6.33 | +68.99 ± 13.77 | +164.20 ± 19.58 | +492.98 ± 78.77 | +197.99 ± 20.16 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +78.17 ± 6.01 | +72.67 ± 5.61 | +24.66 ± 8.25 | +37.13 ± 6.07 | +68.31 ± 11.70 | +157.44 ± 16.90 | +106.35 ± 22.72 | +78.81 ± 8.03 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +159.32 ± 16.17 | +97.63 ± 7.41 | +39.54 ± 8.94 | +34.10 ± 6.15 | +66.71 ± 12.92 | +157.34 ± 17.99 | +475.36 ± 77.62 | +202.65 ± 19.44 |
| Transformer S, seed 3, a window of 256 | LZP | +93.40 ± 9.11 | +71.81 ± 6.13 | +41.56 ± 8.98 | +36.39 ± 6.15 | +56.94 ± 13.34 | +144.50 ± 18.54 | +204.00 ± 43.10 | +84.48 ± 13.35 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +152.62 ± 16.15 | +90.63 ± 7.34 | +32.76 ± 8.93 | +29.06 ± 6.11 | +63.26 ± 12.91 | +151.21 ± 18.00 | +470.19 ± 77.44 | +188.25 ± 19.70 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +65.51 ± 5.67 | +61.98 ± 5.26 | +0.18 ± 7.11 | +34.69 ± 5.84 | +62.59 ± 10.71 | +144.45 ± 15.10 | +83.56 ± 21.93 | +69.07 ± 7.29 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +148.65 ± 15.91 | +88.04 ± 7.37 | +14.84 ± 6.45 | +20.74 ± 5.55 | +61.89 ± 12.05 | +145.79 ± 16.64 | +459.09 ± 76.20 | +209.30 ± 19.05 |
| Transformer S, twice as long, a window of 256 | LZP | +82.72 ± 8.69 | +62.22 ± 5.79 | +16.86 ± 6.48 | +23.03 ± 5.55 | +52.11 ± 12.25 | +132.95 ± 17.38 | +187.72 ± 41.32 | +91.13 ± 12.34 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +141.95 ± 15.88 | +81.05 ± 7.28 | +8.06 ± 6.48 | +15.69 ± 5.51 | +58.44 ± 12.01 | +139.66 ± 16.68 | +453.92 ± 76.03 | +194.90 ± 19.27 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +54.83 ± 5.35 | +52.40 ± 5.09 | -24.52 ± 5.47 | +21.33 ± 4.76 | +57.76 ± 9.77 | +132.89 ± 13.67 | +67.29 ± 19.91 | +75.72 ± 7.22 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -30.33 ± 2.25 | -26.29 ± 2.20 | -65.14 ± 6.92 | -17.03 ± 2.18 | -14.77 ± 3.21 | -24.74 ± 4.29 | -51.00 ± 7.31 | -12.87 ± 3.20 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -7.07 ± 1.24 | -7.79 ± 1.19 | -10.55 ± 3.19 | -11.05 ± 2.13 | -8.42 ± 2.34 | -9.75 ± 2.84 | -3.37 ± 4.55 | +1.53 ± 2.57 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -23.34 ± 2.19 | -20.27 ± 2.16 | -49.18 ± 6.59 | -15.81 ± 2.39 | -10.55 ± 3.37 | -24.55 ± 5.15 | -39.06 ± 7.15 | -3.09 ± 3.69 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -10.68 ± 1.62 | -9.58 ± 1.63 | -24.70 ± 5.12 | -13.37 ± 2.09 | -4.83 ± 2.55 | -11.55 ± 3.86 | -16.28 ± 5.38 | +6.64 ± 2.92 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |

Mistakes, after 1024 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +74.39 ± 7.30 | +46.94 ± 3.28 | +16.45 ± 3.13 | +23.25 ± 2.55 | +37.11 ± 5.96 | +70.82 ± 7.37 | +214.98 ± 35.37 | +91.36 ± 9.82 |
| Transformer S, seed 0, a window of 256 | LZP | +42.66 ± 3.56 | +39.36 ± 2.62 | +19.15 ± 3.21 | +25.20 ± 2.54 | +36.34 ± 5.97 | +73.37 ± 7.88 | +59.55 ± 17.15 | +44.09 ± 5.04 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +74.94 ± 7.29 | +47.54 ± 3.30 | +16.00 ± 3.09 | +23.82 ± 2.54 | +37.91 ± 5.97 | +73.92 ± 7.61 | +215.31 ± 35.29 | +90.21 ± 9.79 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +25.59 ± 2.18 | +26.14 ± 1.96 | +9.06 ± 2.76 | +16.24 ± 2.58 | +24.34 ± 4.24 | +51.49 ± 5.87 | +22.78 ± 8.80 | +30.38 ± 3.32 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +70.82 ± 7.29 | +43.13 ± 3.14 | +9.17 ± 2.25 | +23.20 ± 2.69 | +34.74 ± 5.61 | +63.82 ± 7.04 | +212.65 ± 35.56 | +88.32 ± 9.27 |
| Transformer S, seed 1, a window of 256 | LZP | +39.09 ± 3.49 | +35.55 ± 2.47 | +11.87 ± 2.31 | +25.15 ± 2.67 | +33.96 ± 5.59 | +66.37 ± 7.55 | +57.22 ± 17.12 | +41.04 ± 4.84 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +71.37 ± 7.29 | +43.73 ± 3.16 | +8.72 ± 2.25 | +23.76 ± 2.68 | +35.53 ± 5.60 | +66.92 ± 7.30 | +212.98 ± 35.48 | +87.17 ± 9.24 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +22.02 ± 2.16 | +22.32 ± 1.85 | +1.79 ± 2.17 | +16.18 ± 2.71 | +21.96 ± 3.80 | +44.49 ± 5.55 | +20.45 ± 9.33 | +27.34 ± 3.24 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +73.58 ± 7.32 | +46.06 ± 3.18 | +14.51 ± 2.95 | +25.84 ± 2.85 | +36.79 ± 5.95 | +66.61 ± 7.05 | +214.57 ± 35.76 | +90.30 ± 9.37 |
| Transformer S, seed 2, a window of 256 | LZP | +41.85 ± 3.58 | +38.47 ± 2.55 | +17.21 ± 3.03 | +27.78 ± 2.82 | +36.02 ± 6.00 | +69.16 ± 7.56 | +59.14 ± 17.57 | +43.02 ± 5.06 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +74.14 ± 7.31 | +46.66 ± 3.20 | +14.06 ± 2.95 | +26.40 ± 2.84 | +37.58 ± 5.95 | +69.71 ± 7.29 | +214.90 ± 35.69 | +89.15 ± 9.35 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +24.78 ± 2.21 | +25.25 ± 1.90 | +7.13 ± 2.73 | +18.82 ± 2.87 | +24.02 ± 4.23 | +47.29 ± 5.49 | +22.37 ± 9.46 | +29.32 ± 3.33 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +71.93 ± 7.35 | +44.17 ± 3.19 | +11.00 ± 2.67 | +24.18 ± 2.66 | +35.75 ± 5.84 | +65.31 ± 7.01 | +214.12 ± 35.82 | +88.17 ± 9.71 |
| Transformer S, seed 3, a window of 256 | LZP | +40.19 ± 3.56 | +36.58 ± 2.52 | +13.70 ± 2.78 | +26.13 ± 2.65 | +34.98 ± 5.88 | +67.86 ± 7.51 | +58.69 ± 17.47 | +40.89 ± 5.03 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +72.48 ± 7.34 | +44.76 ± 3.22 | +10.55 ± 2.70 | +24.75 ± 2.67 | +36.55 ± 5.84 | +68.41 ± 7.28 | +214.45 ± 35.75 | +87.02 ± 9.66 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +23.12 ± 2.20 | +23.36 ± 1.89 | +3.62 ± 2.55 | +17.16 ± 2.72 | +22.98 ± 4.08 | +45.98 ± 5.55 | +21.92 ± 9.48 | +27.19 ± 3.28 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +68.04 ± 7.23 | +40.77 ± 3.16 | +5.09 ± 1.86 | +19.82 ± 2.30 | +32.75 ± 5.29 | +60.84 ± 6.64 | +207.69 ± 35.27 | +89.11 ± 9.75 |
| Transformer S, twice as long, a window of 256 | LZP | +36.30 ± 3.40 | +33.19 ± 2.37 | +7.79 ± 1.92 | +21.76 ± 2.30 | +31.98 ± 5.24 | +63.39 ± 7.17 | +52.27 ± 16.84 | +41.83 ± 4.71 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +68.59 ± 7.23 | +41.37 ± 3.18 | +4.64 ± 1.89 | +20.38 ± 2.29 | +33.55 ± 5.28 | +63.94 ± 6.91 | +208.02 ± 35.18 | +87.96 ± 9.70 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +19.23 ± 2.03 | +19.96 ± 1.75 | -2.30 ± 1.89 | +12.80 ± 2.34 | +19.98 ± 3.43 | +41.51 ± 5.03 | +15.49 ± 8.68 | +28.13 ± 3.37 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -6.35 ± 0.79 | -6.17 ± 0.82 | -11.36 ± 2.36 | -3.44 ± 1.46 | -4.36 ± 1.35 | -9.98 ± 2.14 | -7.29 ± 2.35 | -2.26 ± 1.50 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -2.78 ± 0.67 | -2.36 ± 0.64 | -4.09 ± 1.56 | -3.38 ± 1.65 | -1.98 ± 0.83 | -2.98 ± 1.43 | -4.96 ± 2.50 | +0.79 ± 1.48 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -5.55 ± 0.82 | -5.29 ± 0.83 | -9.43 ± 2.17 | -6.02 ± 2.00 | -4.04 ± 1.34 | -5.78 ± 1.67 | -6.88 ± 2.72 | -1.19 ± 1.93 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -3.89 ± 0.81 | -3.39 ± 0.80 | -5.91 ± 2.43 | -4.36 ± 1.64 | -3.00 ± 1.27 | -4.47 ± 1.86 | -6.43 ± 2.83 | +0.94 ± 1.59 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |

Regret, bits, after 4096 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +972.20 ± 71.35 | +747.66 ± 44.43 | +409.42 ± 47.44 | +377.62 ± 24.21 | +556.26 ± 86.46 | +1293.99 ± 120.15 | +2122.39 ± 329.50 | +1165.17 ± 107.60 |
| Transformer S, seed 0, a window of 256 | LZP | +798.65 ± 57.81 | +651.51 ± 39.35 | +411.22 ± 47.54 | +379.91 ± 24.22 | +537.52 ± 85.66 | +1269.73 ± 121.96 | +1552.37 ± 268.30 | +693.63 ± 64.65 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +963.77 ± 71.31 | +739.07 ± 44.32 | +399.62 ± 47.23 | +372.03 ± 24.15 | +551.52 ± 86.49 | +1285.95 ± 120.07 | +2114.79 ± 329.43 | +1149.40 ± 107.35 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +676.28 ± 47.50 | +579.76 ± 37.61 | +371.77 ± 42.72 | +263.70 ± 28.46 | +490.41 ± 77.02 | +1222.98 ± 115.26 | +1170.66 ± 205.43 | +587.77 ± 55.28 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +881.41 ± 68.00 | +675.90 ± 43.33 | +199.92 ± 31.79 | +353.90 ± 24.18 | +525.06 ± 82.57 | +1220.72 ± 115.91 | +1934.08 ± 314.06 | +1130.79 ± 100.18 |
| Transformer S, seed 1, a window of 256 | LZP | +707.86 ± 54.55 | +579.75 ± 38.16 | +201.73 ± 31.87 | +356.19 ± 24.19 | +506.31 ± 82.15 | +1196.47 ± 117.88 | +1364.05 ± 252.86 | +659.25 ± 58.76 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +872.98 ± 67.95 | +667.32 ± 43.23 | +190.13 ± 31.58 | +348.31 ± 24.10 | +520.32 ± 82.60 | +1212.68 ± 115.81 | +1926.48 ± 313.98 | +1115.03 ± 99.91 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +585.48 ± 44.39 | +508.01 ± 36.36 | +162.28 ± 28.31 | +239.98 ± 27.40 | +459.21 ± 73.25 | +1149.71 ± 110.99 | +982.35 ± 189.63 | +553.40 ± 49.36 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +945.12 ± 71.08 | +724.59 ± 44.83 | +345.73 ± 46.83 | +372.81 ± 23.55 | +535.79 ± 85.37 | +1283.74 ± 123.02 | +2074.80 ± 327.59 | +1145.05 ± 107.41 |
| Transformer S, seed 2, a window of 256 | LZP | +771.57 ± 57.84 | +628.44 ± 39.89 | +347.53 ± 46.92 | +375.10 ± 23.56 | +517.04 ± 85.41 | +1259.49 ± 125.06 | +1504.78 ± 267.88 | +673.51 ± 64.72 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +936.70 ± 71.04 | +716.00 ± 44.72 | +335.93 ± 46.64 | +367.22 ± 23.51 | +531.04 ± 85.42 | +1275.70 ± 122.94 | +2067.20 ± 327.52 | +1129.28 ± 107.19 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +649.20 ± 47.62 | +556.69 ± 38.17 | +308.08 ± 42.82 | +258.90 ± 28.21 | +469.94 ± 76.83 | +1212.74 ± 118.20 | +1123.07 ± 205.04 | +567.65 ± 55.55 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +896.61 ± 69.29 | +684.40 ± 43.44 | +258.60 ± 38.21 | +363.54 ± 22.89 | +511.62 ± 80.93 | +1232.03 ± 118.16 | +1983.62 ± 321.47 | +1109.59 ± 105.06 |
| Transformer S, seed 3, a window of 256 | LZP | +723.06 ± 55.93 | +588.25 ± 38.34 | +260.41 ± 38.30 | +365.84 ± 22.90 | +492.87 ± 80.91 | +1207.77 ± 120.13 | +1413.60 ± 261.15 | +638.05 ± 62.14 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +888.19 ± 69.25 | +675.82 ± 43.34 | +248.81 ± 38.03 | +357.95 ± 22.83 | +506.87 ± 80.98 | +1223.99 ± 118.09 | +1976.02 ± 321.39 | +1093.82 ± 104.83 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +600.69 ± 45.74 | +516.51 ± 36.56 | +220.96 ± 34.74 | +249.63 ± 27.45 | +445.77 ± 72.12 | +1161.02 ± 112.90 | +1031.89 ± 198.71 | +532.20 ± 52.90 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +852.51 ± 68.44 | +643.36 ± 43.02 | +158.99 ± 28.08 | +308.58 ± 20.13 | +488.15 ± 76.65 | +1184.12 ± 112.74 | +1923.89 ± 317.34 | +1130.75 ± 103.49 |
| Transformer S, twice as long, a window of 256 | LZP | +678.96 ± 54.57 | +547.21 ± 37.28 | +160.79 ± 28.15 | +310.87 ± 20.13 | +469.40 ± 76.27 | +1159.87 ± 114.72 | +1353.86 ± 255.24 | +659.21 ± 60.44 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +844.09 ± 68.39 | +634.78 ± 42.91 | +149.19 ± 27.92 | +302.99 ± 20.05 | +483.41 ± 76.67 | +1176.08 ± 112.68 | +1916.28 ± 317.27 | +1114.98 ± 103.21 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +556.59 ± 44.24 | +475.47 ± 35.48 | +121.34 ± 25.08 | +194.67 ± 23.35 | +422.30 ± 67.32 | +1113.12 ± 107.48 | +972.15 ± 191.74 | +553.35 ± 51.59 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -119.68 ± 8.92 | -104.30 ± 8.64 | -250.43 ± 28.54 | -69.04 ± 9.01 | -68.11 ± 13.48 | -109.86 ± 16.62 | -198.51 ± 29.82 | -34.42 ± 8.56 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -28.89 ± 4.78 | -32.54 ± 4.40 | -40.93 ± 13.24 | -45.32 ± 8.61 | -36.91 ± 8.72 | -36.60 ± 10.44 | -10.20 ± 18.67 | -0.05 ± 6.27 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -92.61 ± 8.64 | -81.23 ± 8.35 | -186.74 ± 27.33 | -64.23 ± 9.52 | -47.64 ± 14.95 | -99.62 ± 18.61 | -150.92 ± 30.01 | -14.30 ± 10.44 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -44.10 ± 6.28 | -41.04 ± 6.27 | -99.61 ± 20.97 | -54.97 ± 8.51 | -23.47 ± 10.68 | -47.90 ± 14.21 | -59.74 ± 21.23 | +21.16 ± 7.93 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |

Mistakes, after 4096 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +352.15 ± 30.51 | +252.08 ± 16.95 | +75.43 ± 12.86 | +130.40 ± 10.59 | +199.75 ± 30.60 | +463.16 ± 44.94 | +864.78 ± 145.93 | +410.06 ± 44.19 |
| Transformer S, seed 0, a window of 256 | LZP | +279.84 ± 23.84 | +225.98 ± 15.06 | +78.13 ± 12.97 | +132.35 ± 10.58 | +197.83 ± 30.56 | +464.84 ± 45.84 | +555.73 ± 117.16 | +266.13 ± 27.12 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +352.71 ± 30.52 | +252.69 ± 16.99 | +74.96 ± 12.84 | +130.96 ± 10.59 | +200.55 ± 30.62 | +466.27 ± 45.27 | +865.10 ± 145.85 | +408.98 ± 44.09 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +221.36 ± 20.39 | +175.73 ± 13.22 | +68.04 ± 12.46 | +80.09 ± 11.58 | +143.70 ± 24.57 | +393.65 ± 41.18 | +455.08 ± 99.17 | +204.26 ± 22.62 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +337.11 ± 30.40 | +237.43 ± 16.37 | +48.55 ± 9.46 | +131.09 ± 11.22 | +189.60 ± 29.04 | +431.16 ± 43.18 | +847.76 ± 146.97 | +402.68 ± 43.00 |
| Transformer S, seed 1, a window of 256 | LZP | +264.80 ± 23.61 | +211.33 ± 14.40 | +51.26 ± 9.57 | +133.04 ± 11.22 | +187.68 ± 28.96 | +432.84 ± 44.06 | +538.71 ± 117.75 | +258.74 ± 26.25 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +337.67 ± 30.40 | +238.03 ± 16.41 | +48.09 ± 9.46 | +131.65 ± 11.22 | +190.40 ± 29.05 | +434.27 ± 43.51 | +848.08 ± 146.89 | +401.60 ± 42.90 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +206.32 ± 20.09 | +161.08 ± 12.52 | +41.17 ± 9.28 | +80.78 ± 12.11 | +133.55 ± 22.76 | +361.65 ± 39.38 | +438.06 ± 99.40 | +196.87 ± 21.82 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +350.36 ± 30.79 | +250.34 ± 16.76 | +67.77 ± 12.32 | +142.16 ± 11.67 | +196.81 ± 30.19 | +450.92 ± 44.16 | +862.71 ± 148.74 | +410.74 ± 44.34 |
| Transformer S, seed 2, a window of 256 | LZP | +278.05 ± 24.18 | +224.24 ± 14.84 | +70.47 ± 12.42 | +144.11 ± 11.65 | +194.89 ± 30.16 | +452.59 ± 45.07 | +553.67 ± 120.57 | +266.81 ± 27.60 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +350.92 ± 30.79 | +250.94 ± 16.80 | +67.30 ± 12.31 | +142.73 ± 11.66 | +197.60 ± 30.20 | +454.02 ± 44.48 | +863.04 ± 148.66 | +409.66 ± 44.24 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +219.56 ± 20.71 | +173.99 ± 12.99 | +60.38 ± 12.01 | +91.85 ± 12.76 | +140.75 ± 24.23 | +381.41 ± 40.30 | +453.02 ± 102.46 | +204.94 ± 23.15 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +342.92 ± 30.78 | +242.39 ± 16.65 | +55.77 ± 11.35 | +134.29 ± 10.99 | +193.92 ± 29.81 | +441.20 ± 43.74 | +857.90 ± 148.74 | +402.89 ± 44.42 |
| Transformer S, seed 3, a window of 256 | LZP | +270.61 ± 24.07 | +216.29 ± 14.69 | +58.47 ± 11.49 | +136.24 ± 10.99 | +192.00 ± 29.79 | +442.88 ± 44.63 | +548.86 ± 120.03 | +258.96 ± 27.23 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +343.48 ± 30.78 | +243.00 ± 16.70 | +55.30 ± 11.39 | +134.85 ± 10.99 | +194.72 ± 29.82 | +444.31 ± 44.08 | +858.22 ± 148.66 | +401.81 ± 44.31 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +212.13 ± 20.58 | +166.04 ± 12.80 | +48.38 ± 11.14 | +83.98 ± 12.06 | +137.87 ± 23.67 | +371.69 ± 39.90 | +448.20 ± 101.91 | +197.09 ± 22.73 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +325.70 ± 30.26 | +226.75 ± 16.34 | +30.34 ± 7.83 | +116.18 ± 9.77 | +180.62 ± 27.55 | +419.24 ± 42.01 | +832.59 ± 146.31 | +403.85 ± 44.11 |
| Transformer S, twice as long, a window of 256 | LZP | +253.39 ± 23.37 | +200.65 ± 14.19 | +33.04 ± 7.92 | +118.13 ± 9.77 | +178.70 ± 27.41 | +420.92 ± 42.91 | +523.55 ± 116.76 | +259.91 ± 26.86 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +326.26 ± 30.27 | +227.35 ± 16.38 | +29.87 ± 7.86 | +116.75 ± 9.75 | +181.42 ± 27.55 | +422.35 ± 42.36 | +832.92 ± 146.23 | +402.77 ± 44.00 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +194.90 ± 19.84 | +150.39 ± 12.26 | +22.96 ± 7.73 | +65.87 ± 10.52 | +124.57 ± 21.09 | +349.73 ± 38.17 | +422.90 ± 98.57 | +198.04 ± 22.28 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -26.45 ± 3.06 | -25.33 ± 3.08 | -45.09 ± 9.30 | -14.22 ± 6.05 | -19.13 ± 5.77 | -43.92 ± 7.42 | -32.18 ± 10.15 | -6.21 ± 2.78 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -11.41 ± 2.57 | -10.68 ± 2.40 | -18.21 ± 6.41 | -14.91 ± 6.89 | -8.98 ± 3.81 | -11.92 ± 5.20 | -15.16 ± 9.88 | +1.17 ± 2.93 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -24.66 ± 3.27 | -23.59 ± 3.16 | -37.43 ± 8.61 | -25.98 ± 8.29 | -16.19 ± 5.69 | -31.67 ± 6.87 | -30.12 ± 11.83 | -6.89 ± 3.86 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -17.22 ± 3.20 | -15.65 ± 3.00 | -25.43 ± 9.97 | -18.11 ± 6.67 | -13.30 ± 5.34 | -21.96 ± 6.37 | -25.31 ± 12.13 | +0.96 ± 3.43 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |

Regret, bits, after 8192 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +2067.99 ± 145.71 | +1636.17 ± 96.37 | +858.11 ± 96.52 | +867.65 ± 48.87 | +1256.90 ± 193.08 | +2944.83 ± 270.83 | +4279.93 ± 663.42 | +2376.91 ± 217.25 |
| Transformer S, seed 0, a window of 256 | LZP | +1800.13 ± 127.17 | +1469.70 ± 88.32 | +859.87 ± 96.63 | +869.98 ± 48.87 | +1231.77 ± 191.96 | +2915.55 ± 273.66 | +3492.78 ± 580.78 | +1542.23 ± 138.67 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +2058.48 ± 145.70 | +1626.93 ± 96.34 | +846.69 ± 96.57 | +860.21 ± 48.81 | +1251.87 ± 193.14 | +2936.81 ± 270.89 | +4269.09 ± 663.52 | +2361.70 ± 217.11 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +1562.95 ± 112.54 | +1303.58 ± 85.06 | +835.08 ± 91.60 | +577.05 ± 58.23 | +1085.71 ± 170.53 | +2769.30 ± 263.46 | +2891.59 ± 495.98 | +1339.85 ± 127.61 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +1884.77 ± 138.88 | +1493.89 ± 94.50 | +442.50 ± 64.79 | +821.07 ± 48.81 | +1193.16 ± 185.02 | +2796.94 ± 262.69 | +3887.04 ± 630.49 | +2313.25 ± 205.35 |
| Transformer S, seed 1, a window of 256 | LZP | +1616.92 ± 120.33 | +1327.41 ± 86.22 | +444.26 ± 64.88 | +823.39 ± 48.81 | +1168.03 ± 184.33 | +2767.66 ± 265.68 | +3099.88 ± 546.91 | +1478.57 ± 128.88 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +1875.27 ± 138.87 | +1484.65 ± 94.47 | +431.08 ± 64.79 | +813.63 ± 48.73 | +1188.13 ± 185.09 | +2788.92 ± 262.72 | +3876.20 ± 630.60 | +2298.04 ± 205.22 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +1379.74 ± 105.68 | +1161.30 ± 82.52 | +419.47 ± 61.01 | +530.47 ± 56.11 | +1021.97 ± 162.67 | +2621.41 ± 255.50 | +2498.70 ± 461.55 | +1276.19 ± 117.01 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +2013.73 ± 145.21 | +1590.34 ± 97.34 | +731.54 ± 95.04 | +859.22 ± 47.57 | +1212.85 ± 190.87 | +2919.83 ± 276.53 | +4182.51 ± 659.02 | +2344.31 ± 218.33 |
| Transformer S, seed 2, a window of 256 | LZP | +1745.87 ± 126.95 | +1423.86 ± 89.41 | +733.30 ± 95.14 | +861.54 ± 47.57 | +1187.72 ± 190.72 | +2890.56 ± 279.65 | +3395.35 ± 577.63 | +1509.63 ± 140.43 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +2004.22 ± 145.20 | +1581.09 ± 97.31 | +720.12 ± 95.10 | +851.78 ± 47.55 | +1207.82 ± 190.94 | +2911.81 ± 276.59 | +4171.67 ± 659.12 | +2329.10 ± 218.22 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +1508.69 ± 112.48 | +1257.74 ± 86.13 | +708.51 ± 90.84 | +568.62 ± 57.54 | +1041.66 ± 169.85 | +2744.31 ± 269.69 | +2794.17 ± 493.35 | +1307.25 ± 129.26 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +1920.41 ± 141.85 | +1512.39 ± 94.64 | +561.05 ± 77.42 | +840.46 ± 46.45 | +1166.31 ± 182.11 | +2819.03 ± 266.93 | +4010.46 ± 647.85 | +2278.08 ± 213.68 |
| Transformer S, seed 3, a window of 256 | LZP | +1652.56 ± 123.46 | +1345.92 ± 86.49 | +562.81 ± 77.51 | +842.78 ± 46.45 | +1141.18 ± 181.89 | +2789.76 ± 269.97 | +3223.31 ± 566.00 | +1443.40 ± 135.69 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +1910.91 ± 141.84 | +1503.15 ± 94.61 | +549.63 ± 77.47 | +833.02 ± 46.39 | +1161.28 ± 182.19 | +2811.01 ± 266.98 | +3999.62 ± 647.95 | +2262.87 ± 213.56 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +1415.38 ± 108.87 | +1179.80 ± 82.98 | +538.02 ± 73.71 | +549.86 ± 56.15 | +995.12 ± 160.55 | +2643.50 ± 259.53 | +2622.12 ± 481.79 | +1241.02 ± 124.12 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +1828.95 ± 139.92 | +1427.77 ± 93.60 | +360.55 ± 57.14 | +729.36 ± 40.55 | +1117.95 ± 173.13 | +2728.30 ± 257.30 | +3883.93 ± 638.51 | +2305.79 ± 209.60 |
| Transformer S, twice as long, a window of 256 | LZP | +1561.09 ± 120.78 | +1261.30 ± 84.54 | +362.31 ± 57.22 | +731.68 ± 40.55 | +1092.82 ± 172.48 | +2699.03 ± 260.29 | +3096.78 ± 554.02 | +1471.11 ± 130.54 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +1819.44 ± 139.90 | +1418.53 ± 93.57 | +349.13 ± 57.19 | +721.92 ± 40.46 | +1112.92 ± 173.19 | +2720.29 ± 257.37 | +3873.09 ± 638.62 | +2290.58 ± 209.45 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +1323.91 ± 105.91 | +1095.18 ± 80.87 | +337.52 ± 53.81 | +438.76 ± 47.89 | +946.76 ± 150.74 | +2552.78 ± 249.68 | +2495.60 ± 468.09 | +1268.73 ± 119.14 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -239.04 ± 17.75 | -208.40 ± 17.17 | -497.56 ± 57.47 | -138.30 ± 18.03 | -138.95 ± 27.50 | -216.52 ± 32.71 | -396.00 ± 59.48 | -71.12 ± 14.32 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -55.83 ± 9.37 | -66.12 ± 8.68 | -81.95 ± 26.66 | -91.71 ± 17.25 | -75.21 ± 17.45 | -68.63 ± 20.82 | -3.11 ± 35.59 | -7.46 ± 10.34 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -184.78 ± 17.04 | -162.57 ± 16.40 | -370.99 ± 55.07 | -129.86 ± 19.15 | -94.90 ± 30.12 | -191.53 ± 35.38 | -298.58 ± 59.84 | -38.52 ± 17.72 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -91.47 ± 12.45 | -84.62 ± 12.32 | -200.50 ± 42.12 | -111.10 ± 17.19 | -48.36 ± 21.27 | -90.72 ± 28.10 | -126.53 ± 42.81 | +27.71 ± 13.25 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |

Mistakes, after 8192 symbols:

| network | less | all | all but shift registers | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|
| Transformer S, seed 0, a window of 256 | the five, mixed | +722.91 ± 61.67 | +525.79 ± 35.18 | +155.19 ± 26.09 | +277.38 ± 21.33 | +427.17 ± 65.32 | +1008.76 ± 97.87 | +1732.63 ± 294.37 | +794.79 ± 84.26 |
| Transformer S, seed 0, a window of 256 | LZP | +616.83 ± 52.56 | +484.34 ± 32.45 | +157.89 ± 26.20 | +279.35 ± 21.32 | +424.40 ± 65.23 | +1010.51 ± 98.97 | +1295.49 ± 256.48 | +569.70 ± 57.11 |
| Transformer S, seed 0, a window of 256 | the vote of the five | +723.57 ± 61.69 | +526.51 ± 35.25 | +154.72 ± 26.07 | +277.95 ± 21.33 | +427.96 ± 65.34 | +1012.39 ± 98.27 | +1732.96 ± 294.29 | +793.77 ± 84.17 |
| Transformer S, seed 0, a window of 256 | Context Tree Weighting | +509.87 ± 48.20 | +385.03 ± 29.23 | +147.81 ± 25.68 | +165.07 ± 23.49 | +310.70 ± 53.29 | +868.71 ± 91.74 | +1149.33 ± 235.83 | +459.21 ± 50.89 |
| Transformer S, seed 1, a window of 256 | the five, mixed | +692.96 ± 61.29 | +497.68 ± 34.11 | +101.57 ± 19.18 | +278.95 ± 22.71 | +407.70 ± 62.27 | +944.82 ± 94.30 | +1693.29 ± 295.46 | +785.06 ± 83.18 |
| Transformer S, seed 1, a window of 256 | LZP | +586.88 ± 51.89 | +456.23 ± 31.23 | +104.28 ± 19.29 | +280.91 ± 22.70 | +404.92 ± 62.15 | +946.57 ± 95.39 | +1256.14 ± 255.92 | +559.98 ± 56.48 |
| Transformer S, seed 1, a window of 256 | the vote of the five | +693.62 ± 61.30 | +498.40 ± 34.17 | +101.11 ± 19.17 | +279.51 ± 22.70 | +408.49 ± 62.29 | +948.45 ± 94.71 | +1693.61 ± 295.38 | +784.04 ± 83.09 |
| Transformer S, seed 1, a window of 256 | Context Tree Weighting | +479.92 ± 47.47 | +356.92 ± 27.92 | +94.19 ± 18.98 | +166.64 ± 24.66 | +291.23 ± 49.81 | +804.78 ± 88.26 | +1109.98 ± 235.05 | +449.49 ± 50.33 |
| Transformer S, seed 2, a window of 256 | the five, mixed | +720.24 ± 62.20 | +523.01 ± 34.84 | +139.09 ± 24.90 | +301.89 ± 23.58 | +423.57 ± 64.83 | +983.27 ± 96.18 | +1730.51 ± 299.60 | +798.00 ± 85.36 |
| Transformer S, seed 2, a window of 256 | LZP | +614.15 ± 53.15 | +481.56 ± 32.06 | +141.79 ± 25.02 | +303.85 ± 23.56 | +420.79 ± 64.76 | +985.02 ± 97.32 | +1293.37 ± 262.34 | +572.91 ± 58.80 |
| Transformer S, seed 2, a window of 256 | the vote of the five | +720.89 ± 62.22 | +523.73 ± 34.91 | +138.62 ± 24.90 | +302.45 ± 23.58 | +424.36 ± 64.85 | +986.90 ± 96.60 | +1730.84 ± 299.53 | +796.98 ± 85.28 |
| Transformer S, seed 2, a window of 256 | Context Tree Weighting | +507.19 ± 48.77 | +382.25 ± 28.81 | +131.70 ± 24.59 | +189.58 ± 26.00 | +307.09 ± 52.95 | +843.22 ± 89.97 | +1147.20 ± 241.63 | +462.43 ± 52.61 |
| Transformer S, seed 3, a window of 256 | the five, mixed | +706.05 ± 62.25 | +507.54 ± 34.59 | +116.49 ± 23.00 | +285.93 ± 22.17 | +418.11 ± 64.03 | +965.29 ± 95.51 | +1722.92 ± 300.23 | +781.55 ± 85.00 |
| Transformer S, seed 3, a window of 256 | LZP | +599.97 ± 53.06 | +466.09 ± 31.77 | +119.19 ± 23.14 | +287.89 ± 22.16 | +415.34 ± 63.97 | +967.04 ± 96.61 | +1285.78 ± 262.20 | +556.47 ± 57.97 |
| Transformer S, seed 3, a window of 256 | the vote of the five | +706.71 ± 62.27 | +508.26 ± 34.66 | +116.02 ± 23.03 | +286.49 ± 22.17 | +418.91 ± 64.05 | +968.92 ± 95.93 | +1723.24 ± 300.15 | +780.53 ± 84.90 |
| Transformer S, seed 3, a window of 256 | Context Tree Weighting | +493.01 ± 48.66 | +366.78 ± 28.48 | +109.11 ± 22.78 | +173.62 ± 24.48 | +301.64 ± 51.81 | +825.24 ± 89.36 | +1139.61 ± 241.34 | +445.98 ± 51.89 |
| Transformer S, twice as long, a window of 256 | the five, mixed | +670.80 ± 61.20 | +475.54 ± 33.91 | +64.15 ± 15.88 | +250.11 ± 20.06 | +387.94 ± 58.92 | +922.53 ± 92.21 | +1671.02 ± 295.42 | +783.49 ± 84.54 |
| Transformer S, twice as long, a window of 256 | LZP | +564.72 ± 51.72 | +434.08 ± 30.80 | +66.85 ± 15.97 | +252.07 ± 20.06 | +385.17 ± 58.71 | +924.29 ± 93.31 | +1233.88 ± 256.01 | +558.40 ± 56.99 |
| Transformer S, twice as long, a window of 256 | the vote of the five | +671.46 ± 61.22 | +476.26 ± 33.98 | +63.68 ± 15.90 | +250.67 ± 20.04 | +388.74 ± 58.92 | +926.16 ± 92.63 | +1671.35 ± 295.34 | +782.47 ± 84.44 |
| Transformer S, twice as long, a window of 256 | Context Tree Weighting | +457.76 ± 47.27 | +334.78 ± 27.42 | +56.77 ± 15.76 | +137.80 ± 21.63 | +271.47 ± 46.04 | +782.49 ± 86.11 | +1087.71 ± 235.14 | +447.91 ± 50.71 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 0, a window of 256 | -52.11 ± 6.02 | -50.25 ± 6.12 | -91.04 ± 18.80 | -27.27 ± 12.00 | -39.23 ± 11.70 | -86.22 ± 14.31 | -61.61 ± 19.56 | -11.30 ± 4.86 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 1, a window of 256 | -22.16 ± 5.17 | -22.14 ± 4.75 | -37.43 ± 12.81 | -28.84 ± 13.82 | -19.75 ± 7.15 | -22.29 ± 10.51 | -22.27 ± 20.46 | -1.57 ± 5.24 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 2, a window of 256 | -49.44 ± 6.39 | -47.47 ± 6.20 | -74.94 ± 17.22 | -51.78 ± 16.63 | -35.62 ± 11.49 | -60.73 ± 12.53 | -59.49 ± 23.07 | -14.51 ± 7.08 |
| Transformer S, twice as long, a window of 256 | the network of an hour, seed 3, a window of 256 | -35.25 ± 6.25 | -32.00 ± 5.92 | -52.34 ± 20.07 | -35.82 ± 13.42 | -30.17 ± 10.56 | -42.76 ± 11.96 | -51.90 ± 23.47 | +1.94 ± 5.56 |
| *sequences* | | *300* | *251* | *47* | *55* | *53* | *49* | *49* | *47* |
