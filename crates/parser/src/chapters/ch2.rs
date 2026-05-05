use lexer::token::Token;

use crate::error::ParseError;
use crate::mem::NodeId;
use crate::names::PragmaKind;
use crate::node::AstNode;
use crate::parser::Parser;
use crate::utils::IdCheck;

impl Parser {
    /*
    ---------------------
    -- 2.3  Identifier --
    ---------------------

    --  IDENTIFIER ::= LETTER {[UNDERLINE] LETTER_OR_DIGIT}

    --  LETTER_OR_DIGIT ::= IDENTIFIER_LETTER | DIGIT

    --  An IDENTIFIER shall not be a reserved word

    --  Error recovery: can raise Error_Resync (cannot return Error)
    */
    // [x]
    pub fn identifier(&mut self, c: IdCheck) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| match s.get_token() {
            Token::Identifier(name) => {
                let ident = s.new_node(AstNode::Identifier(name.clone()), s.get_token_loc());
                s.scan(); // 跳过 identifier
                Ok(ident)
            }
            _ => {
                if s.is_reserved_identifier(c) {
                    s.scan_reserved_identifier();
                    if let Token::Identifier(name) = s.get_token() {
                        let ident = s.new_node(AstNode::Identifier(name.clone()), s.get_token_loc());
                        s.scan(); // 跳过该 token
                        Ok(ident)
                    } else {
                        unreachable!("扫描后当前token必然为Identifier");
                    }
                } else {
                    s.t_identifier(); // 检查 identifier
                    Err(ParseError::Resync)
                }
            }
        })
    }

    /*
    --------------------------
    -- 2.3  Letter Or Digit --
    --------------------------

    --  Parsed by P_Identifier (2.3)

    --------------------------
    -- 2.4  Numeric Literal --
    --------------------------

    --  NUMERIC_LITERAL ::= DECIMAL_LITERAL | BASED_LITERAL

    --  Numeric literal is returned by the scanner as either
    --  Tok_Integer_Literal or Tok_Real_Literal

    ----------------------------
    -- 2.4.1  Decimal Literal --
    ----------------------------

    --  DECIMAL_LITERAL ::= NUMERAL [.NUMERAL] [EXPONENT]

    --  Handled by scanner as part of numeric lIteral handing (see 2.4)

    --------------------
    -- 2.4.1  Numeral --
    --------------------

    --  NUMERAL ::= DIGIT {[UNDERLINE] DIGIT}

    --  Handled by scanner as part of numeric literal handling (see 2.4)

    ---------------------
    -- 2.4.1  Exponent --
    ---------------------

    --  EXPONENT ::= E [+] NUMERAL | E - NUMERAL

    --  Handled by scanner as part of numeric literal handling (see 2.4)

    --------------------------
    -- 2.4.2  Based Literal --
    --------------------------

    --  BASED_LITERAL ::=
    --   BASE # BASED_NUMERAL [.BASED_NUMERAL] # [EXPONENT]

    --  Handled by scanner as part of numeric literal handling (see 2.4)

    -----------------
    -- 2.4.2  Base --
    -----------------

    --  BASE ::= NUMERAL

    --  Handled by scanner as part of numeric literal handling (see 2.4)

    --------------------------
    -- 2.4.2  Based Numeral --
    --------------------------

    --  BASED_NUMERAL ::=
    --    EXTENDED_DIGIT {[UNDERLINE] EXTENDED_DIGIT}

    --  Handled by scanner as part of numeric literal handling (see 2.4)

    ---------------------------
    -- 2.4.2  Extended Digit --
    ---------------------------

    --  EXTENDED_DIGIT ::= DIGIT | A | B | C | D | E | F

    --  Handled by scanner as part of numeric literal handling (see 2.4)

    ----------------------------
    -- 2.5  Character Literal --
    ----------------------------

    --  CHARACTER_LITERAL ::= ' GRAPHIC_CHARACTER '

    --  Handled by the scanner and returned as Tok_Character_Literal

    -------------------------
    -- 2.6  String Literal --
    -------------------------

    --  STRING LITERAL ::= "{STRING_ELEMENT}"

    --  Handled by the scanner and returned as Tok_Character_Literal
    --  or if the string looks like an operator as Tok_Operator_Symbol.

    -------------------------
    -- 2.6  String Element --
    -------------------------

    --  STRING_ELEMENT ::= "" | non-quotation_mark_GRAPHIC_CHARACTER

    --  A STRING_ELEMENT is either a pair of quotation marks ("),
    --  or a single GRAPHIC_CHARACTER other than a quotation mark.

    --  Handled by scanner as part of string literal handling (see 2.4)

    ------------------
    -- 2.7  Comment --
    ------------------

    --  A COMMENT starts with two adjacent hyphens and extends up to the
    --  end of the line. A COMMENT may appear on any line of a program.

    --  Handled by the scanner which simply skips past encountered comments

    -----------------
    -- 2.8  Pragma --
    -----------------

    --  PRAGMA ::= pragma IDENTIFIER
    --    [(PRAGMA_ARGUMENT_ASSOCIATION {, PRAGMA_ARGUMENT_ASSOCIATION})];

    --  The caller has checked that the initial token is PRAGMA

    --  Error recovery: cannot raise Error_Resync

    --  One special piece of processing is needed in this routine. As described
    --  in the section on "Handling semicolon used in place of IS" in module
    --  Parse, the parser detects the case of missing subprogram bodies to
    --  allow recovery from this syntactic error. Pragma INTERFACE (and, for
    --  Ada 95, pragma IMPORT) can appear in place of the body. The parser must
    --  recognize the use of these two pragmas in this context, otherwise it
    --  will think there are missing bodies, and try to change ; to IS, when
    --  in fact the bodies ARE present, supplied by these pragmas.
    */
    // [x]
    pub fn pragma(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                let pragma_sloc = s.get_token_loc();
                s.scan(); // 跳过 PRAGMA

                let ident_node = s.identifier(IdCheck::None)?;
                let pragma_name = match s.get_node(ident_node).unwrap() {
                    AstNode::Identifier(name) => PragmaKind::from_str(&name),
                    _ => return Err(ParseError::Resync), // 不接受非法的 pragma 名称
                };
                s.remove_node(ident_node); // 清除这个临时节点

                let (interface_check_required, import_check_required) = if s.sis_entry_active {
                    (false, pragma_name == PragmaKind::Import) // NOTE: 此处不支持interface的检查 [par-ch2.adb:287-293]
                } else {
                    (false, false)
                };

                let token = s.get_token();
                let mut argument_associations = Vec::new();
                if matches!(token, Token::LeftParen)
                    || (!matches!(token, Token::Semicolon) && !s.token_is_at_start_of_line())
                {
                    s.t_left_paren(); // 检查 (

                    // 获取pragma_argument_association
                    loop {
                        argument_associations.push(s.pragma_argument_association());

                        // NOTE: 此处忽略了 sis 检测逻辑 [par-ch2.adb:310-321]
                        if !matches!(s.get_token(), Token::Comma) {
                            break;
                        }
                        s.scan();
                    }

                    // NOTE: 此处忽略了 pragma DEBUG 的检查 [par-ch2.adb:333-338]

                    s.t_right_paren(); // 检查 )
                }

                let semicolon_pos = s.get_token_loc();
                // NOTE: 此处忽略了 pragma STYLE_CHECKS 的检查 [par-ch2.adb:359-363]
                s.skip_pragma_semicolon();
                let pragma = Self::check_pragma(
                    AstNode::Pragma {
                        name: pragma_name,
                        argument_associations,
                    },
                    semicolon_pos,
                );

                Ok(s.new_node(pragma, pragma_sloc))
            },
            |s, err| match err {
                ParseError::Resync => {
                    s.resync_past_semicolon();
                    NodeId::ERROR
                }
                _ => unreachable!(),
            },
        )
    }

    // [x]
    fn skip_pragma_semicolon(&mut self) {
        if !matches!(self.get_token(), Token::Semicolon) {
            self.t_semicolon();
            self.resync_past_semicolon();
        } else {
            self.scan();
        }
    }

    // [x]
    fn check_pragma(pragma: AstNode, eloc: usize) -> AstNode {
        // TODO：检查pragma参数的合法性
        if let AstNode::Pragma {
            name,
            argument_associations,
        } = &pragma
        {
            pragma
        } else {
            unreachable!()
        }
    }

    /*
    --  This routine is called if a pragma is encountered in an inappropriate
    --  position, the pragma is scanned out and control returns to continue.

    --  The caller has checked that the initial token is pragma

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn pragmas_misplaced(&mut self) {
        self.scope_exec(|s| {
            while matches!(s.get_token(), Token::Pragma) {
                s.error_msg("pragma not allowed here".to_string());
                let _junk = s.pragma(); // 扫描出垃圾节点
            }
            s.scope_clean_up(); // 清理当前上下文
        })
    }

    /*
    --  This function is called to scan out an optional sequence of pragmas.
    --  If no pragmas are found, then No_List is returned.

    --  Error recovery: Cannot raise Error_Resync
    */
    // [x]
    pub fn pragmas_opt(&mut self) -> Vec<NodeId> {
        let mut l = Vec::new();
        if matches!(self.get_token(), Token::Pragma) {
            self.pragmas_opt_append(&mut l);
        }
        l
    }

    /*
    --  This procedure is called to scan out an optional sequence of pragmas.
    --  Any pragmas found are appended to the list provided as an argument.

    --  Error recovery: Cannot raise Error_Resync
    */
    // [x]
    pub fn pragmas_opt_append(&mut self, list: &mut Vec<NodeId>) {
        while matches!(self.get_token(), Token::Pragma) {
            let p = self.pragma();
            // NOTE: 此处忽略了对 pragma ASSERT 和 pragma DEBUG 的检查 [par-ch2.adb:421-425]
            list.push(p);
        }
    }

    /*
    --------------------------------------
    -- 2.8  Pragma_Argument Association --
    --------------------------------------

    --  PRAGMA_ARGUMENT_ASSOCIATION ::=
    --    [pragma_argument_IDENTIFIER =>] NAME
    --  | [pragma_argument_IDENTIFIER =>] EXPRESSION

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn pragma_argument_association(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let assoc_sloc = s.get_token_loc();

            let ident = if let Token::Identifier(name) = s.get_token() {
                let ident = name.clone();
                let scan_state = s.save_scan_state();
                s.scan(); // 跳过 identifier
                if matches!(s.get_token(), Token::Arrow) {
                    s.scan();
                    ident
                } else {
                    s.restore_scan_state(scan_state);
                    "".to_string()
                }
            } else {
                "".to_string()
            };

            let expression = s.expression();

            s.new_node(AstNode::PragmaArgumentAssociation { ident, expression }, assoc_sloc)
        })
    }
}
