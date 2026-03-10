#[test]
fn scan_test() {
    use ::lexer::chars;
    use ::lexer::lexer;
    use ::lexer::token;

    use std::fs;
    use std::fs::File;
    use std::io::{BufWriter, Write};
    use std::path::Path;

    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let test_dir = Path::new(manifest_dir).join("tests");
    let fixtures_dir = test_dir.join("fixtures");

    let mut entries: Vec<_> = match fs::read_dir(&fixtures_dir) {
        Ok(e) => e.filter_map(Result::ok).collect(),
        Err(_) => {
            println!("no fixtures directory at {:?}", fixtures_dir);
            return;
        }
    };

    entries.sort_by_key(|e| e.file_name().to_string_lossy().to_lowercase());

    let output_dir = test_dir.join("output");
    if let Err(e) = fs::create_dir_all(&output_dir) {
        println!("failed to create output dir {:?}: {}", output_dir, e);
        return;
    }

    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("adb") {
            continue;
        }

        let file_stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        let out_path = output_dir.join(format!("{}.out", file_stem));
        let out_file = match File::create(&out_path) {
            Ok(f) => f,
            Err(e) => {
                println!("failed to create {:?}: {}", out_path, e);
                continue;
            }
        };
        let mut writer = BufWriter::new(out_file);

        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                println!("failed to read {:?}: {}", path, e);
                continue;
            }
        };

        let mut source_chars: Vec<char> = content.chars().collect();
        source_chars.extend(std::iter::repeat(chars::EOF).take(8));
        let mut lexer = lexer::Lexer::new();
        lexer.init(source_chars);

        let _ = writeln!(writer, "========= Test file: {:?} =========", path);

        // run the lexer until it indicates completion
        loop {
            lexer.scan();
            let token = lexer.get_token();
            if matches!(token, token::Token::Eof) {
                break;
            }
            if matches!(token, token::Token::EndOfLine) {
                let _ = writeln!(writer);
                continue;
            }
            let _ = write!(writer, "{}, ", token);
        }
        let _ = writeln!(writer);
        let _ = writer.flush();
    }
}
