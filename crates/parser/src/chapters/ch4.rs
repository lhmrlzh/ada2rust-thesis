use lexer::lexer::ScanState;
use lexer::names::AttributeKind;
use lexer::token::Token;

use crate::common::NO_LOC;
use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::{AstNode, AstNodeKind};
use crate::parser::{ExprForm, Parser};
use crate::utils::IdCheck;

impl Parser {
    /*
    --  Called to place complaint about bad range attribute at the given
    --  source location. Terminates by raising Error_Resync.
    */
    // [x]
    fn bad_range_attribute(&mut self) {
        self.error_msg("range attribute cannot be used in expression".to_string());
        self.resync_expression();
    }

    /*
    --------------------------
    -- 4.1  Name (also 6.4) --
    --------------------------

    --  NAME ::=
    --    DIRECT_NAME        | EXPLICIT_DEREFERENCE
    --  | INDEXED_COMPONENT  | SLICE
    --  | SELECTED_COMPONENT | ATTRIBUTE_REFERENCE
    --  | TYPE_CONVERSION    | FUNCTION_CALL
    --  | CHARACTER_LITERAL

    --  DIRECT_NAME ::= IDENTIFIER | OPERATOR_SYMBOL

    --  PREFIX ::= NAME | IMPLICIT_DEREFERENCE

    --  EXPLICIT_DEREFERENCE ::= NAME . all

    --  IMPLICIT_DEREFERENCE ::= NAME

    --  INDEXED_COMPONENT ::= PREFIX (EXPRESSION {, EXPRESSION})

    --  SLICE ::= PREFIX (DISCRETE_RANGE)

    --  SELECTED_COMPONENT ::= PREFIX . SELECTOR_NAME

    --  SELECTOR_NAME ::= IDENTIFIER | CHARACTER_LITERAL | OPERATOR_SYMBOL

    --  ATTRIBUTE_REFERENCE ::= PREFIX ' ATTRIBUTE_DESIGNATOR

    --  ATTRIBUTE_DESIGNATOR ::=
    --    IDENTIFIER [(static_EXPRESSION)]
    --  | access | delta | digits

    --  FUNCTION_CALL ::=
    --    function_NAME
    --  | function_PREFIX ACTUAL_PARAMETER_PART

    --  ACTUAL_PARAMETER_PART ::=
    --    (PARAMETER_ASSOCIATION {,PARAMETER_ASSOCIATION})

    --  PARAMETER_ASSOCIATION ::=
    --    [formal_parameter_SELECTOR_NAME =>] EXPLICIT_ACTUAL_PARAMETER

    --  EXPLICIT_ACTUAL_PARAMETER ::= EXPRESSION | variable_NAME

    --  Note: syntactically a procedure call looks just like a function call,
    --  so this routine is in practice used to scan out procedure calls as well.

    --  On return, Expr_Form is set to either EF_Name or EF_Simple_Name

    --  Error recovery: can raise Error_Resync

    --  Note: if on return Token = Tok_Apostrophe, then the apostrophe must be
    --  followed by either a left paren (qualified expression case), or by
    --  range (range attribute case). All other uses of apostrophe (i.e. all
    --  other attributes) are handled in this routine.

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn name(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            enum State {
                Start,                       // 程序入口，状态机内仅运行一次，从这里离开函数则必然是 simple_name
                ScanNameExtension,           // 确认名称扩展是否存在
                ScanNameExtensionOk,         // 选择名称扩展类型
                ScanNameExtensionDot,        // . 的扩展
                ScanNameExtensionApostrophe, // ' 的扩展
                ScanNameExtensionLeftParen,  // ( 的扩展
                LpStateExpr,                 // indexed_component，跳转前先设定 expr_node
                LpStateCall,                 // function_call
            }

            if !s.get_token().is_token_class_name() {
                s.error_msg("name expected".to_string());
                return Err(ParseError::Resync);
            }

            let mut state = State::Start;
            let mut name_node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
            let mut scan_state: ScanState = ScanState::default();

            // 扫描限定标识符
            loop {
                s.scan(); // 跳过 designator
                if !matches!(s.get_token(), Token::Dot) {
                    break;
                }
                scan_state = s.save_scan_state();
                s.scan(); // 跳过 .

                if !s.get_token().is_token_class_desig() {
                    state = State::ScanNameExtensionDot;
                    break;
                } else {
                    let selector = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                    name_node = s.new_node(
                        AstNode::SelectedComponent {
                            prefix: name_node,
                            selector_name: selector,
                        },
                        s.get_prev_token_loc(),
                    )
                }
            }

            let mut expr_node = NodeId::EMPTY;
            let mut args: Vec<NodeId> = Vec::new();

            'states: loop {
                match state {
                    State::Start => {
                        // 如果当前是 operator_symbol 的话，必然非 simple_name
                        // 1. 显式调用：a.b.c."<"(left, right)
                        // 2. 带扩展："<"'Access
                        if matches!(s.get_prev_token(), Token::OperatorSymbol(_)) {
                            state = State::ScanNameExtension;
                            continue 'states;
                        }

                        match s.get_token() {
                            Token::Apostrophe => {
                                scan_state = s.save_scan_state(); // 位于 '
                                s.scan(); // 跳过 '

                                // 特殊情况，将 ' 前面视为 name ，后面交由调用者处理
                                // 1. range_attribute_reference::= prefix'range_attribute_designator
                                // 2. qualified_expression::= subtype_mark'(expression)
                                //                          | subtype_mark'aggregate
                                if matches!(s.get_token(), Token::LeftParen | Token::Range) {
                                    s.restore_scan_state(std::mem::take(&mut scan_state)); // 回到 '
                                    s.expr_form = ExprForm::SimpleName;
                                    return Ok(name_node);
                                } else {
                                    state = State::ScanNameExtensionApostrophe;
                                    continue 'states;
                                }
                            }
                            Token::LeftParen => {
                                s.scan();
                                state = State::ScanNameExtensionLeftParen;
                                continue 'states;
                            }
                            // . 的情况已经在前面处理过，这里必然不是 . ，而是其他的非扩展符号
                            _ => {
                                s.expr_form = ExprForm::SimpleName;
                                return Ok(name_node);
                            }
                        }
                    }
                    State::ScanNameExtension => {
                        if !s.get_token().is_token_class_namext() || matches!(s.get_prev_token(), Token::CharLiteral(_))
                        {
                            s.expr_form = ExprForm::Name;
                            return Ok(name_node);
                        }
                        state = State::ScanNameExtensionOk;
                        continue 'states;
                    }
                    State::ScanNameExtensionOk => match s.get_token() {
                        Token::LeftParen => {
                            s.scan(); // 跳过 (
                            state = State::ScanNameExtensionLeftParen;
                            continue 'states;
                        }
                        Token::Apostrophe => {
                            scan_state = s.save_scan_state(); // 位于 '
                            s.scan(); // 跳过 '
                            state = State::ScanNameExtensionApostrophe;
                            continue 'states;
                        }
                        Token::Dot => {
                            scan_state = s.save_scan_state(); // 位于 .
                            s.scan(); // 跳过 .
                            state = State::ScanNameExtensionDot;
                            continue 'states;
                        }
                        _ => unreachable!("ScanNameExtension明确了当前token必须是这三者"),
                    },
                    State::ScanNameExtensionDot => {
                        let token = s.get_token();
                        if matches!(token, Token::All) {
                            name_node =
                                s.new_node(AstNode::ExplicitDereference { prefix: name_node }, s.get_token_loc());
                            s.scan(); // 跳过 ALL
                            state = State::ScanNameExtension;
                            continue 'states;
                        } else if token.is_token_class_name() {
                            let selector = s.new_node(AstNode::from_token(token), s.get_token_loc());
                            name_node = s.new_node(
                                AstNode::SelectedComponent {
                                    prefix: name_node,
                                    selector_name: selector,
                                },
                                s.get_prev_token_loc(),
                            );
                            s.scan(); // 跳过 selector
                            state = State::ScanNameExtension;
                            continue 'states;
                        } else if s.is_reserved_identifier(IdCheck::None) {
                            s.scan_reserved_identifier();
                            let selector_name = if let Token::Identifier(name) = s.get_token() {
                                s.new_node(AstNode::Identifier(name.clone()), s.get_token_loc())
                            } else {
                                unreachable!("扫描后必然是 identifier")
                            };
                            name_node = s.new_node(
                                AstNode::SelectedComponent {
                                    prefix: name_node,
                                    selector_name,
                                },
                                s.get_prev_token_loc(),
                            );
                            s.scan(); // 跳过当前 token
                            state = State::ScanNameExtension;
                            continue 'states;
                        } else if s.token_is_at_start_of_line() {
                            // 即 . 位于行尾，认为是 . 写错符号了
                            s.restore_scan_state(scan_state);
                            return Ok(name_node);
                        } else {
                            s.error_msg("selector expected".to_string());
                            return Err(ParseError::Resync);
                        }
                    }
                    State::ScanNameExtensionApostrophe => {
                        let attr_kind = match s.get_token() {
                            Token::Range | Token::LeftParen => {
                                s.restore_scan_state(scan_state);
                                s.expr_form = ExprForm::Name;
                                return Ok(name_node);
                            }
                            Token::Identifier(ident) => {
                                // OPTIMIZE: 此处或许能优化，避免一次clone
                                let ident = ident.clone();
                                let attr_kind = AttributeKind::from_name(&ident);
                                if attr_kind.is_error() {
                                    if s.apostrophe_should_be_semicolon(std::mem::take(&mut scan_state)) {
                                        s.expr_form = ExprForm::Name;
                                        return Ok(name_node);
                                    } else {
                                        s.error_msg(format!("unrecognized attribute {}", ident));
                                    }
                                }
                                attr_kind
                            }
                            Token::Delta => AttributeKind::Delta,
                            Token::Digits => AttributeKind::Digits,
                            Token::Access => AttributeKind::Access,
                            _ => {
                                if s.apostrophe_should_be_semicolon(scan_state) {
                                    s.expr_form = ExprForm::Name;
                                    return Ok(name_node);
                                } else {
                                    s.error_msg("attribute designator expected".to_string());
                                    return Err(ParseError::Resync);
                                }
                            }
                        };

                        let name_ext_sloc = s.get_prev_token_loc();
                        s.scan(); // 跳过 designator
                        // NOTE: 逻辑修改，Ada95不支持多参数的属性，而GNAT95提供了扩展 [par-ch4.adb:456-478]
                        let expression = if matches!(s.get_token(), Token::LeftParen) {
                            s.scan(); // 跳过 (

                            let expr = s.scope_exec(|s| {
                                let mut expr = s.expression();
                                if matches!(s.get_token(), Token::Arrow) {
                                    s.error_msg("named parameters not permitted for attributes".to_string());
                                    s.scan(); // 跳过 =>
                                    s.scope_clean_up();
                                    expr = s.expression();
                                }
                                expr
                            });

                            s.t_right_paren(); // 检查 )
                            expr
                        } else {
                            NodeId::EMPTY
                        };

                        name_node = s.new_node(
                            AstNode::AttributeReference {
                                prefix: name_node,
                                attribute_name: attr_kind,
                                expression,
                            },
                            name_ext_sloc,
                        );

                        state = State::ScanNameExtension;
                        continue 'states;
                    }
                    State::ScanNameExtensionLeftParen => {
                        // 三种情况：slice, indexed_component, function_call
                        if matches!(s.get_token(), Token::Identifier(_)) {
                            scan_state = s.save_scan_state(); // 位于 identifier
                            s.scan(); // 跳过 identifier

                            if matches!(s.get_token(), Token::Arrow | Token::ColonEqual) {
                                s.restore_scan_state(std::mem::take(&mut scan_state));
                                args = Vec::new();
                                state = State::LpStateCall;
                                continue 'states;
                            } else {
                                s.restore_scan_state(std::mem::take(&mut scan_state));
                            }
                        }

                        let nodes_created;
                        (expr_node, nodes_created) = s.scope_exec_without_commit(|s| s.expression_or_range_attribute());

                        let range_node = if s.expr_form == ExprForm::RangeAttr {
                            s.scope_commit_nodes(nodes_created);
                            expr_node
                        } else {
                            match s.get_token() {
                                Token::DotDot => {
                                    s.scope_commit_nodes(nodes_created);
                                    let range_sloc = s.get_token_loc();
                                    let low_bound = expr_node;
                                    s.check_simple_expression(low_bound);
                                    s.scan(); // 跳过 ..
                                    let high_bound = s.expression();
                                    s.check_simple_expression(high_bound);
                                    s.new_node(AstNode::Range { low_bound, high_bound }, range_sloc)
                                }
                                Token::Range => {
                                    if s.expr_form != ExprForm::SimpleName {
                                        s.remove_nodes_from_table(nodes_created);
                                        s.error_msg("subtype mark must precede RANGE".to_string());
                                        return Err(ParseError::Resync);
                                    }

                                    s.subtype_indication_preparsed(expr_node, nodes_created)?
                                }
                                _ => {
                                    s.scope_commit_nodes(nodes_created);
                                    args = Vec::new();
                                    state = State::LpStateExpr;
                                    continue 'states;
                                }
                            }
                        };

                        match s.get_token() {
                            Token::Comma => {
                                s.error_msg("slice cannot have more than one dimension".to_string());
                                return Err(ParseError::Resync);
                            }
                            Token::RightParen => {
                                s.scan(); // 跳过 (
                                if matches!(s.get_node(name_node).unwrap(), AstNode::OperatorSymbol(_)) {
                                    s.error_msg("illegal prefix for slice".to_string());
                                }
                                name_node = s.new_node(
                                    AstNode::Slice {
                                        prefix: name_node,
                                        discrete_range: range_node,
                                    },
                                    s.get_sloc(name_node),
                                );

                                if s.get_token().is_token_class_namext() {
                                    state = State::ScanNameExtensionOk;
                                    continue 'states;
                                } else {
                                    s.expr_form = ExprForm::Name;
                                    return Ok(name_node);
                                }
                            }
                            _ => {
                                s.t_right_paren();
                                return Err(ParseError::Resync);
                            }
                        }
                    }
                    State::LpStateExpr => {
                        args.push(expr_node);

                        if matches!(s.get_token(), Token::Arrow) {
                            s.error_msg("expect identifier in parameter association".to_string());
                            s.scan(); // 跳过 =>
                        } else if !s.comma_present() {
                            s.t_right_paren(); // 检查 )
                            name_node = s.new_node(
                                AstNode::IndexedComponent {
                                    prefix: name_node,
                                    expressions: std::mem::take(&mut args),
                                },
                                s.get_sloc(name_node),
                            );
                            state = State::ScanNameExtension;
                            continue 'states;
                        }

                        if matches!(s.get_token(), Token::Identifier(_)) {
                            scan_state = s.save_scan_state(); // 位于 identifier
                            s.scan(); // 跳过 identifier

                            if matches!(s.get_token(), Token::Arrow | Token::ColonEqual) {
                                s.restore_scan_state(std::mem::take(&mut scan_state)); // 回到 identifier
                                state = State::LpStateCall;
                                continue 'states;
                            } else {
                                s.restore_scan_state(std::mem::take(&mut scan_state)); // 回到 identifier
                            }
                        }

                        expr_node = s.expression();
                        state = State::LpStateExpr;
                        continue 'states;
                    }
                    State::LpStateCall => {
                        if matches!(s.get_token(), Token::Identifier(_)) {
                            scan_state = s.save_scan_state(); // 位于 identifier
                            let ident_node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                            s.scan(); // 跳过 identifier

                            if matches!(s.get_token(), Token::Arrow | Token::ColonEqual) {
                                let arg_sloc = s.get_prev_token_loc();
                                s.t_arrow(); // 检查 =>
                                let explicit_actual_parameter = s.expression();
                                let arg_node = s.new_node(
                                    AstNode::ParameterAssociation {
                                        selector_name: ident_node,
                                        explicit_actual_parameter,
                                    },
                                    arg_sloc,
                                );
                                args.push(arg_node);

                                if s.comma_present() {
                                    state = State::LpStateCall;
                                    continue 'states;
                                } else {
                                    s.t_right_paren(); // 检查 )
                                    name_node = s.new_node(
                                        AstNode::FunctionCall {
                                            name: name_node,
                                            parameter_associations: std::mem::take(&mut args),
                                        },
                                        s.get_sloc(name_node),
                                    );

                                    if s.get_token().is_token_class_namext() {
                                        state = State::ScanNameExtensionOk;
                                        continue 'states;
                                    } else {
                                        s.expr_form = ExprForm::Name;
                                        return Ok(name_node);
                                    }
                                }
                            } else {
                                s.remove_node(ident_node); // 移除错误解析的 ident_node
                                s.restore_scan_state(std::mem::take(&mut scan_state));
                            }
                        }

                        s.error_msg("positional parameter association not allowed after named one".to_string());

                        expr_node = s.expression();
                        if matches!(s.get_node(expr_node).unwrap(), AstNode::OpEq { .. }) {
                            s.error_msg("maybe \"=>\" was intended".to_string())
                        }

                        state = State::LpStateExpr;
                        continue 'states;
                    }
                }
            }
        })
    }

    /*
    --  Checks for case where apostrophe should probably be
    --  a semicolon, and if so, gives appropriate message,
    --  resets the scan pointer to the apostrophe, changes
    --  the current token to Tok_Semicolon, and returns True.
    --  Otherwise returns False.
    */
    // [x]
    fn apostrophe_should_be_semicolon(&mut self, scan_state: ScanState) -> bool {
        if self.token_is_at_start_of_line() {
            self.restore_scan_state(scan_state);
            self.error_msg("\"'\" should be \";\"".to_string());
            *self.get_token_mut() = Token::Semicolon;
            true
        } else {
            false
        }
    }

