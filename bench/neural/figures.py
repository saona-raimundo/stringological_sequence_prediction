#!/usr/bin/env python3
"""Draws the figures of NEURAL.md from the files in bench/neural/results,
and writes RESULTS_DIR/scores/training.md, the table of what training cost.

usage: figures.py RESULTS_DIR FIGURES_DIR

RESULTS_DIR/train/NAME.log        the logs of the training runs
RESULTS_DIR/scores/NAME.*.csv     what `strpred-bench regret --csv` wrote

Needs matplotlib. The colours are the first slots of one categorical palette,
in a fixed order, checked for colour-blind readers; every value drawn is also
in a table of NEURAL.md.
"""

import csv
import math
import re
import sys
from collections import defaultdict
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.lines import Line2D
from matplotlib.patches import FancyBboxPatch
from matplotlib.patheffects import withStroke

SURFACE = "#ffffff"
INK = "#191919"
SECONDARY = "#666666"
GRID = "#e7e7e7"
AXIS = "#c2c2c2"
BLUE, ORANGE, AQUA, YELLOW = "#257de0", "#f47230", "#00b894", "#f2a600"
GRAY = "#b4b4b4"
# Around the letters of a label that lines and curves may cross.
HALO = [withStroke(linewidth=3, foreground=SURFACE)]

plt.rcParams.update(
    {
        "font.family": "sans-serif",
        "font.size": 9,
        "text.color": INK,
        "axes.edgecolor": AXIS,
        "axes.labelcolor": SECONDARY,
        "axes.linewidth": 1,
        "axes.facecolor": SURFACE,
        "figure.facecolor": SURFACE,
        "xtick.color": SECONDARY,
        "ytick.color": SECONDARY,
        "xtick.major.size": 0,
        "ytick.major.size": 0,
        "xtick.minor.size": 0,
        "ytick.minor.size": 0,
        "grid.color": GRID,
        "grid.linewidth": 1,
        "grid.linestyle": "-",
        "lines.linewidth": 2,
        "lines.solid_capstyle": "round",
        "lines.solid_joinstyle": "round",
        "legend.frameon": False,
        "savefig.dpi": 200,
    }
)


def style(ax, grid="y"):
    for side in ("top", "right"):
        ax.spines[side].set_visible(False)
    if grid == "y":
        ax.spines["left"].set_visible(False)
    else:
        ax.spines["bottom"].set_visible(False)
    ax.grid(True, axis=grid)
    ax.set_axisbelow(True)


def title(ax, text, subtitle=None):
    """The name of a panel and, below it, what the panel measures. Returns the
    pieces of text: the name keeps room for both when the figure is laid out."""
    texts = [ax.set_title(text, loc="left", fontsize=10, fontweight="bold", color=INK, pad=22 if subtitle else 8)]
    if subtitle:
        texts.append(
            ax.annotate(
                subtitle,
                (0, 1.0),
                xycoords="axes fraction",
                xytext=(0, 4),
                textcoords="offset points",
                fontsize=8.5,
                color=SECONDARY,
                va="bottom",
                ha="left",
                annotation_clip=False,
            )
        )
        texts[-1].set_in_layout(False)
    return texts


def flush_left(ax, texts):
    """Moves the title of a panel to the left end of the names of its rows.
    To be called when the layout of the figure is final."""
    renderer = ax.figure.canvas.get_renderer()
    left = min(label.get_window_extent(renderer).x0 for label in ax.get_yticklabels())
    x = ax.transAxes.inverted().transform((left, 0.0))[0]
    texts[0].set_x(x)
    for text in texts[1:]:
        text.xy = (x, text.xy[1])


