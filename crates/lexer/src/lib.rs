pub mod chars;
pub mod lexer;
pub mod names;
pub mod opt;
pub mod token;
pub mod types;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nlit_test() {
        let sources = [
            "0",
            "42",
            "-42",
            "+3",
            "3.14159",
            "6.022E23",
            "1.0E-3",
            ".5",
            "5.",
            "16#1F#",
            "2#101.101#",
            "8#77#",
            "16#DEAD.BEEF#",
            "5#123a.1919abc#E-810",
            "1234567890",
            "0.0E0",
            "-0.123E+4",
            "10#987654321#",
            "2#0#",
            "7#6.3#",
        ];

        for source in sources {
            println!("--------- Test -----------");
            let mut source_chars: Vec<char> = source.chars().collect();
            source_chars.extend(std::iter::repeat('\0').take(8));
            let mut lexer = lexer::Lexer::new(&source_chars);

            lexer.nlit();
        }
    }

    #[test]
    fn slit_test() {
        let sources = [
            r#""""#,
            "\"hello'  & \n world\"",
            r#""""""#,
            r#""Hello""#,
            r#""Hello, world!""#,
            r#""He said ""Hi"" to her""#,
            r#""A single quote: ' inside""#,
            r#""12345""#,
            r#""   spaces   ""#,
            r#""Special chars !@#$%^&*()_+-=[]{};:,.<>/?""#,
            r#""Unicode: Ωλ漢字""#,
        ];

        let results = [
            "",
            "error",
            "\"",
            "Hello",
            "Hello, world!",
            "He said \"Hi\" to her",
            "A single quote: ' inside",
            "12345",
            "   spaces   ",
            "Special chars !@#$%^&*()_+-=[]{};:,.<>/?",
            "Unicode: Ωλ漢字",
        ];

        for (&source, &result) in sources.iter().zip(results.iter()) {
            println!("--------- Test -----------");
            let mut source_chars: Vec<char> = source.chars().collect();
            source_chars.extend(std::iter::repeat('\0').take(8));
            let mut lexer = lexer::Lexer::new(&source_chars);

            lexer.slit();

            let token = lexer.get_token();
            println!("token   : {}", token);
            println!("expected: {}", result);
        }
    }
}
