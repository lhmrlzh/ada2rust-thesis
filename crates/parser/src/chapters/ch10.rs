use lexer::token::{Token, TokenKind};
use lexer::types::LINE_TERMINATOR;

use crate::chapters::ch6::PfRec;
use crate::common::NO_LOC;
use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::{AstNode, AstNodeKind};
use crate::parser::Parser;
use crate::scope::{SSEndType, Scope};

impl Parser {
    /*
    -------------------------
    -- 10.1.1  Compilation --
    -------------------------

    --  COMPILATION ::= {COMPILATION_UNIT}

    --  There is no specific parsing routine for a compilation, since we only
    --  permit a single compilation in a source file, so there is no explicit
    --  occurrence of compilations as such (our representation of a compilation
    --  is a series of separate source files).

    ------------------------------
    -- 10.1.1  Compilation unit --
    ------------------------------

    --  COMPILATION_UNIT ::=
    --    CONTEXT_CLAUSE LIBRARY_ITEM
    --  | CONTEXT_CLAUSE SUBUNIT

    --  LIBRARY_ITEM ::=
    --    [private] LIBRARY_UNIT_DECLARATION
    --  | LIBRARY_UNIT_BODY
    --  | [private] LIBRARY_UNIT_RENAMING_DECLARATION

    --  LIBRARY_UNIT_DECLARATION ::=
    --    SUBPROGRAM_DECLARATION | PACKAGE_DECLARATION
    --  | GENERIC_DECLARATION    | GENERIC_INSTANTIATION

    --  LIBRARY_UNIT_RENAMING_DECLARATION ::=
    --    PACKAGE_RENAMING_DECLARATION
    --  | GENERIC_RENAMING_DECLARATION
    --  | SUBPROGRAM_RENAMING_DECLARATION

    --  LIBRARY_UNIT_BODY ::= SUBPROGRAM_BODY | PACKAGE_BODY

    --  Error recovery: cannot raise Error_Resync. If an error occurs, tokens
    --  are skipped up to the next possible beginning of a compilation unit.

    --  Note: if only configuration pragmas are found, Empty is returned

    --  Note: in syntax-only mode, it is possible for P_Compilation_Unit
    --  to return strange things that are not really compilation units.
    --  This is done to help out gnatchop when it is faced with nonsense.
    */
    pub fn compilation_unit(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                s.num_library_units += 1;

                // NOTE: 逻辑修改，去除了list_units相关判断 [par-ch10.adb:135-139]
                let mut cunit_location = NO_LOC;
                let mut config_pragmas = Vec::new();

                // NOTE: 逻辑修改，暂时不考虑 sr_present，因为这个宏是 GNAT 的扩展 [par-ch10.adb:148-176]

                while matches!(s.get_token(), Token::Pragma) {
                    let scan_state = s.save_scan_state();
                    let (item, nodes_created) = s.scope_exec_without_commit(|s| s.pragma());
                    if item.is_error() {
                        s.restore_scan_state(scan_state);
                        break;
                    }
                    if let AstNode::Pragma { name, .. } = s.get_node(item).unwrap()
                        && !name.is_configuration_pragma_name()
                    {
                        s.remove_nodes_from_table(nodes_created);
                        s.restore_scan_state(scan_state);
                        break;
                    }
                    s.scope_commit_nodes(nodes_created);
                    config_pragmas.push(item);
                    cunit_location = s.set_location();
                }

                let mut comp_unit_sloc = NO_LOC;
                // NOTE: 逻辑修改，目前不支持多文件 [par-ch10.adb:208]
                let mut context_items = s.context_clause()?;
                let mut aux_decls_sloc = NO_LOC;

                if !config_pragmas.is_empty() {
                    if matches!(s.get_token(), Token::Eof) && context_items.is_empty() {
                        s.error_msg("cannot compile raw configuration pragmas".to_string());
                        return Err(ParseError::Fatal);
                    } else {
                        context_items.extend(config_pragmas);
                    }
                }

                let mut private_sloc = NO_LOC;
                let mut private_present = false;
                if matches!(s.get_token(), Token::Private) {
                    private_sloc = s.get_token_loc();
                    let scan_state = s.save_scan_state(); // 位于 PRIVATE
                    s.scan(); // 跳过 PRIVATE

                    match s.get_token() {
                        Token::Separate => s.error_msg("cannot have private subunits!".to_string()),
                        Token::Package => {
                            s.scan(); // 跳过 PACKAGE
                            if matches!(s.get_token(), Token::Body) {
                                s.restore_scan_state(scan_state); // 回到 PRIVATE
                                s.error_msg("cannot have private package body!".to_string());
                                s.scan(); // 跳过 PRIVATE
                            } else {
                                s.restore_scan_state(scan_state);
                                private_present = true;
                                s.scan(); // 跳过 PRIVATE
                            }
                        }
                        Token::Procedure | Token::Function | Token::Generic => private_present = true,
                        _ => {}
                    }
                }

                let mut cunit_error_flag = false;
                loop {
                    if s.get_token().is_token_class_cunit() && !matches!(s.get_token(), Token::With) {
                        break;
                    }
                    if [
                        TokenKind::Package,
                        TokenKind::Function,
                        TokenKind::Generic,
                        TokenKind::Separate,
                        TokenKind::Procedure,
                    ]
                    .into_iter()
                    .any(|t| s.bad_spelling_of(t))
                    {
                        break;
                    }
                    if matches!(s.get_token(), Token::Task | Token::Protected) {
                        break;
                    }

                    if matches!(s.get_token(), Token::With) {
                        s.error_msg("misplaced WITH".to_string());
                        context_items.extend(s.context_clause()?);
                    } else if s.bad_spelling_of(TokenKind::With) {
                        context_items.extend(s.context_clause()?);
                    } else {
                        // NOTE: 忽略了check_syntax的逻辑 [par-ch10.adb:302-304]
                        s.error_msg("compilation unit expected".to_string());
                        cunit_error_flag = true;
                        s.resync_cunit();

                        if matches!(s.get_token(), Token::Eof) {
                            s.scope_clean_up(); // 清理所有节点
                            return Ok(NodeId::ERROR);
                        }
                    }
                }

                let unit = match s.get_token() {
                    Token::Package => {
                        // NOTE: 此处暂时忽略 Get_Expected_Unit_Type 的逻辑 [par-ch10.adb:335-345]
                        s.package(PfRec::DECL_GINS_PBOD_RNAM)?
                    }
                    Token::Generic => s.generic()?,
                    Token::Separate => s.subunit()?,
                    Token::Procedure | Token::Function => {
                        let unit = s.subprogram(PfRec::DECL_GINS_PBOD_RNAM)?;
                        if s.sis_entry_active {
                            s.scope_stack.push(Scope {
                                etyp: SSEndType::Name,
                                sloc: s.sis_sloc,
                                ecol: s.sis_ecol,
                                lreq: false,
                                ..Default::default()
                            });
                            s.sis_entry_active = false;

                            if !s.sis_missing_semicolon_message.is_empty() {
                                s.set_error_msg(s.sis_missing_semicolon_message, "missing IS".to_string());
                            } else {
                                s.error_msg("\";\" should be IS".to_string());
                            }
                            if let AstNode::SubprogramDeclaration { specification } = s.get_node(unit).unwrap() {
                                *s.get_node_mut(unit).unwrap() = AstNode::SubprogramBody {
                                    specification: *specification,
                                    // 以下为默认
                                    declarations: Vec::new(),
                                    handled_statement_sequence: NodeId::EMPTY,
                                    bad_is_detected: false,
                                };
                                let (decls, handled_stmt_seq, bad_is) = s.decls_begin_end(unit);
                                if let AstNode::SubprogramBody {
                                    declarations,
                                    handled_statement_sequence,
                                    bad_is_detected,
                                    ..
                                } = s.get_node_mut(unit).unwrap()
                                {
                                    *declarations = decls;
                                    *handled_statement_sequence = handled_stmt_seq;
                                    *bad_is_detected = bad_is;
                                } else {
                                    unreachable!()
                                }
                            } else {
                                unreachable!("sis_entry_active时必然是subprogram_declaration");
                            }
                        } else if private_sloc != NO_LOC
                            && !matches!(
                                s.get_node(unit).unwrap(),
                                AstNode::FunctionInstantiation { .. }
                                    | AstNode::ProcedureInstantiation { .. }
                                    | AstNode::SubprogramRenamingDeclaration { .. }
                            )
                        {
                            s.error_msg("cannot have private subprogram body".to_string());
                        } else if let AstNode::AbstractSubprogramDeclaration { specification } =
                            s.get_node(unit).unwrap()
                        {
                            let specification = *specification;
                            *s.get_node_mut(unit).unwrap() = AstNode::SubprogramDeclaration { specification };
                            s.error_msg("compilation unit cannot be abstract subprogram".to_string());
                        }
                        unit
                    }
                    Token::Task => {
                        s.scan(); // 跳过 TASK
                        if matches!(s.get_token(), Token::Type) {
                            s.error_msg("task type cannot be used as compilation unit".to_string());
                        } else {
                            s.error_msg("task declaration cannot be used as compilation unit".to_string());
                        }

                        cunit_error_flag = true;
                        s.scope_clean_up(); // 清理所有节点
                        return Ok(NodeId::ERROR);
                    }
                    Token::Protected => {
                        s.scan(); // 跳过 PROTECTED

                        if matches!(s.get_token(), Token::Type) {
                            s.error_msg("protected type cannot be used as compilation unit".to_string());
                        } else {
                            s.error_msg("protected declaration cannot be used as compilation unit".to_string());
                        }

                        cunit_error_flag = true;
                        s.scope_clean_up(); // 清理所有节点
                        return Ok(NodeId::ERROR);
                    }
                    _ => unreachable!("前面已经确定了token范围如上"),
                };

                if matches!(
                    s.get_node(unit).unwrap(),
                    AstNode::SubprogramBodyStub { .. } | AstNode::PackageBodyStub { .. }
                ) {
                    cunit_error_flag = true;
                    s.scope_clean_up(); // 清理所有节点
                    return Ok(NodeId::ERROR);
                }

                let mut unit_node = unit;
                if !unit_node.is_error() {
                    if let AstNode::Subunit { proper_body, .. } = s.get_node(unit_node).unwrap() {
                        unit_node = *proper_body;
                    }

                    if let AstNode::GenericPackageDeclaration { specification, .. }
                    | AstNode::GenericSubprogramDeclaration { specification, .. } = s.get_node(unit_node).unwrap()
                    {
                        unit_node = *specification;
                    }

                    if let AstNode::PackageDeclaration { specification }
                    | AstNode::SubprogramDeclaration { specification }
                    | AstNode::SubprogramBody { specification, .. }
                    | AstNode::SubprogramRenamingDeclaration { specification, .. } = s.get_node(unit_node).unwrap()
                    {
                        unit_node = *specification;
                    }
                    // NOTE：暂时忽略后续的设置逻辑 [par-ch10.adb:523-349]
                } else {
                    cunit_error_flag = true;
                    // TODO: Set_Fatal_Error (Current_Source_Unit); 因为暂时不做多文件，先这样
                }

                s.sis_entry_active = false;

                let mut pragmas_after = Vec::new();
                while matches!(s.get_token(), Token::Pragma) {
                    pragmas_after.push(s.pragma());
                }
                let aux_decls_node = s.new_node(AstNode::CompilationUnitAux, aux_decls_sloc);
                s.set_pragmas_after(aux_decls_node, pragmas_after);

                if !matches!(s.get_token(), Token::Eof) {
                    // NOTE: 忽略了一系列检查逻辑 [par-ch10.adb:653-699]
                    while !matches!(s.get_token(), Token::Eof) {
                        s.scan(); // 跳过所有 junk
                    }
                    s.scope_clean_up();
                    Ok(NodeId::ERROR)
                } else {
                    Ok(s.new_node(
                        AstNode::CompilationUnit {
                            context_items,
                            unit,
                            aux_decls_node,
                            private_present,
                        },
                        comp_unit_sloc,
                    ))
                }
            },
            |s, err| {
                match err {
                    ParseError::Resync => {
                        // TODO: Set_Fatal_Error (Current_Source_Unit); 因为暂时不做多文件，先这样
                        NodeId::ERROR
                    }
                    _ => panic!("Fatal Error!"),
                }
            },
        )
    }

    /*
    --------------------------
    -- 10.1.1  Library Item --
    --------------------------

    --  Parsed by P_Compilation_Unit (10.1.1)

    --------------------------------------
    -- 10.1.1  Library Unit Declaration --
    --------------------------------------

    --  Parsed by P_Compilation_Unit (10.1.1)

    ------------------------------------------------
    -- 10.1.1  Library Unit Renaming Declaration  --
    ------------------------------------------------

    --  Parsed by P_Compilation_Unit (10.1.1)

    -------------------------------
    -- 10.1.1  Library Unit Body --
    -------------------------------

    --  Parsed by P_Compilation_Unit (10.1.1)

    ------------------------------
    -- 10.1.1  Parent Unit Name --
    ------------------------------

    --  Parsed (as a name) by its parent construct

    ----------------------------
    -- 10.1.2  Context Clause --
    ----------------------------

    --  CONTEXT_CLAUSE ::= {CONTEXT_ITEM}

    --  CONTEXT_ITEM ::= WITH_CLAUSE | USE_CLAUSE

    --  WITH_CLAUSE ::= with library_unit_NAME {,library_unit_NAME};

    --  Error recovery: Cannot raise Error_Resync
    */
    pub fn context_clause(&mut self) -> Result<Vec<NodeId>, ParseError> {
        self.scope_exec_throw(|s| {
            let mut item_list = Vec::new();

            loop {
                s.pragmas_opt_append(&mut item_list);
                match s.get_token() {
                    Token::With => {
                        s.scan(); // 跳过 WITH
                        loop {
                            let with_sloc = s.get_token_loc();
                            let name = s.qualified_simple_name();
                            item_list.push(s.new_node(AstNode::WithClause { name }, with_sloc));
                            if !matches!(s.get_token(), Token::Comma) {
                                break;
                            }

                            let scan_state = s.save_scan_state(); // 位于 ,
                            s.scan(); // 跳过 ,

                            // 这是为了检查是否缺少了 ;
                            if s.get_token().is_token_class_cunit()
                                || matches!(s.get_token(), Token::Use | Token::Pragma)
                            {
                                s.restore_scan_state(scan_state);
                                break;
                            }
                        }
                        s.tf_semicolon(); // 检查 ;
                    }
                    Token::Use => item_list.push(s.use_clause()?),
                    _ => break,
                }
            }

            Ok(item_list)
        })
    }

    /*
    --------------------------
    -- 10.1.2  Context Item --
    --------------------------

    --  Parsed by P_Context_Clause (10.1.2)

    -------------------------
    -- 10.1.2  With Clause --
    -------------------------

    --  Parsed by P_Context_Clause (10.1.2)

    -----------------------
    -- 10.1.3  Body Stub --
    -----------------------

    --  Subprogram stub parsed by P_Subprogram (6.1)
    --  Package stub parsed by P_Package (7.1)
    --  Task stub parsed by P_Task (9.1)
    --  Protected stub parsed by P_Protected (9.4)

    ----------------------------------
    -- 10.1.3  Subprogram Body Stub --
    ----------------------------------

    --  Parsed by P_Subprogram (6.1)

    -------------------------------
    -- 10.1.3  Package Body Stub --
    -------------------------------

    --  Parsed by P_Package (7.1)

    ----------------------------
    -- 10.1.3  Task Body Stub --
    ----------------------------

    --  Parsed by P_Task (9.1)

    ---------------------------------
    -- 10.1.3  Protected Body Stub --
    ---------------------------------

    --  Parsed by P_Protected (9.4)

    ---------------------
    -- 10.1.3  Subunit --
    ---------------------

    --  SUBUNIT ::= separate (PARENT_UNIT_NAME) PROPER_BODY

    --  PARENT_UNIT_NAME ::= NAME

    --  The caller has checked that the initial token is SEPARATE

    --  Error recovery: cannot raise Error_Resync
    */
    pub fn subunit(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let subunit_sloc = s.get_token_loc();
            s.scan(); // 跳过 SEPARATE

            s.t_left_paren(); // 检查 (
            let name = s.qualified_simple_name();
            s.t_right_paren(); // 检查 )

            if matches!(s.get_token(), Token::Semicolon) {
                s.error_msg("unexpected semicolon ignored".to_string());
                s.scan(); // 跳过 ;
            }

            let body_node = match s.get_token() {
                Token::Function | Token::Procedure => s.subprogram(PfRec::PBOD)?,
                Token::Package => s.package(PfRec::PBOD)?,
                Token::Protected => {
                    s.scan(); // 跳过 PROTECTED
                    if matches!(s.get_token(), Token::Body) {
                        s.protected()?
                    } else {
                        s.error_msg("BODY expected".to_string());
                        s.scope_clean_up(); // 清理所有节点
                        return Ok(NodeId::ERROR);
                    }
                }
                Token::Task => {
                    s.scan(); // 跳过 TASK
                    if matches!(s.get_token(), Token::Body) {
                        s.task()?
                    } else {
                        s.error_msg("BODY expected".to_string());
                        s.scope_clean_up(); // 清理所有节点
                        return Ok(NodeId::ERROR);
                    }
                }
                _ => {
                    s.error_msg("proper body expected".to_string());
                    s.scope_clean_up(); // 清理所有节点
                    return Ok(NodeId::ERROR);
                }
            };

            Ok(s.new_node(
                AstNode::Subunit {
                    name,
                    proper_body: body_node,
                },
                subunit_sloc,
            ))
        })
    }

    /// The current compilation unit starts with Token at Token_Ptr. This
    /// function determines the corresponding source location for the start
    /// of the unit, including any preceding comment lines.
    fn set_location(&mut self) -> usize {
        if matches!(self.get_token(), Token::Pragma) {
            let scan_state = self.save_scan_state();
            self.scan(); // 跳过 PRAGMA

            if matches!(self.get_token(), Token::Identifier(_)) {
                self.restore_scan_state(scan_state);
                return self.get_token_loc();
            }
            self.restore_scan_state(scan_state);
        }

        if matches!(self.get_prev_token(), Token::NoToken) {
            // NOTE：逻辑修改，目前不支持多文件 [par-ch10.adb:1086]
            0
        } else {
            let mut loc = self.get_prev_token_loc();
            while loc != self.get_token_loc() {
                if LINE_TERMINATOR.contains(&self.get_source()[loc])
                    && self.get_lexer_mut().skip_line_terminators(&mut loc)
                {
                    break;
                }
                loc += 1;
            }
            loc
        }
    }
}