def references(ax, levels):
    """Levels that are not lines of the figure, as (value, name, published):
    dashed for a predictor that takes no training, dotted for a value read
    off the paper, each with its name and number at the left end, where the
    curves are far above. A name goes above its line, or below when the line
    above is too near. To be called when the layout of the figure is final."""
    box = ax.get_window_extent().transformed(ax.figure.dpi_scale_trans.inverted())
    low, high = ax.get_ylim()
    height = 12 / (72 * box.height) * (high - low)  # of a line of text, in the units of the axis
    floor = high
    for y, label, published in sorted(levels, reverse=True):
        ax.axhline(y, color=SECONDARY, linewidth=1.5, dashes=(1.5, 2.5) if published else (6, 4), zorder=2)
        below = y + height > floor
        floor = y - height if below else y
        ax.annotate(
            label,
            (0.0, y),
            xycoords=("axes fraction", "data"),
            xytext=(2, -4 if below else 3),
            textcoords="offset points",
            fontsize=8,
            color=INK,
            ha="left",
            va="top" if below else "bottom",
            zorder=5,
            path_effects=HALO,
        )


def read_log(path):
    """Steps, processor seconds and bits per sequence of a training log. The
    clock of a run that was resumed starts again: the pieces are joined."""
    steps, seconds, bits = [], [], []
    offset, last = 0.0, 0.0
    for line in Path(path).read_text().splitlines():
        if line.startswith("#") or not line.strip():
            continue
        step, _, cpu, loss = line.split("\t")
        cpu = float(cpu)
        if cpu < last:
            offset += last
        last = cpu
        steps.append(int(step))
        seconds.append(offset + cpu)
        bits.append(float(loss))
    return steps, seconds, bits


def read_summary(path):
    """rows[predictor][(group, length)] = the row of a summary file."""
    rows = defaultdict(dict)
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            rows[row["predictor"]][(row["group"], int(row["length"]))] = row
    return rows


def read_curves(path):
    """curves[predictor] = (lengths, cumulative regret, cumulative mistakes)."""
    curves = defaultdict(lambda: ([], [], []))
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            lengths, regret, mistakes = curves[row["predictor"]]
            lengths.append(int(row["length"]))
            regret.append(float(row["regret"]))
            mistakes.append(float(row["mistakes"]))
    return curves


def smooth(values, width):
    """The mean of each value with the `width - 1` before it."""
    out, total = [], 0.0
    for i, v in enumerate(values):
        total += v
        if i >= width:
            total -= values[i - width]
        out.append(total / min(i + 1, width))
    return out


MIXTURE = "Bayes mixture of the above"
CTW = "CTW, depth 24 (DeepMind)"
ENTROPY = "the source itself"


def level(summary, predictor, length=256, column="regret", group="all"):
    row = summary.get(predictor, {}).get((group, length))
    return float(row[column]) if row and row[column] != "" else None


def checkpoints(summary, prefix, length=256):
    """(steps, regret, accuracy) of the rows named `PREFIX, K steps` or
    `PREFIX, after K steps`."""
    found = []
    for name, rows in summary.items():
        match = re.fullmatch(re.escape(prefix) + r", (?:after )?(\d+) steps", name)
        if match and ("all", length) in rows:
            row = rows[("all", length)]
            found.append((int(match.group(1)), float(row["regret"]), float(row["accuracy"])))
    return sorted(found)


SEED = "Transformer S, seed "


def seeds(results, name, length=256, column="regret", group="all", prefix="Transformer S"):
    """values[K] of the network of the main run from its initial parameters
    number K, on the test set NAME (`classes.256`): the rows `Transformer S,
    seed K, ...` of the table NAME.more, which the stage `more` makes. With
    another PREFIX, the rows `PREFIX, seed K`: the networks of another
    source. Empty without that table."""
    path = results / "scores" / f"{name}.more.summary.csv"
    start = prefix + ", seed "
    values = {}
    if path.exists():
        for predictor, rows in read_summary(path).items():
            if predictor.startswith(start) and (group, length) in rows:
                values[int(predictor[len(start) :].split(",")[0])] = float(rows[(group, length)][column])
    return dict(sorted(values.items()))


def mean(values):
    return sum(values) / len(values)


