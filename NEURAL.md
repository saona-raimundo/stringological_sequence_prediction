# Against a trained Transformer

The predictors of this crate learn nothing before they see a sequence.
[BENCHMARKS.md](BENCHMARKS.md) compares them with other predictors of that
kind. This document compares them with a neural network that is *trained
first*, on sequences of the source it will be tested on, and asks what the
training buys and what it costs.

The design is that of J. Grau-Moya et al., *Learning Universal Predictors*
(ICML 2024, [arXiv:2401.14953](https://arxiv.org/abs/2401.14953)), "the
paper" below: its Transformer, trained by its released code; two of its
three sources of sequences, and a third that draws from the classes of
sequences the predictors of the crate are made for; its measure, the
cumulative regret on fresh sequences.

**The runs are preliminary.** They were made on four processor cores,
without a GPU: one size of network, the smallest of the paper's three; one
hour of one core for each training run, which is 8 000 steps where the paper
makes 500 000; four seeds on one source and two on the others, and one run
of two hours. §7 says what that leaves open and what a GPU would settle.

**In short**, in bits lost per sequence of 256 symbols, the length of
training:

* *On the classes of sequences that the predictors are made for*, the five
  predictors of the crate, mixed, lose 91.3 bits without any training. The
  network loses 110.5 after its hour (four seeds: 107.4 to 113.9) and 106.3
  after two hours. By then it is ahead of every predictor of the crate on
  four classes of six, and all of its distance to the mixture is the shift
  registers, which Berlekamp-Massey solves and the network does not, and
  the zipline sequences (§5.2, §5.4).
* *On the paper's own sources the network is ahead*: 11.3 bits against 15.5
  on the outputs of random programs with two symbols, 23.8 against 37.8
  with seventeen, and 9.7 against 27.8 on the Markov sources, where the
  predictors of the crate have no account of chance. It passes them after 4
  to 15 minutes of training (§5.3, §5.4).
* *Away from the source it was trained on*, a network is worse than the
  mixture in five cases of six (§5.5).
* *Beyond the length of training* the algorithms go on learning a sequence
  and the network does not: after 8 192 symbols of the classes the mixture
  has lost 389 bits and the network, read through a window, 2 360 (§5.6).
* *A symbol costs* LZP and Berlekamp-Massey together 0.8 microseconds, and
  the two lose 96.2 bits on the classes; it costs the network 4.5
  microseconds, after the hour of training (§5.7).

What the paper's larger networks do on the classes after its 500 000 steps
is open: there is room below every predictor of these tables (§5.2), and
finding out takes a GPU (§7).

## 1. The design

**The paper's protocol.** A network reads a sequence and gives, before every
symbol, a probability to each symbol that could come. It is trained on
sequences drawn from a source, new ones at every step (128 sequences of 256
symbols; Adam; 500 000 steps at a rate of 10⁻⁴), so that it becomes a
predictor for that source: what it has learnt is a prior. Then it is tested
on 6 000 other sequences of the source. The measure is the *cumulative
regret*: the number of bits that the network loses, over a sequence, to the
source itself,

```text
regret(n) = Σ_{t < n}  E [ log₂ µ(x_t | x_<t) − log₂ π(x_t | x_<t) ],
```

where `µ` is the source, `π` the predictor, and the expectation is over the
symbol `x_t` that the source could have produced after the same past. For a
source that is not random once it is drawn, `µ` is 1 and the regret is the
log-loss. The paper also reports the *accuracy*: how often the symbol that
the predictor finds most probable is the one that comes. Both are measured
at the length of training, 256, and on sequences of 1 024 symbols, to see
what the network does beyond what it was trained on.

**What is taken from it unchanged.**

* The network: `models/transformer.py` of the released code
  (`github.com/google-deepmind/neural_networks_solomonoff_induction`, commit
  `d938e63`), with the loss and the update of its `train.py`. The driver
  `bench/drivers/python/transformer_deepmind.py` only feeds them.
* Two sources, ported to the harness and compared with the released code
  symbol by symbol (§4): variable-order Markov sources, and the outputs of
  random programs.
* The paper's Context Tree Weighting, run from its released code, as the
  reference on the Markov sources, for which it is the optimal predictor.
* The measures, the 6 000 test sequences, the two lengths.

**What is added.**

* A third source, *the classes*: every sequence is a random member of one of
  six classes for which a predictor of the crate has a mistake bound (§2).
* The predictors of the crate, which make guesses, with a way to turn
  guesses into probabilities (§3).
* The time: what training costs, and what a symbol costs afterwards.

**What differs from the paper.**

| | the paper | here |
|---|---|---|
| network | Transformer S, M, L (6 498, 199 170 and 4 733 442 parameters) and four recurrent architectures | Transformer S |
| training steps | 500 000 | 8 000: one hour of one core; one run of 16 000 |
| learning rate | 10⁻⁴ throughout | 10⁻² for 3 000 steps, then falling in a straight line to zero at step 8 000; for comparison, 3·10⁻³ throughout (§5.4) |
| seeds of the network | 3 | 4 on the classes, 2 on each of the other sources (§5.4) |
| sources | Markov sources, tasks of the Chomsky hierarchy, outputs of programs | Markov sources, outputs of programs, the classes |
| long test sequences | 6 000 of 1 024 symbols | 2 000 of 1 024 symbols; 300 of 8 192 from the classes |

The tasks of the Chomsky hierarchy are left out of this first round. They
are sequences of inputs and outputs of fifteen algorithmic tasks, scored on
the outputs only, and their generator is another code base that has not
been ported; nothing in the method excludes them. The rate is larger because
the paper's is chosen for runs sixty times longer: §5.4 shows what the
paper's rate gives in an hour, and how the schedule was chosen.

## 2. The sources

All of them are in `bench/src/sources.rs`. Sequence number `i` of a source
is a function of a seed and of `i`: the training data are the sequences
0, 1, 2, ... of seed 1, each seen once, and the test sets are the first
sequences of seed 1000003.

**Variable-order Markov sources** (`voms`; the paper's §4 and its
`ctw_data_generator.py`). A binary context tree is drawn from the prior of
Context Tree Weighting: a node splits with probability ½, down to depth 24
at most, and every leaf gets a probability of the symbol 1 from the
Beta(½, ½) law. A sequence of 256 symbols is then drawn from the tree. These
sequences are random: at 256 symbols the source itself is wrong 17% of the
time, and a sequence carries 135.6 bits that nobody can predict.

**Outputs of random programs** (`utm17`, `utm2`; the paper's §4, its
Appendix E and its `utms.py`). A program for BrainPhoque, the paper's
variant of the brainf\*ck machine, is drawn one instruction at a time, as it
is run, from seven instructions that are equally likely. It runs for 1 000
steps on 200 memory cells that hold numbers modulo the size of the alphabet,
and what it prints, up to 256 symbols, is the sequence. The alphabet has 17
symbols, as in the paper's main experiment, or 2, as in its experiment of
transfer to the Markov sources. Most outputs are short: of 6 000 programs,
5 597 print something, 721 fill the 256 symbols, and the mean length is 72.5
symbols (for 17 symbols; 5 674, 715 and 75.0 for 2). For sequences of 1 024
symbols the programs run for 4 000 steps: the paper does not say what it
does there.

**The classes** (`classes`). One of six classes, each with probability ⅙,
and a random member of it, in bits:

| class | a random member | the predictor made for it |
|---|---|---|
| periodic | a random pattern of 1 to 64 bits (the length is uniform), repeated | LZP |
| Sturmian | the mechanical word `⌊(t+1)α + ρ⌋ − ⌊tα + ρ⌋` of a uniformly random slope `α` and intercept `ρ` | LZP |
| morphic | the fixed point of a random morphism on 2 to 8 letters with images of 1 to 3 letters, read through a random map from the letters to bits | LZP |
| automatic | the same with a random `k`-uniform morphism on 2 to 16 letters, `k` = 2 or 3: a random automaton reads the digits of the position in base `k` | TP(k), LZP |
| zipline | the value of a random layered zipline program of width 2 to 8 over a random order of the arities 2 and 3 (Kosoy III): the automaton reads the digits of the position in a mixed radix | P³({2, 3}) |
| shift registers | the output of a random linear feedback shift register over GF(2), of order 2 to 16, from a random state that is not zero | Berlekamp-Massey |

These sequences are not random once the member is drawn: the regret is the
log-loss, and a predictor that knew the member would lose nothing.

## 3. From guesses to probabilities

The predictors of the crate guess a symbol, or abstain; the regret needs a
probability for every symbol. They are given one in the simplest way
(`bench/src/regret.rs`):

* **The plain code.** The guess gets the estimated probability that the
  predictor is right, and the other symbols share the rest equally. The
  estimate is that of Krichevsky and Trofimov on the guesses so far: `(right
  + ½) / (guesses + 1)`. When the predictor abstains, every symbol gets the
  same probability. A predictor that makes `m` mistakes in `n` rounds then
  loses about `log₂ C(n, m) + m log₂ (k − 1)` bits on an alphabet of `k`
  symbols: what a bound on the number of mistakes is worth in bits, and no
  more.
* **The adaptive code.** Mistakes come early, so an estimate that forgets
  does better. The Bayes mixture of four estimates is used: the one above
  and three in which half of the weight of a guess is gone after 64, 16 and
  4 guesses. It loses at most 2 bits to the best of the four on every
  sequence. This is the column "regret" of the tables for a single
  predictor; the plain code is shown next to it in the files of results.
* **The five, mixed.** The Bayes mixture of the adaptive codes of LZP,
  TP(2), TP(3), P³({2, 3}) and Berlekamp-Massey: at most `log₂ 5 ≈ 2.3`
  bits worse than the best of them on every sequence, plus the 2 bits above.
* **The vote of the five** is the weighted majority vote of the crate over
  the same five (`strpred::wm`), which makes one guess; its probabilities
  are the adaptive code of that guess.

A *mistake* is a round in which the symbol that came is not the one the
predictor found most probable. For a single predictor of the crate and for
the vote, that is its guess, and an abstention is a mistake. For a mixture,
for the network and for Context Tree Weighting it is the symbol with the
largest probability, the smallest such symbol if there are several: where a
single predictor would abstain, these guess 0. The two conventions differ
where nothing has been seen yet, and so by a fraction of a mistake per
sequence: the first symbol of the output of a program is 0 in 62% of them.

The four rates of forgetting were fixed before the first run and were not
tuned; nothing else in these conversions can be.

## 4. Calibration against the paper

Before anything is compared, four numbers of the paper are reproduced.

**The network has the paper's sizes.** Built by the released code with the
paper's settings, the three sizes have 6 498, 199 170 and 4 733 442
parameters for two symbols: the numbers of the paper's Table 2.

**The two ported sources make what the released code makes.**
`bench/neural/check.sh` replays 5 300 programs through the released
machine, instruction by instruction: the program as evaluated, its output,
its status and its shortened form are the same for all of them (430 000
symbols of output). It asks the released code for the probability of the
next symbol at every step of 3 000 Markov sequences: the 768 000
probabilities are the same. And it compares the shapes of 3 000 trees with
trees drawn by the released code.

**Context Tree Weighting gets the paper's regret on the Markov sources.**
The paper's Figure 2 shows about 8.3 bits at 256 symbols for its Context
Tree Weighting. Here, the released predictor on 6 000 sequences of the
ported source: **8.37 ± 0.09 bits**.

**The bound on Solomonoff induction is the paper's.** The paper's Figure 4
shows, for the outputs of programs, an upper bound of about 68 bits on the
loss of Solomonoff induction: `log₂ 7` bits for every instruction of the
shortened program. Here, on 6 000 programs: **67.2 ± 0.8 bits**.

Three things in the released code are not what the paper says, and matter
to anyone who repeats this:

* *The Markov sources are not the ones of the text.* The text describes the
  context tree of Context Tree Weighting, in which the root splits on the
  last symbol. The released generator names a leaf by its path from the
  root and then looks for the shortest *suffix* of the past that is such a
  name, so that the first split is matched with the oldest symbol of the
  suffix. Some pasts then match several leaves and some none; the result is
  still a Markov source of order at most 24, but not one for which Context
  Tree Weighting is the Bayes mixture. On the source of the text, the same
  predictor has a regret of 9.02 ± 0.10 bits. The paper's 8.3 is therefore
  the released generator's, and that is the one used here (`voms`; the
  other is `voms-text`).
* *The released training loop does not train* on a source without a mask:
  its default mask marks every position as one to skip. The driver passes
  its own mask, which skips only what comes after the end of an output.
* *The released generator of programs* draws a program of 100 instructions
  beforehand. The paper's text, and the program lengths of its Figure 10,
  describe programs drawn as they run, without that limit. The port follows
  the text, and the bound above agrees with the paper's.

## 5. Results

Every number is a mean over the test sequences, and ± is one standard error.
For the network trained here, a number without ± is the mean over its seeds
(four on the classes, two on each of the other sources); each seed has a
standard error like those of the rows around it. Two predictors on one test
set are closer to each other than those errors suggest, because a sequence
that is hard for one is hard for the other: where it matters, the text gives
the mean of the differences *sequence by sequence*, with its own standard
error. Those differences are in `paired.md`, and the tables of every
predictor on every test set, class by class, with the curves along the
sequence, next to it in `bench/neural/results/scores`.

### 5.1 At the length of training

The regret after 256 symbols, in bits. For the outputs of programs it is the
regret on the whole output, which is about 75 symbols long on average.

| | the classes | programs, 2 symbols | programs, 17 symbols | Markov sources |
|---|--:|--:|--:|--:|
| a uniform guess | 256.0 | 75.0 | 296.5 | 120.4 |
| **not trained** | | | | |
| LZP | 112.8 ± 1.0 | 16.2 ± 0.2 | 41.6 ± 0.7 | 29.6 ± 0.2 |
| LZP and Berlekamp-Massey, mixed | 96.2 ± 0.9 | 16.4 ± 0.2 | 39.5 ± 0.6 | 30.4 ± 0.2 |
| the four without P³, mixed | 93.0 ± 0.8 | 16.2 ± 0.2 | 39.1 ± 0.6 | 28.1 ± 0.3 |
| the five, mixed | **91.3 ± 0.8** | 15.5 ± 0.2 | 37.8 ± 0.6 | 27.8 ± 0.3 |
| Context Tree Weighting | 117.1 ± 1.0 | 13.5 ± 0.2 | | **8.4 ± 0.1** |
| **trained here**, an hour of one core | | | | |
| Transformer S, 8 000 steps: the mean of its seeds | 110.5 | **11.3** | **23.8** | 9.7 |
| *the lowest and the highest of its seeds* | *107.4, 113.9* | *11.2, 11.4* | *23.1, 24.5* | *9.7, 9.7* |
| **trained here**, two hours | | | | |
| Transformer S, 16 000 steps | 106.3 ± 1.1 | | | |
| **trained by the paper**, 500 000 steps | | | | |
| Transformer S | | | ≈ 31 | ≈ 9.8 |
| Transformer M | | | ≈ 27 | ≈ 8.6 |
| Transformer L | | | ≈ 26 | ≈ 8.3 |

![The regret after 256 symbols on the four sources](figures/neural-regret.png)

Three sources, three answers.

* **On the classes the predictors that are not trained are ahead.** The
  mixture of the five loses 91.3 bits and the network, after its hour,
  110.5: about where LZP is on its own (112.8), and ahead of Context Tree
  Weighting (117.1). After two hours it loses 106.3. §5.2 says where the 19
  bits come from.
* **On the outputs of programs the network is ahead**: 11.3 bits against
  15.5 on two symbols, 23.8 against 37.8 on seventeen. It is ahead in bits
  more than in guesses: on seventeen symbols it makes 5.3 mistakes per
  sequence, the mixture 5.7 and the vote 5.6 (§5.3).
* **On the Markov sources the predictors of the crate are far behind**: 27.8
  bits against 9.7 for the network and 8.4 for Context Tree Weighting, which
  is the optimal predictor there and needs no training either.

The network is ahead where the source is a law on short or random
sequences, which is what its training gives it, and behind where the
sequence has a structure that one of the algorithms is made to find. The
two cheapest algorithms together, LZP and Berlekamp-Massey, are within five
bits of the five on every source.

### 5.2 The classes, one by one

The regret after 256 symbols, in bits, on the sequences of each class
(about 1 000 of each; the standard errors are between 0.4 and 4 bits).

| | all | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|--:|--:|--:|--:|--:|--:|--:|
| LZP | 112.8 | 64.9 | 62.3 | 84.6 | 145.1 | 144.2 | 177.9 |
| TP(2) | 183.3 | 217.1 | 157.7 | 136.5 | 173.3 | 211.7 | 200.7 |
| TP(3) | 183.8 | 222.8 | 162.6 | 136.5 | 175.4 | 216.4 | 186.3 |
| P³({2, 3}) | 178.2 | 210.0 | 169.7 | 136.2 | 180.2 | 207.2 | 162.9 |
| Berlekamp-Massey | 141.0 | 89.4 | 122.6 | 147.3 | 203.2 | **41.0** | 246.7 |
| the vote of the five | 95.6 | 73.2 | 68.5 | 87.5 | 143.1 | 46.5 | 156.3 |
| LZP and Berlekamp-Massey, mixed | 96.2 | 65.7 | 63.3 | 85.4 | 144.9 | 41.5 | 178.9 |
| the four without P³, mixed | 93.0 | 66.6 | 63.9 | 84.7 | 139.1 | 42.4 | 163.0 |
| the five, mixed | **91.3** | 66.9 | 64.2 | 84.6 | 139.1 | 42.7 | **151.7** |
| Context Tree Weighting | 117.1 | 98.2 | 54.6 | 73.4 | 139.1 | 161.4 | 176.1 |
| Transformer S, 8 000 steps: the mean of four seeds | 110.5 | 67.6 | 46.5 | 72.5 | 140.3 | 160.3 | 177.5 |
| *the lowest of its seeds* | *107.4* | *60.3* | *45.5* | *71.5* | *138.2* | *154.3* | *175.1* |
| *the highest of its seeds* | *113.9* | *75.4* | *47.4* | *73.5* | *142.3* | *166.5* | *180.2* |
| Transformer S, 16 000 steps | 106.3 | **57.9** | **43.6** | **70.2** | **136.9** | 154.0 | 177.2 |
| *what there is to learn, at most* | | *38.5* | *20.7* | *38.5* | *86* | *20.9* | |

![The classes one by one](figures/neural-families.png)

**After an hour the network is where LZP is, by another road.** It is ahead
of every predictor of the crate on Sturmian sequences (46.5 bits against
62.3) and on morphic ones (72.5 against 84.6), and level with the best of
them on automatic ones (140.3 against 139.1). On periodic sequences it is
near LZP, and this is where its seeds differ most: 60.3 to 75.4 bits,
against 64.9. It is far behind where the structure is not a repetition: on
zipline sequences (177.5 against 151.7 for the mixture) and above all on
shift registers, where Berlekamp-Massey loses 41.0 bits and the network
160.3. On four classes of six its losses are those of Context Tree
Weighting to within two bits, which is what one would expect of a small
network that has learnt to predict from the contexts it has seen: neither
has anything for a shift register of order 16, whose output does not repeat
within 256 symbols.

**A second hour improves what the network already had.** After 16 000 steps
it loses 57.9 bits on periodic sequences, 43.6 on Sturmian ones, 70.2 on
morphic ones and 136.9 on automatic ones: less than every network of one
hour, and less than every predictor of the crate, on four classes of six.
The margin is small on the automatic sequences, and it is there: 2.2 ± 0.6
bits less than the mixture, sequence by sequence. On shift registers (154.0)
it is level with the best network of one hour (154.3), on zipline sequences
(177.2) behind the best (175.1), and on both as far as they are from
Berlekamp-Massey (41.0) and from the mixture (151.7).

**The mixture is ahead because of two classes.** Without the shift registers
the network loses 100.5 bits after its hour (98.0 to 103.4 from seed to
seed: two seeds ahead of the mixture and two behind) and 96.8 after two, and
the mixture 101.0. The 19 bits between the two on the whole test set are the
shift registers (118 bits, on a sixth of the sequences) and the zipline
sequences (26 bits), less what the network gains on Sturmian and morphic
sequences (18 and 12 bits).

**Nobody is near the best possible.** No predictor can lose less, on
average, than the entropy of the sequence: the number of bits it takes to
say which sequence was drawn, which is at most the number of bits that the
sampler draws. A periodic sequence is its period, one of 64, and its
pattern: 6 + 32.5 = 38.5 bits on average. A shift register is its order, its
taps and its state: 20.9 bits. There are 1.7 million mechanical words of 256
letters, so a Sturmian sequence carries at most 20.7 bits. A morphism on 2
to 8 letters, with the lengths of its images and its map to bits, is 38.5
bits on average, and a uniform one on 2 to 16 letters is 86. (For a zipline
program the count says nothing: most of the program is not seen in 256
symbols.) The best predictor of the table loses 1.6 to 2.3 times that, class
by class. A predictor that knew the law of the source would lose only that,
and a network trained long enough on the source is, in the paper's argument,
an approximation of such a predictor. So there is room below the predictors
of the crate *on sequences drawn from this law, at this length*, and an hour
of training of the smallest network has found some of it on two classes. How
much of it a larger network trained for longer finds is the first thing a
GPU would tell (§7).

### 5.3 The paper's sources, against the paper's networks

**Outputs of programs, 17 symbols**: the paper's main benchmark. The
values of the paper are read off its Figure 4, to about a bit.

| predictor | trained | regret, bits | mistakes per sequence |
|---|---|--:|--:|
| a uniform guess | | 296.5 | |
| TP(3) | no | 76.7 ± 1.7 | 12.3 |
| TP(2) | no | 75.1 ± 1.5 | 11.8 |
| *the paper's bound on Solomonoff induction* | | *67.2 ± 0.8* | |
| P³({2, 3}) | no | 57.0 ± 1.3 | 9.2 |
| Berlekamp-Massey | no | 56.5 ± 1.1 | 9.6 |
| RNN S, Stack-RNN S | by the paper | ≈ 52 | |
| Tape-RNN S | by the paper | ≈ 46 | |
| LZP | no | 41.6 ± 0.7 | 6.6 |
| LSTM S | by the paper | ≈ 41 | |
| the vote of the five | no | 39.8 ± 0.7 | 5.6 |
| LZP and Berlekamp-Massey, mixed | no | 39.5 ± 0.6 | 5.8 |
| the five, mixed | no | 37.8 ± 0.6 | 5.7 |
| Transformer S | by the paper, 500 000 steps | ≈ 31 | |
| Transformer M | by the paper | ≈ 27 | |
| Transformer L | by the paper | ≈ 26 | |
| Transformer S | here, 8 000 steps: the mean of two seeds | 23.8 | 5.3 |

LZP, which has never seen the output of a program, is level with the
paper's small LSTM and ahead of its other small recurrent networks (its
large ones lose 27 to 28 bits); the mixture loses a fifth more than the
paper's Transformer S and 45% more than its Transformer L.

