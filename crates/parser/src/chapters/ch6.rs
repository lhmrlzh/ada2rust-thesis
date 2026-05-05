use lexer::lexer::ScanState;
use lexer::token::{Token, TokenKind};

use crate::error::ParseError;
use crate::mem::{ErrorMsgId, NodeId};
use crate::node::{AstNode, Mode};
use crate::parser::Parser;
use crate::scope::{SSEndType, Scope};
use crate::utils::IdCheck;

#[derive(PartialEq, Eq)]
pub struct PfRec {
    pub(crate) spcn: bool, // True if specification OK
    pub(crate) decl: bool, // True if declaration OK
    pub(crate) gins: bool, // True if generic instantiation OK
    pub(crate) pbod: bool, // True if proper body OK
    pub(crate) rnam: bool, // True if renaming declaration OK
    pub(crate) stub: bool, // True if body stub OK
    pub(crate) fil1: bool, // Filler to fill to 8 bits
    pub(crate) fil2: bool, // Filler to fill to 8 bits
}

impl PfRec {
    pub const DECL_GINS_PBOD_RNAM_STUB: Self = Self::make(0b00111110);
    pub const DECL: Self = Self::make(0b00000010);
    pub const DECL_GINS_PBOD_RNAM: Self = Self::make(0b00011110);
    pub const DECL_PBOD: Self = Self::make(0b00001010);
    pub const PBOD: Self = Self::make(0b00001000);
    pub const SPCN: Self = Self::make(0b00000001);

    #[inline]
    const fn make(flags: u8) -> Self {
        PfRec {
            spcn: (flags & 0b1) != 0,
            decl: (flags & 0b10) != 0,
            gins: (flags & 0b100) != 0,
            pbod: (flags & 0b1000) != 0,
            rnam: (flags & 0b10000) != 0,
            stub: (flags & 0b100000) != 0,
            fil1: (flags & 0b1000000) != 0,
            fil2: (flags & 0b10000000) != 0,
        }
    }
}

impl Parser {
    /*
    --  Check for common error of junk semicolon before RETURN keyword of
    --  function specification. If present, skip over it with appropriate
    --  error message, leaving Scan_Ptr pointing to the RETURN after. This
    --  routine also deals with a possibly misspelled version of Return.
    */
    // [x]
    pub fn check_junk_semicolon_before_return(&mut self) {
        if matches!(self.get_token(), Token::Semicolon) {
            let scan_state = self.save_scan_state(); // 位于 ;
            self.scan(); // 跳过 ;
            if matches!(self.get_token(), Token::Return) {
                self.error_msg("Unexpected semicolon ignored".to_string());
            } else {
                self.restore_scan_state(scan_state);
            }
        } else if self.bad_spelling_of(TokenKind::Return) {
            // 检查是否有拼写错误
        }
    }

