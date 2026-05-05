use lexer::chars::HT;
use lexer::lexer::ScanState;
use lexer::token::{Token, TokenKind};

use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::{ExprForm, Parser};

#[derive(Default, PartialEq, Eq)]
pub enum IdCheck {
    #[default]
    None,
    CommaRightParen,
    CommaColon,
    Do,
    Dot,
    GreaterGreater,
    In,
    Is,
    LeftParenSemicolon,
    Use,
    VerticalBarArrow,
}

impl Parser {
    /// This function is called in an error situation. It checks if the
    /// current token is an identifier whose name is a plausible bad
    /// spelling of the given keyword token, and if so, issues an error
    /// message, sets Token from T, and returns True. Otherwise Token is
    /// unchanged, and False is returned.
    pub fn bad_spelling_of(&mut self, t: TokenKind) -> bool {
        if let Token::Identifier(name) = self.get_token() {
            // TODO：完成检查功能
            false
        } else {
            false
        }
    }

    /// Given an expression E, that has just been scanned, so that Expr_Form
    /// is still set, outputs an error if E is a non-simple expression. E is
    /// not modified by this call.
    pub fn check_simple_expression(&mut self, e: NodeId) {
        if matches!(self.expr_form, ExprForm::NonSimple) {
            self.error_msg("this expression must be parenthesized".to_string());
        }
    }

    ///  Called to check that a node representing a name (or call) is
    ///  suitable for a subtype mark, i.e, that it is an identifier or
    ///  a selected component. If so, or if it is already Error, then
    ///  it is returned unchanged. Otherwise an error message is issued
    ///  and Error is returned.
    // [x]
    pub fn check_subtype_mark(&mut self, mark: NodeId, nodes_created: Vec<NodeId>) -> NodeId {
        match self.get_node(mark).unwrap_or_default() {
            AstNode::Identifier(_) | AstNode::SelectedComponent { .. } | AstNode::Error => {
                self.scope_commit_nodes(nodes_created);
                return mark;
            }
            AstNode::AttributeReference { attribute_name, .. } => {
                if attribute_name.is_type_attribute() {
                    self.scope_commit_nodes(nodes_created);
                    return mark;
                }
            }
            _ => {}
        }
        self.remove_nodes_from_table(nodes_created);
        self.error_msg("subtype mark expected".to_string());
        NodeId::ERROR
    }

    /// Used in comma delimited lists to determine if a comma is present, or
    /// can reasonably be assumed to have been present (an error message is
    /// generated in the latter case). If True is returned, the scan has been
    /// positioned past the comma. If False is returned, the scan position
    /// is unchanged. Note that all comma-delimited lists are terminated by
    /// a right paren, so the only legitimate tokens when Comma_Present is
    /// called are right paren and comma. If some other token is found, then
    /// Comma_Present has the job of deciding whether it is better to pretend
    /// a comma was present, post a message for a missing comma and return
    /// True, or return False and let the caller diagnose the missing right
    /// parenthesis.
    pub fn comma_present(&mut self) -> bool {
        match self.get_token() {
            Token::Comma => {
                self.t_comma();
                true
            }
            Token::RightParen => false,
            Token::Pragma => {
                self.pragmas_misplaced();
                self.comma_present()
            }
            Token::Semicolon => {
                let scan_state = self.save_scan_state();
                self.scan();

                // 可能将参数列表误写为了(xxx => xxx;)的形式
                if matches!(self.get_token(), Token::Identifier(_)) {
                    self.scan();

                    if matches!(self.get_token(), Token::Arrow) {
                        return self.assume_comma(scan_state);
                    }
                }

                let mut parent_count = 0;

                loop {
                    match self.get_token() {
                        Token::Semicolon | Token::Eof => {
                            self.restore_scan_state(scan_state);
                            return false;
                        }
                        Token::Comma => {
                            if parent_count == 0 {
                                break;
                            }
                        }
                        Token::LeftParen => {
                            parent_count += 1;
                        }
                        Token::RightParen => {
                            if parent_count == 0 {
                                break;
                            }
                            parent_count -= 1;
                        }
                        _ => {}
                    }
                    self.scan();
                }
                self.assume_comma(scan_state)
            }
            token if token.is_token_class_eterm() => false,
            _ => {
                self.t_comma();
                true
            }
        }
    }

    /*
    --  If we fall through the loop, it means that we found a terminating
    --  right paren or another comma. In either case it is reasonable to
    --  assume that the semicolon was really intended to be a comma. Also
    --  come here for the identifier arrow case.
    */
    fn assume_comma(&mut self, scan_state: ScanState) -> bool {
        self.restore_scan_state(scan_state);
        self.error_msg("\";\" illegal here, replaced by \",\"".to_string());
        self.scan();
        true
    }

