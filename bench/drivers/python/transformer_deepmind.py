#!/usr/bin/env python3
"""Trains and runs the Transformer of "Learning Universal Predictors"
(Grau-Moya et al., ICML 2024) with the code its authors released:
models/transformer.py and train.py of
github.com/google-deepmind/neural_networks_solomonoff_induction.

This file only drives that code. The network (transformer_decoder), the
loss (_make_loss_fn) and the update (_update_parameters) are the released
ones, used unchanged; what is here reads the data, picks the size, keeps the
time, saves the parameters and writes the probabilities down. It contains no
prediction algorithm.

usage:
  transformer_deepmind.py count THIRD_PARTY VOCAB
  transformer_deepmind.py train THIRD_PARTY SIZE VOCAB STEPS OUT_PREFIX [options] < stream
  transformer_deepmind.py predict THIRD_PARTY SIZE VOCAB PARAMETERS OUT_PREFIX [options] < sequences

SIZE is S, M or L, the three sizes of the paper (its Table 1): embeddings of
16, 64, 256 numbers, 2, 4, 4 heads and 2, 4, 6 layers. `count` prints their
numbers of parameters, which are those of the paper's Table 2 for VOCAB 2.

train: the stream is what `strpred-bench sample SOURCE SEED 0 LENGTH` writes:
one byte per symbol, LENGTH bytes per sequence, 255 where a sequence has
ended (those positions are left out of the loss, as the paper does for the
outputs of programs). Every step takes the next BATCH sequences of the
stream: no sequence is seen twice. The settings of the paper are the
defaults: Adam, learning rate 1e-4, batches of 128 sequences of length 256.

  --lr RATE            learning rate (1e-4)
  --batch N            sequences per step (128)
  --length N           symbols per sequence (256)
  --seed N             seed of the initial parameters (0)
  --save K,K,...       save the parameters after these numbers of steps,
                       as OUT_PREFIX.stepK.npz (always after the last step)
  --resume FILE        start from saved parameters (and optimizer state)
                       instead of step 0; the stream has to start where
                       that run stopped
  --decay K            the learning rate is RATE up to step K, then falls
                       linearly, to zero at the last step (the paper keeps
                       it constant, which is the default)
  --log N              write a line to OUT_PREFIX.log every N steps (100)

  OUT_PREFIX.log: step, seconds since the start, processor seconds, mean
  loss over the last N steps in bits per sequence.

predict: the sequences are lines `SIGMA N s_0 ... s_{N-1}` (the format of
`strpred-bench versus`). Three files of raw little-endian numbers are
written, one number per symbol of the input, in order, for
`strpred-bench regret`:

  OUT_PREFIX.lp    float32  natural logarithm of the probability given to s_t
  OUT_PREFIX.arg   uint8    the most probable symbol (the smallest one in a tie)
  OUT_PREFIX.odds  float32  natural logarithm of the odds given to the symbol 1
                            against the symbol 0 (VOCAB 2 only)
  OUT_PREFIX.info  what was run and how long it took (without the time to
                   read the input and to compile the network)

A sequence is given to the network whole, whatever its length: this is how
the paper measures what happens beyond the length of training.

  --window W           instead: the network never sees more than W symbols.
                       The first W symbols are predicted as above; then the
                       sequence is cut in windows of W symbols that start
                       every W/2, and the second half of each window is
                       predicted from its first half and what precedes in the
                       window. Every symbol is predicted once, from at least
                       W/2 symbols if that many came before it.
  --batch N            sequences or windows per call of the network (32)
"""

import functools
import os
import sys
import time

import numpy as np

# Embedding size, heads, layers: Table 1 of the paper.
SIZES = {"S": (16, 2, 2), "M": (64, 4, 4), "L": (256, 4, 6)}
PADDING = 255


def options(arguments, defaults):
    """Parses `--name value` pairs."""
    values = dict(defaults)
    for name, value in zip(arguments[::2], arguments[1::2], strict=True):
        key = name.removeprefix("--")
        if not name.startswith("--") or key not in values:
            raise SystemExit(f"unknown option {name}")
        values[key] = type(defaults[key])(value) if defaults[key] is not None else value
    if len(arguments) % 2:
        raise SystemExit(f"option {arguments[-1]} has no value")
    return values


