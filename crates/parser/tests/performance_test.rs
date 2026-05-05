use std::env;
use std::error::Error;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use parser::parser::Parser;

const EOF_CHAR: char = '\u{001A}';
const DEFAULT_REPEAT_COUNT: usize = 5;

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("perf")
}

const BUILD_PROFILE: &str = if cfg!(debug_assertions) { "debug" } else { "release" };

fn output_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("output")
        .join("perf")
        .join("single")
        .join(BUILD_PROFILE)
        .join(ARENA_MODE)
}

const ARENA_MODE: &str = if cfg!(feature = "recycle-nodes") {
    "recycle-nodes"
} else {
    "no-recycle"
};

fn list_fixture_files(root: &Path) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    if !root.exists() {
        return Ok(Vec::new());
    }

    let mut files: Vec<PathBuf> = fs::read_dir(root)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();

    files.sort();
    Ok(files)
}

fn read_rss_kb() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest.trim().split_whitespace().next()?.parse().ok();
        }
    }
    None
}

fn parse_fixture_once(file_path: &Path) -> Result<(Duration, u64, usize, usize), Box<dyn Error>> {
    let source = fs::read_to_string(file_path)?;
    let mut chars: Vec<char> = source.chars().collect();
    chars.push(EOF_CHAR);

    let before_rss = read_rss_kb().unwrap_or(0);
    let start = Instant::now();

    let mut parser = Parser::new();
    parser.init(chars);
    parser.disable_error_msg(); // suppress error output during benchmark
    parser.scan();
    let result = parser.compilation_unit();
    let elapsed = start.elapsed();

    let arena_total = parser.arena_total_slots();
    let arena_live  = parser.arena_live_count();

    let after_rss = read_rss_kb().unwrap_or(0);
    let rss = after_rss.max(before_rss);

    let _ = result;
    Ok((elapsed, rss, arena_total, arena_live))
}

// --- Repeated / combined-source test helpers ---

/// Extract the main subprogram name from a fixture file.
/// Looks for the first `procedure <Name>` or `function <Name>` pattern (line start).
fn extract_main_name(content: &str) -> Option<&str> {
    for line in content.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("--") {
            continue;
        }
        if t.starts_with("with ") || t.starts_with("use ") {
            continue;
        }
        if let Some(rest) = t.strip_prefix("procedure ") {
            if let Some(name) = rest.split_whitespace().next() {
                if !name.is_empty() {
                    return Some(name);
                }
            }
        }
        if let Some(rest) = t.strip_prefix("function ") {
            if let Some(name) = rest.split_whitespace().next() {
                if !name.is_empty() {
                    return Some(name);
                }
            }
        }
    }
    None
}

/// Split fixture content into (preamble, body).
/// Preamble: leading comments and `with`/`use` context clauses.
/// Body: the declaration line and everything after.
fn extract_context_clauses(content: &str) -> (String, String) {
    let mut preamble: Vec<&str> = Vec::new();
    let mut body: Vec<&str> = Vec::new();
    let mut in_preamble = true;

    for line in content.lines() {
        if in_preamble {
            let t = line.trim();
            if t.is_empty() || t.starts_with("--") {
                preamble.push(line);
                continue;
            }
            if t.starts_with("with ") || t.starts_with("use ") {
                preamble.push(line);
                continue;
            }
            in_preamble = false;
            body.push(line);
        } else {
            body.push(line);
        }
    }

    (preamble.join("\n"), body.join("\n"))
}

/// Generate a source file containing N repetitions of the given fixture content,
/// each renamed with a unique suffix, all wrapped inside a single outer procedure.
fn generate_repeated_source(content: &str, n: usize) -> String {
    let name = extract_main_name(content).expect("fixture has no main subprogram name");
    let (context, body) = extract_context_clauses(content);

    let mut repetitions: Vec<String> = Vec::with_capacity(n);
    for i in 1..=n {
        let suffix = format!("_{}", i);
        let mut rep = body.to_string();

        // Rename procedure/function declarations (trailing space avoids partial matches)
        rep = rep.replace(
            &format!("procedure {} ", name),
            &format!("procedure {}{} ", name, suffix),
        );
        rep = rep.replace(
            &format!("function {} ", name),
            &format!("function {}{} ", name, suffix),
        );
        // Rename end marker
        rep = rep.replace(
            &format!("end {};", name),
            &format!("end {}{};", name, suffix),
        );

        repetitions.push(rep);
    }

    let combined_body = repetitions.join("\n\n");
    let outer_name = format!("Perf_Combined_{}_{}", name, n);

    if context.trim().is_empty() {
        format!(
            "procedure {} is\n{}\nbegin\n   null;\nend {};\n",
            outer_name, combined_body, outer_name
        )
    } else {
        format!(
            "{}\n\nprocedure {} is\n{}\nbegin\n   null;\nend {};\n",
            context, outer_name, combined_body, outer_name
        )
    }
}