# The two schedules of the training runs: the name of a run is
# SOURCE.S.SUFFIX, and its saved networks are the rows `LABEL, K steps`.
SCHEDULES = [
    ("lr3e-3", BLUE, "Transformer S (rate 0.003)", "rate 0.003 throughout"),
    ("lr1e-2", ORANGE, "Transformer S (rate 0.01, then falling)", "rate 0.01, falling to zero between steps 3 000 and 8 000"),
]


def learning_curves(results, out):
    """Figure 1: what the network has learnt against the time spent training it."""
    panels = [
        ("classes", "The classes"),
        ("voms", "Markov sources"),
        ("utm2", "Outputs of programs, 2 symbols"),
        ("utm17", "Outputs of programs, 17 symbols"),
    ]
    fig, axes = plt.subplots(2, 2, figsize=(11.5, 8.4))
    drawn = []
    for ax, (source, name) in zip(axes.flat, panels):
        summary = read_summary(results / "scores" / f"{source}.256.summary.csv")
        # The log holds the log-loss; the regret is what exceeds the entropy
        # of the source, which is estimated on the test set.
        entropy = (256 - level(summary, "uniform distribution")) if level(summary, ENTROPY) is not None else 0.0
        style(ax)
        ax.set_xscale("log")
        top = 0.0
        for suffix, colour, label, _ in SCHEDULES:
            path = results / "train" / f"{source}.S.{suffix}.log"
            if not path.exists():
                continue
            steps, seconds, bits = read_log(path)
            minutes = [s / 60 for s in seconds]
            regret = [b - entropy for b in bits]
            ax.plot(minutes, regret, color=colour, linewidth=2, zorder=3)
            top = max(top, regret[0])
            by_step = dict(zip(steps, minutes))
            marks = [(by_step[k], r) for k, r, _ in checkpoints(summary, label) if k in by_step]
            if marks:
                ax.plot(*zip(*marks), "o", color=colour, markersize=6.5, markeredgecolor=SURFACE, markeredgewidth=2, zorder=4)
        # The second schedule from other initial parameters, thin, each with
        # its last network on the test set; and a run twice as long.
        others = seeds(results, f"{source}.256")
        for path in sorted((results / "train").glob(f"{source}.S.seed*.log")):
            steps, seconds, bits = read_log(path)
            minutes = [s / 60 for s in seconds]
            ax.plot(minutes, [b - entropy for b in bits], color=ORANGE, linewidth=1, alpha=0.6, zorder=2.5)
            at_end = others.get(int(path.name.split(".seed")[1].split(".")[0]))
            if at_end is not None:
                ax.plot([minutes[-1]], [at_end], "o", color=ORANGE, markersize=4.5, markeredgecolor=SURFACE, markeredgewidth=1, zorder=4)
        longer = results / "train" / f"{source}.S.long.log"
        if longer.exists():
            steps, seconds, bits = read_log(longer)
            minutes = [s / 60 for s in seconds]
            ax.plot(minutes, [b - entropy for b in bits], color=AQUA, linewidth=2, zorder=3)
            more = read_summary(results / "scores" / f"{source}.256.more.summary.csv")
            by_step = dict(zip(steps, minutes))
            marks = [(by_step[k], r) for k, r, _ in checkpoints(more, "Transformer S, twice as long") if k in by_step]
            if marks:
                ax.plot(*zip(*marks), "o", color=AQUA, markersize=6.5, markeredgecolor=SURFACE, markeredgewidth=2, zorder=4)
        ax.set_xlim(0.5, 130)
        ax.set_ylim(0, None)
        ax.set_xticks([1, 10, 100])
        ax.set_xticklabels(["1", "10", "100"])
        ax.set_xlabel("training, minutes of one processor core")
        lzp, mixture, ctw = level(summary, "LZP"), level(summary, MIXTURE), level(summary, CTW)
        levels = []
        if lzp is not None:
            levels.append((lzp, f"LZP: {lzp:.1f}", False))
        if mixture is not None:
            levels.append((mixture, f"the five algorithms, mixed: {mixture:.1f}", False))
        published = dict(PUBLISHED.get(source, [])).get("Transformer S")
        if published:
            levels.append((published, f"the paper's Transformer S, 500 000 steps: \u2248 {published:g}", True))
        if ctw is not None and source != "classes":
            levels.append((ctw, f"Context Tree Weighting: {ctw:.1f}", False))
        drawn.append((ax, levels))
        title(ax, name, "regret on fresh sequences of 256 symbols, bits")
    handles = [Line2D([], [], color=colour, linewidth=2, label=text) for _, colour, _, text in SCHEDULES]
    if list((results / "train").glob("*.S.seed*.log")):
        handles.append(Line2D([], [], color=ORANGE, linewidth=1, alpha=0.6, label="the same, from other initial parameters"))
    if list((results / "train").glob("*.S.long.log")):
        handles.append(Line2D([], [], color=AQUA, linewidth=2, label="twice as long: falling between steps 6 000 and 16 000 (the classes)"))
    handles.append(Line2D([], [], marker="o", linestyle="", markersize=6.5, color=SECONDARY, label="a saved network, on the test set"))
    handles.append(Line2D([], [], color=SECONDARY, linewidth=1.5, dashes=(6, 4), label="not trained"))
    handles.append(Line2D([], [], color=SECONDARY, linewidth=1.5, dashes=(1.5, 2.5), label="read off the paper"))
    fig.legend(handles=handles, loc="lower center", ncol=3, fontsize=8.5, handlelength=2.6, columnspacing=2.0)
    fig.tight_layout(rect=(0, 0.09, 1, 1), w_pad=2.5, h_pad=2.5)
    for ax, levels in drawn:
        references(ax, levels)
    fig.savefig(out / "neural-learning.png")
    plt.close(fig)


