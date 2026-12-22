# Benchmarks

Where do the predictors of this crate stand outside their own experiments?
This document answers five questions:

1. [Which existing benchmarks are relevant](#1-relevant-benchmarks) to
   online prediction of deterministic, highly structured sequences?
2. [What had been done before](#2-earlier-approaches) for the same problem?
3. [Which implementations](#3-implementations-of-the-earlier-approaches) of
   that earlier work exist?
4. [How do the predictors do](#4-results-on-external-data) on the benchmarks
   that could be reached?
5. [How do the earlier approaches do](#5-head-to-head), in the
   implementations of their authors, on the same sequences?

**In short** (the details are in §5.8):

* On the sequences the papers are about, the vote of LZP and P³ makes 2.2 to
  9 times fewer mistakes than PPM-C and CTW with their best parameters, and
  far fewer than LZ78; with their usual parameters the factor goes up to a
  hundred and more.
* Two classical algorithms beat it on their own ground and fail outside it:
  automata learning (RPNI) on small automata whose base it is told, and
  Berlekamp-Massey on shift registers. The second has since become an expert
  of the vote (`strpred::bm`): with it the vote makes 7 or 8 mistakes on a
  shift register, and what it makes elsewhere hardly changes.
* On text nothing is gained (LZP is two points behind PPM-C). On versioned
  text LZP makes five times fewer mistakes than PPM-C; on long integer
  sequences of the OEIS it is ahead of PPM-C and level with the deepest CTW.
* The pretrained forecasting models are the closest competitors: given the
  same 2 048 symbols, Chronos-2 is as accurate as LZP. The predictors of
  this crate are ahead through their unbounded memory, their cost and their
  guarantees, not through better pattern matching inside a window.
* All of this is without noise. With one symbol in a hundred changed, LZP
  alone falls behind the best CTW, and the noise-tolerant vote of
  `strpred::noise` is ahead again: [NOISE.md](NOISE.md), §4, has the same
  comparisons on noisy sequences. The forecasting models hold up better
  than the earlier approaches there: with 5% of the symbols changed,
  Chronos-2 is level with that vote on everything but shift registers.

**Read this first.**

* Unless said otherwise, every number below comes from a predictor that
  starts from nothing, guesses each symbol before seeing it, and is charged
  for each wrong guess. The earlier approaches are run in their authors'
  code behind thin drivers ([bench/drivers](bench/drivers/README.md)); how
  faithfully is checked in §5.1. The pretrained forecasting models of §5.7
  are the one exception to "from nothing".
* Where an earlier approach has a parameter (the order of PPM, the depth of
  CTW, the base given to an automaton learner), its column shows the best
  value **for each sequence, chosen in hindsight**. That favours it: the
  predictors of this crate get no such choice, except TP in one table.
* The machine has four cores and no graphics processor. The methods that
  have to be retrained on the past (DE-CTW, PST, LZ-MS, RPNI,
  Berlekamp-Massey) are therefore run on sequences of at most 8 192 symbols,
  and the pretrained forecasting models are asked at a sample of positions.
* Still out of reach: the SPiCe data, and the comparisons that need a
  different protocol (§6).

## 1. Relevant benchmarks

No established benchmark targets what the papers are about: online
prediction, from nothing, of one deterministic sequence of low complexity,
scored by the number of mistakes. The benchmarks that come closest fall into
three groups.

**A. Data that fits the assumptions** — deterministic, highly structured:

| Benchmark | What it is | Fit | Here |
|---|---|---|---|
| [Pizza&Chili repetitive corpus](https://pizzachili.dcc.uchile.cl/repcorpus.html) (Ferragina, Navarro) | The test bed of stringology for repetitive data: artificial texts (Fibonacci, Thue-Morse, run-rich strings), pseudo-real ones, and real collections (versions of source code and of Wikipedia articles, genomes of one species). Scored by compressed size, `z`, `r`. | The complexity measures are those of the LZP theorem. Never used for prediction. | Run (§4.4): the three artificial texts, six real collections and six pseudo-real ones, up to 468 MB each. |
| [OEIS](https://oeis.org) and the benchmarks drawn from it: Kaggle *Integer Sequence Learning* (2016), FACT (Belčák et al., NeurIPS 2022), IntSeqBERT ([arXiv:2603.05556](https://arxiv.org/abs/2603.05556)), NextTerm | 400 000 integer sequences, each deterministic and noiseless; the task is to continue them. | Deterministic, but most sequences grow without bound, and an entry lists about 100 terms. The relevant part is the sequences over small alphabets. | Run on the 39 559 such sequences of the [official export](https://github.com/oeis/oeisdata) (§4.5), and on the long term lists of a random sample of them (§5.6). |
| Automatic, morphic and Sturmian sequences (Allouche, Shallit) | The examples of the papers themselves. | Exact. | No suite exists; these are the crate's own experiments, compared with compressors in §4.6 and with the earlier approaches in §5. |

**B. The benchmarks of general discrete sequence prediction:**

| Benchmark | What it is | Fit | Here |
|---|---|---|---|
| Calgary corpus, as used by Begleiter, El-Yaniv and Yona ([JAIR 2004](https://jair.org/index.php/jair/article/view/10394)) with music and protein sequences | The classic comparison of PPM, CTW, LZ78, LZ-MS and PST on text, by average log-loss; also the oldest yardstick of data compression. | Outside the class: text has an LZ77 phrase every few bytes. It is where the earlier approaches are at home. | Run (§4.1), with the large Canterbury corpus (§4.2). |
| [SPiCe](https://spice.lis-lab.fr/) (2016) | A competition on guessing the next symbol, on data from automata, HMMs and real sources, scored by a ranking metric (NDCG@5). | Stochastic sources, many short sequences. | Host out of reach. |
| The datasets of [IPredict](https://github.com/tedgueniche/IPredict) / SPMF (BMS, FIFA, MSNBC, Kosarak, SIGN, Bible) | Web click streams and similar, used to compare CPT+, DG, AKOM, TDAG, LZ78. | Stochastic; sets of short sequences with a train/test split, not one sequence predicted online. | Fetched, not run: the protocol does not transfer (§6). |
| Neural benchmarks: the Chomsky-hierarchy tasks ([arXiv:2207.02098](https://arxiv.org/abs/2207.02098)); *Learning Universal Predictors* ([arXiv:2401.14953](https://arxiv.org/abs/2401.14953)): variable-order Markov sources, Chomsky tasks, programs of a universal machine; in-context prediction of pseudo-random generators ([arXiv:2502.10390](https://arxiv.org/abs/2502.10390), [arXiv:2510.26792](https://arxiv.org/abs/2510.26792)) | Sequence models trained on a family of tasks and tested on new members of it. | The pseudo-random generators are deterministic and noiseless, like our sequences; but all of these assume a training phase, which our predictors do not have. | The CTW of *Learning Universal Predictors* is one of the predictors of §5; its trained networks are not distributed. Shift-register sequences, the simplest pseudo-random generators, are in §5.4. |

**C. Time-series forecasting** — M4 and the other M competitions, the Monash
archive, ETT, GIFT-Eval; the field of TimesFM, Chronos, Moirai. Real-valued
and noisy, scored by MASE or CRPS over a horizon. The predictors here take
symbols and are built for exact structure, so running them on these
benchmarks needs two things that do not exist yet: a quantization, and a way
to live with noise. The opposite experiment is possible and is in §5.7: the
pretrained forecasting models, on the noiseless sequences.

## 2. Earlier approaches

**Universal prediction through compression** — the direct ancestors.

* *LZ78 as a predictor*: Feder, Merhav and Gutman, "Universal prediction of
  individual sequences" (IEEE Trans. Inf. Theory, 1992). Asymptotically as
  good as any finite-state predictor, at a rate of `O(1 / log n)`; no bound
  in terms of the complexity of a deterministic sequence. Its modern form is
  the family of LZ78 sequential probability assignments of Sagan and
  Weissman ([arXiv:2410.06589](https://arxiv.org/abs/2410.06589),
  [arXiv:2503.10574](https://arxiv.org/abs/2503.10574)).
* *Context models*: PPM (Cleary and Witten 1984; PPM-C, PPMd), context tree
  weighting (Willems, Shtarkov and Tjalkens 1995), probabilistic suffix
  trees (Ron, Singer and Tishby 1996), dynamic Markov compression, and the
  context-mixing compressors (PAQ, cmix). They predict from the last few
  symbols; the comparison of record is Begleiter, El-Yaniv and Yona (2004),
  where decomposed CTW and PPM-C come out best, at about 3 bits per
  character of log-loss on the Calgary corpus.
* *Sequence prediction in data mining*: dependency graphs, all-k-th-order
  Markov models, TDAG, Active LeZi, and the compact prediction trees CPT and
  CPT+ (Gueniche, Fournier-Viger et al. 2013, 2015).

**Finding the structure instead of the statistics.**

* *Grammar compression*: Sequitur (Nevill-Manning and Witten 1997), Re-Pair
  (Larsson and Moffat 1999). They build a straight-line program for the
  data, the complexity measure of Kosoy I, but offline and without
  predicting.
* *Automata learning*: state merging from examples (RPNI, Oncina and García
  1992; EDSM) and learning from queries (L*, Angluin 1987). Given the pairs
  (digits of `t`, symbol at `t`) they learn an automatic sequence (§5.4);
  they are batch learners without a mistake bound.
* *Algebraic guessing*: Berlekamp-Massey, which finds the shortest linear
  recurrence over a field and makes at most `2L` mistakes on a sequence of
  linear complexity `L` — a mistake bound of the same kind as ours, for a
  different complexity measure; the guessers of computer algebra (gfun,
  Guess, FindSequenceFunction); and program search over the OEIS (LODA;
  Gauthier and Urban, [arXiv:2301.11479](https://arxiv.org/abs/2301.11479)).

**Neural predictors.**

* Recurrent networks trained online on one sequence (Pérez-Ortiz et al.
  2001), and their descendants in compression, which learn while they code:
  lstm-compress, the LSTM mixer of cmix, NNCP.
* Networks meta-trained to be universal predictors (Grau-Moya et al., ICML
  2024), and large language models used in context ("Language modeling is
  compression", Delétang et al., [arXiv:2309.10668](https://arxiv.org/abs/2309.10668)).
* For time series: TimesFM, Chronos (which turns values into tokens and is a
  symbol predictor at heart), Moirai, Lag-Llama.

**Combining predictors**: the weighted majority algorithm (Littlestone and
Warmuth 1994), which this crate already uses, and its variants for experts
that change over time ([arXiv:1708.01744](https://arxiv.org/abs/1708.01744)).

What none of these has is what the papers are about: a bound on the number
of mistakes in terms of how simple the sequence is, with a state that stays
small. No implementation or experiment for the papers themselves was found
other than this crate.

## 3. Implementations of the earlier approaches

| Approach | Implementation | Language, licence | Interface | Status |
|---|---|---|---|---|
| PPM-C, decomposed and binary CTW, LZ78, LZ-MS, PST | Begleiter's VMM package, the code of the JAIR study, mirrored with sources in [locklin/VMM](https://github.com/locklin/VMM) | Java, GPL | `learn(sequence)`, then `predict(symbol, context)` gives a probability: "train, then test". | **Run** (§5.1 to §5.6). |
| LZ78 probability assignments | [NSagan271/lz78_rust](https://github.com/NSagan271/lz78_rust) | Rust with Python bindings, no licence stated | `train_on_symbol`, `spa` (the distribution of the next symbol): online as it is. | **Run** (§5.2 to §5.6). |
| CTW for any alphabet; sources of variable order, Chomsky tasks, programs of a universal machine; Transformer training | [google-deepmind/neural_networks_solomonoff_induction](https://github.com/google-deepmind/neural_networks_solomonoff_induction) | Python (NumPy, JAX), Apache 2.0 | `models/ctw.py` gives the conditional distribution of every symbol at every step. No trained weights are distributed. | The CTW: **run** (§5.2, §5.3, §5.6). |
| State merging (RPNI) for Moore machines | [AALpy](https://github.com/DES-Lab/AALpy) (PyPI); also LearnLib (Maven Central) | Python, MIT | Batch learning from labelled words. | **Run** (§5.4). |
| Berlekamp-Massey | [galois](https://github.com/mhostetter/galois) (PyPI) | Python, MIT | `berlekamp_massey(sequence)` | **Run** (§5.4). |
| TimesFM, Chronos | [google-research/timesfm](https://github.com/google-research/timesfm), [amazon-science/chronos-forecasting](https://github.com/amazon-science/chronos-forecasting), weights on Hugging Face | Python, Apache 2.0 | A context of numbers in, quantiles of the next values out. | **Run** zero-shot (§5.7). |
| gzip, bzip2, xz | The system's packages | C | Programs. | **Run** (§4). |
| CPT, CPT+, dependency graph, AKOM, TDAG, LZ78 | [tedgueniche/IPredict](https://github.com/tedgueniche/IPredict), with its datasets; CPT+ also as [`cpt` on PyPI](https://pypi.org/project/cpt/) | Java, MIT | Trains on a set of sequences, predicts the continuation of another. | Fetched, not run (§6). |
| Online LSTM and context-mixing compressors | [lstm-compress](https://github.com/byronknoll/lstm-compress), [cmix](https://github.com/byronknoll/cmix) | C++, GPL 3 | File compressors: they give a size, not the guesses. | Located, not run (§6). |

Compressors only return a size. They can be compared with a predictor in
bits, through the code that the predictor induces (§4), but not in mistakes.

## 4. Results on external data

Everything here is produced by `bench/` (see its [README](bench/README.md)):
every predictor starts from nothing, guesses each symbol before seeing it,
and is charged for each wrong guess.

Three kinds of numbers appear.

* **Error rates** of LZP and LZM (and of TP, P³ and the vote where the data
  is symbolic), in percent of the symbols.
* **Yardsticks**, written for the harness in a few lines each: the *most
  frequent* symbol so far, and *back-off*: the symbol that most often
  followed the longest suffix of the past, of length at most `k`, that
  occurred before — the core of every context model, without the smoothing
  that makes PPM and CTW what they are. Its best `k` is chosen in hindsight,
  which favours it.
* **Codes.** A predictor compresses: store, for each symbol, whether the
  guess was right and, if not, which other symbol came. The size of that
  file (with an adaptive code for the right/wrong bit) is the *induced code*,
  in bits per symbol, comparable with what a compressor outputs.

### 4.1 The Calgary corpus

The fourteen files of the standard corpus, byte by byte. `z` is the number
of LZ77 phrases; error rates in percent; codes and compressors in bits per
byte; the last two columns are the time per byte.

| file | bytes | symbols | z | LZP | LZM | most frequent | back-off (order) | LZP code | back-off code | gzip -9 | bzip2 -9 | xz -9e | LZP µs/byte | LZM µs/byte |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| bib | 111261 | 81 | 15343 | 36.34 | 38.44 | 87.65 | 33.40 (6) | 3.24 | 3.03 | 2.51 | 1.97 | 2.20 | 37.7 | 2.1 |
| book1 | 768771 | 82 | 110043 | 50.37 | 54.19 | 83.67 | 45.62 (5) | 4.19 | 3.89 | 3.25 | 2.42 | 2.72 | 54.2 | 3.6 |
| book2 | 610856 | 96 | 75430 | 41.57 | 44.63 | 85.94 | 37.19 (6) | 3.71 | 3.40 | 2.70 | 2.06 | 2.22 | 57.1 | 3.0 |
| geo | 102400 | 256 | 38246 | 64.68 | 67.80 | 72.05 | 64.54 (6) | 6.11 | 6.10 | 5.34 | 4.45 | 4.15 | 132.1 | 2.6 |
| news | 377109 | 98 | 56462 | 43.20 | 46.37 | 85.61 | 40.35 (6) | 3.84 | 3.64 | 3.06 | 2.52 | 2.52 | 57.8 | 3.0 |
| obj1 | 21504 | 256 | 7032 | 47.55 | 50.10 | 74.19 | 46.43 (6) | 4.80 | 4.71 | 3.84 | 4.01 | 3.52 | 86.8 | 1.5 |
| obj2 | 246814 | 256 | 41582 | 36.99 | 38.89 | 85.59 | 36.52 (6) | 3.91 | 3.87 | 2.63 | 2.48 | 1.99 | 136.1 | 2.3 |
| paper1 | 53161 | 95 | 9261 | 43.68 | 47.19 | 86.28 | 40.27 (6) | 3.85 | 3.61 | 2.79 | 2.49 | 2.60 | 39.3 | 2.2 |
| paper2 | 82199 | 91 | 13805 | 46.66 | 50.81 | 85.27 | 42.93 (6) | 4.03 | 3.77 | 2.89 | 2.44 | 2.65 | 39.9 | 2.2 |
| pic | 513216 | 159 | 25418 | 10.96 | 11.31 | 12.88 | 11.36 (2) | 1.30 | 1.34 | 0.82 | 0.78 | 0.62 | 57.2 | 1.4 |
| progc | 39611 | 92 | 7144 | 41.32 | 44.20 | 82.52 | 38.62 (6) | 3.67 | 3.48 | 2.68 | 2.53 | 2.54 | 37.5 | 1.7 |
| progl | 71646 | 87 | 7993 | 30.45 | 31.91 | 82.92 | 30.13 (6) | 2.84 | 2.82 | 1.80 | 1.74 | 1.67 | 33.3 | 1.7 |
| progp | 49379 | 89 | 5751 | 26.79 | 28.31 | 76.78 | 27.58 (6) | 2.57 | 2.63 | 1.81 | 1.74 | 1.68 | 35.3 | 1.6 |
| trans | 93695 | 99 | 9089 | 23.26 | 24.56 | 89.44 | 23.52 (6) | 2.32 | 2.34 | 1.61 | 1.53 | 1.43 | 40.4 | 1.6 |
| **all 14 files** | 3141622 | | | 38.30 | 40.91 | 72.75 | 35.68 | 3.47 | 3.29 | 2.59 | 2.11 | 2.15 | | |

Compressed size of all files in bytes: gzip -9 1017547, bzip2 -9 828347, xz -9e 843828; the code induced by LZP: 1360894, by the back-off yardstick: 1291193.

* **Far outside its class, LZP stays close to a context model.** It is
  wrong on 38.3% of the bytes; the back-off yardstick, with the order that
  suits each file best, on 35.7%; guessing the most frequent byte, on 72.8%.
  LZP is ahead of the yardstick on three files (`pic`, `progp`, `trans`) and
  at most 4.8 points behind on the others. LZM pays 2.6 points more than
  LZP for its faster prediction.
* **The theorem is silent here, as it should be.** These files have one
  LZ77 phrase per 3 to 20 bytes, so the bound `z (log₂ n + 1)` is between
  `0.99 n` (for `pic`) and `6.6 n` (for `geo`): it allows a mistake on every
  byte. What LZP does in fact is 1.5 to 3.5 mistakes per phrase.
* **As a compressor, a predictor that only guesses is crude**: every wrong
  guess costs the 6 to 8 bits of naming the right byte. LZP's code takes
  3.47 bits per byte, against 2.59 for gzip and 2.11 for bzip2. Published
  figures for the strongest context models are lower still: 675 485 bytes
  (1.72 bits per byte) for `ppmonstr J` on the same fourteen files, per the
  [Wikipedia table](https://en.wikipedia.org/wiki/Calgary_corpus), and an
  average log-loss of 3.02 bits per character for decomposed CTW in the
  train-then-test protocol of Begleiter, El-Yaniv and Yona.
* **The setup reproduces the published totals**: 828 347 bytes for
  `bzip2 -9`, exactly the figure of the Wikipedia table, and 1 017 547 for
  `gzip -9`, which is its 1 017 624 minus the 77 bytes of the file names
  that `-n` leaves out.
* **Time.** LZM takes 1.4 to 3.6 µs per byte. LZP takes 33 to 136 µs,
  because its prediction asks for the votes of every symbol of the
  alphabet in turn (Avnery's Algorithm 1 is linear in the alphabet size).

### 4.2 The large Canterbury corpus

The genome of *E. coli*, the King James Bible and the CIA World Factbook.

| file | bytes | symbols | z | LZP | LZM | most frequent | back-off (order) | LZP code | back-off code | gzip -9 | bzip2 -9 | xz -9e | LZP µs/byte | LZM µs/byte |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| E.coli | 4638690 | 4 | 432791 | 66.75 | 67.98 | 74.58 | 65.95 (6) | 1.98 | 1.97 | 2.24 | 2.16 | 2.05 | 12.6 | 7.1 |
| bible.txt | 4047392 | 63 | 337558 | 33.91 | 36.04 | 81.07 | 31.67 (6) | 2.94 | 2.79 | 2.33 | 1.67 | 1.75 | 58.8 | 4.4 |
| world192.txt | 2408281 | 93 | 193210 | 28.55 | 30.32 | 82.20 | 27.50 (6) | 2.73 | 2.64 | 2.38 | 1.63 | 1.60 | 64.0 | 3.4 |
| **all 3 files** | 11094363 | | | 46.48 | 48.15 | 78.60 | 45.10 | 2.49 | 2.41 | 2.30 | 1.86 | 1.84 | | |

Compressed size of all files in bytes: gzip -9 3191337, bzip2 -9 2585979, xz -9e 2554372; the code induced by LZP: 3454855, by the back-off yardstick: 3347694.

* **The same picture at four megabytes.** On the Bible and the Factbook LZP
  is one to two points behind the back-off yardstick of order 6 (33.9%
  against 31.7%, 28.6% against 27.5%), with 3.6 to 4.1 mistakes per LZ77
  phrase.
* **DNA is the control**: with four letters, guessing at random is wrong on
  75% of them, and nobody does much better (66 to 68%). The codes induced by
  the predictors, 1.98 bits per base, are shorter than the output of the
  three compressors, none of which gets below 2 bits.

### 4.3 Versioned documents

Two collections built from the Git history of GNU coreutils, in the way the
real collections of the Pizza&Chili corpus are built: the 70 releases of
`src/ls.c` and of the `NEWS` file from version 5.0 to 9.12, oldest first.
Small enough (10 MB) for LZP, which keeps every vote, to be run next to LZM.

| file | bytes | symbols | z | LZP | LZM | most frequent | back-off (order) | LZP code | back-off code | gzip -9 | bzip2 -9 | xz -9e | LZP µs/byte | LZM µs/byte |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| coreutils-ls-c-all-releases | 10110299 | 96 | 31838 | 0.96 | 1.01 | 74.09 | 15.42 (6) | 0.14 | 1.63 | 2.15 | 0.51 | 0.06 | 51.5 | 2.1 |
| coreutils-NEWS-all-releases | 10361839 | 100 | 37301 | 1.10 | 1.16 | 82.67 | 18.37 (6) | 0.16 | 1.91 | 2.66 | 0.76 | 0.06 | 52.2 | 2.2 |
| **all 2 files** | 20472138 | | | 1.03 | 1.08 | 78.43 | 16.91 | 0.15 | 1.77 | 2.41 | 0.63 | 0.06 | | |

Compressed size of all files in bytes: gzip -9 6169662, bzip2 -9 1621189, xz -9e 157432; the code induced by LZP: 386022, by the back-off yardstick: 4532607.

* **This is the regime of the theorem, on real data.** The files have one
  LZ77 phrase per 300 bytes. LZP is wrong on 1.03% of the bytes and LZM on
  1.08%; the back-off yardstick at its best order, on 16.9% — sixteen times
  as often. Context statistics see the last six bytes; the Lempel-Ziv
  predictors see that the whole file has been there before.
* **The bound means something here**: `z (log₂ n + 1)` is 7.6% and 8.7% of
  the length of the two files, and LZP makes 13% of the mistakes it allows —
  about 3 per phrase, as on the Calgary corpus.
* **As a compressor**, LZP's guesses take 0.15 bits per byte: 386 kB for
  20.5 MB. That is 4 times smaller than bzip2, which works on blocks of
  900 kB, and 16 times smaller than gzip, whose window is 32 kB; but 2.5
  times larger than xz, whose LZ77 window covers the whole file. A
  compressor that copies a phrase pays for it once; a predictor that must
  guess every byte pays about three mistakes per phrase.
* **Time**: 2.1 µs per byte for LZM, 52 µs for LZP, which is linear in the
  size of the alphabet.

### 4.4 The Pizza&Chili repetitive corpus

The test bed of stringology for repetitive data, byte by byte, with LZM
(LZP's lighter variant, a few microseconds per byte) run over each file in
one pass. `z` is the number of LZ77 phrases and the bound is that of the
theorem, `z (log₂ n + 1)`. The codes and compressors are in bits per byte;
the starred columns are the ratios published on the corpus's site for p7zip,
PPMd and the grammar compressor Re-Pair, converted to the same unit.

| file | what | MB | `z` | bound, % of `n` | LZM mistakes | LZM, % | LZM code | gzip -9 | bzip2 -9 | xz -9e | p7zip* | ppmdi* | Re-Pair* | BWT runs | state | µs/byte |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| world_leaders | CIA World Leaders, 2003-2009 | 47 | 175740 | 9.91 | 694417 | 1.478 | 0.207 | 1.412 | 0.555 | 0.089 | 0.103 | 0.285 | 0.142 | 583395 | 64.9 MiB | 3.6 |
| einstein.de.txt | all versions of a Wikipedia article (de) | 93 | 34572 | 1.02 | 108181 | 0.117 | 0.021 | 2.484 | 0.346 | 0.008 | 0.0088 | 0.108 | 0.013 | 99832 | 10.3 MiB | 2.6 |
| einstein.en.txt | all versions of a Wikipedia article (en) | 468 | 89467 | 0.57 | 321326 | 0.069 | 0.013 | 2.800 | 0.413 | 0.0055 | 0.0056 | 0.129 | 0.0080 | 286696 | 32.2 MiB | 7.1 |
| influenza | 78 041 sequences of H. influenzae | 155 | 769286 | 14.02 | 5853868 | 3.781 | 0.376 | 0.550 | 0.527 | 0.083 | 0.108 | 0.302 | 0.265 | 3018823 | 317.7 MiB | 6.5 |
| Escherichia_Coli | 23 genomes of E. coli | 113 | 2078512 | 51.18 | 17046959 | 15.127 | 1.189 | 2.239 | 2.158 | 0.368 | 0.378 | 2.074 | 0.770 | 15045276 | 1481.8 MiB | 10.9 |
| coreutils | 9 versions of GNU coreutils 5.x | 205 | 1446468 | 20.16 | 6333599 | 3.085 | 0.442 | 1.945 | 1.282 | 0.145 | 0.155 | 1.021 | 0.204 | 4732793 | 525.1 MiB | 9.5 |
| fib41 | Fibonacci word | 268 | 41 | 0.00044 | 366 | 0.00014 | 0.000029 | 0.035 | 0.00044 | 0.0047 | 0.014 | 0.150 | 0.0000016 | 41 | 0.0 MiB | 0.6 |
| tm29 | Thue-Morse word | 268 | 56 | 0.00060 | 483 | 0.00018 | 0.000037 | 0.042 | 0.00098 | 0.013 | 0.029 | 0.175 | 0.0000032 | 81 | 0.0 MiB | 0.7 |
| rs.13 | run-rich string | 217 | 52 | 0.00069 | 233 | 0.00011 | 0.000023 | 0.041 | 0.00096 | 0.0047 | 0.014 | 0.170 | 0.0000072 | 75 | 0.0 MiB | 0.7 |
| dblp.xml.00001.1 | 1 MiB of XML, 100 copies, 0.001% mutated | 105 | 59573 | 1.57 | 206265 | 0.197 | 0.033 | 1.401 | 0.878 | 0.012 | 0.012 | 0.280 | 0.015 | 172194 | 18.2 MiB | 3.7 |
| dblp.xml.0001.1 | the same, 0.01% mutated | 105 | 78167 | 2.06 | 278948 | 0.266 | 0.044 | 1.403 | 0.882 | 0.014 | 0.014 | 0.288 | 0.037 | 240375 | 23.8 MiB | 3.5 |
| dna.001.1 | 1 MiB of DNA, 100 copies, 0.1% mutated | 105 | 308355 | 8.13 | 2211301 | 2.109 | 0.190 | 2.173 | 2.089 | 0.041 | 0.041 | 0.960 | 0.200 | 1717161 | 173.5 MiB | 6.9 |
| english.001.2 | 1 MiB of English, 100 successive versions, 0.1% mutated each | 105 | 335815 | 8.85 | 1491186 | 1.422 | 0.203 | 3.403 | 2.986 | 0.044 | 0.044 | 2.480 | 0.200 | 1436695 | 153.6 MiB | 6.4 |
| proteins.001.1 | 1 MiB of proteins, 100 copies, 0.1% mutated | 105 | 355268 | 9.37 | 1485626 | 1.417 | 0.169 | 3.080 | 3.247 | 0.047 | 0.047 | 2.560 | 0.216 | 1278263 | 137.1 MiB | 6.3 |
| sources.001.2 | 1 MiB of source code, 100 successive versions, 0.1% mutated each | 105 | 294994 | 7.78 | 1194873 | 1.140 | 0.165 | 2.748 | 2.641 | 0.035 | 0.035 | 2.080 | 0.200 | 1211103 | 133.1 MiB | 4.8 |

* **The artificial texts are the theorem at full size.** On a quarter of a
  billion symbols each, LZM makes 366 mistakes on the Fibonacci word, 483 on
  the Thue-Morse word and 233 on the run-rich string. These texts have 41,
  56 and 52 phrases: that is at most nine mistakes per phrase, where the
  theorem allows `log₂ n + 1 = 29`. The state is a few kilobytes.
* **On real collections the error rate follows `z / n`.** LZM is wrong once
  in 1 450 bytes on the 468 MB of versions of the English Wikipedia article
  (0.07%), once in 850 on the German one, on 1.5% of the bytes of the World
  Leaders files, 3.1% of the coreutils sources, 3.8% of the influenza
  sequences, and 15% of the genomes of *E. coli*, which have much less in
  common than the versions of a text. Everywhere it makes three to eight
  mistakes per phrase, between a tenth and a third of what the bound
  allows.
* **As a compressor, LZM stands between PPM and the compressors that copy
  phrases.** The code induced by its guesses is 5 and 10 times shorter than
  the published output of PPMd on the two Wikipedia collections, 1.4 to 2.3
  times shorter on World Leaders, *E. coli* and coreutils, and longer only
  on influenza. xz, p7zip and the grammar compressor Re-Pair, which pay for a
  phrase once, are 1.4 to 4.5 times shorter than LZM, which pays several
  mistakes for it. On the artificial texts the extremes meet: Re-Pair's
  grammar is some 18 times shorter than LZM's code for the Fibonacci word
  (about 54 bytes against 970), and bzip2's output 15 times longer.
* **The pseudo-real texts** — a megabyte of XML, DNA, English, proteins or
  source code, a hundred times over with random mutations — cost LZM 0.2%
  to 2.1% of mistakes. Its code is 5 to 15 times shorter than PPMd's, which
  cannot see a megabyte back, and at a mutation rate of 0.1% it is as short
  as Re-Pair's or shorter (0.17 to 0.20 bits per byte against 0.20 to 0.22).
* **The state follows the runs of the Burrows-Wheeler transform**, at about
  110 bytes per run: 10 MiB for the German article, 32 MiB for the English
  one, 1.5 GiB for *E. coli*.
* **The set-up agrees with the corpus's own tables** where they overlap:
  gzip and bzip2 give 2.48 and 0.35 bits per byte on the German article
  here, 2.52 and 0.35 there; bzip2 on the Fibonacci word, 0.00044 and
  0.00046.
* The times of the real and pseudo-real collections were measured on a
  loaded machine; the artificial texts ran alone, at 0.6 to 0.7 µs per
  symbol. The other files of the corpus (the Linux kernels, the yeast
  genomes, the smaller genome collections, the remaining pseudo-real texts)
  were left out for lack of time, not for any difficulty.

### 4.5 The OEIS

Every entry of the encyclopedia that lists at least 64 terms taking between
2 and 10 distinct values: about a hundred terms each, predicted from the
first one. This is a hard setting for predictors whose guarantees are
logarithmic in the length: there is no length to speak of.

401564 entries read; 39559 of them list at least 64 terms taking between 2 and 10 distinct values (32 more are constant). Mean error rate over the sequences, in percent; in brackets, the share of the sequences whose last listed term is guessed right.

| predictor | 2 values (3821 sequences, 101 terms each) | 3 or 4 values (6859 sequences, 94 terms each) | 5 to 10 values (28879 sequences, 97 terms each) |
|---|--:|--:|--:|
| LZP | 24.7 (75.2) | 28.3 (73.7) | 68.4 (32.9) |
| LZM | 24.6 (75.0) | 29.1 (73.5) | 69.1 (32.3) |
| TP(2) | 32.5 (68.3) | 40.5 (61.3) | 74.6 (27.2) |
| P³({2,3}) | 33.2 (67.5) | 39.9 (63.6) | 74.9 (26.8) |
| vote(LZP, P³) | 24.9 (75.6) | 28.9 (73.4) | 68.4 (33.2) |
| most frequent | 35.3 (60.4) | 44.7 (51.4) | 76.4 (22.5) |
| last symbol | 44.8 (49.7) | 55.8 (43.8) | 79.8 (19.5) |
| back-off, order 1 | 29.8 (65.5) | 35.9 (61.5) | 71.4 (28.5) |
| back-off, order 2 | 27.6 (67.7) | 30.6 (68.0) | 68.9 (31.7) |
| back-off, order 3 | 26.1 (70.8) | 29.3 (70.5) | 68.4 (32.4) |
| back-off, order 4 | 25.4 (72.3) | 28.4 (72.5) | 68.1 (32.9) |
| back-off, order 8 | 24.3 (75.4) | 28.0 (73.9) | 68.1 (33.0) |

The sequences with 2 to 4 values, by what their name says they are: mean error rate in percent, and in brackets the share of the sequences on which no other predictor of the table makes fewer mistakes.

| kind | sequences | LZP | P³({2,3}) | vote(LZP, P³) | most frequent | back-off, order 1 | back-off, order 3 | back-off, order 8 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| characteristic function, by its name | 263 | 23.3 (14) | 28.8 (5) | 23.6 (10) | 26.0 (36) | 25.0 (29) | 24.4 (14) | 23.2 (21) |
| coefficients of a series ("expansion of") | 574 | 30.8 (20) | 37.0 (7) | 30.9 (10) | 40.2 (35) | 36.8 (18) | 32.5 (16) | 31.8 (21) |
| digits or partial quotients of a constant (keywords cons, cofr) | 631 | 14.6 (37) | 26.3 (7) | 15.4 (17) | 49.0 (4) | 28.5 (27) | 15.3 (63) | 14.0 (74) |
| morphic or automatic, by its name | 678 | 23.0 (22) | 46.5 (0) | 23.9 (15) | 48.7 (4) | 38.1 (4) | 26.9 (9) | 21.1 (46) |
| other | 6459 | 27.7 (19) | 37.6 (7) | 28.2 (13) | 38.9 (24) | 32.7 (20) | 28.8 (17) | 27.5 (26) |
| periodic, by its name | 407 | 9.4 (61) | 24.3 (1) | 10.1 (41) | 57.6 (3) | 39.8 (25) | 13.8 (49) | 9.6 (59) |
| reduction modulo m, by its name | 501 | 31.0 (23) | 42.5 (4) | 31.7 (13) | 50.7 (18) | 40.4 (21) | 32.8 (20) | 30.8 (32) |
| triangle read by rows (keywords tabl, tabf) | 1167 | 35.9 (8) | 42.5 (4) | 35.7 (6) | 41.1 (25) | 35.1 (22) | 33.7 (13) | 35.1 (18) |

* **At a hundred terms, LZP is as good as a long context model, and no
  better.** On the 3 821 binary sequences it is wrong on 24.7% of the terms;
  the back-off yardstick goes from 29.8% at order 1 to 24.3% at order 8;
  guessing the most frequent value gives 35.3%. It is the same with 3 or 4
  values (28.3% against 28.0%). Sequence by sequence, over the 10 680 with
  at most 4 values, LZP makes fewer mistakes than the order-8 yardstick on
  34% of them and more on 42%; each of the two is wrong on at most a tenth
  of the terms for 22% of the sequences.
* **TP and P³ are behind** — 32 to 33% on the binary sequences, worse than
  the yardstick of order 1, and near chance on the sequences that are
  morphic or automatic by name. Their guarantees are a constant number of
  mistakes per digit of the length, and the constant is in the tens (P³
  makes 46 mistakes in the first thousand symbols of Thue-Morse): a hundred
  terms are spent before they have learned anything. The long term lists
  are the right test for them: see §5.6.
* **The vote loses little by listening to P³**: 24.9% against LZP's 24.7%.
  Over all 39 559 sequences it never exceeds its bound `2 min + 1`, and it
  is within 2 mistakes of its better expert on 81% of them.
* **With 5 to 10 values**, where more than half of the sequences are
  digits of constants, every predictor is wrong two times out of three.
* **The last term** — the task of the Kaggle competition, on these
  sequences: LZP, the vote and the order-8 yardstick guess it for 75% of the
  binary sequences, 74% of those with 3 or 4 values, and a third of the
  rest.

### 4.6 The crate's sequences against the compressors

The sequences of the first table of [CLAIMS.md](CLAIMS.md), 65 536 symbols
each (4 096 random bits). Mistakes for LZP, P³, their vote and the back-off
yardstick (best order up to 16); then sizes in bytes: the codes induced by
the vote and by the yardstick, and the compressors, which are given one
ASCII digit per symbol.

| sequence | n | z | LZP | P³({2,3}) | vote | back-off (order) | vote code | back-off code | gzip -9 | bzip2 -9 | xz -9e |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 65536 | 7 | 8 | 86 | 9 | 8 (3) | 19 | 17 | 135 | 54 | 148 |
| Fibonacci | 65536 | 23 | 113 | 1688 | 113 | 2266 (12) | 152 | 1778 | 356 | 56 | 196 |
| Thue-Morse | 65536 | 32 | 149 | 70 | 72 | 4021 (13) | 103 | 2728 | 435 | 74 | 360 |
| Rudin-Shapiro | 65536 | 54 | 255 | 164 | 167 | 4105 (9) | 212 | 2769 | 517 | 170 | 388 |
| Cantor | 65536 | 21 | 21 | 41 | 23 | 266 (10) | 39 | 314 | 205 | 98 | 224 |
| digit sum base 6, mod 2 | 65536 | 19 | 50 | 50 | 51 | 1572 (12) | 77 | 1339 | 392 | 104 | 200 |
| Example D.1, v_8 | 65536 | 484 | 2079 | 348 | 348 | 2466 (16) | 393 | 1897 | 1193 | 1019 | 528 |
| Example D.1, u_8 | 65536 | 17 | 25 | 230 | 25 | 1300 (13) | 42 | 1153 | 329 | 104 | 188 |
| random automaton, base 2, 8 states | 65536 | 214 | 888 | 291 | 297 | 1656 (16) | 344 | 1395 | 839 | 694 | 632 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 65536 | 329 | 1464 | 239 | 245 | 2757 (16) | 293 | 2064 | 1227 | 1040 | 912 |
| mixed radix, irregular 2s and 3s, width 6 | 65536 | 340 | 1493 | 242 | 243 | 3069 (16) | 291 | 2236 | 1238 | 1061 | 916 |
| random bits | 4096 | 385 | 2008 | 2082 | 2013 | 1993 (14) | 513 | 513 | 738 | 733 | 780 |

* **Context statistics do not learn these sequences.** With its best order
  up to 16, chosen in hindsight, the back-off yardstick makes 5.6 to 56
  times the mistakes of the vote on the ten structured sequences that are
  not periodic: 4 021 against 72 on Thue-Morse, 2 266 against 113 on the
  Fibonacci word, 3 069 against 243 on the irregular mixed-radix sequence.
  Its error rate does not go to zero: 6.1% on Thue-Morse at this length,
  where the vote is at 0.11%. The real context models, with long
  contexts and proper smoothing, do better than this yardstick and still
  lose to the vote: §5.2.
* **As compressors, the predictors hold their own ground.** The vote's code
  is smaller than the output of every compressor on eight of the eleven
  structured sequences, by a factor 1.3 to 3.2. bzip2 wins on the three
  sequences whose Burrows-Wheeler transform is simplest: the Fibonacci word
  (56 bytes against 152), Thue-Morse (74 against 103) and Rudin-Shapiro
  (170 against 212).
* **Nothing compresses the random bits**: 513 bytes for 4 096 bits is one
  bit per symbol, and every predictor is wrong half of the time.

## 5. Head to head

The same sequences, given to the earlier approaches in the implementations
of §3. Unless said otherwise the columns of this crate's predictors are
*wrong guesses*; a number in brackets is the parameter that was best for
that sequence.

### 5.1 Are the others run right?

Three checks were made before any comparison.

**The published protocol gives the published numbers.** The JAIR study
trains each predictor on the first half of a file of the Calgary corpus and
reports the average log-loss of the second half, in bits per character, with
parameters chosen by cross-validation on the first half. The driver's
`halves` mode does the same with one fixed parameter:

| file | PPM-C: published | here, D = 5 | DE-CTW: published | here, D = 8 | BI-CTW: published | here, D = 32 | LZ78: published | here, no parameter |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| bib | 1.91 | 1.94 | 1.80 | 1.80 | 2.15 | 2.16 | 3.25 | 3.94 |
| book1 | 2.27 | 2.33 | 2.20 | 2.15 | 2.29 | 2.32 | 3.30 | 3.94 |
| book2 | 2.38 | 2.38 | 2.36 | 2.23 | 2.50 | 2.49 | 3.40 | 4.04 |
| geo | 4.62 | 4.68 | 4.47 | 4.46 | 4.93 | 5.13 | 4.48 | 5.41 |
| news | 2.82 | 2.82 | 2.81 | 2.69 | 3.04 | 3.03 | 3.72 | 4.44 |
| obj1 | 6.75 | 6.74 | 6.82 | 6.82 | 7.00 | 7.06 | 5.94 | 7.35 |
| obj2 | 3.45 | 3.46 | 3.56 | 3.47 | 3.92 | 3.94 | 3.99 | 4.77 |
| paper1 | 3.08 | 3.08 | 2.95 | 2.95 | 3.48 | 3.50 | 4.08 | 4.98 |
| paper2 | 2.53 | 2.53 | 2.49 | 2.49 | 2.75 | 2.71 | 3.63 | 4.40 |
| paper3 | 2.75 | 2.75 | 2.59 | 2.59 | 2.96 | 2.90 | 3.82 | 4.67 |
| paper4 | 3.36 | 3.34 | 3.63 | 3.63 | 3.87 | 3.78 | 4.13 | 5.15 |
| paper5 | 3.92 | 3.93 | 4.50 | 4.50 | 4.57 | 4.59 | 4.51 | 5.63 |
| paper6 | 3.31 | 3.31 | 3.21 | 3.21 | 3.90 | 3.82 | 4.22 | 5.17 |
| pic | 0.73 | 0.73 | 0.71 | 0.73 | 0.75 | 0.67 | 0.78 | 0.94 |
| progc | 2.94 | 2.95 | 2.85 | 2.85 | 3.28 | 3.28 | 3.95 | 4.83 |
| progl | 2.99 | 2.98 | 2.85 | 2.85 | 3.20 | 3.16 | 3.70 | 4.52 |
| progp | 2.52 | 2.45 | 2.53 | 2.53 | 2.88 | 2.76 | 3.24 | 3.97 |
| trans | 2.29 | 2.36 | 2.08 | 2.08 | 2.65 | 2.66 | 3.56 | 4.32 |
| **mean** | 3.03 | 3.04 | 3.02 | 3.00 | 3.34 | 3.33 | 3.76 | 4.58 |

Three of the four agree with the paper: with one parameter for all files,
the means are 3.04 against 3.03 for PPM-C, 3.00 against 3.02 for DE-CTW and
3.33 against 3.34 for BI-CTW, and most files agree to the second decimal;
what remains is the study's choice of a parameter per file. LZ78, which has
no parameter, comes out a fifth worse than published on every file. The
reason was not found (the package carries changes dated after the study);
LZ78 is therefore represented below mainly by the newer implementation of
Sagan and Weissman.

**Online use gives the guesses of the documented use.** The package is
built to be trained once and then asked. The comparisons need it online, and
there are two ways: train a new model on the whole past before every guess
(exact, quadratic), or keep one model and teach it each symbol. The second
is not offered by the package, whose models move when they are asked; the
driver does it for PPM-C and binary CTW by putting the model back in place,
and `bench/drivers/check.sh` verifies that the guesses of the two ways are
identical: 16 sequences (fifteen of 1 024 symbols over two or three letters,
and 1 500 bytes of text), five configurations, no difference.

**Nobody predicts random bits.** Every table has a row of 4 096 random bits,
on which every predictor of every origin is wrong half of the time; a
driver that leaked the symbol it is asked to guess would show there.

### 5.2 The crate's sequences, 65 536 symbols

The predictors that learn one symbol at a time, run over the whole
sequences: PPM-C with orders 1 to 64, binary CTW (VMM) with depths 8 to 256,
DeepMind's CTW with depths 8 to 64, and the LZ78 assignment, plain and with
its "backshift" way of asking.

Wrong guesses.

| sequence | n | LZP | P³({2,3}) | vote | back-off (order ≤ 16) | PPM-C | BI-CTW | CTW (DeepMind) | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 65536 | 8 | 86 | 9 | 8 (3) | 8 (5) | 15 (8) | 9 (8) | 1699 | 589 |
| Fibonacci | 65536 | 113 | 1688 | 113 | 2266 (12) | 567 (64) | 247 (256) | 571 (64) | 4084 | 3115 |
| Thue-Morse | 65536 | 149 | 70 | 72 | 4021 (13) | 907 (64) | 617 (256) | 1062 (64) | 8128 | 6500 |
| Rudin-Shapiro | 65536 | 255 | 164 | 167 | 4105 (9) | 1053 (48) | 626 (256) | 1109 (64) | 11290 | 9866 |
| Cantor | 65536 | 21 | 41 | 23 | 266 (10) | 186 (32) | 115 (128) | 158 (32) | 1021 | 450 |
| digit sum base 6, mod 2 | 65536 | 50 | 50 | 51 | 1572 (12) | 544 (48) | 255 (256) | 676 (64) | 5461 | 3985 |
| Example D.1, v_8 | 65536 | 2079 | 348 | 348 | 2466 (16) | 1532 (64) | 1885 (32) | 1875 (32) | 10315 | 8142 |
| Example D.1, u_8 | 65536 | 25 | 230 | 25 | 1300 (13) | 936 (48) | 228 (256) | 880 (64) | 3180 | 1818 |
| random automaton, base 2, 8 states | 65536 | 888 | 291 | 297 | 1656 (16) | 1346 (64) | 1350 (64) | 1359 (64) | 6673 | 5734 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 65536 | 1464 | 239 | 245 | 2757 (16) | 1788 (48) | 2196 (128) | 2207 (64) | 12105 | 11058 |
| mixed radix, irregular 2s and 3s, width 6 | 65536 | 1493 | 242 | 243 | 3069 (16) | 1637 (48) | 2249 (128) | 2254 (64) | 10769 | 9284 |
| random bits | 4096 | 2008 | 2082 | 2013 | 1993 (14) | 1993 (15) | 1996 (8) | 2082 (8) | 2004 | 2002 |

The length of the code that the guesses induce, in bytes; after the stroke, the log-loss that the program reports for its probabilities.

| sequence | LZP | P³({2,3}) | vote | back-off (order ≤ 16) | PPM-C | BI-CTW | CTW (DeepMind) | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 17 | 131 | 19 | 17 | 17 / 40 | 29 / 92 | 19 / 14 | 1635 / 1123 | 681 / 782 |
| Fibonacci | 152 | 1416 | 152 | 1778 | 589 / 209 | 295 / 118 | 593 / 183 | 2759 / 1685 | 2261 / 1376 |
| Thue-Morse | 192 | 101 | 103 | 2728 | 864 / 244 | 632 / 165 | 981 / 207 | 4432 / 2603 | 3822 / 2224 |
| Rudin-Shapiro | 303 | 208 | 212 | 2769 | 974 / 389 | 639 / 229 | 1016 / 321 | 5432 / 3619 | 5009 / 3329 |
| Cantor | 36 | 64 | 39 | 314 | 232 / 182 | 154 / 143 | 202 / 132 | 951 / 562 | 487 / 478 |
| digit sum base 6, mod 2 | 75 | 75 | 77 | 1339 | 569 / 324 | 303 / 174 | 681 / 240 | 3392 / 2257 | 2710 / 1965 |
| Example D.1, v_8 | 1664 | 393 | 393 | 1897 | 1312 / 1655 | 1543 / 1148 | 1537 / 1144 | 5147 / 3994 | 4437 / 3671 |
| Example D.1, u_8 | 42 | 278 | 42 | 1153 | 886 / 957 | 275 / 237 | 843 / 620 | 2296 / 1698 | 1500 / 1438 |
| random automaton, base 2, 8 states | 850 | 338 | 344 | 1395 | 1185 / 1117 | 1188 / 775 | 1194 / 774 | 3891 / 2552 | 3508 / 2427 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 1266 | 287 | 293 | 2064 | 1481 / 1501 | 1736 / 1170 | 1743 / 1170 | 5656 / 4350 | 5366 / 4266 |
| mixed radix, irregular 2s and 3s, width 6 | 1286 | 290 | 291 | 2236 | 1382 / 1488 | 1768 / 1219 | 1771 / 1220 | 5282 / 4005 | 4823 / 3840 |
| random bits | 513 | 513 | 513 | 513 | 513 / 875 | 513 / 515 | 513 / 513 | 513 / 540 | 513 / 549 |

The same runs at fixed parameters: wrong guesses of PPM-C at orders 5, 19
and 64, and of the binary CTW at depths 16, 64 and 256.

| sequence | n | LZP | vote | PPM-C, order 5 | order 19 | order 64 | BI-CTW, depth 16 | depth 64 | depth 256 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 65536 | 8 | 9 | 8 | 18 | 48 | 15 | 15 | 15 |
| Fibonacci | 65536 | 113 | 113 | 5914 | 2270 | 567 | 2585 | 614 | 247 |
| Thue-Morse | 65536 | 149 | 72 | 11340 | 3071 | 907 | 3028 | 1029 | 617 |
| Rudin-Shapiro | 65536 | 255 | 167 | 16754 | 2090 | 1069 | 4179 | 1126 | 626 |
| Cantor | 65536 | 21 | 23 | 579 | 329 | 245 | 272 | 199 | 115 |
| digit sum base 6, mod 2 | 65536 | 50 | 51 | 9370 | 1574 | 593 | 1581 | 594 | 255 |
| Example D.1, v_8 | 65536 | 2079 | 348 | 8634 | 2519 | 1532 | 2555 | 1925 | 1925 |
| Example D.1, u_8 | 65536 | 25 | 25 | 1571 | 1075 | 989 | 1333 | 881 | 228 |
| random automaton, base 2, 8 states | 65536 | 888 | 297 | 5694 | 1738 | 1346 | 1803 | 1350 | 1350 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 65536 | 1464 | 245 | 13244 | 2604 | 1796 | 2948 | 2200 | 2196 |
| mixed radix, irregular 2s and 3s, width 6 | 65536 | 1493 | 243 | 8815 | 2519 | 1666 | 3376 | 2252 | 2249 |
| random bits | 4096 | 2008 | 2013 | 2059 | 2000 | 2010 | 1996 | 1996 | 1996 |

* **Each with its best parameter, the others make 2.2 to 9 times the
  mistakes of the vote** on the ten structured sequences that are not
  periodic: 247 against 113 on the Fibonacci word, 617 against 72 on
  Thue-Morse, 626 against 167 on Rudin-Shapiro, 1 637 against 243 on the
  irregular mixed-radix sequence. The period of length 7 is learned by
  everybody but LZ78 within 15 mistakes.
* **That best parameter is the largest one tried, or close to it**, far from
  how these models are normally used (third table). PPM-C at its customary
  order 5 is wrong 11 340 times on Thue-Morse (17% of the symbols) where the
  vote is wrong 72 times. At order 19, the top of the grid of the JAIR
  study, it makes 6 to 43 times the mistakes of the vote. A context model of
  order `k` has to meet every context of length `k` before it can use it;
  raising `k` turns it, slowly, into a longest-match predictor, which is
  what LZP is from the start.
* **Where the structure is not in the recent past, no order helps.** On the
  sequences that P³ handles and LZP does not — `v_8`, the random automaton,
  the two mixed radices — the best of the others makes 4.4 to 7.3 times the
  mistakes of the vote, and going from depth 64 to depth 256 changes
  nothing. Their rule lives in the digits of the position.
* **The two implementations of CTW agree**: at depth 64, the binary CTW of
  the VMM package and DeepMind's make 614 and 571 mistakes on the Fibonacci
  word, 1 029 and 1 062 on Thue-Morse, 1 126 and 1 109 on Rudin-Shapiro,
  2 252 and 2 254 on the irregular mixed radix. These are CTW's numbers, not
  a driver's.
* **LZ78 learns slowly**: 1 021 to 12 105 mistakes, and 1 699 on the period
  of length 7. Its error rate is known to go down like `1 / log n`. Asking
  it with "backshift" removes between a tenth and two thirds of the
  mistakes.
* **In bits** (second table): the code induced by the vote's guesses is
  shorter than the *log-loss* of the runs shown for the other predictors —
  what an ideal coder would get from their probabilities — on all the
  structured sequences but two: the Fibonacci word (118 bytes for the
  deepest CTW against 152) and the period of length 7 (14 against 19).
* **Time.** Order is not free: over the whole suite PPM-C takes 1.6 s at
  order 5 and 57 s at order 64, the binary CTW 2 s at depth 16 and 43 s at
  depth 256, DeepMind's CTW (pure Python) 5 minutes at depth 64. The vote
  takes 8 to 15 µs per symbol where P³ fits, about a second per sequence
  ([CLAIMS.md](CLAIMS.md)).

### 5.3 The six predictors of the JAIR study, 8 192 symbols

Here every guess of the VMM predictors comes from a model trained on the
whole past, which is what DE-CTW, PST, LZ78 and LZ-MS need (PPM-C and BI-CTW
are run as in §5.2: same guesses). The two Example D.1 sequences and the
random bits have 4 096 symbols.

Wrong guesses.

| sequence | n | LZP | P³({2,3}) | vote | back-off (order ≤ 16) | PPM-C | DE-CTW | BI-CTW | PST | LZ78 | LZ-MS | CTW (DeepMind) | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 8192 | 8 | 79 | 9 | 8 (3) | 8 (5) | 9 (4) | 15 (8) | 8 (5) | 552 | 66 (4) | 9 (8) | 584 | 209 |
| Fibonacci | 8192 | 74 | 399 | 74 | 290 (12) | 101 (64) | 316 (16) | 98 (128) | 463 (10) | 921 | 480 (8) | 105 (64) | 893 | 655 |
| Thue-Morse | 8192 | 101 | 58 | 60 | 532 (13) | 168 (64) | 518 (16) | 228 (64) | 876 (10) | 1837 | 904 (6) | 227 (64) | 1708 | 1298 |
| Rudin-Shapiro | 8192 | 159 | 131 | 134 | 530 (9) | 172 (48) | 546 (16) | 234 (64) | 533 (10) | 2466 | 1226 (8) | 237 (64) | 2288 | 2031 |
| Cantor | 8192 | 17 | 31 | 19 | 74 (10) | 65 (32) | 100 (16) | 55 (32) | 74 (10) | 325 | 311 (4) | 58 (32) | 334 | 170 |
| digit sum base 6, mod 2 | 8192 | 36 | 43 | 36 | 207 (12) | 88 (48) | 210 (16) | 99 (128) | 400 (10) | 1133 | 693 (8) | 110 (64) | 1087 | 776 |
| Example D.1, v_6 | 4096 | 417 | 113 | 114 | 309 (16) | 364 (17) | 394 (16) | 412 (16) | 415 (10) | 1078 | 785 (8) | 412 (16) | 1143 | 911 |
| Example D.1, u_6 | 4096 | 19 | 117 | 19 | 212 (13) | 130 (48) | 161 (16) | 75 (64) | 215 (10) | 658 | 454 (8) | 76 (64) | 628 | 430 |
| random automaton, base 2, 8 states | 8192 | 472 | 239 | 245 | 513 (16) | 474 (32) | 633 (16) | 600 (32) | 793 (10) | 1537 | 1283 (8) | 606 (32) | 1627 | 1413 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 8192 | 646 | 174 | 180 | 710 (15) | 685 (32) | 812 (16) | 803 (32) | 1090 (10) | 2220 | 1676 (8) | 810 (32) | 2192 | 2032 |
| mixed radix, irregular 2s and 3s, width 6 | 8192 | 793 | 180 | 184 | 840 (15) | 727 (25) | 1001 (16) | 961 (32) | 1296 (10) | 2549 | 1934 (8) | 960 (32) | 2487 | 2287 |
| random bits | 4096 | 2008 | 2082 | 2013 | 1993 (14) | 1993 (15) | 1983 (8) | 1996 (8) | 2041 (10) | 2036 | 2014 (4) | 2082 (8) | 2004 | 2002 |

* **The same picture with all six, at an eighth of the length.** The vote
  makes 1.3 to 4 times fewer mistakes than the best of the others on the ten
  structured sequences that are not periodic (74 against 98 on the Fibonacci
  word, 60 against 168 on Thue-Morse, 184 against 727 on the irregular mixed
  radix). At 65 536 symbols the factors were 2.2 to 9: the gap widens with
  the length, as it should between a logarithmic number of mistakes and a
  learning curve that is not.
* **The two LZ78 agree**: the LZ78 of the VMM package and the assignment of
  Sagan and Weissman make 552 and 584 mistakes on the period, 1 837 and
  1 708 on Thue-Morse, 2 549 and 2 487 on the irregular mixed radix. Whatever
  explains the gap with the published log-loss in §5.1, the mistakes are
  LZ78's. LZ-MS, its improvement in the JAIR study, removes a quarter to a
  half of them on most sequences and stays far behind the context models.
* **DE-CTW and PST are behind PPM-C and BI-CTW only because their orders
  stop earlier**: they have to be retrained before every guess, which took
  half an hour for the suite at order 16 (DE-CTW) and at order 10 (PST), on
  a loaded machine. DE-CTW of order 32 and PST of orders 15 and 20 were
  started and given up for lack of time. At equal depth the three CTWs
  make the same number of mistakes to within a few percent: at depth 16,
  DE-CTW, BI-CTW and DeepMind's make 518, 537 and 544 on Thue-Morse, and
  1 001, 1 005 and 1 004 on the irregular mixed radix.

### 5.4 Automata learning and shift registers, 4 096 symbols

Two algorithms that look for the mechanism instead of the statistics, each
with a class of its own. RPNI is given the positions written in base 2, 3 or
6, least or most significant digit first — the best of the six for each
sequence is shown — and builds a small automaton with output from them:
exactly the object that defines an automatic sequence. Berlekamp-Massey finds
the shortest linear recurrence over the field of two (or three) elements.
Three sequences are added for it: the outputs of maximal-length shift
registers. TP gets the same kind of help as RPNI: the best base among 2, 3
and 6.

Berlekamp-Massey appears twice: in the implementation of the `galois`
library, run again before every guess, and as the online predictor that was
added to this crate after the comparison was first made (`strpred::bm`),
alone and as a third expert of the vote, with a register of at most 1 024
cells.

Wrong guesses.

| sequence | n | LZP | TP(k) | P³({2,3}) | vote | back-off (order ≤ 16) | RPNI | Berlekamp-Massey (galois) | BM of this crate | vote of LZP, P³ and BM | PPM-C | BI-CTW | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 4096 | 8 | 97 (2) | 77 | 9 | 8 (3) | 18 (2msd) | 12 | 12 | 11 | 8 (5) | 15 (8) | 149 |
| Fibonacci | 4096 | 59 | 216 (6) | 248 | 59 | 149 (12) | 659 (2lsd) | 1310 | 1310 | 62 | 68 (64) | 76 (64) | 406 |
| Thue-Morse | 4096 | 87 | 24 (2) | 54 | 56 | 285 (13) | 4 (2lsd) | 2049 | 2049 | 57 | 106 (64) | 165 (64) | 727 |
| Rudin-Shapiro | 4096 | 131 | 47 (2) | 120 | 123 | 277 (9) | 8 (2msd) | 1367 | 1367 | 122 | 107 (48) | 170 (64) | 1174 |
| Cantor | 4096 | 16 | 15 (3) | 26 | 18 | 42 (10) | 4 (3msd) | 628 | 628 | 17 | 43 (11) | 37 (32) | 113 |
| digit sum base 6, mod 2 | 4096 | 34 | 33 (6) | 39 | 34 | 110 (12) | 10 (6lsd) | 672 | 672 | 35 | 54 (48) | 75 (64) | 471 |
| Example D.1, v_6 | 4096 | 417 | 50 (2) | 113 | 114 | 309 (16) | 36 (2lsd) | 385 | 385 | 114 | 364 (17) | 412 (16) | 911 |
| Example D.1, u_6 | 4096 | 19 | 288 (2) | 117 | 19 | 212 (13) | 56 (2msd) | 2064 | 2064 | 21 | 130 (48) | 75 (64) | 430 |
| random automaton, base 2, 8 states | 4096 | 353 | 74 (2) | 219 | 225 | 352 (16) | 251 (2lsd) | 2048 | 2048 | 224 | 343 (17) | 444 (32) | 828 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 4096 | 399 | 100 (6) | 163 | 169 | 414 (15) | 1114 (6lsd) | 2075 | 2075 | 171 | 408 (19) | 499 (32) | 1158 |
| mixed radix, irregular 2s and 3s, width 6 | 4096 | 548 | 185 (6) | 162 | 163 | 551 (16) | 1579 (6lsd) | 2049 | 2049 | 166 | 557 (19) | 635 (32) | 1045 |
| random bits | 4096 | 2008 | 2047 (2) | 2082 | 2013 | 1993 (14) | 1968 (3lsd) | 2042 | 2043 | 2023 | 1993 (15) | 1996 (8) | 2002 |
| shift register of length 8, period 255 | 4096 | 168 | 2343 (6) | 2408 | 170 | 189 (8) | 1137 (2lsd) | 5 | 6 | 8 | 162 (64) | 311 (8) | 2175 |
| shift register of length 12, period 4095 | 4096 | 2468 | 2011 (2) | 2039 | 2046 | 2086 (1) | 1080 (2lsd) | 5 | 6 | 7 | 2088 (1) | 2063 (8) | 2091 |
| shift register of length 16, period 65535 | 4096 | 2089 | 2026 (6) | 2058 | 2061 | 1984 (6) | 1840 (2msd) | 5 | 6 | 7 | 2025 (9) | 1986 (8) | 2033 |

* **Told the base, RPNI learns small automata faster than anything here**:
  4 mistakes on Thue-Morse and on the Cantor sequence, 8 on Rudin-Shapiro,
  10 on the digit sum, where TP with the same hint makes 15 to 47 and the
  vote 18 to 123. It looks for the smallest machine that agrees with what it
  has seen, and for these sequences that machine has two to four states.
* **It has nothing to fall back on.** With eight states (the random
  automaton) it makes 251 mistakes, more than three times TP's 74. On the mixed-radix
  sequences, which no single base describes, it is wrong on 27% and 39% of
  the symbols, where P³ makes 163 and 162 mistakes (4%); on the Fibonacci
  word it makes 659, where LZP makes 59. Nothing bounds its mistakes, and it
  is a batch algorithm: here the machine is rebuilt 69 times per
  sequence, each time from the whole past.
* **Berlekamp-Massey is perfect on its class and blind outside it**: 5
  mistakes on each shift register, whatever the period (its bound is twice
  the length of the register), 12 on the period of length 7, which is a
  linear recurrence over three elements, and no better than a coin on most
  of the rest.
* **The predictor of this crate is the same algorithm, online.** From the
  third symbol on it makes the guesses of `galois` on all fifteen sequences,
  61 410 guesses in all, without solving anything again: it keeps the
  register and corrects it when it fails. The one mistake more on four
  sequences is the guess for the second symbol, where the shortest register
  is not unique and the two implementations choose differently.
* **Long shift registers are outside every class of the papers.** LZP learns
  the register of period 255 once it has seen the period (168 mistakes). On
  the other two, whose period is as long as the sequence or longer, only
  Berlekamp-Massey predicts anything, and LZP, wrong 60% of the time on the
  register of length 12, does *worse* than a coin: in a maximal-length
  sequence every window of 11 bits occurs once before each of the two bits,
  so what followed the longest match last time is the wrong guess this time.
  (RPNI's 26% there is not luck: such a sequence is unchanged, up to a
  shift, when every second symbol is dropped, and an automaton that reads
  the binary digits of the position can see that.)
* **For the vote, the lesson was the list of experts, and it costs almost
  nothing to follow.** Berlekamp-Massey is an online algorithm with a
  mistake bound of the papers' kind, for another measure of complexity.
  With it as a third expert the vote makes 8, 7 and 7 mistakes on the shift
  registers, where the vote of two makes 170, 2 046 and 2 061; on the eleven
  other structured sequences it makes between one mistake fewer and three
  more than the vote of two, although the new expert is wrong up to half of
  the time there. In the bound of the vote, `2.41 (m + log₂ 3)` for the
  best of the three, the third expert costs `log₂ 3` in place of 1. RPNI's
  class is the one of TP and of the HDP predictor of the first paper, which
  come with bounds.

### 5.5 Text and versioned text

The eighteen files of the Calgary corpus as used in the JAIR study, and the
first mebibyte of the two versioned documents of §4.3. PPM-C has its
customary order 5 and learns online; the back-off yardstick gets its best
order up to 6 for each file.

**The Calgary corpus.**

Wrong guesses, in percent of the length.

| sequence | n | LZP | LZM | back-off (order ≤ 6) | PPM-C, order 5 | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|
| bib | 111261 | 36.34 | 38.44 | 33.40 (6) | 34.38 | 62.60 | 51.07 |
| book1 | 768771 | 50.37 | 54.19 | 45.62 (5) | 45.96 | 66.09 | 57.58 |
| book2 | 610856 | 41.57 | 44.63 | 37.19 (6) | 38.28 | 62.86 | 53.47 |
| geo | 102400 | 64.68 | 67.80 | 64.54 (6) | 64.39 | 65.66 | 65.53 |
| news | 377109 | 43.20 | 46.37 | 40.35 (6) | 41.24 | 66.63 | 58.51 |
| obj1 | 21504 | 47.55 | 50.10 | 46.43 (6) | 46.97 | 62.52 | 56.07 |
| obj2 | 246814 | 36.99 | 38.89 | 36.52 (6) | 37.85 | 59.98 | 50.89 |
| paper1 | 53161 | 43.68 | 47.19 | 40.27 (6) | 41.05 | 70.24 | 59.72 |
| paper2 | 82199 | 46.66 | 50.81 | 42.93 (6) | 43.57 | 69.29 | 59.07 |
| paper3 | 46526 | 50.26 | 54.31 | 46.77 (5) | 47.14 | 73.42 | 63.67 |
| paper4 | 13286 | 52.60 | 57.30 | 49.85 (6) | 50.18 | 75.63 | 66.54 |
| paper5 | 11954 | 52.65 | 56.34 | 49.05 (6) | 49.88 | 75.26 | 66.28 |
| paper6 | 38105 | 44.22 | 47.92 | 40.84 (6) | 41.80 | 70.61 | 60.27 |
| pic | 513216 | 10.96 | 11.31 | 11.36 (2) | 11.33 | 11.79 | 11.72 |
| progc | 39611 | 41.32 | 44.20 | 38.62 (6) | 39.80 | 68.13 | 57.42 |
| progl | 71646 | 30.45 | 31.91 | 30.13 (6) | 31.94 | 60.79 | 50.00 |
| progp | 49379 | 26.79 | 28.31 | 27.58 (6) | 28.71 | 57.18 | 45.43 |
| trans | 93695 | 23.26 | 24.56 | 23.52 (6) | 25.30 | 59.23 | 46.05 |
| **all** | 3251493 | 38.65 | 41.31 | 36.01 | 36.70 | 56.31 | 48.76 |

The length of the code that the guesses induce, in bits per symbol; after the stroke, the log-loss that the program reports for its probabilities.

| sequence | LZP | LZM | back-off (order ≤ 6) | PPM-C, order 5 | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|
| bib | 3.850 | 4.034 | 3.589 | 3.677 / 1.946 | 5.958 / 5.265 | 5.082 / 5.193 |
| book1 | 5.026 | 5.327 | 4.642 | 4.670 / 2.325 | 6.207 / 4.902 | 5.586 / 4.956 |
| book2 | 4.302 | 4.560 | 3.925 | 4.021 / 2.023 | 5.977 / 4.997 | 5.271 / 4.979 |
| geo | 6.108 | 6.327 | 6.098 | 6.087 / 4.743 | 6.177 / 5.237 | 6.168 / 5.241 |
| news | 4.440 | 4.703 | 4.198 | 4.275 / 2.439 | 6.245 / 5.349 | 5.656 / 5.353 |
| obj1 | 4.800 | 5.005 | 4.709 | 4.752 / 3.863 | 5.953 / 6.155 | 5.472 / 5.962 |
| obj2 | 3.908 | 4.073 | 3.867 | 3.983 / 2.528 | 5.766 / 5.565 | 5.068 / 5.254 |
| paper1 | 4.481 | 4.770 | 4.192 | 4.259 / 2.387 | 6.494 / 5.627 | 5.747 / 5.672 |
| paper2 | 4.727 | 5.062 | 4.418 | 4.471 / 2.351 | 6.429 / 5.364 | 5.698 / 5.465 |
| paper3 | 5.018 | 5.336 | 4.736 | 4.767 / 2.626 | 6.705 / 5.561 | 6.036 / 5.717 |
| paper4 | 5.204 | 5.566 | 4.986 | 5.012 / 2.962 | 6.848 / 5.890 | 6.239 / 6.090 |
| paper5 | 5.208 | 5.493 | 4.922 | 4.988 / 3.057 | 6.825 / 6.031 | 6.221 / 6.176 |
| paper6 | 4.526 | 4.830 | 4.241 | 4.322 / 2.482 | 6.519 / 5.731 | 5.788 / 5.780 |
| pic | 1.375 | 1.414 | 1.419 | 1.415 / 0.802 | 1.465 / 1.734 | 1.459 / 1.741 |
| progc | 4.282 | 4.524 | 4.050 | 4.152 / 2.448 | 6.350 / 5.752 | 5.574 / 5.708 |
| progl | 3.321 | 3.454 | 3.291 | 3.457 / 1.780 | 5.826 / 5.194 | 4.997 / 5.171 |
| progp | 2.980 | 3.123 | 3.055 | 3.161 / 1.765 | 5.557 / 5.294 | 4.626 / 5.182 |
| trans | 2.642 | 2.768 | 2.667 | 2.839 / 1.576 | 5.711 / 5.416 | 4.677 / 5.231 |
| **all** | 3.986 | 4.205 | 3.766 | 3.827 / 2.102 | 5.370 / 4.641 | 4.810 / 4.625 |

**The versioned documents**, first mebibyte of each.

Wrong guesses, in percent of the length.

| sequence | n | LZP | LZM | back-off (order ≤ 6) | PPM-C, order 5 | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|--:|
| coreutils-ls-c-all-releases | 1048576 | 4.99 | 5.31 | 17.73 (6) | 22.07 | 49.87 | 38.58 |
| coreutils-NEWS-all-releases | 1048576 | 3.93 | 4.21 | 18.00 (6) | 22.96 | 54.17 | 42.35 |
| **all** | 2097152 | 4.46 | 4.76 | 17.86 | 22.52 | 52.02 | 40.46 |

The length of the code that the guesses induce, in bits per symbol; after the stroke, the log-loss that the program reports for its probabilities.

| sequence | LZP | LZM | back-off (order ≤ 6) | PPM-C, order 5 | LZ78 SPA | LZ78 SPA, backshift |
|---|--:|--:|--:|--:|--:|--:|
| coreutils-ls-c-all-releases | 0.685 | 0.724 | 2.091 | 2.526 / 1.079 | 4.987 / 4.716 | 4.046 / 4.493 |
| coreutils-NEWS-all-releases | 0.553 | 0.588 | 2.119 | 2.613 / 1.031 | 5.325 / 4.846 | 4.368 / 4.667 |
| **all** | 0.619 | 0.656 | 2.105 | 2.569 / 1.055 | 5.156 / 4.781 | 4.207 / 4.580 |

* **On text, the guesses of all the context methods are worth about the
  same.** PPM-C is wrong on 36.7% of the bytes of the corpus, the back-off
  yardstick on 36.0%, LZP on 38.7%, LZM on 41.3%. LZP is ahead of PPM-C on
  the five most repetitive files (`obj2`, `pic`, `progl`, `progp`, `trans`)
  and up to 4.4 points behind on the others.
* **PPM's strength is in its probabilities, not in its guesses.** Its
  log-loss is 2.10 bits per byte, which is what makes it a compressor; the
  code induced by its guesses alone takes 3.83, next to LZP's 3.99. Counting
  mistakes throws that difference away — and it is the count that the
  theorems of this project are about.
* **LZ78 is far behind on text too**: 56.3% of wrong guesses, 48.8% with
  backshift, and a log-loss of 4.6 bits per byte.
* **On versioned text the order is reversed.** In the first mebibyte of the
  two documents LZP is wrong on 4.5% of the bytes, the yardstick on 17.9%,
  PPM-C on 22.5%, LZ78 on 52%: five times fewer mistakes than PPM-C, and a
  code induced by the guesses (0.62 bits per byte) shorter than PPM-C's
  log-loss (1.06). A context of five bytes cannot know that the whole file
  has been there before. The gap grows with the number of versions: over the
  full 10 MB, LZP is at 1.0% (§4.3). PPM-C was not run that far: asked for
  the probability of each of the 256 bytes at every position, the package
  takes about a millisecond per byte.

### 5.6 The OEIS

First the 39 559 short sequences of §4.5 (a hundred terms each). PST and
the LZ78 and LZ-MS of the VMM package, which have to be retrained before
every guess, are affordable on sequences this short (DE-CTW is not: it would
have taken half a day). Every parameter is a row of its own, since a mean
over sequences leaves no room for hindsight.

Mean error rate over the sequences, in percent; in brackets, the share of the sequences on which no other predictor of the table makes fewer mistakes.

| predictor | 2 values (3821 sequences, 101 terms each) | 3 or 4 values (6859 sequences, 94 terms each) | 5 to 10 values (28879 sequences, 97 terms each) |
|---|--:|--:|--:|
| LZP | 24.7 (14) | 28.3 (18) | 68.4 (10) |
| LZM | 24.6 (13) | 29.1 (19) | 69.1 (15) |
| TP(2) | 32.5 (8) | 40.5 (4) | 74.6 (10) |
| P³({2,3}) | 33.2 (7) | 39.9 (5) | 74.9 (12) |
| vote(LZP, P³) | 24.9 (11) | 28.9 (12) | 68.4 (7) |
| back-off, order 8 | 24.3 (16) | 28.0 (24) | 68.1 (13) |
| PPM-C, order 1 | 29.6 (19) | 36.1 (16) | 71.5 (11) |
| PPM-C, order 3 | 26.1 (15) | 30.2 (15) | 68.9 (9) |
| PPM-C, order 5 | 24.9 (13) | 29.7 (12) | 69.0 (9) |
| PPM-C, order 7 | 24.6 (15) | 29.9 (9) | 69.3 (9) |
| PPM-C, order 9 | 24.7 (15) | 30.3 (9) | 69.6 (10) |
| BI-CTW, depth 8 | 23.6 (20) | 31.7 (12) | 72.9 (10) |
| BI-CTW, depth 16 | 23.5 (20) | 31.3 (12) | 72.3 (10) |
| BI-CTW, depth 32 | 23.5 (20) | 31.3 (12) | 72.3 (10) |
| CTW (DeepMind), depth 8 | 23.8 (18) | 28.1 (26) | 68.7 (14) |
| CTW (DeepMind), depth 16 | 23.7 (18) | 28.1 (26) | 68.7 (14) |
| PST, order 5 | 24.9 (12) | 28.3 (19) | 68.1 (11) |
| LZ78 (VMM) | 34.7 (7) | 45.3 (4) | 76.4 (7) |
| LZ-MS, M = 2 | 32.9 (5) | 43.2 (4) | 76.6 (7) |
| LZ78 SPA | 34.0 (5) | 43.9 (3) | 75.7 (7) |
| LZ78 SPA, backshift | 29.7 (6) | 35.1 (5) | 71.8 (8) |

Then long sequences: of the 6 758 sequences with two to four values that
have a term list ("b-file") of 10 kB to 1 MB, 400 were drawn at random and
fetched; 362 have at least 1 000 terms and at most ten distinct values among
their first 10 000 terms, which is what is predicted.

Mean error rate over the sequences, in percent; in brackets, the share of the sequences on which no other predictor of the table makes fewer mistakes.

| predictor | 2 values (129 sequences, 9691 terms each) | 3 or 4 values (130 sequences, 7756 terms each) | 5 to 10 values (103 sequences, 9629 terms each) |
|---|--:|--:|--:|
| LZP | 10.3 (24) | 12.8 (32) | 29.2 (9) |
| LZM | 10.3 (16) | 12.9 (17) | 29.9 (9) |
| TP(2) | 18.5 (5) | 22.5 (9) | 39.0 (8) |
| back-off, order 8 | 13.1 (2) | 14.4 (5) | 30.6 (3) |
| back-off, order 16 | 11.5 (2) | 13.6 (9) | 30.3 (12) |
| PPM-C, order 5 | 15.0 (11) | 16.1 (8) | 32.0 (5) |
| PPM-C, order 13 | 11.8 (3) | 14.3 (1) | 30.9 (1) |
| PPM-C, order 19 | 11.4 (1) | 14.1 (1) | 31.0 (0) |
| PPM-C, order 32 | 11.0 (2) | 14.0 (2) | 31.0 (3) |
| PPM-C, order 64 | 10.9 (3) | 14.3 (4) | 31.3 (2) |
| BI-CTW, depth 16 | 11.1 (19) | 14.6 (2) | 32.3 (6) |
| BI-CTW, depth 64 | 10.0 (21) | 13.0 (5) | 29.6 (11) |
| CTW (DeepMind), depth 16 | 11.1 (21) | 13.1 (21) | 29.3 (45) |
| LZ78 SPA | 17.4 (1) | 21.3 (0) | 37.3 (0) |
| LZ78 SPA, backshift | 15.2 (2) | 17.3 (0) | 33.8 (0) |

P³ and the vote are missing from that table: off its class P³'s state grows
and it takes milliseconds per symbol. They are in the next one, on the first
2 048 terms of the 129 binary sequences among the 362.

Mean error rate over the sequences, in percent; in brackets, the share of the sequences on which no other predictor of the table makes fewer mistakes.

| predictor | 2 values (129 sequences, 2048 terms each) |
|---|--:|
| LZP | 12.2 (19) |
| LZM | 12.1 (17) |
| TP(2) | 21.0 (4) |
| P³({2,3}) | 19.3 (7) |
| vote(LZP, P³) | 11.9 (16) |
| back-off, order 8 | 14.2 (4) |
| back-off, order 16 | 12.9 (6) |
| PPM-C, order 5 | 16.0 (9) |
| PPM-C, order 19 | 12.9 (2) |
| PPM-C, order 64 | 13.1 (9) |
| BI-CTW, depth 16 | 12.4 (29) |
| BI-CTW, depth 64 | 11.8 (30) |
| BI-CTW, depth 256 | 11.8 (30) |
| LZ78 SPA | 21.3 (1) |
| LZ78 SPA, backshift | 18.1 (2) |

* **At a hundred terms, the good predictors are within a point and a half
  of each other.** On the binary sequences the two CTWs are wrong on 23.5%
  to 23.8% of the terms, the yardstick on 24.3%, LZM and LZP on 24.6% and
  24.7%, PPM-C at its best order on 24.6%, PST and the vote on 24.9%. With
  three or four values, the yardstick, DeepMind's CTW, LZP and PST are at
  28.0% to 28.3%, PPM-C at 29.7% or more, and the binary CTW, which has to
  cut the symbols into bits, at 31.3%.
* **LZ78 is ten points behind** in both implementations (34% to 35% on the
  binary sequences, 44% to 45% with three or four values); backshift
  recovers half of that. TP and P³ alone are no better, for the reason given
  in §4.5: a hundred terms is their warm-up.
* **With thousands of terms, LZP is level with the deepest CTW and ahead of
  PPM-C at every order.** On the first 10 000 terms of the binary sequences
  LZP is wrong on 10.3%, the binary CTW of depth 64 on 10.0%, PPM-C on 10.9%
  (order 64) to 15.0% (order 5), LZ78 on 15.2% to 17.4%. With three or four
  values: 12.8% for LZP, 13.0% for CTW, 14.0% at best for PPM-C. With five
  to ten: 29.2%, 29.3% and 30.9%.
* **These sequences are mostly not automatic, and the vote does not mind.**
  On the first 2 048 terms of the binary ones TP and P³ alone are wrong on
  21.0% and 19.3% of the terms, far behind LZP's 12.2%. The vote is at
  11.9%: it follows LZP, as its bound says it must, and gains on the
  sequences where P³ is right (P³ is the best predictor of the table on 7%
  of them). Only the deepest CTW, at 11.8%, does as well.

### 5.7 Pretrained forecasting models

TimesFM and Chronos are trained on real-valued series; the long-term aim of
this project is to stand next to them. This is a first look at the
opposite corner: their own turf is noisy numbers, ours is exact structure.
The sequences of §5.2 are given to them as numbers. For a position, a model
sees the 512 symbols before it and forecasts one step; the symbol nearest
to its median forecast is its guess. Each model is asked at 256 random
positions of every sequence (the same for all). The crate's predictors are
scored at these positions twice: having read the whole sequence up to
there, and starting afresh from the same 512 symbols.

Wrong guesses among the positions that every program was asked about. "Same context": the predictor starts afresh at every position and is given the 512 symbols before it, like the programs.

| sequence | asked | LZP, whole past | P³({2,3}), whole past | vote, whole past | LZP, same context | P³({2,3}), same context | vote, same context | most frequent symbol of the context | Chronos-Bolt (small) | Chronos-Bolt (base) | Chronos-2 | TimesFM 2.5 | TimesFM 3.0 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 256 | 0 | 0 | 0 | 0 | 0 | 0 | 178 | 0 | 0 | 0 | 0 | 0 |
| Fibonacci | 256 | 0 | 9 | 0 | 1 | 9 | 1 | 101 | 101 | 101 | 1 | 9 | 2 |
| Thue-Morse | 256 | 0 | 0 | 0 | 7 | 3 | 7 | 173 | 86 | 54 | 7 | 47 | 14 |
| Rudin-Shapiro | 256 | 0 | 1 | 0 | 20 | 4 | 20 | 129 | 118 | 102 | 43 | 125 | 78 |
| Cantor | 256 | 0 | 0 | 0 | 3 | 3 | 3 | 8 | 8 | 8 | 3 | 8 | 7 |
| digit sum base 6, mod 2 | 256 | 0 | 0 | 0 | 1 | 1 | 1 | 159 | 112 | 66 | 11 | 10 | 3 |
| Example D.1, v_8 | 256 | 8 | 4 | 4 | 19 | 25 | 18 | 127 | 54 | 39 | 10 | 23 | 22 |
| Example D.1, u_8 | 256 | 1 | 0 | 1 | 1 | 1 | 1 | 128 | 3 | 2 | 0 | 4 | 3 |
| random automaton, base 2, 8 states | 256 | 5 | 1 | 1 | 19 | 18 | 19 | 62 | 30 | 28 | 25 | 30 | 27 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 256 | 2 | 1 | 1 | 29 | 25 | 26 | 74 | 58 | 52 | 39 | 61 | 55 |
| mixed radix, irregular 2s and 3s, width 6 | 256 | 2 | 0 | 0 | 31 | 9 | 9 | 67 | 38 | 38 | 25 | 38 | 36 |
| random bits | 256 | 125 | 134 | 126 | 133 | 124 | 122 | 130 | 116 | 119 | 131 | 134 | 139 |
| **all but the random bits, in percent** | 2816 | 0.6 | 0.6 | 0.2 | 4.7 | 3.5 | 3.7 | 42.8 | 21.6 | 17.4 | 5.8 | 12.6 | 8.8 |

The same for the two best models with four times the context, 2 048
symbols, at 128 of these positions:

Wrong guesses among the positions that every program was asked about. "Same context": the predictor starts afresh at every position and is given the 2048 symbols before it, like the programs.

| sequence | asked | LZP, whole past | P³({2,3}), whole past | vote, whole past | LZP, same context | P³({2,3}), same context | vote, same context | most frequent symbol of the context | Chronos-2 | TimesFM 3.0 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| period 7 | 128 | 0 | 0 | 0 | 0 | 0 | 0 | 80 | 0 | 0 |
| Fibonacci | 128 | 0 | 4 | 0 | 0 | 5 | 0 | 56 | 0 | 1 |
| Thue-Morse | 128 | 0 | 0 | 0 | 2 | 1 | 1 | 81 | 1 | 4 |
| Rudin-Shapiro | 128 | 0 | 1 | 0 | 5 | 2 | 4 | 66 | 12 | 9 |
| Cantor | 128 | 0 | 0 | 0 | 1 | 1 | 1 | 5 | 0 | 1 |
| digit sum base 6, mod 2 | 128 | 0 | 0 | 0 | 0 | 0 | 0 | 81 | 6 | 1 |
| Example D.1, v_8 | 128 | 4 | 2 | 2 | 8 | 6 | 7 | 66 | 0 | 4 |
| Example D.1, u_8 | 128 | 0 | 0 | 0 | 0 | 0 | 0 | 64 | 0 | 0 |
| random automaton, base 2, 8 states | 128 | 2 | 1 | 1 | 6 | 3 | 1 | 43 | 6 | 6 |
| mixed radix 2, 3, 2, 3, ..., width 6 | 128 | 1 | 1 | 1 | 10 | 3 | 4 | 35 | 6 | 22 |
| mixed radix, irregular 2s and 3s, width 6 | 128 | 0 | 0 | 0 | 7 | 4 | 3 | 42 | 8 | 13 |
| random bits | 128 | 63 | 67 | 64 | 60 | 59 | 59 | 62 | 64 | 68 |
| **all but the random bits, in percent** | 1408 | 0.5 | 0.6 | 0.3 | 2.8 | 1.8 | 1.5 | 44.0 | 2.8 | 4.3 |

* **The recent models do continue exact patterns from a context.** Given 512
  symbols, Chronos-2 is wrong at 5.8% of the positions of the eleven
  structured sequences and TimesFM 3.0 at 8.8%, where guessing the most
  frequent symbol of the context is wrong at 42.8%. All five models get the
  period at every position. Chronos-2 misses one position in 256 on the
  Fibonacci word and seven on Thue-Morse, which is what LZP does with the
  same 512 symbols, and on `v_8` it does better than any predictor of this
  crate given those symbols (10 against 18 to 25).
* **At equal context they are close to the predictors of this crate, and
  context helps both.** With the same 512 symbols and no other knowledge, LZP
  is wrong at 4.7% of the positions, P³ at 3.5%, their vote at 3.7%. With
  2 048 symbols the vote is at 1.5%, P³ at 1.8%, LZP and Chronos-2 both at
  2.8%, TimesFM 3.0 at 4.3%; Chronos-2 then makes no mistake at all on five
  of the eleven sequences, `v_8` among them. (These are 39 mistakes against
  21 for the vote, on 1 408 positions: the order is clear, the factor is
  not.)
* **The generations differ more than the families**: 21.6% and 17.4% for
  the two Chronos-Bolt models, 12.6% for TimesFM 2.5, 8.8% for TimesFM 3.0
  and 5.8% for Chronos-2 at 512 symbols. Rudin-Shapiro separates them best:
  118, 102, 125, 78 and 43 mistakes in 256, where P³ makes 4.
* **What separates the two kinds of predictor is what surrounds the pattern
  matching.**
  *Memory*: the predictors of this crate are not given a window, they keep a
  state of a few kilobytes and learn for as long as the sequence lasts. Read
  from its beginning, the sequences cost them 0.2% to 0.6% of mistakes at
  these positions, and this keeps falling with the length; a model with a
  window stops improving at its window (8 192 values for Chronos-2, 15 360
  for TimesFM 3.0).
  *Cost*: with 512 symbols of context a forecast takes Chronos-2 40 ms and
  TimesFM 3.0 90 ms on three cores (190 ms with 2 048 symbols for the
  latter), with half a gigabyte and 1.3 GB of weights; the vote takes about
  10 µs on one core.
  *Guarantees*: the mistakes of the predictors of this crate are bounded by
  theorems in terms of the complexity of the sequence; nothing says where a
  forecasting model will be wrong, and on Rudin-Shapiro and the mixed
  radices Chronos-2 stays wrong at 5 to 17% of the positions with both
  context lengths.
  *Scope*: the forecasting models take real numbers and live with noise.
  The predictors of this crate do neither, and that, not the sequences of
  this table, is the distance to cover before the two can be compared on a
  forecasting benchmark. (A first step, for a few wrong symbols, has been
  made since: [NOISE.md](NOISE.md), where §4.2 repeats this comparison with
  noise.)
* **The mixed radices need the long past**: with 512 symbols the vote makes
  26 and 9 mistakes in 256 and Chronos-2 39 and 25; with the whole past the
  vote makes 1 and 0.

### 5.8 What the comparison says

1. **On the sequences the papers are about, the theory shows.** Against PPM,
   CTW and LZ78 as their authors implemented them, the vote of LZP and P³
   makes 2.2 to 9 times fewer mistakes at 65 536 symbols when each of them
   is given, in hindsight, its best parameter for each sequence; 6 to 43
   times fewer than PPM-C at the top of the parameter grid of the study that
   introduced the package; over a hundred times fewer, on three of the
   sequences, than PPM-C as it is normally used. The gap widens with the
   length.
2. **The algorithms that look for a mechanism each own a class.** Told the
   base, RPNI learns a small automaton in 4 to 10 mistakes where TP needs 15
   to 47; Berlekamp-Massey learns any shift register in 5. Neither says
   anything outside its class, and RPNI has no bound even inside. The vote
   is never far behind in error rate — at most 5.5% of wrong guesses on any
   structured sequence of §5.4, where RPNI goes up to 39% and
   Berlekamp-Massey to 50% — and it was as blind as the rest on a long shift
   register. Berlekamp-Massey belongs among its experts, and is one now:
   the vote of three makes 7 or 8 mistakes on the shift registers and stays
   within three mistakes of the vote of two on the other sequences.
3. **Outside the class nothing is gained and little is lost.** On text, LZP
   is two points behind PPM-C in wrong guesses, and PPM's real advantage,
   its probabilities, is invisible to a count of mistakes. On versioned
   text LZP makes five times fewer mistakes than PPM-C; on the integer
   sequences of the OEIS it is level with the deepest CTW and ahead of PPM-C
   once there are thousands of terms, and level with everything at a
   hundred. LZ78, the classical "universal predictor", is far behind the
   context models everywhere.
4. **The pretrained forecasting models are much closer than the classical
   predictors.** Given the same window of 2 048 symbols, Chronos-2 is as
   accurate as LZP and half as accurate as the vote, on sequences it was
   never meant for. The predictors of this crate are ahead through what a
   window cannot give — a past of any length in a state of kilobytes, ten
   microseconds per symbol, and a bound on the mistakes — and behind in
   everything a forecasting benchmark asks for: real values and noise.
5. **Noise changes the first point, and a vote over beliefs changes it
   back.** With 1% of the symbols replaced, LZP alone makes more mistakes
   than the best CTW on seven of eight sequences (1 133 against 786 on
   Thue-Morse), and with 5% on all eight. `strpred::noise` runs copies of a
   predictor that disagree about which symbols to believe; the vote with
   its tolerant experts then makes 1.2 to 2.4 times fewer mistakes than the
   best of PPM-C, CTW and LZ78 at 1%, and 1.2 to 1.5 times fewer at 5%
   ([NOISE.md](NOISE.md), §4.1).

## 6. What is missing

* **The data-mining predictors** (CPT+, AKOM, TDAG in IPredict) and the
  **SPiCe** competition: they train on a set of sequences and predict the
  continuation of others, which is not the problem of the papers; SPiCe's
  host could not be reached either.
* **Compressors that learn while they code** (cmix, lstm-compress, NNCP):
  they give a size, not guesses, and would enter the tables in bits only.
* **Networks trained for the task** — the transformers of *Learning
  Universal Predictors*, or of the pseudo-random-generator papers: no
  weights are distributed, and training them is another project.
* **Large language models in context**, the other zero-shot sequence
  predictor of the day.
* **The forecasting models at every position**, with longer contexts and
  with a graphics processor; and the reverse experiment, these predictors
  on the forecasting benchmarks, which needs a quantization of real values
  and a treatment of the noise that comes with them: [NOISE.md](NOISE.md)
  deals with a few wrong symbols, not with all symbols a little wrong.
* **Runs given up for lack of time**: the binary CTW on the Calgary corpus
  and on the versioned documents; DE-CTW on the OEIS, and with order 32
  anywhere; PST with orders 15 and 20; PPM-C on the full versioned
  documents; the rest of the Pizza&Chili corpus. None is expected to change
  the picture, but they were not made.
