use std::fs;
use std::path::PathBuf;
use std::process::Command;

use lexer::chars;
use parser::parser::Parser;
use transpile::mvp::mvp::MvpGenerator;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("crates")
        .join("lexer")
        .join("tests")
        .join("fixtures")
}

fn runtime_project_dir() -> PathBuf {
    PathBuf::from("/tmp/ada2rust_runtime_tests")
}

fn transpile_fixture(path: &std::path::Path) -> Result<String, String> {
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

    let generated = MvpGenerator::generate(&parser, root);
    let code = &generated.source;
    // 提取函数定义部分（跳过开头的注释行）
    if let Some(fn_start) = code.find("fn ") {
        if let Some(fn_end) = code.rfind('}') {
            Ok(code[fn_start..=fn_end].to_string())
        } else {
            Ok(code.clone())
        }
    } else {
        Err("no function found in generated code".into())
    }
}

fn init_runtime_project() {
    let proj = runtime_project_dir();
    if proj.join("Cargo.toml").exists() {
        return;
    }
    fs::create_dir_all(proj.join("src")).unwrap();
    fs::write(
        proj.join("Cargo.toml"),
        format!(
            r#"[package]
name = "ada2rust-runtime-tests"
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

fn write_main(code: &str) -> Result<String, String> {
    let fn_name = code
        .lines()
        .find(|l| l.trim().starts_with("fn ") && l.contains('('))
        .and_then(|l| {
            let rest = l.trim().strip_prefix("fn ")?;
            rest.split('(').next().map(|s| s.trim_end().to_string())
        })
        .ok_or("no function found")?;

    let body = format!(
        r#"// auto-generated
#[allow(warnings)]
use ada_runtime::standard::*;
use ada_runtime_macros::*;

{code}

fn main() {{
    {}();
}}
"#,
        fn_name
    );

    let main_path = runtime_project_dir().join("src").join("main.rs");
    fs::write(&main_path, &body).map_err(|e| format!("write: {}", e))?;
    Ok(body)
}

/// 跳过已知不支持的 fixture（含边角特性、高级特性）
const SKIP_FIXTURES: &[&str] = &[
    "edge_cases",                // 边角测试
    "attributes_comprehensive",  // 属性引用
    "delimiters_comprehensive",  // 特殊分隔符
    "keywords_comprehensive",    // 关键字测试
    "literals_comprehensive",    // 特殊字面量
    "operators_comprehensive",   // 运算符综合
    "utf8_support",              // UTF-8
    "package_declaration",       // 包声明（无入口过程）
    "record_types",              // 记录类型
    "array",                     // 数组类型
    "constant1",                 // 常量声明
    "integer1",                  // 整数子类型
    "float1",                    // 浮点类型（需要 Float::from）
    "raise_exception",           // 异常处理
    "enum2",                     // 枚举迭代
    "middium-web-app",           // 复杂应用
    "comments_comprehensive",    // 注释综合
    "identifiers_comprehensive", // 标识符综合
    "pragmas_comprehensive",     // pragma 综合
];

#[test]
fn runtime_exec_all() {
    init_runtime_project();

    let mut results: Vec<(&str, &str)> = vec![];
    let mut entries: Vec<_> = fs::read_dir(fixtures_dir())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("adb"))
        .collect();
    entries.sort_by_key(|e| e.file_name().to_string_lossy().to_lowercase());

    for entry in &entries {
        let name = entry.path().file_stem().unwrap().to_string_lossy().to_string();
        if SKIP_FIXTURES.contains(&name.as_str()) {
            eprintln!("[{name}] SKIP (excluded)");
            continue;
        }

        let code = match transpile_fixture(&entry.path()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[{name}] TRANSPILE FAIL: {e}");
                results.push((Box::leak(name.into_boxed_str()), "TRANSPILE_FAIL"));
                continue;
            }
        };

        if code.contains("todo!") || code.contains("unimplemented!") {
            eprintln!("[{name}] SKIP (contains todo!/unimplemented!)");
            continue;
        }

        if write_main(&code).is_err() {
            results.push((Box::leak(name.into_boxed_str()), "NO_MAIN"));
            continue;
        }

        let build = Command::new("cargo")
            .args(["build", "--manifest-path"])
            .arg(runtime_project_dir().join("Cargo.toml"))
            .output()
            .unwrap();

        if !build.status.success() {
            let stderr = String::from_utf8_lossy(&build.stderr);
            let brief = if stderr.contains("E0308") {
                "TYPE_ERR" // mismatched types — type system not fully wired
            } else if stderr.contains("E0425") || stderr.contains("E0433") {
                "UNRESOLVED" // unresolved name/module
            } else if stderr.contains("E0422") {
                "NO_IMPL" // trait not implemented
            } else {
                "COMPILE_FAIL"
            };
            eprintln!("[{name}] BUILD FAIL ({brief})");
            results.push((Box::leak(name.into_boxed_str()), brief));
            continue;
        }

        let run = Command::new("cargo")
            .args(["run", "--manifest-path"])
            .arg(runtime_project_dir().join("Cargo.toml"))
            .output()
            .unwrap();

        if run.status.success() {
            let stdout = String::from_utf8_lossy(&run.stdout).trim().to_string();
            let short = if stdout.len() > 60 {
                format!("{}...", &stdout[..57])
            } else {
                stdout
            };
            eprintln!("[{name}] OK ({})", short);
            results.push((Box::leak(name.into_boxed_str()), "OK"));
        } else {
            eprintln!("[{name}] RUNTIME_ERR");
            results.push((Box::leak(name.into_boxed_str()), "RUNTIME_ERR"));
        }
    }

    // Summary
    println!("\n=== Runtime Test Summary ===");
    let mut pass = 0;
    for (name, status) in &results {
        println!("  {:<30} {}", name, status);
        if *status == "OK" {
            pass += 1;
        }
    }
    println!("---");
    println!("  {} passed, {} total", pass, results.len());
}