    /*
    -----------------------------------------------------
    -- 6.1  Subprogram (Also 6.3, 8.5.4, 10.1.3, 12.3) --
    -----------------------------------------------------

    --  This routine scans out a subprogram declaration, subprogram body,
    --  subprogram renaming declaration or subprogram generic instantiation.

    --  SUBPROGRAM_DECLARATION ::= SUBPROGRAM_SPECIFICATION;

    --  ABSTRACT_SUBPROGRAM_DECLARATION ::=
    --    SUBPROGRAM_SPECIFICATION is abstract;

    --  SUBPROGRAM_SPECIFICATION ::=
    --      procedure DEFINING_PROGRAM_UNIT_NAME PARAMETER_PROFILE
    --    | function DEFINING_DESIGNATOR PARAMETER_AND_RESULT_PROFILE

    --  PARAMETER_PROFILE ::= [FORMAL_PART]

    --  PARAMETER_AND_RESULT_PROFILE ::= [FORMAL_PART] return SUBTYPE_MARK

    --  SUBPROGRAM_BODY ::=
    --    SUBPROGRAM_SPECIFICATION is
    --      DECLARATIVE_PART
    --    begin
    --      HANDLED_SEQUENCE_OF_STATEMENTS
    --    end [DESIGNATOR];

    --  SUBPROGRAM_RENAMING_DECLARATION ::=
    --    SUBPROGRAM_SPECIFICATION renames callable_entity_NAME;

    --  SUBPROGRAM_BODY_STUB ::=
    --    SUBPROGRAM_SPECIFICATION is separate;

    --  GENERIC_INSTANTIATION ::=
    --    package DEFINING_PROGRAM_UNIT_NAME is
    --      new generic_procedure_NAME [GENERIC_ACTUAL_PART]; (在ch7.rs解析)
    --  | procedure DEFINING_PROGRAM_UNIT_NAME is
    --      new generic_procedure_NAME [GENERIC_ACTUAL_PART];
    --  | function DEFINING_DESIGNATOR is
    --      new generic_function_NAME [GENERIC_ACTUAL_PART];

    --  The value in Pf_Flags indicates which of these possible declarations
    --  is acceptable to the caller:

    --    Pf_Flags.Decl                 Set if declaration OK
    --    Pf_Flags.Gins                 Set if generic instantiation OK
    --    Pf_Flags.Pbod                 Set if proper body OK
    --    Pf_Flags.Rnam                 Set if renaming declaration OK
    --    Pf_Flags.Stub                 Set if body stub OK

    --  If an inappropriate form is encountered, it is scanned out but an
    --  error message indicating that it is appearing in an inappropriate
    --  context is issued. The only possible values for Pf_Flags are those
    --  defined as constants in the Par package.

    --  The caller has checked that the initial token is FUNCTION or PROCEDURE

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn subprogram(&mut self, pf_flags: PfRec) -> Result<NodeId, ParseError> {
        let res = self.scope_exec_throw(|s| {
            let mut fproc_sloc = s.get_token_loc();
            let mut scan_decl = false;
            let mut scan_body = false;
            s.sis_entry_active = false;
            s.sis_missing_semicolon_message = ErrorMsgId::EMPTY;
            s.scope_stack.push(Scope {
                sloc: fproc_sloc,
                etyp: SSEndType::Name,
                ecol: s.get_start_column(),
                lreq: false,
                ..Default::default()
            });

            let mut is_func = matches!(s.get_token(), Token::Function);
            s.scan(); // 跳过 FUNCTION 或者 PROCEDURE
            s.ignore(TokenKind::Type);
            s.ignore(TokenKind::Body);

            let name_node = if is_func {
                let node = s.defining_designator();

                if let AstNode::DefiningOperatorSymbol(_) = s.get_node(node).unwrap()
                    && s.scope_stack.len() == 1
                {
                    s.error_msg("operator symbol not allowed at library level".to_string());

                    // TBD：此处忽略了 entity 逻辑 [par-ch6.adb:170-186]
                }

                node
            } else {
                s.defining_program_unit_name()
            };

            s.scope_stack.top_mut().unwrap().labl = name_node;

            if matches!(s.get_token(), Token::Colon) {
                s.error_msg("redundant colon ignored".to_string());
                s.scan(); // 跳过 :
            }

            if matches!(s.get_token(), Token::Is) {
                let scan_state = s.save_scan_state(); // 位于 IS
                s.t_is(); // 检查 IS

                if matches!(s.get_token(), Token::New) {
                    if !pf_flags.gins {
                        s.error_msg("generic instantation not allowed here!".to_string());
                    }

                    s.scan(); // 跳过 NEW

                    if is_func {
                        let name = s.function_name();
                        let generic_associations = s.generic_actual_part_opt();
                        s.scope_stack.pop(); // 清理域栈顶
                        return Ok(s.new_node(
                            AstNode::FunctionInstantiation {
                                defining_unit_name: name_node,
                                name,
                                generic_associations,
                            },
                            fproc_sloc,
                        ));
                    } else {
                        let name = s.qualified_simple_name();
                        let generic_associations = s.generic_actual_part_opt();
                        s.scope_stack.pop(); // 清理域栈顶
                        return Ok(s.new_node(
                            AstNode::ProcedureInstantiation {
                                defining_unit_name: name_node,
                                name,
                                generic_associations,
                            },
                            fproc_sloc,
                        ));
                    };
                } else {
                    s.restore_scan_state(scan_state);
                }
            }

            let fpart_sloc = s.get_token_loc();
            let _ = s.bad_spelling_of(TokenKind::Return); // 检查 RETURN 的拼写错误

            let mut specification_node = NodeId::EMPTY;
            if let Some(node) = s.scope_exec_throw(|s| {
                let fpart_list = if matches!(s.get_token(), Token::Identifier(_)) && !s.token_is_at_start_of_line() {
                    // 此时缺少一个 ( , 为一个明显的错误情况
                    s.t_left_paren(); // 检查 ( , 提供错误信息
                    let list = s.formal_part();
                    list
                } else {
                    s.parameter_profile()
                };

                s.check_junk_semicolon_before_return();
                let return_node = if matches!(s.get_token(), Token::Return) {
                    if !is_func {
                        s.error_msg("PROCEDURE should be FUNCTION".to_string());
                        is_func = true;
                    }

                    s.scan(); // 跳过 RETURN
                    let node = s.subtype_mark();
                    let _ = s.no_constraint()?;
                    node
                } else {
                    if is_func {
                        s.ignore(TokenKind::RightParen);
                        s.tf_return(); // 检查 RETURN
                    }
                    NodeId::ERROR
                };

                specification_node = if is_func {
                    s.new_node(
                        AstNode::FunctionSpecification {
                            defining_unit_name: name_node,
                            parameter_specifications: fpart_list,
                            subtype_mark: return_node,
                        },
                        fproc_sloc,
                    )
                } else {
                    s.new_node(
                        AstNode::ProcedureSpecification {
                            defining_unit_name: name_node,
                            parameter_specifications: fpart_list,
                        },
                        fproc_sloc,
                    )
                };

                if matches!(s.get_token(), Token::When) {
                    if is_func {
                        s.error_msg("barrier not allowed on function, only on entry".to_string());
                    } else {
                        s.error_msg("barrier not allowed on procedure, only on entry".to_string());
                    }

                    s.scan(); // 跳过 WHEN
                    s.scope_exec(|s| {
                        let _junk = s.expression();
                        s.scope_clean_up();
                    });
                }

                if matches!(s.get_token(), Token::Semicolon) {
                    // 此时可能为 decl 或者错写的 body
                    if !pf_flags.decl {
                        s.t_is(); // 检查 IS
                    }

                    s.scan(); // 跳过 ;

                    if matches!(s.get_token(), Token::Is) {
                        s.error_msg("unexpected semicolon ignored".to_string());
                        s.t_is(); // 检查 IS
                        scan_body = true;
                    } else if matches!(s.get_token(), Token::Begin)
                        && s.get_start_column() >= s.scope_stack.top().unwrap().ecol
                    {
                        s.error_msg("\";\" should be IS!".to_string());
                        scan_body = true;
                    } else {
                        scan_decl = true;
                    }
                    Ok(None)
                } else {
                    let _ = s.bad_spelling_of(TokenKind::Renames); // 检查 RENAMES 拼写错误

                    match s.get_token() {
                        Token::Renames => {
                            if !pf_flags.rnam {
                                s.error_msg("renaming declaration not allowed here!".to_string());
                            }

                            let rename_sloc = s.get_token_loc();
                            s.scan(); // 跳过 RENAMES
                            let name = s.name()?;
                            s.tf_semicolon(); // 检查 ;
                            Ok(Some(s.new_node(
                                AstNode::SubprogramRenamingDeclaration {
                                    name,
                                    specification: specification_node,
                                },
                                rename_sloc,
                            )))
                        }
                        Token::Is => {
                            s.t_is(); // 检查 IS

                            if matches!(s.get_token(), Token::Box) {
                                s.error_msg("ABSTRACT expected".to_string());
                                *s.get_token_mut() = Token::Abstract;
                            }

                            match s.get_token() {
                                Token::Abstract => {
                                    let absdec_sloc = s.get_token_loc();
                                    s.scan(); // 跳过 ABSTRACT
                                    s.tf_semicolon(); // 检查 ;
                                    Ok(Some(s.new_node(
                                        AstNode::AbstractSubprogramDeclaration {
                                            specification: specification_node,
                                        },
                                        absdec_sloc,
                                    )))
                                }
                                Token::New => {
                                    s.error_msg("formal part not allowed in instantiation".to_string());
                                    s.scope_clean_up(); // 清除前面扫出的节点
                                    s.scan(); // 跳过 NEW

                                    let name = s.name()?;
                                    let generic_associations = s.generic_actual_part_opt();
                                    s.tf_semicolon(); // 检查 ;
                                    let inst_node = if is_func {
                                        s.new_node(
                                            AstNode::FunctionInstantiation {
                                                defining_unit_name: name_node,
                                                name,
                                                generic_associations,
                                            },
                                            fproc_sloc,
                                        )
                                    } else {
                                        s.new_node(
                                            AstNode::ProcedureInstantiation {
                                                defining_unit_name: name_node,
                                                name,
                                                generic_associations,
                                            },
                                            fproc_sloc,
                                        )
                                    };
                                    Ok(Some(inst_node))
                                }
                                _ => {
                                    scan_body = true;
                                    Ok(None)
                                }
                            }
                        }
                        _ => {
                            s.error_msg("missing \";\"".to_string());
                            scan_decl = true;
                            Ok(None)
                        }
                    }
                }
            })? {
                s.scope_stack.pop(); // 清理域栈顶
                return Ok(node);
            }

            if scan_decl {
                let decl_node = s.new_node(
                    AstNode::SubprogramDeclaration {
                        specification: specification_node,
                    },
                    s.get_sloc(specification_node),
                );

                // 此时传入的flag指导扫描 body 部分，但却扫到了 ;
                if pf_flags.pbod {
                    s.sis_labl = s.scope_stack.top().unwrap().labl;
                    s.sis_sloc = s.scope_stack.top().unwrap().sloc;
                    s.sis_ecol = s.scope_stack.top().unwrap().ecol;
                    s.sis_declaration_node = decl_node;
                    s.sis_semicolon_sloc = s.get_prev_token_loc();
                    s.sis_entry_active = true;
                }

                s.scope_stack.pop(); // 清理域栈顶
                return Ok(decl_node);
            }

            if scan_body {
                if !pf_flags.pbod {
                    s.error_msg("subprogram body not allowed here!".to_string());
                }

                if s.separate_present() {
                    if !pf_flags.stub {
                        s.error_msg("body stub not allowed here!".to_string());
                    }

                    if matches!(s.get_node(name_node).unwrap(), AstNode::DefiningOperatorSymbol(_)) {
                        s.error_msg("operator symbol cannot be used as subunit name".to_string());
                    }

                    s.scan(); // 跳过 SEPARATE
                    s.tf_semicolon(); // 检查 ;
                    s.scope_stack.pop(); // 清理域栈顶
                    return Ok(s.new_node(
                        AstNode::SubprogramBodyStub {
                            specification: specification_node,
                        },
                        s.get_sloc(specification_node),
                    ));
                } else {
                    if (s.get_token().is_token_class_declk() || matches!(s.get_token(), Token::Identifier(_)))
                        && s.get_start_column() <= s.scope_stack.top().unwrap().ecol
                        && s.scope_stack.len() != 1
                    {
                        s.scope_stack.top_mut().unwrap().etyp = SSEndType::SuspiciousIs;
                        s.scope_stack.top_mut().unwrap().s_is = s.get_prev_token_loc();
                    }

                    let body_node = s.new_node(
                        AstNode::SubprogramBody {
                            specification: specification_node,
                            // 以下为 default
                            declarations: Vec::new(),
                            handled_statement_sequence: NodeId::EMPTY,
                            bad_is_detected: false,
                        },
                        s.get_sloc(specification_node),
                    );

                    let (decls, handled_stmt_seq, bad_is) = s.decls_begin_end(body_node);
                    if let AstNode::SubprogramBody {
                        declarations,
                        handled_statement_sequence,
                        bad_is_detected, // 这部分后续可能会加上
                        ..
                    } = s.get_node_mut(body_node).unwrap()
                    {
                        *declarations = decls;
                        *handled_statement_sequence = handled_stmt_seq;
                        *bad_is_detected = bad_is;
                    } else {
                        unreachable!()
                    }

                    return Ok(body_node);
                }
            }

            unreachable!();
        });
        match res {
            Ok(_) => res,
            Err(ParseError::Resync) => {
                self.scope_stack.pop(); // 清理没有清空的栈顶域结构
                res
            }
            _ => unreachable!(),
        }
    }

    /*
    ---------------------------------
    -- 6.1  Subprogram Declaration --
    ---------------------------------

    --  Parsed by P_Subprogram (6.1)

    ------------------------------------------
    -- 6.1  Abstract Subprogram Declaration --
    ------------------------------------------

    --  Parsed by P_Subprogram (6.1)

    -----------------------------------
    -- 6.1  Subprogram Specification --
    -----------------------------------

    --  SUBPROGRAM_SPECIFICATION ::=
    --      procedure DEFINING_PROGRAM_UNIT_NAME PARAMETER_PROFILE
    --    | function DEFINING_DESIGNATOR PARAMETER_AND_RESULT_PROFILE

    --  PARAMETER_PROFILE ::= [FORMAL_PART]

    --  PARAMETER_AND_RESULT_PROFILE ::= [FORMAL_PART] return SUBTYPE_MARK

    --  Subprogram specifications that appear in subprogram declarations
    --  are parsed by P_Subprogram (6.1). This routine is used in other
    --  contexts where subprogram specifications occur.

    --  Note: this routine does not affect the scope stack in any way

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn subprogram_specification(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            match s.get_token() {
                Token::Function => {
                    let func_sloc = s.get_token_loc();
                    s.scan(); // 跳过 FUNCTION
                    s.ignore(TokenKind::Body);
                    let defining_unit_name = s.defining_designator();
                    let parameter_specifications = s.parameter_profile();
                    s.check_junk_semicolon_before_return();
                    s.tf_return(); // 检查 RETURN
                    let subtype_mark = s.subtype_mark();
                    let _ = s.no_constraint()?;
                    Ok(s.new_node(
                        AstNode::FunctionSpecification {
                            defining_unit_name,
                            parameter_specifications,
                            subtype_mark,
                        },
                        func_sloc,
                    ))
                }
                Token::Procedure => {
                    let proc_sloc = s.get_token_loc();
                    s.scan(); // 跳过 PROCEDURE
                    s.ignore(TokenKind::Body);
                    let defining_unit_name = s.defining_designator();
                    let parameter_specifications = s.parameter_profile();
                    Ok(s.new_node(
                        AstNode::ProcedureSpecification {
                            defining_unit_name,
                            parameter_specifications,
                        },
                        proc_sloc,
                    ))
                }
                _ => {
                    s.error_msg("subprogram specification expected".to_string());
                    Err(ParseError::Resync)
                }
            }
        })
    }

    /*
    ---------------------
    -- 6.1  Designator --
    ---------------------

    --  DESIGNATOR ::=
    --    [PARENT_UNIT_NAME .] IDENTIFIER | OPERATOR_SYMBOL

    --  The caller has checked that the initial token is an identifier,
    --  operator symbol, or string literal. Note that we don't bother to
    --  do much error diagnosis in this routine, since it is only used for
    --  the label on END lines, and the routines in package Par.Endh will
    --  check that the label is appropriate.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn designator(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                let mut ident_node = s.new_node(AstNode::from_token(s.get_token()), s.get_token_loc());
                s.scan(); // 跳过 token

                if matches!(s.get_prev_token(), Token::OperatorSymbol(_) | Token::StringLiteral(_)) || !s.real_dot() {
                    Ok(ident_node)
                } else {
                    loop {
                        let name_sloc = s.get_prev_token_loc();
                        let selector_name = s.identifier(IdCheck::None)?;
                        ident_node = s.new_node(
                            AstNode::SelectedComponent {
                                prefix: ident_node,
                                selector_name,
                            },
                            name_sloc,
                        );
                        if !s.real_dot() {
                            break;
                        }
                    }

                    // 重构组件为 parent_unit_name . identifer 的形式
                    if let AstNode::SelectedComponent { prefix, selector_name } = s.get_node_mut(ident_node).unwrap() {
                        *s.get_node_mut(ident_node).unwrap() = AstNode::Designator {
                            name: *prefix,
                            identifier: *selector_name,
                        };
                        Ok(ident_node)
                    } else {
                        unreachable!()
                    }
                }
            },
            |s, err| match err {
                ParseError::Resync => {
                    while matches!(s.get_token(), Token::Dot | Token::Identifier(_)) {
                        s.scan();
                    }
                    NodeId::ERROR
                }
                _ => unreachable!(),
            },
        )
    }

    /*
    --  Tests if a current token is an interesting period, i.e. is followed
    --  by an identifier or operator symbol or string literal. If not, it is
    --  probably just incorrect punctuation to be caught by our caller. Note
    --  that the case of an operator symbol or string literal is also an
    --  error, but that is an error that we catch here. If the result is
    --  True, a real dot has been scanned and we are positioned past it,
    --  if the result is False, the scan position is unchanged.
    */
    // [x]
    fn real_dot(&mut self) -> bool {
        match self.get_token() {
            Token::Dot => {
                let scan_state = self.save_scan_state();
                self.scan(); // 跳过 DOT

                if matches!(
                    self.get_token(),
                    Token::Identifier(_) | Token::OperatorSymbol(_) | Token::StringLiteral(_)
                ) {
                    true
                } else {
                    self.restore_scan_state(scan_state);
                    false
                }
            }
            _ => false,
        }
    }

