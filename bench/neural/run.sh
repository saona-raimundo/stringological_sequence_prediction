#!/bin/bash
# The runs of NEURAL.md: the predictors of the crate against the Transformer
# of "Learning Universal Predictors" (Grau-Moya et al., ICML 2024), trained
# with the code of that paper on four processor cores.
#
# usage: bench/neural/run.sh STAGE...
#
#   sets      the test sets (seed 1000003)
#   sweep     the learning rates: six short runs on the classes
#   train     the training runs (seed 1 of every source)
#   ctw       the paper's Context Tree Weighting on the binary test sets
#   predict   the trained networks on the test sets
#   score     regret and accuracy of everything: neural/results/scores
#   timing    how long a symbol takes, one predictor at a time on an idle machine
#   more      what one seed and one hour leave open: other seeds of the network,
#             and a run twice as long on the classes
#   paired    the networks of `more` against the other predictors, sequence by
#             sequence: neural/results/scores/paired.md
#   figures   the figures of NEURAL.md
#
# Run after building the harness and setting up the drivers
# (drivers/README.md), and `neural/check.sh`. The stages are to be run in
# this order; `sweep` and `train` take about three hours on four cores, and
# `more` two.
#
#   WORK     where the large files go: test sets, parameters, predictions
#            (default neural/work, which Git ignores)
#   PYTHON   the interpreter of the environment (default venv-small/bin/python)
#   THREADS  the threads of `score` (default 4)
set -euo pipefail
cd "$(dirname "$0")/.."
bench=$PWD/target/release/strpred-bench
python=${PYTHON:-venv-small/bin/python}
work=${WORK:-neural/work}
results=neural/results
transformer="$python -I drivers/python/transformer_deepmind.py"
test_seed=1000003
train_seed=1
mkdir -p "$work"/{test,runs/sweep,runs/main,pred} $results/{train,scores,checkpoints}

# The first 6000 sequences of 256 symbols, as in the paper; fewer of the
# longer ones, which take the slowest predictors a while.
sets() {
  for source in classes voms voms-text utm2 utm17; do
    $bench sample --test "$work/test/$source.256" $source $test_seed 6000 256
  done
  for source in classes voms utm2 utm17; do
    $bench sample --test "$work/test/$source.1024" $source $test_seed 2000 1024
  done
  $bench sample --test "$work/test/classes.8192" classes $test_seed 300 8192
}

# run CORE SOURCE STEPS RATE OUT SAVES [FROM_STEP [FALL_FROM [SEED]]]: one
# network of size S on one core, on the endless stream of a source. With
# FROM_STEP, from the parameters saved after that many steps, the stream
# taken up where it was left. With FALL_FROM, the rate falls linearly from
# that step on, to zero at the last step. SEED is that of the initial
# parameters (0); the stream is the same for every seed.
run() {
  local core=$1 source=$2 steps=$3 rate=$4 out=$5 saves=$6 from=${7:-0} fall=${8:-} seed=${9:-}
  local vocab=2 resume=
  [ "$source" = utm17 ] && vocab=17
  [ "$from" -gt 0 ] && resume="--resume $out.step$from.npz"
  $bench sample "$source" $train_seed 0 256 | tail -c +$((from * 128 * 256 + 1)) |
    taskset -c "$core" $transformer train third_party S $vocab "$steps" "$out" --lr "$rate" --save "$saves" \
      ${fall:+--decay $fall} ${seed:+--seed $seed} $resume
}

sweep() {
  local s=$work/runs/sweep/classes.S.lr
  run 0 classes 3000 1e-4 ${s}1e-4 1000,3000 &
  run 1 classes 3000 3e-4 ${s}3e-4 1000,3000 &
  run 2 classes 3000 1e-3 ${s}1e-3 1000,3000 &
  run 3 classes 3000 3e-3 ${s}3e-3 1000,3000 &
  wait
  run 0 classes 3000 1e-2 ${s}1e-2 1000,3000 &
  run 1 classes 1000 3e-2 ${s}3e-2 1000 &
  wait
}

