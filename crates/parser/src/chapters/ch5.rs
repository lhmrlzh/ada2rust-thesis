use lexer::token::{Token, TokenKind};

use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::{ExprForm, Parser};
use crate::scope::{SSEndType, Scope};
use crate::utils::IdCheck;

#[derive(Clone, Copy)]
pub struct SSRec {
    pub eftm: bool, // ELSIF can terminate sequence
    pub eltm: bool, // ELSE can terminate sequence
    pub extm: bool, // EXCEPTION can terminate sequence
    pub ortm: bool, // OR can terminate sequence
    pub sreq: bool, // at least one statement required
    pub tatm: bool, // THEN ABORT can terminate sequence
    pub whtm: bool, // WHEN can terminate sequence
    pub unco: bool, // Unconditional terminate after one statement
}

impl SSRec {
    pub const NONE: Self = Self::make(0b00000000);
    pub const EFTM_ELTM_SREQ: Self = Self::make(0b00010011);
    pub const ELTM_ORTM_TATM: Self = Self::make(0b00101010);
    pub const EXTM_SREQ: Self = Self::make(0b00010100);
    pub const ORTM_SREQ: Self = Self::make(0b00011000);
    pub const SREQ: Self = Self::make(0b00010000);
    pub const SREQ_WHTM: Self = Self::make(0b01010000);
    pub const WHTM: Self = Self::make(0b01000000);
    pub const UNCO: Self = Self::make(0b10000000);

    #[inline]
    const fn make(flags: u8) -> Self {
        SSRec {
            eftm: (flags & 0b1) != 0,
            eltm: (flags & 0b10) != 0,
            extm: (flags & 0b100) != 0,
            ortm: (flags & 0b1000) != 0,
            sreq: (flags & 0b10000) != 0,
            tatm: (flags & 0b100000) != 0,
            whtm: (flags & 0b1000000) != 0,
            unco: (flags & 0b10000000) != 0,
        }
    }
}

