#!/bin/bash
# Checks what the comparison of NEURAL.md rests on, against the code released
# with "Learning Universal Predictors" (Grau-Moya et al., ICML 2024):
#
#   * the two generators that the harness ports from it (`sources.rs`) make
#     what that code makes: programs, their outputs, the probabilities of the
#     Markov sources;
#   * the network that is trained has the numbers of parameters of the
#     paper's Table 2.
#
# usage: bench/neural/check.sh
#
# Run after building the harness and cloning the code (drivers/README.md).
# PYTHON is the interpreter of the environment described there; the default
# is venv-small/bin/python.
set -euo pipefail
cd "$(dirname "$0")/.."
bench=target/release/strpred-bench
python=${PYTHON:-venv-small/bin/python}
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
{
  $bench sample --trace utm17 7 3000 256
  $bench sample --trace utm2 7 2000 256
  $bench sample --trace utm17 8 300 1024
  $bench sample --trace voms 7 3000 256
  $bench sample --trace voms-text 7 3000 256
} > "$tmp/traces"
"$python" -I drivers/python/check_sources.py third_party < "$tmp/traces"
"$python" -I drivers/python/transformer_deepmind.py count third_party 2 | tee "$tmp/count"
diff "$tmp/count" <(printf 'S: 6498 parameters\nM: 199170 parameters\nL: 4733442 parameters\n')
echo "the sizes are those of the paper's Table 2"
