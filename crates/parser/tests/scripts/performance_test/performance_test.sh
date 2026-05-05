#!/bin/sh
set -e
cd "$(dirname "$0")/../.."

BASE_DIR="output/performance_test"
PERF_REPEAT="${PERF_REPEAT:-5}"
PERF_COMBINE="${PERF_COMBINE:-100}"
QUICK="${QUICK:-0}"

# ---- helpers ----

run_perf() {
    local mode=$1
    local feat_flag=$2
    local mode_dir="$BASE_DIR/$mode"
    mkdir -p "$mode_dir"

    echo "=========================================="
    echo "  Arena mode: $mode"
    echo "  PERF_REPEAT=$PERF_REPEAT  PERF_COMBINE=$PERF_COMBINE"
    echo "=========================================="

    # ── single-fixture test ──
    echo ""
    echo "[1/2] performance_test (single fixture) ..."

    if [ "$QUICK" = "1" ]; then
        PERF_REPEAT="$PERF_REPEAT" \
            cargo test --test performance_test $feat_flag -- --exact performance_test
    else
        perf stat -e task-clock,cycles,instructions,cache-misses,cache-references,branches,branch-misses \
            -o "$mode_dir/perf_stat.txt" \
            -- env PERF_REPEAT="$PERF_REPEAT" \
            cargo test --test performance_test $feat_flag -- --exact performance_test

        perf record -F 99 -g -o "$mode_dir/perf.data" \
            -- env PERF_REPEAT="$PERF_REPEAT" \
            cargo test --test performance_test $feat_flag -- --exact performance_test
        perf report -i "$mode_dir/perf.data" \
            > "$mode_dir/perf_report.txt"
    fi

    # ── repeated / combined-fixture test ──
    echo ""
    echo "[2/2] performance_test_repeated (COMBINE=$PERF_COMBINE) ..."

    if [ "$QUICK" = "1" ]; then
        PERF_COMBINE="$PERF_COMBINE" \
            cargo test --test performance_test $feat_flag -- --exact performance_test_repeated
    else
        perf stat -e task-clock,cycles,instructions,cache-misses,cache-references,branches,branch-misses \
            -o "$mode_dir/perf_stat_repeated.txt" \
            -- env PERF_COMBINE="$PERF_COMBINE" \
            cargo test --test performance_test $feat_flag -- --exact performance_test_repeated

        perf record -F 99 -g -o "$mode_dir/perf_repeated.data" \
            -- env PERF_COMBINE="$PERF_COMBINE" \
            cargo test --test performance_test $feat_flag -- --exact performance_test_repeated
        perf report -i "$mode_dir/perf_repeated.data" \
            > "$mode_dir/perf_report_repeated.txt"
    fi

    echo ""
    echo "[done] $mode results -> $mode_dir/"
    echo ""
}

# ---- main ----

if [ "$QUICK" = "1" ]; then
    echo ">>> QUICK mode — no perf wrapper, just cargo test <<<"
    echo ""
fi

run_perf "recycle-nodes" "--features recycle-nodes"
run_perf "no-recycle" "--no-default-features"

echo "=========================================="
echo "All done. Output tree:"
echo "  $BASE_DIR/recycle-nodes/"
echo "  $BASE_DIR/no-recycle/"
echo ""
echo "Env overrides:"
echo "  PERF_REPEAT=N    single-fixture repeat count (default 5)"
echo "  PERF_COMBINE=N   combined-fixture multiplier  (default 100)"
echo "  QUICK=1          skip perf, run cargo test directly"
echo "=========================================="