impl Parser {
    /*
    ---------------------------------
    -- 5.1  Sequence of Statements --
    ---------------------------------

    --  SEQUENCE_OF_STATEMENTS ::= STATEMENT {STATEMENT}

    --  STATEMENT ::=
    --    {LABEL} SIMPLE_STATEMENT | {LABEL} COMPOUND_STATEMENT

    --  SIMPLE_STATEMENT ::=      NULL_STATEMENT
    --  | ASSIGNMENT_STATEMENT  | EXIT_STATEMENT
    --  | GOTO_STATEMENT        | PROCEDURE_CALL_STATEMENT
    --  | RETURN_STATEMENT      | ENTRY_CALL_STATEMENT
    --  | REQUEUE_STATEMENT     | DELAY_STATEMENT
    --  | ABORT_STATEMENT       | RAISE_STATEMENT
    --  | CODE_STATEMENT

    --  COMPOUND_STATEMENT ::=
    --    IF_STATEMENT         | CASE_STATEMENT
    --  | LOOP_STATEMENT       | BLOCK_STATEMENT
    --  | ACCEPT_STATEMENT     | SELECT_STATEMENT

    --  This procedure scans a sequence of statements. The caller sets SS_Flags
    --  to indicate acceptable termination conditions for the sequence:

    --    SS_Flags.Eftm Terminate on ELSIF
    --    SS_Flags.Eltm Terminate on ELSE
    --    SS_Flags.Extm Terminate on EXCEPTION
    --    SS_Flags.Ortm Terminate on OR
    --    SS_Flags.Tatm Terminate on THEN ABORT (Token = ABORT on return)
    --    SS_Flags.Whtm Terminate on WHEN
    --    SS_Flags.Unco Unconditional terminate after scanning one statement

    --  In addition, the scan is always terminated by encountering END or the
    --  end of file (EOF) condition. If one of the six above terminators is
    --  encountered with the corresponding SS_Flags flag not set, then the
    --  action taken is as follows:

    --    If the keyword occurs to the left of the expected column of the end
    --    for the current sequence (as recorded in the current end context),
    --    then it is assumed to belong to an outer context, and is considered
    --    to terminate the sequence of statements.

    --    If the keyword occurs to the right of, or in the expected column of
    --    the end for the current sequence, then an error message is output,
    --    the keyword together with its associated context is skipped, and
    --    the statement scan continues until another terminator is found.

    --  Note that the first action means that control can return to the caller
    --  with Token set to a terminator other than one of those specified by the
    --  SS parameter. The caller should treat such a case as equivalent to END.

    --  In addition, the flag SS_Flags.Sreq is set to True to indicate that at
    --  least one real statement (other than a pragma) is required in the
    --  statement sequence. During the processing of the sequence, this
    --  flag is manipulated to indicate the current status of the requirement
    --  for a statement. For example, it is turned off by the occurrence of a
    --  statement, and back on by a label (which requires a following statement)

    --  Error recovery: cannot raise Error_Resync. If an error occurs during
    --  parsing a statement, then the scan pointer is advanced past the next
    --  semicolon and the parse continues.
    */
    // [x]
    pub fn sequence_of_statements(&mut self, ss_flags: SSRec) -> Vec<NodeId> {
        self.scope_exec(|s| {
            let mut statement_list = Vec::new();
            let mut statement_required = ss_flags.sreq;
            let mut declaration_found = false;

            loop {
                while matches!(s.get_token(), Token::Semicolon) {
                    s.error_msg("unexpected semicolon ignored".to_string());
                    s.scan(); // 跳过 ;
                }

                if s.is_reserved_identifier(IdCheck::None) {
                    let scan_state = s.save_scan_state(); // 跳过当前 token
                    s.scan(); // 跳过当前 token
                    match (s.get_prev_token(), s.get_token()) {
                        (Token::Return | Token::Null | Token::Raise | Token::End | Token::Exit, Token::Semicolon)
                        | (_, Token::Colon | Token::ColonEqual | Token::Dot)
                        | (
                            Token::Case
                            | Token::Delay
                            | Token::If
                            | Token::Elsif
                            | Token::Return
                            | Token::When
                            | Token::While
                            | Token::Separate,
                            Token::LeftParen,
                        ) => {
                            s.restore_scan_state(scan_state);
                            s.scan_reserved_identifier();
                        }
                        _ => {
                            s.restore_scan_state(scan_state);
                        }
                    }
                }

                let mut break_flag = false;
                statement_required = s.scope_exec_with_handler(
                    |s| {
                        match s.get_token() {
                            Token::End | Token::Eof => {
                                s.test_statement_required(statement_required);
                                break_flag = true;
                            }
                            Token::Elsif => {
                                if ss_flags.eftm || s.get_start_column() < s.scope_stack.top().unwrap().ecol {
                                    s.test_statement_required(statement_required);
                                    break_flag = true;
                                } else {
                                    s.error_msg("ELSIF not allowed here".to_string());
                                    s.scan(); // 跳过 ELSIF
                                    s.scope_exec(|s| {
                                        let _junk = s.expression_no_right_paren();
                                        s.scope_clean_up();
                                    });
                                    s.then_scan(); // 跳过 THEN
                                    statement_required = false;
                                }
                            }
                            Token::Else => {
                                if ss_flags.eltm || s.get_start_column() < s.scope_stack.top().unwrap().ecol {
                                    s.test_statement_required(statement_required);
                                    break_flag = true;
                                } else {
                                    s.error_msg("ELSE not allowed here".to_string());
                                    s.scan(); // 跳过 ELSE
                                    statement_required = false;
                                }
                            }
                            Token::Exception => {
                                s.test_statement_required(statement_required);
                                if !ss_flags.extm && s.get_start_column() >= s.scope_stack.top().unwrap().ecol {
                                    s.error_msg("exception handler not permitted here".to_string());
                                    s.scan(); // 跳过 EXCEPTION
                                    s.scope_exec(|s| {
                                        let _junk = s.exception_handlers();
                                        s.scope_clean_up();
                                    });
                                }
                                break_flag = true;
                            }
                            Token::Or => {
                                if ss_flags.ortm || s.get_start_column() < s.scope_stack.top().unwrap().ecol {
                                    s.test_statement_required(statement_required);
                                    break_flag = true;
                                } else {
                                    s.error_msg("OR not allowed here".to_string());
                                    s.scan(); // 跳过 OR
                                    statement_required = false;
                                }
                            }
                            Token::Then => {
                                let scan_state = s.save_scan_state();
                                s.scan(); // 跳过 THEN

                                if ss_flags.tatm && matches!(s.get_token(), Token::Abort) {
                                    break_flag = true;
                                } else {
                                    s.restore_scan_state(scan_state);
                                    statement_list.push(s.if_statement()?);
                                    statement_required = false;
                                }
                            }
                            Token::When | Token::Others => {
                                if ss_flags.whtm || s.get_start_column() < s.scope_stack.top().unwrap().ecol {
                                    s.test_statement_required(statement_required);
                                    break_flag = true;
                                } else {
                                    s.error_msg("WHEN not allowed here".to_string());
                                    s.scan(); // 跳过 WHEN 或者 OTHERS
                                    s.scope_exec(|s| {
                                        let _junk = s.discrete_choice_list();
                                        s.scope_clean_up();
                                    });
                                    s.tf_arrow(); // 检查 ARROW
                                    statement_required = false;
                                }
                            }
                            Token::Identifier(name) => {
                                let block_label = name.clone();
                                let id_node = s.new_node(AstNode::Identifier(name.clone()), s.get_token_loc());
                                let mut scan_state_label = s.save_scan_state(); // 位于 identifier
                                s.scan(); // 跳过 identifier
                                match s.get_token() {
                                    Token::ColonEqual => {
                                        s.scan(); // 跳过 :=
                                        statement_list.push(s.assignment_statement(id_node));
                                        statement_required = false;
                                    }
                                    Token::Semicolon => {
                                        statement_list.push(s.statement_name(id_node));
                                        s.scan(); // 跳过 ;
                                        statement_required = false;
                                    }
                                    token
                                        if matches!(token, Token::Identifier(_))
                                            && block_label.eq_ignore_ascii_case("go")
                                            && token.get_name().eq_ignore_ascii_case("to") =>
                                    {
                                        s.error_msg("goto is one word".to_string());
                                        s.remove_node(id_node);
                                        statement_list.push(s.goto_statement()?);
                                        statement_required = false;
                                    }
                                    Token::Equal => {
                                        s.t_colon_equal(); // 检查 :=
                                        statement_list.push(s.assignment_statement(id_node));
                                        statement_required = false;
                                    }
                                    token
                                        if matches!(token, Token::Colon)
                                            || (token.is_token_class_labeled_stmt()
                                                && !s.token_is_at_start_of_line()) =>
                                    {
                                        s.t_colon(); // 检查 :
                                        while matches!(s.get_token(), Token::Identifier(_)) {
                                            let scan_state = s.save_scan_state(); // 位于 identifier
                                            s.scan(); // 跳过 identifier
                                            if matches!(s.get_token(), Token::Colon) {
                                                s.error_msg("only one label allowed on block or loop".to_string());
                                                s.scan(); // 跳过 :
                                                scan_state_label = scan_state;
                                            } else {
                                                s.restore_scan_state(scan_state);
                                                break;
                                            }
                                        }

                                        match s.get_token() {
                                            Token::Loop => statement_list.push(s.loop_statement(id_node)),
                                            Token::While => statement_list.push(s.while_statement(id_node)),
                                            Token::Declare => statement_list.push(s.declare_statement(id_node)),
                                            Token::Begin => statement_list.push(s.begin_statement(id_node)),
                                            Token::For => statement_list.push(s.for_statement(id_node)),
                                            token if !token.is_token_class_eterm() => {
                                                s.restore_scan_state(scan_state_label);
                                                s.remove_node(id_node);
                                                s.junk_declaration(&mut declaration_found, &mut statement_list);
                                            }
                                            _ => {
                                                s.remove_node(id_node);
                                                s.error_msg("loop or block statement must follow label".to_string())
                                            }
                                        }
                                        statement_required = false;
                                    }
                                    token if token.is_token_class_namext() => {
                                        // 保存 Identifier 节点上已认领的前置注释，
                                        // remove_node 之后重新注入 pending_leading_comments
                                        let saved_comments: Vec<String> = s
                                            .node_table
                                            .get_metadata(id_node)
                                            .map(|m| m.leading_comments.clone())
                                            .unwrap_or_default();
                                        s.remove_node(id_node);
                                        s.pending_leading_comments = saved_comments;
                                        s.restore_scan_state(scan_state_label); // 回到 identifier
                                        let _ = s.scope_exec_throw(|s| {
                                            let (name_node, nodes_created) =
                                                s.scope_exec_throw_without_commit(|s| s.name())?;

                                            while matches!(s.get_token(), Token::RightParen) {
                                                s.error_msg("extra right paren".to_string());
                                                s.scan(); // 跳过 )
                                            }

                                            statement_required = false;
                                            match s.get_token() {
                                                Token::ColonEqual => {
                                                    s.scan(); // 跳过 :=
                                                    s.scope_commit_nodes(nodes_created);
                                                    statement_list.push(s.assignment_statement(name_node));
                                                }
                                                Token::Equal => {
                                                    s.t_colon_equal(); // 检查 :=
                                                    s.scope_commit_nodes(nodes_created);
                                                    statement_list.push(s.assignment_statement(name_node));
                                                }
                                                Token::Apostrophe => {
                                                    statement_list.push(s.code_statement(name_node, nodes_created)?)
                                                }
                                                Token::Semicolon => {
                                                    s.scan(); // 跳过 ;
                                                    s.scope_commit_nodes(nodes_created);
                                                    statement_list.push(s.statement_name(name_node));
                                                }
                                                token
                                                    if matches!(token, Token::Slash)
                                                        && matches!(
                                                            s.get_node(name_node).unwrap(),
                                                            AstNode::Identifier(_) | AstNode::SelectedComponent { .. }
                                                        ) =>
                                                {
                                                    s.error_msg("\"/\" should be \".\"".to_string());
                                                    s.remove_nodes_from_table(nodes_created);
                                                    return Err(ParseError::Resync);
                                                }
                                                _ => {
                                                    // 此时缺少 ; ，直接抛弃节点
                                                    s.tf_semicolon(); // 检查 ;
                                                    s.remove_nodes_from_table(nodes_created);
                                                    s.scope_clean_up();
                                                }
                                            }
                                            Ok(())
                                        })?;
                                    }
                                    _ => {
                                        s.remove_node(id_node);
                                        s.restore_scan_state(scan_state_label);
                                        if [
                                            TokenKind::Abort,
                                            TokenKind::Accept,
                                            TokenKind::Case,
                                            TokenKind::Declare,
                                            TokenKind::Delay,
                                            TokenKind::Elsif,
                                            TokenKind::Else,
                                            TokenKind::End,
                                            TokenKind::Exception,
                                            TokenKind::Exit,
                                            TokenKind::For,
                                            TokenKind::Goto,
                                            TokenKind::If,
                                            TokenKind::Loop,
                                            TokenKind::Or,
                                            TokenKind::Pragma,
                                            TokenKind::Raise,
                                            TokenKind::Requeue,
                                            TokenKind::Return,
                                            TokenKind::Select,
                                            TokenKind::When,
                                            TokenKind::While,
                                        ]
                                        .into_iter()
                                        .all(|t| !s.bad_spelling_of(t))
                                        {
                                            s.scan(); // 跳过 identifier
                                            if s.token_is_at_start_of_line() {
                                                statement_list.push(s.statement_name(id_node));
                                                s.t_semicolon(); // 检查 ;
                                                statement_required = false;
                                            } else {
                                                s.t_colon_equal(); // 检查 :=
                                                return Err(ParseError::Resync);
                                            }
                                        }
                                    }
                                }
                            }
                            Token::OperatorSymbol(_) => {
                                let name_node = s.name()?;

                                if matches!(s.get_token(), Token::Apostrophe) {
                                    s.error_msg("apostrophe illegal here".to_string());
                                    return Err(ParseError::Resync);
                                }

                                if s.expr_form == ExprForm::Name && matches!(s.get_token(), Token::ColonEqual) {
                                    s.scan(); // 跳过 :=
                                    statement_list.push(s.assignment_statement(name_node));
                                } else {
                                    statement_list.push(s.statement_name(name_node));
                                }

                                s.tf_semicolon(); // 检查 ;
                                statement_required = false;
                            }
                            Token::LessLess => {
                                statement_list.push(s.label()?);
                                statement_required = true;
                            }
                            Token::Pragma => statement_list.push(s.pragma()),
                            Token::Abort => {
                                statement_list.push(s.abort_statement()?);
                                statement_required = false;
                            }
                            Token::Accept => {
                                statement_list.push(s.accept_statement());
                                statement_required = false;
                            }
                            Token::Begin => {
                                statement_list.push(s.begin_statement(NodeId::EMPTY));
                                statement_required = false;
                            }
                            Token::Case => {
                                statement_list.push(s.case_statement());
                                statement_required = false;
                            }
                            Token::Declare => {
                                statement_list.push(s.declare_statement(NodeId::EMPTY));
                                statement_required = false;
                            }
                            Token::Delay => {
                                statement_list.push(s.delay_statement());
                                statement_required = false;
                            }
                            Token::Exit => {
                                statement_list.push(s.exit_statement());
                                statement_required = false;
                            }
                            Token::For => {
                                statement_list.push(s.for_statement(NodeId::EMPTY));
                                statement_required = false;
                            }
                            Token::Goto => {
                                statement_list.push(s.goto_statement()?);
                                statement_required = false;
                            }
                            Token::If => {
                                statement_list.push(s.if_statement()?);
                                statement_required = false;
                            }
                            Token::Loop => {
                                statement_list.push(s.loop_statement(NodeId::EMPTY));
                                statement_required = false;
                            }
                            Token::Null => {
                                statement_list.push(s.null_statement());
                                statement_required = false;
                            }
                            Token::Raise => {
                                statement_list.push(s.raise_statement()?);
                                statement_required = false;
                            }
                            Token::Requeue => {
                                statement_list.push(s.requeue_statement()?);
                                statement_required = false;
                            }
                            Token::Return => {
                                statement_list.push(s.return_statement());
                                statement_required = false;
                            }
                            Token::Select => {
                                statement_list.push(s.select_statement());
                                statement_required = false;
                            }
                            Token::While => {
                                statement_list.push(s.while_statement(NodeId::EMPTY));
                                statement_required = false;
                            }
                            _ => {
                                if s.get_token().is_token_class_declk() {
                                    s.junk_declaration(&mut declaration_found, &mut statement_list);
                                } else {
                                    s.error_msg("statement expected".to_string());
                                    return Err(ParseError::Resync);
                                }
                            }
                        }
                        Ok(statement_required)
                    },
                    |s, err| match err {
                        ParseError::Resync => {
                            s.resync_past_semicolon_or_to_loop_or_then();
                            false
                        }
                        _ => unreachable!(),
                    },
                );

                if break_flag || ss_flags.unco {
                    break;
                }
            }

            statement_list
        })
    }


