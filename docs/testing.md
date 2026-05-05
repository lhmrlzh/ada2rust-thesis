# Test Guide

## Quick Run

```bash
cargo test                                          # All workspace tests
cargo test --package transpile                      # Transpile crate only
```

## Transpile Tests (30 fixtures)

### End-to-End (compile + run)

```bash
cargo test --package transpile --test output_verify_test                      # All
cargo test --package transpile --test output_verify_test verify_simple_outputs
cargo test --package transpile --test output_verify_test verify_medium_outputs
cargo test --package transpile --test output_verify_test verify_advance_outputs
cargo test --package transpile --test output_verify_test verify_perf_outputs
```

### syn::File Validation (TokenStream parse)

```bash
cargo test --package transpile --test mvp_integration_test
```

### Runtime (lexer fixtures)

```bash
cargo test --package transpile --test runtime_exec_test
```

### Lexer & Parser

```bash
cargo test --package lexer --test tokenize_test
cargo test --package parser --test parse_test
```

## Transpile a Single File

```bash
cargo run --bin ada2rust -- <file.adb>
```

## Experiments

Scripts output reports to `crates/transpile/tests/output/experiments/`.

```bash
# Pass Rate (parse → compile → run)
bash crates/transpile/tests/scripts/experiments/exp3_pass_rate.sh

# Readability (warnings + comment retention)
bash crates/transpile/tests/scripts/experiments/exp2_readability.sh

# Performance (Ada GNAT vs Rust, requires gnatmake)
# Auto-discovers all .adb files in crates/transpile/tests/fixtures/perf/
bash crates/transpile/tests/scripts/experiments/exp4_performance.sh [runs=10]
```

## Output Structure

```
crates/transpile/tests/output/
├── simple/          # Raw .rs + formatted .rs per fixture
├── medium/
├── advance/
├── perf/
└── experiments/     # CSV reports from experiment scripts
```