**The network trained here loses 23.8 bits, 14 fewer than the mixture**:
24.5 ± 0.6 from one seed and 23.1 ± 0.5 from the other. It is level with the
mixture after a quarter of an hour of training (§5.4). In guesses the two
stay close after the hour: 5.5 and 5.1 mistakes per sequence for the two
seeds, 5.7 for the mixture and 5.6 for the vote; sequence by sequence, the
seeds make 0.2 ± 0.1 and 0.6 ± 0.1 fewer than the mixture. Nearly all of the
14 bits are gained on the first 64 symbols, where the network loses 20.0
bits and the mixture 33.4, and almost half of them on the first eight, where
each seed loses 10.8 bits and the mixture 17.0. From symbol 65 on the seeds
lose 4.3 and 3.2 bits and the mixture 4.4, and the network makes more
mistakes than the mixture: 0.8 and 0.6 against 0.35.

What the algorithms lose, they lose at the start. Of LZP's 41.6 bits, 26.5
are lost on the first 16 symbols and 37.0 on the first 64; of its 6.6
mistakes, 4.7 and 6.2. And most outputs are short: half of them have 13
symbols or fewer, a fifth repeat one symbol, and 62% begin with the symbol
0. A network that has seen millions of outputs knows this before the first
symbol. A predictor that starts from nothing pays for it on every sequence,
and nothing that comes later gives it back. This is the prior that the
paper's training is meant to give, and it is what the training gave here:
much better odds on the first symbols, and guesses that are a little better.