    /*
    --  Flag error if Statement_Required flag set
    */
    // [x]
    #[inline]
    fn test_statement_required(&mut self, statement_required: bool) {
        if statement_required {
            self.error_msg("statement expected".to_string())
        }
    }

    /*
    --  Procedure called to handle error of declaration encountered in
    --  statement sequence.
    */
    // [x]
    fn junk_declaration(&mut self, declaration_found: &mut bool, stmt_list: &mut Vec<NodeId>) {
        if !(*declaration_found) {
            self.error_msg("declarations must come before BEGIN".to_string());
            *declaration_found = true
        }
        self.skip_declaration(stmt_list);
    }

    /*
    --------------------
    -- 5.1  Statement --
    --------------------

    --  Parsed by P_Sequence_Of_Statements (5.1), except for the case
    --  of a statement of the form of a name, which is handled here. The
    --  argument passed in is the tree for the name which has been scanned
    --  The returned value is the corresponding statement form.

    --  This routine is also used by Par.Prag for processing the procedure
    --  call that appears as the second argument of a pragma Assert.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn statement_name(&mut self, name: NodeId) -> NodeId {
        self.scope_exec(|s| {
            match s.get_node_mut(name).unwrap() {
                AstNode::IndexedComponent { prefix, expressions } => {
                    *s.get_node_mut(name).unwrap() = AstNode::ProcedureCallStatement {
                        name: *prefix,
                        parameter_associations: std::mem::take(expressions),
                    };
                    return name;
                }
                AstNode::FunctionCall {
                    name: fname,
                    parameter_associations: params_list,
                } => {
                    *s.get_node_mut(name).unwrap() = AstNode::ProcedureCallStatement {
                        name: *fname,
                        parameter_associations: std::mem::take(params_list),
                    };
                    return name;
                }
                AstNode::AttributeReference { attribute_name, .. } => {
                    if attribute_name.is_procedure_attribute() {
                        return name;
                    }
                }
                _ => {}
            }

            s.new_node(
                AstNode::ProcedureCallStatement {
                    name,
                    parameter_associations: Vec::new(),
                },
                s.get_sloc(name),
            )
        })
    }

    /*
    ---------------------------
    -- 5.1  Simple Statement --
    ---------------------------

    --  Parsed by P_Sequence_Of_Statements (5.1)

    -----------------------------
    -- 5.1  Compound Statement --
    -----------------------------

    --  Parsed by P_Sequence_Of_Statements (5.1)

    -------------------------
    -- 5.1  Null Statement --
    -------------------------

    --  NULL_STATEMENT ::= null;

    --  The caller has already checked that the current token is null

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn null_statement(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let null_stmt_sloc = s.get_token_loc();
            s.scan(); // 跳过 NULL
            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::Null, null_stmt_sloc)
        })
    }

    /*
    ----------------
    -- 5.1  Label --
    ----------------

    --  LABEL ::= <<label_STATEMENT_IDENTIFIER>>

    --  STATEMENT_INDENTIFIER ::= DIRECT_NAME

    --  The IDENTIFIER of a STATEMENT_IDENTIFIER shall be an identifier
    --  (not an OPERATOR_SYMBOL)

    --  The caller has already checked that the current token is <<

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn label(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let label_sloc = s.get_token_loc();
            s.scan(); // 跳过 <<
            let identifier = s.identifier(IdCheck::GreaterGreater)?;
            s.t_greater_greater();
            Ok(s.new_node(AstNode::Label { identifier }, label_sloc))
        })
    }

    /*
    -------------------------------
    -- 5.1  Statement Identifier --
    -------------------------------

    --  Statement label is parsed by P_Label (5.1)

    --  Loop label is parsed by P_Loop_Statement (5.5), P_For_Statement (5.5)
    --   or P_While_Statement (5.5)

    --  Block label is parsed by P_Begin_Statement (5.6) or
    --   P_Declare_Statement (5.6)

    -------------------------------
    -- 5.2  Assignment Statement --
    -------------------------------

    --  ASSIGNMENT_STATEMENT ::=
    --    variable_NAME := EXPRESSION;

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn assignment_statement(&mut self, lhs: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let assign_sloc = s.get_prev_token_loc();
            let expression = s.expression_no_right_paren();
            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::AssignmentStatement { name: lhs, expression }, assign_sloc)
        })
    }

    /*
    -----------------------
    -- 5.3  If Statement --
    -----------------------

    --  IF_STATEMENT ::=
    --    if CONDITION then
    --      SEQUENCE_OF_STATEMENTS
    --    {elsif CONDITION then
    --      SEQUENCE_OF_STATEMENTS}
    --    [else
    --      SEQUENCE_OF_STATEMENTS]
    --    end if;

    --  The caller has checked that the initial token is IF (or in the error
    --  case of a mysterious THEN, the initial token may simply be THEN, in
    --  which case, no condition (or IF) was scanned).

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    // [x]
    pub fn if_statement(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let if_node = s.new_node(
                AstNode::IfStatement {
                    condition: NodeId::EMPTY,
                    then_statements: Vec::new(),
                    elsif_parts: Vec::new(),
                    else_statements: Vec::new(),
                },
                s.get_token_loc(),
            );

            s.scope_stack.push(Scope {
                etyp: SSEndType::If,
                ecol: s.get_start_column(),
                sloc: s.get_token_loc(),
                labl: NodeId::ERROR,
                node: if_node,
                ..Default::default()
            });

            let condition = if matches!(s.get_token(), Token::If) {
                s.scan(); // 跳过 IF
                let cond = s.condition();

                if matches!(s.get_token(), Token::Arrow) {
                    s.error_msg("THEN expected".to_string());
                    s.scan(); // 跳过 =>
                    s.scope_stack.pop(); // 清理域栈顶
                    return Err(ParseError::Resync);
                }

                cond
            } else {
                s.error_msg("no IF for this THEN".to_string());
                NodeId::ERROR
            };

            s.then_scan();

            let then_statements = s.sequence_of_statements(SSRec::EFTM_ELTM_SREQ);

            let mut elsif_parts = Vec::new();
            let mut else_statements = Vec::new();

            loop {
                match s.get_token() {
                    Token::Elsif => {
                        if !else_statements.is_empty() {
                            s.error_msg("ELSIF cannot appear after ELSE".to_string());
                        }
                        s.scan(); // 跳过 ELSIF
                        elsif_parts.push(s.elsif_part());
                    }
                    Token::Else => {
                        s.scan(); // 跳过 ELSE
                        if s.else_should_be_elsif() {
                            s.error_msg("ELSE should be ELSIF".to_string());
                            elsif_parts.push(s.elsif_part());
                        } else {
                            if !else_statements.is_empty() {
                                s.error_msg("Only one ELSE part allowed".to_string());
                                else_statements.extend(s.sequence_of_statements(SSRec::EFTM_ELTM_SREQ));
                            } else {
                                else_statements = s.sequence_of_statements(SSRec::EFTM_ELTM_SREQ);
                            }
                        }
                    }
                    _ => break,
                }
            }

            s.end_statements(NodeId::EMPTY);
            if let AstNode::IfStatement {
                condition: condition1,
                then_statements: then_statements1,
                elsif_parts: elsif_parts1,
                else_statements: else_statements1,
            } = s.get_node_mut(if_node).unwrap()
            {
                *condition1 = condition;
                *then_statements1 = then_statements;
                *elsif_parts1 = elsif_parts;
                *else_statements1 = else_statements;
            } else {
                unreachable!("该node未被修改过，必然是IfStatement");
            }
            Ok(if_node)
        })
    }

    /*
    --  An internal procedure used to scan out a single ELSIF part. On entry
    --  the ELSIF (or an ELSE which has been determined should be ELSIF) is
    --  scanned out and is in Prev_Token.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    fn elsif_part(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let elsif_sloc = s.get_prev_token_loc();
            let condition = s.condition();
            s.then_scan(); // 跳过 THEN
            let then_statements = s.sequence_of_statements(SSRec::EFTM_ELTM_SREQ);
            s.new_node(
                AstNode::ElsifPart {
                    condition,
                    then_statements,
                },
                elsif_sloc,
            )
        })
    }

    /*
    --  An internal routine used to do a special error recovery check when
    --  an ELSE is encountered. It determines if the ELSE should be treated
    --  as an ELSIF. A positive decision (TRUE returned, is made if the ELSE
    --  is followed by a sequence of tokens, starting on the same line as
    --  the ELSE, which are not expression terminators, followed by a THEN.
    --  On entry, the ELSE has been scanned out.
    */
    // [x]
    fn else_should_be_elsif(&mut self) -> bool {
        if self.token_is_at_start_of_line() {
            false
        } else {
            let scan_state = self.save_scan_state();
            loop {
                if self.get_token().is_token_class_eterm() {
                    self.restore_scan_state(scan_state);
                    return false;
                } else {
                    // 一直跳过表达式组成部分，直到找到一个 THEN 或者一个 eterm
                    self.scan(); // 跳过非 eterm 的 token
                    if matches!(self.get_token(), Token::Then) {
                        self.restore_scan_state(scan_state);
                        return true;
                    }
                }
            }
        }
    }

