use crate::{chars::*, names::*, opt::*, token::*, types::*};

pub struct Lexer {
    source: Vec<char>,
    scan_loc: usize,
    token: Token,
    token_loc: usize,
    current_line_start: usize,
    start_column: usize,
    first_non_blank_location: usize,
    prev_token: Token,
    prev_token_loc: usize,
    wide_character_found: bool,
}

impl Lexer {
    pub fn new() -> Lexer {
        Lexer {
            source: vec![],
            scan_loc: 0,
            token: Token::NoToken,
            token_loc: 0,
            current_line_start: 0,
            start_column: 0,
            first_non_blank_location: 0,
            prev_token: Token::NoToken,
            prev_token_loc: 0,
            wide_character_found: false,
        }
    }

    pub fn init(&mut self, source: Vec<char>) {
        self.source = source;
        self.scan_loc = 0;
        self.token = Token::NoToken;
        self.current_line_start = 0;
        self.start_column = 0;
        self.first_non_blank_location = 0;
        self.prev_token = Token::NoToken;
        self.prev_token_loc = 0;
        self.wide_character_found = false;
    }

    pub fn scan(&mut self) {
        enum State {
            ScanNextCharacter,
            ScanLineTerminator,
            ScanWideCharacter,
            ScanIdentifier,
            ScanIdentifierComplete,
        }

        let mut state = State::ScanNextCharacter;

        let mut start_of_comment: usize;
        let mut underline_found: bool = false;
        let mut name = "".to_string();

        self.prev_token = std::mem::take(&mut self.token);
        self.prev_token_loc = self.token_loc;

        'states: loop {
            match state {
                State::ScanNextCharacter => {
                    loop {
                        // 跳过空白符号
                        // OPTIMIZE: 可以循环展开
                        while self.source[self.scan_loc] == ' ' {
                            self.scan_loc += 1;
                        }

                        // 目前为非空白符
                        self.token_loc = self.scan_loc;
                        match self.source[self.token_loc] {
                            CR | LF | FF | VT => {
                                state = State::ScanLineTerminator;
                                continue 'states;
                            }
                            HT => {
                                self.scan_loc += 1;
                            }
                            EOF => {
                                // TODO：涉及到多文件检查，目前认为通过
                                if true {
                                    self.check_end_of_line();
                                    self.token = Token::Eof;
                                    return;
                                } else {
                                    self.scan_loc += 1;
                                }
                            }
                            '&' => {
                                if self.source[self.scan_loc + 1] == '&' {
                                    eprintln!("'&'& should be `AND THEN`");
                                    self.scan_loc += 2;
                                    self.token = Token::And;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::Ampersand;
                                }
                                return;
                            }
                            '*' => {
                                if self.source[self.scan_loc + 1] == '*' {
                                    self.scan_loc += 2;
                                    self.token = Token::DoubleAsterisk;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::Asterisk;
                                }
                                return;
                            }
                            ':' => {
                                if self.double_char_token('=') {
                                    self.token = Token::ColonEqual;
                                } else if self.source[self.scan_loc + 1] == '-' && self.source[self.scan_loc + 2] != '-'
                                {
                                    self.token = Token::ColonEqual;
                                    eprintln!(":- should be :=");
                                    self.scan_loc += 2;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::Colon;
                                }
                                return;
                            }
                            '(' => {
                                self.scan_loc += 1;
                                self.token = Token::LeftParen;
                                return;
                            }
                            '[' => {
                                if self.source[self.scan_loc + 1] == '"' {
                                    state = State::ScanWideCharacter;
                                    continue 'states;
                                } else {
                                    eprintln!("illegal character, replaced by \"(\"");
                                    self.scan_loc += 1;
                                    self.token = Token::LeftParen;
                                    return;
                                }
                            }
                            '{' => {
                                eprintln!("illegal character, replaced by \"(\"");
                                self.scan_loc += 1;
                                self.token = Token::LeftParen;
                                return;
                            }
                            ',' => {
                                self.scan_loc += 1;
                                self.token = Token::Comma;
                                return;
                            }
                            '.' => {
                                if self.double_char_token('.') {
                                    self.token = Token::DotDot;
                                    return;
                                } else if ('0'..='9').contains(&self.source[self.scan_loc + 1]) {
                                    eprintln!("numeric literal cannot start with point");
                                    self.scan_loc += 1;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::Dot;
                                    return;
                                }
                            }
                            '=' => {
                                if self.double_char_token('>') {
                                    self.token = Token::Arrow;
                                    return;
                                } else if self.source[self.scan_loc + 1] == '=' {
                                    eprintln!("== should be =");
                                    self.scan_loc += 1;
                                }

                                self.scan_loc += 1;
                                self.token = Token::Equal;
                                return;
                            }
                            '>' => {
                                if self.double_char_token('=') {
                                    self.token = Token::GreaterEqual;
                                } else if self.double_char_token('>') {
                                    self.token = Token::GreaterGreater;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::Greater;
                                }
                                return;
                            }
                            '<' => {
                                if self.double_char_token('=') {
                                    self.token = Token::LessEqual;
                                } else if self.double_char_token('>') {
                                    self.token = Token::Box;
                                } else if self.double_char_token('<') {
                                    self.token = Token::LessLess;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::Less;
                                }
                                return;
                            }
                            '-' => {
                                if self.source[self.scan_loc + 1] == '>' {
                                    eprintln!("invalid token");
                                    self.scan_loc += 2;
                                    self.token = Token::Arrow;
                                    return;
                                } else if self.source[self.scan_loc + 1] != '-' {
                                    self.scan_loc += 1;
                                    self.token = Token::Minus;
                                    return;
                                } else {
                                    self.scan_loc += 2;
                                    start_of_comment = self.scan_loc;
                                    loop {
                                        // 跳过所有图形符号
                                        loop {
                                            // OPTMIZE：循环展开
                                            if GRAPHIC_CHARACTER.contains(&self.source[self.scan_loc]) {
                                                self.scan_loc += 1;
                                                continue;
                                            }
                                            break;
                                        }

                                        if self.source[self.scan_loc] == HT {
                                            name.push(HT);
                                            self.scan_loc += 1;
                                        } else if LINE_TERMINATOR.contains(&self.source[self.scan_loc]) {
                                            break;
                                        } else if self.source[self.scan_loc] == EOF {
                                            break;
                                        } else if self.source[self.scan_loc] == ESC
                                            || !self.source[self.scan_loc].is_ascii()
                                        {
                                            // todo!("handle escape or wide character")
                                            name.push(self.source[self.scan_loc]);
                                            self.scan_loc += 1;
                                        } else {
                                            self.error_illegal_character();
                                        }
                                    }

                                    if COMMENT_IS_TOKEN {
                                        name = self.source[start_of_comment..self.scan_loc].iter().collect::<String>();
                                        self.token = Token::Comment(name);
                                        return;
                                    }
                                }
                            }
                            '"' => {
                                self.slit();
                                return;
                            }
                            '%' => {
                                eprintln!("use of \"%\" is an obsolescent feature ('R'M 'J.2(4))?");
                                eprintln!("use \"\"\" instead?");
                                self.slit();
                                return;
                            }
                            '\'' => {
                                let c: char;
                                self.scan_loc += 1;
                                if matches!(self.prev_token, Token::Identifier(_))
                                    || matches!(self.prev_token, Token::RightParen)
                                    || matches!(self.prev_token, Token::All)
                                    || matches!(self.prev_token, Token::Project)
                                    || self.prev_token.is_token_class_literal()
                                {
                                    self.token = Token::Apostrophe;
                                    return;
                                } else {
                                    if self.source[self.scan_loc] == ESC
                                        || self.source[self.scan_loc] == '[' && self.source[self.scan_loc + 1] == '"'
                                    {
                                        todo!("handle esc, wide char and []")
                                    } else if !self.source[self.scan_loc].is_ascii() {
                                        // XXX: 这里逻辑或许有点问题，非ascii的情况下有其余制表符吗？
                                        c = self.source[self.scan_loc];
                                        self.scan_loc += 2;
                                    } else if self.source[self.scan_loc + 1] != '\'' {
                                        if matches!(self.prev_token, Token::Range) {
                                            self.token = Token::Apostrophe;
                                            return;
                                        } else {
                                            self.scan_loc -= 1;
                                            eprintln!("strings are delimited by double quote character");
                                            self.slit();
                                            return;
                                        }
                                    } else {
                                        if !GRAPHIC_CHARACTER.contains(&self.source[self.scan_loc]) {
                                            if self.source[self.scan_loc].is_ascii() {
                                                self.error_illegal_character();
                                            }
                                        }
                                        c = self.source[self.scan_loc];
                                        self.scan_loc += 2;
                                    }
                                }
                                self.token = Token::CharLiteral(c);
                                return;
                            }
                            ')' => {
                                self.scan_loc += 1;
                                self.token = Token::RightParen;
                                return;
                            }
                            ']' | '}' => {
                                eprintln!("illegal character, replaced by \")\"");
                                self.scan_loc += 1;
                                self.token = Token::RightParen;
                                return;
                            }
                            '/' => {
                                if self.double_char_token('=') {
                                    self.token = Token::NotEqual;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::Slash;
                                }
                                return;
                            }
                            ';' => {
                                self.scan_loc += 1;
                                self.token = Token::Semicolon;
                                return;
                            }
                            '|' => {
                                if self.source[self.scan_loc + 1] == '|' {
                                    eprintln!("\"'|'|\" should be `OR ELSE`");
                                    self.scan_loc += 2;
                                    self.token = Token::Or;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::VerticalBar;
                                }
                                return;
                            }
                            '!' => {
                                if WARN_ON_OBSOLESCENT_FEATURE {
                                    eprintln!("use of \"!\" is an obsolescent feature ('R'M 'J.2(2))?");
                                    eprintln!("use \"|\" instead?");
                                }

                                if self.source[self.scan_loc + 1] == '=' {
                                    eprintln!("!= should be /=");
                                    self.scan_loc += 2;
                                    self.token = Token::NotEqual;
                                } else {
                                    self.scan_loc += 1;
                                    self.token = Token::VerticalBar;
                                }
                                return;
                            }
                            '+' => {
                                self.scan_loc += 1;
                                self.token = Token::Plus;
                                return;
                            }
                            '0'..='9' => {
                                self.nlit();
                                if self.source[self.scan_loc].is_ascii_alphanumeric() {
                                    eprintln!("delimiter required between literal and identifier");
                                }
                                return;
                            }
                            'a'..='z' => {
                                underline_found = false;
                                name = self.source[self.token_loc].to_string();
                                self.scan_loc += 1;
                                state = State::ScanIdentifier;
                                continue 'states;
                            }
                            'A'..='Z' => {
                                underline_found = false;
                                name = self.source[self.token_loc].to_string();
                                self.scan_loc += 1;
                                state = State::ScanIdentifier;
                                continue 'states;
                            }
                            '_' => {
                                if SPECIAL_CHARACTERS['_' as usize] {
                                    self.token_loc = self.scan_loc;
                                    self.token = Token::Special(self.source[self.scan_loc]);
                                    self.scan_loc += 1;
                                    return;
                                }
                                eprintln!("identifier cannot start with underline");
                                name = '_'.to_string();
                                self.scan_loc += 1;
                                underline_found = false;
                                state = State::ScanIdentifier;
                                continue 'states;
                            }
                            ' ' => {
                                panic!("not possible, because we scanned past blanks")
                            }
                            ESC => {
                                todo!()
                            }
                            NUL | SOH | STX | ETX | EOT | ENQ | ACK | BEL | BS | SO | SI | DLE | DC1 | DC2 | DC3
                            | DC4 | NAK | SYN | ETB | CAN | EM | FS | GS | RS | US | DEL => {
                                self.error_illegal_character();
                            }
                            '#' | '$' | '?' | '@' | '`' | '\\' | '^' | '~' => {
                                if SPECIAL_CHARACTERS['_' as usize] {
                                    self.token_loc = self.scan_loc;
                                    self.token = Token::Special(self.source[self.scan_loc]);
                                    self.scan_loc += 1;
                                    return;
                                }
                                self.error_illegal_character();
                            }
                            // 用于非单字的情况
                            _ => {
                                todo!()
                            }
                        }
                    }
                }
                State::ScanLineTerminator => {
                    self.check_end_of_line();
                    if END_OF_LINE_IS_TOKEN {
                        self.token_loc = self.scan_loc;
                    }

                    let mut scan_loc = self.scan_loc;
                    let physical = self.skip_line_terminators(&mut scan_loc);
                    self.scan_loc = scan_loc;

                    if physical {
                        self.current_line_start = self.scan_loc;
                        self.start_column = self.set_start_column();
                        self.first_non_blank_location = self.scan_loc;

                        if END_OF_LINE_IS_TOKEN {
                            self.token = Token::EndOfLine;
                            return;
                        }
                    }

                    state = State::ScanNextCharacter;
                    continue 'states;
                }
                State::ScanWideCharacter => {
                    todo!()
                }
                State::ScanIdentifier => {
                    loop {
                        if ('a'..='z').contains(&self.source[self.scan_loc])
                            || ('A'..='Z').contains(&self.source[self.scan_loc])
                            || ('0'..='9').contains(&self.source[self.scan_loc])
                        {
                            name.push(self.source[self.scan_loc]);
                        } else {
                            break;
                        }

                        underline_found = false;
                        self.scan_loc += 1;
                    }
                    if IDENTIFIER_CHAR[self.source[self.scan_loc] as usize] {
                        if self.source[self.scan_loc] == '_' {
                            if underline_found {
                                underline_found = false;
                                self.error_no_double_underline();
                            } else {
                                underline_found = true;
                                name.push(self.source[self.scan_loc]);
                            }
                            self.scan_loc += 1;
                            state = State::ScanIdentifier;
                            continue 'states;
                        } else if !self.source[self.scan_loc].is_ascii() {
                            todo!("handle wide character")
                        } else if self.source[self.scan_loc] == '[' && self.source[self.scan_loc + 1] != '"' {
                        } else {
                            todo!("handle wide character with []")
                        }
                    }
                    state = State::ScanIdentifierComplete;
                    continue 'states;
                }
                State::ScanIdentifierComplete => {
                    if underline_found {
                        if self.source[self.scan_loc - 1] == '_' {
                            eprintln!("identifier cannot end with underline");
                        } else {
                            eprintln!("identifier cannot end with punctuation character");
                        }
                    }

                    if name.len() > 0 && is_reserved_keyword(name.as_str()) {
                        self.token = keyword_to_token(&name);
                        return;
                    }

                    self.token = Token::Identifier(name);
                    return;
                }
            }
        }
    }

    pub fn check_end_of_line(&mut self) {
        let len: usize = self.scan_loc - self.current_line_start;
        if len > MAX_LINE_LENGTH {
            self.error_long_line();
        }
    }

    pub fn set_start_column(&mut self) -> usize {
        let mut start_column: usize = 0;
        loop {
            // 跳过空白
            // OPTIMIZE：循环展开
            while self.source[self.scan_loc] == ' ' {
                self.scan_loc += 1;
                start_column += 1;
            }

            // 检查制表符
            if self.source[self.scan_loc] == HT {
                self.scan_loc += 1;
                start_column = (start_column / 8) * 8 + 8;
            } else {
                break;
            }
        }
        start_column
    }

    fn double_char_token(&mut self, c: char) -> bool {
        let scan_loc = &mut self.scan_loc;
        if self.source[*scan_loc + 1] == c {
            *scan_loc += 2;
            return true;
        } else if self.source[*scan_loc + 1] == ' ' && self.source[*scan_loc + 2] == c {
            *scan_loc += 1;
            eprintln!("no space allowed here");
            *scan_loc += 2;
            return true;
        }
        false
    }

    pub fn skip_line_terminators(&mut self, p: &mut usize) -> bool {
        let chr = self.source[*p];
        if chr == CR {
            if self.source[*p + 1] == LF {
                *p += 2;
            } else {
                *p += 1;
            }
        } else if chr == LF {
            if self.source[*p + 1] == CR {
                *p += 2;
            } else {
                *p += 1;
            }
        } else if chr == FF || chr == VT {
            *p += 1;
            return false;
        } else {
            todo!("Skip_Wide");
        }

        // TODO：这里有个行表，先不实现了
        true
    }

    // Lits
    pub fn nlit(&mut self) {
        let mut c: char;
        let base_char: char;
        let mut base: u32 = 10;
        let mut int_value = String::new();
        let num_value;
        let mut scale: i32 = 0;
        let mut exponent_is_negative: bool;
        let mut extended_digit_value: u32;
        let mut point_scanned: bool;

        self.nlit_scan_integer(&mut int_value);
        point_scanned = false;

        c = self.source[self.scan_loc];

        if c == '.' {
            while c == '.' && self.source[self.scan_loc + 1] != '.' {
                if point_scanned {
                    eprintln!("duplicate point ignored");
                }

                point_scanned = true;
                self.scan_loc += 1;
                c = self.source[self.scan_loc];
                int_value.push('.');

                if !('0'..='9').contains(&c) {
                    eprintln!("real literal cannot end with point: {} => {}", self.scan_loc - 1, &c);
                } else {
                    self.nlit_scan_integer(&mut int_value);
                }
            }
        } else if c == '#'
            || (c == ':'
                && (self.source[self.scan_loc + 1] == '.'
                    || ('0'..='9').contains(&self.source[self.scan_loc + 1])
                    || ('A'..='Z').contains(&self.source[self.scan_loc + 1])
                    || ('a'..='z').contains(&self.source[self.scan_loc + 1])))
        {
            if c == ':' {
                if WARN_ON_OBSOLESCENT_FEATURE {
                    eprintln!("use of \":\" is an obsolescent feature ('R'M 'J.2(3))?");
                    eprintln!("use \"#\" instead?")
                }
            }
            base_char = c;
            base = u32::from_str_radix(&int_value, 10).unwrap();
            if base < 2 || base > 16 {
                eprintln!("base not 2-16");
                base = 16;
            }

            self.scan_loc += 1;

            c = self.source[self.scan_loc];
            int_value = String::new();

            loop {
                match c {
                    '0'..='9' => {
                        extended_digit_value = c as u32 - '0' as u32;
                    }
                    'A'..='F' => {
                        extended_digit_value = c as u32 - 'A' as u32 + 10;
                    }
                    'a'..='f' => {
                        extended_digit_value = c as u32 - 'a' as u32 + 10;
                    }
                    _ => {
                        eprintln!("extended digit expected");
                        break;
                    }
                }

                if extended_digit_value >= base {
                    eprintln!("digit >= base")
                }

                int_value.push(c);
                self.scan_loc += 1;
                c = self.source[self.scan_loc];

                if c == '_' {
                    loop {
                        self.scan_loc += 1;
                        c = self.source[self.scan_loc];
                        if c != '_' {
                            break;
                        }
                        self.error_no_double_underline();
                    }
                } else if c == '.' {
                    if point_scanned {
                        eprintln!("duplicate point ignored");
                    }
                    self.scan_loc += 1;
                    c = self.source[self.scan_loc];
                    point_scanned = true;
                    int_value.push('.');
                } else if c == base_char {
                    self.scan_loc += 1;
                    break;
                } else if c == '#' || c == ':' {
                    eprintln!("based number delimiters must match");
                    self.scan_loc += 1;
                } else if !c.is_ascii() {
                    // XXX：实现可能有问题
                    if base_char == '#' {
                        eprintln!("missing '#'");
                    } else {
                        eprintln!("missing ':'")
                    }
                    break;
                }
            }
        }

        num_value = int_value;

        if self.source[self.scan_loc] == 'e' || self.source[self.scan_loc] == 'E' {
            self.scan_loc += 1;
            exponent_is_negative = false;

            if self.source[self.scan_loc] == '+' {
                self.scan_loc += 1;
            } else if self.source[self.scan_loc] == '-' {
                if !point_scanned {
                    eprintln!("negative exponent not allowed for integer literal");
                } else {
                    exponent_is_negative = true;
                }
                self.scan_loc += 1;
            }

            int_value = String::new();

            if ('0'..='9').contains(&self.source[self.scan_loc]) {
                self.nlit_scan_integer(&mut int_value);
            } else {
                self.nlit_error_digit_expected();
            }

            if exponent_is_negative {
                scale -= i32::from_str_radix(&int_value, 10).unwrap();
            } else {
                scale += i32::from_str_radix(&int_value, 10).unwrap();
            }
        }

        let literal_value = Self::nlit_standard_literal(base, num_value, scale);
        self.token = if point_scanned || scale != 0 {
            Token::RealLiteral(literal_value)
        } else {
            Token::IntegerLiteral(literal_value)
        };
    }

    fn nlit_scan_integer(&mut self, int_value: &mut String) {
        let mut c: char;
        c = self.source[self.scan_loc];
        loop {
            int_value.push(c);
            self.scan_loc += 1;

            c = self.source[self.scan_loc];

            if c == '_' {
                loop {
                    self.scan_loc += 1;
                    c = self.source[self.scan_loc];
                    if c != '_' {
                        break;
                    }
                    self.error_no_double_underline();
                }

                if !('0'..='9').contains(&c) {
                    self.nlit_error_digit_expected();
                    break;
                }
            } else {
                if !('0'..='9').contains(&c) {
                    break;
                }
            }
        }
    }

    fn nlit_error_digit_expected(&mut self) {
        eprintln!("digit expected");
    }

    fn nlit_standard_literal(base: u32, num_value: String, scale: i32) -> String {
        if base == 10 {
            if scale == 0 {
                format!("{}", num_value)
            } else {
                format!("{}E{}", num_value, scale)
            }
        } else {
            if scale == 0 {
                format!("{}#{}#", base, num_value)
            } else {
                format!("{}#{}#E{}", base, num_value, scale)
            }
        }
    }

    pub fn slit(&mut self) {
        // 辅助函数
        let delimiter: char;
        let mut c: char;
        let mut err: bool;
        let mut string_literal = String::new();

        delimiter = self.source[self.scan_loc];
        self.scan_loc += 1;

        loop {
            c = self.source[self.scan_loc];
            if c == delimiter {
                self.scan_loc += 1;
                if self.source[self.scan_loc] != delimiter {
                    break;
                }
                self.scan_loc += 1;
            } else {
                if c == '"' && delimiter == '%' {
                    eprintln!("quote not allowed in percent delimited string");
                    self.scan_loc += 1;
                } else if c == ESC
                    || !c.is_ascii()
                    || (c == '['
                        && self.source[self.scan_loc + 1] == '"'
                        && self.source[self.scan_loc + 2].is_alphanumeric())
                {
                    if !c.is_ascii() || c.is_alphanumeric() {
                        self.scan_loc += 1;
                    } else {
                        eprintln!("handle ESC and wide char and []");
                        break;
                    }
                } else {
                    if !GRAPHIC_CHARACTER.contains(&c) {
                        if LINE_TERMINATOR.contains(&c) {
                            self.slit_error_unterminated_string(&mut string_literal, delimiter);
                            break;
                        } else if !c.is_ascii() {
                        } else {
                            self.slit_error_bad_string_char();
                        }
                    }
                    self.scan_loc += 1;
                }
            }
            string_literal.push(c);
            if !c.is_ascii() {
                self.wide_character_found = true;
            }
        }

        self.slit_set_string(string_literal);
        return;
    }

    fn slit_set_string(&mut self, string_literal: String) {
        let slen = self.scan_loc - self.token_loc - 2;
        let c1: char;
        let c2: char;
        let c3: char;

        let mut name_kind = OpKind::Error;
        if slen == 1 {
            c1 = self.source[self.token_loc + 1];
            match c1 {
                '=' => name_kind = OpKind::OpEq,
                '>' => name_kind = OpKind::OpGt,
                '<' => name_kind = OpKind::OpLt,
                '+' => name_kind = OpKind::OpAdd,
                '-' => name_kind = OpKind::OpSubtract,
                '&' => name_kind = OpKind::OpConcat,
                '*' => name_kind = OpKind::OpMultiply,
                '/' => name_kind = OpKind::OpDivide,
                _ => {}
            }
        } else if slen == 2 {
            c1 = self.source[self.token_loc + 1];
            c2 = self.source[self.token_loc + 2];

            if c1 == '*' && c2 == '*' {
                name_kind = OpKind::OpExpon;
            } else if c2 == '=' {
                if c1 == '/' {
                    name_kind = OpKind::OpNe;
                } else if c1 == '<' {
                    name_kind = OpKind::OpLe;
                } else if c1 == '>' {
                    name_kind = OpKind::OpGe;
                }
            } else if (c1 == 'O' || c1 == 'o') && (c2 == 'R' || c2 == 'r') {
                name_kind = OpKind::OpOr;
            }
        } else if slen == 3 {
            c1 = self.source[self.token_loc + 1];
            c2 = self.source[self.token_loc + 2];
            c3 = self.source[self.token_loc + 3];

            if (c1 == 'A' || c1 == 'a') && (c2 == 'N' || c2 == 'n') && (c3 == 'D' || c3 == 'd') {
                name_kind = OpKind::OpAnd;
            } else if (c1 == 'A' || c1 == 'a') && (c2 == 'B' || c2 == 'b') && (c3 == 'S' || c3 == 's') {
                name_kind = OpKind::OpAbs;
            } else if (c1 == 'M' || c1 == 'm') && (c2 == 'O' || c2 == 'o') && (c3 == 'D' || c3 == 'd') {
                name_kind = OpKind::OpMod;
            } else if (c1 == 'N' || c1 == 'n') && (c2 == 'O' || c2 == 'o') && (c3 == 'T' || c3 == 't') {
                name_kind = OpKind::OpNot;
            } else if (c1 == 'R' || c1 == 'r') && (c2 == 'E' || c2 == 'e') && (c3 == 'M' || c3 == 'm') {
                name_kind = OpKind::OpRem;
            } else if (c1 == 'X' || c1 == 'x') && (c2 == 'O' || c2 == 'o') && (c3 == 'R' || c3 == 'r') {
                name_kind = OpKind::OpXor;
            }
        }

        if matches!(name_kind, OpKind::Error) {
            self.token = Token::StringLiteral(string_literal);
        } else {
            self.token = Token::OperatorSymbol(name_kind);
        }
    }

    fn slit_error_unterminated_string(&mut self, string_literal: &mut String, delimiter: char) {
        // TODO: error_unterminated_string
        while self.source[self.scan_loc - 1] == ' ' || self.source[self.scan_loc - 1] == '&' {
            self.scan_loc -= 1;
            string_literal.pop();
        }

        if delimiter != '\'' && self.source[self.scan_loc - 1] == '\'' {
            string_literal.pop();
            eprintln!("incorrect string terminator character at {}", self.scan_loc - 1);
            return;
        }

        if self.source[self.scan_loc - 1] == ';' {
            self.scan_loc -= 1;
            string_literal.pop();
            if self.source[self.scan_loc - 1] == ')' {
                self.scan_loc -= 1;
                string_literal.pop();
            }
        }

        eprintln!("missing string quote");
    }

    fn slit_error_bad_string_char(&mut self) {
        let c = self.source[self.scan_loc];

        if c == HT {
            eprintln!("horizontal tab not allowed in string");
        } else if c == VT || c == FF {
            eprintln!("format effector not allowed in string");
        } else {
            eprintln!("control character not allowed in string");
        }
    }

    // Saving and Restore Scan State
    pub fn save_scan_state(&self) -> ScanState {
        ScanState {
            scan_loc: self.scan_loc,
            token: self.token.clone(),
            token_loc: self.token_loc,
            current_line_start: self.current_line_start,
            start_column: self.start_column,
            first_non_blank_location: self.first_non_blank_location,
            prev_token: self.prev_token.clone(),
            prev_token_loc: self.prev_token_loc,
        }
    }

    pub fn restore_scan_state(&mut self, saved_state: ScanState) {
        self.scan_loc = saved_state.scan_loc;
        self.token = saved_state.token;
        self.token_loc = saved_state.token_loc;
        self.current_line_start = saved_state.current_line_start;
        self.start_column = saved_state.start_column;
        self.first_non_blank_location = saved_state.first_non_blank_location;
        self.prev_token = saved_state.prev_token;
        self.prev_token_loc = saved_state.prev_token_loc;
    }

    // Errors
    fn error_illegal_character(&mut self) {
        eprintln!("illegal character");
        self.scan_loc += 1;
    }

    fn error_long_line(&mut self) {
        eprintln!("this line is too long");
    }

    fn error_no_double_underline(&mut self) {
        if self.source[self.scan_loc] == '_' {
            if self.source[self.scan_loc - 1] == '_' {
                eprintln!("two consecutive underlines not permitted");
            } else {
                eprintln!("underline cannot follow punctuation character");
            }
        } else {
            if self.source[self.scan_loc - 1] == '_' {
                eprintln!("punctuation character cannot follow underline");
            } else {
                eprintln!("two consecutive punctuation characters not permitted");
            }
        }
    }
}