# Read off Figures 2 and 4 of the paper: mean cumulative regret at 256
# symbols after 500 000 steps of training, to about half a bit.
PUBLISHED = {
    "voms": [("Transformer L", 8.3), ("Transformer M", 8.6), ("Transformer S", 9.8), ("LSTM S", 11.4), ("RNN S", 16.7)],
    "utm17": [("Transformer L", 26), ("Transformer M", 27), ("Transformer S", 31), ("LSTM S", 41), ("RNN S", 52)],
}
OWN = ["LZP", "TP(2)", "TP(3)", "P\u00b3({2, 3})", "Berlekamp-Massey", "weighted majority of the five", MIXTURE]
SHORT = {"weighted majority of the five": "vote of the five", MIXTURE: "the five, mixed", CTW: "Context Tree Weighting"}


def last_checkpoint(summary, prefix):
    marks = checkpoints(summary, prefix)
    return (f"{prefix}, {marks[-1][0]} steps", marks[-1][0]) if marks else (None, None)


def rounded_bar(ax, y, value, colour, thickness=0.17, radius=0.045):
    """A horizontal bar from the baseline, `thickness` inches thick, with a
    rounded end. To be called when the layout of the figure is final."""
    box = ax.get_window_extent().transformed(ax.figure.dpi_scale_trans.inverted())
    x0, x1 = ax.get_xlim()
    y0, y1 = ax.get_ylim()
    per_inch_x, per_inch_y = (x1 - x0) / box.width, (y1 - y0) / box.height
    height, r = thickness * per_inch_y, radius * per_inch_x
    # The box starts left of the baseline, where the axes cut it: that end stays square.
    ax.add_patch(
        FancyBboxPatch(
            (x0 - 2 * r, y - height / 2),
            value - x0 + 2 * r,
            height,
            boxstyle=f"round,pad=0,rounding_size={r}",
            mutation_aspect=per_inch_y / per_inch_x,
            facecolor=colour,
            edgecolor="none",
            zorder=3,
        )
    )