    /*
    --------------------
    -- 5.3  Condition --
    --------------------

    --  CONDITION ::= boolean_EXPRESSION
    */
    // [x]
    pub fn condition(&mut self) -> NodeId {
        let cond = self.expression_no_right_paren();
        while matches!(self.get_token(), Token::ColonEqual) {
            self.error_msg("\":=\" should be \"=\"".to_string());
            self.scan(); // 跳过 :=
            self.scope_exec(|s| {
                let _junk = s.expression_no_right_paren();
                s.scope_clean_up();
            });
        }
        cond
    }

    /*
    -------------------------
    -- 5.4  Case Statement --
    -------------------------

    --  CASE_STATEMENT ::=
    --    case EXPRESSION is
    --      CASE_STATEMENT_ALTERNATIVE
    --      {CASE_STATEMENT_ALTERNATIVE}
    --    end case;

    --  The caller has checked that the first token is CASE

    --  Can raise Error_Resync
    */
    // [x]
    // [x]
    pub fn case_statement(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let case_stmt_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                etyp: SSEndType::Case,
                ecol: s.get_start_column(),
                sloc: case_stmt_sloc,
                labl: NodeId::ERROR,
                ..Default::default()
            });

            s.scan(); // 跳过 CASE
            let expression = s.expression_no_right_paren();
            s.tf_is(); // 检查 IS

            let case_node = s.new_node(
                AstNode::CaseStatement {
                    expression,
                    // 以下为 default
                    alternatives: Vec::new(),
                },
                case_stmt_sloc,
            );
            s.scope_stack.top_mut().unwrap().node = case_node;

            let mut alternatives_list = s.pragmas_opt();
            let first_when_loc = s.get_token_loc();

            loop {
                match s.get_token() {
                    Token::When | Token::Others => alternatives_list.push(s.case_statement_alternative()),
                    Token::End => {
                        if s.check_end_without_ctx() {
                            break;
                        }
                    }
                    _ => {
                        if !s.token_is_at_start_of_line() || s.get_start_column() > s.scope_stack.top().unwrap().ecol {
                            s.error_msg("WHEN (case statement alternative) expected".to_string());
                            let error_loc = s.get_scan_loc();
                            s.scope_exec(|s| {
                                let _junk = s.sequence_of_statements(SSRec::WHTM);
                                s.scope_clean_up();
                            });
                            if s.get_scan_loc() == error_loc && s.check_end_without_ctx() {
                                break;
                            }
                        } else if s.check_end_without_ctx() {
                            break;
                        }
                    }
                }
            }

            if alternatives_list
                .iter()
                .any(|alt| !alt.is_empty() && !matches!(s.get_node(*alt).unwrap(), AstNode::Pragma { .. }))
            {
                if let AstNode::CaseStatement { alternatives, .. } = s.get_node_mut(case_node).unwrap() {
                    *alternatives = alternatives_list;
                } else {
                    unreachable!("case_node未被修改过，初始化为CaseStatement");
                }
                case_node
            } else {
                s.error_msg("WHEN expected, must have at least one alternative in case".to_string());
                s.scope_clean_up(); // 清理所有节点
                NodeId::ERROR
            }
        })
    }

    /*
    -------------------------------------
    -- 5.4  Case Statement Alternative --
    -------------------------------------

    --  CASE_STATEMENT_ALTERNATIVE ::=
    --    when DISCRETE_CHOICE_LIST =>
    --      SEQUENCE_OF_STATEMENTS

    --  The caller has checked that the initial token is WHEN or OTHERS
    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn case_statement_alternative(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let case_stmt_alt_sloc = s.get_token_loc();
            s.t_when(); // 检查 WHEN
            let discrete_choices = s.discrete_choice_list();
            s.tf_arrow(); // 检查 ARROW
            let statements = s.sequence_of_statements(SSRec::SREQ_WHTM);
            s.new_node(
                AstNode::CaseStatementAlternative {
                    discrete_choices,
                    statements,
                },
                case_stmt_alt_sloc,
            )
        })
    }

    /*
    -------------------------
    -- 5.5  Loop Statement --
    -------------------------

    --  LOOP_STATEMENT ::=
    --    [LOOP_STATEMENT_IDENTIFIER:]
    --      [ITERATION_SCHEME] loop
    --        SEQUENCE_OF_STATEMENTS
    --      end loop [loop_IDENTIFIER];

    --  ITERATION_SCHEME ::=
    --    while CONDITION
    --  | for LOOP_PARAMETER_SPECIFICATION

    --  The parsing of loop statements is handled by one of three functions
    --  P_Loop_Statement, P_For_Statement or P_While_Statement depending
    --  on the initial keyword in the construct (excluding the identifier)

    --  P_Loop_Statement

    --  This function parses the case where no iteration scheme is present

    --  The caller has checked that the initial token is LOOP. The parameter
    --  is the node identifiers for the loop label if any (or is set to Empty
    --  if there is no loop label).

    --  Error recovery : cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn loop_statement(&mut self, loop_name: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let loop_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                labl: loop_name,
                ecol: s.get_start_column(),
                sloc: loop_sloc,
                etyp: SSEndType::Loop,
                ..Default::default()
            });

            s.tf_loop(); // 检查 LOOP

            let (identifier, has_created_identifier) = if loop_name.is_empty() {
                let created_name = s.new_node(AstNode::Identifier(Self::generate_loop_block_name('L')), loop_sloc);
                s.set_comes_from_source(created_name, false);
                s.scope_stack.top_mut().unwrap().labl = created_name;
                (created_name, true)
            } else {
                (loop_name, false)
            };

            let statements = s.sequence_of_statements(SSRec::SREQ);
            let loop_node = s.new_node(
                AstNode::LoopStatement {
                    identifier,
                    iteration_scheme: NodeId::EMPTY,
                    statements,
                    has_created_identifier,
                },
                loop_sloc,
            );

            s.end_statements(loop_node);
            loop_node
        })
    }

    /*
    --  P_For_Statement

    --  This function parses a loop statement with a FOR iteration scheme

    --  The caller has checked that the initial token is FOR. The parameter
    --  is the node identifier for the block label if any (or is set to Empty
    --  if there is no block label).

    --  Note: the caller fills in the Identifier field if a label was present

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    // [x]
    pub fn for_statement(&mut self, loop_name: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let for_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                etyp: SSEndType::Loop,
                ecol: s.get_start_column(),
                sloc: for_sloc,
                labl: loop_name,
                ..Default::default()
            });

            let loop_for_flag = matches!(s.get_prev_token(), Token::Loop);
            s.scan(); // 跳过 FOR
            let iteration_scheme_sloc = s.get_token_loc();
            let loop_parameter_specification = s.loop_parameter_specification();
            let iteration_scheme = s.new_node(
                AstNode::IterationScheme {
                    condition: NodeId::EMPTY,
                    loop_parameter_specification,
                },
                iteration_scheme_sloc,
            );

            if loop_for_flag && matches!(s.get_token(), Token::Semicolon) {
                s.error_msg("LOOP belongs here, not before FOR".to_string());
                s.scope_stack.pop(); // 清理域栈顶
                s.scope_clean_up(); // 清理所有节点
                NodeId::ERROR
            } else {
                let loop_sloc = s.get_token_loc();
                s.tf_loop(); // 检查 LOOP

                let (identifier, has_created_identifier) = if loop_name.is_empty() {
                    let created_name = s.new_node(AstNode::Identifier(Self::generate_loop_block_name('L')), loop_sloc);
                    s.set_comes_from_source(created_name, false);
                    s.scope_stack.top_mut().unwrap().labl = created_name;
                    (created_name, true)
                } else {
                    (loop_name, false)
                };

                let statements = s.sequence_of_statements(SSRec::SREQ);

                let loop_node = s.new_node(
                    AstNode::LoopStatement {
                        identifier,
                        iteration_scheme,
                        statements,
                        has_created_identifier,
                    },
                    loop_sloc,
                );

                s.end_statements(loop_node);
                loop_node
            }
        })
    }

    /*
    --  P_While_Statement

    --  This procedure scans a loop statement with a WHILE iteration scheme

    --  The caller has checked that the initial token is WHILE. The parameter
    --  is the node identifier for the block label if any (or is set to Empty
    --  if there is no block label).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn while_statement(&mut self, loop_name: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let while_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                labl: loop_name,
                ecol: s.get_start_column(),
                sloc: while_sloc,
                etyp: SSEndType::Loop,
                ..Default::default()
            });

            let loop_while_flag = matches!(s.get_prev_token(), Token::Loop);
            s.scan(); // 跳过 WHILE
            let condition = s.condition();
            let iteration_scheme = s.new_node(
                AstNode::IterationScheme {
                    condition,
                    loop_parameter_specification: NodeId::EMPTY,
                },
                while_sloc,
            );

            if loop_while_flag && matches!(s.get_token(), Token::Semicolon) {
                s.error_msg("LOOP belongs here, not before WHILE".to_string());
                s.scope_stack.pop(); // 清理域栈顶
                s.scope_clean_up(); // 清理所有节点
                NodeId::ERROR
            } else {
                let loop_sloc = s.get_token_loc();
                s.tf_loop(); // 检查 LOOP

                let (identifier, has_created_identifier) = if loop_name.is_empty() {
                    let created_name = s.new_node(AstNode::Identifier(Self::generate_loop_block_name('L')), loop_sloc);
                    s.set_comes_from_source(created_name, false);
                    s.scope_stack.top_mut().unwrap().labl = created_name;
                    (created_name, true)
                } else {
                    (loop_name, false)
                };

                let statements = s.sequence_of_statements(SSRec::SREQ);

                let loop_node = s.new_node(
                    AstNode::LoopStatement {
                        identifier,
                        iteration_scheme,
                        statements,
                        has_created_identifier,
                    },
                    loop_sloc,
                );

                s.end_statements(loop_node);
                loop_node
            }
        })
    }

    /*
    ---------------------------------------
    -- 5.5  Loop Parameter Specification --
    ---------------------------------------

    --  LOOP_PARAMETER_SPECIFICATION ::=
    --    DEFINING_IDENTIFIER in [reverse] DISCRETE_SUBTYPE_DEFINITION

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn loop_parameter_specification(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                let loop_param_spec_sloc = s.get_token_loc();
                let scan_state = s.save_scan_state();

                let id_node = s.defining_identifier(IdCheck::In)?;

                match s.get_token() {
                    Token::LeftParen => {
                        s.error_msg("subscripted loop parameter not allowed".to_string());
                        s.restore_scan_state(scan_state);
                        s.scope_exec_throw(|s| {
                            let _junk = s.name()?;
                            s.scope_clean_up();
                            Ok(())
                        })?;
                    }
                    Token::Dot => {
                        s.error_msg("selected loop parameter not allowed".to_string());
                        s.restore_scan_state(scan_state);
                        s.scope_exec_throw(|s| {
                            let _junk = s.name()?;
                            s.scope_clean_up();
                            Ok(())
                        })?;
                    }
                    _ => {}
                }

                s.t_in(); // 检查 IN

                let reverse_present = matches!(s.get_token(), Token::Reverse) && {
                    s.scan(); // 跳过 REVERSE
                    true
                };

                let discrete_subtype_definition = s.discrete_subtype_definition();

                Ok(s.new_node(
                    AstNode::LoopParameterSpecification {
                        defining_identifier: id_node,
                        discrete_subtype_definition,
                        reverse_present,
                    },
                    loop_param_spec_sloc,
                ))
            },
            |_, err| match err {
                ParseError::Resync => NodeId::ERROR,
                _ => unreachable!(),
            },
        )
    }

    /*
    --------------------------
    -- 5.6  Block Statement --
    --------------------------

    --  BLOCK_STATEMENT ::=
    --    [block_STATEMENT_IDENTIFIER:]
    --      [declare
    --        DECLARATIVE_PART]
    --      begin
    --        HANDLED_SEQUENCE_OF_STATEMENTS
    --      end [block_IDENTIFIER];

    --  The parsing of block statements is handled by one of the two functions
    --  P_Declare_Statement or P_Begin_Statement depending on whether or not
    --  a declare section is present

    --  P_Declare_Statement

    --  This function parses a block statement with DECLARE present

    --  The caller has checked that the initial token is DECLARE.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn declare_statement(&mut self, block_name: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let block_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                etyp: SSEndType::Name,
                lreq: !block_name.is_empty(),
                ecol: s.get_start_column(),
                labl: block_name,
                sloc: block_sloc,
                ..Default::default()
            });

            s.scan(); // 跳过 DECLARE
            let (identifier, has_created_identifier) = if block_name.is_empty() {
                let created_name = s.new_node(AstNode::Identifier(Self::generate_loop_block_name('B')), block_sloc);
                s.set_comes_from_source(created_name, false);
                s.scope_stack.top_mut().unwrap().labl = created_name;
                (created_name, true)
            } else {
                (block_name, false)
            };

            // NOTE: 此处忽略了 Append_Elmt (Block_Node, Label_List);
            let block_node = s.new_node(
                AstNode::BlockStatement {
                    identifier,
                    has_created_identifier,
                    // 以下为 default
                    declarations: Vec::new(),
                    handled_statement_sequence: NodeId::EMPTY,
                    bad_is_detected: false,
                },
                block_sloc,
            );
            let (decls, handled_stmt_seq, bad_is) = s.decls_begin_end(block_node);
            if let AstNode::BlockStatement {
                declarations,
                handled_statement_sequence,
                bad_is_detected,
                ..
            } = s.get_node_mut(block_node).unwrap()
            {
                *declarations = decls;
                *handled_statement_sequence = handled_stmt_seq;
                *bad_is_detected = bad_is;
            } else {
                unreachable!()
            }
            block_node
        })
    }

    /*
    --  P_Begin_Statement

    --  This function parses a block statement with no DECLARE present

    --  The caller has checked that the initial token is BEGIN

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn begin_statement(&mut self, block_name: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let block_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                etyp: SSEndType::Name,
                lreq: !block_name.is_empty(),
                ecol: s.get_start_column(),
                labl: block_name,
                sloc: block_sloc,
                ..Default::default()
            });

            let (identifier, has_created_identifier) = if block_name.is_empty() {
                let created_name = s.new_node(AstNode::Identifier(Self::generate_loop_block_name('B')), block_sloc);
                s.set_comes_from_source(created_name, false);
                s.scope_stack.top_mut().unwrap().labl = created_name;
                (created_name, true)
            } else {
                (block_name, false)
            };

            s.scope_stack.top_mut().unwrap().ecol = s.get_start_column();
            s.scope_stack.top_mut().unwrap().sloc = s.get_token_loc();

            s.scan(); // 跳过 BEGIN
            let handled_statement_sequence = s.handled_sequence_of_statements();
            s.end_statements(handled_statement_sequence);

            s.new_node(
                AstNode::BlockStatement {
                    identifier,
                    handled_statement_sequence,
                    declarations: Vec::new(),
                    has_created_identifier,
                    bad_is_detected: false,
                },
                block_sloc,
            )
        })
    }

    /*
    -------------------------
    -- 5.7  Exit Statement --
    -------------------------

    --  EXIT_STATEMENT ::=
    --    exit [loop_NAME] [when CONDITION];

    --  The caller has checked that the initial token is EXIT

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn exit_statement(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let exit_sloc = s.get_token_loc();
            s.scan(); // 跳过 EXIT

            let name = if matches!(s.get_token(), Token::Identifier(_)) {
                s.qualified_simple_name()
            } else {
                NodeId::EMPTY
            };

            let condition = if matches!(s.get_token(), Token::When) && !s.missing_semicolon_on_exit() {
                s.scan(); // 跳过 WHEN
                s.condition()
            } else if matches!(s.get_token(), Token::If) {
                s.t_when(); // 检查 WHEN
                s.scan(); // 跳过 IF，前面的 t_when 没有跳过该 token
                s.expression_no_right_paren()
            } else {
                NodeId::EMPTY
            };

            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::ExitStatement { name, condition }, exit_sloc)
        })
    }

    /*
    --  This function deals with the following specialized situation
    --
    --    when 'x' =>
    --       exit [identifier]
    --    when 'y' =>
    --
    --  This looks like a messed up EXIT WHEN, when in fact the problem
    --  is a missing semicolon. It is called with Token pointing to the
    --  WHEN token, and returns True if a semicolon is missing before
    --  the WHEN as in the above example.

    -------------------------------
    -- Missing_Semicolon_On_Exit --
    -------------------------------
    */
    // [x]
    fn missing_semicolon_on_exit(&mut self) -> bool {
        if !self.token_is_at_start_of_line() {
            false
        } else if self.scope_stack.top().is_none() {
            false
        } else if self.scope_stack.top().unwrap().etyp != SSEndType::Case {
            false
        } else {
            let scan_state = self.save_scan_state();
            self.scan(); // 跳过 WHEN
            self.scan(); // 跳过 WHEN 后的 token

            if matches!(self.get_token(), Token::Arrow) {
                self.restore_scan_state(scan_state);
                true
            } else {
                self.restore_scan_state(scan_state);
                false
            }
        }
    }

    /*
    -------------------------
    -- 5.8  Goto Statement --
    -------------------------

    --  GOTO_STATEMENT ::= goto label_NAME;

    --  The caller has checked that the initial token is GOTO  (or TO in the
    --  error case where GO and TO were incorrectly separated).

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn goto_statement(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let goto_sloc = s.get_token_loc();
            s.scan(); // 跳过 GOTO 或者 TO
            let name = s.qualified_simple_name_resync()?;
            let _ = s.no_constraint()?;
            s.tf_semicolon(); // 检查 ;
            Ok(s.new_node(AstNode::GotoStatement { name }, goto_sloc))
        })
    }

    /*
    ---------------------------
    -- Parse_Decls_Begin_End --
    ---------------------------

    --  This function parses the construct:

    --      DECLARATIVE_PART
    --    begin
    --      HANDLED_SEQUENCE_OF_STATEMENTS
    --    end [NAME];

    --  The caller has built the scope stack entry, and created the node to
    --  whose Declarations and Handled_Statement_Sequence fields are to be
    --  set. On return these fields are filled in (except in the case of a
    --  task body, where the handled statement sequence is optional, and may
    --  thus be Empty), and the scan is positioned past the End sequence.

    --  If the BEGIN is missing, then the parent node is used to help construct
    --  an appropriate missing BEGIN message. Possibilities for the parent are:

    --    N_Block_Statement     declare block
    --    N_Entry_Body          entry body
    --    N_Package_Body        package body (begin part optional)
    --    N_Subprogram_Body     procedure or function body
    --    N_Task_Body           task body

    --  Note: in the case of a block statement, there is definitely a DECLARE
    --  present (because a Begin statement without a DECLARE is handled by the
    --  P_Begin_Statement procedure, which does not call Parse_Decls_Begin_End.

    --  Error recovery: cannot raise Error_Resync
    --  返回值结构：(declarative_part, handled_sequence_of_statements, bad_is_detected)
    */
    // [x]
    pub fn decls_begin_end(&mut self, parent: NodeId) -> (Vec<NodeId>, NodeId, bool) {
        self.scope_exec(|s| {
            let mut decls = s.declarative_part();
            let body_decl = *decls.last().unwrap_or(&NodeId::EMPTY);

            let mut handled_stmt_seq = NodeId::EMPTY;
            if !body_decl.is_empty()
                && let AstNode::SubprogramBody {
                    specification,
                    declarations,
                    handled_statement_sequence,
                    bad_is_detected,
                } = s.get_node_mut(body_decl).unwrap()
                && *bad_is_detected
            {
                // 此时出现了错误的 IS, 需要修正语法树
                decls.extend(std::mem::take(declarations)); // 1. 将伪定义扩充到当前块中
                handled_stmt_seq = std::mem::take(handled_statement_sequence); // 2. 将处理程序取出
                *s.get_node_mut(body_decl).unwrap() = AstNode::SubprogramDeclaration {
                    // 3. 重构当前节点为 subprogram_declaration
                    specification: std::mem::take(specification),
                };
            } else {
                if matches!(s.get_token(), Token::Begin) {
                    s.scope_stack.top_mut().unwrap().ecol = s.get_start_column();
                    s.scope_stack.top_mut().unwrap().sloc = s.get_token_loc();
                    s.scan(); // 跳过 BEGIN
                    handled_stmt_seq = s.handled_sequence_of_statements();
                } else {
                    match s.get_node(parent).unwrap_or_default() {
                        node if matches!(node, AstNode::SubprogramBody { .. })
                            && matches!(s.get_token(), Token::End)
                            && s.scope_stack.top().unwrap().etyp == SSEndType::SuspiciousIs =>
                        {
                            s.scope_stack.top_mut().unwrap().etyp = SSEndType::BadIs;
                        }
                        // package 不强制 begin .. end
                        node if matches!(node, AstNode::PackageBody { .. })
                            && (matches!(s.get_token(), Token::End | Token::Eof)
                                || s.get_token().is_token_class_declk()) =>
                        {
                            handled_stmt_seq = s.get_null_hss();
                        }
                        parent_node => {
                            let msg = match parent_node {
                                AstNode::BlockStatement { .. } => "missing BEGIN for DECLARE",
                                AstNode::EntryBody { .. } => "missing BEGIN for ENTRY",
                                AstNode::SubprogramBody { specification, .. } => {
                                    match s.get_node(*specification).unwrap_or_default() {
                                        AstNode::FunctionSpecification { .. } => "missing BEGIN for function",
                                        AstNode::ProcedureSpecification { .. } => "missing BEGIN for procedure",
                                        _ => unreachable!(),
                                    }
                                }
                                AstNode::PackageBody { .. } => "missing BEGIN for package body",
                                AstNode::TaskBody { .. } => "missing BEGIN for task body",
                                _ => unreachable!(),
                            };
                            s.error_msg(format!("{}", msg));

                            handled_stmt_seq = if !s.missing_begin_msg.is_empty() && matches!(s.get_token(), Token::End)
                            {
                                s.get_null_hss()
                            } else {
                                s.handled_sequence_of_statements()
                            };
                        }
                    }
                }
            }

            s.end_statements(handled_stmt_seq);

            let bad_is_detected = if let Some(scope) = s.scope_stack.get_discarded(s.scope_stack.len())
                && scope.etyp == SSEndType::BadIs
            {
                s.error_msg("IS should be \";\"".to_string());
                true
            } else {
                false
            };

            (decls, handled_stmt_seq, bad_is_detected)
        })
    }

    // 辅助函数，用于创建一个由null_statement组成的handled_sequence_of_statements
    // [x]
    fn get_null_hss(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let null_stm = s.new_node(AstNode::NullStatement, s.get_token_loc());
            s.set_comes_from_source(null_stm, false);

            let hss = s.new_node(
                AstNode::HandledSequenceOfStatements {
                    statements: vec![null_stm],
                    exception_handlers: Vec::new(),
                },
                s.get_token_loc(),
            );
            s.set_comes_from_source(hss, false);

            hss
        })
    }

    /*
    -------------------------
    -- Set_Loop_Block_Name --
    -------------------------

    NOTE: 该函数是线程安全的，如果不需要多线程则有更高效方案
    */
    // [x]
    fn generate_loop_block_name(l: char) -> String {
        use std::sync::atomic::{AtomicU32, Ordering};
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::SeqCst);
        format!("{}_{}", l, count)
    }

    /*
    --  Scan past THEN token, testing for illegal junk after it
    */
    // [x]
    fn then_scan(&mut self) {
        self.tf_then(); // 检查 THEN

        while matches!(self.get_token(), Token::Then) {
            self.error_msg("redundant THEN".to_string());
            self.tf_then(); // 跳过 THEN
        }

        if matches!(self.get_token(), Token::And | Token::Or) {
            self.error_msg("unexpected logical operator".to_string());
            self.scan(); // 跳过 AND 或者 OR

            match (self.get_prev_token(), self.get_token()) {
                (Token::And, Token::Then) | (Token::Or, Token::Else) => self.scan(), // 跳过 THEN 或者 ELSE
                _ => {}
            }

            self.scope_exec(|s| {
                let _junk = s.expression();
                s.scope_clean_up();
            });
        }

        // OPTIMIZE：或许可做逻辑修改，在重复 THEN 的情况下这个分支走不到 [par-ch5.adb:2233-2235]
        if matches!(self.get_token(), Token::Then) {
            self.scan(); // 跳过 THEN
        }
    }
}