    /*
    --  If current token matches T, then give an error message and skip
    --  past it, otherwise the call has no effect at all. T may be any
    --  reserved word token, or comma, left or right paren, or semicolon.
    */
    pub fn ignore(&mut self, t: TokenKind) {
        if self.get_token().kind() != t {
            return;
        }

        match t {
            TokenKind::Comma => {
                self.error_msg("unexpected \",\" ignored".to_string());
            }
            TokenKind::LeftParen => {
                self.error_msg("unexpected \"(\" ignored".to_string());
            }
            TokenKind::RightParen => {
                self.error_msg("unexpected \".to_string())\" ignored".to_string());
            }
            TokenKind::Semicolon => {
                self.error_msg("unexpected \";\" ignored".to_string());
            }
            _ => {
                self.error_msg(format!("unexpected keyword {} ignored", self.get_token()));
            }
        }
        self.scan();
    }

    /*
    --  Test if current token is a reserved identifier. This test is based
    --  on the token being a keyword and being spelled in typical identifier
    --  style (i.e. starting with an upper case letter). The parameter C
    --  determines the special treatment if a reserved word is encountered
    --  that has the normal casing of a reserved word.
    */
    pub fn is_reserved_identifier(&mut self, c: IdCheck) -> bool {
        if !self.get_token().is_reserved_keyword_token() {
            false
        } else if c != IdCheck::None {
            let scan_state = self.save_scan_state();
            self.scan(); // 跳过当前 token

            let token = self.get_token();
            let ok_next_tok = match c {
                IdCheck::CommaRightParen => matches!(token, Token::Comma | Token::RightParen),
                IdCheck::CommaColon => matches!(token, Token::Comma | Token::Colon),
                IdCheck::Do => matches!(token, Token::Do),
                IdCheck::Dot => matches!(token, Token::Dot),
                IdCheck::GreaterGreater => matches!(token, Token::GreaterGreater),
                IdCheck::In => matches!(token, Token::In),
                IdCheck::Is => matches!(token, Token::Is),
                IdCheck::LeftParenSemicolon => matches!(token, Token::LeftParen | Token::Semicolon),
                IdCheck::Use => matches!(token, Token::Use),
                IdCheck::VerticalBarArrow => matches!(token, Token::VerticalBar | Token::Arrow),
                _ => false,
            };

            self.restore_scan_state(scan_state);
            ok_next_tok
        } else {
            false
        }
    }

    /*
    --  Called when the previous token is an identifier (whose Token_Node
    --  value is given by Prev) to check if current token is an identifier
    --  that can be merged with the previous one adding an underscore. The
    --  merge is only attempted if the following token matches Nxt. If all
    --  conditions are met, an error message is issued, and the merge is
    --  carried out, modifying the Chars field of Prev.
    */
    // [x]
    pub fn merge_identifier(&mut self, prev: NodeId, nxt: TokenKind) {
        if !matches!(self.get_token(), Token::Identifier(_)) {
            return;
        }

        let scan_state = self.save_scan_state();
        self.scan(); // 跳过当前 token
        let flag = self.get_token().kind() == nxt;
        self.restore_scan_state(scan_state);

        if !flag {
            return;
        }

        if self.get_source()[self.get_token_loc() - 1] != ' '
            || self.get_token_loc() != self.get_prev_token_loc() + self.get_node(prev).unwrap().get_chars().len() + 1
        {
            return;
        }

        let name = if let Token::Identifier(name) = self.get_token() {
            name.clone()
        } else {
            unreachable!("如果不是 identifier 在函数开始就会 return")
        };

        if let AstNode::Identifier(prev_name) = self.get_node_mut(prev).unwrap() {
            *prev_name += &format!("_{}", &name);
        }

        self.error_msg("unexpected identifier, possibly & was meant here".to_string());
        self.scan(); // 跳过 identifier
    }

    /*
    --  Called in a place where no constraint is allowed, but one might
    --  appear due to a common error (e.g. after the type mark in a procedure
    --  parameter. If a constraint is present, an error message is posted,
    --  and the constraint is scanned and discarded.
    */
    // [x] Error链：constraint_opt -> no_constraint
    pub fn no_constraint(&mut self) -> Result<(), ParseError> {
        self.scope_exec(|s| {
            if s.get_token().is_token_class_consk() {
                s.error_msg("constraint not allowed here".to_string());
                let _junk = s.constraint_opt()?;
                s.scope_clean_up();
            }
            Ok(())
        })
    }

    /*
    --  Function to check for no right paren at end of expression, returns
    --  its argument if no right paren, else flags paren and returns Error.
    */
    pub fn no_right_paren(&mut self, expr: NodeId, nodes_created: Vec<NodeId>) -> NodeId {
        if matches!(self.get_token(), Token::RightParen) {
            self.remove_nodes_from_table(nodes_created);
            self.error_msg("unexpected right parenthesis".to_string());
            self.resync_expression();
            NodeId::ERROR
        } else {
            self.scope_commit_nodes(nodes_created);
            expr
        }
    }