**That the network trained here is below the paper's Transformer L** should
not be read as a better network. Its number is checked from two sides: for
the first seed the released training code reports a loss of 24.8 bits on the
fresh batches of its last hundred steps, and the harness finds 24.5 ± 0.6
for the saved network on the test set (§6); for the second seed, 23.2 and
23.1 ± 0.5. What is not known is how the paper's figure was made. It is read
to about a bit. It does not say how a program that prints nothing is
counted: there are 403 of them in the 6 000 here, each with a regret of
zero, and without them the first seed would lose 26.3 bits. (The bound on
Solomonoff induction would then be 72.0 bits where the paper shows about 68,
so the paper seems to count them as is done here.)
And the paper's rate of learning, 10⁻⁴ throughout, is one at which the
small network learns slowly (§5.4). On the Markov sources, where every
sequence has its 256 symbols, the same network trained in the same way lands
where the paper's does: 9.7 bits against about 9.8. So the comparison to
rely on for this source is the one inside this document, on one test set
with one way of counting: 23.8 bits against 37.8.

The paper's *accuracy* cannot be compared. Its figure shows 0.96 to 0.98 for
its networks, without saying how the positions after the end of an output
are counted. Counted as right, LZP's 6.6 mistakes in 256 positions would be
0.974; counted out, they are 0.910. The regret has no such doubt.

