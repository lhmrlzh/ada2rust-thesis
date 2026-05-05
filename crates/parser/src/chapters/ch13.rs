use lexer::names::AttributeKind;
use lexer::token::Token;

use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::Parser;
use crate::scope::{SSEndType, Scope};
use crate::utils::IdCheck;

impl Parser {
    /*
    --------------------------------------------
    -- 13.1  Aspect Clause (also I.7) --
    --------------------------------------------

    --  ASPECT_CLAUSE ::=
    --    ATTRIBUTE_DEFINITION_CLAUSE
    --  | ENUMERATION_REPRESENTATION_CLAUSE
    --  | RECORD_REPRESENTATION_CLAUSE
    --  | AT_CLAUSE

    --  ATTRIBUTE_DEFINITION_CLAUSE ::=
    --    for LOCAL_NAME'ATTRIBUTE_DESIGNATOR use EXPRESSION;
    --  | for LOCAL_NAME'ATTRIBUTE_DESIGNATOR use NAME;

    --  Note: in Ada 83, the expression must be a simple expression

    --  AT_CLAUSE ::= for DIRECT_NAME use at EXPRESSION;

    --  Note: in Ada 83, the expression must be a simple expression

    --  ENUMERATION_REPRESENTATION_CLAUSE ::=
    --    for first_subtype_LOCAL_NAME use ENUMERATION_AGGREGATE;

    --  ENUMERATION_AGGREGATE ::= ARRAY_AGGREGATE

    --  RECORD_REPRESENTATION_CLAUSE ::=
    --    for first_subtype_LOCAL_NAME use
    --      record [MOD_CLAUSE]
    --        {COMPONENT_CLAUSE}
    --      end record;

    --  Note: for now we allow only a direct name as the local name in the
    --  above constructs. This probably needs changing later on ???

    --  The caller has checked that the initial token is FOR

    --  Error recovery: cannot raise Error_Resync, if an error occurs,
    --  the scan is repositioned past the next semicolon.
    */
    // [x]
    // [x]
    pub fn aspect_clause(&mut self) -> NodeId {
        let mut scope_exist = false;
        let result = self.scope_exec_throw(|s| {
            let for_loc = s.get_token_loc();
            s.scan(); // 跳过 FOR

            let identifier_node = s.identifier(IdCheck::Use)?;

            if matches!(s.get_token(), Token::Dot) {
                s.error_msg("aspect clause requires simple name!".to_string());

                while matches!(s.get_token(), Token::Dot) {
                    s.scan(); // 跳过 DOT
                    let _ = s.scope_exec_throw(|s| {
                        let _junk = s.identifier(IdCheck::None)?;
                        s.scope_clean_up();
                        Ok(())
                    })?;
                }
            }

            if matches!(s.get_token(), Token::Apostrophe) {
                let mut name_node = identifier_node;
                let mut attr_kind = AttributeKind::Empty;
                while matches!(s.get_token(), Token::Apostrophe) {
                    s.scan(); // 跳过 '
                    attr_kind = match s.get_token() {
                        Token::Identifier(name) => {
                            let attr_kind = AttributeKind::from_name(&name);
                            if attr_kind.is_error() {
                                s.error_msg("unrecognized attribute".to_string());
                            }
                            attr_kind
                        }
                        Token::Delta => AttributeKind::Delta,
                        Token::Digits => AttributeKind::Digits,
                        Token::Access => AttributeKind::Access,
                        _ => {
                            s.error_msg("attribute designator expected".to_string());
                            return Err(ParseError::Resync);
                        }
                    };

                    name_node = s.new_node(
                        AstNode::AttributeReference {
                            prefix: name_node,
                            attribute_name: attr_kind,
                            expression: NodeId::EMPTY,
                        },
                        s.get_prev_token_loc(),
                    );
                    s.scan(); // 跳过 identifier
                }

                s.t_use(); // 检查 USE
                let expression = s.expression_no_right_paren();
                let asp_clause_node = s.new_node(
                    AstNode::AttributeDefinitionClause {
                        name: name_node,
                        expression,
                        chars: attr_kind,
                    },
                    for_loc,
                );
                s.tf_semicolon(); // 检查 ;
                Ok(asp_clause_node)
            } else {
                s.tf_use(); // 检查 USE

                match s.get_token() {
                    Token::At => {
                        s.scan(); // 跳过 AT
                        let expression = s.expression_no_right_paren();
                        s.tf_semicolon(); // 检查 ;
                        Ok(s.new_node(
                            AstNode::AtClause {
                                identifier: identifier_node,
                                expression,
                            },
                            for_loc,
                        ))
                    }
                    Token::Record => {
                        s.scope_stack.push(Scope {
                            etyp: SSEndType::Record,
                            ecol: s.get_start_column(),
                            sloc: s.get_token_loc(),
                            ..Default::default()
                        });
                        scope_exist = true;
                        s.scan(); // 跳过 RECORD
                        let mut record_items = s.pragmas_opt();

                        let mod_clause = if matches!(s.get_token(), Token::At) {
                            let clause = s.mod_clause();
                            s.set_pragmas_before(clause, record_items);
                            record_items = s.pragmas_opt();
                            clause
                        } else {
                            NodeId::EMPTY
                        };

                        while s.get_token().is_token_class_name() || !s.check_end_without_ctx() {
                            record_items.push(s.component_clause()?);
                            s.pragmas_opt_append(&mut record_items);
                        }

                        s.tf_semicolon(); // 检查 ;
                        Ok(s.new_node(
                            AstNode::RecordRepresentationClause {
                                identifier: identifier_node,
                                mod_clause,
                                component_clauses: record_items,
                            },
                            for_loc,
                        ))
                    }
                    Token::LeftParen => {
                        let array_aggregate = s.aggregate()?;
                        s.tf_semicolon(); // 检查 ;
                        Ok(s.new_node(
                            AstNode::EnumerationRepresentationClause {
                                identifier: identifier_node,
                                array_aggregate,
                            },
                            for_loc,
                        ))
                    }
                    _ => {
                        s.error_msg("invalid representation clause".to_string());
                        return Err(ParseError::Resync);
                    }
                }
            }
        });
        match result {
            Ok(res) => res,
            Err(ParseError::Resync) => {
                self.resync_past_semicolon();
                if scope_exist {
                    self.scope_stack.pop();
                }
                NodeId::ERROR
            }
            _ => unreachable!(),
        }
    }

