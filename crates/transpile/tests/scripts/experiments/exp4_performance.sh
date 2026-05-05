#!/bin/bash
# Experiment 4: Performance Comparison (Ada GNAT vs Rust transpiled)
# Uses shared runtime project (same as output_verify_test) for offline builds
# Benchmarks: auto-discovered from crates/transpile/tests/fixtures/perf/
# Usage: ./exp4_performance.sh [runs=10]

PROJECT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$PROJECT_ROOT"
RUNS=${1:-500}
AMPLIFY=1          # Inner loop amplifies time for nanosecond measurement precision
RESULTS="$PROJECT_ROOT/crates/transpile/tests/output/experiments"
WORKDIR="/tmp/ada2rust_exp4"
RUNTIME_DIR="/tmp/ada2rust_runtime_tests"
mkdir -p "$RESULTS" "$WORKDIR" "$RUNTIME_DIR/src"

# Init shared runtime project (idempotent)
cat > "$RUNTIME_DIR/Cargo.toml" << TOML
[package]
name = "a2r-test"
version = "0.1.0"
edition = "2024"
[dependencies]
ada-runtime = { path = "$PROJECT_ROOT/crates/ada-runtime" }
ada-runtime-macros = { path = "$PROJECT_ROOT/crates/ada-runtime-macros" }
TOML

PERF_REPORT="$RESULTS/exp4_performance.csv"
echo "Benchmark,Ada_Debug_ms,Ada_Release_ms,Rust_Debug_ms,Rust_Release_ms,RustRel_vs_AdaRel" > "$PERF_REPORT"

echo "=== Experiment 4: Performance ==="
echo "Runs per benchmark: $RUNS"
echo ""

# Check GNAT
if ! command -v gnatmake &>/dev/null; then
    echo "ERROR: gnatmake not found"
    exit 1
fi

# Auto-discover perf fixtures
PERF_DIR="$PROJECT_ROOT/crates/transpile/tests/fixtures/perf"
shopt -s nullglob
BENCH_FILES=("$PERF_DIR"/*.adb)
shopt -u nullglob

for adb_path in "${BENCH_FILES[@]}"; do
    bench_name=$(basename "$adb_path" .adb)
    fn_name=$(grep -oP 'procedure\s+\K\w+' "$adb_path" | head -1)
    [ -z "$fn_name" ] && { echo "  SKIP $bench_name (no procedure found)"; continue; }

    echo "--- $bench_name ---"

    gen_code=$(cargo run --quiet --bin ada2rust -- "$adb_path" 2>/dev/null \
        | sed -n '/^fn /,/^=*$/p' | head -n -1)
    [ -z "$gen_code" ] && { echo "    Transpile FAIL"; continue; }

    # Use the actual generated Rust function name (mapped from Ada)
    rust_fn=$(echo "$gen_code" | head -1 | sed 's/fn \([a-z_0-9]*\).*/\1/')
    [ -z "$rust_fn" ] && { echo "    No fn name found"; continue; }

    # ── Rust benchmark (shared project, debug + release, timed by shell) ──
    cat > "$RUNTIME_DIR/src/main.rs" << RSEOF
#[allow(warnings)]
use ada_runtime::standard::*;
$gen_code
fn main() { $rust_fn(); }
RSEOF

    # Rust debug
    rm -rf "$RUNTIME_DIR/target"
    cd "$RUNTIME_DIR"
    if ! cargo build --quiet 2>/dev/null; then
        echo "    Rust debug build FAIL"
        cd "$PROJECT_ROOT"; continue
    fi
    rust_debug_total=0
    for i in $(seq 1 $RUNS); do
        start_ns=$(date +%s%N)
        for _ in $(seq 1 $AMPLIFY); do ./target/debug/a2r-test > /dev/null 2>&1; done
        end_ns=$(date +%s%N)
        elapsed=$(( (end_ns - start_ns) / AMPLIFY / 1000 ))
        rust_debug_total=$((rust_debug_total + elapsed))
    done

    # Rust release
    if ! cargo build --release --quiet 2>/dev/null; then
        echo "    Rust release build FAIL"
        cd "$PROJECT_ROOT"; continue
    fi
    rust_release_total=0
    for i in $(seq 1 $RUNS); do
        start_ns=$(date +%s%N)
        for _ in $(seq 1 $AMPLIFY); do ./target/release/a2r-test > /dev/null 2>&1; done
        end_ns=$(date +%s%N)
        elapsed=$(( (end_ns - start_ns) / AMPLIFY / 1000 ))
        rust_release_total=$((rust_release_total + elapsed))
    done
    cd "$PROJECT_ROOT"

    # ── Ada benchmark with GNAT (compile as-is, time with nanosecond precision + loop) ──
    mkdir -p "$WORKDIR/$bench_name"
    cp "$adb_path" "$WORKDIR/$bench_name/bench.adb"

    cd "$WORKDIR/$bench_name"
    rm -f *.o *.ali bench_ada_*

    # Debug build
    if ! gnatmake -q -gnat95 -g -O0 bench.adb -o bench_ada_debug 2>/dev/null; then
        echo "    Ada debug build FAIL"
        cd "$PROJECT_ROOT"; continue
    fi
    ada_debug_total=0
    for i in $(seq 1 $RUNS); do
        start_ns=$(date +%s%N)
        for _ in $(seq 1 $AMPLIFY); do ./bench_ada_debug > /dev/null 2>&1; done
        end_ns=$(date +%s%N)
        elapsed=$(( (end_ns - start_ns) / AMPLIFY / 1000 ))
        ada_debug_total=$((ada_debug_total + elapsed))
    done

    # Release build
    if ! gnatmake -q -gnat95 -O3 -gnatn bench.adb -o bench_ada_release 2>/dev/null; then
        echo "    Ada release build FAIL"
        cd "$PROJECT_ROOT"; continue
    fi
    ada_release_total=0
    for i in $(seq 1 $RUNS); do
        start_ns=$(date +%s%N)
        for _ in $(seq 1 $AMPLIFY); do ./bench_ada_release > /dev/null 2>&1; done
        end_ns=$(date +%s%N)
        elapsed=$(( (end_ns - start_ns) / AMPLIFY / 1000 ))
        ada_release_total=$((ada_release_total + elapsed))
    done
    cd "$PROJECT_ROOT"

    # Metrics
    rust_debug_ms=$(echo "scale=3; $rust_debug_total / $RUNS / 1000" | bc 2>/dev/null || echo "0")
    rust_release_ms=$(echo "scale=3; $rust_release_total / $RUNS / 1000" | bc 2>/dev/null || echo "0")
    ada_debug_ms=$(echo "scale=3; $ada_debug_total / $RUNS / 1000" | bc 2>/dev/null || echo "0")
    ada_release_ms=$(echo "scale=3; $ada_release_total / $RUNS / 1000" | bc 2>/dev/null || echo "0")
    speedup=$(echo "scale=2; $ada_release_total / $rust_release_total" | bc 2>/dev/null || echo "1")

    echo "  Ada:   debug=${ada_debug_ms}ms  release=${ada_release_ms}ms"
    echo "  Rust:  debug=${rust_debug_ms}ms  release=${rust_release_ms}ms"
    echo "  Speedup (Rust rel / Ada rel): ${speedup}x"

    echo "$bench_name,$ada_debug_ms,$ada_release_ms,$rust_debug_ms,$rust_release_ms,$speedup" >> "$PERF_REPORT"
done

echo ""
echo "=== Performance Summary ==="
column -t -s, "$PERF_REPORT"
echo ""
echo "Full report: $PERF_REPORT"
echo "Experiment 4 complete."