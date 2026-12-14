# strpred-bench

The harness behind [BENCHMARKS.md](../BENCHMARKS.md): it runs the predictors
of `strpred` online on external data, next to three textbook yardsticks and
to the compressors installed on the system.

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

Three more commands:

* `guess PREDICTOR SUITE...` writes the guesses of one of the crate's own
  predictors (`lzp`, `lzm`, `tp2`, `tp3`, `tp6`, `p3`, `bm`, `vote`,
  `vote3`, `backoff:K`, and the tolerant `tlzp`, `tbm` and `tvote`) in the
  same format, so that a slow run is made once;
  `versus --programs-only SUITE... -- NAME=GUESSES...` then builds a table
  from files alone.
* `sampled CONTEXT [--own A,B] SUITE... -- NAME=GUESSES...` is for programs
  that only answer at some positions (the forecasting models): it compares
  there, and also runs the crate's predictors afresh on the `CONTEXT`
  symbols before each position. With `--own`, only the named predictors of
  the crate are run: one that is slow on a sequence is slow at every
  position that is asked. Such a predictor can still be scored with its
  whole past: `guess` writes its guesses once, and the file is passed as
  one more `NAME=GUESSES`.
* `agree A B [SKIP]` checks that two runs made the same guesses.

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
