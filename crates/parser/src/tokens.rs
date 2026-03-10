use lexer::token::{Token, TokenKind};

use crate::parser::Parser;

/// 控制错误信息的输出位置
enum Position {
    SC, // start of the current token
    BC, // before the current token
    AP, // after the previous token
}

impl Parser {
    /// Called by T_xx routines to check for reserved keyword token. P is the
    /// position of the error message if the token is missing (see Wrong_Token)
    pub fn check_token(&mut self, t: TokenKind, p: Position) {
        if self.get_token().kind() == t {
            self.scan();
        } else {
            self.wrong_token(t, p);
        }
    }

    /// Called when scanning a reserved keyword when the keyword is not
    /// present. T is the token type for the keyword, and P indicates the
    /// position to be used to place a message relative to the current
    /// token if the keyword is not located nearby.
    pub fn wrong_token(&mut self, t: TokenKind, p: Position) {
        let message = format!("missing {}", t);
        match self.get_token() {
            Token::Semicolon => {
                self.scan();
                if self.get_token().kind() == t {
                    eprintln!("extra \";\" ignored");
                    self.scan();
                } else {
                    eprintln!("{}", message);
                }
            }
            Token::Comma => {
                self.scan();
                if self.get_token().kind() == t {
                    eprintln!("extra \",\" ignored");
                    self.scan();
                } else {
                    eprintln!("{}", message);
                }
            }
            _ => match p {
                Position::SC => eprintln!("{}", message),
                Position::BC => eprintln!("{}", message),
                Position::AP => eprintln!("{}", message),
            },
        }
    }

    /// Procedures with names of the form T_xxx, where Tok_xxx is a token
    /// name, check that the current token matches the required token, and
    /// if so, scan past it. If not, an error is issued indicating that
    /// the required token is not present (xxx expected). In most cases, the
    /// scan pointer is not moved in the not-found case, but there are some
    /// exceptions to this, see for example T_Id, where the scan pointer is
    /// moved across a literal appearing where an identifier is expected.
    #[inline]
    pub fn t_abort(&mut self) {
        self.check_token(TokenKind::Abort, Position::SC);
    }

    pub fn t_arrow(&mut self) {
        match self.get_token() {
            Token::Arrow => self.scan(),
            Token::Then => {
                eprintln!("missing \"=>\"");
                self.scan();
            }
            Token::ColonEqual => {
                eprintln!("\":=\" should be \"=>\"");
                self.scan();
            }
            _ => {
                eprintln!("missing \"=>\"");
            }
        }
    }

    #[inline]
    pub fn t_at(&mut self) {
        self.check_token(TokenKind::At, Position::SC);
    }

    #[inline]
    pub fn t_body(&mut self) {
        self.check_token(TokenKind::Body, Position::BC);
    }

    #[inline]
    pub fn t_box(&mut self) {
        if matches!(self.get_token(), Token::Box) {
            self.scan();
        } else {
            eprintln!("missing \"<>\"");
        }
    }

    #[inline]
    pub fn t_colon(&mut self) {
        if matches!(self.get_token(), Token::Colon) {
            self.scan();
        } else {
            eprintln!("missing \":\"");
        }
    }

    pub fn t_colon_equal(&mut self) {
        match self.get_token() {
            Token::ColonEqual => self.scan(),
            Token::Equal => {
                eprintln!("\"=\" should be \":=\"");
                self.scan();
            }
            Token::Colon => {
                eprintln!("\":\" should be \":=\"");
                self.scan();
            }
            Token::Is => {
                eprintln!("IS should be \":=\"");
                self.scan();
            }
            _ => {
                eprintln!("missing \":=\"");
            }
        }
    }

    pub fn t_comma(&mut self) {
        if matches!(self.get_token(), Token::Comma) {
            self.scan();
        } else {
            if matches!(self.get_token(), Token::Pragma) {
                self.pragmas_misplaced();
            }

            if matches!(self.get_token(), Token::Comma) {
                self.scan();
            } else {
                eprintln!("missing \",\"");
            }
        }

        if matches!(self.get_token(), Token::Pragma) {
            self.pragmas_misplaced();
        }
    }

    #[inline]
    pub fn t_dot_dot(&mut self) {
        if matches!(self.get_token(), Token::DotDot) {
            self.scan();
        } else {
            eprintln!("missing \"..\"");
        }
    }

    #[inline]
    pub fn t_for(&mut self) {
        self.check_token(TokenKind::For, Position::AP);
    }

    #[inline]
    pub fn t_greater_greater(&mut self) {
        if matches!(self.get_token(), Token::GreaterGreater) {
            self.scan(); // 跳过 >>
        } else {
            eprintln!("missing \">>\"");
        }
    }

    pub fn t_identifier(&mut self) {
        let token = self.get_token();
        if matches!(token, Token::Identifier(_)) {
            self.scan();
        } else if token.is_token_class_literal() {
            eprintln!("identifier expected");
            self.scan();
        } else {
            eprintln!("identifier expected");
        }
    }