**Markov sources.** The values of the paper are read off its Figure 2, to
about half a bit.

| predictor | trained | regret, bits | right, % |
|---|---|--:|--:|
| a uniform guess | | 120.4 | |
| Berlekamp-Massey | no | 84.3 ± 0.7 | 60.1 |
| LZP and Berlekamp-Massey, mixed | no | 30.4 ± 0.2 | 77.9 |
| LZP | no | 29.6 ± 0.2 | 78.7 |
| the five, mixed | no | 27.8 ± 0.3 | 77.9 |
| RNN S | by the paper | ≈ 16.7 | |
| LSTM S | by the paper | ≈ 11.4 | |
| Transformer S | by the paper, 500 000 steps | ≈ 9.8 | |
| Transformer S | here, 8 000 steps: either of two seeds | 9.7 ± 0.1 | 81.6 |
| Transformer M | by the paper | ≈ 8.6 | |
| Context Tree Weighting | no | 8.4 ± 0.1 | 81.8 |
| Transformer L | by the paper | ≈ 8.3 | |
| *the source itself* | | *0* | *83.0* |

Here the predictors of the crate lose, and it is not close. Every symbol of
these sequences is drawn at random, the source itself is wrong 17% of the
time, and a predictor that looks for what has come before, exactly, has no
account of chance. The network trained here for an hour loses 9.7 bits, from
one seed as from the other: what the paper's Transformer S loses after its
500 000 steps, and 1.3 bits more than Context Tree Weighting, which is the
best possible predictor for this source and is not trained either. The
network passes LZP and the mixture within five minutes of training (§5.4).
In guesses the distance is smaller than in bits: LZP is right 78.7% of the
time, the network 81.6%, the source itself 83.0%. This is the regime of
[NOISE.md](NOISE.md), at a rate of noise far above the ones studied there.

### 5.4 What training costs

**The rate.** The paper trains at a rate of 10⁻⁴ for 500 000 steps. In an
hour that rate goes nowhere. Six rates on the classes, each from the initial
parameters of the first seed; the loss on fresh sequences, in bits per
sequence, as the mean over a hundred steps of training:

| rate | after 1 000 steps | 2 000 | 3 000 |
|---|--:|--:|--:|
| 10⁻⁴, the paper's | 211.7 | 206.3 | 204.3 |
| 3·10⁻⁴ | 205.6 | 202.4 | 197.5 |
| 10⁻³ | 201.8 | 187.1 | 179.9 |
| 3·10⁻³ | 186.6 | 175.1 | 167.6 |
| 10⁻² | 161.7 | 154.7 | 147.4 |
| 3·10⁻² | 176.2 | | |

