use lexer::token::{Token, TokenKind};

use crate::chapters::ch5::SSRec;
use crate::chapters::ch6::PfRec;
use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::Parser;
use crate::scope::{SSEndType, Scope};

impl Parser {
    /*
    ---------------------------------------------
    -- 7.1  Package (also 8.5.3, 10.1.3, 12.3) --
    ---------------------------------------------

    --  This routine scans out a package declaration, package body, or a
    --  renaming declaration or generic instantiation starting with PACKAGE

    --  PACKAGE_DECLARATION ::= PACKAGE_SPECIFICATION;

    --  PACKAGE_SPECIFICATION ::=
    --    package DEFINING_PROGRAM_UNIT_NAME is
    --      {BASIC_DECLARATIVE_ITEM}
    --    [private
    --      {BASIC_DECLARATIVE_ITEM}]
    --    end [[PARENT_UNIT_NAME .] IDENTIFIER]

    --  PACKAGE_BODY ::=
    --    package body DEFINING_PROGRAM_UNIT_NAME is
    --      DECLARATIVE_PART
    --    [begin
    --      HANDLED_SEQUENCE_OF_STATEMENTS]
    --    end [[PARENT_UNIT_NAME .] IDENTIFIER]

    --  PACKAGE_RENAMING_DECLARATION ::=
    --    package DEFINING_IDENTIFIER renames package_NAME;

    --  PACKAGE_BODY_STUB ::=
    --    package body DEFINING_IDENTIFIER is separate;

    --  The value in Pf_Flags indicates which of these possible declarations
    --  is acceptable to the caller:

    --    Pf_Flags.Spcn                 Set if specification OK
    --    Pf_Flags.Decl                 Set if declaration OK
    --    Pf_Flags.Gins                 Set if generic instantiation OK
    --    Pf_Flags.Pbod                 Set if proper body OK
    --    Pf_Flags.Rnam                 Set if renaming declaration OK
    --    Pf_Flags.Stub                 Set if body stub OK

    --  If an inappropriate form is encountered, it is scanned out but an
    --  error message indicating that it is appearing in an inappropriate
    --  context is issued. The only possible settings for Pf_Flags are those
    --  defined as constants in package Par.

    --  Note: in all contexts where a package specification is required, there
    --  is a terminating semicolon. This semicolon is scanned out in the case
    --  where Pf_Flags is set to Pf_Spcn, even though it is not strictly part
    --  of the package specification (it's just too much trouble, and really
    --  quite unnecessary, to deal with scanning out an END where the semicolon
    --  after the END is not considered to be part of the END.

    --  The caller has checked that the initial token is PACKAGE

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn package(&mut self, pf_flags: PfRec) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            s.scope_stack.push(Scope {
                etyp: SSEndType::Name,
                ecol: s.get_start_column(),
                lreq: false,
                ..Default::default()
            });

            let package_sloc = s.get_token_loc();
            s.scan(); // 跳过 PACKAGE

            if matches!(s.get_token(), Token::Type) {
                s.error_msg("TYPE not allowed here".to_string());
                s.scan(); // 跳过 TYPE
            }

            if matches!(s.get_token(), Token::Body) || pf_flags == PfRec::PBOD {
                if !pf_flags.pbod {
                    s.error_msg("package body cannot appear here!".to_string());
                }

                s.t_body(); // 检查 BODY
                let name_node = s.defining_program_unit_name();
                s.scope_stack.top_mut().unwrap().labl = name_node;
                s.tf_is(); // 检查 IS

                if s.separate_present() {
                    if !pf_flags.stub {
                        s.error_msg("body stub cannot appear here!".to_string());
                    }

                    s.scan(); // 跳过 SEPARATE
                    s.tf_semicolon(); // 检查 ;
                    s.scope_stack.pop(); // 清理域栈顶
                    Ok(s.new_node(
                        AstNode::PackageBodyStub {
                            defining_identifier: name_node,
                        },
                        package_sloc,
                    ))
                } else {
                    let package_node = s.new_node(
                        AstNode::PackageBody {
                            defining_unit_name: name_node,
                            // 以下为 default
                            declarations: Vec::new(),
                            handled_statement_sequence: NodeId::EMPTY,
                            bad_is_detected: false,
                        },
                        package_sloc,
                    );
                    let (decls, handled_stmt_seq, bad_is) = s.decls_begin_end(package_node);
                    if let AstNode::PackageBody {
                        declarations,
                        handled_statement_sequence,
                        bad_is_detected,
                        ..
                    } = s.get_node_mut(package_node).unwrap()
                    {
                        *declarations = decls;
                        *handled_statement_sequence = handled_stmt_seq;
                        *bad_is_detected = bad_is;
                    } else {
                        unreachable!()
                    }
                    Ok(package_node)
                }
            } else {
                let name_node = s.defining_program_unit_name();
                s.scope_stack.top_mut().unwrap().labl = name_node;
                let _ = s.bad_spelling_of(TokenKind::Renames); // 检查 RENAMES 拼写错误

                if matches!(s.get_token(), Token::Renames) {
                    s.scope_stack.pop(); // 在错误抛出前放弃栈顶
                    if !pf_flags.rnam {
                        s.error_msg("renaming declaration cannot appear here!".to_string());
                    }

                    s.scan(); // 跳过 RENAMES

                    let name = s.qualified_simple_name();
                    let _ = s.no_constraint()?;
                    s.tf_semicolon(); // 检查 ;

                    Ok(s.new_node(
                        AstNode::PackageRenamingDeclaration {
                            defining_unit_name: name_node,
                            name,
                        },
                        package_sloc,
                    ))
                } else {
                    s.tf_is(); // 检查 IS

                    if matches!(s.get_token(), Token::New) {
                        if !pf_flags.gins {
                            s.error_msg("generic instantiation cannot appear here!".to_string());
                        }

                        s.scan(); // 跳过 NEW
                        let name = s.qualified_simple_name();
                        let generic_associations = s.generic_actual_part_opt();
                        s.tf_semicolon(); // 检查 ;
                        s.scope_stack.pop(); // 清理域栈顶
                        Ok(s.new_node(
                            AstNode::PackageInstantiation {
                                defining_unit_name: name_node,
                                name,
                                generic_associations,
                            },
                            package_sloc,
                        ))
                    } else {
                        let visible_declarations = s.basic_declarative_items();
                        let mut private_declarations = Vec::new();

                        if matches!(s.get_token(), Token::Private) {
                            s.scan(); // 跳过 PRIVATE
                            private_declarations = s.basic_declarative_items();

                            while matches!(s.get_token(), Token::Private) {
                                s.error_msg("only one private part allowed per package".to_string());
                                s.scan(); // 跳过 PRIVATE
                                private_declarations.extend(s.basic_declarative_items());
                            }
                        }

                        let specification_node = s.new_node(
                            AstNode::PackageSpecification {
                                defining_unit_name: name_node,
                                visible_declarations,
                                private_declarations,
                            },
                            package_sloc,
                        );

                        if matches!(s.get_token(), Token::Begin) {
                            s.error_msg("begin block not allowed in package spec".to_string());
                            s.scan(); // 跳过 BEGIN
                            s.scope_exec(|s| {
                                let _junk = s.sequence_of_statements(SSRec::NONE);
                                s.scope_clean_up();
                            });
                        }

                        s.end_statements(specification_node);

                        if pf_flags == PfRec::SPCN {
                            Ok(specification_node)
                        } else {
                            Ok(s.new_node(
                                AstNode::PackageDeclaration {
                                    specification: specification_node,
                                },
                                package_sloc,
                            ))
                        }
                    }
                }
            }
        })
    }

    /*
    ------------------------------
    -- 7.1  Package Declaration --
    ------------------------------

    --  Parsed by P_Package (7.1)

    --------------------------------
    -- 7.1  Package Specification --
    --------------------------------

    --  Parsed by P_Package (7.1)

    -----------------------
    -- 7.1  Package Body --
    -----------------------

    --  Parsed by P_Package (7.1)

    -----------------------------------
    -- 7.3  Private Type Declaration --
    -----------------------------------

    --  Parsed by P_Type_Declaration (3.2.1)

    ----------------------------------------
    -- 7.3  Private Extension Declaration --
    ----------------------------------------

    --  Parsed by P_Type_Declaration (3.2.1)
    */
}
