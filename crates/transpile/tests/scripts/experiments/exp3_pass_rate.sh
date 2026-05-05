#!/bin/bash
# Experiment 3: End-to-End Pass Rate
# Usage: ./exp3_pass_rate.sh

PROJECT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$PROJECT_ROOT"

# Shared runtime project (same as output_verify_test)
RUNTIME_DIR="/tmp/ada2rust_runtime_tests"
RESULTS="$PROJECT_ROOT/crates/transpile/tests/output/experiments"
mkdir -p "$RESULTS" "$RUNTIME_DIR/src"

# Init project once (idempotent)
cat > "$RUNTIME_DIR/Cargo.toml" << TOML
[package]
name = "a2r-test"
version = "0.1.0"
edition = "2024"
[dependencies]
ada-runtime = { path = "$PROJECT_ROOT/crates/ada-runtime" }
ada-runtime-macros = { path = "$PROJECT_ROOT/crates/ada-runtime-macros" }
TOML

echo "=== Experiment 3: Pass Rate ==="
echo ""

PASS_REPORT="$RESULTS/exp3_pass_rate.csv"
echo "Fixture,Category,Parse,SynValidate,Compile,Run,Output,Notes" > "$PASS_REPORT"

total=0; p_parse=0; p_syn=0; p_compile=0; p_run=0; p_output=0

for dir in simple medium advance perf; do
    for f in "$PROJECT_ROOT/crates/transpile/tests/fixtures/$dir"/*.adb; do
        [ ! -f "$f" ] && continue
        name=$(basename "$f" .adb)
        total=$((total + 1))
        parse="FAIL"; syn="FAIL"; compile="FAIL"; run="FAIL"; output="FAIL"; notes=""

        result=$(cargo run --quiet --bin ada2rust -- "$f" 2>/dev/null || true)
        if ! echo "$result" | grep -q "Parse completed"; then
            echo "$name,$dir,$parse,$syn,$compile,$run,$output,$notes" >> "$PASS_REPORT"
            continue
        fi
        parse="PASS"; p_parse=$((p_parse + 1))

        gen_code=$(echo "$result" | sed -n '/^fn /,/^=*$/p' | head -n -1)
        if [ -z "$gen_code" ]; then
            echo "$name,$dir,$parse,$syn,$compile,$run,$output,$notes" >> "$PASS_REPORT"
            continue
        fi
        syn="PASS"; p_syn=$((p_syn + 1))

        fn_name=$(echo "$gen_code" | head -1 | sed 's/fn \([a-z_0-9]*\).*/\1/')
        cat > "$RUNTIME_DIR/src/main.rs" << RSEOF
#[allow(warnings)]
use ada_runtime::standard::*;
$gen_code
fn main() { ${fn_name}(); }
RSEOF

        rm -rf "$RUNTIME_DIR/target"
        cd "$RUNTIME_DIR"
        if cargo build --quiet 2>/dev/null; then
            compile="PASS"; p_compile=$((p_compile + 1))
            actual_output=$(cargo run --quiet 2>/dev/null || echo "RUNTIME_ERR")
            cd "$PROJECT_ROOT"
            if [ "$actual_output" != "RUNTIME_ERR" ]; then
                run="PASS"; p_run=$((p_run + 1))
                [ -n "$actual_output" ] && output="PASS" && p_output=$((p_output + 1))
                notes=$(echo "$actual_output" | tr '\n' ' ')
            fi
        else
            cd "$PROJECT_ROOT"
        fi

        echo "$name,$dir,$parse,$syn,$compile,$run,$output,$notes" >> "$PASS_REPORT"
        printf "  %-30s %s\n" "$dir/$name" "$parse→$syn→$compile→$run [$notes]"
    done
done

echo ""
echo "=== Pass Rate Summary ==="
printf "%-15s %3s/%-3s %6s\n" "Stage" "Pass" "Total" "Rate"
for stage in "Parse:$p_parse" "TokenStream:$p_syn" "Compile:$p_compile" "Run:$p_run" "Output:$p_output"; do
    sname="${stage%%:*}"
    scount="${stage##*:}"
    pct=$(echo "scale=1; $scount*100/$total" | bc 2>/dev/null || echo "0")
    printf "%-15s %3s/%-3s %5.1f%%\n" "$sname" "$scount" "$total" "$pct"
done
echo ""
echo "Report: $PASS_REPORT"