#!/bin/bash
set -e
cd "$(dirname "$0")/.."    # → crates/parser/tests/ (scripts/../)

PERF_REPEAT="${PERF_REPEAT:-5}"
PERF_COMBINE_DEBUG="${PERF_COMBINE_DEBUG:-100}"
PERF_COMBINE_RELEASE="${PERF_COMBINE_RELEASE:-500}"

fixtures="aggregate_heavy.adb complex_churn.adb comprehensive_demo.adb error_frequent.adb large_valid.adb"

# ---- helpers ----

run_one() {
    local profile="$1"          # "debug" or "release"
    local mode="$2"             # "recycle-nodes" or "no-recycle"
    local feat_flag="$3"        # "--features recycle-nodes" or "--no-default-features"
    local combine="$4"

    local cargo_release_flag=""
    [ "$profile" = "release" ] && cargo_release_flag="--release"

    echo "=========================================="
    echo "  Profile: $profile"
    echo "  Arena mode: $mode"
    echo "  PERF_REPEAT=$PERF_REPEAT  PERF_COMBINE=$combine"
    echo "=========================================="

    echo ""
    echo "[1/2] performance_test (single fixture) ..."
    PERF_REPEAT="$PERF_REPEAT" \
        cargo test -p parser --test performance_test $cargo_release_flag $feat_flag \
        -- --exact performance_test

    echo ""
    echo "[2/2] performance_test_repeated (COMBINE=$combine) ..."
    PERF_COMBINE="$combine" \
        cargo test -p parser --test performance_test $cargo_release_flag $feat_flag \
        -- --exact performance_test_repeated

    echo ""
    echo "[done] $profile/$mode"
    echo ""
}

# ---- parse summary.txt ----

