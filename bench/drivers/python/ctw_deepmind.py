"""Next-symbol prediction with the context tree weighting of the code of
"Learning Universal Predictors" (Grau-Moya et al., arXiv:2401.14953):
models/ctw.py of github.com/google-deepmind/neural_networks_solomonoff_induction.
This file only drives that module; it contains no prediction algorithm.

The module is used online, as it is written to be used: CTWPredictor.update
goes through a sequence once and returns, for every position, the
distribution of the next symbol given the symbols before it, computed before
the tree is updated with that symbol. The guess is the symbol with the
largest probability, the smallest such symbol in a tie.

usage: ctw_deepmind.py THIRD_PARTY_DIR DEPTH < sequences > guesses
       ctw_deepmind.py THIRD_PARTY_DIR DEPTH OUT_PREFIX < sequences

THIRD_PARTY_DIR is the directory that holds the clone of the repository.
Input, one sequence per line:   SIGMA N s_0 ... s_{N-1}
Output, two lines per sequence: g_0 ... g_{N-1}   (g_0 is -1)
                                # bits B failures 0
where B is the log-loss in bits, log2(SIGMA) being charged for s_0.

With OUT_PREFIX, the probabilities are written instead, for `strpred-bench
regret`: one number per symbol of the input, in order, in three files of
raw little-endian numbers:

  OUT_PREFIX.lp    float32  natural logarithm of the probability given to s_t
  OUT_PREFIX.arg   uint8    the most probable symbol (the smallest one in a tie)
  OUT_PREFIX.odds  float32  natural logarithm of the odds given to the symbol 1
                            against the symbol 0 (SIGMA = 2 only)
  OUT_PREFIX.info  how long it took
"""

import math
import sys
import time

import numpy as np


def write_probabilities(third_party: str, depth: int, prefix: str) -> None:
    sys.path.insert(0, third_party)
    from neural_networks_solomonoff_induction.models import ctw

    started, cpu_started = time.time(), time.process_time()
    symbols = 0
    binary = True
    with open(prefix + ".lp", "wb") as lp, open(prefix + ".arg", "wb") as arg, open(prefix + ".odds", "wb") as odds:
        for line in sys.stdin:
            fields = line.split()
            sigma, n = int(fields[0]), int(fields[1])
            binary = binary and sigma == 2
            if n == 0:
                continue
            x = np.array(fields[2:], dtype=np.int64)
            assert len(x) == n
            one_hot = np.zeros((1, n, sigma), dtype=np.uint8)
            one_hot[0, np.arange(n), x] = 1
            predictor = ctw.CTWPredictor(depth=depth)
            log_probabilities = predictor.update(params={}, sequences=one_hot)[0][0]
            log_probabilities[np.arange(n), x].astype("<f4").tofile(lp)
            np.argmax(log_probabilities, axis=-1).astype(np.uint8).tofile(arg)
            if binary:
                (log_probabilities[:, 1] - log_probabilities[:, 0]).astype("<f4").tofile(odds)
            symbols += n
    if not binary:
        import os

        os.remove(prefix + ".odds")
    seconds, cpu_seconds = time.time() - started, time.process_time() - cpu_started
    with open(prefix + ".info", "w") as info:
        info.write(f"depth {depth}\nsymbols {symbols}\nseconds {seconds:.2f}\ncpu_seconds {cpu_seconds:.2f}\n")
    sys.stderr.write(f"ctw depth {depth}: {symbols} symbols in {seconds:.1f} s\n")


def main() -> None:
    third_party, depth = sys.argv[1], int(sys.argv[2])
    if len(sys.argv) > 3:
        write_probabilities(third_party, depth, sys.argv[3])
        return
    sys.path.insert(0, third_party)
    from neural_networks_solomonoff_induction.models import ctw

    for line in sys.stdin:
        fields = line.split()
        sigma, n = int(fields[0]), int(fields[1])
        x = np.array(fields[2:], dtype=np.int64)
        assert len(x) == n
        one_hot = np.zeros((1, n, sigma), dtype=np.uint8)
        one_hot[0, np.arange(n), x] = 1
        predictor = ctw.CTWPredictor(depth=depth)
        log_probabilities = predictor.update(params={}, sequences=one_hot)[0][0]
        guesses = np.argmax(log_probabilities, axis=-1)
        guesses[0] = -1
        bits = math.log2(sigma) - float(np.sum(log_probabilities[np.arange(1, n), x[1:]])) / math.log(2)
        sys.stdout.write(" ".join(map(str, guesses.tolist())) + "\n")
        sys.stdout.write(f"# bits {bits} failures 0\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