    #[inline]
    pub fn t_in(&mut self) {
        self.check_token(TokenKind::In, Position::AP);
    }

    pub fn t_is(&mut self) {
        match self.get_token() {
            Token::Is => {
                self.scan();
                self.ignore(TokenKind::Semicolon);
            }
            Token::Arrow | Token::Of | Token::Equal => {
                eprintln!("missing IS");
                self.scan(); // 跳过本应是 IS 的符号
            }
            _ => {
                self.wrong_token(TokenKind::Is, Position::AP);
            }
        }
        while matches!(self.get_token(), Token::Is) {
            eprintln!("extra IS ignored");
            self.scan();
        }
    }

    #[inline]
    pub fn t_left_paren(&mut self) {
        if matches!(self.get_token(), Token::LeftParen) {
            self.scan();
        } else {
            eprintln!("missing \"(\"");
        }
    }

    #[inline]
    pub fn t_loop(&mut self) {
        if matches!(self.get_token(), Token::Do) {
            eprintln!("LOOP expected");
            self.scan();
        } else {
            self.check_token(TokenKind::Loop, Position::AP);
        }
    }

    #[inline]
    pub fn t_mod(&mut self) {
        self.check_token(TokenKind::Mod, Position::AP);
    }

    #[inline]
    pub fn t_new(&mut self) {
        self.check_token(TokenKind::New, Position::AP);
    }

    #[inline]
    pub fn t_of(&mut self) {
        self.check_token(TokenKind::Of, Position::AP);
    }

    #[inline]
    pub fn t_or(&mut self) {
        self.check_token(TokenKind::Or, Position::AP);
    }

    #[inline]
    pub fn t_private(&mut self) {
        self.check_token(TokenKind::Private, Position::SC);
    }

    #[inline]
    pub fn t_range(&mut self) {
        self.check_token(TokenKind::Range, Position::AP);
    }

    #[inline]
    pub fn t_record(&mut self) {
        self.check_token(TokenKind::Record, Position::AP);
    }

    #[inline]
    pub fn t_right_paren(&mut self) {
        if matches!(self.get_token(), Token::RightParen) {
            self.scan();
        } else {
            eprintln!("missing \")\"");
        }
    }

    pub fn t_semicolon(&mut self) {
        match self.get_token() {
            Token::Semicolon => {
                self.scan();

                if matches!(self.get_token(), Token::Semicolon) {
                    eprintln!("extra \";\" ignored");
                    self.scan();
                }
                return;
            }
            Token::Colon => {
                eprintln!("\":\" should be \";\"");
                self.scan();
                return;
            }
            Token::Comma => {
                eprintln!("\",\" should be \";\"");
                self.scan();
                return;
            }
            Token::Dot => {
                eprintln!("\".\" should be \";\"");
                self.scan();
                return;
            }
            _ => {}
        }

        // 前一个token是 ; 的情况下不应该合法地到这里
        if matches!(self.get_prev_token(), Token::Semicolon) {
            return;
        }

        match self.get_token() {
            Token::VerticalBar => {
                eprintln!("unexpected occurrence of \"|\", did you mean \"OR\"?");
                self.resync_past_semicolon();
                return;
            }
            Token::Pragma => {
                if !self.token_is_at_start_of_line() {
                    self.pragmas_misplaced();

                    if matches!(self.get_token(), Token::Semicolon) {
                        self.scan();
                    }
                    return;
                }
            }
            _ => {}
        }
        eprintln!("missing \";\"");
    }

    #[inline]
    pub fn t_then(&mut self) {
        self.check_token(TokenKind::Then, Position::AP);
    }
    #[inline]
    pub fn t_type(&mut self) {
        self.check_token(TokenKind::Type, Position::BC);
    }
    #[inline]
    pub fn t_use(&mut self) {
        self.check_token(TokenKind::Use, Position::SC);
    }
    #[inline]
    pub fn t_when(&mut self) {
        self.check_token(TokenKind::When, Position::SC);
    }
    #[inline]
    pub fn t_with(&mut self) {
        self.check_token(TokenKind::With, Position::BC);
    }

    /// Procedures have names of the form TF_xxx, where Tok_xxx is a token
    /// name check that the current token matches the required token, and
    /// if so, scan past it. If not, an error message is issued indicating
    /// that the required token is not present (xxx expected).
    ///
    /// If the missing token is at the end of the line, then control returns
    /// immediately after posting the message. If there are remaining tokens
    /// on the current line, a search is conducted to see if the token
    /// appears later on the current line, as follows:
    ///
    /// A call to Scan_Save is issued and a forward search for the token
    /// is carried out. If the token is found on the current line before a
    /// semicolon, then it is scanned out and the scan continues from that
    /// point. If not the scan is restored to the point where it was missing.
    pub fn tf_arrow(&mut self) {
        match self.get_token() {
            Token::Arrow => self.scan(),
            Token::ColonEqual => self.t_arrow(),
            _ => {
                self.t_arrow();
                let scan_state = self.save_scan_state();

                loop {
                    if self.get_prev_token_loc() < self.get_current_line_start()
                        || matches!(self.get_token(), Token::Semicolon | Token::Eof)
                    {
                        self.restore_scan_state(scan_state);
                        return;
                    }

                    self.scan();

                    if matches!(self.get_token(), Token::Arrow) {
                        self.scan();
                        return;
                    }
                }
            }
        }
    }