def bars(results, out):
    """Figure 2: the regret at the length of training, source by source."""
    panels = [
        ("classes", "The classes"),
        ("voms", "Markov sources"),
        ("utm2", "Outputs of programs, 2 symbols"),
        ("utm17", "Outputs of programs, 17 symbols"),
    ]
    fig, axes = plt.subplots(2, 2, figsize=(11.5, 8.6))
    drawn, dots = [], {}
    for ax, (source, name) in zip(axes.flat, panels):
        summary = read_summary(results / "scores" / f"{source}.256.summary.csv")
        rows = [(SHORT.get(p, p), level(summary, p), BLUE) for p in OWN if level(summary, p) is not None]
        pair = results / "scores" / f"{source}.256.pair.summary.csv"
        if pair.exists():
            rows.append(("LZP and Berlekamp-Massey, mixed", level(read_summary(pair), MIXTURE), BLUE))
        if level(summary, CTW) is not None:
            rows.append((SHORT[CTW], level(summary, CTW), AQUA))
        each = seeds(results, f"{source}.256")
        schedules = [
            ("Transformer S (rate 0.01, then falling)", "Transformer S"),
            ("Transformer S (rate 0.003)", "Transformer S, rate 0.003 throughout"),
        ]
        for prefix, short in schedules:
            full, steps = last_checkpoint(summary, prefix)
            if full and prefix.endswith("falling)") and len(each) > 1:
                # The schedule of the main runs: the mean over its seeds.
                label = f"{short}, {steps} steps: mean of {len(each)} seeds"
                rows.append((label, mean(each.values()), ORANGE))
                dots[(source, label)] = list(each.values())
            elif full:
                rows.append((f"{short}, {steps} steps", level(summary, full), ORANGE))
        # The run twice as long, where there is one.
        more = results / "scores" / f"{source}.256.more.summary.csv"
        longer = checkpoints(read_summary(more), "Transformer S, twice as long") if more.exists() else []
        if longer:
            rows.append((f"Transformer S, {longer[-1][0]} steps", longer[-1][1], ORANGE))
        for other, short in (("outputs of programs", "programs"), ("Markov sources", "Markov sources"), ("the classes", "the classes")):
            full = f"Transformer S trained on {other}"
            elsewhere = seeds(results, f"{source}.256", prefix=full)
            if len(elsewhere) > 1:
                label = f"Transformer S trained on {short}: mean of {len(elsewhere)} seeds"
                rows.append((label, mean(elsewhere.values()), ORANGE))
                dots[(source, label)] = list(elsewhere.values())
            elif level(summary, full) is not None:
                rows.append((f"Transformer S trained on {short}", level(summary, full), ORANGE))
        rows += [(f"{model}, in the paper", value, GRAY) for model, value in PUBLISHED.get(source, [])]
        rows.sort(key=lambda r: -r[1])
        uniform = level(summary, "uniform distribution")
        limit = max([r[1] for r in rows] + [v for (panel, _), values in dots.items() if panel == source for v in values])
        style(ax, grid="x")
        positions = range(len(rows))
        ax.set_yticks(positions)
        ax.set_yticklabels([r[0] for r in rows], color=INK, fontsize=8.5)
        for y, (label, value, colour) in zip(positions, rows):
            text = f"\u2248 {value:g}" if colour == GRAY else f"{value:.1f}"
            each_one = dots.get((source, label), [])
            # The value is written after the last dot, clear of it.
            end = max([value] + each_one) + (0.022 if each_one else 0.012) * limit
            ax.text(end, y, text, va="center", ha="left", fontsize=8, color=INK)
        ax.set_xlim(0, 1.12 * limit)
        ax.set_ylim(-0.6, len(rows) - 0.4)
        texts = title(ax, name, f"regret after 256 symbols, bits (a uniform guess: {uniform:.0f})")
        drawn.append((ax, source, rows, texts))
    handles = [
        Line2D([], [], marker="s", linestyle="", markersize=8, color=BLUE, label="predictors of the crate, not trained"),
        Line2D([], [], marker="s", linestyle="", markersize=8, color=AQUA, label="Context Tree Weighting, not trained"),
        Line2D([], [], marker="s", linestyle="", markersize=8, color=ORANGE, label="Transformer S trained here, on one processor core"),
        Line2D([], [], marker="s", linestyle="", markersize=8, color=GRAY, label="read off the figures of the paper: 500 000 steps of training"),
    ]
    if dots:
        handles.insert(3, Line2D([], [], marker="o", linestyle="", markersize=3.5, color=INK, label="each seed of that network"))
    fig.legend(handles=handles, loc="lower center", ncol=2, fontsize=8.5, handletextpad=0.4, columnspacing=2.0)
    fig.tight_layout(rect=(0, 0.07 if dots else 0.06, 1, 1), w_pad=2.0, h_pad=2.0)
    for ax, source, rows, texts in drawn:
        for y, (label, value, colour) in enumerate(rows):
            rounded_bar(ax, y, value, colour)
            each = dots.get((source, label), [])
            ax.plot(each, [y] * len(each), "o", color=INK, markersize=3.5, markeredgecolor=SURFACE, markeredgewidth=0.6, zorder=5)
        flush_left(ax, texts)
    fig.savefig(out / "neural-regret.png")
    plt.close(fig)


