use lexer::lexer::ScanState;
use lexer::token::{Token, TokenKind};

use crate::chapters::ch6::PfRec;
use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::Parser;
use crate::utils::IdCheck;

impl Parser {
    /*
    --------------------------------
    -- 12.1  Generic (also 8.5.5) --
    --------------------------------

    --  This routine parses either one of the forms of a generic declaration
    --  or a generic renaming declaration.

    --  GENERIC_DECLARATION ::=
    --    GENERIC_SUBPROGRAM_DECLARATION | GENERIC_PACKAGE_DECLARATION

    --  GENERIC_SUBPROGRAM_DECLARATION ::=
    --    GENERIC_FORMAL_PART SUBPROGRAM_SPECIFICATION;

    --  GENERIC_PACKAGE_DECLARATION ::=
    --    GENERIC_FORMAL_PART PACKAGE_SPECIFICATION;

    --  GENERIC_FORMAL_PART ::=
    --    generic {GENERIC_FORMAL_PARAMETER_DECLARATION | USE_CLAUSE}

    --  GENERIC_RENAMING_DECLARATION ::=
    --    generic package DEFINING_PROGRAM_UNIT_NAME
    --      renames generic_package_NAME
    --  | generic procedure DEFINING_PROGRAM_UNIT_NAME
    --      renames generic_procedure_NAME
    --  | generic function DEFINING_PROGRAM_UNIT_NAME
    --      renames generic_function_NAME

    --  GENERIC_FORMAL_PARAMETER_DECLARATION ::=
    --    FORMAL_OBJECT_DECLARATION
    --  | FORMAL_TYPE_DECLARATION
    --  | FORMAL_SUBPROGRAM_DECLARATION
    --  | FORMAL_PACKAGE_DECLARATION

    --  The caller has checked that the initial token is GENERIC

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn generic(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let gen_sloc = s.get_token_loc();
            s.scan(); // 跳过 GENERIC

            if matches!(s.get_token(), Token::Private) {
                s.error_msg("PRIVATE goes before GENERIC, not after".to_string());
                s.scan(); // 跳过 PRIVATE
            }

            let scan_state = s.save_scan_state();

            // 此时为 generic_renaming_declaration
            if matches!(s.get_token(), Token::Package | Token::Function | Token::Procedure) {
                let ren_token = s.get_token().clone();
                s.scan(); // 跳过当前 token

                if matches!(s.get_token(), Token::Identifier(_)) {
                    let defining_unit_name = s.defining_program_unit_name();

                    let _ = s.bad_spelling_of(TokenKind::Renames);
                    if matches!(s.get_token(), Token::Renames) {
                        s.scan(); // 跳过 RENAMES
                        let name = s.name()?;
                        s.tf_semicolon(); // 检查 ;
                        let node = match ren_token {
                            Token::Package => s.new_node(
                                AstNode::GenericPackageRenamingDeclaration {
                                    defining_unit_name,
                                    name,
                                },
                                gen_sloc,
                            ),
                            Token::Procedure => s.new_node(
                                AstNode::GenericProcedureRenamingDeclaration {
                                    defining_unit_name,
                                    name,
                                },
                                gen_sloc,
                            ),
                            Token::Function => s.new_node(
                                AstNode::GenericFunctionRenamingDeclaration {
                                    defining_unit_name,
                                    name,
                                },
                                gen_sloc,
                            ),
                            _ => unreachable!(),
                        };
                        return Ok(node);
                    }
                }
            }

            s.scope_clean_up(); // 清理前面的临时节点
            s.restore_scan_state(scan_state);
            let mut decls = Vec::new();

            loop {
                s.pragmas_opt_append(&mut decls);
                s.ignore(TokenKind::Private);

                match s.get_token() {
                    Token::Use => decls.push(s.use_clause()?),
                    Token::Identifier(_) => s.formal_object_declarations_append(&mut decls)?,
                    Token::Type => decls.push(s.formal_type_declaration()?),
                    Token::With => {
                        s.scan(); // 跳过 WITH
                        match s.get_token() {
                            Token::Package => decls.push(s.formal_package_declaration()?),
                            Token::Procedure | Token::Function => decls.push(s.formal_subprogram_declaration()?),
                            _ => {
                                s.error_msg("FUNCTION, PROCEDURE or PACKAGE expected here".to_string());
                                s.resync_past_semicolon();
                            }
                        }
                    }
                    Token::Subtype => {
                        s.error_msg("subtype declaration not allowed as generic parameter declaration!".to_string());
                        s.resync_past_semicolon();
                    }
                    _ => break,
                }
            }

            if matches!(s.get_token(), Token::Package) {
                let specification = s.package(PfRec::SPCN)?;
                Ok(s.new_node(
                    AstNode::GenericPackageDeclaration {
                        specification,
                        generic_formal_declarations: decls,
                    },
                    gen_sloc,
                ))
            } else {
                let specification = s.subprogram_specification()?;
                if let AstNode::FunctionSpecification { defining_unit_name, .. }
                | AstNode::ProcedureSpecification { defining_unit_name, .. } = s.get_node(specification).unwrap()
                    && let AstNode::DefiningProgramUnitName { .. } = s.get_node(*defining_unit_name).unwrap()
                    && !s.scope_stack.is_empty()
                {
                    s.error_msg("child unit allowed only at library level".to_string());
                }
                s.tf_semicolon(); // 检查 ;
                Ok(s.new_node(
                    AstNode::GenericSubprogramDeclaration {
                        specification,
                        generic_formal_declarations: decls,
                    },
                    gen_sloc,
                ))
            }
        })
    }

    /*
    -------------------------------
    -- 12.1  Generic Declaration --
    -------------------------------

    --  Parsed by P_Generic (12.1)

    ------------------------------------------
    -- 12.1  Generic Subprogram Declaration --
    ------------------------------------------

    --  Parsed by P_Generic (12.1)

    ---------------------------------------
    -- 12.1  Generic Package Declaration --
    ---------------------------------------

    --  Parsed by P_Generic (12.1)

    -------------------------------
    -- 12.1  Generic Formal Part --
    -------------------------------

    --  Parsed by P_Generic (12.1)

    -------------------------------------------------
    -- 12.1   Generic Formal Parameter Declaration --
    -------------------------------------------------

    --  Parsed by P_Generic (12.1)

    ---------------------------------
    -- 12.3  Generic Instantiation --
    ---------------------------------

    --  Generic package instantiation parsed by P_Package (7.1)
    --  Generic procedure instantiation parsed by P_Subprogram (6.1)
    --  Generic function instantiation parsed by P_Subprogram (6.1)

    -------------------------------
    -- 12.3  Generic Actual Part --
    -------------------------------

    --  GENERIC_ACTUAL_PART ::=
    --    (GENERIC_ASSOCIATION {, GENERIC_ASSOCIATION})

    --  Returns a list of generic associations, or Empty if none are present

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn generic_actual_part_opt(&mut self) -> Vec<NodeId> {
        self.scope_exec(|s| {
            let mut association_list = Vec::new();

            match s.get_token() {
                Token::Semicolon => association_list,
                token
                    if !matches!(token, Token::LeftParen)
                        && s.token_is_at_start_of_line()
                        && s.get_start_column() <= s.scope_stack.top().unwrap().ecol =>
                {
                    association_list
                }
                _ => {
                    s.t_left_paren(); // 检查 (
                    loop {
                        association_list.push(s.generic_association());
                        if !s.comma_present() {
                            break;
                        }
                    }
                    s.t_right_paren(); // 检查 )
                    association_list
                }
            }
        })
    }

    /*
    -------------------------------
    -- 12.3  Generic Association --
    -------------------------------

    --  GENERIC_ASSOCIATION ::=
    --    [generic_formal_parameter_SELECTOR_NAME =>]
    --      EXPLICIT_GENERIC_ACTUAL_PARAMETER

    --  EXPLICIT_GENERIC_ACTUAL_PARAMETER ::=
    --    EXPRESSION      | variable_NAME   | subprogram_NAME
    --  | entry_NAME      | SUBTYPE_MARK    | package_instance_NAME

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn generic_association(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let generic_assoc_sloc = s.get_scan_loc();

            let selector_name = if s.get_token().is_token_class_desig() {
                let param_name_node = AstNode::from_token(s.get_token());
                let scan_state = s.save_scan_state();
                s.scan(); // 跳过当前 token

                if matches!(s.get_token(), Token::Arrow) {
                    s.scan(); // 跳过 ARROW
                    s.new_node(param_name_node, generic_assoc_sloc)
                } else {
                    s.restore_scan_state(scan_state);
                    NodeId::EMPTY
                }
            } else {
                NodeId::EMPTY
            };

            let explicit_generic_actual_parameter = s.expression();

            s.new_node(
                AstNode::GenericAssociation {
                    selector_name,
                    explicit_generic_actual_parameter,
                },
                generic_assoc_sloc,
            )
        })
    }

    /*
    ---------------------------------------------
    -- 12.3  Explicit Generic Actual Parameter --
    ---------------------------------------------

    --  Parsed by P_Generic_Association (12.3)

    --------------------------------------
    -- 12.4  Formal Object Declarations --
    --------------------------------------

    --  FORMAL_OBJECT_DECLARATION ::=
    --    DEFINING_IDENTIFIER_LIST :
    --      MODE SUBTYPE_MARK [:= DEFAULT_EXPRESSION];

    --  The caller has checked that the initial token is an identifier

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_object_declarations_append(&mut self, decls: &mut Vec<NodeId>) -> Result<(), ParseError> {
        self.scope_exec_throw(|s| {
            let mut idents = Vec::new();
            loop {
                idents.push(s.defining_identifier(IdCheck::CommaColon)?);
                if !s.comma_present() {
                    break;
                }
            }

            s.t_colon(); // 检查 :

            let num_idents = idents.len();
            let scan_state = if num_idents > 1 {
                s.save_scan_state()
            } else {
                ScanState::default()
            };

            let decl_sloc = s.get_token_loc();

            let mut first_time = true;
            for ident in idents {
                let mode = s.mode();
                let subtype_mark = s.subtype_mark_resync()?;
                let _ = s.no_constraint()?;
                let expression = s.init_expr_opt(false);

                decls.push(s.new_node(
                    AstNode::FormalObjectDeclaration {
                        defining_identifier: ident,
                        mode,
                        subtype_mark,
                        expression,
                    },
                    decl_sloc,
                ));

                if num_idents > 1 {
                    s.restore_scan_state(scan_state.clone());
                    if first_time {
                        s.disable_error_msg();
                        first_time = false;
                    }
                }
            }
            s.enable_error_msg(); // 由于归约比较简单，这样做无副作用

            s.tf_semicolon(); // 检查 ;
            Ok(())
        })
    }

    /*
    -----------------------------------
    -- 12.5  Formal Type Declaration --
    -----------------------------------

    --  FORMAL_TYPE_DECLARATION ::=
    --    type DEFINING_IDENTIFIER [DISCRIMINANT_PART]
    --      is FORMAL_TYPE_DEFINITION;

    --  The caller has checked that the initial token is TYPE

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_type_declaration(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let decl_sloc = s.get_token_loc();
            s.scan(); // 跳过 TYPE
            let defining_identifier = s.defining_identifier(IdCheck::None)?;

            let (discriminant_specifications, unknown_discriminants_present) = if s.unknown_discriminant_part_opt() {
                (Vec::new(), true)
            } else {
                (s.known_discriminant_part_opt()?, false)
            };

            s.t_is(); // 检查 IS

            let def_node = s.formal_type_definition()?;

            if !def_node.is_error() {
                s.tf_semicolon(); // 检查 ;
                Ok(s.new_node(
                    AstNode::FormalTypeDeclaration {
                        defining_identifier,
                        unknown_discriminants_present,
                        discriminant_specifications,
                        formal_type_definition: def_node,
                    },
                    decl_sloc,
                ))
            } else {
                if matches!(s.get_token(), Token::Semicolon) {
                    s.scan(); // 跳过 ;
                }
                s.scope_clean_up();
                Ok(NodeId::ERROR)
            }
        })
    }

    /*
    ----------------------------------
    -- 12.5  Formal Type Definition --
    ----------------------------------

    --  FORMAL_TYPE_DEFINITION ::=
    --    FORMAL_PRIVATE_TYPE_DEFINITION
    --  | FORMAL_DERIVED_TYPE_DEFINITION
    --  | FORMAL_DISCRETE_TYPE_DEFINITION
    --  | FORMAL_SIGNED_INTEGER_TYPE_DEFINITION
    --  | FORMAL_MODULAR_TYPE_DEFINITION
    --  | FORMAL_FLOATING_POINT_DEFINITION
    --  | FORMAL_ORDINARY_FIXED_POINT_DEFINITION
    --  | FORMAL_DECIMAL_FIXED_POINT_DEFINITION
    --  | FORMAL_ARRAY_TYPE_DEFINITION
    --  | FORMAL_ACCESS_TYPE_DEFINITION

    --  FORMAL_ARRAY_TYPE_DEFINITION ::= ARRAY_TYPE_DEFINITION

    --  FORMAL_ACCESS_TYPE_DEFINITION ::= ACCESS_TYPE_DEFINITION
    */
    // [x]
    pub fn formal_type_definition(&mut self) -> Result<NodeId, ParseError> {
        match self.get_token() {
            Token::Abstract => {
                let scan_state = self.save_scan_state();
                self.scan(); // 跳过 ABSTRACT

                if matches!(self.get_token(), Token::New) {
                    self.restore_scan_state(scan_state);
                    self.formal_derived_type_definition()
                } else {
                    self.restore_scan_state(scan_state);
                    Ok(self.formal_private_type_definition())
                }
            }
            Token::Private | Token::Limited | Token::Tagged => Ok(self.formal_private_type_definition()),
            Token::New => self.formal_derived_type_definition(),
            Token::LeftParen => Ok(self.formal_discrete_type_definition()),
            Token::Range => Ok(self.formal_signed_integer_type_definition()),
            Token::Mod => Ok(self.formal_modular_type_definition()),
            Token::Digits => Ok(self.formal_floating_point_definition()),
            Token::Delta => Ok(self.formal_fixed_point_definition()),
            Token::Array => self.array_type_definition(),
            Token::Access => self.access_type_definition(false),
            Token::Record => {
                self.error_msg("record not allowed in generic type definition!".to_string());
                self.scope_exec(|s| {
                    let _junk = s.record_definition();
                    s.scope_clean_up();
                });
                Ok(NodeId::ERROR)
            }
            _ => {
                self.error_msg("expecting generic type definition here".to_string());
                self.resync_past_semicolon();
                Ok(NodeId::ERROR)
            }
        }
    }