# Two schedules. `lr1e-2`, for every source: the best rate of the sweep,
# 0.01, for 3000 steps, then falling to zero at step 8000, which is an hour
# of one core. `lr3e-3`, for comparison on the three binary sources: the
# rate 0.003 throughout (8000 steps on the classes, 6000 on the others).
train() {
  local m=$work/runs/main saves=300,1000,2000,3000,4000,6000 rate file source
  # On the classes both go on from where the sweep left them.
  for rate in 3e-3 1e-2; do
    for file in log step1000.npz step3000.npz; do
      cp "$work/runs/sweep/classes.S.lr$rate.$file" "$m/classes.S.lr$rate.$file"
    done
  done
  run 0 classes 8000 3e-3 $m/classes.S.lr3e-3 4000,6000,8000 3000 &
  run 1 classes 8000 1e-2 $m/classes.S.lr1e-2 4000,6000,8000 3000 3000 &
  run 2 voms 6000 3e-3 $m/voms.S.lr3e-3 $saves &
  run 3 utm2 6000 3e-3 $m/utm2.S.lr3e-3 $saves &
  wait
  run 1 voms 8000 1e-2 $m/voms.S.lr1e-2 $saves,8000 0 3000 &
  run 2 utm2 8000 1e-2 $m/utm2.S.lr1e-2 $saves,8000 0 3000 &
  run 3 utm17 8000 1e-2 $m/utm17.S.lr1e-2 $saves,8000 0 3000 &
  wait
}

ctw() {
  local set
  for set in classes.256 voms.256 voms-text.256 utm2.256 classes.1024 voms.1024 utm2.1024 classes.8192; do
    [ -e "$work/pred/$set.ctw24.info" ] ||
      $python -I drivers/python/ctw_deepmind.py third_party 24 "$work/pred/$set.ctw24" < "$work/test/$set.seq"
  done
}

# network SET RUN STEP [window]: the predictions of a saved network on a test set.
network() {
  local set=$1 name=$2 step=$3 window=${4:-}
  local vocab=2 out="$work/pred/$set.$name.step$step" saved="$work/runs/main/$name.step$step.npz"
  [ "${set%%.*}" = utm17 ] && vocab=17
  [ -e "$out${window:+.window}.info" ] && return
  # Without the training runs: the parameters kept in the repository.
  [ -e "$saved" ] || saved="$results/checkpoints/$name.step$step.npz"
  if [ -n "$window" ]; then
    $transformer predict third_party S $vocab "$saved" "$out.window" --window 256 < "$work/test/$set.seq"
  else
    $transformer predict third_party S $vocab "$saved" "$out" --batch 16 < "$work/test/$set.seq"
  fi
}

predict() {
  local source step set
  for source in classes voms utm2; do
    for step in 1000 3000 6000; do
      network $source.256 $source.S.lr3e-3 $step
    done
    for step in 1000 3000 6000 8000; do
      network $source.256 $source.S.lr1e-2 $step
    done
    # What a network trained on one source makes of another.
    for set in classes voms utm2; do
      [ $set = $source ] || network $set.256 $source.S.lr1e-2 8000
    done
    # Beyond the length of training: the whole sequence at once, as the paper
    # does, and through a window of the length of training.
    network $source.1024 $source.S.lr1e-2 8000
    network $source.1024 $source.S.lr1e-2 8000 window
  done
  network classes.256 classes.S.lr3e-3 8000
  network classes.8192 classes.S.lr1e-2 8000 window
  for step in 1000 3000 6000 8000; do
    network utm17.256 utm17.S.lr1e-2 $step
  done
  network utm17.1024 utm17.S.lr1e-2 8000
  network utm17.1024 utm17.S.lr1e-2 8000 window
}

