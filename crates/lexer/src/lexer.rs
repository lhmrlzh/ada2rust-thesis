use crate::{chars::*, names::*, opt::*, token::*, types::*};

const STYLE_CHECK: bool = false;
const STYLE_CHECK_MAX_LINE_LENGTH: bool = false;
const MAX_LINE_LENGTH: usize = 255;

const COMMENT_IS_TOKEN: bool = true;
const END_OF_LINE_IS_TOKEN: bool = true;

enum ScanLabel {
    ScanNextCharacter,
    ScanLineTerminator,
    ScanWideCharacter,
    ScanIdentifier,
    ScanIdentifierComplete,
}

pub struct Lexer<'a> {
    source: &'a Vec<char>,
    scan_pos: usize,
    token: TokenKind,
    token_pos: usize,
    current_line_start: usize,
    start_column: usize,
    first_non_blank_location: usize,
    prev_token: TokenKind,
    prev_token_pos: usize,
    wide_character_found: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &Vec<char>) -> Lexer<'_> {
        Lexer {
            source,
            scan_pos: 0,
            token: TokenKind::NoToken,
            token_pos: 0,
            current_line_start: 0,
            start_column: 0,
            first_non_blank_location: 0,
            prev_token: TokenKind::NoToken,
            prev_token_pos: 0,
            wide_character_found: false,
        }
    }

    pub fn scan(&mut self) {
        let mut label = ScanLabel::ScanNextCharacter;

        let mut start_of_comment: usize;
        let mut underline_found: bool = false;
        let mut name = "".to_string();

        self.prev_token = std::mem::take(&mut self.token);
        self.prev_token_pos = self.token_pos;

        'states: loop {
            match label {
                ScanLabel::ScanNextCharacter => {
                    loop {
                        // 跳过空白符号
                        // OPTIMIZE: 可以循环展开
                        while self.source[self.scan_pos] == ' ' {
                            self.scan_pos += 1;
                        }

                        // 目前为非空白符
                        self.token_pos = self.scan_pos;
                        match self.source[self.token_pos] {
                            CR | LF | FF | VT => {
                                label = ScanLabel::ScanLineTerminator;
                                continue 'states;
                            }
                            HT => {
                                if STYLE_CHECK {
                                    todo!("Style.Check_HT");
                                }
                                self.scan_pos += 1;
                            }
                            EOF => {
                                // TODO：涉及到多文件检查，目前认为通过
                                if true {
                                    self.check_end_of_line();
                                    self.token = TokenKind::Eof;
                                    return;
                                } else {
                                    self.scan_pos += 1;
                                }
                            }
                            '&' => {
                                if self.source[self.scan_pos + 1] == '&' {
                                    eprintln!("'&'& should be `AND THEN`");
                                    self.scan_pos += 2;
                                    self.token = TokenKind::And;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Ampersand;
                                }
                                return;
                            }
                            '*' => {
                                if self.source[self.scan_pos + 1] == '*' {
                                    self.scan_pos += 2;
                                    self.token = TokenKind::DoubleAsterisk;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Asterisk;
                                }
                                return;
                            }
                            ':' => {
                                if self.double_char_token('=') {
                                    self.token = TokenKind::ColonEqual;
                                    if STYLE_CHECK {
                                        todo!("Style.Check_Colon_Equal");
                                    }
                                } else if self.source[self.scan_pos + 1] == '-'
                                    && self.source[self.scan_pos + 2] != '-'
                                {
                                    self.token = TokenKind::ColonEqual;
                                    eprintln!(":- should be :=");
                                    self.scan_pos += 2;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Colon;
                                    if STYLE_CHECK {
                                        todo!("Style.Check_Colon");
                                    }
                                }
                                return;
                            }
                            '(' => {
                                self.scan_pos += 1;
                                self.token = TokenKind::LeftParen;
                                if STYLE_CHECK {
                                    todo!("Style.Check_Left_Paren");
                                }
                                return;
                            }
                            '[' => {
                                if self.source[self.scan_pos + 1] == '"' {
                                    label = ScanLabel::ScanWideCharacter;
                                    continue 'states;
                                } else {
                                    eprintln!("illegal character, replaced by \"(\"");
                                    self.scan_pos += 1;
                                    self.token = TokenKind::LeftParen;
                                    return;
                                }
                            }
                            '{' => {
                                eprintln!("illegal character, replaced by \"(\"");
                                self.scan_pos += 1;
                                self.token = TokenKind::LeftParen;
                                return;
                            }
                            ',' => {
                                self.scan_pos += 1;
                                self.token = TokenKind::Comma;
                                if STYLE_CHECK {
                                    todo!("Style.Check_Comma")
                                }
                                return;
                            }
                            '.' => {
                                if self.double_char_token('.') {
                                    self.token = TokenKind::DotDot;
                                    return;
                                } else if ('0'..='9').contains(&self.source[self.scan_pos + 1]) {
                                    eprintln!("numeric literal cannot start with point");
                                    self.scan_pos += 1;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Dot;
                                    return;
                                }
                            }
                            '=' => {
                                if self.double_char_token('>') {
                                    self.token = TokenKind::Arrow;
                                    if STYLE_CHECK {
                                        todo!("Style.Check_Arrow");
                                    }
                                    return;
                                } else if self.source[self.scan_pos + 1] == '=' {
                                    eprintln!("== should be =");
                                    self.scan_pos += 1;
                                }

                                self.scan_pos += 1;
                                self.token = TokenKind::Equal;
                                return;
                            }
                            '>' => {
                                if self.double_char_token('=') {
                                    self.token = TokenKind::GreaterEqual;
                                } else if self.double_char_token('>') {
                                    self.token = TokenKind::GreaterGreater;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Greater;
                                }
                                return;
                            }
                            '<' => {
                                if self.double_char_token('=') {
                                    self.token = TokenKind::LessEqual;
                                } else if self.double_char_token('>') {
                                    self.token = TokenKind::Box;
                                } else if self.double_char_token('<') {
                                    self.token = TokenKind::LessLess;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Less;
                                }
                                return;
                            }
                            '-' => {
                                if self.source[self.scan_pos + 1] == '>' {
                                    eprintln!("invalid token");
                                    self.scan_pos += 2;
                                    self.token = TokenKind::Arrow;
                                    return;
                                } else if self.source[self.scan_pos + 1] != '-' {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Minus;
                                    return;
                                } else {
                                    if STYLE_CHECK {
                                        todo!("Style.Check_Comment")
                                    }
                                    self.scan_pos += 2;
                                    start_of_comment = self.scan_pos;
                                    loop {
                                        // 跳过所有图形符号
                                        loop {
                                            // OPTMIZE：循环展开
                                            if GRAPHIC_CHARACTER
                                                .contains(&self.source[self.scan_pos])
                                            {
                                                self.scan_pos += 1;
                                                continue;
                                            }
                                            break;
                                        }

                                        if self.source[self.scan_pos] == HT {
                                            if STYLE_CHECK {
                                                todo!("Style.Check_HT")
                                            }
                                            name.push(HT);
                                            self.scan_pos += 1;
                                        } else if LINE_TERMINATOR
                                            .contains(&self.source[self.scan_pos])
                                        {
                                            break;
                                        } else if self.source[self.scan_pos] == EOF {
                                            break;
                                        } else if self.source[self.scan_pos] == ESC
                                            || !self.source[self.scan_pos].is_ascii()
                                        {
                                            // todo!("handle escape or wide character")
                                            name.push(self.source[self.scan_pos]);
                                            self.scan_pos += 1;
                                        } else {
                                            self.error_illegal_character();
                                        }
                                    }

                                    if COMMENT_IS_TOKEN {
                                        name = self.source[start_of_comment..self.scan_pos]
                                            .iter()
                                            .collect::<String>();
                                        self.token = TokenKind::Comment(name);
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
                                self.scan_pos += 1;
                                if matches!(self.prev_token, TokenKind::Identifier(_))
                                    || matches!(self.prev_token, TokenKind::RightParen)
                                    || matches!(self.prev_token, TokenKind::All)
                                    || matches!(self.prev_token, TokenKind::Project)
                                    || TOKEN_CLASS_LITERAL.contains(&self.prev_token)
                                {
                                    self.token = TokenKind::Apostrophe;
                                    if STYLE_CHECK {
                                        todo!("Style.Check_Apostrophe");
                                    }
                                    return;
                                } else {
                                    if self.source[self.scan_pos] == ESC
                                        || !self.source[self.scan_pos].is_ascii()
                                        || self.source[self.scan_pos] == '['
                                            && self.source[self.scan_pos + 1] == '"'
                                    {
                                        todo!("handle esc, wide char and []")
                                    } else if self.source[self.scan_pos + 1] != '\'' {
                                        if matches!(self.prev_token, TokenKind::Range) {
                                            self.token = TokenKind::Apostrophe;
                                            return;
                                        } else {
                                            self.scan_pos -= 1;
                                            eprintln!(
                                                "strings are delimited by double quote character"
                                            );
                                            self.slit();
                                            return;
                                        }
                                    } else {
                                        if !GRAPHIC_CHARACTER.contains(&self.source[self.scan_pos])
                                        {
                                            if self.source[self.scan_pos].is_ascii() {
                                                self.error_illegal_character();
                                            }
                                        }
                                        c = self.source[self.scan_pos];
                                        self.scan_pos += 2;
                                    }
                                }
                                self.token = TokenKind::CharLiteral(c);
                                return;
                            }
                            ')' => {
                                self.scan_pos += 1;
                                self.token = TokenKind::RightParen;
                                if STYLE_CHECK {
                                    todo!("Style.Check_Right_Paren")
                                }
                                return;
                            }
                            ']' | '}' => {
                                eprintln!("illegal character, replaced by \")\"");
                                self.scan_pos += 1;
                                self.token = TokenKind::RightParen;
                                return;
                            }
                            '/' => {
                                if self.double_char_token('=') {
                                    self.token = TokenKind::NotEqual;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::Slash;
                                }
                                return;
                            }
                            ';' => {
                                self.scan_pos += 1;
                                self.token = TokenKind::Semicolon;
                                if STYLE_CHECK {
                                    todo!("Style.Check_Semicolon");
                                }
                                return;
                            }
                            '|' => {
                                if self.source[self.scan_pos + 1] == '|' {
                                    eprintln!("\"'|'|\" should be `OR ELSE`");
                                    self.scan_pos += 2;
                                    self.token = TokenKind::Or;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::VerticalBar;
                                    if STYLE_CHECK {
                                        todo!("Style.Check_Vertical_Bar")
                                    }
                                }
                                return;
                            }
                            '!' => {
                                if WARN_ON_OBSOLESCENT_FEATURE {
                                    eprintln!(
                                        "use of \"!\" is an obsolescent feature ('R'M 'J.2(2))?"
                                    );
                                    eprintln!("use \"|\" instead?");
                                }

                                if self.source[self.scan_pos + 1] == '=' {
                                    eprintln!("!= should be /=");
                                    self.scan_pos += 2;
                                    self.token = TokenKind::NotEqual;
                                } else {
                                    self.scan_pos += 1;
                                    self.token = TokenKind::VerticalBar;
                                }
                                return;
                            }
                            '+' => {
                                self.scan_pos += 1;
                                self.token = TokenKind::Plus;
                                return;
                            }
                            '0'..='9' => {
                                self.nlit();
                                if self.source[self.scan_pos].is_ascii_alphanumeric() {
                                    eprintln!("delimiter required between literal and identifier");
                                }
                                return;
                            }
                            'a'..='z' => {
                                underline_found = false;
                                name = self.source[self.token_pos].to_string();
                                self.scan_pos += 1;
                                label = ScanLabel::ScanIdentifier;
                                continue 'states;
                            }
                            'A'..='Z' => {
                                underline_found = false;
                                name = self.source[self.token_pos].to_string();
                                self.scan_pos += 1;
                                label = ScanLabel::ScanIdentifier;
                                continue 'states;
                            }
                            '_' => {
                                if SPECIAL_CHARACTERS['_' as usize] {
                                    self.token_pos = self.scan_pos;
                                    self.token = TokenKind::Special(self.source[self.scan_pos]);
                                    self.scan_pos += 1;
                                    return;
                                }
                                eprintln!("identifier cannot start with underline");
                                name = '_'.to_string();
                                self.scan_pos += 1;
                                underline_found = false;
                                label = ScanLabel::ScanIdentifier;
                                continue 'states;
                            }
                            ' ' => {
                                panic!("not possible, because we scanned past blanks")
                            }
                            ESC => {
                                todo!()
                            }
                            NUL | SOH | STX | ETX | EOT | ENQ | ACK | BEL | BS | SO | SI | DLE
                            | DC1 | DC2 | DC3 | DC4 | NAK | SYN | ETB | CAN | EM | FS | GS | RS
                            | US | DEL => {
                                self.error_illegal_character();
                            }
                            '#' | '$' | '?' | '@' | '`' | '\\' | '^' | '~' => {
                                if SPECIAL_CHARACTERS['_' as usize] {
                                    self.token_pos = self.scan_pos;
                                    self.token = TokenKind::Special(self.source[self.scan_pos]);
                                    self.scan_pos += 1;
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
                ScanLabel::ScanLineTerminator => {
                    self.check_end_of_line();
                    if END_OF_LINE_IS_TOKEN {
                        self.token_pos = self.scan_pos;
                    }

                    let mut physical: bool = false;
                    self.skip_line_terminators(&mut physical);

                    if physical {
                        self.current_line_start = self.scan_pos;
                        self.start_column = self.set_start_column();
                        self.first_non_blank_location = self.scan_pos;

                        if END_OF_LINE_IS_TOKEN {
                            self.token = TokenKind::EndOfLine;
                            return;
                        }
                    }

                    label = ScanLabel::ScanNextCharacter;
                    continue 'states;
                }
                ScanLabel::ScanWideCharacter => {
                    todo!()
                }
                ScanLabel::ScanIdentifier => {
                    loop {
                        if ('a'..='z').contains(&self.source[self.scan_pos])
                            || ('A'..='Z').contains(&self.source[self.scan_pos])
                            || ('0'..='9').contains(&self.source[self.scan_pos])
                        {
                            name.push(self.source[self.scan_pos]);
                        } else {
                            break;
                        }

                        underline_found = false;
                        self.scan_pos += 1;
                    }
                    if IDENTIFIER_CHAR[self.source[self.scan_pos] as usize] {
                        if self.source[self.scan_pos] == '_' {
                            if underline_found {
                                underline_found = false;
                                self.error_no_double_underline();
                            } else {
                                underline_found = true;
                                name.push(self.source[self.scan_pos]);
                            }
                            self.scan_pos += 1;
                            label = ScanLabel::ScanIdentifier;
                            continue 'states;
                        } else if !self.source[self.scan_pos].is_ascii() {
                            todo!("handle wide character")
                        } else if self.source[self.scan_pos] == '['
                            && self.source[self.scan_pos + 1] != '"'
                        {
                        } else {
                            todo!("handle wide character with []")
                        }
                    }
                    label = ScanLabel::ScanIdentifierComplete;
                    continue 'states;
                }
                ScanLabel::ScanIdentifierComplete => {
                    if underline_found {
                        if self.source[self.scan_pos - 1] == '_' {
                            eprintln!("identifier cannot end with underline");
                        } else {
                            eprintln!("identifier cannot end with punctuation character");
                        }
                    }

                    if name.len() > 0 && is_reserved_keyword(name.as_str()) {
                        if STYLE_CHECK
                            && self.source[self.token_pos] <= 'Z'
                            && (!matches!(self.prev_token, TokenKind::Apostrophe)
                                || !matches!(
                                    self.token,
                                    TokenKind::Delta | TokenKind::Digits | TokenKind::Range
                                ))
                            && (!matches!(self.token, TokenKind::Interface)
                                || (matches!(self.token, TokenKind::Interface)
                                    && !matches!(self.token, TokenKind::Pragma)))
                        {
                            todo!("Style.Non_Lower_Case_Keyword");
                        }

                        self.token = keyword_to_token(&name);
                        return;
                    }

                    self.token = TokenKind::Identifier(name);
                    return;
                }
            }
        }
    }

    pub fn check_end_of_line(&mut self) {
        let len: usize = self.scan_pos - self.current_line_start;
        // TODO：后续要添加检查机制
        if STYLE_CHECK && STYLE_CHECK_MAX_LINE_LENGTH {
            todo!("Style.Check_Line_Terminator (Len);");
        } else if len > MAX_LINE_LENGTH {
            self.error_long_line();
        }
    }

    pub fn set_start_column(&mut self) -> usize {
        let mut start_column: usize = 0;
        loop {
            // 跳过空白
            // OPTIMIZE：循环展开
            while self.source[self.scan_pos] == ' ' {
                self.scan_pos += 1;
                start_column += 1;
            }

            // 检查制表符
            if self.source[self.scan_pos] == HT {
                // TODO：Style_Check
                if STYLE_CHECK {
                    todo!("Style.Check_HT");
                }
                self.scan_pos += 1;
                start_column = (start_column / 8) * 8 + 8;
            } else {
                break;
            }
        }
        start_column
    }

    fn double_char_token(&mut self, c: char) -> bool {
        let source = self.source;
        let scan_pos = &mut self.scan_pos;
        if source[*scan_pos + 1] == c {
            *scan_pos += 2;
            return true;
        } else if source[*scan_pos + 1] == ' ' && source[*scan_pos + 2] == c {
            *scan_pos += 1;
            eprintln!("no space allowed here");
            *scan_pos += 2;
            return true;
        }
        false
    }

    fn skip_line_terminators(&mut self, physical: &mut bool) {
        let p = &mut self.scan_pos;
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
            *physical = false;
            return;
        } else {
            todo!("Skip_Wide");
        }

        // TODO：这里有个行表，先不实现了
        *physical = true;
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

        c = self.source[self.scan_pos];

        if c == '.' {
            while c == '.' && self.source[self.scan_pos + 1] != '.' {
                if point_scanned {
                    eprintln!("duplicate point ignored");
                }

                point_scanned = true;
                self.scan_pos += 1;
                c = self.source[self.scan_pos];
                int_value.push('.');

                if !('0'..='9').contains(&c) {
                    eprintln!(
                        "real literal cannot end with point: {} => {}",
                        self.scan_pos - 1,
                        &c
                    );
                } else {
                    self.nlit_scan_integer(&mut int_value);
                }
            }
        } else if c == '#'
            || (c == ':'
                && (self.source[self.scan_pos + 1] == '.'
                    || ('0'..='9').contains(&self.source[self.scan_pos + 1])
                    || ('A'..='Z').contains(&self.source[self.scan_pos + 1])
                    || ('a'..='z').contains(&self.source[self.scan_pos + 1])))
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

            self.scan_pos += 1;

            c = self.source[self.scan_pos];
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
                self.scan_pos += 1;
                c = self.source[self.scan_pos];

                if c == '_' {
                    loop {
                        self.scan_pos += 1;
                        c = self.source[self.scan_pos];
                        if c != '_' {
                            break;
                        }
                        self.error_no_double_underline();
                    }
                } else if c == '.' {
                    if point_scanned {
                        eprintln!("duplicate point ignored");
                    }
                    self.scan_pos += 1;
                    c = self.source[self.scan_pos];
                    point_scanned = true;
                    int_value.push('.');
                } else if c == base_char {
                    self.scan_pos += 1;
                    break;
                } else if c == '#' || c == ':' {
                    eprintln!("based number delimiters must match");
                    self.scan_pos += 1;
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

        if self.source[self.scan_pos] == 'e' || self.source[self.scan_pos] == 'E' {
            self.scan_pos += 1;
            exponent_is_negative = false;

            if self.source[self.scan_pos] == '+' {
                self.scan_pos += 1;
            } else if self.source[self.scan_pos] == '-' {
                if !point_scanned {
                    eprintln!("negative exponent not allowed for integer literal");
                } else {
                    exponent_is_negative = true;
                }
                self.scan_pos += 1;
            }

            int_value = String::new();

            if ('0'..='9').contains(&self.source[self.scan_pos]) {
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
        self.token = if point_scanned {
            TokenKind::RealLiteral(literal_value)
        } else {
            TokenKind::IntegerLiteral(literal_value)
        };
    }

    fn nlit_scan_integer(&mut self, int_value: &mut String) {
        let mut c: char;
        c = self.source[self.scan_pos];
        loop {
            int_value.push(c);
            self.scan_pos += 1;

            c = self.source[self.scan_pos];

            if c == '_' {
                loop {
                    self.scan_pos += 1;
                    c = self.source[self.scan_pos];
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

        delimiter = self.source[self.scan_pos];
        self.scan_pos += 1;

        loop {
            c = self.source[self.scan_pos];
            if c == delimiter {
                self.scan_pos += 1;
                if self.source[self.scan_pos] != delimiter {
                    break;
                }
                self.scan_pos += 1;
            } else {
                if c == '"' && delimiter == '%' {
                    eprintln!("quote not allowed in percent delimited string");
                    self.scan_pos += 1;
                } else if c == ESC
                    || !c.is_ascii()
                    || (c == '[' && self.source[self.scan_pos + 1] == '"')
                {
                    if !c.is_ascii() || c.is_alphanumeric() {
                        self.scan_pos += 1;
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
                    self.scan_pos += 1;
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
        let slen = self.scan_pos - self.token_pos - 2;
        let c1: char;
        let c2: char;
        let c3: char;

        let mut name_kind = NameKind::ErrorName;
        if slen == 1 {
            c1 = self.source[self.token_pos + 1];
            match c1 {
                '=' => name_kind = NameKind::NameOpEq,
                '>' => name_kind = NameKind::NameOpGt,
                '<' => name_kind = NameKind::NameOpLt,
                '+' => name_kind = NameKind::NameOpAdd,
                '-' => name_kind = NameKind::NameOpSubtract,
                '&' => name_kind = NameKind::NameOpConcat,
                '*' => name_kind = NameKind::NameOpMultiply,
                '/' => name_kind = NameKind::NameOpDivide,
                _ => {}
            }
        } else if slen == 2 {
            c1 = self.source[self.token_pos + 1];
            c2 = self.source[self.token_pos + 2];

            if c1 == '*' && c2 == '*' {
                name_kind = NameKind::NameOpExpon;
            } else if c2 == '=' {
                if c1 == '/' {
                    name_kind = NameKind::NameOpNe;
                } else if c1 == '<' {
                    name_kind = NameKind::NameOpLe;
                } else if c1 == '>' {
                    name_kind = NameKind::NameOpGe;
                }
            } else if (c1 == 'O' || c1 == 'o') && (c2 == 'R' || c2 == 'r') {
                name_kind = NameKind::NameOpOr;
            }
        } else if slen == 3 {
            c1 = self.source[self.token_pos + 1];
            c2 = self.source[self.token_pos + 2];
            c3 = self.source[self.token_pos + 3];

            if (c1 == 'A' || c1 == 'a') && (c2 == 'N' || c2 == 'n') && (c3 == 'D' || c3 == 'd') {
                name_kind = NameKind::NameOpAnd;
            } else if (c1 == 'A' || c1 == 'a')
                && (c2 == 'B' || c2 == 'b')
                && (c3 == 'S' || c3 == 's')
            {
                name_kind = NameKind::NameOpAbs;
            } else if (c1 == 'M' || c1 == 'm')
                && (c2 == 'O' || c2 == 'o')
                && (c3 == 'D' || c3 == 'd')
            {
                name_kind = NameKind::NameOpMod;
            } else if (c1 == 'N' || c1 == 'n')
                && (c2 == 'O' || c2 == 'o')
                && (c3 == 'T' || c3 == 't')
            {
                name_kind = NameKind::NameOpNot;
            } else if (c1 == 'R' || c1 == 'r')
                && (c2 == 'E' || c2 == 'e')
                && (c3 == 'M' || c3 == 'm')
            {
                name_kind = NameKind::NameOpRem;
            } else if (c1 == 'X' || c1 == 'x')
                && (c2 == 'O' || c2 == 'o')
                && (c3 == 'R' || c3 == 'r')
            {
                name_kind = NameKind::NameOpXor;
            }
        }

        if matches!(name_kind, NameKind::ErrorName) {
            self.token = TokenKind::StringLiteral(string_literal);
        } else {
            self.token = TokenKind::OperatorSymbol(name_kind);
        }
    }

    fn slit_error_unterminated_string(&mut self, string_literal: &mut String, delimiter: char) {
        // TODO: error_unterminated_string
        while self.source[self.scan_pos - 1] == ' ' || self.source[self.scan_pos - 1] == '&' {
            self.scan_pos -= 1;
            string_literal.pop();
        }

        if delimiter != '\'' && self.source[self.scan_pos - 1] == '\'' {
            string_literal.pop();
            eprintln!(
                "incorrect string terminator character at {}",
                self.scan_pos - 1
            );
            return;
        }

        if self.source[self.scan_pos - 1] == ';' {
            self.scan_pos -= 1;
            string_literal.pop();
            if self.source[self.scan_pos - 1] == ')' {
                self.scan_pos -= 1;
                string_literal.pop();
            }
        }

        eprintln!("missing string quote");
    }

    fn slit_error_bad_string_char(&mut self) {
        let c = self.source[self.scan_pos];

        if c == HT {
            eprintln!("horizontal tab not allowed in string");
        } else if c == VT || c == FF {
            eprintln!("format effector not allowed in string");
        } else {
            eprintln!("control character not allowed in string");
        }
    }

    // Errors
    fn error_illegal_character(&mut self) {
        eprintln!("illegal character");
        self.scan_pos += 1;
    }

    fn error_long_line(&mut self) {
        eprintln!("this line is too long");
    }

    fn error_no_double_underline(&mut self) {
        if self.source[self.scan_pos] == '_' {
            if self.source[self.scan_pos - 1] == '_' {
                eprintln!("two consecutive underlines not permitted");
            } else {
                eprintln!("underline cannot follow punctuation character");
            }
        } else {
            if self.source[self.scan_pos - 1] == '_' {
                eprintln!("punctuation character cannot follow underline");
            } else {
                eprintln!("two consecutive punctuation characters not permitted");
            }
        }
    }
}

impl<'a> Lexer<'a> {
    pub fn get_token(&self) -> &TokenKind {
        &self.token
    }

    pub fn get_scan_pos(&self) -> usize {
        self.scan_pos
    }

    pub fn get_token_pos(&self) -> usize {
        self.token_pos
    }
}