impl Lexer {
    #[inline]
    pub fn get_source(&self) -> &Vec<char> {
        &self.source
    }
    #[inline]
    pub fn get_scan_loc(&self) -> usize {
        self.scan_loc
    }
    #[inline]
    pub fn get_token(&self) -> &Token {
        &self.token
    }
    #[inline]
    pub fn get_token_loc(&self) -> usize {
        self.token_loc
    }
    #[inline]
    pub fn get_current_line_start(&self) -> usize {
        self.current_line_start
    }
    #[inline]
    pub fn get_start_column(&self) -> usize {
        self.start_column
    }
    #[inline]
    pub fn get_first_non_blank_location(&self) -> usize {
        self.first_non_blank_location
    }
    #[inline]
    pub fn get_prev_token(&self) -> &Token {
        &self.prev_token
    }
    #[inline]
    pub fn get_prev_token_loc(&self) -> usize {
        self.prev_token_loc
    }
    #[inline]
    pub fn get_token_mut(&mut self) -> &mut Token {
        &mut self.token
    }
    #[inline]
    pub fn get_prev_token_mut(&mut self) -> &mut Token {
        &mut self.prev_token
    }
    #[inline]
    pub fn set_token(&mut self, token: Token) {
        self.token = token;
    }
}

#[derive(Default, Clone)]
pub struct ScanState {
    scan_loc: usize,
    token: Token,
    token_loc: usize,
    current_line_start: usize,
    start_column: usize,
    first_non_blank_location: usize,
    prev_token: Token,
    prev_token_loc: usize,
}