# table NAME TEST_SET ARGUMENTS...: `regret` on a test set, into
# results/scores/NAME.*. Every table is made once: `score` can be run again
# when more predictions are there, and makes what is missing.
table() {
  local name=$1 set=$2 argument programs=
  shift 2
  [ -s "$results/scores/$name.md" ] && return
  for argument in "$@"; do
    if [ -n "$programs" ] && [ ! -e "${argument#*=}.lp" ]; then
      echo "$name: not made, ${argument#*=} is not there yet" >&2
      return
    fi
    [ "$argument" = -- ] && programs=yes
  done
  # Two runs of `score` at once do not make the same table. A run that is
  # stopped leaves its lock behind.
  mkdir "$results/scores/$name.lock" 2> /dev/null || return 0
  $bench regret "$work/test/$set" --threads "${THREADS:-4}" --csv "$results/scores/$name" "$@" > "$results/scores/$name.tmp"
  mv "$results/scores/$name.tmp" "$results/scores/$name.md"
  # The per-sequence files are large and can be made again.
  mkdir -p "$work/scores" && mv "$results/scores/$name.sequences.csv" "$work/scores/"
  rmdir "$results/scores/$name.lock"
}

# steps SET RUN LABEL STEP...: the arguments that name the saved networks of a run.
steps() {
  local set=$1 name=$2 label=$3 step
  shift 3
  for step in "$@"; do printf '%s\n' "$label, $step steps=$work/pred/$set.$name.step$step"; done
}