The fastest rate is the largest that still works, 10⁻². But at that rate the
network moves about from one step to the next: as saved after 1 000 steps it
loses 194.0 bits on the test set, where the hundred steps before it lose
161.7 on average. So the rate is kept at 10⁻² for 3 000 steps and then
falls, in a straight line, to zero at step 8 000. That schedule was chosen
on the classes and is used unchanged on the other sources.

A run of 8 000 steps sees a sixtieth of the sequences that a run of the
paper sees. It does not move the network a sixtieth as far: with Adam, a
step changes a parameter by about the rate, and the rates of a run add up to
50 in the paper (500 000 steps at 10⁻⁴) and to 55 here (3 000 steps at 10⁻²,
then 5 000 at half of it on average). That is a rough measure, and it is the
reason why an hour can be set against the paper's runs at all.

The fall matters more than the rate. For the first seed:

| regret on the test set, bits | the classes | Markov sources | programs, 2 symbols |
|---|--:|--:|--:|
| 0.003 throughout, after 6 000 steps | 160.8 ± 1.2 | 11.3 ± 0.2 | 14.6 ± 0.4 |
| 0.003 throughout, after 8 000 steps | 159.5 ± 1.2 | | |
| 0.01 then falling, after 6 000 steps | 119.4 ± 1.2 | 10.1 ± 0.1 | 11.6 ± 0.2 |
| 0.01 then falling, after 8 000 steps | 113.9 ± 1.2 | 9.7 ± 0.1 | 11.2 ± 0.2 |

![The regret of the network against the time spent training it](figures/neural-learning.png)

**When the network passes the predictors that are not trained.** Read from
the logs of training, which give the mean loss on the 12 800 fresh sequences
of every hundred steps; a level is passed at the first line from which the
mean of five lines stays below it (`bench/neural/results/scores/training.md`).
For every seed of the runs of an hour (the seeds are those of the last
paragraph of this section):

| the network passes → | LZP | the five, mixed | Context Tree Weighting |
|---|---|---|---|
| on the Markov sources, two seeds | after 3 and 4 minutes (400 and 500 steps) | 4 minutes (500 and 600 steps) | not within the hour |
| on programs, 2 symbols, two seeds | 8 and 10 minutes (1 100 and 1 300 steps) | 9 and 10 minutes (1 200 and 1 400 steps) | 17 and 33 minutes (2 300 and 4 500 steps) |
| on programs, 17 symbols, two seeds | 12 and 15 minutes (1 600 and 1 900 steps) | 13 and 15 minutes (1 800 and 2 000 steps) | |
| on the classes, four seeds | two of them, after 45 and 47 minutes (6 200 and 6 600 steps) | none | all four, after 30 to 55 minutes (4 300 to 7 200 steps) |

The minutes are those of one core, for the smallest network, on the way to
the end of a schedule made for an hour. With less than that to spend, the
predictors that are not trained are ahead on every source; they are ahead
with nothing to spend. On the classes the two seeds that do not pass LZP end
near it: on the test set one loses 0.5 ± 0.3 bits less than LZP, sequence by
sequence, and the other 1.1 ± 0.3 more. The run of two hours, whose rate
falls later, passes Context Tree Weighting after 62 minutes and LZP after
86; it does not pass the mixture either. An hour of a core is also what LZP
and Berlekamp-Massey together take to read 4.4 billion symbols (§5.7).

**What a step costs.** A step is 128 sequences of 256 symbols. On the four
cores, with nothing else running:

| size | parameters | seconds per step | of processor | 8 000 steps | the paper's 500 000 steps |
|---|--:|--:|--:|---|---|
| S | 6 498 | 0.18 | 0.51 | 1.1 core-hours | 71 core-hours: a day of this machine |
| M | 199 170 | 1.02 | 3.03 | 6.7 core-hours: 2.3 hours of this machine | 421 core-hours: 6 days |
| L | 4 733 442 | 6.12 | 19.80 | 44 core-hours: 14 hours | 2 750 core-hours: 35 days |

The runs of this document were made one to a core, an hour each. The paper
trains each of the three sizes from three seeds: about 9 700 core-hours for
one source on this hardware. That is why there is one size here.

**Other seeds, and a second hour.** How much of these numbers is the luck of
one run? Every run was made again from other initial parameters, on the same
sequences in the same order: three more times on the classes, once on each
of the other sources. And the run on the classes was made once for twice as
long: the rate 0.01 for 6 000 steps, then falling to zero at step 16 000.
The regret after 256 symbols on the test sets, in bits:

| | the classes | Markov sources | programs, 2 symbols | programs, 17 symbols |
|---|--:|--:|--:|--:|
| seed 0 | 113.9 ± 1.2 | 9.7 ± 0.1 | 11.2 ± 0.2 | 24.5 ± 0.6 |
| seed 1 | 107.4 ± 1.1 | 9.7 ± 0.1 | 11.4 ± 0.2 | 23.1 ± 0.5 |
| seed 2 | 112.3 ± 1.2 | | | |
| seed 3 | 108.4 ± 1.1 | | | |
| two hours, from the parameters of seed 0 | 106.3 ± 1.1 | | | |
| not trained: the five, mixed | 91.3 ± 0.8 | 27.8 ± 0.3 | 15.5 ± 0.2 | 37.8 ± 0.6 |

On the paper's sources the seeds agree: to 0.02 bits on the Markov sources,
0.2 on the outputs of programs with two symbols, 1.4 with seventeen. On the
classes they are 6.5 bits apart at the end, and were 25 apart in the middle
of training (147, 122, 134 and 123 bits in the logs at step 3 000). What is
left of that at the end is mostly the periodic sequences and the shift
registers, on which the seeds lose from 60.3 to 75.4 bits and from 154.3 to
166.5 (§5.2). No seed comes near the mixture: the best of the four is 16
bits behind it.

The second hour gains 7.6 bits on the hour from the same initial parameters,
4.2 on the mean of the four seeds, and 1.1 ± 0.1 on the best of them,
sequence by sequence: the luck of a seed is worth about as much as an hour.
Against the best seed, all of the gain is on the four classes that the
network already predicted well (§5.2): 1.3 to 2.4 bits on each of them, and
nothing on the shift registers and on the zipline sequences. So the hour is
not where the small network stops, and these runs do not say where it does.

### 5.5 Off its source

A network that is trained on a source is a predictor for that source. Every
network for two symbols was run on the test sets of the other two sources.
The regret after 256 symbols, in bits; for the networks, the mean over the
seeds:

| trained on ↓, tested on → | the classes | Markov sources | programs, 2 symbols |
|---|--:|--:|--:|
| the classes, four seeds | *110.5* | 32.4 | 17.3 |
| Markov sources, two seeds | 154.4 | *9.7* | 14.9 |
| outputs of programs, two seeds | 184.4 | 53.2 | *11.3* |
| not trained: the five, mixed | 91.3 ± 0.8 | 27.8 ± 0.3 | 15.5 ± 0.2 |
| not trained: Context Tree Weighting | 117.1 ± 1.0 | 8.4 ± 0.1 | 13.5 ± 0.2 |
| a uniform guess | 256.0 | 120.4 | 75.0 |

