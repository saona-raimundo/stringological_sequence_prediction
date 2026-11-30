"""Next-symbol prediction with pretrained time-series forecasting models,
used as they are (zero-shot): the symbols before a position, read as numbers,
are the context; the model forecasts one step ahead; the guess is the symbol
nearest to the median forecast. This file only drives the models' own
libraries (chronos-forecasting, timesfm); it contains no forecasting method.

usage: forecast.py MODEL CONTEXT COUNT [SEED] < sequences > guesses

MODEL    chronos-bolt-tiny | chronos-bolt-small | chronos-bolt-base | chronos-2
         | timesfm-2.5 | timesfm-3.0   (weights are fetched from Hugging Face)
CONTEXT  the number of symbols before the position that the model is given
COUNT    the number of positions asked about in every sequence: these models
         are far too slow, without a graphics processor, to be asked at every
         position. The positions are drawn at random (from SEED and the rank
         of the sequence) among those that have at least 16 symbols before
         them.

Input, one sequence per line:  SIGMA N s_0 ... s_{N-1}
Output, one line per sequence: g_0 ... g_{N-1}, with "?" at the positions
that were not asked about.
"""

import random
import sys

import numpy as np

REPOSITORIES = {
    "chronos-bolt-tiny": "amazon/chronos-bolt-tiny",
    "chronos-bolt-small": "amazon/chronos-bolt-small",
    "chronos-bolt-base": "amazon/chronos-bolt-base",
    "chronos-2": "amazon/chronos-2",
    "timesfm-2.5": "google/timesfm-2.5-200m-pytorch",
    "timesfm-3.0": "google/timesfm-3.0-pytorch",
}
MIN_CONTEXT = 16
BATCH = 256


def forecaster(name: str, context: int):
    """A function from a list of contexts (arrays) to their median one-step forecasts."""
    repository = REPOSITORIES[name]
    if name.startswith("chronos-bolt"):
        import torch
        from chronos import BaseChronosPipeline

        pipeline = BaseChronosPipeline.from_pretrained(repository, device_map="cpu")

        def bolt(contexts):
            quantiles, _ = pipeline.predict_quantiles(
                [torch.tensor(c) for c in contexts], prediction_length=1, quantile_levels=[0.5])
            return [float(q[0, 0]) for q in quantiles]

        return bolt
    if name == "chronos-2":
        from chronos import Chronos2Pipeline

        pipeline = Chronos2Pipeline.from_pretrained(repository, device_map="cpu")

        def chronos2(contexts):
            quantiles, _ = pipeline.predict_quantiles(
                [c[None, :] for c in contexts], prediction_length=1, quantile_levels=[0.5])
            return [float(np.asarray(q).reshape(-1)[0]) for q in quantiles]

        return chronos2
    if name == "timesfm-2.5":
        import timesfm

        model = timesfm.TimesFM_2p5_200M_torch.from_pretrained(repository)
        model.compile(timesfm.ForecastConfig(
            max_context=context, max_horizon=64, normalize_inputs=True, per_core_batch_size=BATCH))

        def timesfm25(contexts):
            point, _ = model.forecast(horizon=1, inputs=contexts)
            return [float(p[0]) for p in point]

        return timesfm25
    if name == "timesfm-3.0":
        import timesfm

        model = timesfm.TimesFM3Forecaster.from_pretrained(repository, device="cpu")

        def timesfm3(contexts):
            return [float(np.asarray(out.forecast).reshape(-1)[0])
                    for out in model.predict_batch(contexts=contexts, horizon=1)]

        return timesfm3
    raise SystemExit(f"unknown model {name}")


def main() -> None:
    name, context, count = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 0
    forecast = forecaster(name, context)
    for rank, line in enumerate(sys.stdin):
        fields = line.split()
        sigma, n = int(fields[0]), int(fields[1])
        x = np.array(fields[2:], dtype=np.float32)
        assert len(x) == n
        candidates = range(MIN_CONTEXT, n)
        positions = sorted(random.Random(1000 * seed + rank).sample(candidates, min(count, len(candidates))))
        guesses = ["?"] * n
        for start in range(0, len(positions), BATCH):
            batch = positions[start:start + BATCH]
            values = forecast([x[max(0, t - context):t] for t in batch])
            for t, value in zip(batch, values):
                guess = 0 if value != value else int(min(max(round(value), 0), sigma - 1))
                guesses[t] = str(guess)
        sys.stdout.write(" ".join(guesses) + "\n")
        sys.stdout.flush()


if __name__ == "__main__":
    main()
