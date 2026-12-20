# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.0]

The first release on crates.io. The versions before it were not published.

- ACP, Arithmetic-Copy Plurality (`strpred::acp`): copies along arithmetic
  progressions whose step pairs come from a finite set, with its mistake bound
  and the proof in the module's documentation. LZ-ACP (`strpred::acp::RlbwtAcp`)
  is its pair `(1, 1)` alone, on the run-length BWT.
- Taking symbols back: `with_undo` and `pop` on the run-length BWT predictors
  and on ACP. LZM's guess with its share of the votes,
  `RlbwtLzm::guess_with_share`.
- LZP predicts by scanning the runs of its interval when there are few of
  them, and by rank queries otherwise.
- Licences, CI and the metadata for crates.io.

## [0.5.0]

- `strpred::noise`: `Tolerant`, a weighted vote over what the sequence might
  have been, which lets any predictor of the crate tolerate a few changed
  symbols.

## [0.4.0]

- `strpred::bm`: Berlekamp-Massey as an online predictor, and as an expert of
  the vote.

## [0.3.0]

- `strpred::wm`: the Weighted Majority vote over the predictors.

## [0.2.0]

- P³ checked against its oracle, with the experiments on TP and P³ and their
  documentation.

## [0.1.0]

- LZP and LZM on a run-length BWT (Avnery, Algorithms 1 and 2).
- TP, Tabular Plurality (Kosoy II §3), exact arithmetic, and the core of P³
  (Kosoy III §4).