# What is kept in the repository: the logs of training and the parameters
# that were run on the test sets. The runs on the classes go on from the
# sweep, and their logs replace the sweep's.
keep() {
  local file
  [ -e "$work/runs/main/classes.S.lr1e-2.log" ] || return 0
  cp $work/runs/sweep/*.log $results/train/
  cp $work/runs/main/*.log $results/train/
  for file in $work/runs/main/*.step{1000,3000,6000,8000,16000}.npz; do
    if [ -e "$file" ]; then cp "$file" $results/checkpoints/; fi
  done
}

score() {
  local p=$work/pred
  local ctw="CTW, depth 24 (DeepMind)" constant="Transformer S (rate 0.003)" falling="Transformer S (rate 0.01, then falling)"
  local IFS=$'\n' source set binary
  table classes.256 classes.256 --title "The classes" -- \
    "$ctw=$p/classes.256.ctw24" \
    $(steps classes.256 classes.S.lr3e-3 "$constant" 1000 3000 6000 8000) \
    $(steps classes.256 classes.S.lr1e-2 "$falling" 1000 3000 6000 8000) \
    "Transformer S trained on Markov sources=$p/classes.256.voms.S.lr1e-2.step8000" \
    "Transformer S trained on outputs of programs=$p/classes.256.utm2.S.lr1e-2.step8000"
  table voms.256 voms.256 --title "Variable-order Markov sources" -- \
    "$ctw=$p/voms.256.ctw24" \
    $(steps voms.256 voms.S.lr3e-3 "$constant" 1000 3000 6000) \
    $(steps voms.256 voms.S.lr1e-2 "$falling" 1000 3000 6000 8000) \
    "Transformer S trained on the classes=$p/voms.256.classes.S.lr1e-2.step8000" \
    "Transformer S trained on outputs of programs=$p/voms.256.utm2.S.lr1e-2.step8000"
  table voms-text.256 voms-text.256 --own none \
    --title "Variable-order Markov sources, the tree read as in the text of the paper" -- \
    "$ctw=$p/voms-text.256.ctw24"
  table utm2.256 utm2.256 --title "Outputs of random programs, 2 symbols" -- \
    "$ctw=$p/utm2.256.ctw24" \
    $(steps utm2.256 utm2.S.lr3e-3 "$constant" 1000 3000 6000) \
    $(steps utm2.256 utm2.S.lr1e-2 "$falling" 1000 3000 6000 8000) \
    "Transformer S trained on the classes=$p/utm2.256.classes.S.lr1e-2.step8000" \
    "Transformer S trained on Markov sources=$p/utm2.256.voms.S.lr1e-2.step8000"
  table utm17.256 utm17.256 --title "Outputs of random programs, 17 symbols" -- \
    $(steps utm17.256 utm17.S.lr1e-2 "$falling" 1000 3000 6000 8000)
  for source in "classes:The classes" "voms:Variable-order Markov sources" "utm2:Outputs of random programs, 2 symbols" \
    "utm17:Outputs of random programs, 17 symbols"; do
    set=${source%%:*}.1024
    # Context Tree Weighting is for two symbols.
    [ $set = utm17.1024 ] && binary= || binary="$ctw=$p/$set.ctw24"
    table $set $set --at 256,512,1024 --title "${source##*:}, up to 1024" -- $binary \
      "Transformer S, the whole sequence=$p/$set.${source%%:*}.S.lr1e-2.step8000" \
      "Transformer S, a window of 256=$p/$set.${source%%:*}.S.lr1e-2.step8000.window"
  done
  table classes.8192 classes.8192 --at 256,1024,4096,8192 --title "The classes, up to 8192" -- \
    "$ctw=$p/classes.8192.ctw24" \
    "Transformer S, a window of 256=$p/classes.8192.classes.S.lr1e-2.step8000.window"
  # The two cheapest predictors and their mixture, on their own; and the
  # four that are left without the slowest, P³.
  for set in classes.256 voms.256 utm2.256 utm17.256; do
    table $set.pair $set --own lzp,bm --title "${set%.256}: LZP and Berlekamp-Massey alone"
    table $set.four $set --own lzp,tp2,tp3,bm --title "${set%.256}: the predictors without P³"
  done
  table classes.1024.pair classes.1024 --own lzp,bm --at 256,512,1024 \
    --title "The classes, up to 1024: LZP and Berlekamp-Massey alone"
  table classes.1024.four classes.1024 --own lzp,tp2,tp3,bm --at 256,512,1024 \
    --title "The classes, up to 1024: the predictors without P³"
  table classes.8192.pair classes.8192 --own lzp,bm --at 256,1024,4096,8192 \
    --title "The classes, up to 8192: LZP and Berlekamp-Massey alone"
  table classes.8192.four classes.8192 --own lzp,tp2,tp3,bm --at 256,1024,4096,8192 \
    --title "The classes, up to 8192: the predictors without P³"
  keep
}

# timed NAME TEST_SET ARGUMENTS...: `regret` on one thread, into
# results/scores/NAME.*, unless it is there.
timed() {
  local name=$1 set=$2
  shift 2
  [ -s "$results/scores/$name.md" ] && return
  $bench regret "$work/test/$set" --threads 1 --csv "$results/scores/$name" "$@" > "$results/scores/$name.tmp"
  mv "$results/scores/$name.tmp" "$results/scores/$name.md"
  rm -f "$results/scores/$name.sequences.csv"
}

# One thread, nothing else running: the microseconds per symbol of
# NEURAL.md, and the seconds per step of training. Like `score`, it makes
# what is missing.
timing() {
  local p=$work/pred pair size steps set
  $bench sample --test "$work/test/classes.time" classes $test_seed 1000 256
  $bench sample --test "$work/test/classes.time1024" classes $test_seed 300 1024
  $bench sample --test "$work/test/classes.time8192" classes $test_seed 50 8192
  for set in classes.time classes.time8192; do
    [ -e "$p/$set.ctw24.info" ] ||
      $python -I drivers/python/ctw_deepmind.py third_party 24 "$p/$set.ctw24" < "$work/test/$set.seq"
  done
  for pair in S:40 M:12 L:6; do
    # A few steps of training of each size, one line of the log per step: the
    # time of a step. Parameters that have learnt nothing take as long as any
    # to run.
    size=${pair%%:*} steps=${pair##*:}
    [ -e "$p/classes.time.$size.info" ] && continue
    $bench sample classes $train_seed $((steps * 128)) 256 |
      $transformer train third_party $size 2 $steps "$p/untrained.$size" --log 1
    cp "$p/untrained.$size.log" $results/train/timing.$size.log
    $transformer predict third_party $size 2 "$p/untrained.$size.step$steps.npz" \
      "$p/classes.time.$size" < "$work/test/classes.time.seq"
  done
  # A long sequence, through a window of the length of training.
  [ -e "$p/classes.time8192.S.window.info" ] ||
    $transformer predict third_party S 2 "$p/untrained.S.step40.npz" "$p/classes.time8192.S.window" \
      --window 256 < "$work/test/classes.time8192.seq"
  timed timing.256 classes.time --title "Time per symbol, 256 symbols" -- \
    "CTW, depth 24 (DeepMind)=$p/classes.time.ctw24" "Transformer S, not trained=$p/classes.time.S" \
    "Transformer M, not trained=$p/classes.time.M" "Transformer L, not trained=$p/classes.time.L"
  timed timing.256.pair classes.time --own lzp,bm \
    --title "Time per symbol, 256 symbols: LZP and Berlekamp-Massey alone"
  timed timing.256.four classes.time --own lzp,tp2,tp3,bm \
    --title "Time per symbol, 256 symbols: the predictors without P³"
  timed timing.1024 classes.time1024 --at 1024 --title "Time per symbol, 1024 symbols"
  timed timing.8192 classes.time8192 --at 8192 --title "Time per symbol, 8192 symbols" -- \
    "CTW, depth 24 (DeepMind)=$p/classes.time8192.ctw24" \
    "Transformer S, not trained, a window of 256=$p/classes.time8192.S.window"
  timed timing.8192.pair classes.time8192 --own lzp,bm --at 8192 \
    --title "Time per symbol, 8192 symbols: LZP and Berlekamp-Massey alone"
  timed timing.8192.four classes.time8192 --own lzp,tp2,tp3,bm --at 8192 \
    --title "Time per symbol, 8192 symbols: the predictors without P³"
  # Class by class, on long sequences: where each predictor of the crate is
  # slow. The roster is not in its usual order, so that the vote is not run.
  for source in periodic sturmian morphic automatic lfsr zipline; do
    $bench sample --test "$work/test/$source.time8192" $source $test_seed 12 8192
    timed timing.8192.$source $source.time8192 --own bm,lzp,tp2,tp3,p3 --at 8192 \
      --title "Time per symbol, 8192 symbols: $source sequences"
  done
}

# What one seed and one hour leave open. The network of `train` from other
# initial parameters: three more on the classes, one more on each of the
# other sources. And on the classes a run twice as long: the rate 0.01 for
# 6000 steps, then falling to zero at step 16000. A run whose parameters
# are there, or are kept in the repository, is not made again. Then every
# one of these networks on the test sets.
saved() {
  [ -e "$work/runs/main/$1.npz" ] || [ -e "$results/checkpoints/$1.npz" ]
}

again() {
  local core=$1 source=$2 seed=$3 name=$2.S.seed$3
  saved "$name.step8000" || run "$core" "$source" 8000 1e-2 "$work/runs/main/$name" 8000 0 3000 "$seed"
}

# seeded SET SOURCE LABEL TAIL FILE_TAIL SEED...: the arguments that name
# the networks trained on a source, one for each seed, on a test set. Seed 0
# is the network of `train`.
seeded() {
  local set=$1 source=$2 label=$3 tail=$4 file_tail=$5 seed name
  shift 5
  for seed in "$@"; do
    name=$source.S.seed$seed
    [ "$seed" = 0 ] && name=$source.S.lr1e-2
    printf '%s\n' "$label, seed $seed$tail=$work/pred/$set.$name.step8000$file_tail"
  done
}

more() {
  local m=$work/runs/main p=$work/pred seed source set length rows
  local own="Transformer S" steps=", 8000 steps" window=", a window of 256"
  local on_classes="Transformer S trained on the classes" on_voms="Transformer S trained on Markov sources"
  local on_utm2="Transformer S trained on outputs of programs"
  saved classes.S.long.step16000 || run 0 classes 16000 1e-2 $m/classes.S.long 8000,16000 0 6000 &
  (again 1 classes 1 && again 1 classes 3) &
  (again 2 classes 2 && again 2 voms 1) &
  (again 3 utm17 1 && again 3 utm2 1) &
  wait
  # At the length of training: every network on its source and on the others.
  for set in classes.256 voms.256 utm2.256; do
    for seed in 1 2 3; do
      network $set classes.S.seed$seed 8000
    done
    network $set voms.S.seed1 8000
    network $set utm2.S.seed1 8000
  done
  network utm17.256 utm17.S.seed1 8000
  network classes.256 classes.S.long 8000
  network classes.256 classes.S.long 16000
  mapfile -t rows < <(
    seeded classes.256 classes "$own" "$steps" "" 0 1 2 3
    echo "Transformer S, twice as long, after 8000 steps=$p/classes.256.classes.S.long.step8000"
    echo "Transformer S, twice as long, 16000 steps=$p/classes.256.classes.S.long.step16000"
    seeded classes.256 voms "$on_voms" "" "" 0 1
    seeded classes.256 utm2 "$on_utm2" "" "" 0 1
  )
  table classes.256.more classes.256 --own none --title "The classes: other seeds, and a longer run" -- "${rows[@]}"
  mapfile -t rows < <(
    seeded voms.256 voms "$own" "$steps" "" 0 1
    seeded voms.256 classes "$on_classes" "" "" 0 1 2 3
    seeded voms.256 utm2 "$on_utm2" "" "" 0 1
  )
  table voms.256.more voms.256 --own none --title "Variable-order Markov sources: other seeds" -- "${rows[@]}"
  mapfile -t rows < <(
    seeded utm2.256 utm2 "$own" "$steps" "" 0 1
    seeded utm2.256 classes "$on_classes" "" "" 0 1 2 3
    seeded utm2.256 voms "$on_voms" "" "" 0 1
  )
  table utm2.256.more utm2.256 --own none --title "Outputs of random programs, 2 symbols: other seeds" -- "${rows[@]}"
  mapfile -t rows < <(seeded utm17.256 utm17 "$own" "$steps" "" 0 1)
  table utm17.256.more utm17.256 --own none --title "Outputs of random programs, 17 symbols: another seed" -- "${rows[@]}"
  # Beyond it, through a window: the other seed of each of the paper's
  # sources, and on the classes every network.
  for source in voms utm2 utm17; do
    network $source.1024 $source.S.seed1 8000 window
    mapfile -t rows < <(seeded $source.1024 $source "$own" "$window" .window 0 1)
    table $source.1024.more $source.1024 --own none --at 256,512,1024 \
      --title "$source, up to 1024: another seed" -- "${rows[@]}"
  done
  for length in "1024:256,512,1024" "8192:256,1024,4096,8192"; do
    set=classes.${length%%:*}
    for seed in 1 2 3; do
      network $set classes.S.seed$seed 8000 window
    done
    network $set classes.S.long 16000 window
    mapfile -t rows < <(
      seeded $set classes "$own" "$window" .window 0 1 2 3
      echo "Transformer S, twice as long$window=$p/$set.classes.S.long.step16000.window"
    )
    table $set.more $set --own none --at "${length##*:}" \
      --title "The classes, up to ${length%%:*}: other seeds, and a longer run" -- "${rows[@]}"
  done
  keep
}

# The tables give a mean and its error for every predictor. Two predictors
# on one test set are told apart by the differences on each sequence, which
# the tables of `score` and `more` leave in WORK.
paired() {
  $python -I neural/paired.py "$work/scores" > "$results/scores/paired.tmp"
  mv "$results/scores/paired.tmp" "$results/scores/paired.md"
}

figures() {
  $python -I neural/figures.py $results ../figures
}

if [ "${1:-}" = network ]; then
  "$@" # one network on one test set: network SET RUN STEP [window]
  exit
fi
for stage in "$@"; do
  case $stage in
    sets | sweep | train | ctw | predict | score | timing | more | paired | figures) $stage ;;
    *)
      echo "unknown stage: $stage" >&2
      exit 2
      ;;
  esac
done
