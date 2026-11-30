"""Next-symbol prediction by passive automata learning: the positions 0 .. t-1,
written in a base, are the words of a sample, the symbols at these positions
are their labels, and the RPNI state-merging algorithm of the AALpy library
(github.com/DES-Lab/AALpy) builds a Moore machine that agrees with the
sample. The guess for position t is the output of that machine on the digits
of t. This file only drives the library; it contains no learning algorithm.

usage: rpni_aalpy.py BASE ORDER RATIO < sequences > guesses

ORDER is "lsd" (least significant digit first) or "msd" (most significant
first); numbers are written without leading zeros, 0 being the empty word.
The machine is learned again whenever the past has grown by the factor RATIO
since it was last learned (RATIO = 1: before every guess).

Input, one sequence per line:   SIGMA N s_0 ... s_{N-1}
Output, two lines per sequence: g_0 ... g_{N-1}   (-1 where there is no guess)
                                # failures F
where F counts the positions after the first for which the machine has no
transition to follow or no output to give.
"""

import math
import sys

from aalpy.learning_algs import run_RPNI


def digits(i: int, base: int, order: str) -> tuple:
    out = []
    while i > 0:
        out.append(i % base)
        i //= base
    if order == "msd":
        out.reverse()
    return tuple(out)


def output(model, word: tuple) -> int:
    state = model.initial_state
    for d in word:
        state = state.transitions.get(d)
        if state is None:
            return -1
    # A state that no word of the sample ends in has no output.
    return -1 if state.output is None else state.output


def main() -> None:
    base, order, ratio = int(sys.argv[1]), sys.argv[2], float(sys.argv[3])
    assert order in ("lsd", "msd")
    for line in sys.stdin:
        fields = line.split()
        n = int(fields[1])
        x = [int(f) for f in fields[2:]]
        assert len(x) == n
        sample = [[digits(i, base, order), x[i]] for i in range(n)]
        guesses, failures, model, due = [], 0, None, 1
        for t in range(n):
            if t >= due:
                due = max(t + 1, math.ceil(t * ratio))
                model = run_RPNI(sample[:t], automaton_type="moore", algorithm="gsm",
                                 input_completeness="self_loop", print_info=False)
            guess = -1 if model is None else output(model, sample[t][0])
            failures += int(t > 0 and guess < 0)
            guesses.append(guess)
        sys.stdout.write(" ".join(map(str, guesses)) + "\n")
        sys.stdout.write(f"# failures {failures}\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