# Extract a value:  parse_val <summary_file> <fixture> <field>
parse_val() {
    awk -v fixture="$2" -v field="$3" '
        $0 ~ "\\[" fixture "\\]" { in_block = 1; next }
        in_block && $0 ~ "^  " field ":" {
            sub("^[[:space:]]*" field ":[[:space:]]*", "")
            print $1
            exit
        }
        in_block && /^\[/ { exit }
    ' "$1"
}

# ---- report generation ----

generate_report() {
    local timestamp date_str report_file
    timestamp="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    date_str="$(date +%Y-%m-%d)"
    report_file="output/perf/reports/performance-report-${date_str}.md"
    mkdir -p "output/perf/reports"

    # summary.txt paths (relative to crates/parser/tests/)
    local d_rec="output/perf/combined/debug/recycle-nodes/summary.txt"
    local d_norec="output/perf/combined/debug/no-recycle/summary.txt"
    local r_rec="output/perf/combined/release/recycle-nodes/summary.txt"
    local r_norec="output/perf/combined/release/no-recycle/summary.txt"

    local have_debug="no" have_release="no"
    [ -f "$d_rec" ] && [ -f "$d_norec" ] && have_debug="yes"
    [ -f "$r_rec" ] && [ -f "$r_norec" ] && have_release="yes"

    # ── header ──
    cat > "$report_file" << EOF
# Parser Arena Performance Report

**Date**: ${date_str}
**Generated**: ${timestamp}
**Compiler**: Rust stable (edition 2024)
**CPU**: $(uname -r)

### Test Modes

| Mode | Debug (opt-level=0) | Release (opt-level=3) |
|---|---|---|
| \`recycle-nodes\` | COMBINE=${PERF_COMBINE_DEBUG} | COMBINE=${PERF_COMBINE_RELEASE} |
| \`no-recycle\` | COMBINE=${PERF_COMBINE_DEBUG} | COMBINE=${PERF_COMBINE_RELEASE} |

### Test Fixtures

| Fixture | Lines | Characteristics |
|---|---|---|
| \`aggregate_heavy\` | 364 | Dense aggregate types, minimal \`scope_abort\` |
| \`complex_churn\` | 284 | Heavy error recovery, abundant \`scope_abort\` churn |
| \`comprehensive_demo\` | 886 | Balanced mix of declarations, statements, expressions |
| \`error_frequent\` | 340 | Many syntax errors triggering resync + abort |
| \`large_valid\` | 590 | Largely valid code, linear parse flow |

---

## Results: Repeated Test

### Debug (${PERF_COMBINE_DEBUG}x combine)

EOF

    # ── debug time/RSS table ──
    if [ "$have_debug" = "yes" ]; then
        echo "| Fixture | recycle (ms) | no-recycle (ms) | recycle RSS | no-recycle RSS |" >> "$report_file"
        echo "|---|---|---|---|---|" >> "$report_file"
        for f in $fixtures; do
            local rec_ms=$(parse_val "$d_rec" "$f" "elapsed_ms")
            local norec_ms=$(parse_val "$d_norec" "$f" "elapsed_ms")
            local rec_rss=$(parse_val "$d_rec" "$f" "rss_kb")
            local norec_rss=$(parse_val "$d_norec" "$f" "rss_kb")
            printf "| %s | %s | %s | %s KB | %s KB |\n" \
                "$f" "$rec_ms" "$norec_ms" "$rec_rss" "$norec_rss" >> "$report_file"
        done
    else
        echo "> Debug data incomplete." >> "$report_file"
    fi

    cat >> "$report_file" << EOF

### Release (${PERF_COMBINE_RELEASE}x combine)

EOF

    # ── release time/RSS table ──
    if [ "$have_release" = "yes" ]; then
        echo "| Fixture | recycle (ms) | no-recycle (ms) | recycle RSS | no-recycle RSS |" >> "$report_file"
        echo "|---|---|---|---|---|" >> "$report_file"
        for f in $fixtures; do
            local rec_ms=$(parse_val "$r_rec" "$f" "elapsed_ms")
            local norec_ms=$(parse_val "$r_norec" "$f" "elapsed_ms")
            local rec_rss=$(parse_val "$r_rec" "$f" "rss_kb")
            local norec_rss=$(parse_val "$r_norec" "$f" "rss_kb")
            printf "| %s | %s | %s | %s KB | %s KB |\n" \
                "$f" "$rec_ms" "$norec_ms" "$rec_rss" "$norec_rss" >> "$report_file"
        done
    else
        echo "> Release data incomplete." >> "$report_file"
    fi

    # ── Arena Slot Analysis (Release) ──
    cat >> "$report_file" << EOF

---

## Arena Slot Analysis

### Release (${PERF_COMBINE_RELEASE}x combine)

| Fixture | recycle total slots | recycle holes | no-recycle total slots | no-recycle holes | Slot savings |
|---|---|---|---|---|---|
EOF

    if [ "$have_release" = "yes" ]; then
        for f in $fixtures; do
            local rec_total=$(parse_val "$r_rec" "$f" "arena_total")
            local rec_holes=$(parse_val "$r_rec" "$f" "arena_holes")
            local norec_total=$(parse_val "$r_norec" "$f" "arena_total")
            local norec_holes=$(parse_val "$r_norec" "$f" "arena_holes")

            local savings="N/A"
            if [ -n "$norec_total" ] && [ "$norec_total" -gt 0 ] 2>/dev/null; then
                savings="$(awk "BEGIN { printf \"%.1f\", ($norec_total - $rec_total) / $norec_total * 100 }")%"
            fi

            printf "| %s | %s | %s | %s | %s | %s |\n" \
                "$f" "$rec_total" "$rec_holes" "$norec_total" "$norec_holes" "$savings" >> "$report_file"
        done
    else
        echo "> Data not available." >> "$report_file"
    fi

    # ── RSS Memory Comparison (Release) ──
    cat >> "$report_file" << EOF

---

## RSS Memory Comparison

### Release (${PERF_COMBINE_RELEASE}x combine)

| Fixture | recycle RSS | no-recycle RSS | RSS savings |
|---|---|---|---|
EOF

    if [ "$have_release" = "yes" ]; then
        for f in $fixtures; do
            local rec_rss=$(parse_val "$r_rec" "$f" "rss_kb")
            local norec_rss=$(parse_val "$r_norec" "$f" "rss_kb")

            local rss_savings="N/A"
            if [ -n "$norec_rss" ] && [ "$norec_rss" -gt 0 ] 2>/dev/null; then
                rss_savings="$(awk "BEGIN { printf \"%.1f\", ($norec_rss - $rec_rss) / $norec_rss * 100 }")%"
            fi

            printf "| %s | %s KB | %s KB | %s |\n" \
                "$f" "$rec_rss" "$norec_rss" "$rss_savings" >> "$report_file"
        done
    else
        echo "> Data not available." >> "$report_file"
    fi

    cat >> "$report_file" << 'EOF'

> RSS measurements have inherent noise (+/-5%) due to OS-level sampling via `/proc/self/status`.
> Values within the noise band should not be treated as meaningful differences.
EOF

    echo ""
    echo "=========================================="
    echo "Report saved to: $report_file"
    echo "=========================================="
}

# ---- main ----

echo "============================================"
echo "  Ada Parser Performance Test Suite"
echo "  Debug:  COMBINE=${PERF_COMBINE_DEBUG}"
echo "  Release: COMBINE=${PERF_COMBINE_RELEASE}"
echo "============================================"
echo ""

if [ "$RELEASE_ONLY" = "1" ]; then
    run_one "release" "recycle-nodes" "--features recycle-nodes" "$PERF_COMBINE_RELEASE"
    run_one "release" "no-recycle" "--no-default-features" "$PERF_COMBINE_RELEASE"
elif [ "$RELEASE" = "1" ]; then
    run_one "debug" "recycle-nodes" "--features recycle-nodes" "$PERF_COMBINE_DEBUG"
    run_one "debug" "no-recycle" "--no-default-features" "$PERF_COMBINE_DEBUG"
    run_one "release" "recycle-nodes" "--features recycle-nodes" "$PERF_COMBINE_RELEASE"
    run_one "release" "no-recycle" "--no-default-features" "$PERF_COMBINE_RELEASE"
else
    run_one "debug" "recycle-nodes" "--features recycle-nodes" "$PERF_COMBINE_DEBUG"
    run_one "debug" "no-recycle" "--no-default-features" "$PERF_COMBINE_DEBUG"
fi

echo ""
echo "=========================================="
echo "All tests complete."
echo "=========================================="

generate_report

echo ""
echo "=========================================="
echo "Env overrides:"
echo "  PERF_REPEAT=N              single-fixture repeat count (default 5)"
echo "  PERF_COMBINE_DEBUG=N       debug  combined-fixture multiplier (default 100)"
echo "  PERF_COMBINE_RELEASE=N     release combined-fixture multiplier (default 500)"
echo "  RELEASE=1                  run both debug + release"
echo "  RELEASE_ONLY=1             run release only"
echo "=========================================="
