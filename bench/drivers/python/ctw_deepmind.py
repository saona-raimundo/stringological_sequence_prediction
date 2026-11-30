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

THIRD_PARTY_DIR is the directory that holds the clone of the repository.
Input, one sequence per line:   SIGMA N s_0 ... s_{N-1}
Output, two lines per sequence: g_0 ... g_{N-1}   (g_0 is -1)
                                # bits B failures 0
where B is the log-loss in bits, log2(SIGMA) being charged for s_0.
"""

import math
import sys

import numpy as np


def main() -> None:
    third_party, depth = sys.argv[1], int(sys.argv[2])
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
