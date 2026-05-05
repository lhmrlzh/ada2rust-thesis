use std::fs;
use std::path::PathBuf;
use std::process::Command;

use lexer::chars;
use parser::parser::Parser;
use transpile::mvp::mvp::{GeneratedCode, MvpGenerator};

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures")
}

fn output_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("output")
}

fn run_fixture(path: &std::path::Path) -> Result<GeneratedCode, String> {
    let content = fs::read_to_string(path).map_err(|e| format!("read: {}", e))?;
    let mut chars: Vec<char> = content.chars().collect();
    chars.push(chars::EOF);
    let mut parser = Parser::new();
    parser.init(chars);
    parser.scan();
    let root = parser.compilation_unit();
    if root.is_error() {
        return Err("parser error".into());
    }
    Ok(MvpGenerator::generate(&parser, root))
}

fn run_and_dump(name: &str, category: &str) {
    let path = fixture_dir().join(category).join(name);
    let generated = run_fixture(&path).unwrap_or_else(|e| panic!("[{}/{}] transpile failed: {}", category, name, e));
    // Validate syntax
    let _ = syn::parse2::<syn::File>(generated.tokens.clone())
        .unwrap_or_else(|e| panic!("[{}/{}] invalid Rust: {}", category, name, e));

    let out_dir = output_dir().join(category);
    fs::create_dir_all(&out_dir).ok();
    let stem = name.trim_end_matches(".adb");

    // Write source + format with rustfmt (preserves comments)
    let out_path = out_dir.join(format!("{}.rs", stem));
    fs::write(&out_path, &generated.source).unwrap();
    let _ = Command::new("rustfmt")
        .args(["--edition", "2024", &out_path.to_string_lossy().to_string()])
        .output();
}

fn list_fixtures(category: &str) -> Vec<String> {
    let dir = fixture_dir().join(category);
    if !dir.exists() {
        return vec![];
    }
    let mut files: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".adb"))
        .collect();
    files.sort();
    files
}

#[test]
fn mvp_simple() {
    for name in list_fixtures("simple") {
        run_and_dump(&name, "simple");
    }
}

#[test]
fn mvp_medium() {
    for name in list_fixtures("medium") {
        run_and_dump(&name, "medium");
    }
}

#[test]
fn mvp_perf() {
    for name in list_fixtures("perf") {
        run_and_dump(&name, "perf");
    }
}

#[test]
fn mvp_advance() {
    for name in list_fixtures("advance") {
        run_and_dump(&name, "advance");
    }
}
