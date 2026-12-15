#!/usr/bin/env python3
"""paired.py SEQUENCES_DIR: the networks against the other predictors, sequence by sequence.

The tables of `strpred-bench regret` give, for every predictor, a mean over the test sequences and
its standard error. That is not how to tell two predictors on one test set apart: a sequence that
is hard for one is hard for the other, so the mean of the differences is known much better than
the two means are. This prints those means of differences, with their standard errors, as
markdown: every network of the stage `more` of `neural/run.sh` (the seeds, the run of two hours,
the networks off their source, the networks through a window) against the predictors that are not
trained, and the run of two hours against each run of one, on the test set and at the lengths of
each table.

It reads the per-sequence files, `NAME.sequences.csv`, that the stages `score` and `more` leave in
the work directory, and it uses nothing but the standard library.
"""
import csv
import math
import sys
from pathlib import Path

# The predictors that are not trained, as the tables name them, and as this file does.
OPPONENTS = [
    ("Bayes mixture of the above", "the five, mixed"),
    ("LZP", "LZP"),
    ("weighted majority of the five", "the vote of the five"),
    ("CTW, depth 24 (DeepMind)", "Context Tree Weighting"),
]
# The test sets of `more`, each with the table that holds the predictors that are not trained.
SETS = [
    ("classes.256", "The classes, 256 symbols"),
    ("voms.256", "Markov sources, 256 symbols"),
    ("utm2.256", "Outputs of programs, 2 symbols, 256 symbols"),
    ("utm17.256", "Outputs of programs, 17 symbols, 256 symbols"),
    ("classes.1024", "The classes, up to 1 024 symbols"),
    ("voms.1024", "Markov sources, up to 1 024 symbols"),
    ("utm2.1024", "Outputs of programs, 2 symbols, up to 1 024 symbols"),
    ("utm17.1024", "Outputs of programs, 17 symbols, up to 1 024 symbols"),
    ("classes.8192", "The classes, up to 8 192 symbols"),
]
FAMILIES = ["periodic", "sturmian", "morphic", "automatic", "lfsr", "zipline"]
LABELS = {"sturmian": "Sturmian", "lfsr": "shift registers"}
# The classes without the one that only Berlekamp-Massey predicts (NEURAL.md, §5.2).
WITHOUT = "lfsr"


def read(path):
    """The columns of a per-sequence file, and for every predictor its rows by sequence."""
    predictors = {}
    with open(path, newline="") as f:
        reader = csv.DictReader(f)
        columns = [c for c in reader.fieldnames if c.startswith(("regret_", "mistakes_"))]
        for row in reader:
            values = [float(row[c]) for c in columns]
            predictors.setdefault(row["predictor"], {})[int(row["sequence"])] = (row["family"], values)
    return columns, predictors


def difference(a, b, column, keep):
    """Mean and standard error of `a - b` in one column, over the sequences that `keep` accepts."""
    assert a.keys() == b.keys(), "two predictors on different sequences"
    d = [a[i][1][column] - b[i][1][column] for i in a if keep(a[i][0])]
    if len(d) < 2:
        return None
    mean = sum(d) / len(d)
    variance = sum((x - mean) ** 2 for x in d) / (len(d) - 1)
    return mean, math.sqrt(variance / len(d)), len(d)


def main():
    directory = Path(sys.argv[1])
    print("## The networks against the predictors that are not trained, sequence by sequence")
    print()
    print("Every cell is the mean, over the test sequences, of what the network loses less what the")
    print("other predictor loses on the same sequence, with the standard error of that mean: below")
    print("zero, the network is ahead. Bits of regret, then mistakes, at the lengths of each table.")
    print("The networks are Transformer S after an hour of training (8 000 steps), by the seed of")
    print("their initial parameters, unless the row says otherwise; the run of two hours (\"twice as")
    print("long\") is also set against each run of one hour. A mistake is what NEURAL.md, §3, says:")
    print("for LZP and for the vote an abstention is one, and the others always guess.")
    for name, title in SETS:
        base_path = directory / f"{name}.sequences.csv"
        more_path = directory / f"{name}.more.sequences.csv"
        if not base_path.exists() or not more_path.exists():
            print(f"paired.py: {name} is not there yet", file=sys.stderr)
            continue
        columns, base = read(base_path)
        more_columns, more = read(more_path)
        assert columns == more_columns, f"{name}: two tables at different lengths"
        networks = [p for p in more if p.startswith("Transformer")]
        opponents = [(base[p], label) for p, label in OPPONENTS if p in base]
        # The run of two hours is also set against each run of one hour on its source.
        hours = [(more[p], p.replace("Transformer S", "the network of an hour").split(", 8000")[0])
                 for p in networks if p.startswith("Transformer S, seed ")]
        some = next(iter(base.values()))
        present = {family for family, _ in some.values()}
        groups = [("all", lambda family: True)]
        if len(present) > 1:
            groups.append((f"all but {LABELS.get(WITHOUT, WITHOUT)}", lambda family: family != WITHOUT))
            for family in FAMILIES:
                if family in present:
                    groups.append((LABELS.get(family, family), lambda f, family=family: f == family))
        print()
        print(f"### {title}")
        for index, column in enumerate(columns):
            what, length = column.split("_")
            print()
            print(f"{'Regret, bits' if what == 'regret' else 'Mistakes'}, after {length} symbols:")
            print()
            print("| network | less | " + " | ".join(label for label, _ in groups) + " |")
            print("|---|---|" + "--:|" * len(groups))
            for network in networks:
                longer = "twice as long" in network and "after" not in network
                for opponent, label in opponents + (hours if longer else []):
                    cells = []
                    for _, keep in groups:
                        result = difference(more[network], opponent, index, keep)
                        cells.append("" if result is None else f"{result[0]:+.2f} ± {result[1]:.2f}")
                    print(f"| {network} | {label} | " + " | ".join(cells) + " |")
            counts = [sum(1 for family, _ in some.values() if keep(family)) for _, keep in groups]
            print("| *sequences* | | " + " | ".join(f"*{n}*" for n in counts) + " |")


if __name__ == "__main__":
    main()
