# Drivers for other people's predictors

The head-to-head comparisons of [BENCHMARKS.md](../../BENCHMARKS.md) run the
earlier approaches in the implementations of their own authors, and
[NEURAL.md](../../NEURAL.md) trains a Transformer with the code of the paper
it comes from. Nothing of those implementations is in this repository: each
is fetched by hand into `bench/third_party/` (ignored by Git) or installed
with `pip`, and a *driver* -- a thin program that contains no prediction
algorithm -- feeds it sequences and writes down its guesses.

## The exchange format

```text
sequences:  SIGMA N s_0 s_1 ... s_{N-1}     one line per sequence; symbols are 0 .. SIGMA-1
guesses:    g_0 g_1 ... g_{N-1}             one line per sequence; g_t is made from s_0 .. s_{t-1}
            # bits B failures F             optional second line
```

A guess of `-1` means "none", and `?` means "this position was not asked".
`B` is the log-loss that the program's probabilities give the sequence, in
bits; `F` counts the times the program could not answer. The harness writes
the sequences (`strpred-bench export`), scores the guesses exactly as it
scores the crate's own predictors (`versus`, `sampled`) and never accepts a
guess for the first symbol, for which the crate's predictors have none.

## The implementations

| driver | implementation | version | licence |
|---|---|---|---|
| `vmm/VmmDriver.java` | the VMM package of R. Begleiter, R. El-Yaniv and G. Yona (PPM-C, DE-CTW, BI-CTW, LZ78, LZ-MS, PST), the Java code of their JAIR 2004 study, as redistributed in `github.com/locklin/VMM` (`inst/java/vmm.jar`, `trove.jar`) | commit `bcbc3fb` | GPL (2 or later in the Java sources) |
| `lz78/` | `lz78-rust`, the LZ78 sequential probability assignment of N. Sagan and T. Weissman, `github.com/NSagan271/lz78_rust` | commit `fb7c7ab` | none stated |
| `python/ctw_deepmind.py` | `models/ctw.py` of `github.com/google-deepmind/neural_networks_solomonoff_induction` ("Learning Universal Predictors") | commit `d938e63` | Apache 2.0 |
| `python/transformer_deepmind.py` | `models/transformer.py` of the same repository, with the loss and the update of its `train.py`; on `jax` 0.12.1, `dm-haiku` 0.0.17, `optax` 0.2.9 | commit `d938e63` | Apache 2.0 |
| `python/check_sources.py` | `data/utms.py` and `data/ctw_data_generator.py` of the same repository: no predictor, the sources of sequences that `bench/src/sources.rs` ports | commit `d938e63` | Apache 2.0 |
| `python/rpni_aalpy.py` | RPNI of AALpy, `github.com/DES-Lab/AALpy` | 2.0.0 | MIT |
| `python/berlekamp_massey.py` | `galois.berlekamp_massey`, `github.com/mhostetter/galois` | 0.4.11 | MIT |
| `python/forecast.py` | `chronos-forecasting` 2.3.2 with the weights `amazon/chronos-bolt-small`, `amazon/chronos-bolt-base`, `amazon/chronos-2`; `timesfm` 3.0.2 with the weights `google/timesfm-2.5-200m-pytorch`, `google/timesfm-3.0-pytorch`; on `torch` 2.15 | as named | Apache 2.0 (the libraries) |

## Setting up

From `bench/`:

```bash
mkdir -p third_party && cd third_party && git clone https://github.com/locklin/VMM && git clone https://github.com/NSagan271/lz78_rust && git clone https://github.com/google-deepmind/neural_networks_solomonoff_induction && cd ..
```

```bash
javac -nowarn -d build/java -cp third_party/VMM/inst/java/vmm.jar:third_party/VMM/inst/java/trove.jar drivers/vmm/VmmDriver.java
```

```bash
cargo build --release --manifest-path drivers/lz78/Cargo.toml
```

```bash
python3 -m venv venv-small && venv-small/bin/pip install numpy jax jaxtyping aalpy galois dm-haiku optax dm-tree absl-py tqdm matplotlib
```

```bash
python3 -m venv venv-fm && venv-fm/bin/pip install torch chronos-forecasting "timesfm[torch]"
```

The runs were made with OpenJDK 21, Rust 1.97 and Python 3.13, on four
cores without a graphics processor.

## How each one is used

**The VMM package** trains a model on a sequence and then gives the
probability of a symbol after a context. The guess is the most probable
symbol (the smallest one in a tie).

* `retrain:1` -- a new model is trained on the whole past before every
  guess, and asked with the last symbols as context (one more than the
  order; the last 64 for LZ78 and LZ-MS, which parse their context from the
  root of their tree). This is the package used online exactly as its
  interface allows, at a quadratic cost; it is how DE-CTW, PST, LZ78 and
  LZ-MS are run, on sequences of at most 8192 symbols.
