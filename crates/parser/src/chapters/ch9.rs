use lexer::names::AttributeKind;
use lexer::token::{Token, TokenKind};

use crate::chapters::{ch5::SSRec, ch6::PfRec};
use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::Parser;
use crate::scope::{SSEndType, Scope};
use crate::utils::IdCheck;

impl Parser {
    /*
    -----------------------------
    -- 9.1  Task (also 10.1.3) --
    -----------------------------

    --  TASK_TYPE_DECLARATION ::=
    --    task type DEFINING_IDENTIFIER [KNOWN_DISCRIMINANT_PART]
    --      [is TASK_DEFINITION];

    --  SINGLE_TASK_DECLARATION ::=
    --    task DEFINING_IDENTIFIER [is TASK_DEFINITION];

    --  TASK_BODY ::=
    --    task body DEFINING_IDENTIFIER is
    --      DECLARATIVE_PART
    --    begin
    --      HANDLED_SEQUENCE_OF_STATEMENTS
    --    end [task_IDENTIFIER]

    --  TASK_BODY_STUB ::=
    --    task body DEFINING_IDENTIFIER is separate;

    --  This routine scans out a task declaration, task body, or task stub

    --  The caller has checked that the initial token is TASK and scanned
    --  past it, so that Token is set to the token after TASK

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn task(&mut self) -> Result<NodeId, ParseError> {
        let res = self.scope_exec_throw(|s| {
            s.scope_stack.push(Scope {
                etyp: SSEndType::Name,
                ecol: s.get_start_column(),
                sloc: s.get_token_loc(),
                lreq: false,
                ..Default::default()
            });
            let task_sloc = s.get_prev_token_loc();

            if matches!(s.get_token(), Token::Body) {
                s.scan(); // 跳过 BODY
                let name_node = s.defining_identifier(IdCheck::Is)?;
                s.scope_stack.top_mut().unwrap().labl = name_node;

                if matches!(s.get_token(), Token::LeftParen) {
                    s.error_msg("discriminant part not allowed in task body".to_string());
                    let _ = s.scope_exec_throw(|s| {
                        let _junk = s.known_discriminant_part_opt()?;
                        s.scope_clean_up();
                        Ok(())
                    })?;
                }

                s.tf_is(); // 检查 IS

                if matches!(s.get_token(), Token::Separate) {
                    s.scan(); // 跳过 SEPARATE
                    s.tf_semicolon(); // 检查 ;
                    s.scope_stack.pop(); // 清理域栈顶
                    Ok(s.new_node(
                        AstNode::TaskBodyStub {
                            defining_identifier: name_node,
                        },
                        task_sloc,
                    ))
                } else {
                    let task_node = s.new_node(
                        AstNode::TaskBody {
                            defining_identifier: name_node,
                            // 以下为 default
                            declarations: Vec::new(),
                            handled_statement_sequence: NodeId::EMPTY,
                            bad_is_detected: false,
                        },
                        task_sloc,
                    );
                    let (decls, handled_stmt_seq, bad_is) = s.decls_begin_end(task_node);
                    if let AstNode::TaskBody {
                        declarations,
                        handled_statement_sequence,
                        bad_is_detected,
                        ..
                    } = s.get_node_mut(task_node).unwrap()
                    {
                        *declarations = decls;
                        *handled_statement_sequence = handled_stmt_seq;
                        *bad_is_detected = bad_is;
                    } else {
                        unreachable!()
                    }
                    Ok(task_node)
                }
            } else {
                let name_node;
                let mut discriminant_specifications = Vec::new();
                let is_single = if matches!(s.get_token(), Token::Type) {
                    s.scan(); // 跳过 TYPE
                    name_node = s.defining_identifier(IdCheck::None)?;
                    s.scope_stack.top_mut().unwrap().labl = name_node;
                    discriminant_specifications = s.known_discriminant_part_opt()?;
                    false
                } else {
                    name_node = s.defining_identifier(IdCheck::Is)?;
                    s.scope_stack.top_mut().unwrap().labl = name_node;

                    if matches!(s.get_token(), Token::LeftParen) {
                        s.error_msg("discriminant part not allowed for single task".to_string());
                        let _ = s.scope_exec_throw(|s| {
                            let _junk = s.known_discriminant_part_opt()?;
                            s.scope_clean_up();
                            Ok(())
                        })?;
                    }
                    true
                };

                let task_definition = if matches!(s.get_token(), Token::Semicolon) {
                    s.scan(); // 跳过 ;

                    if matches!(s.get_token(), Token::Entry) {
                        s.error_msg("\";\" should be IS".to_string());
                        s.task_definition()?
                    } else {
                        s.scope_stack.pop(); // 清理域栈顶
                        NodeId::EMPTY
                    }
                } else {
                    s.tf_is(); // 检查 IS
                    s.task_definition()?
                };

                if is_single {
                    Ok(s.new_node(
                        AstNode::SingleTaskDeclaration {
                            defining_identifier: name_node,
                            task_definition,
                        },
                        task_sloc,
                    ))
                } else {
                    Ok(s.new_node(
                        AstNode::TaskTypeDeclaration {
                            defining_identifier: name_node,
                            discriminant_specifications,
                            task_definition,
                        },
                        task_sloc,
                    ))
                }
            }
        });
        // NOTE：逻辑修改，添加了异常情况下的scope_stack清理逻辑，
        // 原始的GNAT95逻辑下没有考虑这部分内容，相当于碰到错误节点之后节点栈就崩坏了
        match res {
            Ok(_) => res,
            Err(ParseError::Resync) => {
                self.scope_stack.pop(); // 清理前面构建的栈结构
                res
            }
            _ => unreachable!(),
        }
    }

    /*
    --------------------------------
    -- 9.1  Task Type Declaration --
    --------------------------------

    --  Parsed by P_Task (9.1)

    ----------------------------------
    -- 9.1  Single Task Declaration --
    ----------------------------------

    --  Parsed by P_Task (9.1)

    --------------------------
    -- 9.1  Task Definition --
    --------------------------

    --  TASK_DEFINITION ::=
    --      {TASK_ITEM}
    --    [private
    --      {TASK_ITEM}]
    --    end [task_IDENTIFIER];

    --  The caller has already made the scope stack entry

    --  Note: there is a small deviation from official syntax here in that we
    --  regard the semicolon after end as part of the Task_Definition, and in
    --  the official syntax, it's part of the enclosing declaration. The reason
    --  for this deviation is that otherwise the end processing would have to
    --  be special cased, which would be a nuisance!

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn task_definition(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let def_sloc = s.get_token_loc();
            let visible_declarations = s.task_items()?;

            let mut private_declarations = Vec::new();
            if matches!(s.get_token(), Token::Private) {
                s.scan(); // 跳过 PRIVATE
                private_declarations = s.task_items()?;

                while matches!(s.get_token(), Token::Private) {
                    s.error_msg("Only one private part allowed per task".to_string());
                    s.scan(); // 跳过 PRIVATE
                    private_declarations.extend(s.task_items()?);
                }
            }

            let def_node = s.new_node(
                AstNode::TaskDefinition {
                    visible_declarations,
                    private_declarations,
                },
                def_sloc,
            );
            s.end_statements(def_node);
            Ok(def_node)
        })
    }

    /*
    --------------------
    -- 9.1  Task Item --
    --------------------

    --  TASK_ITEM ::= ENTRY_DECLARATION | ASPECT_CLAUSE

    --  This subprogram scans a (possibly empty) list of task items and pragmas

    --  Error recovery: cannot raise Error_Resync

    --  Note: a pragma can also be returned in this position
    */
    // [x]
    pub fn task_items(&mut self) -> Result<Vec<NodeId>, ParseError> {
        self.scope_exec_throw(|s| {
            s.sis_entry_active = false;
            let mut items = Vec::new();

            loop {
                let decl_sloc = s.get_token_loc();
                match s.get_token() {
                    Token::Pragma => items.push(s.pragma()),
                    Token::Entry => items.push(s.entry_declaration()?),
                    Token::For => {
                        let item_node = s.aspect_clause();
                        match s.get_node(item_node).unwrap() {
                            AstNode::AtClause { .. } => items.push(item_node),
                            AstNode::AttributeDefinitionClause { chars, .. } => {
                                if *chars == AttributeKind::Address {
                                    items.push(item_node);
                                } else {
                                    s.error_msg("the only aspect clause allowed here is an address clause!".to_string());
                                }
                            }
                            _ => {
                                s.error_msg("the only aspect clause allowed here is an address clause!".to_string());
                            }
                        }
                    }
                    token if matches!(token, Token::Identifier(_)) || token.is_token_class_declk() => {
                        s.error_msg("Illegal declaration in task definition".to_string());
                        s.resync_past_semicolon();
                    }
                    _ => break,
                }
            }

            Ok(items)
        })
    }