    /*
    ----------------------
    -- 13.1  Local Name --
    ----------------------

    --  Local name is always parsed by its parent. In the case of its use in
    --  pragmas, the check for a local name is handled in Par.Prag and allows
    --  all the possible forms of local name. For the uses in chapter 13, we
    --  currently only allow a direct name, but this should probably change???

    ---------------------------
    -- 13.1  At Clause (I.7) --
    ---------------------------

    --  Parsed by P_Representation_Clause (13.1)

    ---------------------------------------
    -- 13.3  Attribute Definition Clause --
    ---------------------------------------

    --  Parsed by P_Representation_Clause (13.1)

    ---------------------------------------------
    -- 13.4  Enumeration Representation Clause --
    ---------------------------------------------

    --  Parsed by P_Representation_Clause (13.1)

    ---------------------------------
    -- 13.4  Enumeration Aggregate --
    ---------------------------------

    --  Parsed by P_Representation_Clause (13.1)

    ------------------------------------------
    -- 13.5.1  Record Representation Clause --
    ------------------------------------------

    --  Parsed by P_Representation_Clause (13.1)

    ------------------------------
    -- 13.5.1  Mod Clause (I.8) --
    ------------------------------

    --  MOD_CLAUSE ::= at mod static_EXPRESSION;

    --  Note: in Ada 83, the expression must be a simple expression

    --  The caller has checked that the initial Token is AT

    --  Error recovery: cannot raise Error_Resync

    --  Note: the caller is responsible for setting the Pragmas_Before field
    */
    // [x]
    pub fn mod_clause(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let mod_sloc = s.get_token_loc();
            s.scan(); // 跳过 AT
            s.t_mod(); // 检查 MOD
            let expression = s.expression_no_right_paren();
            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::ModClause { expression }, mod_sloc)
        })
    }

    /*
    ------------------------------
    -- 13.5.1  Component Clause --
    ------------------------------

    --  COMPONENT_CLAUSE ::=
    --    component_LOCAL_NAME at POSITION
    --      range FIRST_BIT .. LAST_BIT;

    --  component_LOCAL_NAME ::=
    --    DIRECT_NAME
    --  | DIRECT_NAME'ATTRIBUTE_DESIGNATOR
    --  | library_unit_NAME

    --  POSITION ::= static_EXPRESSION

    --  Note: in Ada 83, the expression must be a simple expression

    --  FIRST_BIT ::= static_SIMPLE_EXPRESSION
    --  LAST_BIT ::= static_SIMPLE_EXPRESSION

    --  Note: the AARM V2.0 grammar has an error at this point, it uses
    --  EXPRESSION instead of SIMPLE_EXPRESSION for FIRST_BIT and LAST_BIT

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn component_clause(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let component_sloc = s.get_token_loc();
            let mut comp_name = s.name()?;

            if !matches!(
                s.get_node(comp_name).unwrap(),
                AstNode::Identifier(_) | AstNode::AttributeReference { .. }
            ) {
                s.error_msg("component name must be direct name or attribute".to_string());
                s.scope_clean_up();
                comp_name = NodeId::ERROR;
            }

            s.t_at(); // 检查 AT
            let position = s.expression_no_right_paren();
            s.t_range(); // 检查 RANGE
            let first_bit = s.expression_no_right_paren();
            s.t_dot_dot(); // 检查 ..
            let last_bit = s.expression_no_right_paren();
            s.tf_semicolon(); // 检查 ;

            Ok(s.new_node(
                AstNode::ComponentClause {
                    component_name: comp_name,
                    position,
                    first_bit,
                    last_bit,
                },
                component_sloc,
            ))
        })
    }

    /*
    ----------------------
    -- 13.5.1  Position --
    ----------------------

    --  Parsed by P_Component_Clause (13.5.1)

    -----------------------
    -- 13.5.1  First Bit --
    -----------------------

    --  Parsed by P_Component_Clause (13.5.1)

    ----------------------
    -- 13.5.1  Last Bit --
    ----------------------

    --  Parsed by P_Component_Clause (13.5.1)

    --------------------------
    -- 13.8  Code Statement --
    --------------------------

    --  CODE_STATEMENT ::= QUALIFIED_EXPRESSION ;

    --  On entry the caller has scanned the SUBTYPE_MARK (passed in as the
    --  single argument, and the scan points to the apostrophe.

    --  Error recovery: can raise Error_Resync

    --  注意：该函数的调用者对于token类型检查不充分，但raise Error的问题不大
    --  此外，我们要求 code_statement 的调用者对于 subtype_mark 进行过检查
    */
    // [x]
    pub fn code_statement(&mut self, subtype_mark: NodeId, nodes_created: Vec<NodeId>) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            s.scan(); // 跳过 '
            if matches!(s.get_token(), Token::LeftParen) {
                let expression = s.qualified_expression_preparsed(subtype_mark, nodes_created)?;
                s.tf_semicolon(); // 检查 ;
                Ok(s.new_node(AstNode::CodeStatement { expression }, s.get_sloc(subtype_mark)))
            } else {
                s.error_msg("RANGE attribute illegal here!".to_string());
                s.remove_nodes_from_table(nodes_created);
                Err(ParseError::Resync)
            }
        })
    }
}