def families(results, out):
    """Figure 3: the classes one by one."""
    summary = read_summary(results / "scores" / "classes.256.summary.csv")
    names = ["periodic", "sturmian", "morphic", "automatic", "lfsr", "zipline"]
    labels = {
        "periodic": "periodic",
        "sturmian": "Sturmian",
        "morphic": "morphic",
        "automatic": "automatic",
        "lfsr": "shift registers",
        "zipline": "zipline",
    }
    best = None
    for prefix in ("Transformer S (rate 0.01, then falling)", "Transformer S (rate 0.003)"):
        full, steps = last_checkpoint(summary, prefix)
        if full and (best is None or level(summary, full) < level(summary, best[0])):
            best = (full, steps)
    series = [(MIXTURE, "the five algorithms, mixed", BLUE), (CTW, "Context Tree Weighting", AQUA)]
    count = len(seeds(results, "classes.256"))
    if best and count > 1:
        series.insert(1, (best[0], f"Transformer S, {best[1]} steps: mean of {count} seeds, and each of them", ORANGE))
    elif best:
        series.insert(1, (best[0], f"Transformer S, {best[1]} steps", ORANGE))
    fig, axes = plt.subplots(1, 2, figsize=(11.5, 3.6), sharey=True)
    for ax, (column, scale, text) in zip(
        axes, [("regret", 1.0, "regret after 256 symbols, bits"), ("accuracy", 100.0, "symbols guessed right, %")]
    ):
        style(ax, grid="x")
        highest = 0.0
        for i, (predictor, _, colour) in enumerate(series):
            xs = [scale * level(summary, predictor, column=column, group=f) for f in names]
            ys = [row + 0.22 * (i - (len(series) - 1) / 2) for row in range(len(names))]
            if colour == ORANGE and count > 1:
                each = [[scale * v for v in seeds(results, "classes.256", column=column, group=f).values()] for f in names]
                xs = [mean(values) for values in each]
                for values, y in zip(each, ys):
                    ax.plot(values, [y] * len(values), "o", color=colour, markersize=3.5, alpha=0.75, zorder=3)
                    highest = max(highest, max(values))
            ax.plot(xs, ys, "o", color=colour, markersize=8, markeredgecolor=SURFACE, markeredgewidth=2, zorder=4)
            highest = max(highest, max(xs))
        ax.set_yticks(range(len(names)))
        ax.set_yticklabels([labels[f] for f in names], color=INK)
        ax.set_ylim(len(names) - 0.5, -0.5)
        ax.set_xlim((0, 50 * math.ceil(1.05 * highest / 50)) if column == "regret" else (50, 100))
        ax.grid(False, axis="y")
        title(ax, text)
    handles = [Line2D([], [], marker="o", linestyle="", markersize=8, color=c, label=n) for _, n, c in series]
    fig.legend(handles=handles, loc="lower center", ncol=3, fontsize=8.5, handletextpad=0.3)
    fig.tight_layout(rect=(0, 0.09, 1, 1), w_pad=4.0)
    fig.savefig(out / "neural-families.png")
    plt.close(fig)