def make_model(third_party, size, vocab):
    """The released network at one of the paper's sizes."""
    sys.path.insert(0, third_party)
    import haiku as hk
    from neural_networks_solomonoff_induction.models import transformer

    embedding, heads, layers = SIZES[size]
    config = transformer.TransformerConfig(
        vocab_size=vocab, embedding_dim=embedding, num_heads=heads, num_layers=layers
    )
    return hk.transform(functools.partial(transformer.transformer_decoder, config=config))


def count_parameters(parameters):
    return sum(int(np.prod(p.shape)) for module in parameters.values() for p in module.values())


def save(path, parameters, optimizer_state):
    import jax

    arrays = {f"{module}|{name}": np.asarray(p) for module, ps in parameters.items() for name, p in ps.items()}
    for i, leaf in enumerate(jax.tree_util.tree_leaves(optimizer_state)):
        arrays[f"optimizer|{i}"] = np.asarray(leaf)
    np.savez(path + ".tmp.npz", **arrays)
    os.replace(path + ".tmp.npz", path)


def load(path, parameters, optimizer_state=None):
    """The saved parameters, in the shape of `parameters`."""
    import jax

    arrays = np.load(path)
    loaded = {module: {name: arrays[f"{module}|{name}"] for name in ps} for module, ps in parameters.items()}
    for module, ps in parameters.items():
        for name, p in ps.items():
            assert loaded[module][name].shape == p.shape, f"{path} holds a network of another size"
    if optimizer_state is None:
        return loaded
    leaves, tree = jax.tree_util.tree_flatten(optimizer_state)
    saved = sum(name.startswith("optimizer|") for name in arrays.files)
    restored = [arrays[f"optimizer|{i}"] for i in range(min(saved, len(leaves)))]
    if saved == len(leaves) - 1:
        # Saved by a run at a constant rate, taken up by one whose rate
        # decays: the last leaf is the step count of the schedule, which is
        # the count that Adam keeps (the first leaf).
        assert restored[0].shape == () and leaves[-1].shape == ()
        restored.append(restored[0].copy())
    assert len(restored) == len(leaves), f"{path} holds the state of another optimizer"
    return loaded, jax.tree_util.tree_unflatten(tree, restored)


def count(third_party, vocab):
    import jax

    for size in SIZES:
        model = make_model(third_party, size, vocab)
        parameters = model.init(jax.random.PRNGKey(0), np.zeros((1, 8), dtype=np.uint8))
        print(f"{size}: {count_parameters(parameters)} parameters")


def train(third_party, size, vocab, steps, prefix, arguments):
    opts = options(
        arguments,
        {"lr": 1e-4, "batch": 128, "length": 256, "seed": 0, "save": "", "resume": None, "log": 100, "decay": -1},
    )
    model = make_model(third_party, size, vocab)
    import jax
    import optax
    from neural_networks_solomonoff_induction import train as released

    batch, length = opts["batch"], opts["length"]
    parameters = model.init(jax.random.PRNGKey(opts["seed"]), np.zeros((batch, length), dtype=np.uint8))
    rate = opts["lr"]
    if opts["decay"] >= 0:
        import jax.numpy as jnp

        def schedule(count):
            return rate * jnp.clip((steps - count) / max(steps - opts["decay"], 1), 0.0, 1.0)

        optimizer = optax.adam(learning_rate=schedule)
    else:
        optimizer = optax.adam(learning_rate=rate)
    optimizer_state = optimizer.init(parameters)
    first = 0
    if opts["resume"]:
        parameters, optimizer_state = load(opts["resume"], parameters, optimizer_state)
        first = int(opts["resume"].rsplit(".step", 1)[1].removesuffix(".npz"))
    grad_fn = jax.value_and_grad(released._make_loss_fn(model), has_aux=False)
    saves = {int(k) for k in opts["save"].split(",") if k} | {steps}
    with open(prefix + ".log", "a") as log:
        if first == 0:
            log.write(
                f"# {size} vocab {vocab}: {count_parameters(parameters)} parameters, lr {opts['lr']}, "
                f"batch {batch}, length {length}, seed {opts['seed']}\n# step\tseconds\tcpu_seconds\tbits_per_sequence\n"
            )
        if opts["decay"] >= 0:
            log.write(f"# rate {rate} up to step {opts['decay']}, then falling linearly to zero at step {steps}\n")
        started, cpu_started = time.time(), time.process_time()
        recent = []
        for step in range(first + 1, steps + 1):
            data = sys.stdin.buffer.read(batch * length)
            if len(data) < batch * length:
                raise SystemExit(f"the stream ended before step {step}")
            symbols = np.frombuffer(data, dtype=np.uint8).reshape(batch, length)
            # True where there is nothing to predict: the released loss skips it.
            mask = symbols == PADDING
            parameters, optimizer_state, logs = released._update_parameters(
                params=parameters,
                opt_state=optimizer_state,
                sequences=np.where(mask, 0, symbols),
                grad_fn=grad_fn,
                optimizer=optimizer,
                mask=mask,
            )
            recent.append(float(logs["loss"]))
            if step % opts["log"] == 0 or step == steps:
                bits = float(np.mean(recent)) / np.log(2)
                log.write(f"{step}\t{time.time() - started:.1f}\t{time.process_time() - cpu_started:.1f}\t{bits:.3f}\n")
                log.flush()
                recent = []
            if step in saves:
                save(f"{prefix}.step{step}.npz", parameters, optimizer_state)


