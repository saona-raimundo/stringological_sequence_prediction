#!/usr/bin/env python3
"""Compares the harness's ports of two generators with the code they come from.

usage: check_sources.py THIRD_PARTY_DIR < traces

The generators are those of Grau-Moya et al., "Learning Universal Predictors"
(ICML 2024), as released in neural_networks_solomonoff_induction: the outputs
of random programs on BrainPhoque (data/utms.py) and variable-order Markov
sources (data/ctw_data_generator.py). The traces are the lines of
`strpred-bench sample --trace SOURCE SEED COUNT LENGTH`:

  utm ALPHABET MEMORY STEPS LIMIT | program as evaluated | shortened | status | output
  voms DEPTH released|text | PATH:THETA ... | symbols | probabilities of a 1

For a program, the released machine is run on the same instructions, drawn
one at a time as it asks for them: the program it evaluates, its output, its
status and the shortened program have to be the same. For a Markov source
"as released", the released lookup is asked for the probability at every step
of the same sequence; for one "as in the text" of the paper, the leaf is
found by walking the context tree from the last symbol backwards. The shapes
of the trees are compared with those of trees drawn by the released code.

Nothing here predicts anything.
"""
import sys

import numpy as np


def main():
    sys.path.insert(0, sys.argv[1])
    from neural_networks_solomonoff_induction.data import ctw_data_generator as ctw
    from neural_networks_solomonoff_induction.data import utms

    class Replay(utms.ProgramSampler):
        """Hands out the instructions of a program that was drawn elsewhere."""

        def __init__(self, instructions):
            super().__init__(rng=None)
            self._pending = list(instructions)

        def get_sample(self, program):
            return self._pending.pop(0)

        def program_ln_loss(self, program):
            return len(program) * np.log(len(self._tokens))

    failures = 0
    programs = {"count": 0, "printed": 0, "full": 0, "symbols": 0}
    sources = {"released": [0, 0], "text": [0, 0]}
    depths = {"released": [], "text": []}
    leaves = {"released": [], "text": []}
    for number, line in enumerate(sys.stdin, start=1):
        fields = line.rstrip("\n").split(" | ")
        head = fields[0].split()
        if head[0] == "utm":
            alphabet, memory, steps, limit = map(int, head[1:])
            program, short, status = fields[1], fields[2], fields[3]
            output = [int(c) for c in fields[4].split()]
            machine = utms.BrainPhoqueUTM(
                Replay(program.replace("{", "[")), alphabet_size=alphabet, shorten_program=True
            )
            try:
                result = machine.run_program(
                    program="", memory_size=memory, maximum_steps=steps, max_output_length=limit
                )
                same = (
                    result["program"] == program
                    and result["short_program"] == short
                    and result["status"] == status
                    and [ord(c) for c in result["output"]] == output
                )
            except IndexError:  # The released machine wanted more instructions.
                same = False
            programs["count"] += 1
            programs["printed"] += bool(output)
            programs["full"] += len(output) == limit
            programs["symbols"] += len(output)
            if not same:
                failures += 1
                print(f"line {number}: the released machine does something else with {program}")
        elif head[0] == "voms":
            depth, kind = int(head[1]), head[2]
            tree = {}
            for leaf in fields[1].split():
                path, theta = leaf.split(":")
                tree[path] = float(theta)
            symbols = fields[2].split()
            thetas = [float(p) for p in fields[3].split()]
            history = ""
            wrong = 0
            for symbol, theta in zip(symbols, thetas, strict=True):
                context = history[-depth:].rjust(depth, "0")
                if kind == "released":
                    expected, _ = ctw._find_theta_for_seq(seq=context, tree_hashmap=tree)
                else:
                    # The context tree of the paper's text: the first split
                    # is on the last symbol, the next on the one before.
                    backwards = context[::-1]
                    matching = [n for n in range(1, depth + 1) if backwards[:n] in tree]
                    assert len(matching) == (len(tree) > 1), "the leaves are not a complete set of contexts"
                    expected = tree[backwards[: matching[0]]] if matching else tree[""]
                wrong += expected != theta
                history += symbol
            sources[kind][0] += 1
            sources[kind][1] += len(symbols)
            depths[kind].append(max(map(len, tree)))
            leaves[kind].append(max(len(tree) - 1, 1))
            if wrong:
                failures += 1
                print(f"line {number}: {wrong} probabilities differ from those of the {kind} lookup")
        else:
            raise SystemExit(f"line {number}: not a trace")

    if programs["count"]:
        print(
            f"utm: {programs['count']} programs ({programs['printed']} print something, "
            f"{programs['full']} fill the output, {programs['symbols']} symbols in all): "
            "evaluated program, output, status and shortened program compared with BrainPhoqueUTM.run_program"
        )
    rng = np.random.default_rng(0)
    for kind, (count, steps) in sources.items():
        if not count:
            continue
        how = "ctw_data_generator._find_theta_for_seq" if kind == "released" else "a walk down the context tree"
        print(f"voms ({kind}): {count} sequences, {steps} probabilities compared with {how}")
        # The shapes of as many trees drawn by the released code.
        theirs_depths, theirs_leaves = [], []
        for _ in range(count):
            tree = {"": rng.beta(0.5, 0.5)}
            ctw.generate_tree(tree, rng=rng, max_level=24)
            theirs_depths.append(max(map(len, tree)))
            theirs_leaves.append(max(len(tree) - 1, 1))
        ours, theirs = np.asarray(depths[kind]), np.asarray(theirs_depths)
        for name, low, high in [("depth 0", 0, 0), ("depth 1", 1, 1), ("depth 2 to 5", 2, 5), ("depth 6 to 23", 6, 23), ("depth 24", 24, 24)]:
            a = np.mean((ours >= low) & (ours <= high))
            b = np.mean((theirs >= low) & (theirs <= high))
            pooled = (a + b) / 2
            tolerance = 5 * np.sqrt(2 * pooled * (1 - pooled) / count) + 1e-12
            verdict = "ok" if abs(a - b) <= tolerance else "DIFFERENT"
            failures += verdict != "ok"
            print(f"  trees of {name}: {a:.4f} here, {b:.4f} from generate_tree ({verdict})")
        a, b = np.mean(leaves[kind]), np.mean(theirs_leaves)
        spread = np.sqrt((np.var(leaves[kind]) + np.var(theirs_leaves)) / count)
        verdict = "ok" if abs(a - b) <= 5 * spread else "DIFFERENT"
        failures += verdict != "ok"
        print(f"  leaves per tree: {a:.2f} here, {b:.2f} from generate_tree ({verdict})")
    if failures:
        raise SystemExit(f"{failures} differences")
    print("the ports agree with the released code")


if __name__ == "__main__":
    main()