    /*
    ------------------------------
    -- 6.1  Defining Designator --
    ------------------------------

    --  DEFINING_DESIGNATOR ::=
    --    DEFINING_PROGRAM_UNIT_NAME | DEFINING_OPERATOR_SYMBOL

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn defining_designator(&mut self) -> NodeId {
        match self.get_token() {
            Token::OperatorSymbol(_) => self.defining_operator_symbol(),
            Token::StringLiteral(_) => {
                self.error_msg("invalid operator name".to_string());
                self.scan(); // 跳过 junk
                NodeId::ERROR
            }
            _ => self.defining_program_unit_name(),
        }
    }

    /*
    -------------------------------------
    -- 6.1  Defining Program Unit Name --
    -------------------------------------

    --  DEFINING_PROGRAM_UNIT_NAME ::=
    --    [PARENT_UNIT_NAME .] DEFINING_IDENTIFIER

    --  Note: PARENT_UNIT_NAME may be present only in 95 mode at the outer level

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn defining_program_unit_name(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                // NOTE: 这里忽略了大小写的检查，我不打算支持这个功能 [par-ch6.adb:716-720]
                let mut ident_node = s.identifier(IdCheck::Dot)?;
                s.merge_identifier(ident_node, TokenKind::Return);

                if !matches!(s.get_token(), Token::Dot) {
                    if let AstNode::Identifier(name) = s.get_node_mut(ident_node).unwrap() {
                        *s.get_node_mut(ident_node).unwrap() = AstNode::DefiningIdentifier(std::mem::take(name));
                    } else {
                        unreachable!()
                    }
                    Ok(ident_node)
                } else {
                    if s.scope_stack.len() > 1 {
                        s.error_msg("child unit allowed only at library level".to_string());
                        return Err(ParseError::Resync);
                    }

                    while matches!(s.get_token(), Token::Dot) {
                        let name_sloc = s.get_token_loc();
                        s.scan(); // 跳过 .
                        let selector_name = s.identifier(IdCheck::Dot)?;
                        ident_node = s.new_node(
                            AstNode::SelectedComponent {
                                prefix: ident_node,
                                selector_name,
                            },
                            name_sloc,
                        );
                    }

                    if let AstNode::SelectedComponent { prefix, selector_name } = s.get_node_mut(ident_node).unwrap() {
                        let prefix = *prefix;
                        let selector_name = *selector_name;
                        if let AstNode::Identifier(name) = s.get_node_mut(selector_name).unwrap() {
                            let name = std::mem::take(name);
                            *s.get_node_mut(selector_name).unwrap() = AstNode::DefiningIdentifier(name);
                        } else {
                            unreachable!();
                        }

                        *s.get_node_mut(ident_node).unwrap() = AstNode::DefiningProgramUnitName {
                            name: prefix,
                            defining_identifier: selector_name,
                        }
                    } else {
                        unreachable!();
                    }

                    Ok(ident_node)
                }
            },
            |s, err| match err {
                ParseError::Resync => {
                    while matches!(s.get_token(), Token::Dot | Token::Identifier(_)) {
                        s.scan();
                    }

                    NodeId::ERROR
                }
                _ => unreachable!(),
            },
        )
    }

    /*
    --------------------------
    -- 6.1  Operator Symbol --
    --------------------------

    --  OPERATOR_SYMBOL ::= STRING_LITERAL

    --  Operator symbol is returned by the scanner as Tok_Operator_Symbol

    -----------------------------------
    -- 6.1  Defining Operator Symbol --
    -----------------------------------

    --  DEFINING_OPERATOR_SYMBOL ::= OPERATOR_SYMBOL

    --  The caller has checked that the initial symbol is an operator symbol
    */
    // [x]
    pub fn defining_operator_symbol(&mut self) -> NodeId {
        self.scope_exec(|s| {
            if let Token::OperatorSymbol(op_kind) = s.get_token() {
                let node = s.new_node(AstNode::DefiningOperatorSymbol(*op_kind), s.get_token_loc());
                s.scan(); // 跳过 operator_symbol
                node
            } else {
                unreachable!()
            }
        })
    }

