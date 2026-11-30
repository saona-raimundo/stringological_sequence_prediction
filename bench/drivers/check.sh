#!/bin/bash
# Checks that VmmDriver's "online" mode makes the same guesses as the package
# used as its authors meant it: a model trained on the whole past before
# every guess ("retrain:1").
#
# usage: bench/drivers/check.sh [BYTE_FILE]
#
# Run after building the harness and the driver (see README.md). The
# sequences are the fifteen of the "small" suite, 1024 symbols each, and the
# first 1500 bytes of BYTE_FILE if one is given.
set -euo pipefail
cd "$(dirname "$0")/.."
bench=target/release/strpred-bench
java="java -cp third_party/VMM/inst/java/vmm.jar:third_party/VMM/inst/java/trove.jar:build/java VmmDriver"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
$bench export small 10 > "$tmp/sequences"
if [ $# -ge 1 ]; then
  $bench export head 1500 "$1" >> "$tmp/sequences"
fi
status=0
# ALGORITHM ORDER CONTEXT: the context is longer than the order, so that the
# model trained from scratch is asked from the same position as the online one.
while read -r algorithm order context; do
  $java "$algorithm" "$order" online "$context" < "$tmp/sequences" > "$tmp/online" 2> /dev/null
  $java "$algorithm" "$order" retrain:1 "$context" < "$tmp/sequences" > "$tmp/retrain" 2> /dev/null
  echo -n "$algorithm, order $order: "
  $bench agree "$tmp/online" "$tmp/retrain" "$context" | tail -1 || status=1
done <<'SPECS'
ppmc 2 3
ppmc 5 6
ppmc 12 13
bctw 8 16
bctw 16 32
SPECS
exit $status