    /*
    --------------------
    -- 9.1  Task Body --
    --------------------

    --  Parsed by P_Task (9.1)

    ----------------------------------
    -- 9.4  Protected (also 10.1.3) --
    ----------------------------------

    --  PROTECTED_TYPE_DECLARATION ::=
    --    protected type DEFINING_IDENTIFIER [KNOWN_DISCRIMINANT_PART]
    --      is PROTECTED_DEFINITION;

    --  SINGLE_PROTECTED_DECLARATION ::=
    --    protected DEFINING_IDENTIFIER is PROTECTED_DEFINITION;

    --  PROTECTED_BODY ::=
    --    protected body DEFINING_IDENTIFIER is
    --      {PROTECTED_OPERATION_ITEM}
    --    end [protected_IDENTIFIER];

    --  PROTECTED_BODY_STUB ::=
    --    protected body DEFINING_IDENTIFIER is separate;

    --  This routine scans out a protected declaration, protected body
    --  or a protected stub.

    --  The caller has checked that the initial token is PROTECTED and
    --  scanned past it, so Token is set to the following token.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn protected(&mut self) -> Result<NodeId, ParseError> {
        let res = self.scope_exec_throw(|s| {
            let protected_sloc = s.get_prev_token_loc();
            s.scope_stack.push(Scope {
                etyp: SSEndType::Name,
                ecol: s.get_start_column(),
                lreq: false,
                ..Default::default()
            });

            if matches!(s.get_token(), Token::Body) {
                s.scan(); // 跳过 BODY
                let name_node = s.defining_identifier(IdCheck::Is)?;
                s.scope_stack.top_mut().unwrap().labl = name_node;

                if matches!(s.get_token(), Token::LeftParen) {
                    s.error_msg("discriminant part not allowed in protected body".to_string());
                    let _ = s.scope_exec_throw(|s| {
                        let _junk = s.known_discriminant_part_opt()?;
                        s.scope_clean_up();
                        Ok(())
                    })?;
                }

                s.tf_is(); // 检查 IS

                if matches!(s.get_token(), Token::Separate) {
                    s.scan(); // 跳过 SEPARATE
                    s.tf_semicolon(); // 检查 ;
                    s.scope_stack.pop(); // 清理域栈顶

                    Ok(s.new_node(
                        AstNode::ProtectedBodyStub {
                            defining_identifier: name_node,
                        },
                        protected_sloc,
                    ))
                } else {
                    let declarations = s.protected_operation_items()?;
                    let protected_node = s.new_node(
                        AstNode::ProtectedBody {
                            defining_identifier: name_node,
                            declarations,
                        },
                        protected_sloc,
                    );
                    s.end_statements(protected_node);
                    Ok(protected_node)
                }
            } else {
                if matches!(s.get_token(), Token::Type) {
                    s.scan(); // 跳过 TYPE
                    let name_node = s.defining_identifier(IdCheck::Is)?;
                    let discriminant_specifications = s.known_discriminant_part_opt()?;
                    s.scope_stack.top_mut().unwrap().labl = name_node;
                    s.t_is(); // 检查 IS
                    let protected_definition = s.protected_definition()?; // 此处pop了作用域
                    Ok(s.new_node(
                        AstNode::ProtectedTypeDeclaration {
                            defining_identifier: name_node,
                            discriminant_specifications,
                            protected_definition,
                        },
                        protected_sloc,
                    ))
                } else {
                    let name_node = s.defining_identifier(IdCheck::Is)?;
                    if matches!(s.get_token(), Token::LeftParen) {
                        s.error_msg("discriminant part not allowed for single protected".to_string());
                        let _ = s.scope_exec_throw(|s| {
                            let _junk = s.known_discriminant_part_opt()?;
                            s.scope_clean_up();
                            Ok(())
                        })?;
                    }
                    s.scope_stack.top_mut().unwrap().labl = name_node;
                    s.t_is(); // 检查 IS
                    let protected_definition = s.protected_definition()?;
                    Ok(s.new_node(
                        AstNode::SingleProtectedDeclaration {
                            defining_identifier: name_node,
                            protected_definition,
                        },
                        protected_sloc,
                    ))
                }
            }
        });
        match res {
            Ok(_) => res,
            Err(ParseError::Resync) => {
                self.scope_stack.pop(); // 清理前面构建的栈结构
                res
            }
            _ => unreachable!(),
        }
    }

    /*
    -------------------------------------
    -- 9.4  Protected Type Declaration --
    -------------------------------------

    --  Parsed by P_Protected (9.4)

    ---------------------------------------
    -- 9.4  Single Protected Declaration --
    ---------------------------------------

    --  Parsed by P_Protected (9.4)

    -------------------------------
    -- 9.4  Protected Definition --
    -------------------------------

    --  PROTECTED_DEFINITION ::=
    --      {PROTECTED_OPERATION_DECLARATION}
    --    [private
    --      {PROTECTED_ELEMENT_DECLARATION}]
    --    end [protected_IDENTIFIER]

    --  PROTECTED_ELEMENT_DECLARATION ::=
    --    PROTECTED_OPERATION_DECLARATION
    --  | COMPONENT_DECLARATION

    --  The caller has already established the scope stack entry

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn protected_definition(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec(|s| {
            let def_sloc = s.get_token_loc();
            let mut visible_declarations = Vec::new();

            s.sis_entry_active = false;

            loop {
                let item_node = s.protected_operation_declaration_opt()?;
                if item_node.is_empty() {
                    break;
                }
                visible_declarations.push(item_node);
            }

            let mut private_declarations = Vec::new();
            while matches!(s.get_token(), Token::Private) {
                if !private_declarations.is_empty() {
                    s.error_msg("duplicate private part".to_string());
                }

                s.scan(); // 跳过 PRIVATE
                loop {
                    if matches!(s.get_token(), Token::Identifier(_)) {
                        s.component_items_append(&mut private_declarations);
                    } else {
                        let item_node = s.protected_operation_declaration_opt()?;
                        if item_node.is_empty() {
                            break;
                        }
                        private_declarations.push(item_node);
                    }
                }
            }

            let def_node = s.new_node(
                AstNode::ProtectedDefinition {
                    visible_declarations,
                    private_declarations,
                },
                def_sloc,
            );

            s.end_statements(def_node);
            Ok(def_node)
        })
    }

    /*
    ------------------------------------------
    -- 9.4  Protected Operation Declaration --
    ------------------------------------------

    --  PROTECTED_OPERATION_DECLARATION ::=
    --    SUBPROGRAM_DECLARATION
    --  | ENTRY_DECLARATION
    --  | ASPECT_CLAUSE

    --  Error recovery: cannot raise Error_Resync

    --  Note: a pragma can also be returned in this position

    --  We are not currently permitting aspect clauses to appear as
    --  protected operation declarations, do we have to rethink this???
    */
    // [x]
    // TBD: 需要考虑是否加 ASPECT_CLAUSE
    pub fn protected_operation_declaration_opt(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            loop {
                match s.get_token() {
                    Token::Pragma => return Ok(s.pragma()),
                    Token::Entry => return s.entry_declaration(),
                    Token::Function | Token::Procedure => return s.subprogram(PfRec::DECL),
                    Token::Identifier(_) => {
                        let mut l = Vec::new();
                        let p = s.get_token_loc();
                        s.skip_declaration(&mut l);

                        if matches!(
                            s.get_node(*l.first().unwrap_or(&NodeId::EMPTY)).unwrap(),
                            AstNode::ObjectDeclaration { .. }
                        ) {
                            s.error_msg("component must be declared in private part of protected type".to_string());
                        } else {
                            s.error_msg("illegal declaration in protected definition".to_string());
                        }
                        s.scope_clean_up();
                    }
                    token if token.is_token_class_declk() => {
                        s.error_msg("illegal declaration in protected definition".to_string());
                        s.resync_past_semicolon();
                        return Ok(NodeId::ERROR);
                    }
                    Token::For => {
                        s.error_msg("aspect clause not allowed in protected definition".to_string());
                        s.resync_past_semicolon();
                    }
                    _ => return Ok(NodeId::EMPTY),
                }
            }
        })
    }

    /*
    -----------------------------------
    -- 9.4  Protected Operation Item --
    -----------------------------------

    --  PROTECTED_OPERATION_ITEM ::=
    --    SUBPROGRAM_DECLARATION
    --  | SUBPROGRAM_BODY
    --  | ENTRY_BODY
    --  | ASPECT_CLAUSE

    --  This procedure parses and returns a list of protected operation items

    --  We are not currently permitting aspect clauses to appear
    --  as protected operation items, do we have to rethink this???
    */
    // [x]
    // TBD：需要确定是否加 ASPECT_CLAUSE
    pub fn protected_operation_items(&mut self) -> Result<Vec<NodeId>, ParseError> {
        self.scope_exec_throw(|s| {
            let mut item_list = Vec::new();

            loop {
                let _ = [
                    TokenKind::Entry,
                    TokenKind::Function,
                    TokenKind::Procedure,
                    TokenKind::Pragma,
                    TokenKind::Private,
                ]
                .into_iter()
                .any(|kind| s.bad_spelling_of(kind));

                match s.get_token() {
                    Token::Entry => item_list.push(s.entry_body()?),
                    Token::Function | Token::Procedure => item_list.push(s.subprogram(PfRec::DECL_PBOD)?),
                    Token::Pragma => s.pragmas_opt_append(&mut item_list),
                    Token::Private => {
                        s.error_msg("PRIVATE not allowed in protected body".to_string());
                        s.scan(); // 跳过 PRIVATE
                    }
                    Token::Identifier(_) => {
                        s.error_msg("all components must be declared in spec!".to_string());
                        s.resync_past_semicolon();
                    }
                    token if token.is_token_class_declk() => {
                        s.error_msg("this declaration not allowed in protected body".to_string());
                        s.resync_past_semicolon();
                    }
                    _ => break,
                }
            }

            Ok(item_list)
        })
    }

    /*
    ------------------------------
    -- 9.5.2  Entry Declaration --
    ------------------------------

    --  ENTRY_DECLARATION ::=
    --    entry DEFINING_IDENTIFIER [(DISCRETE_SUBTYPE_DEFINITION)]
    --      PARAMETER_PROFILE;

    --  The caller has checked that the initial token is ENTRY

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn entry_declaration(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let decl_sloc = s.get_token_loc();
            s.scan(); // 跳过 ENTRY

            let defining_identifier = s.defining_identifier(IdCheck::LeftParenSemicolon)?;

            let mut parameter_specifications = Vec::new();
            let mut discrete_subtype_definition = NodeId::EMPTY;
            if matches!(s.get_token(), Token::LeftParen) {
                s.scan(); // 跳过 (

                if matches!(s.get_token(), Token::Identifier(_)) {
                    let scan_state = s.save_scan_state();
                    s.scan(); // 跳过 identifier

                    if matches!(s.get_token(), Token::Comma | Token::Colon) {
                        s.restore_scan_state(scan_state);
                        parameter_specifications = s.formal_part();
                    } else {
                        s.restore_scan_state(scan_state);
                        discrete_subtype_definition = s.discrete_subtype_definition();
                        s.t_right_paren(); // 检查 )
                        parameter_specifications = s.parameter_profile();
                    }
                } else {
                    discrete_subtype_definition = s.discrete_subtype_definition();
                    s.t_right_paren(); // 跳过 )
                    parameter_specifications = s.parameter_profile();
                }
            }

            if matches!(s.get_token(), Token::Return) {
                s.error_msg("entry cannot have return value!".to_string());
                s.scan(); // 跳过 RETURN
                let _ = s.scope_exec_throw(|s| {
                    let _junk = s.subtype_indication()?;
                    s.scope_clean_up();
                    Ok(())
                })?;
            }

            if matches!(s.get_token(), Token::When) {
                s.error_msg("barrier not allowed here (belongs in body)".to_string());
                s.scan(); // 跳过 WHEN
                s.scope_exec(|s| {
                    let _junk = s.expression_no_right_paren();
                    s.scope_clean_up();
                });
            }

            s.tf_semicolon(); // 检查 ;
            Ok(s.new_node(
                AstNode::EntryDeclaration {
                    defining_identifier,
                    discrete_subtype_definition,
                    parameter_specifications,
                },
                decl_sloc,
            ))
        })
    }

    /*
    -----------------------------
    -- 9.5.2  Accept Statement --
    -----------------------------

    --  ACCEPT_STATEMENT ::=
    --    accept entry_DIRECT_NAME
    --      [(ENTRY_INDEX)] PARAMETER_PROFILE [do
    --        HANDLED_SEQUENCE_OF_STATEMENTS
    --    end [entry_IDENTIFIER]];

    --  The caller has checked that the initial token is ACCEPT

    --  Error recovery: cannot raise Error_Resync. If an error occurs, the
    --  scan is resynchronized past the next semicolon and control returns.
    */
    // [x]
    // [x]
    pub fn accept_statement(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                let accept_stmt_sloc = s.get_token_loc();
                let ecol = s.get_start_column();

                s.scan(); // 跳过 ACCEPT

                // NOTE: 逻辑修改，不采用来自 token 的 labl，这样意义不大 [par-ch9.adb:720]
                let entry_direct_name = s.identifier(IdCheck::Do)?; // 只有此处会抛错，错误时不必清理栈顶了
                s.scope_stack.push(Scope {
                    sloc: accept_stmt_sloc,
                    ecol,
                    labl: entry_direct_name,
                    ..Default::default()
                });

                let mut entry_index = NodeId::EMPTY;
                let mut parameter_specifications = Vec::new();
                if matches!(s.get_token(), Token::LeftParen) {
                    let scan_state = s.save_scan_state(); // 位于 (
                    s.scan(); // 跳过 (

                    if matches!(s.get_token(), Token::Identifier(_)) {
                        s.scan(); // 跳过 identifier

                        if matches!(s.get_token(), Token::Comma | Token::Colon) {
                            s.restore_scan_state(scan_state); // 回到 (
                            parameter_specifications = s.parameter_profile();
                        } else {
                            s.restore_scan_state(scan_state); // 回到 (
                            s.scan(); // 跳过 (
                            entry_index = s.expression();
                            s.t_right_paren(); // 检查 )
                            parameter_specifications = s.parameter_profile();
                        }
                    } else {
                        entry_index = s.expression();
                        s.t_right_paren(); // 检查 )
                        parameter_specifications = s.parameter_profile();
                    }
                }

                let handled_statement_sequence = if matches!(s.get_token(), Token::Do) {
                    s.scope_stack.top_mut().unwrap().etyp = SSEndType::Name;
                    s.scope_stack.top_mut().unwrap().lreq = false;
                    s.scan(); // 跳过 DO
                    let handled_stmt_seq = s.handled_sequence_of_statements();
                    s.end_statements(handled_stmt_seq);
                    handled_stmt_seq
                } else {
                    s.scope_stack.pop(); // 清理域栈顶
                    s.tf_semicolon(); // 检查 ;
                    NodeId::EMPTY
                };

                Ok(s.new_node(
                    AstNode::AcceptStatement {
                        entry_direct_name,
                        parameter_specifications,
                        entry_index,
                        handled_statement_sequence,
                    },
                    accept_stmt_sloc,
                ))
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

    /*
    ------------------------
    -- 9.5.2  Entry Index --
    ------------------------

    --  Parsed by P_Expression (4.4)

    -----------------------
    -- 9.5.2  Entry Body --
    -----------------------

    --  ENTRY_BODY ::=
    --    entry DEFINING_IDENTIFIER ENTRY_BODY_FORMAL_PART ENTRY_BARRIER is
    --      DECLARATIVE_PART
    --    begin
    --      HANDLED_SEQUENCE_OF_STATEMENTS
    --    end [entry_IDENTIFIER];

    --  The caller has checked that the initial token is ENTRY

    --  Error_Recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn entry_body(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let entry_sloc = s.get_token_loc();
            s.scan(); // 跳过 ENTRY
            let name_node = s.defining_identifier(IdCheck::None)?;

            s.scope_stack.push(Scope {
                ecol: s.get_start_column(),
                lreq: false,
                etyp: SSEndType::Name,
                labl: name_node,
                ..Default::default()
            });

            let entry_body_formal_part = match s.entry_body_formal_part() {
                Ok(node) => node,
                Err(err) => {
                    s.scope_stack.pop(); // 清理域栈顶
                    return Err(err);
                }
            };
            let condition = s.entry_barrier();
            let entry_node = s.new_node(
                AstNode::EntryBody {
                    defining_identifier: name_node,
                    entry_body_formal_part,
                    condition,
                    // 以下为 default
                    declarations: Vec::new(),
                    handled_statement_sequence: NodeId::EMPTY,
                    bad_is_detected: false,
                },
                entry_sloc,
            );

            let (decls, handled_stmt_seq, bad_is) = s.decls_begin_end(entry_node);
            if let AstNode::EntryBody {
                declarations,
                handled_statement_sequence,
                bad_is_detected,
                ..
            } = s.get_node_mut(entry_node).unwrap()
            {
                *declarations = decls;
                *handled_statement_sequence = handled_stmt_seq;
                *bad_is_detected = bad_is;
            } else {
                unreachable!()
            }

            Ok(entry_node)
        })
    }

    /*
    -----------------------------------
    -- 9.5.2  Entry Body Formal Part --
    -----------------------------------

    --  ENTRY_BODY_FORMAL_PART ::=
    --    [(ENTRY_INDEX_SPECIFICATION)] [PARAMETER_PART]

    --  Error_Recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn entry_body_formal_part(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let fpart_sloc = s.get_token_loc();

            let mut entry_index_specification = NodeId::EMPTY;
            match s.get_token() {
                Token::LeftParen => {
                    let scan_state = s.save_scan_state();
                    s.scan(); // 跳过 (

                    if matches!(s.get_token(), Token::For) {
                        entry_index_specification = s.entry_index_specification()?;
                        s.t_right_paren(); // 检查 )
                    } else {
                        s.restore_scan_state(scan_state);
                    }
                }
                Token::For => {
                    s.t_right_paren(); // 检查 )
                    s.resync_to_when();
                }
                _ => {}
            }
            let parameter_specifications = s.parameter_profile();
            Ok(s.new_node(
                AstNode::EntryBodyFormalPart {
                    entry_index_specification,
                    parameter_specifications,
                    // 以下为 default
                    condition: NodeId::EMPTY,
                },
                fpart_sloc,
            ))
        })
    }

    /*
    --------------------------
    -- 9.5.2  Entry Barrier --
    --------------------------

    --  ENTRY_BARRIER ::= when CONDITION

    --  Error_Recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn entry_barrier(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let bnode = if matches!(s.get_token(), Token::When) {
                s.scan(); // 跳过 WHEN
                let bnode = s.expression_no_right_paren();

                if matches!(s.get_token(), Token::ColonEqual) {
                    s.error_msg("\":=\" should be \"=\"".to_string());
                    s.scan(); // 跳过 :=
                    s.scope_clean_up();
                    s.expression_no_right_paren()
                } else {
                    bnode
                }
            } else {
                s.t_when(); // 检查 WHEN
                NodeId::ERROR
            };

            s.tf_is(); // 检查 IS
            bnode
        })
    }

    /*
    --------------------------------------
    -- 9.5.2  Entry Index Specification --
    --------------------------------------

    --  ENTRY_INDEX_SPECIFICATION ::=
    --    for DEFINING_IDENTIFIER in DISCRETE_SUBTYPE_DEFINITION

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn entry_index_specification(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let iterator_sloc = s.get_token_loc();
            s.t_for(); // 检查 FOR
            let defining_identifier = s.defining_identifier(IdCheck::In)?;
            s.t_in(); // 检查 IN
            let discrete_subtype_definition = s.discrete_subtype_definition();
            Ok(s.new_node(
                AstNode::EntryIndexSpecification {
                    defining_identifier,
                    discrete_subtype_definition,
                },
                iterator_sloc,
            ))
        })
    }

    /*
    ---------------------------------
    -- 9.5.3  Entry Call Statement --
    ---------------------------------

    --  Parsed by P_Name (4.1). Within a select, an entry call is parsed
    --  by P_Select_Statement (9.7)

    ------------------------------
    -- 9.5.4  Requeue Statement --
    ------------------------------

    --  REQUEUE_STATEMENT ::= requeue entry_NAME [with abort];

    --  The caller has checked that the initial token is requeue

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn requeue_statement(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let requeue_sloc = s.get_token_loc();
            s.scan(); // 跳过 REQUEUE

            let name = s.name()?;
            let abort_present = if matches!(s.get_token(), Token::With) {
                s.scan(); // 跳过 WITH
                s.t_abort(); // 检查 ABORT
                true
            } else {
                false
            };

            s.tf_semicolon(); // 检查 ;
            Ok(s.new_node(AstNode::RequeueStatement { name, abort_present }, requeue_sloc))
        })
    }

    /*
    --------------------------
    -- 9.6  Delay Statement --
    --------------------------

    --  DELAY_STATEMENT ::=
    --    DELAY_UNTIL_STATEMENT
    --  | DELAY_RELATIVE_STATEMENT

    --  The caller has checked that the initial token is DELAY

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn delay_statement(&mut self) -> NodeId {
        self.scan(); // 跳过 DELAY
        if matches!(self.get_token(), Token::Until) {
            self.delay_until_statement()
        } else {
            self.delay_relative_statement()
        }
    }

    /*
    --------------------------------
    -- 9.6  Delay Until Statement --
    --------------------------------

    --  DELAY_UNTIL_STATEMENT ::= delay until delay_EXPRESSION;

    --  The caller has checked that the initial token is DELAY, scanned it
    --  out and checked that the current token is UNTIL

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn delay_until_statement(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let delay_sloc = s.get_prev_token_loc();
            s.scan(); // 跳过 UNTIL
            let expression = s.expression_no_right_paren();
            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::DelayUntilStatement { expression }, delay_sloc)
        })
    }

    /*
    -----------------------------------
    -- 9.6  Delay Relative Statement --
    -----------------------------------

    --  DELAY_RELATIVE_STATEMENT ::= delay delay_EXPRESSION;

    --  The caller has checked that the initial token is DELAY, scanned it
    --  out and determined that the current token is not UNTIL

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn delay_relative_statement(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let delay_sloc = s.get_prev_token_loc();
            let expression = s.expression_no_right_paren();
            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::DelayRelativeStatement { expression }, delay_sloc)
        })
    }

    /*
    ---------------------------
    -- 9.7  Select Statement --
    ---------------------------

    --  SELECT_STATEMENT ::=
    --    SELECTIVE_ACCEPT
    --  | TIMED_ENTRY_CALL
    --  | CONDITIONAL_ENTRY_CALL
    --  | ASYNCHRONOUS_SELECT

    --  SELECTIVE_ACCEPT ::=
    --    select
    --      [GUARD]
    --        SELECT_ALTERNATIVE
    --    {or
    --      [GUARD]
    --        SELECT_ALTERNATIVE}
    --    [else
    --      SEQUENCE_OF_STATEMENTS]
    --    end select;

    --  GUARD ::= when CONDITION =>

    --  Note: the guard preceding a select alternative is included as part
    --  of the node generated for a selective accept alternative.

    --  SELECT_ALTERNATIVE ::=
    --    ACCEPT_ALTERNATIVE
    --  | DELAY_ALTERNATIVE
    --  | TERMINATE_ALTERNATIVE

    --  TIMED_ENTRY_CALL ::=
    --    select
    --      ENTRY_CALL_ALTERNATIVE
    --    or
    --      DELAY_ALTERNATIVE
    --    end select;

    --  CONDITIONAL_ENTRY_CALL ::=
    --    select
    --      ENTRY_CALL_ALTERNATIVE
    --    else
    --      SEQUENCE_OF_STATEMENTS
    --    end select;

    --  ENTRY_CALL_ALTERNATIVE ::=
    --    ENTRY_CALL_STATEMENT [SEQUENCE_OF_STATEMENTS]

    --  ASYNCHRONOUS_SELECT ::=
    --    select
    --      TRIGGERING_ALTERNATIVE
    --    then abort
    --      ABORTABLE_PART
    --    end select;

    --  TRIGGERING_ALTERNATIVE ::=
    --    TRIGGERING_STATEMENT [SEQUENCE_OF_STATEMENTS]

    --  TRIGGERING_STATEMENT ::= ENTRY_CALL_STATEMENT | DELAY_STATEMENT

    --  The caller has checked that the initial token is SELECT

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn select_statement(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let select_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                etyp: SSEndType::Select,
                ecol: s.get_start_column(),
                sloc: select_sloc,
                labl: NodeId::ERROR,
                ..Default::default()
            });

            s.scan(); // 跳过 SELECT
            let stmnt_sloc = s.get_token_loc();
            let (select_pragmas, mut nodes_created) = s.scope_exec_without_commit(|s| s.pragmas_opt());

            if s.get_token().is_token_class_desig() {
                s.scope_commit_nodes(nodes_created); // 提前提交 select_pragmas 创建的节点
                let ecall_node = match s.scope_exec_throw(|s| {
                    let mut ecall_node = s.name()?;
                    match s.get_node_mut(ecall_node).unwrap() {
                        AstNode::IndexedComponent { prefix, expressions } => {
                            let prefix = *prefix;
                            let expressions = std::mem::take(expressions);
                            *s.get_node_mut(ecall_node).unwrap() = AstNode::ProcedureCallStatement {
                                name: prefix,
                                parameter_associations: expressions,
                            };
                        }
                        AstNode::FunctionCall {
                            name,
                            parameter_associations,
                        } => {
                            let name = *name;
                            let parameter_associations = std::mem::take(parameter_associations);
                            *s.get_node_mut(ecall_node).unwrap() = AstNode::ProcedureCallStatement {
                                name,
                                parameter_associations,
                            };
                        }
                        AstNode::Identifier(_) | AstNode::SelectedComponent { .. } => {
                            ecall_node = s.new_node(
                                AstNode::ProcedureCallStatement {
                                    name: ecall_node,
                                    parameter_associations: Vec::new(),
                                },
                                stmnt_sloc,
                            );
                        }
                        _ => {}
                    }
                    s.tf_semicolon(); // 检查 ;

                    Ok(ecall_node)
                }) {
                    Ok(ecall_node) => ecall_node,
                    Err(ParseError::Resync) => {
                        s.resync_past_semicolon();
                        s.scope_stack.pop(); // 清理当前作用域栈顶
                        s.scope_clean_up(); // 清理所有节点
                        return NodeId::ERROR;
                    }
                    _ => unreachable!(),
                };

                let statement_list = s.sequence_of_statements(SSRec::ELTM_ORTM_TATM);
                let select_node = match s.get_token() {
                    Token::Or => {
                        s.scan(); // 跳过 OR
                        let entry_call_alternative = s.new_node(
                            AstNode::EntryCallAlternative {
                                entry_call_statement: ecall_node,
                                statements: statement_list,
                            },
                            stmnt_sloc,
                        );
                        s.set_pragmas_before(entry_call_alternative, select_pragmas);

                        let delay_alternative = s.scope_exec(|s| {
                            let alt_pragmas = s.pragmas_opt();
                            if !matches!(s.get_token(), Token::Delay) {
                                s.error_msg("only allowed alternative in timed entry call is delay!".to_string());
                                let _junk = s.sequence_of_statements(SSRec::SREQ);
                                s.scope_clean_up(); // 清理当前所有节点
                                NodeId::ERROR
                            } else {
                                let delay_alt = s.delay_alternative();
                                s.set_pragmas_before(delay_alt, alt_pragmas);
                                delay_alt
                            }
                        });

                        s.new_node(
                            AstNode::TimedEntryCall {
                                entry_call_alternative,
                                delay_alternative,
                            },
                            select_sloc,
                        )
                    }
                    Token::Else => {
                        s.scan(); // 跳过 ELSE
                        let entry_call_alternative = s.new_node(
                            AstNode::EntryCallAlternative {
                                entry_call_statement: ecall_node,
                                statements: statement_list,
                            },
                            stmnt_sloc,
                        );
                        s.set_pragmas_before(entry_call_alternative, select_pragmas);
                        let else_statements = s.sequence_of_statements(SSRec::SREQ);
                        s.new_node(
                            AstNode::ConditionalEntryCall {
                                entry_call_alternative,
                                else_statements,
                            },
                            select_sloc,
                        )
                    }
                    Token::Abort => {
                        // NOTE: 注意，sequence_of_statements()在传入了SSRec::xxx_TATM_xxx时，碰到 THEN ABORT 会自动退出，且 token == ABORT
                        let triggering_alternative = s.new_node(
                            AstNode::TriggeringAlternative {
                                triggering_statement: ecall_node,
                                statements: statement_list,
                            },
                            stmnt_sloc,
                        );
                        s.set_pragmas_before(triggering_alternative, select_pragmas);
                        let abortable_part = s.abortable_part();
                        s.new_node(
                            AstNode::AsynchronousSelect {
                                triggering_alternative,
                                abortable_part,
                            },
                            select_sloc,
                        )
                    }
                    _ => {
                        s.error_msg("OR or ELSE or THEN ABORT expected".to_string());
                        s.scope_clean_up(); // 清理所有节点
                        NodeId::ERROR
                    }
                };

                s.end_statements(NodeId::EMPTY);
                select_node
            } else {
                // 此时 (alt_pragmas, nodes_created) 必须同步修改
                let mut alt_list;
                let mut alt_pragmas;
                if matches!(s.get_token(), Token::Delay) {
                    s.scope_commit_nodes(nodes_created); // 提前提交 select_pragmas 创建的节点
                    let delay_stmnt = s.delay_statement();
                    let statement_list = s.sequence_of_statements(SSRec::ELTM_ORTM_TATM);

                    if matches!(s.get_token(), Token::Abort) {
                        let triggering_alternative = s.new_node(
                            AstNode::TriggeringAlternative {
                                triggering_statement: delay_stmnt,
                                statements: statement_list,
                            },
                            stmnt_sloc,
                        );
                        s.set_pragmas_before(triggering_alternative, select_pragmas);
                        let abortable_part = s.abortable_part();
                        s.end_statements(NodeId::EMPTY);
                        return s.new_node(
                            AstNode::AsynchronousSelect {
                                triggering_alternative,
                                abortable_part,
                            },
                            select_sloc,
                        );
                    } else {
                        // NOTE：selective_accept至少要有一个accept语句，因此必须接着扫
                        let delay_alt = s.new_node(
                            AstNode::DelayAlternative {
                                delay_statement: delay_stmnt,
                                statements: statement_list,
                                // 以下为 default
                                condition: NodeId::EMPTY,
                            },
                            stmnt_sloc,
                        );
                        s.set_pragmas_before(delay_alt, select_pragmas);
                        alt_list = vec![delay_alt];
                        s.t_or(); // 检查 OR

                        (alt_pragmas, nodes_created) = s.scope_exec_without_commit(|s| s.pragmas_opt());
                    }
                } else {
                    alt_list = Vec::new();
                    alt_pragmas = select_pragmas;
                }

                loop {
                    let cond_expr = if matches!(s.get_token(), Token::When) {
                        if !alt_pragmas.is_empty() {
                            s.error_msg("pragmas may not precede guard".to_string());
                        }
                        s.remove_nodes_from_table(nodes_created); // 清理节点

                        s.scan(); // 跳过 WHEN
                        let cond = s.expression_no_right_paren();
                        s.t_arrow(); // 检查 =>
                        (alt_pragmas, nodes_created) = s.scope_exec_without_commit(|s| s.pragmas_opt());
                        cond
                    } else {
                        NodeId::EMPTY
                    };

                    let alternative = match s.get_token() {
                        Token::Accept => {
                            let accept_alt = s.accept_alternative();
                            if matches!(s.get_token(), Token::Abort) && alt_list.is_empty() && cond_expr.is_empty() {
                                s.error_msg("triggering statement must be entry call or delay".to_string());
                                s.scan(); // 跳过 ABORT
                                s.scope_exec(|s| {
                                    let _junk = s.sequence_of_statements(SSRec::SREQ);
                                    s.scope_clean_up();
                                });
                                s.end_statements(NodeId::EMPTY);
                                s.remove_nodes_from_table(nodes_created); // 清理 pragmas
                                s.scope_clean_up(); // 清理所有节点
                                return NodeId::ERROR;
                            }
                            accept_alt
                        }
                        Token::Delay => s.delay_alternative(),
                        Token::Terminate => s.terminate_alternative(),
                        _ => {
                            s.error_msg("Select alternative (ACCEPT, ABORT, DELAY) expected".to_string());
                            if matches!(s.get_token(), Token::Semicolon) {
                                s.scan(); // 跳过 ;
                            }
                            NodeId::ERROR
                        }
                    };

                    if matches!(s.get_token(), Token::Abort) {
                        s.error_msg("misplaced \"THEN ABORT\"".to_string());
                        s.scan(); // 跳过 ABORT
                        let _junk = s.sequence_of_statements(SSRec::SREQ);
                        s.end_statements(NodeId::EMPTY);
                        s.remove_nodes_from_table(nodes_created); // 清理 pragmas
                        s.scope_clean_up(); // 清理所有节点
                        return NodeId::ERROR;
                    } else {
                        if !alternative.is_error() {
                            s.scope_commit_nodes(nodes_created);
                            s.get_node_mut(alternative).unwrap().set_condition(cond_expr);
                            s.set_pragmas_before(alternative, alt_pragmas);
                            alt_list.push(alternative);
                        } else {
                            s.remove_nodes_from_table(nodes_created); // 清理无用节点
                        }

                        if !matches!(s.get_token(), Token::Or) {
                            break;
                        }
                    }

                    s.t_or(); // 检查 OR
                    (alt_pragmas, nodes_created) = s.scope_exec_without_commit(|s| s.pragmas_opt());
                }

                let else_statements = if matches!(s.get_token(), Token::Else) {
                    s.scan(); // 跳过 ELSE
                    let else_stmts = s.sequence_of_statements(SSRec::ORTM_SREQ);

                    if matches!(s.get_token(), Token::Or) {
                        s.error_msg("select alternative cannot follow else part!".to_string());
                    }
                    else_stmts
                } else {
                    Vec::new()
                };

                s.end_statements(NodeId::EMPTY);
                s.new_node(
                    AstNode::SelectiveAccept {
                        selective_alternatives: alt_list,
                        else_statements,
                    },
                    select_sloc,
                )
            }
        })
    }

    /*
    -----------------------------
    -- 9.7.1  Selective Accept --
    -----------------------------

    --  Parsed by P_Select_Statement (9.7)

    ------------------
    -- 9.7.1  Guard --
    ------------------

    --  Parsed by P_Select_Statement (9.7)

    -------------------------------
    -- 9.7.1  Select Alternative --
    -------------------------------

    --  SELECT_ALTERNATIVE ::=
    --    ACCEPT_ALTERNATIVE
    --  | DELAY_ALTERNATIVE
    --  | TERMINATE_ALTERNATIVE

    --  Note: the guard preceding a select alternative is included as part
    --  of the node generated for a selective accept alternative.

    --  Error recovery: cannot raise Error_Resync

    -------------------------------
    -- 9.7.1  Accept Alternative --
    -------------------------------

    --  ACCEPT_ALTERNATIVE ::=
    --    ACCEPT_STATEMENT [SEQUENCE_OF_STATEMENTS]

    --  Error_Recovery: Cannot raise Error_Resync

    --  Note: the caller is responsible for setting the Pragmas_Before
    --  field of the returned N_Terminate_Alternative node.
    */
    // [x]
    pub fn accept_alternative(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let accept_alt_sloc = s.get_token_loc();
            let accept_statement = s.accept_statement();
            /*
            --  Note: the reason that we accept THEN ABORT as a terminator for
            --  the sequence of statements is for error recovery which allows
            --  for misuse of an accept statement as a triggering statememt.
            */
            let statements = s.sequence_of_statements(SSRec::ELTM_ORTM_TATM);
            s.new_node(
                AstNode::AcceptAlternative {
                    accept_statement,
                    statements,
                    // 以下为 default
                    condition: NodeId::EMPTY,
                },
                accept_alt_sloc,
            )
        })
    }

    /*
    ------------------------------
    -- 9.7.1  Delay Alternative --
    ------------------------------

    --  DELAY_ALTERNATIVE ::=
    --    DELAY_STATEMENT [SEQUENCE_OF_STATEMENTS]

    --  Error_Recovery: Cannot raise Error_Resync

    --  Note: the caller is responsible for setting the Pragmas_Before
    --  field of the returned N_Terminate_Alternative node.
    */
    // [x]
    pub fn delay_alternative(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let delay_alt_sloc = s.get_token_loc();
            let delay_statement = s.delay_statement();
            let statements = s.sequence_of_statements(SSRec::ELTM_ORTM_TATM);
            s.new_node(
                AstNode::DelayAlternative {
                    delay_statement,
                    statements,
                    // 以下为 default
                    condition: NodeId::EMPTY,
                },
                delay_alt_sloc,
            )
        })
    }

    /*
    ----------------------------------
    -- 9.7.1  Terminate Alternative --
    ----------------------------------

    --  TERMINATE_ALTERNATIVE ::= terminate;

    --  Error_Recovery: Cannot raise Error_Resync

    --  Note: the caller is responsible for setting the Pragmas_Before
    --  field of the returned N_Terminate_Alternative node.
    */
    // [x]
    pub fn terminate_alternative(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let terminate_node = s.new_node(
                AstNode::TerminateAlternative {
                    // 以下为 default
                    condition: NodeId::EMPTY,
                },
                s.get_token_loc(),
            );
            s.scan(); // 跳过 TERMINATE
            s.tf_semicolon(); // 检查 ;
            let pragmas = s.pragmas_opt();
            s.set_pragmas_after(terminate_node, pragmas);
            terminate_node
        })
    }

    /*
    -----------------------------
    -- 9.7.2  Timed Entry Call --
    -----------------------------

    --  Parsed by P_Select_Statement (9.7)

    -----------------------------------
    -- 9.7.2  Entry Call Alternative --
    -----------------------------------

    --  Parsed by P_Select_Statement (9.7)

    -----------------------------------
    -- 9.7.3  Conditional Entry Call --
    -----------------------------------

    --  Parsed by P_Select_Statement (9.7)

    --------------------------------
    -- 9.7.4  Asynchronous Select --
    --------------------------------

    --  Parsed by P_Select_Statement (9.7)

    -----------------------------------
    -- 9.7.4  Triggering Alternative --
    -----------------------------------

    --  Parsed by P_Select_Statement (9.7)

    ---------------------------------
    -- 9.7.4  Triggering Statement --
    ---------------------------------

    --  Parsed by P_Select_Statement (9.7)

    ---------------------------
    -- 9.7.4  Abortable Part --
    ---------------------------

    --  ABORTABLE_PART ::= SEQUENCE_OF_STATEMENTS

    --  The caller has verified that THEN ABORT is present, and Token is
    --  pointing to the ABORT on entry (or if not, then we have an error)

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn abortable_part(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let abortable_part_sloc = s.get_token_loc();
            s.t_abort(); // 检查 ABORT
            let statements = s.sequence_of_statements(SSRec::SREQ);
            s.new_node(AstNode::AbortablePart { statements }, abortable_part_sloc)
        })
    }

    /*
    --------------------------
    -- 9.8  Abort Statement --
    --------------------------

    --  ABORT_STATEMENT ::= abort task_NAME {, task_NAME};

    --  The caller has checked that the initial token is ABORT

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn abort_statement(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let abort_stmt_sloc = s.get_token_loc();
            s.scan(); // 跳过 ABORT
            let mut names = Vec::new();

            loop {
                names.push(s.name()?);
                if !matches!(s.get_token(), Token::Comma) {
                    break;
                }
                s.scan(); // 跳过 COMMA
            }

            s.tf_semicolon(); // 检查 ;
            Ok(s.new_node(AstNode::AbortStatement { names }, abort_stmt_sloc))
        })
    }
}
