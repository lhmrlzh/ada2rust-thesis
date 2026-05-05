use std::fs;
use std::path::PathBuf;
use std::process::Command;

use lexer::chars;
use parser::parser::Parser;
use transpile::mvp::mvp::MvpGenerator;

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures")
}

fn runtime_dir() -> PathBuf {
    PathBuf::from("/tmp/ada2rust_runtime_tests")
}

fn init_runtime_project() {
    if runtime_dir().join("Cargo.toml").exists() {
        return;
    }
    fs::create_dir_all(runtime_dir().join("src")).unwrap();
    fs::write(
        runtime_dir().join("Cargo.toml"),
        format!(
            r#"[package]
name = "a2r-test"
version = "0.1.0"
edition = "2024"
[dependencies]
ada-runtime = {{ path = "{}" }}
ada-runtime-macros = {{ path = "{}" }}
"#,
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../ada-runtime")
                .display(),
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../ada-runtime-macros")
                .display(),
        ),
    )
    .unwrap();
}

fn transpile_and_run(adb_path: &std::path::Path) -> Result<String, String> {
    let content = fs::read_to_string(adb_path).map_err(|e| format!("read: {}", e))?;
    let mut chars: Vec<char> = content.chars().collect();
    chars.push(chars::EOF);
    let mut parser = Parser::new();
    parser.init(chars);
    parser.scan();
    let root = parser.compilation_unit();
    if root.is_error() {
        return Err("parse error".into());
    }
    let generated = MvpGenerator::generate(&parser, root);
    let code = generated.source;
    let fn_body = if let Some(s) = code.find("fn ") {
        if let Some(e) = code.rfind('}') {
            &code[s..=e]
        } else {
            &code
        }
    } else {
        &code
    };
    let fn_name = fn_body
        .lines()
        .find(|l| l.trim().starts_with("fn "))
        .and_then(|l| l.trim().strip_prefix("fn "))
        .and_then(|r| r.split('(').next())
        .ok_or("no fn")?;

    fs::write(
        runtime_dir().join("src").join("main.rs"),
        format!(
            "#[allow(warnings)]\nuse ada_runtime::standard::*;\n{}\nfn main() {{ {}(); }}",
            fn_body, fn_name
        ),
    )
    .map_err(|e| format!("write: {}", e))?;

    if !Command::new("cargo")
        .args(["build", "--quiet", "--manifest-path"])
        .arg(runtime_dir().join("Cargo.toml"))
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Err("build fail".into());
    }

    let run = Command::new("cargo")
        .args(["run", "--quiet", "--manifest-path"])
        .arg(runtime_dir().join("Cargo.toml"))
        .output()
        .map_err(|e| format!("run: {}", e))?;
    Ok(String::from_utf8_lossy(&run.stdout).trim().to_string())
}

#[test]
fn verify_simple_outputs() {
    init_runtime_project();
    for name in &[
        "01_hello",
        "02_integer",
        "03_float",
        "04_boolean",
        "05_enum",
        "06_loop",
        "07_while",
        "08_subtype",
    ] {
        let out = transpile_and_run(&fixture_dir().join("simple").join(format!("{}.adb", name)))
            .unwrap_or_else(|e| panic!("[{name}] {}", e));
        println!("  {name}: {out}");
    }
}

#[test]
fn verify_medium_outputs() {
    init_runtime_project();
    for name in &["01_nested_if", "02_case_range", "03_loop_filter", "04_nested_block"] {
        let out = transpile_and_run(&fixture_dir().join("medium").join(format!("{}.adb", name)))
            .unwrap_or_else(|e| panic!("[{name}] {}", e));
        println!("  {name}: {out}");
    }
}

#[test]
fn verify_advance_outputs() {
    init_runtime_project();
    for name in &[
        "01_modular",
        "02_2d_array",
        "03_record",
        "04_variant_record",
        "05_compute",
        "06_mod_wrap",
        "07_mod_pow2",
        "08_mod_normal",
        "09_mod_pow",
    ] {
        let out = transpile_and_run(&fixture_dir().join("advance").join(format!("{}.adb", name)))
            .unwrap_or_else(|e| panic!("[{name}] {}", e));
        println!("  {name}: {out}");
    }
}

#[test]
fn verify_perf_outputs() {
    init_runtime_project();
    for name in &[
        "01_fibonacci",
        "02_prime_sieve",
        "03_sum",
        "04_factorize",
        "05_float_pi",
        "06_gcd_lcm",
    ] {
        let out = transpile_and_run(&fixture_dir().join("perf").join(format!("{}.adb", name)))
            .unwrap_or_else(|e| panic!("[{name}] {}", e));
        println!("  {name}: {out}");
    }
}
