#!/bin/bash
# Experiment 2: Readability (warnings + comment retention)
# Usage: ./exp2_readability.sh

PROJECT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$PROJECT_ROOT"

RUNTIME_DIR="/tmp/ada2rust_runtime_tests"
RESULTS="$PROJECT_ROOT/crates/transpile/tests/output/experiments"
mkdir -p "$RESULTS" "$RUNTIME_DIR/src"

# Init shared runtime project
cat > "$RUNTIME_DIR/Cargo.toml" << TOML
[package]
name = "a2r-test"
version = "0.1.0"
edition = "2024"
[dependencies]
ada-runtime = { path = "$PROJECT_ROOT/crates/ada-runtime" }
ada-runtime-macros = { path = "$PROJECT_ROOT/crates/ada-runtime-macros" }
TOML

REPORT="$RESULTS/exp2_readability.csv"
echo "Fixture,Category,AdaComments,RustComments,CommentRetentionPct,TotalWarnings,SnakeCaseWarn,NonCamelWarn,UnusedWarn,OtherWarn" > "$REPORT"

total_ada=0; total_rust=0; total_warn=0; count=0

echo "=== Experiment 2: Readability ==="
echo ""

for dir in simple medium advance perf; do
    for f in "$PROJECT_ROOT/crates/transpile/tests/fixtures/$dir"/*.adb; do
        [ ! -f "$f" ] && continue
        name=$(basename "$f" .adb)
        count=$((count + 1))

        # Comment counts
        ada_c=$(grep -c '^\s*--' "$f" 2>/dev/null 2>/dev/null | head -1 || echo 0)
        total_ada=$((total_ada + ada_c))

        gen_code=$(cargo run --quiet --bin ada2rust -- "$f" 2>/dev/null | sed -n '/^fn /,/^=*$/p' | head -n -1)
        [ -z "$gen_code" ] && continue

        rust_c=$(echo "$gen_code" | grep -c '^\s*//' 2>/dev/null 2>/dev/null | head -1 || echo 0)
        total_rust=$((total_rust + rust_c))
        comment_pct=$(( ada_c > 0 ? rust_c * 100 / ada_c : 0 ))

        # Warnings
        fn_name=$(echo "$gen_code" | head -1 | sed 's/fn \([a-z_0-9]*\).*/\1/')
        cat > "$RUNTIME_DIR/src/main.rs" << RSEOF
use ada_runtime::standard::*;
$gen_code
fn main() { ${fn_name}(); }
RSEOF

        rm -rf "$RUNTIME_DIR/target"
        cd "$RUNTIME_DIR"
        warn_out=$(cargo build 2>&1 || true)
        snake=$(echo "$warn_out" | grep -c "snake_case" 2>/dev/null 2>/dev/null | head -1 || echo 0)
        camel=$(echo "$warn_out" | grep -c "camel_case\|non_camel" 2>/dev/null 2>/dev/null | head -1 || echo 0)
        unused=$(echo "$warn_out" | grep -c "unused\|never used\|dead_code" 2>/dev/null 2>/dev/null | head -1 || echo 0)
        all_w=$(echo "$warn_out" | grep -c "^warning:" 2>/dev/null 2>/dev/null | head -1 || echo 0)
        other=$((all_w - snake - camel - unused))
        [ $other -lt 0 ] && other=0
        total_warn=$((total_warn + all_w))
        cd "$PROJECT_ROOT"

        echo "$name,$dir,$ada_c,$rust_c,$comment_pct,$all_w,$snake,$camel,$unused,$other" >> "$REPORT"
        printf "  %-25s comments: %d→%d (%d%%)  warnings: %d\n" "$dir/$name" "$ada_c" "$rust_c" "$comment_pct" "$all_w"
    done
done

echo ""
echo "=== Summary ==="
printf "%-20s %s\n" "Fixtures tested:" "$count"
printf "%-20s %d → %d (%d%%)\n" "Comment retention:" "$total_ada" "$total_rust" "$(( total_ada > 0 ? total_rust * 100 / total_ada : 0 ))"
printf "%-20s %d (avg %.1f/fixture)\n" "Total warnings:" "$total_warn" "$(echo "scale=1; $total_warn / $count" | bc 2>/dev/null || echo "0")"
echo ""
echo "Report: $REPORT"
echo "Experiment 2 complete."