    /*
    --------------------------------------------
    -- 12.5.1  Formal Private Type Definition --
    --------------------------------------------

    --  FORMAL_PRIVATE_TYPE_DEFINITION ::=
    --    [[abstract] tagged] [limited] private

    --  The caller has checked the initial token is PRIVATE, ABSTRACT,
    --   TAGGED or LIMITED

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_private_type_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let abstract_present = matches!(s.get_token(), Token::Abstract) && {
                s.scan(); // 跳过 ABSTRACT

                if !matches!(s.get_token(), Token::Tagged) {
                    s.error_msg("ABSTRACT must be followed by TAGGED".to_string());
                    false
                } else {
                    true
                }
            };

            let tagged_present = matches!(s.get_token(), Token::Tagged) && {
                s.scan(); // 跳过 TAGGED
                true
            };

            let limited_present = matches!(s.get_token(), Token::Limited) && {
                s.scan(); // 跳过 LIMITED
                true
            };

            let def_sloc = s.get_token_loc();
            s.t_private(); // 检查 PRIVATE
            s.new_node(
                AstNode::FormalPrivateTypeDefinition {
                    abstract_present,
                    tagged_present,
                    limited_present,
                },
                def_sloc,
            )
        })
    }

    /*
    --------------------------------------------
    -- 12.5.1  Formal Derived Type Definition --
    --------------------------------------------

    --  FORMAL_DERIVED_TYPE_DEFINITION ::=
    --    [abstract] new SUBTYPE_MARK [with private]

    --  The caller has checked the initial token(s) is/are NEW or ASTRACT NEW

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_derived_type_definition(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let def_sloc = s.get_token_loc();

            let abstract_present = if matches!(s.get_token(), Token::Abstract) {
                s.scan(); // 跳过 ABSTRACT
                true
            } else {
                false
            };

            s.scan(); // 跳过 NEW
            let subtype_mark = s.subtype_mark();
            let _ = s.no_constraint()?;

            let private_present = match s.get_token() {
                Token::With => {
                    s.scan(); // 跳过 WITH
                    s.t_private(); // 检查 PRIVATE
                    true
                }
                Token::Tagged => {
                    s.scan(); // 跳过 TAGGED
                    if matches!(s.get_token(), Token::Private) {
                        s.error_msg("TAGGED should be WITH".to_string());
                        s.t_private(); // 跳过 PRIVATE
                        true
                    } else {
                        s.ignore(TokenKind::Tagged);
                        false
                    }
                }
                _ => false,
            };

            Ok(s.new_node(
                AstNode::FormalDerivedTypeDefinition {
                    subtype_mark,
                    abstract_present,
                    private_present,
                },
                def_sloc,
            ))
        })
    }

    /*
    ---------------------------------------------
    -- 12.5.2  Formal Discrete Type Definition --
    ---------------------------------------------

    --  FORMAL_DISCRETE_TYPE_DEFINITION ::= (<>)

    --  The caller has checked the initial token is left paren

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_discrete_type_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let def_sloc = s.get_token_loc();
            s.scan(); // 跳过 (
            s.t_box(); // 检查 <>
            s.t_right_paren(); // 检查 )
            s.new_node(AstNode::FormalDiscreteTypeDefinition, def_sloc)
        })
    }

    /*
    ---------------------------------------------------
    -- 12.5.2  Formal Signed Integer Type Definition --
    ---------------------------------------------------

    --  FORMAL_SIGNED_INTEGER_TYPE_DEFINITION ::= range <>

    --  The caller has checked the initial token is RANGE

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_signed_integer_type_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let def_sloc = s.get_token_loc();
            s.scan(); // 跳过 RANGE
            s.t_box(); // 检查 <>
            s.new_node(AstNode::FormalSignedIntegerTypeDefinition, def_sloc)
        })
    }

    /*
    --------------------------------------------
    -- 12.5.2  Formal Modular Type Definition --
    --------------------------------------------

    --  FORMAL_MODULAR_TYPE_DEFINITION ::= mod <>

    --  The caller has checked the initial token is MOD

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_modular_type_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let def_sloc = s.get_token_loc();
            s.scan(); // 跳过 MOD
            s.t_box(); // 检查 <>
            s.new_node(AstNode::FormalModularTypeDefinition, def_sloc)
        })
    }

    /*
    ----------------------------------------------
    -- 12.5.2  Formal Floating Point Definition --
    ----------------------------------------------

    --  FORMAL_FLOATING_POINT_DEFINITION ::= digits <>

    --  The caller has checked the initial token is DIGITS

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_floating_point_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let def_sloc = s.get_token_loc();
            s.scan(); // 跳过 DIGITS
            s.t_box(); // 检查 <>
            s.new_node(AstNode::FormalFloatingPointDefinition, def_sloc)
        })
    }

    /*
    -------------------------------------------
    -- 12.5.2  Formal Fixed Point Definition --
    -------------------------------------------

    --  This routine parses either a formal ordinary fixed point definition
    --  or a formal decimal fixed point definition:

    --  FORMAL_ORDINARY_FIXED_POINT_DEFINITION ::= delta <>

    --  FORMAL_DECIMAL_FIXED_POINT_DEFINITION ::= delta <> digits <>

    --  The caller has checked the initial token is DELTA

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_fixed_point_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let delta_sloc = s.get_token_loc();
            s.scan(); // 跳过 DELTA
            s.t_box(); // 检查 <>

            if matches!(s.get_token(), Token::Digits) {
                s.scan(); // 跳过 DIGITS
                s.t_box(); // 检查 <>
                s.new_node(AstNode::FormalDecimalFixedPointDefinition, delta_sloc)
            } else {
                s.new_node(AstNode::FormalOrdinaryFixedPointDefinition, delta_sloc)
            }
        })
    }

    /*
    ----------------------------------------------------
    -- 12.5.2  Formal Ordinary Fixed Point Definition --
    ----------------------------------------------------

    --  Parsed by P_Formal_Fixed_Point_Definition (12.5.2)

    ---------------------------------------------------
    -- 12.5.2  Formal Decimal Fixed Point Definition --
    ---------------------------------------------------

    --  Parsed by P_Formal_Fixed_Point_Definition (12.5.2)

    ------------------------------------------
    -- 12.5.3  Formal Array Type Definition --
    ------------------------------------------

    --  Parsed by P_Formal_Type_Definition (12.5)

    -------------------------------------------
    -- 12.5.4  Formal Access Type Definition --
    -------------------------------------------

    --  Parsed by P_Formal_Type_Definition (12.5)

    -----------------------------------------
    -- 12.6  Formal Subprogram Declaration --
    -----------------------------------------

    --  FORMAL_SUBPROGRAM_DECLARATION ::=
    --    with SUBPROGRAM_SPECIFICATION [is SUBPROGRAM_DEFAULT];

    --  SUBPROGRAM_DEFAULT ::= DEFAULT_NAME | <>

    --  DEFAULT_NAME ::= NAME

    --  The caller has checked that the initial tokens are WITH FUNCTION or
    --  WITH PROCEDURE, and the initial WITH has been scanned out.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_subprogram_declaration(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let prev_sloc = s.get_prev_token_loc();
            let spec_node = s.subprogram_specification()?;

            let mut box_present = false;
            let mut default_name = NodeId::EMPTY;
            if matches!(s.get_token(), Token::Is) {
                s.t_is(); // 检查 IS

                match s.get_token() {
                    Token::Semicolon => s.scan(), // 跳过 ;
                    Token::Box => {
                        box_present = true;
                        s.scan(); // 跳过 <>
                        s.t_semicolon(); // 检查 ;
                    }
                    _ => {
                        default_name = s.name()?;
                        s.t_semicolon(); // 检查 ;
                    }
                }
            } else {
                s.t_semicolon(); // 检查 ;
            }
            Ok(s.new_node(
                AstNode::FormalSubprogramDeclaration {
                    specification: spec_node,
                    default_name,
                    box_present,
                },
                prev_sloc,
            ))
        })
    }

    /*
    ------------------------------
    -- 12.6  Subprogram Default --
    ------------------------------

    --  Parsed by P_Formal_Procedure_Declaration (12.6)

    ------------------------
    -- 12.6  Default Name --
    ------------------------

    --  Parsed by P_Formal_Procedure_Declaration (12.6)

    --------------------------------------
    -- 12.7  Formal Package Declaration --
    --------------------------------------

    --  FORMAL_PACKAGE_DECLARATION ::=
    --    with package DEFINING_IDENTIFIER
    --      is new generic_package_NAME FORMAL_PACKAGE_ACTUAL_PART;

    --  FORMAL_PACKAGE_ACTUAL_PART ::=
    --    (<>) | [GENERIC_ACTUAL_PART]

    --  The caller has checked that the initial tokens are WITH PACKAGE,
    --  and the initial WITH has been scanned out (so Token = Tok_Package).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn formal_package_declaration(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let def_sloc = s.get_prev_token_loc();
            s.scan(); // 跳过 PACKAGE
            let defining_identifier = s.defining_identifier(IdCheck::Is)?;
            s.t_is(); // 检查 IS
            s.t_new(); // 检查 NEW
            let name = s.qualified_simple_name();

            let mut box_present = false;
            let mut generic_associations = Vec::new();
            if matches!(s.get_token(), Token::LeftParen) {
                let scan_state = s.save_scan_state(); // 位于 (
                s.scan(); // 跳过 (

                if matches!(s.get_token(), Token::Box) {
                    box_present = true;
                    s.scan(); // 跳过 <>
                    s.t_right_paren(); // 检查 )
                } else {
                    s.restore_scan_state(scan_state);
                    generic_associations = s.generic_actual_part_opt();
                }
            }

            s.t_semicolon(); // 检查 ;
            Ok(s.new_node(
                AstNode::FormalPackageDeclaration {
                    defining_identifier,
                    name,
                    generic_associations,
                    box_present,
                },
                def_sloc,
            ))
        })
    }
}