    pub fn tf_is(&mut self) {
        match self.get_token() {
            Token::Is => self.t_is(),
            Token::Of | Token::Arrow | Token::Equal => self.t_is(),
            _ => {
                self.t_is();
                let scan_state = self.save_scan_state();
                loop {
                    // 遇到结尾：语句结尾、换行、文本结尾
                    if self.get_prev_token_loc() < self.get_current_line_start()
                        || matches!(self.get_token(), Token::Semicolon | Token::Eof)
                    {
                        self.restore_scan_state(scan_state);
                        return;
                    }
                    self.scan(); // 跳过当前token
                    if matches!(self.get_token(), Token::Is | Token::Of | Token::Arrow) {
                        self.scan();
                        return;
                    }
                }
            }
        }
    }

    pub fn tf_loop(&mut self) {
        match self.get_token() {
            Token::Loop => self.scan(),
            Token::Then | Token::Do => self.t_loop(),
            _ => {
                self.t_loop();
                let scan_state = self.save_scan_state();

                loop {
                    if self.get_prev_token_loc() < self.get_current_line_start()
                        || matches!(self.get_token(), Token::Semicolon | Token::Eof)
                    {
                        self.restore_scan_state(scan_state);
                        return;
                    }

                    self.scan(); // 继续扫描

                    if matches!(self.get_token(), Token::Loop | Token::Then) {
                        self.scan(); // 跳过 LOOP 或者 THEN （错误信息已给出）
                        return;
                    }
                }
            }
        }
    }

    pub fn tf_return(&mut self) {
        if matches!(self.get_token(), Token::Return) {
            self.scan(); // 跳过 RETURN
        } else {
            eprintln!("missing RETURN");
            let scan_state = self.save_scan_state();

            loop {
                // 此时扫到语句或者文件末尾
                if self.get_prev_token_loc() < self.get_current_line_start()
                    || matches!(self.get_token(), Token::Semicolon | Token::Eof)
                {
                    self.restore_scan_state(scan_state);
                    return;
                }

                self.scan();

                if matches!(self.get_token(), Token::Return) {
                    self.scan();
                    return;
                }
            }
        }
    }

    pub fn tf_semicolon(&mut self) {
        if matches!(self.get_token(), Token::Semicolon) {
            self.t_semicolon();
        } else if matches!(self.get_prev_token(), Token::Semicolon) {
        } else {
            if matches!(self.get_token(), Token::Pragma) && !self.token_is_at_start_of_line() {
                self.pragmas_misplaced();
                if matches!(self.get_token(), Token::Semicolon) {
                    self.t_semicolon();
                    return;
                }
            }

            self.t_semicolon();

            let scan_state = self.save_scan_state();
            loop {
                // 换行或者到文件末尾
                if self.get_prev_token_loc() < self.get_current_line_start() || matches!(self.get_token(), Token::Eof) {
                    self.restore_scan_state(scan_state);
                    return;
                }

                self.scan();

                // 找到 ; 或者推断语句结束
                if matches!(self.get_token(), Token::Semicolon) {
                    self.t_semicolon();
                    return;
                } else if self.get_token().is_token_class_after_sm() {
                    return;
                }
            }
        }
    }

    pub fn tf_then(&mut self) {
        if matches!(self.get_token(), Token::Then) {
            self.scan(); // 跳过 THEN
        } else {
            self.t_then(); // 检查 THEN
            let scan_state = self.save_scan_state();

            loop {
                // 此时换行或者达到了语句或者文本的结尾
                if self.get_prev_token_loc() < self.get_current_line_start()
                    || matches!(self.get_token(), Token::Semicolon | Token::Eof)
                {
                    self.restore_scan_state(scan_state);
                    return;
                }

                self.scan(); // 继续查找

                if matches!(self.get_token(), Token::Then) {
                    self.scan(); // 跳过 THEN
                    return;
                }
            }
        }
    }

    pub fn tf_use(&mut self) {
        if matches!(self.get_token(), Token::Use) {
            self.scan(); // 跳过 USE
        } else {
            self.t_use();
            let scan_state = self.save_scan_state();

            loop {
                // 到达文本末尾或者语句末尾
                if self.get_prev_token_loc() < self.get_current_line_start()
                    || matches!(self.get_token(), Token::Semicolon | Token::Eof)
                {
                    self.restore_scan_state(scan_state);
                    return;
                }

                self.scan(); // 继续扫描

                if matches!(self.get_token(), Token::Use) {
                    self.scan(); // 跳过 USE
                    return;
                }
            }
        }
    }
}
