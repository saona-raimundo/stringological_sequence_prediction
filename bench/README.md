# strpred-bench

The harness behind [BENCHMARKS.md](../BENCHMARKS.md) and
[NEURAL.md](../NEURAL.md): it runs the predictors of `strpred` online on
external data, next to three textbook yardsticks and to the compressors
installed on the system, and on random sequences of known sources, next to a
neural network trained on them.

It is a separate crate so that `strpred` itself keeps no dependency; the
harness depends on `strpred` only, and calls `gzip`, `bzip2` and `xz` as
programs. Safe Rust, like the rest.

The implementations of earlier approaches (PPM, CTW, LZ78, automata
learning, forecasting models, ...) are not part of the harness either: they
run as separate programs behind the thin drivers of [`drivers/`](drivers/README.md),
and the harness reads their guesses back.

## The data

Nothing is stored in this repository. Everything comes from public Git
repositories:

```bash
git clone --depth 1 https://github.com/zlib-ng/corpora
```

```bash
git clone --depth 1 --filter=blob:none --sparse https://github.com/oeis/oeisdata
```

```bash
git -C oeisdata sparse-checkout set seq
```

```bash
git clone https://github.com/coreutils/coreutils
```

* `corpora` holds the Calgary and Canterbury corpora (among others).
* `oeisdata` is the official export of the On-Line Encyclopedia of Integer
  Sequences (CC BY-SA 4.0). Only the entries (`seq/`, 2 GB) are fetched. The
  long term lists (`files/A.../b*.txt`) are Git LFS objects served by
  oeis.org; the 400 used here were fetched through the LFS interface (one
  request to oeis.org per 50 files, ten seconds apart, as its `robots.txt`
  asks).