    /*
    ----------------------------
    -- 6.1  Parameter_Profile --
    ----------------------------

    --  PARAMETER_PROFILE ::= [FORMAL_PART]

    --  Empty is returned if no formal part is present

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn parameter_profile(&mut self) -> Vec<NodeId> {
        if matches!(self.get_token(), Token::LeftParen) {
            self.scan(); // 跳过 (
            self.formal_part()
        } else {
            Vec::new()
        }
    }

    /*
    ---------------------------------------
    -- 6.1  Parameter And Result Profile --
    ---------------------------------------

    --  Parsed by its parent construct, which uses P_Parameter_Profile to
    --  parse the parameters, and P_Subtype_Mark to parse the return type.

    ----------------------
    -- 6.1  Formal part --
    ----------------------

    --  FORMAL_PART ::= (PARAMETER_SPECIFICATION {; PARAMETER_SPECIFICATION})

    --  PARAMETER_SPECIFICATION ::=
    --    DEFINING_IDENTIFIER_LIST : MODE SUBTYPE_MARK
    --      [:= DEFAULT_EXPRESSION]
    --  | DEFINING_IDENTIFIER_LIST : ACCESS_DEFINITION
    --      [:= DEFAULT_EXPRESSION]

    --  This scans the construct Formal_Part. The caller has already checked
    --  that the initial token is a left parenthesis, and skipped past it, so
    --  that on entry Token is the first token following the left parenthesis.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_part(&mut self) -> Vec<NodeId> {
        self.scope_exec(|s| {
            let mut specification_list = Vec::new();
            'specification_loop: loop {
                s.scope_exec_with_handler(
                    |s| {
                        if matches!(s.get_token(), Token::Pragma) {
                            s.pragmas_misplaced();
                        }
                        s.ignore(TokenKind::LeftParen); // 调用者已经吃掉了 (

                        let ident_sloc = s.get_token_loc();
                        let mut idents = vec![];
                        let mut scan_state = ScanState::default();
                        'ident_loop: loop {
                            idents.push(s.defining_identifier(IdCheck::CommaColon)?);
                            if matches!(s.get_token(), Token::Colon) {
                                break;
                            }

                            let token = s.get_token();
                            if matches!(token, Token::Comma) {
                                s.t_comma(); // 跳过 ,
                                continue;
                            }

                            // 此时认为漏写了 :
                            if matches!(token, Token::In | Token::Out) {
                                break 'ident_loop;
                            }

                            scan_state = s.save_scan_state();
                            'look_ahead: loop {
                                match s.get_token() {
                                    Token::Semicolon | Token::RightParen | Token::Eof | Token::ColonEqual => {
                                        s.restore_scan_state(std::mem::take(&mut scan_state));
                                        break 'ident_loop;
                                    }
                                    Token::Colon | Token::Comma => {
                                        // 此时的情况形如：(A B : ...) 或者 (A B, C ...)
                                        s.restore_scan_state(std::mem::take(&mut scan_state));
                                        break 'look_ahead;
                                    }
                                    _ => s.scan(),
                                }
                            }
                            s.t_comma(); // 检查 ,
                        }

                        s.t_colon(); // 检查 :

                        let mut num_idents = idents.len();
                        if num_idents > 1 {
                            scan_state = s.save_scan_state();
                        }

                        let mut first_time = true;
                        for ident in idents {
                            let (parameter_type, mode) = if matches!(s.get_token(), Token::Access) {
                                (s.access_definition()?, None)
                            } else {
                                let mode = if matches!(s.get_token(), Token::In | Token::Out) {
                                    s.mode()
                                } else {
                                    Mode::default()
                                };

                                // 不允许函数形式的形参
                                if matches!(s.get_token(), Token::Procedure | Token::Function) {
                                    s.error_msg("formal subprogram parameter not allowed".to_string());
                                    s.scan(); // 跳过 PROCEDURE 或者 FUNCTION

                                    s.scope_exec(|s| {
                                        if matches!(s.get_token(), Token::LeftParen) {
                                            let _junk = s.formal_part();
                                        }

                                        if matches!(s.get_token(), Token::Return) {
                                            s.scan(); // 跳过 RETURN
                                            let _junk = s.subtype_mark();
                                        }
                                        s.scope_clean_up();
                                    });

                                    (NodeId::ERROR, Some(mode))
                                } else {
                                    let parameter_type = s.subtype_mark();
                                    let _ = s.no_constraint()?;
                                    (parameter_type, Some(mode))
                                }
                            };
                            let expression = s.init_expr_opt(true);
                            specification_list.push(s.new_node(
                                AstNode::ParameterSpecification {
                                    defining_identifier: ident,
                                    parameter_type,
                                    mode,
                                    expression,
                                },
                                ident_sloc,
                            ));
                            if num_idents > 1 {
                                num_idents -= 1;
                                s.restore_scan_state(scan_state.clone());
                                if first_time {
                                    s.disable_error_msg();
                                    first_time = false;
                                }
                            }
                        }
                        s.enable_error_msg(); // 由于归约比较简单，这样做无副作用

                        Ok(())
                    },
                    |s, err| match err {
                        ParseError::Resync => {
                            s.resync_semicolon_list();
                        }
                        _ => unreachable!(),
                    },
                );

                match s.get_token() {
                    Token::Semicolon => {
                        let scan_state = s.save_scan_state();
                        s.scan(); // 跳过 ;

                        // 检查当前的 ; 是否应该出现
                        match s.get_token() {
                            Token::Is | Token::Return => {
                                // formal_part 的 follow 集
                                s.error_msg("expected \".to_string())\" in place of \";\"".to_string());
                                break 'specification_loop;
                            }
                            token if token.is_token_class_declk() => {
                                // 此时当前声明结束而未出现 ) ，即该formal_part不完整
                                s.error_msg("missing \".to_string())\"".to_string());
                                s.restore_scan_state(scan_state);
                                break 'specification_loop;
                            }
                            _ => {}
                        }
                        // 此时扫描正常，继续扫下一个specification
                    }
                    Token::RightParen => {
                        s.scan(); // 跳过 )
                        break 'specification_loop;
                    }
                    Token::Comma => {
                        s.t_semicolon();
                        // NOTE：GNAT实现在这里还scan了一次，似乎是实现错误了 [par-ch6.adb:1057]
                    }
                    Token::Identifier(_) => {
                        s.t_semicolon(); // 检查 ;
                    }
                    _ => {
                        // 此时的token都不是有效成分，向前一直找到一个可用的结尾符号
                        s.t_semicolon();
                        s.resync_semicolon_list();

                        if matches!(s.get_token(), Token::Semicolon) {
                            s.scan(); // 跳过 ;
                        } else {
                            s.t_right_paren(); // 检查 )
                            break 'specification_loop;
                        }
                    }
                }
            }

            specification_list
        })
    }

    /*
    ----------------------------------
    -- 6.1  Parameter Specification --
    ----------------------------------

    --  Parsed by P_Formal_Part (6.1)

    ---------------
    -- 6.1  Mode --
    ---------------

    --  MODE ::= [in] | in out | out

    --  There is no explicit node in the tree for the Mode. Instead the
    --  In_Present and Out_Present flags are set in the parent node to
    --  record the presence of keywords specifying the mode.

    --  Error_Recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn mode(&mut self) -> Mode {
        let mut mode: u8 = 0;
        if matches!(self.get_token(), Token::In) {
            self.scan(); // 跳过 in
            mode |= 1;
        }

        if matches!(self.get_token(), Token::Out) {
            self.scan(); // 跳过 out
            mode |= 2;
        }

        if matches!(self.get_token(), Token::In) {
            self.error_msg("IN must preceed OUT in parameter mode".to_string());
            self.scan(); // 跳过 in
            mode |= 1;
        }

        Mode::try_from(mode).unwrap_or_default()
    }

    /*
    --------------------------
    -- 6.3  Subprogram Body --
    --------------------------

    --  Parsed by P_Subprogram (6.1)

    -----------------------------------
    -- 6.4  Procedure Call Statement --
    -----------------------------------

    --  Parsed by P_Sequence_Of_Statements (5.1)

    ------------------------
    -- 6.4  Function Call --
    ------------------------

    --  Parsed by P_Call_Or_Name (4.1)

    --------------------------------
    -- 6.4  Actual Parameter Part --
    --------------------------------

    --  Parsed by P_Call_Or_Name (4.1)

    --------------------------------
    -- 6.4  Parameter Association --
    --------------------------------

    --  Parsed by P_Call_Or_Name (4.1)

    ------------------------------------
    -- 6.4  Explicit Actual Parameter --
    ------------------------------------

    --  Parsed by P_Call_Or_Name (4.1)

    ---------------------------
    -- 6.5  Return Statement --
    ---------------------------

    --  RETURN_STATEMENT ::= return [EXPRESSION];

    --  The caller has checked that the initial token is RETURN

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn return_statement(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let return_sloc = s.get_token_loc();
            s.scan(); // 跳过 RETURN

            let mut expression = NodeId::EMPTY;
            if !matches!(s.get_token(), Token::Semicolon) {
                if !s.get_token().is_token_class_eterm() {
                    expression = s.expression_no_right_paren();
                }
            }

            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::ReturnStatement { expression }, return_sloc)
        })
    }
}