#[test]
fn performance_test() -> Result<(), Box<dyn Error>> {
    let fixtures = list_fixture_files(&fixture_root())?;
    let output_dir = output_root();
    fs::create_dir_all(&output_dir)?;

    if fixtures.is_empty() {
        eprintln!("perf single: no fixtures found in tests/fixtures/perf");
        return Ok(());
    }

    let repeat_count = env::var("PERF_REPEAT")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|&value| value > 0)
        .unwrap_or(DEFAULT_REPEAT_COUNT);

    let mut summary = String::new();
    summary.push_str("Ada parser performance summary\n");
    summary.push_str(&format!("Arena mode: {}\n", ARENA_MODE));
    summary.push_str(&format!("Repeat count: {}\n", repeat_count));
    summary.push_str(&format!("Fixtures: {}\n\n", fixtures.len()));

    for fixture_path in fixtures {
        let file_name = fixture_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("unknown");

        let mut durations = Vec::with_capacity(repeat_count);
        let mut memory_samples = Vec::with_capacity(repeat_count);
        let mut arena_total_samples = Vec::with_capacity(repeat_count);
        let mut arena_live_samples = Vec::with_capacity(repeat_count);

        for _ in 0..repeat_count {
            let (duration, rss_kb, arena_total, arena_live) = parse_fixture_once(&fixture_path)?;
            durations.push(duration);
            memory_samples.push(rss_kb);
            arena_total_samples.push(arena_total);
            arena_live_samples.push(arena_live);
        }

        let total_ns: u128 = durations.iter().map(|d| d.as_nanos()).sum();
        let average_ns = total_ns / (durations.len() as u128);
        let average_duration = Duration::from_nanos(average_ns as u64);
        let min_duration = *durations.iter().min().unwrap();
        let max_duration = *durations.iter().max().unwrap();

        let average_rss = memory_samples.iter().copied().sum::<u64>() as f64 / (memory_samples.len() as f64);
        let min_rss = *memory_samples.iter().min().unwrap();
        let max_rss = *memory_samples.iter().max().unwrap();

        let avg_arena_total = arena_total_samples.iter().copied().sum::<usize>() as f64 / (arena_total_samples.len() as f64);
        let avg_arena_live  = arena_live_samples.iter().copied().sum::<usize>() as f64  / (arena_live_samples.len() as f64);
        let arena_holes     = arena_total_samples.first().copied().unwrap_or(0)
                           - arena_live_samples.first().copied().unwrap_or(0);

        let fixture_output_path = output_dir.join(format!("{}.perf.txt", file_name));
        let mut file = File::create(&fixture_output_path)?;

        writeln!(file, "Performance result for: {}", file_name)?;
        writeln!(file, "Arena mode: {}", ARENA_MODE)?;
        writeln!(file, "Path: {}", fixture_path.display())?;
        writeln!(file, "Repeat count: {}", repeat_count)?;
        writeln!(file, "")?;
        writeln!(file, "Elapsed time average: {:.3} ms", average_duration.as_secs_f64() * 1000.0)?;
        writeln!(file, "Elapsed time min: {:.3} ms", min_duration.as_secs_f64() * 1000.0)?;
        writeln!(file, "Elapsed time max: {:.3} ms", max_duration.as_secs_f64() * 1000.0)?;
        writeln!(file, "Memory RSS average: {:.1} KB", average_rss)?;
        writeln!(file, "Memory RSS min: {} KB", min_rss)?;
        writeln!(file, "Memory RSS max: {} KB", max_rss)?;
        writeln!(file, "Arena total slots: {:.0}", avg_arena_total)?;
        writeln!(file, "Arena live nodes: {:.0}", avg_arena_live)?;
        writeln!(file, "Arena holes: {}", arena_holes)?;

        summary.push_str(&format!("[{}]\n", file_name));
        summary.push_str(&format!("  avg_time_ms: {:.3}\n", average_duration.as_secs_f64() * 1000.0));
        summary.push_str(&format!("  min_time_ms: {:.3}\n", min_duration.as_secs_f64() * 1000.0));
        summary.push_str(&format!("  max_time_ms: {:.3}\n", max_duration.as_secs_f64() * 1000.0));
        summary.push_str(&format!("  avg_rss_kb: {:.1}\n", average_rss));
        summary.push_str(&format!("  min_rss_kb: {}\n", min_rss));
        summary.push_str(&format!("  max_rss_kb: {}\n\n", max_rss));
        summary.push_str(&format!("  arena_total: {:.0}\n", avg_arena_total));
        summary.push_str(&format!("  arena_live: {:.0}\n", avg_arena_live));
        summary.push_str(&format!("  arena_holes: {}\n\n", arena_holes));
    }

    let summary_path = output_dir.join("summary.txt");
    fs::write(&summary_path, summary)?;

    Ok(())
}