def predict(third_party, size, vocab, path, prefix, arguments):
    opts = options(arguments, {"window": 0, "batch": 32})
    model = make_model(third_party, size, vocab)
    import jax

    sequences = []
    for line in sys.stdin:
        fields = line.split()
        assert int(fields[0]) == vocab and int(fields[1]) == len(fields) - 2, "not a line of the format"
        sequences.append(np.array(fields[2:], dtype=np.uint8))
    longest = max(map(len, sequences))
    window = opts["window"] or longest
    # The pieces the network is given: (sequence, start), and from where in
    # the piece its answers are kept.
    pieces = []
    for i, x in enumerate(sequences):
        pieces.append((i, 0, 0))
        if opts["window"]:
            for start in range(window // 2, len(x) - window // 2, window // 2):
                pieces.append((i, start, window // 2))
    batch = min(opts["batch"], len(pieces))
    parameters = load(path, model.init(jax.random.PRNGKey(0), np.zeros((batch, window), dtype=np.uint8)))
    apply = jax.jit(lambda targets: model.apply(parameters, None, targets))
    log_probabilities = [np.zeros((len(x), vocab), dtype=np.float32) for x in sequences]
    # The network is compiled by its first call: before the clock starts.
    apply(np.zeros((batch, window), dtype=np.uint8))
    started, cpu_started = time.time(), time.process_time()
    for at in range(0, len(pieces), batch):
        chunk = pieces[at : at + batch]
        targets = np.zeros((batch, window), dtype=np.uint8)
        for row, (i, start, _) in enumerate(chunk):
            piece = sequences[i][start : start + window]
            targets[row, : len(piece)] = piece
        answers = np.asarray(apply(targets))
        for row, (i, start, keep) in enumerate(chunk):
            end = min(start + window, len(sequences[i]))
            log_probabilities[i][start + keep : end] = answers[row, keep : end - start]
    seconds, cpu_seconds = time.time() - started, time.process_time() - cpu_started
    symbols = sum(map(len, sequences))
    with open(prefix + ".lp", "wb") as lp, open(prefix + ".arg", "wb") as arg:
        for x, lps in zip(sequences, log_probabilities):
            lps[np.arange(len(x)), x].astype("<f4").tofile(lp)
            np.argmax(lps, axis=-1).astype(np.uint8).tofile(arg)
    if vocab == 2:
        with open(prefix + ".odds", "wb") as odds:
            for lps in log_probabilities:
                (lps[:, 1] - lps[:, 0]).astype("<f4").tofile(odds)
    with open(prefix + ".info", "w") as info:
        info.write(
            f"size {size}\nparameters {count_parameters(parameters)}\nfile {os.path.basename(path)}\n"
            f"window {opts['window']}\nsequences {len(sequences)}\nsymbols {symbols}\n"
            f"network_calls_of {batch}x{window}: {-(-len(pieces) // batch)}\n"
            f"seconds {seconds:.2f}\ncpu_seconds {cpu_seconds:.2f}\n"
        )


def main():
    arguments = sys.argv[1:]
    if len(arguments) == 3 and arguments[0] == "count":
        count(arguments[1], int(arguments[2]))
    elif len(arguments) >= 6 and arguments[0] == "train" and arguments[2] in SIZES:
        train(arguments[1], arguments[2], int(arguments[3]), int(arguments[4]), arguments[5], arguments[6:])
    elif len(arguments) >= 6 and arguments[0] == "predict" and arguments[2] in SIZES:
        predict(arguments[1], arguments[2], int(arguments[3]), arguments[4], arguments[5], arguments[6:])
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