    /*
    --  Determines if the current token is either Tok_Separate, or an
    --  identifier that is a possible misspelling of "separate" followed
    --  by a semicolon. True is returned if so, otherwise False.
    */
    pub fn separate_present(&mut self) -> bool {
        match self.get_token() {
            Token::Separate => true,
            Token::Identifier(_) => {
                let scan_state = self.save_scan_state();
                self.scan(); // 跳过 identifier

                if matches!(self.get_token(), Token::Semicolon) {
                    self.restore_scan_state(scan_state);
                    self.bad_spelling_of(TokenKind::Separate)
                } else {
                    self.restore_scan_state(scan_state);
                    false
                }
            }
            _ => false,
        }
    }

    /*
    --  Determines if the current token is the last token on the line
    */
    pub fn token_is_at_end_of_line(&self) -> bool {
        let mut s = self.get_scan_loc();
        let source = self.get_source();

        while source[s] == ' ' || source[s] == HT {
            s += 1;
        }

        // 1. ' ' = 0x20, 小于该值的都是特殊符号（CR/LF/VT/FF/EOF）
        // 2. --，即注释的情况
        source[s] < ' ' || (source[s] == '-' && source[s + 1] == '-')
    }

    /*
    --  Determines if the current token is the first token on the line
    */
    pub fn token_is_at_start_of_line(&self) -> bool {
        self.get_token_loc() == self.get_first_non_blank_location() || matches!(self.get_token(), Token::Eof)
    }
}

impl Parser {
    pub fn set_abstract_present(&mut self, n: NodeId, v: bool) {
        assert!(!n.is_error_or_empty(), "can't handle empty or error node!");

        let node = self.get_node_mut(n).unwrap(); // 我们强制要求节点在表中
        match node {
            AstNode::DerivedTypeDefinition { abstract_present, .. } => *abstract_present = v,
            AstNode::FormalDerivedTypeDefinition { abstract_present, .. } => *abstract_present = v,
            AstNode::FormalPrivateTypeDefinition { abstract_present, .. } => *abstract_present = v,
            AstNode::PrivateExtensionDeclaration { abstract_present, .. } => *abstract_present = v,
            AstNode::RecordDefinition { abstract_present, .. } => *abstract_present = v,
            _ => {
                unreachable!("AstNode {:?} has no attribute abstract_present!", node);
            }
        }
    }

    pub fn set_unknown_discriminants_present(&mut self, n: NodeId, v: bool) {
        assert!(!n.is_error_or_empty(), "can't handle empty or error node!");

        let node = self.get_node_mut(n).unwrap(); // 我们强制要求节点在表中
        match node {
            AstNode::FormalTypeDeclaration {
                unknown_discriminants_present,
                ..
            } => *unknown_discriminants_present = v,
            AstNode::IncompleteTypeDeclaration {
                unknown_discriminants_present,
                ..
            } => *unknown_discriminants_present = v,
            AstNode::PrivateExtensionDeclaration {
                unknown_discriminants_present,
                ..
            } => *unknown_discriminants_present = v,
            AstNode::PrivateTypeDeclaration {
                unknown_discriminants_present,
                ..
            } => *unknown_discriminants_present = v,
            _ => unreachable!("AstNode {:?} has no attribute unknown_discriminants_present!", node),
        }
    }
}

impl Parser {
    /// 检查当前`token`是否为保留字，且希望作为一个`identifier`使用。
    /// 如果`c == Id::Check::None`，此时不接受保留字，否则根据后一个
    /// `token`是否被允许来判断是否接受
    ///
    /// # Arguments
    ///
    /// - `&mut self` (`undefined`) - Describe this parameter.
    /// - `c` (`IdCheck`) - Describe this parameter.
    ///
    /// # Returns
    ///
    /// - `bool` - Describe the return value.
    ///
    pub fn scan_reserved_identifier(&mut self) {
        self.scope_exec(|s| {
            let name = match s.get_token() {
                Token::Identifier(name) => name.clone(),
                Token::IntegerLiteral(name) => format!("reserved_integer_literal_{}", name),
                Token::RealLiteral(name) => format!("reserved_real_literal_{}", name),
                Token::StringLiteral(name) => format!("reserved_string_literal_{}", name),
                Token::CharLiteral(c) => format!("reserved_char_literal_{}", c),
                Token::OperatorSymbol(kind) => format!("reserved_operator_symbol_{}", kind),
                Token::Special(_c) => todo!("不清楚用途"),
                token => format!("reserved_{}", token),
            };

            // 显式地报错提示
            s.error_msg(format!("reserved word {} cannot be used as identifier!", s.get_token()));

            // 手动设定当前 token
            *s.get_token_mut() = Token::Identifier(name);
        })
    }
}