/// Quick diagnostic: parse large_valid fixture and dump error messages.
/// Run with: cargo test -p parser --test performance_test -- --exact error_dump --nocapture
#[test]
fn error_dump() -> Result<(), Box<dyn Error>> {
    let fixture = fixture_root().join("large_valid.adb");
    let source = fs::read_to_string(&fixture)?;
    let mut chars: Vec<char> = source.chars().collect();
    chars.push(EOF_CHAR);

    let mut parser = Parser::new();
    parser.init(chars);
    parser.scan();
    let root = parser.compilation_unit();

    println!("=== large_valid 解析诊断 ===");
    println!("Root: {:?}", root);
    println!("Error count: {}", parser.error_count());
    println!("Arena total: {}", parser.arena_total_slots());
    println!("Arena live:  {}", parser.arena_live_count());
    println!("Arena holes: {}", parser.arena_hole_count());

    let errors = parser.error_messages();
    if !errors.is_empty() {
        println!("\n--- Errors ({}) ---", errors.len());
        for (i, msg) in errors.iter().enumerate() {
            println!("[{}] {}", i, msg);
            if i >= 80 { println!("... truncated, {} more", errors.len() - i - 1); break; }
        }
    } else {
        println!("\nNo parse errors.");
    }

    Ok(())
}

#[test]
fn performance_test_repeated() -> Result<(), Box<dyn Error>> {
    let fixtures = list_fixture_files(&fixture_root())?;

    if fixtures.is_empty() {
        eprintln!("perf combined: no fixtures found");
        return Ok(());
    }

    let output_dir = {
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("output")
            .join("perf")
            .join("combined")
            .join(BUILD_PROFILE)
            .join(ARENA_MODE);
        fs::create_dir_all(&base)?;
        base
    };

    let repeat_n = env::var("PERF_COMBINE")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(100);

    let mut summary = String::new();
    summary.push_str("Ada parser performance summary (repeated/combined)\n");
    summary.push_str(&format!("Arena mode: {}\n", ARENA_MODE));
    summary.push_str(&format!("Combine count: {}\n", repeat_n));
    summary.push_str(&format!("Fixtures: {}\n\n", fixtures.len()));

    for fixture_path in fixtures {
        let file_name = fixture_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        let stem = file_name
            .rsplit_once('.')
            .map(|(s, _)| s)
            .unwrap_or(file_name);

        let source_content = fs::read_to_string(&fixture_path)?;
        let combined_source = generate_repeated_source(&source_content, repeat_n);
        let source_len = combined_source.len();
        let source_lines = combined_source.lines().count();

        // Write the generated source for debugging / inspection
        let source_out_path = output_dir.join(format!("{}.combined.adb", stem));
        fs::write(&source_out_path, &combined_source)?;

        let mut chars: Vec<char> = combined_source.chars().collect();
        chars.push(EOF_CHAR);

        let before_rss = read_rss_kb().unwrap_or(0);
        let start = Instant::now();

        let mut parser = Parser::new();
        parser.init(chars);
        parser.scan();
        let _result = parser.compilation_unit();
        let elapsed = start.elapsed();

        let arena_total = parser.arena_total_slots();
        let arena_live = parser.arena_live_count();
        let arena_holes = parser.arena_hole_count();

        let after_rss = read_rss_kb().unwrap_or(0);
        let rss = after_rss.max(before_rss);
        let elapsed_ms = elapsed.as_secs_f64() * 1000.0;

        // Per-fixture output
        let fixture_output_path = output_dir.join(format!("{}.perf_repeated.txt", stem));
        let mut file = File::create(&fixture_output_path)?;
        writeln!(file, "Repeated performance result for: {}", file_name)?;
        writeln!(file, "Arena mode: {}", ARENA_MODE)?;
        writeln!(file, "Combine count: {}", repeat_n)?;
        writeln!(file, "Source size: {} bytes, {} lines", source_len, source_lines)?;
        writeln!(file, "Elapsed time: {:.3} ms", elapsed_ms)?;
        writeln!(file, "Memory RSS: {} KB", rss)?;
        writeln!(file, "Arena total slots: {}", arena_total)?;
        writeln!(file, "Arena live nodes: {}", arena_live)?;
        writeln!(file, "Arena holes: {}", arena_holes)?;

        summary.push_str(&format!("[{}]\n", file_name));
        summary.push_str(&format!("  combine_n: {}\n", repeat_n));
        summary.push_str(&format!("  source_bytes: {}\n", source_len));
        summary.push_str(&format!("  source_lines: {}\n", source_lines));
        summary.push_str(&format!("  elapsed_ms: {:.3}\n", elapsed_ms));
        summary.push_str(&format!("  rss_kb: {}\n", rss));
        summary.push_str(&format!("  arena_total: {}\n", arena_total));
        summary.push_str(&format!("  arena_live: {}\n", arena_live));
        summary.push_str(&format!("  arena_holes: {}\n\n", arena_holes));
    }

    let summary_path = output_dir.join("summary.txt");
    fs::write(&summary_path, summary)?;

    Ok(())
}