Off its source, a network is worse than the mixture in five cases of six
(the exception: trained on the Markov sources, tested on the outputs of
programs, 14.9 against 15.5) and worse than Context Tree Weighting in all
six. It is so for every seed, by a clear margin except for one of the four
networks of the classes on the outputs of programs (0.3 ± 0.2 bits more than
the mixture, sequence by sequence). The network trained on the outputs of
programs, which is the one that the paper's argument makes a candidate for a
universal predictor, is the worst of the three away from home: 184.4 bits on
the classes, where LZP loses 112.8, and 53.2 on the Markov sources, where
LZP loses 29.6. It is also the one whose seeds differ most there: 175.6 and
193.2 bits on the classes, 50.2 and 56.2 on the Markov sources, from two
networks that are 0.2 bits apart on their own source. Training on a source
does not settle what a network does elsewhere.

The paper makes this experiment in one direction, from the outputs of
programs with two symbols to the Markov sources, and finds that the transfer
improves with the size of the network. Read off its Figure 5: about 70, 65
and 44 bits for its Transformers S, M and L, and 48, 41 and 34 for its
LSTMs, on the scale of this document (in that figure a uniform guess is at
about 120 bits and Context Tree Weighting at about 8; here they are at 120.4
and 8.4). The 53.2 bits of the network trained here are in that range. LZP,
which is trained on nothing, loses 29.6 bits on such sequences and the
mixture 27.8: less than every network of that figure, the largest included.

### 5.6 Beyond the length of training

The paper tests its networks on sequences of 1 024 symbols, four times the
length of training, and its Transformers get worse there: on the outputs of
programs its Transformer L goes from about 26 bits to between 60 and 70,
where its recurrent networks of the same size stay between 30 and 33 (its
Figure 4).

A network can be run on a long sequence in two ways. *The whole sequence at
once*, as the paper does: the network then reads positions that it has never
seen. *Through a window*: the sequence is read in pieces of 256 symbols that
overlap by half, and every symbol after the first 256 is predicted from the
128 to 255 symbols before it. That is what one does with a network that was
trained at one length, and it costs twice the time. (A window that moved one
symbol at a time would cost 128 times as much and gain a few bits of the 357
below: within the second half of a piece, the network of the first seed
loses 0.37 bits per symbol at the start and 0.34 at the end.)

The regret after 1 024 symbols, in bits, on 2 000 sequences of each source:

| | the classes | programs, 2 symbols | programs, 17 symbols | Markov sources |
|---|--:|--:|--:|--:|
| a uniform guess | 1 024.0 | 270.8 | 1 123.4 | 484.6 |
| LZP | 258.5 ± 5.8 | 23.6 ± 0.6 | 62.9 ± 2.1 | 89.3 ± 1.4 |
| LZP and Berlekamp-Massey, mixed | 205.0 ± 4.6 | | | |
| the four without P³, mixed | 195.9 ± 4.4 | | | |
| the five, mixed | **181.0 ± 3.7** | 22.6 ± 0.6 | 58.2 ± 1.9 | 85.8 ± 1.4 |
| Context Tree Weighting | 282.7 ± 6.3 | **18.6 ± 0.5** | | **12.2 ± 0.3** |
| Transformer S, the whole sequence at once (the first seed) | 959.0 ± 9.6 | 112.0 ± 5.9 | 158.6 ± 9.3 | 63.3 ± 2.5 |
| Transformer S, through a window: the mean of its seeds | 356.8 | 20.1 | 55.1 | 24.5 |
| *the lowest and the highest of its seeds* | *344.9, 370.0* | *19.9, 20.3* | *51.0, 59.2* | *24.5, 24.5* |
| Transformer S of two hours, through a window | 338.2 ± 7.8 | | | |
| *after 256 symbols of the same sequences:* | | | | |
| *the five, mixed* | *90.5* | *18.1* | *44.3* | *28.0* |
| *Transformer S* | *109.5* | *14.1* | *30.0* | *9.7* |

![The regret along sequences longer than those of training](figures/neural-length.png)

**Read whole, the network collapses**, as in the paper. On the second half
of the sequences of the classes it loses 1.15 bits per symbol, which is more
than a uniform guess loses, and is wrong 38% of the time. (Only the network
of the first seed was run in this way.)

**Through a window it stops learning, and the algorithms do not.** On the
classes, bits lost per symbol on each stretch of the sequence:

| symbols | 1 to 32 | 33 to 64 | 65 to 128 | 129 to 256 | 257 to 512 | 513 to 1 024 | wrong guesses on the last stretch |
|---|--:|--:|--:|--:|--:|--:|--:|
| LZP | 0.83 | 0.57 | 0.41 | 0.32 | 0.24 | 0.17 | 4.7% |
| the five, mixed | 0.81 | 0.48 | 0.31 | 0.23 | 0.15 | 0.10 | 1.6% |
| Context Tree Weighting | 0.78 | 0.58 | 0.45 | 0.34 | 0.26 | 0.20 | 6.5% |
| Transformer S, through a window, four seeds | 0.76 | 0.52 | 0.40 | 0.34 | 0.33 | 0.32 | 10.5% |
| Transformer S of two hours, through a window | 0.76 | 0.51 | 0.38 | 0.32 | 0.31 | 0.30 | 10.1% |
| Transformer S, the whole sequence (the first seed) | 0.76 | 0.53 | 0.42 | 0.35 | 1.00 | 1.15 | 38.3% |

The network starts ahead of everything, on the first 32 symbols. From the
length of its window on, it loses a third of a bit per symbol and goes on
losing it: what it has learnt is what 128 to 255 symbols of context are
worth, and that is what it gets. The algorithms go on learning the
sequence. After 1 024 symbols the mixture has lost 181 bits and the network
357; the network was 19 bits behind at 256 symbols, and is 176 behind. The
second hour of training does not change this: 338 bits.

**On the paper's sources.** On the Markov sources the network through its
window (24.5 bits) stays far ahead of the mixture (85.8), and Context Tree
Weighting (12.2) ahead of both: the algorithms have no account of chance at
any length. On the outputs of programs, the lead that the network had at 256
symbols is nearly gone at 1 024. With 17 symbols it was 14 bits ahead after
256 symbols and is 3 ahead after 1 024: its two seeds have lost 51.0 ± 2.9
and 59.2 ± 3.5 bits and the mixture 58.2 ± 1.9. Sequence by sequence, one
seed is 7.1 ± 1.9 bits ahead of the mixture and the other 1.0 ± 2.5 behind
it, and the network has made 10.7 mistakes where the mixture has made 7.8.
With two symbols it keeps 2.5 bits of its lead (20.1 against 22.6; 2.6 ± 0.6
and 2.2 ± 0.8 for the two seeds, sequence by sequence) and makes more
mistakes (6.3 against 5.6). For these test sets the programs run for 4 000
steps and print more, which is why the regret at 256 symbols is 30.0 and
44.3 bits here and 23.8 and 37.8 in §5.1. The paper does not say how long
its programs run for sequences of 1 024 symbols; its recurrent networks lose
30 to 33 bits on them, a few bits more than on 256, so its numbers at this
length cannot be set against these.

**Further out, on the classes**: 300 sequences of 8 192 symbols, 32 times
the length of training. The regret in bits:

| after | 256 symbols | 1 024 | 4 096 | 8 192 | wrong guesses on symbols 4 097 to 8 192 |
|---|--:|--:|--:|--:|--:|
| LZP | 106 ± 4 | 238 ± 14 | 474 ± 38 | 656 ± 59 | 1.0% |
| LZP and Berlekamp-Massey, mixed | 91 ± 4 | 194 ± 11 | 382 ± 28 | 528 ± 42 | 0.5% |
| the four without P³, mixed | 88 ± 4 | 186 ± 11 | 366 ± 27 | 509 ± 41 | 0.5% |
| the five, mixed | 87 ± 4 | 172 ± 9 | 301 ± 19 | **389 ± 24** | 0.2% |
| Context Tree Weighting | 110 ± 5 | 266 ± 16 | 597 ± 43 | 894 ± 71 | 2.2% |
| Transformer S, through a window: the mean of four seeds | 104 | 339 | 1 225 | 2 360 | 9.1% |
| *the lowest and the highest of its seeds* | *102, 107* | *328, 351* | *1 182, 1 273* | *2 273, 2 456* | *8.9%, 9.3%* |
| Transformer S of two hours, through a window | 100 ± 5 | 321 ± 20 | 1 153 ± 77 | 2 217 ± 151 | 8.6% |

and class by class after 8 192 symbols (about 50 sequences of each):

| | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|--:|--:|--:|--:|--:|--:|
| LZP | 141 | 228 | 311 | 898 | 880 | 1 578 |
| the five, mixed | 143 | 230 | 286 | 868 | 93 | 743 |
| Context Tree Weighting | 166 | 521 | 457 | 1 044 | 1 482 | 1 780 |
| Transformer S, through a window, four seeds | 791 | 1 077 | 1 493 | 3 738 | 4 183 | 3 071 |

On the second half of these sequences the mixture is wrong once in 500
symbols and the network once in 11. The network is behind on every class,
Sturmian sequences included, on which it was the best predictor at 256
symbols. P³, which is slow, earns its place here: it halves the loss on the
zipline sequences, the class it is made for.

This is the mistake bound at work. On a sequence of its class a predictor of
the crate makes a number of mistakes that the papers bound by a slowly
growing function of the length, because it keeps the whole past. A predictor
that sees the last `w` symbols is in another position. If it stopped making
mistakes, each block of `w` symbols would decide the next symbol, and the
sequence would be periodic from there on. And on a sequence in which every
block comes back within a bounded distance, as in a Sturmian sequence or in
the fixed point of a primitive morphism, it goes on making mistakes at a
positive rate: for every `w` there is a block of `w` symbols that is
followed by 0 in some places and by 1 in others (Morse and Hedlund), and
both come back for ever. No training removes that floor. It is a low one: on
a Sturmian sequence, at most about one mistake in `w` symbols. The one
mistake in 11 symbols that is measured here is far above it: that is what
this network has learnt in an hour, and a larger network trained for longer
would do better (§7). But the rate of a network behind a window stops
falling at the length of the window, and the rate of the algorithms goes on
falling.

### 5.7 The time of a symbol

What a symbol costs once the predictor is there, in microseconds of one
processor core, on sequences of the classes and on a machine that does
nothing else (`timing.*` in `bench/neural/results/scores`):

| | 256 symbols | 1 024 | 8 192 |
|---|--:|--:|--:|
| LZP | 0.65 | 0.64 | 0.69 |
| Berlekamp-Massey | 0.12 | 0.33 | 2.4 |
| LZP and Berlekamp-Massey, mixed | 0.81 | 0.97 | 3.3 |
| TP(3) | 0.72 | 2.0 | 35 |
| TP(2) | 0.92 | 2.4 | 51 |
| the four without P³, mixed | 2.4 | 5.4 | 89 |
| P³({2, 3}) | 102 | 64 | 359 |
| the five, mixed | 104 | 69 | 448 |
| the vote of the five | 108 | 72 | 463 |
| Transformer S | 4.5 | | 6.8, through a window |
| Transformer M | 27 | | |
| Transformer L | 181 | | |
| Context Tree Weighting, the paper's code | 155 | | 112 |

The predictors of the crate are run on one thread, one symbol at a time: the
prediction, then the symbol. The time of a mixture is the sum of the times
of its parts. A network is run by the released code on 32 sequences at once,
each of them whole, so that all the predictions for a sequence come out of
one pass. That is the cheapest way to run it: used one symbol at a time, a
network needs a cache of what it has computed to cost the same. Its time is
the processor time of all the threads it uses (by the clock, on the four
cores, S takes 1.8 µs per symbol), and its parameters are not trained,
which changes nothing to the time. Beyond 256 symbols it reads through a
window. The time of Context Tree Weighting is that of the paper's code,
which is written in Python, and says little about the algorithm.

**LZP and Berlekamp-Massey together cost a fifth of the smallest network**
at the length of training: 0.81 µs against 4.5, for 96.2 bits against 110.5
on the classes. On sequences of 8 192 symbols they cost half of it, 3.3 µs
against 6.8, for 528 bits against 2 360 (§5.6). The larger networks cost 6
and 40 times what the small one costs.

**The hour of training has no counterpart on the other side.** It is the
time in which LZP and Berlekamp-Massey read 4.4 billion symbols: 17 million
sequences of 256. Against the five, which cost 104 µs per symbol, a network
of 4.5 µs has paid for its hour after 36 million symbols, where it predicts
as well as they do.

**The slow predictors are slow where they lose.** P³ is nearly all of the
cost of the five, and TP is cheap on short sequences only. Class by class,
on 12 sequences of 8 192 symbols of each class, in microseconds per symbol:

| | periodic | Sturmian | morphic | automatic | shift registers | zipline |
|---|--:|--:|--:|--:|--:|--:|
| LZP | 0.6 | 0.5 | 0.5 | 0.7 | 1.1 | 1.1 |
| Berlekamp-Massey | 0.06 | 2.3 | 3.0 | 4.0 | 0.02 | 5.6 |
| TP(2) | 2.0 | 1.2 | 43 | 52 | 185 | 73 |
| TP(3) | 2.0 | 1.1 | 38 | 48 | 139 | 38 |
| P³({2, 3}) | 284 | 92 | 389 | 120 | 1 605 | 16 |

