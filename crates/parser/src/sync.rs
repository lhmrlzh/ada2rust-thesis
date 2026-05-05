use lexer::token::Token;

use crate::parser::Parser;

impl Parser {
    /// This routine is called on initiating a resynchronization action
    fn resync_init(&mut self) {
        if self.get_token_loc() == self.last_resync_point {
            self.scan(); // 强制从扫描点往前推一个token，避免死循环
        }

        self.error_msg("resynchronizing!".to_string());
    }

    /// This routine is called on completing a resynchronization action
    fn resync_resume(&mut self) {
        self.last_resync_point = self.get_token_loc();

        self.error_msg("resuming here!".to_string());
    }

    ///  Used if an error occurs scanning a choice. The scan pointer is
    ///  advanced to the next vertical bar, arrow, or semicolon, whichever
    ///  comes first. We also quit if we encounter an end of file.
    pub fn resync_choice(&mut self) {
        self.resync_init();

        // 一直扫描直到找到一个 choice 的终止符（包括 EOF）
        while !self.get_token().is_token_class_cterm() {
            self.scan();
        }

        self.resync_resume();
    }

    /// Synchronize to next token which could be the start of a compilation
    /// unit, or to the end of file token.
    pub fn resync_cunit(&mut self) {
        self.resync_init();

        while !self.get_token().is_token_class_cunit() && !matches!(self.get_token(), Token::Eof) {
            self.scan(); // 跳过当前 token
        }

        self.resync_resume();
    }

    /// Used if an error is detected during the parsing of an expression.
    /// It skips past tokens until either a token which cannot be part of
    /// an expression is encountered (an expression terminator), or if a
    /// comma or right parenthesis or vertical bar is encountered at the
    /// current parenthesis level (a parenthesis level counter is maintained
    /// to carry out this test).
    pub fn resync_expression(&mut self) {
        self.resync_init();

        let mut parent_count = 0;
        loop {
            let token = self.get_token();
            let prev_token = self.get_prev_token();
            if token.is_token_class_eterm() // 当前 token 为 expression 的终止符
                || (token.is_token_class_atkwd() && !matches!(prev_token, Token::Apostrophe)) // 当前 token 为属性名，且前一个符号不是 '，即此时resync也应当终止
                || (parent_count == 0 && matches!(token, Token::Comma | Token::RightParen | Token::VerticalBar))
            // 父层级为 0, 此时, ) | 都可以认为是该表达式的终止位置
            {
                match (prev_token, token) {
                    (Token::Or, Token::Else) | (Token::And, Token::Then) | (_, Token::With) => {}
                    (_, _) => break,
                }
            }

            match token {
                Token::LeftParen => parent_count += 1,
                Token::RightParen => parent_count -= 1,
                _ => {}
            }

            self.scan(); // 跳过当前 token
        }

        self.resync_resume();
    }

    /// Used if an error occurs while scanning a sequence of declarations.
    /// The scan pointer is positioned past the next semicolon and the scan
    /// resumes. The scan is also resumed on encountering a token which
    /// starts a declaration (but we make sure to skip at least one token
    /// in this case, to avoid getting stuck in a loop).
    pub fn resync_past_semicolon(&mut self) {
        self.resync_init();

        loop {
            match self.get_token() {
                Token::Semicolon => {
                    // 遇到 ; 该语句结束，跳过
                    self.scan();
                    break;
                }
                token
                    if token.is_token_class_after_sm()
                        && (!matches!(token, Token::Private) || !matches!(self.get_prev_token(), Token::With)) =>
                {
                    // 当前符号大概率出现在 ; 之后，且非 WITH PRIVATE (修饰符，一定不会出现在 ; 之后)
                    break;
                }
                _ => self.scan(), // 跳过当前 token
            }
        }

        self.resync_resume();
    }

    /// Similar to Resync_Past_Semicolon, except that the scan pointer is
    /// left pointing to the semicolon rather than past it.
    pub fn resync_to_semicolon(&mut self) {
        self.resync_init();

        loop {
            match self.get_token() {
                Token::Semicolon => break,
                token
                    if token.is_token_class_after_sm()
                        && (!matches!(token, Token::Private) || !matches!(self.get_prev_token(), Token::With)) =>
                {
                    break;
                }
                _ => self.scan(),
            }
        }

        self.resync_resume();
    }

    /// Used if an error occurs while scanning a sequence of statements.
    /// The scan pointer is positioned past the next semicolon, or to the
    /// next occurrence of either then or loop, and the scan resumes.
    pub fn resync_past_semicolon_or_to_loop_or_then(&mut self) {
        self.resync_init();

        loop {
            // 终止条件：
            // 1. ;
            // 2. 遇到 ; 后的符号，且当前 token 组合不是 WITH PRIVATE
            // 3. THEN 或者 LOOP （循环）
            match self.get_token() {
                Token::Semicolon => {
                    self.scan(); // 跳过 ;
                    break;
                }
                token
                    if token.is_token_class_after_sm()
                        && (!matches!(token, Token::Private) || !matches!(self.get_prev_token(), Token::With)) =>
                {
                    break;
                }
                Token::Then | Token::Loop => break,
                _ => self.scan(), // 跳过当前 token
            }
        }

        self.resync_resume();
    }

    /// Used when an error occurs scanning an entry index specification.
    /// The scan pointer is positioned to the next WHEN (or to IS or
    /// semicolon if either of these appear before WHEN, indicating
    /// another error has occurred).
    /// 实际功能是跳过 entry_index_specification 这个产生式直接到 entry_barrier（即 WHEN），
    /// 更极端地，我们接受 entry_barrier 也没写的情形（即 IS），甚至于更深层的结构没写也能
    /// 接受（即 ;）
    pub fn resync_to_when(&mut self) {
        self.resync_init();

        loop {
            if matches!(self.get_token(), Token::Semicolon | Token::When | Token::Is) {
                break;
            }
            self.scan(); // 跳过当前 token
        }

        self.resync_resume();
    }

    /// Used if an error occurs while scanning a parenthesized list of items
    /// separated by semicolons. The scan pointer is advanced to the next
    /// semicolon or right parenthesis at the outer parenthesis level, or
    /// to the next is or RETURN keyword occurence, whichever comes first.
    pub fn resync_semicolon_list(&mut self) {
        self.resync_init();
        let mut parent_count = 0;

        loop {
            match self.get_token() {
                Token::Eof | Token::Semicolon | Token::Is => {
                    break;
                }
                token if token.is_token_class_after_sm() => {
                    break;
                }
                Token::LeftParen => parent_count += 1,
                Token::RightParen => {
                    if parent_count == 0 {
                        break;
                    } else {
                        parent_count -= 1;
                    }
                }
                _ => self.scan(), // 跳过当前 token
            }
        }
        self.resync_resume();
    }
}