def end_labels(ax, ends):
    """Values at the right ends of lines, moved apart where they would touch."""
    low, high = ax.get_ylim()
    box = ax.get_window_extent().transformed(ax.figure.dpi_scale_trans.inverted())
    gap = 11 / (72 * box.height) * (high - low)  # a line of text, in the units of the axis
    placed = []
    for y, text in sorted(ends):
        at = y if not placed or y - placed[-1][0] >= gap else placed[-1][0] + gap
        placed.append((at, y, text))
    x1 = ax.get_xlim()[1]
    for at, y, text in placed:
        ax.annotate(text, (x1, at), xytext=(5, 0), textcoords="offset points", fontsize=8, va="center", color=INK, annotation_clip=False)


def lengths(results, out):
    """Figure 4: beyond the length of training."""
    panels = [
        ("classes", "The classes"),
        ("voms", "Markov sources"),
        ("utm2", "Outputs of programs, 2 symbols"),
        ("utm17", "Outputs of programs, 17 symbols"),
    ]
    series = [
        (MIXTURE, "the five algorithms, mixed", BLUE),
        ("Transformer S, the whole sequence", "Transformer S, the whole sequence at once", ORANGE),
        (CTW, "Context Tree Weighting", AQUA),
        ("Transformer S, a window of 256", "Transformer S, through a window of 256 symbols", YELLOW),
    ]
    fig, axes = plt.subplots(2, 2, figsize=(11.5, 7.6))
    drawn, others = [], 0
    for ax, (source, name) in zip(axes.flat, panels):
        curves = read_curves(results / "scores" / f"{source}.1024.curves.csv")
        style(ax)
        ends = []
        # Through the window, the network from each of its initial parameters,
        # thin, and their mean in the place of the first.
        more = results / "scores" / f"{source}.1024.more.curves.csv"
        each = [c for name, c in read_curves(more).items() if name.startswith(SEED)] if more.exists() else []
        for predictor, _, colour in series:
            if predictor not in curves:
                continue
            xs, regret, _ = curves[predictor]
            if colour == YELLOW and len(each) > 1:
                for _, one, _ in each:
                    ax.plot(xs, one, color=colour, linewidth=1, alpha=0.8, zorder=2.5)
                regret = [mean(values) for values in zip(*(one for _, one, _ in each))]
                others = len(each)
            ax.plot(xs, regret, color=colour, linewidth=2, zorder=3)
            ends.append((regret[-1], f"{regret[-1]:.0f}"))
        ax.axvline(256, color=SECONDARY, linewidth=1.5, dashes=(6, 4), zorder=2)
        ax.set_xlim(0, 1024)
        ax.set_ylim(0, None)
        ax.annotate(
            "length of training",
            (256, ax.get_ylim()[1]),
            xytext=(4, -2),
            textcoords="offset points",
            fontsize=8,
            va="top",
            color=INK,
            zorder=5,
            path_effects=HALO,
        )
        ax.set_xticks([0, 256, 512, 768, 1024])
        ax.set_xlabel("symbols seen")
        title(ax, name, "regret so far, bits")
        drawn.append((ax, ends))
    handles = [Line2D([], [], color=colour, linewidth=2, label=text) for _, text, colour in series]
    if others:
        handles.append(Line2D([], [], color=YELLOW, linewidth=1, alpha=0.8, label="each seed of that network, around their mean"))
    handles.append(Line2D([], [], color=SECONDARY, linewidth=1.5, dashes=(6, 4), label="the network was trained on 256 symbols"))
    fig.legend(handles=handles, loc="lower center", ncol=3, fontsize=8.5, handlelength=2.6, columnspacing=2.0)
    fig.tight_layout(rect=(0, 0.08, 0.98, 1), w_pad=4.0, h_pad=2.5)
    for ax, ends in drawn:
        end_labels(ax, ends)
    fig.savefig(out / "neural-length.png")
    plt.close(fig)