LZP costs about the same everywhere. Berlekamp-Massey is almost free on the
two classes that it predicts and grows with the sequence on the others,
where its register does. P³ costs 16 µs per symbol on the zipline sequences,
the class it is made for, and 1.6 milliseconds on shift registers, which it
does not predict; TP(2) costs 185 µs there. An expert that is losing is the
one that costs, and the mixture pays for it on every symbol: this is the
first item of what is next in the [README](README.md#next), and on long
sequences it decides the time of the five.

## 6. How it is checked

**The sources** (`bench/src/sources.rs`, 14 tests). The machine is run on
written programs whose output, shortened form and number of steps are known.
In a context tree exactly one context ends every history, and the released
reading of the tree differs from it where §4 says. Trees have the law of the
prior, a Markov source follows its probabilities, and the probabilities of
the leaves follow the arcsine law. Every class is what it says: a periodic
sequence has its period, a shift register satisfies its recurrence,
mechanical words are the characteristic words of the crate, automatic and
morphic sequences are fixed points of their morphisms. A stream and a test
set hold the same sequences, and every source gives the same sequence again,
and its continuation when asked for more.

**The ports, against the released code** (`bench/neural/check.sh`): the
numbers of §4.

**The scoring** (`bench/src/regret.rs`, 7 tests). The plain code costs what
coding the mistakes costs. Forgetting pays when the mistakes come early, and
costs at most 2 bits otherwise. The probabilities of every code and of the
mixture sum to one at every step. Against a random source the regret is the
divergence between the two distributions, zero for the source itself. A
program that writes its probabilities to files is read back and scored like
the others.

**From end to end**, three numbers come out of independent paths and agree:

* Context Tree Weighting on the Markov sources, 8.37 ± 0.09 bits, against
  the paper's 8.3: the port of the source, the driver, the files and the
  regret against a random source are all in that number.
* The bound on Solomonoff induction, 67.2 ± 0.8 bits against the paper's 68:
  the port of the machine and of the shortening of programs.
* The loss that the released training code reports on its fresh batches,
  against the loss of the saved network on the test set, computed by the
  harness from the probabilities that the driver wrote: on the classes 114.6
  bits against 113.9 ± 1.2, on the outputs of programs 11.3 against 11.2 ±
  0.2 with two symbols and 24.8 against 24.5 ± 0.6 with seventeen. It is so
  for every other run: 108.2 against 107.4, 113.0 against 112.3 and 109.1
  against 108.4 for the other seeds on the classes, 105.8 against 106.3 for
  the run of two hours, 11.5 against 11.4 and 23.2 against 23.1 for the
  second seeds on the outputs of programs. The training code and the scoring
  share nothing but the parameters of the network. (On the Markov sources
  the log holds a log-loss, 145.6 bits, of which the entropy of the source
  is 135.6 ± 1.0 as estimated on the test set: 10.1 ± 1.0 against 9.7 ± 0.1,
  which is no sharp check.) The two disagree in one place, after 1 000 steps
  on the classes, 161.7 bits in the log and 194.0 on the test set, and that
  is the network moving about at the rate of 0.01: started again from the
  parameters saved at that step, it loses 193 bits on its next batch, and
  between 148 and 193 on each of the forty that follow.

**What is not checked.** There are four seeds on the classes and two on each
of the other sources, where the paper has three for each of its networks,
and the run of two hours is a single one. The seeds differ in the initial
parameters only: all of them see the same sequences in the same order. The
paper's values are read off its figures, to about half a bit for the Markov
sources and a bit for the outputs of programs. And the accuracy on the
outputs of programs cannot be compared with the paper's (§5.3).

## 7. What is open

**What these runs do not show.** They are runs of the paper's smallest
network, for an hour of one core.

* *Size.* The paper's M and L have 30 and 730 times the parameters of S. On
  the paper's sources, after 500 000 steps, they gain between a tenth and a
  sixth on S: 9.8, 8.6 and 8.3 bits on the Markov sources, 31, 27 and 26 on
  the outputs of programs. On the classes nothing is known, and there is
  room: where the entropy can be bounded, the best predictor of §5.2 loses
  about twice the entropy.
* *Time.* A second hour gains 1 to 8 bits on the classes, according to the
  seed it is compared with (§5.4). The paper trains sixty times longer than
  the hour, and where the small network stops is not known.
* *What a network can learn.* On shift registers and on zipline sequences
  the small network is where a predictor is that looks for repetitions, and
  a second hour does not take it past the best network of one hour. Whether
  a larger one learns to solve a linear system over two elements in the last
  32 symbols, or to follow a zipline program, is not known. Nor is how close
  to its floor a network comes behind a window (§5.6).
* *Other networks.* The paper finds its LSTMs better than its Transformers
  beyond the length of training. None was run here.
* *Other sources.* The paper's tasks of the Chomsky hierarchy were left out,
  and the OEIS is put off.
* *The paper's numbers* are read off its figures, and one of them, on the
  outputs of programs with 17 symbols, is not reproduced: the network
  trained here is below it (§5.3).

**What a GPU would settle**, in the order in which it matters:

1. *The paper's protocol on the classes*: S, M and L for 500 000 steps, from
   three seeds, with a rate chosen for each size. Does a Transformer go
   below the mixture at 256 symbols, and how much of the room down to the
   entropy does it take? This is the claim that cannot be made without one,
   in either direction: a run of M is 421 core-hours on this hardware and a
   run of L 2 750.
2. *The same networks on 1 024 and 8 192 symbols*, through a window, and an
   LSTM: how far does the rate behind the window come down?
3. *The outputs of programs with 17 symbols at the paper's scale*, to settle
   why the number here is below the paper's.
4. Then the tasks of the Chomsky hierarchy, and the OEIS.

**What can be done without one.** Two things, each of about a day of this
machine. Transformer S for the paper's 500 000 steps is 25 hours for one
run: that would say where the small network stops on the classes, and
whether the paper's number for it on 17 symbols comes out. Transformer M
for 8 000 steps is 2.3 hours for one run, so a night for a sweep of its rate
and a seed or two: that would say whether size helps at this number of
steps. Neither says what the larger networks do after 500 000 steps, and
Transformer L is out of reach here: 14 hours for 8 000 steps.


## 8. Reproducing

The drivers are set up as [`bench/drivers/README.md`](bench/drivers/README.md)
says: the released code in `bench/third_party/`, and a Python environment
with `jax`, `dm-haiku` and `optax`. Then, from `bench/`:

```bash
cargo build --release
```

```bash
neural/check.sh
```

```bash
neural/run.sh sets sweep train ctw predict score timing more paired figures
```

The stages can be run one at a time, and all but `sweep` and `train` only
make what is missing. `sweep` and `train` take about three hours on four
cores, and `more`, which trains the other seeds and the run twice as long,
two; `timing` wants the machine to itself. Without the stages that train,
`predict` and `more` use the parameters that are kept in
`bench/neural/results/checkpoints`: the networks of this document, as saved
after 1 000, 3 000, 6 000 and 8 000 steps, at the end for the other seeds,
and halfway and at the end for the run of two hours. `paired` needs the
files that `score` and `more` leave in the work directory.

The seeds are fixed: 1 for the streams of training data, 1000003 for the
test sets, and for the initial parameters of the network 0, then 1, 2 and 3
for the other seeds. The test sets, and so the tables of the crate's
predictors and of Context Tree Weighting, come out the same everywhere. A
network trained again may differ in its last digits on another machine or
another version of `jax`, and then drift.

| | |
|---|---|
| `bench/src/sources.rs`, `bench/src/regret.rs` | the sources and the scoring: `strpred-bench sample`, `strpred-bench regret` |
| `bench/drivers/python/transformer_deepmind.py` | trains and runs the released network |
| `bench/drivers/python/ctw_deepmind.py` | runs the released Context Tree Weighting |
| `bench/drivers/python/check_sources.py`, `bench/neural/check.sh` | the ports against the released code |
| `bench/neural/run.sh`, `bench/neural/figures.py` | the runs and the figures |
| `bench/neural/paired.py` | two predictors on one test set, sequence by sequence: `paired.md` in the tables |
| `bench/neural/results/train` | the logs of every training run |
| `bench/neural/results/scores` | every table: each predictor on each test set, class by class, with the curves along the sequence |
| `bench/neural/results/checkpoints` | the trained parameters |
