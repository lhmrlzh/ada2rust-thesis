use lexer::chars;

use parser::parser::Parser;

use transpile::mvp::mvp::MvpGenerator;

use std::env;
use std::fs;
use std::io;
use std::path::Path;

fn main() -> io::Result<()> {
    // 获取命令行参数
    let args: Vec<String> = env::args().collect();

    // 检查参数
    if args.len() < 2 {
        eprintln!("Usage: ada2rust <ada_file>");
        eprintln!("Example: ada2rust test.adb");
        std::process::exit(1);
    }

    let file_path = &args[1];

    // 验证文件存在
    if !Path::new(file_path).exists() {
        eprintln!("Error: File not found: {}", file_path);
        std::process::exit(1);
    }

    // 读取源文件
    let content = fs::read_to_string(file_path)?;
    let mut chars: Vec<char> = content.chars().collect();
    chars.push(chars::EOF);

    println!("[*] Parsing file: {}", file_path);
    println!("[*] File size: {} characters", chars.len());

    // 创建并初始化 Parser
    let mut parser = Parser::new();
    parser.init(chars);
    parser.scan(); // 进行一次初始扫描

    // 调用 compilation_unit() 进行解析
    let result = parser.compilation_unit();
    parser.dump_node(result);

    println!("[+] Parse completed!");
    println!("[+] Result NodeId: {:?}", result);

    // 代码生成 MVP
    println!("\n[*] Starting MVP code generation...");
    let generated = MvpGenerator::generate(&parser, result);

    println!("[+] Generated Rust code:");
    println!("==========================================");
    println!("{}", generated.source);
    println!("==========================================");

    Ok(())
}
