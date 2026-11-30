"""Next-symbol prediction with the Berlekamp-Massey algorithm of the galois
library (github.com/mhostetter/galois): the shortest linear feedback shift
register that produces the past is found, and the guess is its next output.
This file only drives the library; it contains no synthesis algorithm.

usage: berlekamp_massey.py RATIO < sequences > guesses

The alphabet size must be a prime power (the symbols are read as elements of
the field of that size). The register is computed again whenever the past
has grown by the factor RATIO since it was last computed (RATIO = 1: before
every guess; the library offers no incremental use, so that this costs a
time cubic in the length).

Input, one sequence per line:   SIGMA N s_0 ... s_{N-1}
Output, two lines per sequence: g_0 ... g_{N-1}   (g_0 is -1)
                                # failures 0
"""

import math
import sys

import galois
import numpy as np


def main() -> None:
    ratio = float(sys.argv[1])
    for line in sys.stdin:
        fields = line.split()
        sigma, n = int(fields[0]), int(fields[1])
        field = galois.GF(sigma)
        x = field([int(f) for f in fields[2:]])
        assert len(x) == n
        guesses, coefficients, due = [-1], None, 1
        for t in range(1, n):
            if t >= due:
                due = max(t + 1, math.ceil(t * ratio))
                # C(x) = 1 + a_1 x + ... + a_L x^L, with
                # s_t + a_1 s_{t-1} + ... + a_L s_{t-L} = 0.
                connection = galois.berlekamp_massey(x[:t], output="connection")
                coefficients = connection.coefficients(order="asc")[1:]
            length = len(coefficients)
            if length == 0 or length > t:
                guess = field(0)
            else:
                guess = -np.sum(coefficients * x[t - length:t][::-1])
            guesses.append(int(guess))
        sys.stdout.write(" ".join(map(str, guesses)) + "\n")
        sys.stdout.write("# failures 0\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
