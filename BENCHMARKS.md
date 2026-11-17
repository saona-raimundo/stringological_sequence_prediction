# Benchmarks

Where do the predictors of this crate stand outside their own experiments?
This document answers four questions:

1. [Which existing benchmarks are relevant](#1-relevant-benchmarks) to
   online prediction of deterministic, highly structured sequences?
2. [What had been done before](#2-earlier-approaches) for the same problem?
3. [Which implementations](#3-implementations-of-the-earlier-approaches) of
   that earlier work exist?
4. [How do the predictors do](#4-results) on the benchmarks that could be
   reached?

**Read this first.** Two things limit what is reported here, and both are
stated where they matter:

* The machine these runs were made on can only reach GitHub and the package
  registries. The Pizza&Chili repetitive corpus, the SPiCe data, the long
  term lists of the OEIS, Hugging Face (so every pretrained forecasting
  model) and arXiv were out of reach.
* The implementations of the earlier approaches were found and fetched, but
  **not run**: executing third-party code needs an authorization that was
  not given. The comparisons below are therefore with the compressors
  installed on the system (gzip, bzip2, xz), with published figures, and
  with three textbook yardsticks written for the harness. Section 3 lists
  what is ready to be run.

## 1. Relevant benchmarks

No established benchmark targets what the papers are about: online
prediction, from nothing, of one deterministic sequence of low complexity,
scored by the number of mistakes. The benchmarks that come closest fall into
three groups.

**A. Data that fits the assumptions** — deterministic, highly structured:

| Benchmark | What it is | Fit | Here |
|---|---|---|---|
| [Pizza&Chili repetitive corpus](https://pizzachili.dcc.uchile.cl/repcorpus.html) (Ferragina, Navarro) | The test bed of stringology for repetitive data: artificial texts (Fibonacci, Thue-Morse, run-rich strings), pseudo-real ones, and real collections (versions of source code and of Wikipedia articles, genomes of one species). Scored by compressed size, `z`, `r`. | The complexity measures are those of the LZP theorem. Never used for prediction. | Host out of reach. The artificial families are those of [RESULTS.md](RESULTS.md) (to 10⁸ symbols); for the real ones, two collections were built the same way (§4.3). |
| [OEIS](https://oeis.org) and the benchmarks drawn from it: Kaggle *Integer Sequence Learning* (2016), FACT (Belčák et al., NeurIPS 2022), IntSeqBERT ([arXiv:2603.05556](https://arxiv.org/abs/2603.05556)), NextTerm | 400 000 integer sequences, each deterministic and noiseless; the task is to continue them. | Deterministic, but most sequences grow without bound, and an entry lists about 100 terms. The relevant part is the sequences over small alphabets. | Run on the 39 559 such sequences of the [official export](https://github.com/oeis/oeisdata) (§4.4). The long term lists are not on GitHub. |
| Automatic, morphic and Sturmian sequences (Allouche, Shallit) | The examples of the papers themselves. | Exact. | No suite exists; these are the crate's own experiments, compared with compressors in §4.5. |

**B. The benchmarks of general discrete sequence prediction:**

| Benchmark | What it is | Fit | Here |
|---|---|---|---|
| Calgary corpus, as used by Begleiter, El-Yaniv and Yona ([JAIR 2004](https://jair.org/index.php/jair/article/view/10394)) with music and protein sequences | The classic comparison of PPM, CTW, LZ78, LZ-MS and PST on text, by average log-loss; also the oldest yardstick of data compression. | Outside the class: text has an LZ77 phrase every few bytes. It is where the earlier approaches are at home. | Run (§4.1), with the large Canterbury corpus (§4.2). |
| [SPiCe](https://spice.lis-lab.fr/) (2016) | A competition on guessing the next symbol, on data from automata, HMMs and real sources, scored by a ranking metric (NDCG@5). | Stochastic sources, many short sequences. | Host out of reach. |
| The datasets of [IPredict](https://github.com/tedgueniche/IPredict) / SPMF (BMS, FIFA, MSNBC, Kosarak, SIGN, Bible) | Web click streams and similar, used to compare CPT+, DG, AKOM, TDAG, LZ78. | Stochastic; sets of short sequences with a train/test split, not one sequence predicted online. | Fetched, not run: the protocol does not transfer. |
| Neural benchmarks: the Chomsky-hierarchy tasks ([arXiv:2207.02098](https://arxiv.org/abs/2207.02098)); *Learning Universal Predictors* ([arXiv:2401.14953](https://arxiv.org/abs/2401.14953)): variable-order Markov sources, Chomsky tasks, programs of a universal machine; in-context prediction of pseudo-random generators ([arXiv:2502.10390](https://arxiv.org/abs/2502.10390), [arXiv:2510.26792](https://arxiv.org/abs/2510.26792)) | Sequence models trained on a family of tasks and tested on new members of it. | The pseudo-random generators are deterministic and noiseless, like our sequences; but all of these assume a training phase, which our predictors do not have. | The generators of *Learning Universal Predictors* were fetched (they are code), not run. |

**C. Time-series forecasting** — M4 and the other M competitions, the Monash
archive, ETT, GIFT-Eval; the field of TimesFM, Chronos, Moirai. Real-valued
and noisy, scored by MASE or CRPS over a horizon. The predictors here take
symbols and are built for exact structure, so this needs two things that do
not exist yet: a quantization, and a way to live with noise. Not run. (The
M4 and ETT data are on GitHub; the models' weights are not.)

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
  (digits of `t`, symbol at `t`) they would learn an automatic sequence;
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

All of these were located and, where marked, fetched and read. None was
executed.

| Approach | Implementation | Language, licence | Interface | Status |
|---|---|---|---|---|
| PPM-C, decomposed and binary CTW, LZ78, LZ-MS, PST | Begleiter's VMM package, the code of the JAIR study, mirrored with sources in [locklin/VMM](https://github.com/locklin/VMM) | Java, GPL 2+ | `learn(sequence)`, then `predict(symbol, context)` gives a probability. Built for "train, then test": used online it has to be retrained on the past at checkpoints. | Fetched. A driver for this protocol is written; running it was refused. |
| LZ78 probability assignments | [NSagan271/lz78_rust](https://github.com/NSagan271/lz78_rust) | Rust with Python bindings, no licence stated | `train_on_symbol`, `spa` (the distribution of the next symbol): online as it is. | Fetched. Would link directly into the harness. |
| CTW for any alphabet; sources of variable order, Chomsky tasks, programs of a universal machine; Transformer training | [google-deepmind/neural_networks_solomonoff_induction](https://github.com/google-deepmind/neural_networks_solomonoff_induction) | Python (NumPy, JAX), Apache 2.0 | `models/ctw.py` gives the conditional distribution of every symbol at every step. No trained weights are distributed. | Fetched. |
| CPT, CPT+, dependency graph, AKOM, TDAG, LZ78 | [tedgueniche/IPredict](https://github.com/tedgueniche/IPredict), with its datasets; CPT+ also as [`cpt` on PyPI](https://pypi.org/project/cpt/) | Java, MIT | Trains on a set of sequences, predicts the continuation of another. | Fetched. |
| State merging (RPNI) for Moore machines | [AALpy](https://github.com/DES-Lab/AALpy) (PyPI), LearnLib (Maven Central) | Python, MIT; Java, Apache 2.0 | Batch learning from labelled words. | Located. |
| Berlekamp-Massey | [galois](https://github.com/mhostetter/galois) (PyPI) | Python, MIT | `berlekamp_massey(sequence)` | Located. |
| Online LSTM and context-mixing compressors | [lstm-compress](https://github.com/byronknoll/lstm-compress), [cmix](https://github.com/byronknoll/cmix) | C++, GPL 3 | File compressors: they give a size, not the guesses. | Located. |
| gzip, bzip2, xz | The system's packages | C | Programs. | **Run** (§4). |
| TimesFM, Chronos | [google-research/timesfm](https://github.com/google-research/timesfm), [amazon-science/chronos-forecasting](https://github.com/amazon-science/chronos-forecasting) | Python | The code is on GitHub, the weights on Hugging Face. | Weights out of reach. |

Two remarks for whoever runs them:

* The Java package and the data-mining frameworks train on a prefix and
  predict what follows. An online comparison has to say how often they are
  retrained; retraining whenever the past has grown by 2% costs little and
  keeps their model at most 2% stale.
* Compressors only return a size. They can be compared with a predictor in
  bits, through the code that the predictor induces (§4), but not in
  mistakes.

## 4. Results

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

The real collections of the Pizza&Chili repetitive corpus are all versions
of some document, one after the other. Since that corpus could not be
reached, two collections were built in the same way from the Git history of
GNU coreutils: the 70 releases of `src/ls.c` and of the `NEWS` file from
version 5.0 to 9.12, oldest first.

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

### 4.4 The OEIS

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
  terms are spent before they have learned anything. The long term lists of
  the OEIS, which could not be reached, are the right test for them.
* **The vote loses little by listening to P³**: 24.9% against LZP's 24.7%.
  Over all 39 559 sequences it never exceeds its bound `2 min + 1`, and it
  is within 2 mistakes of its better expert on 81% of them.
* **With 5 to 10 values**, where more than half of the sequences are
  digits of constants, every predictor is wrong two times out of three.
* **The last term** — the task of the Kaggle competition, on these
  sequences: LZP, the vote and the order-8 yardstick guess it for 75% of the
  binary sequences, 74% of those with 3 or 4 values, and a third of the
  rest.

### 4.5 The crate's sequences against the compressors

The sequences of the first table of the [README](README.md), 65 536 symbols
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
  where the vote is at 0.11%. Whether the real context models do better —
  PPM with unbounded contexts in particular — is what the runs of §3 would
  settle.
* **As compressors, the predictors hold their own ground.** The vote's code
  is smaller than the output of every compressor on eight of the eleven
  structured sequences, by a factor 1.3 to 3.2. bzip2 wins on the three
  sequences whose Burrows-Wheeler transform is simplest: the Fibonacci word
  (56 bytes against 152), Thue-Morse (74 against 103) and Rudin-Shapiro
  (170 against 212).
* **Nothing compresses the random bits**: 513 bytes for 4 096 bits is one
  bit per symbol, and every predictor is wrong half of the time.

## 5. What is missing

* **The head-to-head runs** against PPM, CTW and LZ78 as implemented by
  their authors (§3). They need permission to execute third-party code.
* **The Pizza&Chili repetitive corpus** itself, **SPiCe**, and the **long
  term lists of the OEIS** (thousands of terms per sequence instead of a
  hundred): their hosts have to be allowed.
* **Forecasting benchmarks.** They need a quantization of real values and a
  treatment of noise before a first number means anything, and the
  pretrained models need Hugging Face.
