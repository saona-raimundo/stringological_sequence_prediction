# strpred-bench

The harness behind [BENCHMARKS.md](../BENCHMARKS.md): it runs the predictors
of `strpred` online on external data, next to three textbook yardsticks and
to the compressors installed on the system.

It is a separate crate so that `strpred` itself keeps no dependency; the
harness depends on `strpred` only, and calls `gzip`, `bzip2` and `xz` as
programs. Safe Rust, like the rest.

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
  Sequences (CC BY-SA 4.0). Only the entries (`seq/`, 2 GB) are fetched; the
  long term lists (`files/`) are stored outside GitHub.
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
  implementations of PPM, CTW or LZ78.
* **Compressors**: `gzip -9`, `bzip2 -9` and `xz -9e`, sizes in bits per
  input byte, container included.