* The [Pizza&Chili repetitive corpus](https://pizzachili.dcc.uchile.cl/repcorpus.html)
  is downloaded file by file from its site (`real/`, `artificial/`,
  `pseudo-real/`, 18 files, 1 GB compressed).
* The two versioned documents are every release of one file of GNU
  coreutils, oldest first, one after the other:

```bash
cd coreutils && for f in src/ls.c NEWS; do
  for t in $(git tag | grep -E '^v[0-9]+\.[0-9]+$' | sort -V); do
    git cat-file -e $t:$f 2>/dev/null && git show $t:$f
  done > ../$(basename $f)-all-releases
done
```

## The runs

```bash
cargo run --release -- corpus "The Calgary corpus" corpora/calgary/{bib,book1,book2,geo,news,obj1,obj2,paper1,paper2,pic,progc,progl,progp,trans}
```

```bash
cargo run --release -- corpus "The large Canterbury corpus" corpora/large/{E.coli,bible.txt,world192.txt}
```

```bash
cargo run --release -- corpus "Versioned documents" ls.c-all-releases NEWS-all-releases
```

```bash
cargo run --release -- oeis oeisdata/seq 64
```

```bash
cargo run --release -- synthetic 16
```

```bash
cargo run --release -- large "Pizza&Chili: artificial texts" artificial/fib41 artificial/tm29 artificial/rs.13
```

`large` runs LZM alone and streams the file, so that it works on hundreds of
megabytes; it reports the size of the predictor's state.

## Against other people's predictors

```bash
cargo run --release -- export synthetic 16 > sequences
```

writes the sequences of a suite in the exchange format; a driver turns them
into guesses ([`drivers/README.md`](drivers/README.md)); then

```bash
cargo run --release -- versus synthetic 16 -- "PPM-C=5:ppmc.5,19:ppmc.19" "LZ78 SPA=lz78"
```

prints the crate's predictors and the others side by side, every guess
scored in the same way. A column `NAME=LABEL:FILE,LABEL:FILE` is one program
run with several values of a parameter: each sequence gets the best run,
chosen in hindsight, with its label in brackets.

Suites: `synthetic EXP`, `small EXP` (with three shift-register sequences
and TP), `noisy EXP RATE SEED` (the sequences of [`NOISE.md`](../NOISE.md)
with a share `RATE` of their symbols changed, and the tolerant predictors of
`strpred::noise`), `files FILE...`, `head BYTES FILE...`,
`oeis SEQ_DIR MIN_TERMS`, `lists DIR MIN LIMIT` (OEIS term lists) and
`lines FILE`.

Four more commands:

* `guess PREDICTOR SUITE...` writes the guesses of one of the crate's own
  predictors (`lzp`, `lzm`, `tp2`, `tp3`, `tp6`, `p3`, `bm`, `vote`,
  `vote3`, `backoff:K`, and the tolerant `tlzp`, `tbm` and `tvote`) in the
  same format, so that a slow run is made once;
  `versus --programs-only SUITE... -- NAME=GUESSES...` then builds a table
  from files alone.
* `rollout PREDICTOR HORIZON SUITE...` forecasts: the predictor reads each
  sequence, then is fed its own guesses for `HORIZON` more symbols, which
  it writes one line per sequence. A predictor with no guess (before its
  first symbol) stops it with an error. The multi-step forecasts of the
  probes on real values, which are not in this repository, are made so.
* `sampled CONTEXT [--own A,B] SUITE... -- NAME=GUESSES...` is for programs
  that only answer at some positions (the forecasting models): it compares
  there, and also runs the crate's predictors afresh on the `CONTEXT`
  symbols before each position. With `--own`, only the named predictors of
  the crate are run: one that is slow on a sequence is slow at every
  position that is asked. Such a predictor can still be scored with its
  whole past: `guess` writes its guesses once, and the file is passed as
  one more `NAME=GUESSES`.
* `agree A B [SKIP]` checks that two runs made the same guesses.

## Against a trained network

[NEURAL.md](../NEURAL.md) follows the design of Grau-Moya et al., "Learning
Universal Predictors" (ICML 2024): a source from which sequences can be
drawn without end, a network trained on such sequences, and the cumulative
regret on other sequences of the source. Two commands serve it.

```bash
cargo run --release -- sample --test work/test/classes.256 classes 1000003 6000 256
```

draws the sequences 0 to 5 999 of seed 1000003 of a source, 256 symbols
each, and writes them as a test set: `PREFIX.seq` in the exchange format,
`PREFIX.meta` with what every sequence is (its class, the size of what made
it, its length, its number of Lempel-Ziv phrases) and, for a random source,
`PREFIX.theta` with the probability the source gave a 1 at every step.
Without `--test` the sequences go to the standard output, one byte per
symbol and `LENGTH` bytes per sequence (255 after the end of a sequence that
stopped early), and a `COUNT` of 0 means without end: this is the stream a
network is trained on. Sequence `i` of a seed is a function of the two, so a
stream can be taken up where it was left.

The sources (`src/sources.rs`) are the two of that paper, ported from its
released code -- `voms` (variable-order Markov sources; `voms-text` reads
the context tree as the paper's text does) and `utm17`, `utm2` (the outputs
of random programs for the paper's machine, over 17 or 2 symbols) -- and the
classes the crate's predictors are made for: `periodic`, `sturmian`,
`morphic`, `automatic`, `zipline`, `lfsr`, and `classes`, which draws one of
the six. `sample --trace` writes, for the paper's sources, everything that
made a sequence, for the comparison with the released code.

```bash
cargo run --release -- regret work/test/classes.256 --csv scores/classes.256 -- "CTW=work/pred/classes.256.ctw24"
```

runs the crate's predictors on a test set, turns their guesses into
probabilities (`src/regret.rs`; NEURAL.md, §3), and prints for each the mean
cumulative regret in bits, the mistakes and the time per symbol, on the
whole set and on every class in it, next to the programs that wrote down
their probabilities (`NAME=PREFIX`). Such a program writes `PREFIX.lp`, the
natural logarithm of the probability it gave the symbol that came (32-bit
floats, one per symbol of the test set, in order); `PREFIX.arg`, the symbol
it found most probable (bytes); for a random binary source `PREFIX.odds`,
the logarithm of its odds of a 1, from which the expected regret is
computed; and `PREFIX.info`, the time it took.

| option | |
|---|---|
| `--at 256,1024` | the lengths at which the tables are made (default: the whole length) |
| `--own lzp,bm` | which of the crate's predictors are run (default `lzp,tp2,tp3,p3,bm`, with their vote and their mixture); `none` for the programs alone |
| `--threads 4` | sequences are run in parallel; the time per symbol is only meaningful with 1 |
| `--csv PREFIX` | also writes `PREFIX.summary.csv`, `PREFIX.curves.csv` (the regret and the mistakes along the sequence) and `PREFIX.sequences.csv` (one line per predictor and sequence) |
| `--title TEXT` | the heading of the tables |

The runs of NEURAL.md are three scripts, to be run from `bench/` once the
drivers are set up ([`drivers/README.md`](drivers/README.md)):

```bash
neural/check.sh
```

compares the ported sources with the released code, symbol by symbol, and
the sizes of the network with the paper's;

```bash
neural/run.sh sets sweep train ctw predict score timing more paired figures
```

makes the test sets, trains the networks (hours of four cores), runs them
and the paper's Context Tree Weighting on the test sets, scores everything
into `neural/results/scores`, trains the networks again from other initial
parameters (`more`: two more hours), sets them against the other predictors
sequence by sequence (`paired`), and draws the figures. The stages can
be run one at a time; all but `sweep` and `train`, which train, only make
what is missing. The large files (test sets, predictions) go to
`neural/work`, which Git ignores; the logs of training, the tables and the
trained parameters are kept in `neural/results`.

## What is measured

* **Error rate**: every predictor starts from nothing, guesses each symbol
  before seeing it, and is charged for every wrong guess.
* **Induced code**: the size of the file one gets by coding, for every
  symbol, whether the guess was right (with the Krichevsky-Trofimov
  estimator) and, when it was not, which of the other symbols came. A decoder
  that runs the same predictor recovers the data, so this is comparable with
  the output of a compressor.
* **Yardsticks** (`src/yardstick.rs`): the most frequent symbol so far; the
  last symbol; and context statistics with back-off, which predict what most
  often followed the longest suffix of the past, of length at most `k`, that
  has occurred before. These are a few lines each and are *not*
  implementations of PPM, CTW or LZ78 -- for those, see `drivers/`.
* **Log-loss**: where another program reports the probabilities behind its
  guesses, their total log-loss, in the same unit as the induced code.
* **Compressors**: `gzip -9`, `bzip2 -9` and `xz -9e`, sizes in bits per
  input byte, container included.
* **Cumulative regret** (`regret`): the bits that a predictor's
  probabilities lose, over a sequence, to the source that made it; see
  above and NEURAL.md.