* `online` -- for PPM-C and binary CTW, whose models grow one symbol at a
  time, the same guesses at a linear cost. The package does not offer this
  (asking a question moves the model's position in its tree), so the driver
  restores the position around the questions. `check.sh` verifies that the
  guesses are those of `retrain:1`:

```bash
drivers/check.sh
```

* `halves` -- the protocol of the JAIR study (train on the first half of a
  file, average log-loss of the second half), to check the set-up against
  the published table; see BENCHMARKS.md.

```bash
java -cp third_party/VMM/inst/java/vmm.jar:third_party/VMM/inst/java/trove.jar:build/java VmmDriver ppmc 5 online 6 < sequences > guesses
```

The parameters are those of the study's grids: the order `D` of PPM-C in
`{1, 3, ..., 19}` (and beyond: 25, 32, 48, 64), the depth of BI-CTW, in
bits, in `{8, 16, 32, 64}` (and 128, 256), the order of DE-CTW in
`{2, 4, 8, 16, 32}`, the order of PST in `{5, 10, 15, 20}` with the other
parameters of the package's usage example (`Pmin = 0.001`, `alpha = 0`,
`gamma = 0.0001`, `r = 1.05`), and `M` in `{2, 4, 6, 8}` with `S = 0` for
LZ-MS. Where a table gives one column to a predictor, the parameter is the
best one *for that sequence, chosen in hindsight*, and is shown in brackets.

**The LZ78 assignment** is used online, as in its paper: before every symbol
the model gives the distribution of the node of the LZ78 tree that the
current phrase has reached, then it is trained on the symbol. `backshift`
asks the same model the way the crate's Python interface asks a trained
model by default (at the root or at a leaf, the last 5 symbols are parsed
again to find a node with statistics).

```bash
drivers/lz78/target/release/lz78-driver plain < sequences > guesses
```

**DeepMind's CTW** is online by construction: one pass returns, for every
position, the distribution of the next symbol before the tree is updated
with it.

```bash
venv-small/bin/python -I drivers/python/ctw_deepmind.py third_party 32 < sequences > guesses
```

With a third argument it writes probabilities instead of guesses, for
`strpred-bench regret`: `PREFIX.lp`, `PREFIX.arg`, `PREFIX.odds` and
`PREFIX.info` (see [`../README.md`](../README.md)).

```bash
venv-small/bin/python -I drivers/python/ctw_deepmind.py third_party 24 work/pred/voms.256.ctw24 < work/test/voms.256.seq
```

**DeepMind's Transformer** is the only predictor here that is trained
before it is used. `train` reads the stream of a source from its standard
input (`strpred-bench sample`: 128 sequences of 256 symbols per step, each
seen once), and makes the steps of the released `train.py` -- its loss, its
Adam update -- on the released network, in the paper's size `S`, `M` or
`L`. Positions after the end of a sequence that stopped early do not count
in the loss. The driver adds what the released loop lacks: a log
(`OUT.log`: step, seconds, seconds of processor, mean loss in bits per
sequence since the last line), saved parameters (`OUT.stepK.npz`, with the
state of the optimizer, so that a run can go on: `--resume`), a choice of
the learning rate (`--lr`, and `--decay K`: constant up to step `K`, then
falling linearly to zero at the last step) and of the seed.

```bash
target/release/strpred-bench sample classes 1 0 256 | venv-small/bin/python -I drivers/python/transformer_deepmind.py train third_party S 2 8000 work/runs/classes.S --lr 3e-3 --save 1000,8000
```

`predict` runs saved parameters on a test set and writes the same four
files as the CTW driver. The network sees a whole sequence at once, as in
the paper; with `--window 256` it sees the last 256 symbols at most, for
sequences longer than those it was trained on. `count` prints the number of
parameters of the three sizes.

```bash
venv-small/bin/python -I drivers/python/transformer_deepmind.py predict third_party S 2 work/runs/classes.S.step8000.npz work/pred/classes.256.S < work/test/classes.256.seq
```

**The sources of the paper** are not predictors, but the ports of
`bench/src/sources.rs` are checked against them in the same way:
`check_sources.py` replays through the released machine every program that
`strpred-bench sample --trace` drew, asks the released Markov source for
its probabilities along every sequence, and compares. `neural/check.sh`
runs it:

```bash
neural/check.sh
```

**RPNI** gets the positions `0 .. t-1`, written in a base, as words, and the
symbols at these positions as their labels; the guess for position `t` is
the output on the digits of `t` of the Moore machine it builds. The machine
is rebuilt whenever the past has grown by a tenth. The base (2, 3 or 6) and
the order of the digits are chosen in hindsight, like the parameters above.

```bash
venv-small/bin/python -I drivers/python/rpni_aalpy.py 2 lsd 1.1 < sequences > guesses
```

**Berlekamp-Massey** gets the past and returns the shortest shift register
that produces it, whose next output is the guess; it is run again before
every guess.

```bash
venv-small/bin/python -I drivers/python/berlekamp_massey.py 1 < sequences > guesses
```

**The forecasting models** are used zero-shot: the 512 symbols before a
position, read as numbers, are the context, and the guess is the symbol
nearest to the median one-step forecast. Without a graphics processor a
forecast takes 40 to 200 ms of three cores, so the models are asked at 256
random positions of every sequence (and, for the two best, at 128 of these
with 2 048 symbols of context); the crate's predictors are scored at the
same positions, both with the whole past and with the same context only.
`HF_HUB_DISABLE_XET=1` makes the weights come from the plain download
servers of Hugging Face.

```bash
HF_HUB_DISABLE_XET=1 venv-fm/bin/python -I drivers/python/forecast.py timesfm-3.0 512 256 < sequences > guesses
```

## Reading the results

```bash
target/release/strpred-bench export synthetic 16 > sequences
```

```bash
target/release/strpred-bench versus synthetic 16 -- "PPM-C=5:guesses.ppmc.5,19:guesses.ppmc.19" "LZ78 SPA=guesses.lz78"
```

```bash
target/release/strpred-bench sampled 512 synthetic 16 -- "TimesFM 3.0=guesses.timesfm"
```