def passed(steps, minutes, regret, level, width=5):
    """The first logged step from which the mean of the last `width` lines of
    a log stays below a level, with the minutes of processor it took."""
    mean = smooth(regret, width)
    first = None
    for i in range(len(mean) - 1, -1, -1):
        if mean[i] >= level:
            break
        first = i
    return (steps[first], minutes[first]) if first is not None else None


def training_table(results, out):
    """RESULTS_DIR/scores/training.md: what the training cost, and after how
    much of it the network had passed each predictor that is not trained."""
    lines = ["## When the network passes the predictors that are not trained", ""]
    lines += [
        "The regret of the network is read from the log of its training: the mean loss on the 12 800",
        "sequences of a hundred steps, which it had not seen before, less the entropy of the source;",
        "a level is passed at the first line from which the mean of five lines stays below it.",
        "",
        "| run | steps | minutes of one core | regret at the end of the log | predictor | its regret | passed after steps | minutes |",
        "|---|---|---|---|---|---|---|---|",
    ]
    runs = []
    for source in ("classes", "voms", "utm2", "utm17"):
        runs += [(source, f"{source}.S.{suffix}") for suffix, _, _, _ in SCHEDULES]
        # The second schedule from other initial parameters, and the run twice as long.
        logs = sorted((results / "train").glob(f"{source}.S.seed*.log")) + [results / "train" / f"{source}.S.long.log"]
        runs += [(source, log.name[: -len(".log")]) for log in logs]
    for source, run in runs:
        path = results / "train" / f"{run}.log"
        if not path.exists():
            continue
        summary = read_summary(results / "scores" / f"{source}.256.summary.csv")
        entropy = (256 - level(summary, "uniform distribution")) if level(summary, ENTROPY) is not None else 0.0
        steps, seconds, bits = read_log(path)
        minutes = [t / 60 for t in seconds]
        regret = [b - entropy for b in bits]
        end = smooth(regret, 5)[-1]
        levels = [("LZP", level(summary, "LZP")), ("the five, mixed", level(summary, MIXTURE))]
        pair = results / "scores" / f"{source}.256.pair.summary.csv"
        if pair.exists():
            levels.insert(1, ("LZP and Berlekamp-Massey, mixed", level(read_summary(pair), MIXTURE)))
        if level(summary, CTW) is not None:
            levels.append(("Context Tree Weighting", level(summary, CTW)))
        for name, value in levels:
            at = passed(steps, minutes, regret, value)
            where = f"{at[0]} | {at[1]:.1f}" if at else "not passed | |"
            lines.append(f"| `{run}` | {steps[-1]} | {minutes[-1]:.1f} | {end:.1f} | {name} | {value:.1f} | {where} |".replace("| | |", "| |"))
    timing = []
    for size in "SML":
        path = results / "train" / f"timing.{size}.log"
        if path.exists():
            rows = [line.split("\t") for line in path.read_text().splitlines() if line and not line.startswith("#")]
            # The first step compiles the network.
            first, last = rows[1], rows[-1]
            n = int(last[0]) - int(first[0])
            timing.append((size, (float(last[1]) - float(first[1])) / n, (float(last[2]) - float(first[2])) / n))
    if timing:
        lines += [
            "",
            "## The time of a step of training",
            "",
            "128 sequences of 256 symbols, on four cores with nothing else running; the first step, which",
            "compiles the network, is left out.",
            "",
            "| size | seconds | seconds of processor | core-hours for 8 000 steps | for 500 000 steps |",
            "|---|---|---|---|---|",
        ]
        for size, wall, cpu in timing:
            lines.append(f"| {size} | {wall:.2f} | {cpu:.2f} | {8000 * cpu / 3600:.1f} | {500000 * cpu / 3600:.0f} |")
    (results / "scores" / "training.md").write_text("\n".join(lines) + "\n")


def main():
    results, out = Path(sys.argv[1]), Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    for figure in (learning_curves, bars, families, lengths, training_table):
        try:
            figure(results, out)
        except FileNotFoundError as missing:
            print(f"{figure.__name__}: skipped, {missing.filename} is not there", file=sys.stderr)


if __name__ == "__main__":
    main()