    /*
    --  This function parses a restricted form of Names which are either
    --  designators, or designators preceded by a sequence of prefixes
    --  that are direct names.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn function_name(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                let mut designator_node;
                let mut prefix_node = NodeId::EMPTY;
                let mut dot_sloc = NO_LOC;

                loop {
                    if !s.get_token().is_token_class_desig() {
                        s.scope_clean_up();
                        return s.identifier(IdCheck::None);
                    } else {
                        designator_node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                        s.scan(); // 跳过 designator
                        if !matches!(s.get_token(), Token::Dot) {
                            break;
                        }
                    }

                    if prefix_node.is_empty() {
                        prefix_node = designator_node;
                    } else {
                        prefix_node = s.new_node(
                            AstNode::SelectedComponent {
                                prefix: prefix_node,
                                selector_name: designator_node,
                            },
                            dot_sloc,
                        )
                    }

                    dot_sloc = s.get_token_loc();
                    s.scan(); // 跳过 .
                }

                if prefix_node.is_empty() {
                    return Ok(designator_node);
                } else {
                    return Ok(s.new_node(
                        AstNode::SelectedComponent {
                            prefix: prefix_node,
                            selector_name: designator_node,
                        },
                        dot_sloc,
                    ));
                }
            },
            |_, err| match err {
                ParseError::Resync => NodeId::ERROR,
                _ => unreachable!(),
            },
        )
    }

    /*
    --  This function parses a restricted form of Names which are either
    --  identifiers, or identifiers preceded by a sequence of prefixes
    --  that are direct names.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn qualified_simple_name(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                let mut prefix_node = NodeId::EMPTY;
                let mut designator_node: NodeId;
                let mut dot_sloc = NO_LOC;

                loop {
                    match s.get_token() {
                        Token::Identifier(_) => {
                            designator_node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                            s.scan(); // 跳过identifier
                            if !matches!(s.get_token(), Token::Dot) {
                                break;
                            }
                        }
                        token if !s.get_token().is_token_class_desig() => {
                            s.scope_clean_up();
                            return s.identifier(IdCheck::None);
                        }
                        _ => {
                            designator_node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                            s.scan(); // 跳过designator

                            if !matches!(s.get_token(), Token::Dot) {
                                s.error_msg("identifier expected".to_string());
                                s.scope_clean_up();
                                return Ok(NodeId::ERROR);
                            }
                        }
                    }

                    if prefix_node.is_empty() {
                        prefix_node = designator_node;
                    } else {
                        prefix_node = s.new_node(
                            AstNode::SelectedComponent {
                                prefix: prefix_node,
                                selector_name: designator_node,
                            },
                            dot_sloc,
                        )
                    }

                    dot_sloc = s.get_token_loc();
                    s.scan(); // 跳过 .
                }

                if prefix_node.is_empty() {
                    Ok(designator_node)
                } else {
                    Ok(s.new_node(
                        AstNode::SelectedComponent {
                            prefix: prefix_node,
                            selector_name: designator_node,
                        },
                        dot_sloc,
                    ))
                }
            },
            |_, err| match err {
                ParseError::Resync => NodeId::ERROR,
                _ => unreachable!(),
            },
        )
    }

    /*
    --  This procedure differs from P_Qualified_Simple_Name only in that it
    --  raises Error_Resync if any error is encountered. It only returns after
    --  scanning a valid qualified simple name.

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn qualified_simple_name_resync(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let mut prefix_node = NodeId::EMPTY;
            let mut designator_node: NodeId;
            let mut dot_sloc: usize = NO_LOC;

            loop {
                match s.get_token() {
                    Token::Identifier(name) => {
                        designator_node = s.new_node(AstNode::Identifier(name.clone()), s.get_token_loc());
                        s.scan(); // 跳过 identifier
                        if !matches!(s.get_token(), Token::Dot) {
                            break;
                        }
                    }
                    token if !token.is_token_class_desig() => {
                        s.scope_exec_throw(|s| {
                            let _junk = s.identifier(IdCheck::None)?;
                            s.scope_clean_up();
                            Ok(())
                        })?;
                        return Err(ParseError::Resync);
                    }
                    _ => {
                        designator_node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                        s.scan(); // 跳过 designator
                        if !matches!(s.get_token(), Token::Dot) {
                            s.error_msg("identifier expected".to_string());
                            return Err(ParseError::Resync);
                        }
                    }
                }

                if prefix_node.is_empty() {
                    prefix_node = designator_node;
                } else {
                    prefix_node = s.new_node(
                        AstNode::SelectedComponent {
                            prefix: prefix_node,
                            selector_name: designator_node,
                        },
                        dot_sloc,
                    );
                }

                dot_sloc = s.get_token_loc();
                s.scan(); // 跳过 .
            }

            if prefix_node.is_empty() {
                Ok(designator_node)
            } else {
                Ok(s.new_node(
                    AstNode::SelectedComponent {
                        prefix: prefix_node,
                        selector_name: designator_node,
                    },
                    dot_sloc,
                ))
            }
        })
    }

    /*
    ----------------------
    -- 4.1  Direct_Name --
    ----------------------

    --  Parsed by P_Name and other functions in section 4.1

    -----------------
    -- 4.1  Prefix --
    -----------------

    --  Parsed by P_Name (4.1)

    -------------------------------
    -- 4.1  Explicit Dereference --
    -------------------------------

    --  Parsed by P_Name (4.1)

    -------------------------------
    -- 4.1  Implicit_Dereference --
    -------------------------------

    --  Parsed by P_Name (4.1)

    ----------------------------
    -- 4.1  Indexed Component --
    ----------------------------

    --  Parsed by P_Name (4.1)

    ----------------
    -- 4.1  Slice --
    ----------------

    --  Parsed by P_Name (4.1)

    -----------------------------
    -- 4.1  Selected_Component --
    -----------------------------

    --  Parsed by P_Name (4.1)

    ------------------------
    -- 4.1  Selector Name --
    ------------------------

    --  Parsed by P_Name (4.1)

    ------------------------------
    -- 4.1  Attribute Reference --
    ------------------------------

    --  Parsed by P_Name (4.1)

    -------------------------------
    -- 4.1  Attribute Designator --
    -------------------------------

    --  Parsed by P_Name (4.1)

    --------------------------------------
    -- 4.1.4  Range Attribute Reference --
    --------------------------------------

    --  RANGE_ATTRIBUTE_REFERENCE ::= PREFIX ' RANGE_ATTRIBUTE_DESIGNATOR

    --  RANGE_ATTRIBUTE_DESIGNATOR ::= range [(static_EXPRESSION)]

    --  In the grammar, a RANGE attribute is simply a name, but its use is
    --  highly restricted, so in the parser, we do not regard it as a name.
    --  Instead, P_Name returns without scanning the 'RANGE part of the
    --  attribute, and the caller uses the following function to construct
    --  a range attribute in places where it is appropriate.

    --  Note that RANGE here is treated essentially as an identifier,
    --  rather than a reserved word.

    --  The caller has parsed the prefix, i.e. a name, and Token points to
    --  the apostrophe. The token after the apostrophe is known to be RANGE
    --  at this point. The prefix node becomes the prefix of the attribute.

    --  Error_Recovery: Cannot raise Error_Resync
    */
    // [x]
    pub fn range_attribute_reference(&mut self, prefix_node: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let sloc = s.get_token_loc();
            s.scan(); // 跳过 '
            s.scan(); // 跳过 RANGE

            let expression = if matches!(s.get_token(), Token::LeftParen) {
                s.scan(); // 跳过 (
                let expr = s.expression();
                s.t_right_paren(); // 检查 )
                expr
            } else {
                NodeId::EMPTY
            };

            s.new_node(
                AstNode::AttributeReference {
                    prefix: prefix_node,
                    attribute_name: AttributeKind::Range,
                    expression,
                },
                sloc,
            )
        })
    }

    /*
    ---------------------------------------
    -- 4.1.4  Range Attribute Designator --
    ---------------------------------------

    --  Parsed by P_Range_Attribute_Reference (4.4)

    --------------------
    -- 4.3  Aggregate --
    --------------------

    --  AGGREGATE ::= RECORD_AGGREGATE | EXTENSION_AGGREGATE | ARRAY_AGGREGATE

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3), except in the case where
    --  an aggregate is known to be required (code statement, extension
    --  aggregate), in which cases this routine performs the necessary check
    --  that we have an aggregate rather than a parenthesized expression

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn aggregate(&mut self) -> Result<NodeId, ParseError> {
        let aggr_node = self.aggregate_or_paren_expr()?;

        if !matches!(
            self.get_node(aggr_node).unwrap(),
            AstNode::Aggregate { .. } | AstNode::ExtensionAggregate { .. }
        ) {
            self.error_msg("aggregate may not have single positional component".to_string());
            Ok(NodeId::ERROR)
        } else {
            Ok(aggr_node)
        }
    }

    /*
    -------------------------------------------------
    -- 4.3  Aggregate or Parenthesized Expresssion --
    -------------------------------------------------

    --  This procedure parses out either an aggregate or a parenthesized
    --  expression (these two constructs are closely related, since a
    --  parenthesized expression looks like an aggregate with a single
    --  positional component).

    --  AGGREGATE ::=
    --    RECORD_AGGREGATE | EXTENSION_AGGREGATE | ARRAY_AGGREGATE

    --  RECORD_AGGREGATE ::= (RECORD_COMPONENT_ASSOCIATION_LIST)

    --  RECORD_COMPONENT_ASSOCIATION_LIST ::=
    --     RECORD_COMPONENT_ASSOCIATION {, RECORD_COMPONENT_ASSOCIATION}
    --   | null record

    --  RECORD_COMPONENT_ASSOCIATION ::=
    --    [COMPONENT_CHOICE_LIST =>] EXPRESSION

    --  COMPONENT_CHOICE_LIST ::=
    --    component_SELECTOR_NAME {| component_SELECTOR_NAME}
    --  | others

    --  EXTENSION_AGGREGATE ::=
    --    (ANCESTOR_PART with RECORD_COMPONENT_ASSOCIATION_LIST)

    --  ANCESTOR_PART ::= EXPRESSION | SUBTYPE_MARK

    --  ARRAY_AGGREGATE ::=
    --    POSITIONAL_ARRAY_AGGREGATE | NAMED_ARRAY_AGGREGATE

    --  POSITIONAL_ARRAY_AGGREGATE ::=
    --    (EXPRESSION, EXPRESSION {, EXPRESSION})
    --  | (EXPRESSION {, EXPRESSION}, others => EXPRESSION)

    --  NAMED_ARRAY_AGGREGATE ::=
    --    (ARRAY_COMPONENT_ASSOCIATION {, ARRAY_COMPONENT_ASSOCIATION})

    --  PRIMARY ::= (EXPRESSION);

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn aggregate_or_paren_expr(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let lparen_sloc = s.get_token_loc();
            s.t_left_paren(); // 检查 (

            let mut scan_state = ScanState::default();
            let mut expr_node = NodeId::EMPTY;
            let mut is_extension_aggregate = false;
            let mut ancestor_part = NodeId::EMPTY;
            if !matches!(s.get_token(), Token::Others) {
                scan_state = s.save_scan_state();

                // 特判 NULL RECORD
                if matches!(s.get_token(), Token::Null) {
                    s.scan(); // 跳过 NULL

                    if matches!(s.get_token(), Token::Record) {
                        s.scan(); // 跳过 RECORD
                        s.t_right_paren(); // 跳过 )

                        return Ok(s.new_node(
                            AstNode::Aggregate {
                                expressions: Vec::new(),
                                component_associations: Vec::new(),
                                null_record_present: true,
                            },
                            lparen_sloc,
                        ));
                    } else {
                        // 此时NULL被视为一个expr
                        s.restore_scan_state(std::mem::take(&mut scan_state));
                    }
                }

                expr_node = s.expression_or_range_attribute();

                // Extension Aggregate
                match s.get_token() {
                    Token::With => {
                        // 要求ANCESTOR_PART ::= EXPRESSION | SUBTYPE_MARK
                        if let AstNode::AttributeReference { attribute_name, .. } = s.get_node(expr_node).unwrap()
                            && matches!(attribute_name, AttributeKind::Range)
                        {
                            s.bad_range_attribute();
                            s.scope_clean_up(); // 清理上下文
                            return Ok(NodeId::ERROR);
                        }
                        s.scan(); // 跳过 WITH

                        is_extension_aggregate = true;
                        ancestor_part = std::mem::take(&mut expr_node);

                        // 特判 NULL RECORD
                        if matches!(s.get_token(), Token::Null) {
                            scan_state = s.save_scan_state();
                            s.scan(); // 跳过NULL

                            if matches!(s.get_token(), Token::Record) {
                                s.scan(); // 跳过RECORD
                                s.t_right_paren(); // 跳过 )
                                return Ok(s.new_node(
                                    AstNode::ExtensionAggregate {
                                        ancestor_part,
                                        expressions: Vec::new(),
                                        component_associations: Vec::new(),
                                        null_record_present: true,
                                    },
                                    lparen_sloc,
                                ));
                            } else {
                                // 此时NULL被视为一个expr
                                s.restore_scan_state(std::mem::take(&mut scan_state));
                            }
                        }

                        if !matches!(s.get_token(), Token::Others) {
                            scan_state = s.save_scan_state();
                            expr_node = s.expression();
                        }
                    }
                    token if matches!(token, Token::RightParen) || token.is_token_class_eterm() => {
                        // 此时归约项目：'(' Expression ')'
                        if let AstNode::AttributeReference { attribute_name, .. } = s.get_node(expr_node).unwrap()
                            && matches!(attribute_name, AttributeKind::Range)
                        {
                            s.bad_range_attribute();
                            s.scope_clean_up();
                            return Ok(NodeId::ERROR);
                        }

                        // NOTE：原代码有括号嵌套深度问题，我们不考虑 [par-ch4.adb:1246-1250]
                        if expr_node != NodeId::ERROR {
                            s.set_parent_count(expr_node, s.get_parent_count(expr_node) + 1);
                        }

                        s.t_right_paren(); // 检查 )
                        return Ok(expr_node);
                    }
                    _ => {}
                }
            }

            /*
                到这里我们只确定了LIST的一个节点
                EXPRESSION | component_SELECTOR_NAME | others | DISCRETE_RANGE

                提供一个不严谨的FIRST集
                1. RECORD_COMPONENT_ASSOCIATION_LIST: EXPRESSION | component_SELECTOR_NAME
                2. POSITIONAL_ARRAY_AGGREGATE: EXPRESSION
                3. NAMED_ARRAY_AGGREGATE: EXPRESSION | DISCRETE_RANGE | others
                4. DISCRETE_CHOICE: EXPRESSION | DISCRETE_RANGE | others
            */

            let mut expr_list: Vec<NodeId> = Vec::new();
            let mut assoc_list: Vec<NodeId> = Vec::new();

            loop {
                if expr_node.is_empty() {
                    assoc_list.push(s.record_or_array_component_association());
                } else if matches!(s.get_token(), Token::With) {
                    s.error_msg("WITH must be preceded by single expression in extension aggregate".to_string());
                    return Err(ParseError::Resync);
                } else if let AstNode::AttributeReference { attribute_name, .. } = s.get_node(expr_node).unwrap()
                    && matches!(attribute_name, AttributeKind::Range)
                    && !matches!(s.get_token(), Token::Arrow | Token::VerticalBar)
                {
                    s.bad_range_attribute();
                    s.scope_clean_up();
                    return Ok(NodeId::ERROR);
                } else if matches!(
                    s.get_token(),
                    Token::Comma | Token::RightParen | Token::Others | Token::Semicolon
                ) || s.get_token().is_token_class_lit_or_name()
                {
                    if !assoc_list.is_empty() {
                        s.error_msg("\"=>\" expected (positional association cannot follow named association)".to_string())
                    }

                    expr_list.push(expr_node);
                } else {
                    s.restore_scan_state(std::mem::take(&mut scan_state));

                    assoc_list.push(s.record_or_array_component_association());
                }

                if !s.comma_present() {
                    break;
                }

                if s.get_token().is_token_class_eterm() {
                    s.error_msg("expecting expression or component association".to_string());
                    break;
                }

                if matches!(s.get_token(), Token::Others) {
                    expr_node = NodeId::EMPTY;
                } else {
                    scan_state = s.save_scan_state();
                    expr_node = s.expression_or_range_attribute();
                }
            }

            s.t_right_paren(); // 检查 )

            if is_extension_aggregate {
                Ok(s.new_node(
                    AstNode::ExtensionAggregate {
                        ancestor_part,
                        expressions: expr_list,
                        component_associations: assoc_list,
                        null_record_present: false,
                    },
                    lparen_sloc,
                ))
            } else {
                Ok(s.new_node(
                    AstNode::Aggregate {
                        expressions: expr_list,
                        component_associations: assoc_list,
                        null_record_present: false,
                    },
                    lparen_sloc,
                ))
            }
        })
    }

    /*
    ------------------------------------------------
    -- 4.3  Record or Array Component Association --
    ------------------------------------------------

    --  RECORD_COMPONENT_ASSOCIATION ::=
    --    [COMPONENT_CHOICE_LIST =>] EXPRESSION

    --  COMPONENT_CHOICE_LIST =>
    --    component_SELECTOR_NAME {| component_SELECTOR_NAME}
    --  | others

    --  ARRAY_COMPONENT_ASSOCIATION ::=
    --    DISCRETE_CHOICE_LIST => EXPRESSION

    --  Note: this routine only handles the named cases, including others.
    --  Cases where the component choice list is not present have already
    --  been handled directly.

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn record_or_array_component_association(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let choices = s.discrete_choice_list();
            let assoc_loc = s.get_token_loc();
            s.tf_arrow(); // 检查 =>

            let expression = s.expression();

            s.new_node(AstNode::ComponentAssociation { choices, expression }, assoc_loc)
        })
    }

    /*
    -----------------------------
    -- 4.3.1  Record Aggregate --
    -----------------------------

    --  Case of enumeration aggregate is parsed by P_Aggregate (4.3)
    --  All other cases are parsed by P_Aggregate_Or_Paren_Expr (4.3)

    ----------------------------------------------
    -- 4.3.1  Record Component Association List --
    ----------------------------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    ----------------------------------
    -- 4.3.1  Component Choice List --
    ----------------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    --------------------------------
    -- 4.3.1  Extension Aggregate --
    --------------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    --------------------------
    -- 4.3.1  Ancestor Part --
    --------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    ----------------------------
    -- 4.3.1  Array Aggregate --
    ----------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    ---------------------------------------
    -- 4.3.1  Positional Array Aggregate --
    ---------------------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    ----------------------------------
    -- 4.3.1  Named Array Aggregate --
    ----------------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    ----------------------------------------
    -- 4.3.1  Array Component Association --
    ----------------------------------------

    --  Parsed by P_Aggregate_Or_Paren_Expr (4.3)

    ---------------------
    -- 4.4  Expression --
    ---------------------

    --  EXPRESSION ::=
    --    RELATION {and RELATION} | RELATION {and then RELATION}
    --  | RELATION {or RELATION}  | RELATION {or else RELATION}
    --  | RELATION {xor RELATION}

    --  On return, Expr_Form indicates the categorization of the expression
    --  EF_Range_Attr is not a possible value (if a range attribute is found,
    --  an error message is given, and Error is returned).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn expression(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let mut node = s.relation();

            if s.get_token().is_token_class_logop() {
                let mut prev_logical_op = AstNodeKind::Empty;

                loop {
                    let op_loc = s.get_token_loc();
                    let logical_op = s.logical_operator();

                    if !prev_logical_op.is_empty() && prev_logical_op != logical_op {
                        s.error_msg("mixed logical operators in expression".to_string());
                        prev_logical_op = AstNodeKind::Empty;
                    } else {
                        prev_logical_op = logical_op;
                    }

                    let rhs = s.relation();
                    node = s.new_node(AstNode::make_binary_op(logical_op, node, rhs), op_loc);
                    if !s.get_token().is_token_class_logop() {
                        break;
                    }
                }
            }

            if matches!(s.get_token(), Token::Apostrophe) {
                s.bad_range_attribute();
                s.scope_clean_up();
                NodeId::ERROR
            } else {
                node
            }
        })
    }

    /*
    --  This function is identical to the normal P_Expression, except that it
    --  checks that the expression scan did not stop on a right paren. It is
    --  called in all contexts where a right parenthesis cannot legitimately
    --  follow an expression.
    */
    // [x]
    pub fn expression_no_right_paren(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let (node, nodes_created) = s.scope_exec_without_commit(|s| s.expression());
            let expr = s.no_right_paren(node, nodes_created);
            expr
        })
    }

    /*
    ----------------------------------------
    -- 4.4  Expression_Or_Range_Attribute --
    ----------------------------------------

    --  EXPRESSION ::=
    --    RELATION {and RELATION} | RELATION {and then RELATION}
    --  | RELATION {or RELATION}  | RELATION {or else RELATION}
    --  | RELATION {xor RELATION}

    --  RANGE_ATTRIBUTE_REFERENCE ::= PREFIX ' RANGE_ATTRIBUTE_DESIGNATOR

    --  RANGE_ATTRIBUTE_DESIGNATOR ::= range [(static_EXPRESSION)]

    --  On return, Expr_Form indicates the categorization of the expression
    --  and EF_Range_Attr is one of the possibilities.

    --  Error recovery: cannot raise Error_Resync

    --  In the grammar, a RANGE attribute is simply a name, but its use is
    --  highly restricted, so in the parser, we do not regard it as a name.
    --  Instead, P_Name returns without scanning the 'RANGE part of the
    --  attribute, and P_Expression_Or_Range_Attribute handles the range
    --  attribute reference. In the normal case where a range attribute is
    --  not allowed, an error message is issued by P_Expression.
    */
    // [x]
    pub fn expression_or_range_attribute(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let mut node = s.relation();
            match s.get_token() {
                Token::Apostrophe => {
                    // relation 确保了此时 ' 后面只能是 RANGE
                    node = s.range_attribute_reference(node);
                    s.expr_form = ExprForm::RangeAttr;
                    return node;
                }
                token if token.is_token_class_logop() => {
                    let mut prev_logical_op = AstNodeKind::Empty;

                    loop {
                        let op_loc: usize = s.get_token_loc();
                        let logical_op = s.logical_operator();

                        if !matches!(prev_logical_op, AstNodeKind::Empty) && prev_logical_op != logical_op {
                            s.error_msg("mixed logical operators in expression".to_string());
                            prev_logical_op = AstNodeKind::Empty;
                        } else {
                            prev_logical_op = logical_op;
                        }

                        let rhs = s.relation();
                        node = s.new_node(AstNode::make_binary_op(logical_op, node, rhs), op_loc);
                        if !s.get_token().is_token_class_logop() {
                            break;
                        }
                    }

                    s.expr_form = ExprForm::NonSimple;
                }
                _ => {}
            }

            if matches!(s.get_token(), Token::Apostrophe) {
                s.bad_range_attribute();
                s.scope_clean_up();
                NodeId::ERROR
            } else {
                node
            }
        })
    }

    /*
    -------------------
    -- 4.4  Relation --
    -------------------

    --  RELATION ::=
    --    SIMPLE_EXPRESSION [RELATIONAL_OPERATOR SIMPLE_EXPRESSION]
    --  | SIMPLE_EXPRESSION [not] in RANGE
    --  | SIMPLE_EXPRESSION [not] in SUBTYPE_MARK

    --  On return, Expr_Form indicates the categorization of the expression

    --  Note: if Token = Tok_Apostrophe on return, then Expr_Form is set to
    --  EF_Simple_Name and the following token is RANGE (range attribute case).

    --  Error recovery: cannot raise Error_Resync. If an error occurs within an
    --  expression, then tokens are scanned until either a non-expression token,
    --  a right paren (not matched by a left paren) or a comma, is encountered.
    */
    // [x]
    pub fn relation(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                let mut node = s.simple_expression();

                if s.get_token().is_token_class_relop() {
                    let op_tok_loc = s.get_token_loc();
                    let rel_op = s.relational_operator();

                    let rhs = if matches!(s.get_prev_token(), Token::In) {
                        s.range_or_subtype_mark()?
                    } else {
                        s.simple_expression()
                    };

                    if s.get_token().is_token_class_relop() {
                        s.error_msg("unexpected relational operator".to_string());
                        return Err(ParseError::Resync);
                    }

                    node = s.new_node(AstNode::make_binary_op(rel_op, node, rhs), op_tok_loc);
                    s.expr_form = ExprForm::NonSimple;
                }
                Ok(node)
            },
            |s, err| match err {
                ParseError::Resync => {
                    s.resync_expression();
                    s.expr_form = ExprForm::Simple;
                    NodeId::ERROR
                }
                _ => unreachable!(),
            },
        )
    }

    /*
    ----------------------------
    -- 4.4  Simple Expression --
    ----------------------------

    --  SIMPLE_EXPRESSION ::=
    --    [UNARY_ADDING_OPERATOR] TERM {BINARY_ADDING_OPERATOR TERM}

    --  On return, Expr_Form indicates the categorization of the expression

    --  Note: if Token = Tok_Apostrophe on return, then Expr_Form is set to
    --  EF_Simple_Name and the following token is RANGE (range attribute case).

    --  Error recovery: cannot raise Error_Resync. If an error occurs within an
    --  expression, then tokens are scanned until either a non-expression token,
    --  a right paren (not matched by a left paren) or a comma, is encountered.

    --  Note: P_Simple_Expression is called only internally by higher level
    --  expression routines. In cases in the grammar where a simple expression
    --  is required, the approach is to scan an expression, and then post an
    --  appropriate error message if the expression obtained is not simple. This
    --  gives better error recovery and treatment.
    */
    // [x]
    pub fn simple_expression(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                // 处理简单情况以减少term调用过深的开销（即term->factor->primary->..)
                let mut node;
                if s.get_token().is_token_class_name() {
                    let nodes_created;
                    (node, nodes_created) = s.scope_exec_throw_without_commit(|s| s.name())?;

                    if matches!(s.get_token(), Token::Apostrophe) {
                        let scan_state = s.save_scan_state();
                        s.scan(); // 跳过 '

                        if matches!(s.get_token(), Token::LeftParen) {
                            node = s.qualified_expression_preparsed(node, nodes_created)?;
                            s.expr_form = ExprForm::Simple;
                        } else {
                            // 此时是 range_attribute ，不符合 term 的产生式规则
                            s.scope_commit_nodes(nodes_created);
                            s.restore_scan_state(scan_state);
                            s.expr_form = ExprForm::SimpleName;
                            return Ok(node);
                        }
                    } else {
                        s.scope_commit_nodes(nodes_created);
                    }

                    // 简单情况下相当于识别出了一个primary，所以需要手动识别出term
                    if !s.get_token().is_token_class_sterm() {
                        // 识别出 factor
                        if matches!(s.get_token(), Token::DoubleAsterisk) {
                            let tok_loc = s.get_token_loc();
                            s.scan(); // 跳过 **
                            let right_opnd = s.primary()?;
                            node = s.new_node(
                                AstNode::OpExpon {
                                    left_opnd: node,
                                    right_opnd,
                                },
                                tok_loc,
                            );
                        }

                        // 识别出 term
                        while s.get_token().is_token_class_mulop() {
                            let tok_loc = s.get_token_loc();
                            let mul_op = s.multiplying_operator();
                            s.scan(); // 跳过mulop
                            let rhs = s.factor()?;
                            node = s.new_node(AstNode::make_binary_op(mul_op, node, rhs), tok_loc);
                        }

                        // 识别出simple_expression
                        while s.get_token().is_token_class_binary_addop() {
                            let tok_loc = s.get_token_loc();
                            let binary_addop = s.binary_adding_operator();
                            s.scan(); // 跳过binary_addop
                            let rhs = s.term()?;
                            node = s.new_node(AstNode::make_binary_op(binary_addop, node, rhs), tok_loc);
                        }

                        s.expr_form = ExprForm::Simple;
                    }
                } else {
                    // 识别出 [unary_adding_operator] term
                    if s.get_token().is_token_class_unary_addop() {
                        let tok_loc = s.get_token_loc();
                        let unary_addop = s.unary_adding_operator();
                        s.scan(); // 跳过unary_addop
                        let rhs = s.term()?;
                        node = s.new_node(AstNode::make_unary_op(unary_addop, rhs), tok_loc);
                    } else {
                        node = s.term()?;
                    }

                    while s.get_token().is_token_class_binary_addop() {
                        let tok_loc = s.get_token_loc();
                        let binary_addop = s.binary_adding_operator();
                        s.scan(); // 跳过 binary_addop
                        let rhs = s.term()?;
                        node = s.new_node(AstNode::make_binary_op(binary_addop, node, rhs), tok_loc);
                    }

                    s.expr_form = ExprForm::Simple;
                }

                if matches!(s.get_token(), Token::Dot) {
                    s.error_msg("prefix for selection is not a name".to_string());
                    return Err(ParseError::Resync);
                }

                if !s.token_is_at_start_of_line() && !s.get_token().is_token_class_sterm() {
                    s.error_msg("binary operator expected".to_string());
                    return Err(ParseError::Resync);
                }

                Ok(node)
            },
            |s, err| match err {
                ParseError::Resync => {
                    s.resync_expression();
                    s.expr_form = ExprForm::Simple;
                    NodeId::ERROR
                }
                _ => unreachable!(),
            },
        )
    }

    /*
    -----------------------------------------------
    -- 4.4  Simple Expression or Range Attribute --
    -----------------------------------------------

    --  SIMPLE_EXPRESSION ::=
    --    [UNARY_ADDING_OPERATOR] TERM {BINARY_ADDING_OPERATOR TERM}

    --  RANGE_ATTRIBUTE_REFERENCE ::= PREFIX ' RANGE_ATTRIBUTE_DESIGNATOR

    --  RANGE_ATTRIBUTE_DESIGNATOR ::= range [(static_EXPRESSION)]

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn simple_expression_or_range_attribute(&mut self) -> NodeId {
        let sexpr = self.simple_expression();

        if matches!(self.get_token(), Token::Apostrophe) {
            self.expr_form = ExprForm::RangeAttr;
            self.range_attribute_reference(sexpr)
        } else {
            sexpr
        }
    }

    /*
    ---------------
    -- 4.4  Term --
    ---------------

    --  TERM ::= FACTOR {MULTIPLYING_OPERATOR FACTOR}

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn term(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let mut node = s.factor()?;

            while s.get_token().is_token_class_mulop() {
                let tok_loc = s.get_token_loc();
                let mul_op = s.multiplying_operator();
                s.scan(); // 跳过mulop
                let rhs = s.factor()?;
                node = s.new_node(AstNode::make_binary_op(mul_op, node, rhs), tok_loc);
            }

            Ok(node)
        })
    }

    /*
    -----------------
    -- 4.4  Factor --
    -----------------

    --  FACTOR ::= PRIMARY [** PRIMARY] | abs PRIMARY | not PRIMARY

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn factor(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            match s.get_token() {
                Token::Abs => {
                    let op_loc = s.get_token_loc();
                    s.scan(); // 跳过 ABS
                    let right_opnd = s.primary()?;
                    Ok(s.new_node(AstNode::OpAbs { right_opnd }, op_loc))
                }
                Token::Not => {
                    let op_loc = s.get_token_loc();
                    s.scan(); // 跳过 NOT
                    let right_opnd = s.primary()?;
                    Ok(s.new_node(AstNode::OpNot { right_opnd }, op_loc))
                }
                _ => {
                    let node = s.primary()?;
                    if matches!(s.get_token(), Token::DoubleAsterisk) {
                        let op_loc = s.get_token_loc();
                        s.scan(); // 跳过 **
                        let right_opnd = s.primary()?;
                        Ok(s.new_node(
                            AstNode::OpExpon {
                                left_opnd: node,
                                right_opnd,
                            },
                            op_loc,
                        ))
                    } else {
                        Ok(node)
                    }
                }
            }
        })
    }

    /*
    ------------------
    -- 4.4  Primary --
    ------------------

    --  PRIMARY ::=
    --    NUMERIC_LITERAL  | null
    --  | STRING_LITERAL   | AGGREGATE
    --  | NAME             | QUALIFIED_EXPRESSION
    --  | ALLOCATOR        | (EXPRESSION)

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn primary(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            loop {
                match s.get_token() {
                    Token::CharLiteral(_) | Token::OperatorSymbol(_) | Token::Identifier(_) => {
                        let (node, nodes_created) = s.scope_exec_throw_without_commit(|s| s.name())?;

                        if !matches!(s.get_token(), Token::Apostrophe) {
                            s.scope_commit_nodes(nodes_created);
                            return Ok(node);
                        } else {
                            let scan_state = s.save_scan_state();
                            s.scan(); // 跳过 '

                            if matches!(s.get_token(), Token::Range) {
                                s.restore_scan_state(scan_state);
                                s.bad_range_attribute();
                                s.remove_nodes_from_table(nodes_created);
                                s.scope_clean_up();
                                return Ok(NodeId::ERROR);
                            } else {
                                return s.qualified_expression_preparsed(node, nodes_created);
                            }
                        }
                    }
                    Token::IntegerLiteral(_) | Token::RealLiteral(_) | Token::StringLiteral(_) => {
                        let node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                        s.scan(); // 跳过 number
                        return Ok(node);
                    }
                    Token::LeftParen => return s.aggregate_or_paren_expr(),
                    Token::New => return s.allocator(),
                    Token::Null => {
                        s.scan(); // 跳过 NULL
                        return Ok(s.new_node(AstNode::Null, s.get_prev_token_loc()));
                    }
                    Token::Pragma => s.pragmas_misplaced(),
                    _ => {
                        if s.is_reserved_identifier(IdCheck::None) {
                            return s.identifier(IdCheck::None);
                        } else if matches!(s.get_prev_token(), Token::Comma) {
                            s.error_msg("extra \",\" ignored".to_string());
                            return Err(ParseError::Resync);
                        } else {
                            s.error_msg(format!("tokens:{} {}", s.get_prev_token(), s.get_token()));
                            s.error_msg("missing operand".to_string());
                            return Err(ParseError::Resync);
                        }
                    }
                }
            }
        })
    }

    /*
    ---------------------------
    -- 4.5  Logical Operator --
    ---------------------------

    --  LOGICAL_OPERATOR  ::=  and | or | xor

    --  Note: AND THEN and OR ELSE are also treated as logical operators
    --  by the parser (even though they are not operators semantically)

    --  The value returned is the appropriate Node_Kind code for the operator
    --  On return, Token points to the token following the scanned operator.

    --  The caller has checked that the first token is a legitimate logical
    --  operator token (i.e. is either XOR, AND, OR).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn logical_operator(&mut self) -> AstNodeKind {
        match self.get_token() {
            Token::And => {
                self.scan(); // 跳过 AND
                if matches!(self.get_token(), Token::Then) {
                    self.scan(); // 跳过 THEN
                    AstNodeKind::AndThen
                } else {
                    AstNodeKind::OpAnd
                }
            }
            Token::Or => {
                self.scan(); // 跳过 OR
                if matches!(self.get_token(), Token::Else) {
                    self.scan(); // 跳过 ELSE
                    AstNodeKind::OrElse
                } else {
                    AstNodeKind::OpOr
                }
            }
            Token::Xor => {
                self.scan(); // 跳过 XOR
                AstNodeKind::OpXor
            }
            _ => unreachable!("不可解析非logop"),
        }
    }

    /*
    ------------------------------
    -- 4.5  Relational Operator --
    ------------------------------

    --  RELATIONAL_OPERATOR ::= = | /= | < | <= | > | >=

    --  The value returned is the appropriate Node_Kind code for the operator.
    --  On return, Token points to the operator token, NOT past it.

    --  The caller has checked that the first token is a legitimate relational
    --  operator token (i.e. is one of the operator tokens listed above).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn relational_operator(&mut self) -> AstNodeKind {
        let op_kind = match self.get_token() {
            Token::Less => AstNodeKind::OpLt,
            Token::Equal => AstNodeKind::OpEq,
            Token::Greater => AstNodeKind::OpGt,
            Token::NotEqual => AstNodeKind::OpNe,
            Token::GreaterEqual => AstNodeKind::OpGe,
            Token::LessEqual => AstNodeKind::OpLe,
            Token::In => AstNodeKind::In,
            Token::Not => {
                self.scan(); // 跳过 NOT
                self.t_in(); // 检查 IN
                return AstNodeKind::NotIn;
            }
            Token::Box => {
                self.error_msg("\"<>\" should be \"/=\"".to_string());
                AstNodeKind::OpNe
            }
            _ => unreachable!("不可解析非relop"),
        };
        self.scan(); // 跳过 relop

        op_kind
    }

    /*
    ---------------------------------
    -- 4.5  Binary Adding Operator --
    ---------------------------------

    --  BINARY_ADDING_OPERATOR ::= + | - | &

    --  The value returned is the appropriate Node_Kind code for the operator.
    --  On return, Token points to the operator token (NOT past it).

    --  The caller has checked that the first token is a legitimate adding
    --  operator token (i.e. is one of the operator tokens listed above).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn binary_adding_operator(&mut self) -> AstNodeKind {
        match self.get_token() {
            Token::Ampersand => AstNodeKind::OpConcat,
            Token::Minus => AstNodeKind::OpSubtract,
            Token::Plus => AstNodeKind::OpAdd,
            _ => unreachable!("不可解析非binary_addop"),
        }
    }

    /*
    --------------------------------
    -- 4.5  Unary Adding Operator --
    --------------------------------

    --  UNARY_ADDING_OPERATOR ::= + | -

    --  The value returned is the appropriate Node_Kind code for the operator.
    --  On return, Token points to the operator token (NOT past it).

    --  The caller has checked that the first token is a legitimate adding
    --  operator token (i.e. is one of the operator tokens listed above).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn unary_adding_operator(&mut self) -> AstNodeKind {
        match self.get_token() {
            Token::Minus => AstNodeKind::OpMinus,
            Token::Plus => AstNodeKind::OpPlus,
            _ => unreachable!("不可解析非unary_addop"),
        }
    }

    /*
    -------------------------------
    -- 4.5  Multiplying Operator --
    -------------------------------

    --  MULTIPLYING_OPERATOR ::= * | / | mod | rem

    --  The value returned is the appropriate Node_Kind code for the operator.
    --  On return, Token points to the operator token (NOT past it).

    --  The caller has checked that the first token is a legitimate multiplying
    --  operator token (i.e. is one of the operator tokens listed above).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn multiplying_operator(&mut self) -> AstNodeKind {
        match self.get_token() {
            Token::Asterisk => AstNodeKind::OpMultiply,
            Token::Mod => AstNodeKind::OpMod,
            Token::Rem => AstNodeKind::OpRem,
            Token::Slash => AstNodeKind::OpDivide,
            _ => unreachable!("不可解析非mul_op"),
        }
    }

    /*
    --------------------------------------
    -- 4.5  Highest Precedence Operator --
    --------------------------------------

    --  Parsed by P_Factor (4.4)

    --  Note: this rule is not in fact used by the grammar at any point!

    --------------------------
    -- 4.6  Type Conversion --
    --------------------------

    --  Parsed by P_Primary as a Name (4.1)

    -------------------------------
    -- 4.7  Qualified Expression --
    -------------------------------

    --  QUALIFIED_EXPRESSION ::=
    --    SUBTYPE_MARK ' (EXPRESSION) | SUBTYPE_MARK ' AGGREGATE

    --  The caller has scanned the name which is the Subtype_Mark parameter
    --  and scanned past the single quote following the subtype mark. The
    --  caller has not checked that this name is in fact appropriate for
    --  a subtype mark name (i.e. it is a selected component or identifier).

    --  Error_Recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn qualified_expression_preparsed(
        &mut self,
        subtype_mark: NodeId,
        nodes_created: Vec<NodeId>,
    ) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let qual_sloc = s.get_prev_token_loc();
            let subtype_mark = s.check_subtype_mark(subtype_mark, nodes_created);
            let expression = s.aggregate_or_paren_expr()?;
            Ok(s.new_node(
                AstNode::QualifiedExpression {
                    subtype_mark,
                    expression,
                },
                qual_sloc,
            ))
        })
    }

    /*
    --------------------
    -- 4.8  Allocator --
    --------------------

    --  ALLOCATOR ::=
    --    new SUBTYPE_INDICATION | new QUALIFIED_EXPRESSION

    --  The caller has checked that the initial token is NEW

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn allocator(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let allocator_sloc = s.get_token_loc();
            s.t_new(); // 跳过 NEW

            let (type_node, nodes_created) = s.scope_exec_throw_without_commit(|s| s.subtype_mark_resync())?;

            let expression = if matches!(s.get_token(), Token::Apostrophe) {
                s.scan(); // 跳过 '
                s.qualified_expression_preparsed(type_node, nodes_created)?
            } else {
                s.subtype_indication_preparsed(type_node, nodes_created)?
            };
            Ok(s.new_node(AstNode::Allocator { expression }, allocator_sloc))
        })
    }
}
