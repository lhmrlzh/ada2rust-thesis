use lexer::lexer::ScanState;
use lexer::names::AttributeKind;
use lexer::token::{Token, TokenKind};

use crate::chapters::{ch5::SSRec, ch6::PfRec};
use crate::common::NO_LOC;
use crate::error::ParseError;
use crate::mem::{ErrorMsgId, NodeId};
use crate::node::{AstNode, AstNodeKind};
use crate::parser::{ExprForm, Parser};
use crate::scope::{SSEndType, Scope};
use crate::utils::IdCheck;

impl Parser {
    /*
    --  If an initialization expression is present (:= expression), then
    --  it is scanned out and returned, otherwise Empty is returned if no
    --  initialization expression is present. This procedure also handles
    --  certain common error cases cleanly. The parameter P indicates if
    --  a right paren can follow the expression (default = no right paren
    --  allowed).
    */
    // [x]
    pub fn init_expr_opt(&mut self, p: bool) -> NodeId {
        // p 用于限定是否允许有右括号在expression的后面，p == true时允许
        match self.get_token() {
            Token::Colon => {
                // 推测是将 ; 误写为了 :
                if self.token_is_at_end_of_line() {
                    self.t_semicolon();
                    return NodeId::EMPTY;
                }
            }
            Token::ColonEqual | Token::Equal | Token::Is => {}
            token if token.is_token_class_literal() => {
                let scan_state = self.save_scan_state();
                self.scan(); // 跳过 literal
                if !matches!(self.get_token(), Token::Semicolon) {
                    self.restore_scan_state(scan_state);
                } else {
                    self.restore_scan_state(scan_state);
                    return NodeId::EMPTY;
                }
            }
            _ => return NodeId::EMPTY,
        }
        self.t_colon_equal(); // 检查 :=

        if p {
            self.expression()
        } else {
            self.expression_no_right_paren()
        }
    }

    /*
    ----------------------------
    -- 3.1  Basic Declaration --
    ----------------------------

    --  Parsed by P_Basic_Declarative_Items (3.9)

    ------------------------------
    -- 3.1  Defining Identifier --
    ------------------------------

    --  DEFINING_IDENTIFIER ::= IDENTIFIER

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn defining_identifier(&mut self, c: IdCheck) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            match s.get_token() {
                Token::Identifier(_) => {}
                _ => {
                    if s.is_reserved_identifier(c) {
                        s.scan_reserved_identifier();
                    } else {
                        s.t_identifier();
                        return Err(ParseError::Resync);
                    }
                }
            }

            let ident_node = if let Token::Identifier(name) = s.get_token() {
                AstNode::DefiningIdentifier(name.clone())
            } else {
                unreachable!()
            };

            let ident_loc = s.get_token_loc();
            s.scan(); // 跳过 identifier

            Ok(s.new_node(ident_node, ident_loc))
        })
    }

    /*
    -----------------------------
    -- 3.2.1  Type Declaration --
    -----------------------------

    --  TYPE_DECLARATION ::=
    --    FULL_TYPE_DECLARATION
    --  | INCOMPLETE_TYPE_DECLARATION
    --  | PRIVATE_TYPE_DECLARATION
    --  | PRIVATE_EXTENSION_DECLARATION

    --  FULL_TYPE_DECLARATION ::=
    --    type DEFINING_IDENTIFIER [KNOWN_DISCRIMINANT_PART] is TYPE_DEFINITION;
    --  | TASK_TYPE_DECLARATION
    --  | PROTECTED_TYPE_DECLARATION

    --  INCOMPLETE_TYPE_DECLARATION ::=
    --    type DEFINING_IDENTIFIER [DISCRIMINANT_PART];

    --  PRIVATE_TYPE_DECLARATION ::=
    --    type DEFINING_IDENTIFIER [DISCRIMINANT_PART]
    --      is [[abstract] tagged] [limited] private;

    --  PRIVATE_EXTENSION_DECLARATION ::=
    --    type DEFINING_IDENTIFIER [DISCRIMINANT_PART] is
    --      [abstract] new ancestor_SUBTYPE_INDICATION with private;

    --  TYPE_DEFINITION ::=
    --    ENUMERATION_TYPE_DEFINITION  | INTEGER_TYPE_DEFINITION
    --  | REAL_TYPE_DEFINITION         | ARRAY_TYPE_DEFINITION
    --  | RECORD_TYPE_DEFINITION       | ACCESS_TYPE_DEFINITION
    --  | DERIVED_TYPE_DEFINITION

    --  INTEGER_TYPE_DEFINITION ::=
    --    SIGNED_INTEGER_TYPE_DEFINITION
    --    MODULAR_TYPE_DEFINITION

    --  Error recovery: can raise Error_Resync

    --  Note: The processing for full type declaration, incomplete type
    --  declaration, private type declaration and type definition is
    --  included in this function. The processing for concurrent type
    --  declarations is NOT here, but rather in chapter 9 (i.e. this
    --  function handles only declarations starting with TYPE).
    */
    // [x]
    pub fn type_declaration(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let type_loc = s.get_token_loc();
            let type_start_loc = s.get_start_column();
            s.t_type(); // 检查 type
            let ident_node = s.defining_identifier(IdCheck::Is)?;
            let discr_sloc = s.get_token_loc();

            let (unknown_dis, discr_list) = if s.unknown_discriminant_part_opt() {
                (true, Vec::new())
            } else {
                (false, s.known_discriminant_part_opt()?)
            };

            // INCOMPLETE_TYPE_DECLARATION
            if matches!(s.get_token(), Token::Semicolon) {
                s.scan(); // 跳过 ;
                return Ok(s.new_node(
                    AstNode::IncompleteTypeDeclaration {
                        defining_identifier: ident_node,
                        discriminant_specifications: discr_list,
                        unknown_discriminants_present: unknown_dis,
                    },
                    type_loc,
                ));
            }

            // 扫描 is，即除了INCOMPLETE_TYPE_DECLARATION的其他情况
            match s.get_token() {
                Token::Equal => {
                    s.tf_is();
                    s.scan(); // 跳过 = ，本身应该是 IS
                }
                Token::Renames => {
                    s.error_msg("RENAMES should be IS".to_string());
                    s.scan(); // 跳过 RENAMES ，本身应该是 IS
                }
                _ => s.tf_is(),
            }

            // 错误检查
            let mut abstract_present = false;
            let mut abstract_loc = usize::MAX;
            if matches!(s.get_token(), Token::Identifier(_)) {
                let ss = s.save_scan_state(); // 位于第一个 identifier
                s.scan(); // 跳过第一个 identifier
                let flag = matches!(s.get_token(), Token::Identifier(_));
                s.restore_scan_state(ss);

                // 检查第二个token是不是也是 identifier ，并且检查第一个符号的拼写
                if flag
                    && [TokenKind::Abstract, TokenKind::Access, TokenKind::Aliased]
                        .into_iter()
                        .any(|kind| s.bad_spelling_of(kind))
                {}
            }

            if matches!(s.get_token(), Token::Abstract) {
                abstract_present = true;
                abstract_loc = s.get_token_loc();
                s.scan(); // 跳过 ABSTRACT

                if matches!(
                    s.get_token(),
                    Token::Limited | Token::Private | Token::Record | Token::Null
                ) {
                    s.error_msg("TAGGED expected".to_string());
                }
            }

            if matches!(s.get_token(), Token::Aliased) {
                s.error_msg("ALIASED not allowed in type definition".to_string());
                s.scan(); // 跳过 ALIASED
            }

            let typedef_node;
            loop {
                match s.get_token() {
                    Token::Access => {
                        typedef_node = s.access_type_definition(false)?;
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Array => {
                        typedef_node = s.array_type_definition()?;
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Delta => {
                        typedef_node = s.fixed_point_definition();
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Digits => {
                        typedef_node = s.floating_point_definition();
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::In => s.ignore(TokenKind::In),
                    Token::IntegerLiteral(_) => {
                        // 此时可能是 RANGE 漏写了
                        s.t_range(); // 检查 RANGE
                        typedef_node = s.signed_integer_type_definition();
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Null => {
                        typedef_node = s.record_definition();
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::LeftParen => {
                        typedef_node = s.enumeration_type_definition()?;
                        let end_labl = s.new_node(
                            AstNode::Identifier(s.get_node(ident_node).unwrap().get_chars()),
                            s.get_token_loc(),
                        );
                        s.set_comes_from_source(end_labl, false);
                        s.set_end_label(typedef_node, end_labl);
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Mod => {
                        typedef_node = s.modular_type_definition();
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::New => {
                        typedef_node = s.derived_type_def_or_private_ext_decl()?;

                        // 还有一种可能性是PrivateExtensionDeclaration，放在后面处理
                        if let AstNode::DerivedTypeDefinition {
                            record_extension_part, ..
                        } = s.get_node(typedef_node).unwrap()
                        {
                            let record_extension_part = *record_extension_part;

                            if !record_extension_part.is_empty() {
                                let name = s.get_node(ident_node).unwrap().get_chars();
                                let end_labl = s.new_node(AstNode::Identifier(name), s.get_token_loc());
                                s.set_comes_from_source(end_labl, false);
                                s.set_end_label(record_extension_part, end_labl);
                            }
                        }
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Range => {
                        typedef_node = s.signed_integer_type_definition();
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Record => {
                        typedef_node = s.record_definition();
                        let name = s.get_node(ident_node).unwrap().get_chars();
                        let end_labl = s.new_node(AstNode::Identifier(name), s.get_token_loc());
                        s.set_comes_from_source(end_labl, false);
                        s.set_end_label(typedef_node, end_labl);

                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Tagged => {
                        s.scan(); // 跳过 TAGGED

                        if matches!(s.get_token(), Token::Abstract) {
                            s.error_msg("ABSTRACT must come before TAGGED".to_string());
                            abstract_present = true;
                            abstract_loc = s.get_token_loc();
                            s.scan(); // 跳过 ABSTRACT
                        }

                        if matches!(s.get_token(), Token::Limited) {
                            s.scan(); // 跳过 LIMITED

                            if matches!(s.get_token(), Token::Private) {
                                // TAGGED LIMITED PRIVATE
                                s.scan(); // 跳过 PRIVATE
                                s.tf_semicolon(); // 检查 ;
                                return Ok(s.new_node(
                                    AstNode::PrivateTypeDeclaration {
                                        defining_identifier: ident_node,
                                        discriminant_specifications: discr_list,
                                        unknown_discriminants_present: unknown_dis,
                                        abstract_present,
                                        tagged_present: true,
                                        limited_present: true,
                                    },
                                    type_loc,
                                ));
                            } else {
                                // TAGGED LIMITED RECORD
                                typedef_node = s.record_definition();
                                if let AstNode::RecordDefinition {
                                    tagged_present,
                                    limited_present,
                                    ..
                                } = s.get_node_mut(typedef_node).unwrap()
                                {
                                    *tagged_present = true;
                                    *limited_present = true;
                                }
                                let name = s.get_node(ident_node).unwrap().get_chars();
                                let end_labl = s.new_node(AstNode::Identifier(name), s.get_token_loc());
                                s.set_comes_from_source(end_labl, false);
                                s.set_end_label(typedef_node, end_labl);
                            }
                        } else {
                            if matches!(s.get_token(), Token::Private) {
                                // TAGGED PRIVATE
                                s.scan(); // 跳过 PRIVATE
                                s.tf_semicolon(); // 检查 ;
                                return Ok(s.new_node(
                                    AstNode::PrivateTypeDeclaration {
                                        defining_identifier: ident_node,
                                        discriminant_specifications: discr_list,
                                        unknown_discriminants_present: unknown_dis,
                                        abstract_present,
                                        tagged_present: true,
                                        limited_present: false,
                                    },
                                    type_loc,
                                ));
                            } else {
                                // TAGGED RECORD
                                typedef_node = s.record_definition();
                                if let AstNode::RecordDefinition { tagged_present, .. } =
                                    s.get_node_mut(typedef_node).unwrap()
                                {
                                    *tagged_present = true;
                                } else {
                                    unreachable!();
                                }
                                let name = s.get_node(ident_node).unwrap().get_chars();
                                let end_labl = s.new_node(AstNode::Identifier(name), s.get_token_loc());
                                s.set_comes_from_source(end_labl, false);
                                s.set_end_label(typedef_node, end_labl);
                            }
                        }

                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Private => {
                        s.scan(); // 跳过 PRIVATE
                        s.tf_semicolon(); // 检查 ;
                        return Ok(s.new_node(
                            AstNode::PrivateTypeDeclaration {
                                defining_identifier: ident_node,
                                discriminant_specifications: discr_list,
                                unknown_discriminants_present: unknown_dis,
                                abstract_present,
                                tagged_present: false,
                                limited_present: false,
                            },
                            type_loc,
                        ));
                    }
                    Token::Limited => {
                        s.scan(); // 跳过 LIMITED
                        loop {
                            match s.get_token() {
                                Token::Tagged => {
                                    s.error_msg("TAGGED must come before LIMITED".to_string());
                                    s.scan();
                                }
                                Token::Abstract => {
                                    s.error_msg("ABSTRACT must come before LIMITED".to_string());
                                    s.scan();
                                }
                                _ => break,
                            }
                        }

                        if matches!(s.get_token(), Token::Record | Token::Null) {
                            typedef_node = s.record_definition();
                            if let AstNode::RecordDefinition { limited_present, .. } =
                                s.get_node_mut(typedef_node).unwrap()
                            {
                                *limited_present = true;
                            } else {
                                unreachable!();
                            }
                        } else {
                            s.t_private(); // 检查 PRIVATE
                            s.tf_semicolon(); // 检查 ;
                            return Ok(s.new_node(
                                AstNode::PrivateTypeDeclaration {
                                    defining_identifier: ident_node,
                                    discriminant_specifications: discr_list,
                                    unknown_discriminants_present: unknown_dis,
                                    abstract_present,
                                    tagged_present: false,
                                    limited_present: true,
                                },
                                type_loc,
                            ));
                        }
                        s.tf_semicolon(); // 检查 ;
                        break;
                    }
                    Token::Identifier(_) => {
                        if !s.token_is_at_start_of_line() {
                            // 同一行的情况下推测是少写了个 NEW，例如：
                            // type X is Integer ...
                            typedef_node = s.derived_type_def_or_private_ext_decl()?;
                            s.tf_semicolon(); // 检查 ;
                        } else if s.get_start_column() <= type_start_loc {
                            // 新一行且缩进小于等于TYPE的位置，认为是缺少了定义
                            s.error_msg("type definition expected".to_string());
                            typedef_node = NodeId::ERROR;
                        } else {
                            // 缩进大于TYPE的位置，可能缺失了RECORD，例如：
                            // type X is
                            //    a : Integer
                            //    ...
                            typedef_node = s.record_definition();
                            s.tf_semicolon(); // 检查 ;
                        }
                        break;
                    }
                    _ => {
                        if [
                            TokenKind::Access,
                            TokenKind::Array,
                            TokenKind::Delta,
                            TokenKind::Digits,
                            TokenKind::Limited,
                            TokenKind::Private,
                            TokenKind::Range,
                            TokenKind::Record,
                            TokenKind::Tagged,
                        ]
                        .into_iter()
                        .all(|t| !s.bad_spelling_of(t))
                        {
                            s.error_msg("type definition expected".to_string());
                            return Err(ParseError::Resync);
                        }
                    }
                }
            }

            // PRIVATE_EXTENSION_DECLARION 字段补充
            if let AstNode::PrivateExtensionDeclaration {
                defining_identifier: def_identifier,
                discriminant_specifications,
                unknown_discriminants_present,
                abstract_present: abs_present,
                ..
            } = s.get_node_mut(typedef_node).unwrap()
            {
                *def_identifier = ident_node;
                *discriminant_specifications = discr_list;
                *unknown_discriminants_present = unknown_dis;
                *abs_present = abstract_present;

                s.set_sloc(typedef_node, type_loc);
                return Ok(typedef_node);
            }

            if let AstNode::RecordDefinition {
                abstract_present: abs_present,
                ..
            } = s.get_node_mut(typedef_node).unwrap()
            {
                *abs_present = abstract_present;
            } else if let AstNode::DerivedTypeDefinition {
                abstract_present: abs_present,
                record_extension_part,
                ..
            } = s.get_node_mut(typedef_node).unwrap()
                && !record_extension_part.is_empty()
            {
                *abs_present = abstract_present;
            } else if abstract_present {
                s.error_msg("ABSTRACT not allowed here, ignored".to_string());
            }

            if unknown_dis {
                s.error_msg("Full type declaration cannot have unknown discriminants".to_string());
            }

            Ok(s.new_node(
                AstNode::FullTypeDeclaration {
                    defining_identifier: ident_node,
                    discriminant_specifications: discr_list,
                    type_definition: typedef_node,
                },
                type_loc,
            ))
        })
    }

    /*
    ----------------------------------
    -- 3.2.1  Full Type Declaration --
    ----------------------------------

    --  Parsed by P_Type_Declaration (3.2.1)

    ----------------------------
    -- 3.2.1  Type Definition --
    ----------------------------

    --  Parsed by P_Type_Declaration (3.2.1)

    --------------------------------
    -- 3.2.2  Subtype Declaration --
    --------------------------------

    --  SUBTYPE_DECLARATION ::=
    --    subtype DEFINING_IDENTIFIER is SUBTYPE_INDICATION;

    --  The caller has checked that the initial token is SUBTYPE

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn subtype_declaration(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let decl_sloc = s.get_token_loc();
            s.scan(); // 跳过 SUBTYPE
            let defining_identifier = s.defining_identifier(IdCheck::Is)?;

            s.tf_is(); // 检查 IS

            if matches!(s.get_token(), Token::New) {
                s.error_msg("NEW ignored (only allowed in type declaration)".to_string());
                s.scan(); // 跳过 NEW
            }

            let subtype_indication = s.subtype_indication()?;
            s.tf_semicolon(); // 检查 ;
            Ok(s.new_node(
                AstNode::SubtypeDeclaration {
                    defining_identifier,
                    subtype_indication,
                },
                decl_sloc,
            ))
        })
    }

    /*
    -------------------------------
    -- 3.2.2  Subtype Indication --
    -------------------------------

    --  SUBTYPE_INDICATION ::=
    --    SUBTYPE_MARK [CONSTRAINT]

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn subtype_indication(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            if matches!(s.get_token(), Token::Identifier(_) | Token::OperatorSymbol(_)) {
                let subtype_mark = s.subtype_mark();
                s.subtype_indication_preparsed(subtype_mark, Vec::new())
            } else if matches!(s.get_token(), Token::Record) {
                s.error_msg("anonymous record definitions are not permitted".to_string());
                let _junk = s.record_definition();
                s.scope_clean_up();
                Ok(NodeId::ERROR)
            } else {
                s.error_msg("subtype indication expected".to_string());
                s.error_msg(format!("get {}", s.get_token()));
                Err(ParseError::Resync)
            }
        })
    }

    /*
    --  The following function is identical except that it is called with
    --  the subtype mark already scanned out, and it scans out the constraint
    --  要求传入的 subtype_mark 已提前检查过，否则会内存泄漏

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn subtype_indication_preparsed(
        &mut self,
        subtype_mark: NodeId,
        nodes_created: Vec<NodeId>,
    ) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let indic_loc = s.get_token_loc();
            let constraint = match s.constraint_opt() {
                Ok(node) => node,
                err => {
                    s.remove_nodes_from_table(nodes_created);
                    return err;
                }
            };

            if constraint.is_empty() {
                s.scope_commit_nodes(nodes_created);
                Ok(subtype_mark)
            } else {
                let subtype_mark = s.check_subtype_mark(subtype_mark, nodes_created);
                Ok(s.new_node(
                    AstNode::SubtypeIndication {
                        subtype_mark,
                        constraint,
                    },
                    indic_loc,
                ))
            }
        })
    }

    /*
    -------------------------
    -- 3.2.2  Subtype Mark --
    -------------------------

    --  SUBTYPE_MARK ::= subtype_NAME;

    --  Note: The subtype mark which appears after an IN or NOT IN
    --  operator is parsed by P_Range_Or_Subtype_Mark (3.5)

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn subtype_mark(&mut self) -> NodeId {
        match self.subtype_mark_resync() {
            Ok(subtype_mark) => subtype_mark,
            Err(ParseError::Resync) => NodeId::ERROR,
            _ => unreachable!(),
        }
    }

    /*
    --  This routine differs from P_Subtype_Mark in that it insists that an
    --  identifier be present, and if it is not, it raises Error_Resync.

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn subtype_mark_resync(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            if matches!(s.get_token(), Token::Access) {
                s.error_msg("anonymous access type definition not allowed here".to_string());
                s.scan(); // 跳过 ACCESS
            }

            if matches!(s.get_token(), Token::Array) {
                s.error_msg("anonymous array definition not allowed here".to_string());
                let _junk = s.array_type_definition()?;
                s.scope_clean_up();
                Ok(NodeId::ERROR)
            } else {
                let (type_node, nodes_created) =
                    s.scope_exec_throw_without_commit(|s| s.qualified_simple_name_resync())?;

                if matches!(s.get_token(), Token::Apostrophe) {
                    s.subtype_mark_attribute(type_node, nodes_created)
                } else {
                    s.scope_commit_nodes(nodes_created);
                    Ok(type_node)
                }
            }
        })
    }

    /*
    --  The following function is called to scan out a subtype mark attribute.
    --  The caller has already scanned out the subtype mark, which is passed in
    --  as the argument, and has checked that the current token is apostrophe.

    --  Only a special subclass of attributes, called type attributes
    --  (see Snames package) are allowed in this syntactic position.

    --  Note: if the apostrophe is followed by other than an identifier, then
    --  the input expression is returned unchanged, and the scan pointer is
    --  left pointing to the apostrophe.

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn subtype_mark_attribute(
        &mut self,
        type_node: NodeId,
        nodes_created: Vec<NodeId>,
    ) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let mut prefix = s.check_subtype_mark(type_node, nodes_created);
            if prefix.is_error() {
                return Err(ParseError::Resync);
            }

            loop {
                let scan_state = s.save_scan_state();
                s.scan(); // 跳过 '

                match s.get_token() {
                    Token::Identifier(ident) => {
                        if !AttributeKind::is_type_attribute_name(ident) {
                            s.error_msg("attribute & may not be used in a subtype mark".to_string());
                            return Err(ParseError::Resync);
                        }
                        let attribute_name = AttributeKind::from_name(ident);
                        let prefix_sloc = s.get_prev_token_loc();
                        prefix = s.new_node(
                            AstNode::AttributeReference {
                                prefix,
                                attribute_name,
                                expression: NodeId::EMPTY,
                            },
                            prefix_sloc,
                        );
                        s.scan(); // 跳过当前的 identifier
                    }
                    _ => {
                        s.restore_scan_state(scan_state);
                        return Ok(prefix); // 此时没有属性
                    }
                }

                if !matches!(s.get_token(), Token::Apostrophe) {
                    break;
                }
            }

            Ok(prefix)
        })
    }

    /*
    -----------------------
    -- 3.2.2  Constraint --
    -----------------------

    --  CONSTRAINT ::= SCALAR_CONSTRAINT | COMPOSITE_CONSTRAINT

    --  SCALAR_CONSTRAINT ::=
    --    RANGE_CONSTRAINT | DIGITS_CONSTRAINT | DELTA_CONSTRAINT

    --  COMPOSITE_CONSTRAINT ::=
    --    INDEX_CONSTRAINT | DISCRIMINANT_CONSTRAINT

    --  If no constraint is present, this function returns Empty

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn constraint_opt(&mut self) -> Result<NodeId, ParseError> {
        [
            TokenKind::Range,
            TokenKind::Digits,
            TokenKind::Delta,
            TokenKind::LeftParen,
            TokenKind::In,
        ]
        .into_iter()
        .any(|t: TokenKind| self.bad_spelling_of(t));

        match self.get_token() {
            Token::Range => Ok(self.range_constraint()),
            Token::Digits => Ok(self.digits_constraint()),
            Token::Delta => Ok(self.delta_constraint()),
            Token::LeftParen => self.index_or_discriminant_constraint(),
            Token::In => {
                self.ignore(TokenKind::In);
                self.constraint_opt()
            }
            _ => Ok(NodeId::EMPTY),
        }
    }

    /*
    ------------------------------
    -- 3.2.2  Scalar Constraint --
    ------------------------------

    --  Parsed by P_Constraint_Opt (3.2.2)

    ---------------------------------
    -- 3.2.2  Composite Constraint --
    ---------------------------------

    --  Parsed by P_Constraint_Opt (3.2.2)

    --------------------------------------------------------
    -- 3.3  Identifier Declarations (Also 7.4, 8.5, 11.1) --
    --------------------------------------------------------

    --  This routine scans out a declaration starting with an identifier:

    --  OBJECT_DECLARATION ::=
    --    DEFINING_IDENTIFIER_LIST : [aliased] [constant]
    --      SUBTYPE_INDICATION [:= EXPRESSION];
    --  | DEFINING_IDENTIFIER_LIST : [aliased] [constant]
    --      ARRAY_TYPE_DEFINITION [:= EXPRESSION];
    --  | SINGLE_TASK_DECLARATION (在 ch9.rs 中解析了)
    --  | SINGLE_PROTECTED_DECLARATION (在 ch9.rs 中解析了)

    --  NUMBER_DECLARATION ::=
    --    DEFINING_IDENTIFIER_LIST : constant := static_EXPRESSION;

    --  OBJECT_RENAMING_DECLARATION ::=
    --    DEFINING_IDENTIFIER : SUBTYPE_MARK renames object_NAME;

    --  EXCEPTION_RENAMING_DECLARATION ::=
    --    DEFINING_IDENTIFIER : exception renames exception_NAME;

    --  EXCEPTION_DECLARATION ::=
    --    DEFINING_IDENTIFIER_LIST : exception;

    --  Note that the ALIASED indication in an object declaration is
    --  marked by a flag in the parent node.

    --  The caller has checked that the initial token is an identifier

    --  The value returned is a list of declarations, one for each identifier
    --  in the list (as described in Sinfo, we always split up multiple
    --  declarations into the equivalent sequence of single declarations
    --  using the More_Ids and Prev_Ids flags to preserve the source).

    --  If the identifier turns out to be a probable statement rather than
    --  an identifier, then the scan is left pointing to the identifier and
    --  No_List is returned.

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn identifier_declarations_append(
        &mut self,
        decls: &mut Vec<NodeId>,
        in_spec: bool,
    ) -> Result<bool, ParseError> {
        self.scope_exec_throw(|s| {
            let ident_sloc = s.get_token_loc();
            let mut scan_state = s.save_scan_state(); // 位于 identifier
            let mut idents = vec![s.defining_identifier(IdCheck::CommaColon)?];

            match s.get_token() {
                Token::Colon => s.scan(), // 跳过 :
                Token::Comma => {
                    while s.comma_present() {
                        idents.push(s.defining_identifier(IdCheck::CommaColon)?);
                    }
                    s.t_colon(); // 检查 :
                }
                Token::ColonEqual => {
                    s.scan(); // 跳过 :=
                    if matches!(s.get_token(), Token::Constant) {
                        s.error_msg("colon expected".to_string());
                    } else {
                        s.restore_scan_state(scan_state); // 回到 identifier
                        s.scope_clean_up();
                        return Ok(s.statement_when_declaration_expected(decls, in_spec));
                    }
                }
                Token::Is => {
                    s.restore_scan_state(scan_state);
                    s.scope_clean_up();
                    decls.push(s.type_declaration()?); // 推测是漏写了 TYPE
                    return Ok(false);
                }
                _ => {
                    s.restore_scan_state(scan_state);
                    s.scope_clean_up();
                    if [
                        TokenKind::Function,
                        TokenKind::Procedure,
                        TokenKind::Package,
                        TokenKind::Pragma,
                        TokenKind::Protected,
                        TokenKind::Generic,
                        TokenKind::Subtype,
                        TokenKind::Type,
                        TokenKind::Task,
                        TokenKind::Use,
                        TokenKind::For,
                    ]
                    .into_iter()
                    .any(|kind| s.bad_spelling_of(kind))
                    {
                        return Ok(false);
                    } else {
                        s.set_declaration_expected();
                        s.resync_past_semicolon();
                        return Ok(false);
                    }
                }
            }

            if matches!(s.get_token(), Token::Identifier(_)) {
                let ss = s.save_scan_state(); // 位于 identifier
                s.scan(); // 跳过 identifier
                let flag = matches!(s.get_token(), Token::Identifier(_));
                s.restore_scan_state(ss);

                // NOTE: 逻辑修改，我们不打算支持 Access [par-ch3.adb:1262]
                // 检查两个 identifier 的错误情况（即前一个可能误写了 ALIASED 或者 CONSTANT）
                let _ = flag && (s.bad_spelling_of(TokenKind::Aliased) || s.bad_spelling_of(TokenKind::Constant));
            }

            let mut num_idents = idents.len();
            if num_idents > 1 {
                scan_state = s.save_scan_state();
            }

            // NOTE：逻辑修改，循环入口点修改到 : 之后，避免重复输出错误信息 [par-ch3.adb:1540-1541]
            let mut first_time = true;
            for ident in idents {
                let decl_kind;
                let mut init_expr_or_name = NodeId::EMPTY;
                let mut aliased_present = false;
                let mut constant_present = false;
                let mut object_definition = NodeId::EMPTY;
                match s.get_token() {
                    Token::Constant => {
                        let con_loc = s.get_token_loc();
                        s.scan(); // 跳过 CONSTANT
                        init_expr_or_name = s.init_expr_opt(false);

                        if !init_expr_or_name.is_empty() {
                            decl_kind = AstNodeKind::NumberDeclaration;
                        } else {
                            decl_kind = AstNodeKind::ObjectDeclaration;
                            constant_present = true;
                            if matches!(s.get_token(), Token::Aliased) {
                                s.error_msg("ALIASED should be before CONSTANT".to_string());
                                s.scan(); // 跳过 ALIASED
                                aliased_present = true;
                            }

                            if matches!(s.get_token(), Token::Array) {
                                object_definition = s.array_type_definition()?;
                            } else {
                                object_definition = s.subtype_indication()?;
                            }

                            if matches!(s.get_token(), Token::Renames) {
                                s.error_msg("CONSTANT not permitted in renaming declaration".to_string());
                                s.scan(); // 跳过 RENAMES
                                let _ = s.scope_exec_throw(|s| {
                                    let _junk = s.name()?;
                                    s.scope_clean_up();
                                    Ok(())
                                })?;
                            }
                        }
                    }
                    Token::Exception => {
                        s.scan(); // 跳过 EXCEPTION

                        if s.token_is_renames() {
                            s.no_list(num_idents);
                            decl_kind = AstNodeKind::ExceptionRenamingDeclaration;
                            init_expr_or_name = s.qualified_simple_name_resync()?;
                            let _ = s.no_constraint()?;
                        } else {
                            decl_kind = AstNodeKind::ExceptionDeclaration;
                        }
                    }
                    Token::Aliased => {
                        s.scan(); // 跳过 ALIASED
                        decl_kind = AstNodeKind::ObjectDeclaration;
                        aliased_present = true;

                        if matches!(s.get_token(), Token::Constant) {
                            s.scan(); // 跳过 CONSTANT
                            constant_present = true;
                        }

                        object_definition = if matches!(s.get_token(), Token::Array) {
                            s.array_type_definition()?
                        } else {
                            s.subtype_indication()?
                        };
                    }
                    Token::Array => {
                        decl_kind = AstNodeKind::ObjectDeclaration;
                        object_definition = s.array_type_definition()?;
                    }
                    _ => {
                        object_definition = s.subtype_mark();

                        if s.token_is_renames() {
                            s.no_list(num_idents);
                            decl_kind = AstNodeKind::ObjectRenamingDeclaration;
                            init_expr_or_name = s.name()?;
                        } else {
                            decl_kind = AstNodeKind::ObjectDeclaration;
                            object_definition = s.subtype_indication_preparsed(object_definition, Vec::new())?;

                            if s.token_is_renames() {
                                s.error_msg("constraint not allowed in object renaming declaration".to_string());
                                return Err(ParseError::Resync);
                            }
                        }
                    }
                }

                let init_loc = s.get_token_loc();
                let init_epxr = s.scope_exec(|s| {
                    let init_epxr = s.init_expr_opt(false);
                    if !init_epxr.is_empty() && decl_kind != AstNodeKind::ObjectDeclaration {
                        s.error_msg("initialization not allowed here".to_string());
                        s.scope_clean_up();
                        NodeId::EMPTY
                    } else {
                        init_epxr
                    }
                });
                s.tf_semicolon(); // 检查 ;

                let decl_node = match decl_kind {
                    AstNodeKind::ObjectDeclaration => s.new_node(
                        AstNode::ObjectDeclaration {
                            defining_identifier: ident,
                            object_definition,
                            expression: init_epxr,
                            aliased_present,
                            constant_present,
                        },
                        ident_sloc,
                    ),
                    AstNodeKind::ObjectRenamingDeclaration => s.new_node(
                        AstNode::ObjectRenamingDeclaration {
                            defining_identifier: ident,
                            subtype_mark: object_definition,
                            name: init_expr_or_name,
                        },
                        ident_sloc,
                    ),
                    AstNodeKind::NumberDeclaration => s.new_node(
                        AstNode::NumberDeclaration {
                            defining_identifier: ident,
                            expression: init_expr_or_name,
                        },
                        ident_sloc,
                    ),
                    AstNodeKind::ExceptionDeclaration => s.new_node(
                        AstNode::ExceptionDeclaration {
                            defining_identifier: ident,
                        },
                        ident_sloc,
                    ),
                    AstNodeKind::ExceptionRenamingDeclaration => s.new_node(
                        AstNode::ExceptionRenamingDeclaration {
                            defining_identifier: ident,
                            name: init_expr_or_name,
                        },
                        ident_sloc,
                    ),
                    _ => unreachable!("前面已经限定过类型"),
                };

                decls.push(decl_node);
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

            Ok(false)
        })
    }

    /*
    --  This procedure is called in renames cases to make sure that we do
    --  not have more than one identifier. If we do have more than one
    --  then an error message is issued (and the declaration is split into
    --  multiple declarations)
    */
    // [x]
    fn no_list(&mut self, num_idents: usize) {
        if num_idents > 1 {
            self.error_msg("identifier list not allowed for RENAMES".to_string());
        }
    }

    /*
    --  Checks if current token is RENAMES, and if so, scans past it and
    --  returns True, otherwise returns False. Includes checking for some
    --  common error cases.
    */
    // [x]
    fn token_is_renames(&mut self) -> bool {
        if matches!(self.get_token(), Token::Colon) {
            let scan_state = self.save_scan_state(); // 位于 :
            self.scan(); // 跳过 :
            let _ = self.bad_spelling_of(TokenKind::Renames);

            if matches!(self.get_token(), Token::Renames) {
                self.error_msg("extra \":\" ignored".to_string());
                self.scan(); // 跳过 RENAMES
                true
            } else {
                self.restore_scan_state(scan_state);
                false
            }
        } else {
            let _ = self.bad_spelling_of(TokenKind::Renames);

            if matches!(self.get_token(), Token::Renames) {
                self.scan(); // 跳过 RENAMES
                true
            } else {
                false
            }
        }
    }

    /*
    -------------------------------
    -- 3.3.1  Object Declaration --
    -------------------------------

    --  OBJECT_DECLARATION ::=
    --    DEFINING_IDENTIFIER_LIST : [aliased] [constant]
    --      SUBTYPE_INDICATION [:= EXPRESSION];
    --  | DEFINING_IDENTIFIER_LIST : [aliased] [constant]
    --      ARRAY_TYPE_DEFINITION [:= EXPRESSION];
    --  | SINGLE_TASK_DECLARATION
    --  | SINGLE_PROTECTED_DECLARATION

    --  Cases starting with TASK are parsed by P_Task (9.1)
    --  Cases starting with PROTECTED are parsed by P_Protected (9.4)
    --  All other cases are parsed by P_Identifier_Declarations (3.3)

    -------------------------------------
    -- 3.3.1  Defining Identifier List --
    -------------------------------------

    --  DEFINING_IDENTIFIER_LIST ::=
    --    DEFINING_IDENTIFIER {, DEFINING_IDENTIFIER}

    --  Always parsed by the construct in which it appears. See special
    --  section on "Handling of Defining Identifier Lists" in this unit.

    -------------------------------
    -- 3.3.2  Number Declaration --
    -------------------------------

    --  Parsed by P_Identifier_Declarations (3.3)

    -------------------------------------------------------------------------
    -- 3.4  Derived Type Definition or Private Extension Declaration (7.3) --
    -------------------------------------------------------------------------

    --  DERIVED_TYPE_DEFINITION ::=
    --    [abstract] new parent_SUBTYPE_INDICATION
    --    [RECORD_EXTENSION_PART]

    --  PRIVATE_EXTENSION_DECLARATION ::=
    --     type DEFINING_IDENTIFIER [DISCRIMINANT_PART] is
    --       [abstract] new ancestor_SUBTYPE_INDICATION with PRIVATE;

    --  RECORD_EXTENSION_PART ::= with RECORD_DEFINITION

    --  The caller has already scanned out the part up to the NEW, and Token
    --  either contains Tok_New (or ought to, if it doesn't this procedure
    --  will post an appropriate "NEW expected" message).

    --  Note: the caller is responsible for filling in the Sloc field of
    --  the returned node in the private extension declaration case as
    --  well as the stuff relating to the discriminant part.

    --  Error recovery: can raise Error_Resync;
    */
    // [x]
    pub fn derived_type_def_or_private_ext_decl(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let def_or_decl_sloc = s.get_token_loc();
            s.t_new(); // 检查 NEW

            if matches!(s.get_token(), Token::Abstract) {
                s.error_msg("ABSTRACT must come before NEW, not after".to_string());
                s.scan(); // 跳过 ABSTRACT
            }

            let subtype_indication = s.subtype_indication()?;
            let mut record_extension_part = NodeId::EMPTY;

            // 接受漏写 with 的情况
            // 1. type X is new Y record ...
            // 2. type X is new Y null record
            if matches!(s.get_token(), Token::With | Token::Record | Token::Null) {
                s.t_with(); // 检查 WITH

                if matches!(s.get_token(), Token::Limited) {
                    s.error_msg("LIMITED keyword not allowed in private extension".to_string());
                    s.scan(); // 跳过 LIMITED
                }

                if matches!(s.get_token(), Token::Private) {
                    s.scan(); // 跳过 PRIVATE
                    let typedecl_node = s.new_node(
                        AstNode::PrivateExtensionDeclaration {
                            subtype_indication,
                            // 以下为 default
                            defining_identifier: NodeId::EMPTY,
                            discriminant_specifications: Vec::new(),
                            unknown_discriminants_present: false,
                            abstract_present: false,
                        },
                        NO_LOC,
                    );
                    return Ok(typedecl_node);
                } else {
                    record_extension_part = s.record_definition();
                }
            }

            Ok(s.new_node(
                AstNode::DerivedTypeDefinition {
                    subtype_indication,
                    record_extension_part,
                    // 以下为 default
                    abstract_present: false,
                },
                def_or_decl_sloc,
            ))
        })
    }

    /*
    ---------------------------
    -- 3.5  Range Constraint --
    ---------------------------

    --  RANGE_CONSTRAINT ::= range RANGE

    --  The caller has checked that the initial token is RANGE

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn range_constraint(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let range_sloc = s.get_token_loc();
            s.scan(); // 跳过 RANGE
            let range_expression = s.range();
            s.new_node(AstNode::RangeConstraint { range_expression }, range_sloc)
        })
    }

    /*
    ----------------
    -- 3.5  Range --
    ----------------

    --  RANGE ::=
    --    RANGE_ATTRIBUTE_REFERENCE | SIMPLE_EXPRESSION .. SIMPLE_EXPRESSION

    --  Note: the range that appears in a membership test is parsed by
    --  P_Range_Or_Subtype_Mark (3.5).

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn range(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let expr_node = s.simple_expression_or_range_attribute();
            if s.expr_form == ExprForm::RangeAttr {
                expr_node
            } else if matches!(s.get_token(), Token::DotDot) {
                let range_loc = s.get_token_loc();
                let low_bound = expr_node;
                s.scan(); // 跳过 ..
                let high_bound = s.expression();
                s.check_simple_expression(high_bound);
                s.new_node(AstNode::Range { low_bound, high_bound }, range_loc)
            } else {
                s.t_dot_dot(); // 检查 ..
                s.scope_clean_up();
                NodeId::ERROR
            }
        })
    }

    /*
    ----------------------------------
    -- 3.5  P_Range_Or_Subtype_Mark --
    ----------------------------------

    --  RANGE ::=
    --    RANGE_ATTRIBUTE_REFERENCE
    --  | SIMPLE_EXPRESSION .. SIMPLE_EXPRESSION

    --  This routine scans out the range or subtype mark that forms the right
    --  operand of a membership test.

    --  Note: as documented in the Sinfo interface, although the syntax only
    --  allows a subtype mark, we in fact allow any simple expression to be
    --  returned from this routine. The semantics is responsible for issuing
    --  an appropriate message complaining if the argument is not a name.
    --  This simplifies the coding and error recovery processing in the
    --  parser, and in any case it is preferable not to consider this a
    --  syntax error and to continue with the semantic analysis.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn range_or_subtype_mark(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let (expr_node, nodes_created) = s.scope_exec_without_commit(|s| s.simple_expression_or_range_attribute());
            if s.expr_form == ExprForm::RangeAttr {
                s.scope_commit_nodes(nodes_created);
                Ok(expr_node)
            } else if matches!(s.get_token(), Token::DotDot) {
                s.scope_commit_nodes(nodes_created);
                let range_sloc = s.get_token_loc();
                let low_bound = expr_node;
                s.check_simple_expression(low_bound);
                s.scan(); // 跳过 ..
                let high_bound = s.simple_expression();
                Ok(s.new_node(AstNode::Range { low_bound, high_bound }, range_sloc))
            } else if s.expr_form == ExprForm::SimpleName
                || matches!(s.get_node(expr_node).unwrap(), AstNode::AttributeReference { .. })
            {
                match s.get_token() {
                    Token::Range => {
                        s.remove_nodes_from_table(nodes_created);
                        s.error_msg("range constraint not allowed in membership test".to_string());
                        s.scan(); // 跳过 RANGE
                        Err(ParseError::Resync)
                    }
                    Token::Digits | Token::Delta => {
                        s.remove_nodes_from_table(nodes_created);
                        s.error_msg("accuracy definition not allowed in membership test".to_string());
                        s.scan(); // 跳过 DIGITS 或者 DELTA
                        Err(ParseError::Resync)
                    }
                    Token::Apostrophe => s.subtype_mark_attribute(expr_node, nodes_created),
                    _ => {
                        s.scope_commit_nodes(nodes_created);
                        Ok(expr_node)
                    }
                }
            } else {
                s.scope_commit_nodes(nodes_created);
                Ok(expr_node)
            }
        })
    }

    /*
    ----------------------------------------
    -- 3.5.1  Enumeration Type Definition --
    ----------------------------------------

    --  ENUMERATION_TYPE_DEFINITION ::=
    --    (ENUMERATION_LITERAL_SPECIFICATION
    --      {, ENUMERATION_LITERAL_SPECIFICATION})

    --  The caller has already scanned out the TYPE keyword

    --  Error recovery: can raise Error_Resync;
    */
    // [x]
    pub fn enumeration_type_definition(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let enum_sloc = s.get_token_loc();
            let mut literals = Vec::new();
            s.t_left_paren(); // 检查 (

            loop {
                literals.push(s.enumeration_literal_specification()?);
                if !s.comma_present() {
                    break;
                }
            }

            s.t_right_paren(); // 检查 )

            Ok(s.new_node(AstNode::EnumerationTypeDefinition { literals }, enum_sloc))
        })
    }

    /*
    ----------------------------------------------
    -- 3.5.1  Enumeration Literal Specification --
    ----------------------------------------------

    --  ENUMERATION_LITERAL_SPECIFICATION ::=
    --    DEFINING_IDENTIFIER | DEFINING_CHARACTER_LITERAL

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn enumeration_literal_specification(&mut self) -> Result<NodeId, ParseError> {
        if matches!(self.get_token(), Token::CharLiteral(_)) {
            Ok(self.defining_character_literal())
        } else {
            self.defining_identifier(IdCheck::CommaRightParen)
        }
    }

    /*
    ---------------------------------------
    -- 3.5.1  Defining_Character_Literal --
    ---------------------------------------

    --  DEFINING_CHARACTER_LITERAL ::= CHARACTER_LITERAL

    --  Error recovery: cannot raise Error_Resync

    --  The caller has checked that the current token is a character literal
    */
    // [x]
    pub fn defining_character_literal(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let literal_node = if let Token::CharLiteral(c) = s.get_token() {
                s.new_node(AstNode::DefiningCharacterLiteral(*c), s.get_token_loc())
            } else {
                unreachable!("已经检查过token类型必须为CharLiteral");
            };
            s.scan(); // 跳过 character_literal
            literal_node
        })
    }

    /*
    ------------------------------------
    -- 3.5.4  Integer Type Definition --
    ------------------------------------

    --  Parsed by P_Type_Declaration (3.2.1)

    -------------------------------------------
    -- 3.5.4  Signed Integer Type Definition --
    -------------------------------------------

    --  SIGNED_INTEGER_TYPE_DEFINITION ::=
    --    range static_SIMPLE_EXPRESSION .. static_SIMPLE_EXPRESSION

    --  Normally the initial token on entry is RANGE, but in some
    --  error conditions, the range token was missing and control is
    --  passed with Token pointing to first token of the first expression.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn signed_integer_type_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let def_sloc = s.get_token_loc();
            if matches!(s.get_token(), Token::Range) {
                s.scan(); // 跳过 RANGE
            }

            let low_bound = s.expression();
            s.check_simple_expression(low_bound);
            s.t_dot_dot(); // 检查 ..
            let high_bound = s.expression();
            s.check_simple_expression(high_bound);
            s.new_node(AstNode::SignedIntegerTypeDefinition { low_bound, high_bound }, def_sloc)
        })
    }

    /*
    ------------------------------------
    -- 3.5.4  Modular Type Definition --
    ------------------------------------

    --  MODULAR_TYPE_DEFINITION ::= mod static_EXPRESSION

    --  The caller has checked that the initial token is MOD

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn modular_type_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let def_sloc = s.get_token_loc();
            s.scan(); // 跳过 MOD
            let mut expression = s.expression_no_right_paren();

            if matches!(s.get_token(), Token::DotDot) {
                s.error_msg("range not allowed for modular type".to_string());
                s.scan(); // 跳过 ..
                s.scope_clean_up(); // 清理前面解析的 expression
                expression = s.expression_no_right_paren();
            }

            s.new_node(AstNode::ModularTypeDefinition { expression }, def_sloc)
        })
    }

    /*
    ---------------------------------
    -- 3.5.6  Real Type Definition --
    ---------------------------------

    --  Parsed by P_Type_Declaration (3.2.1)

    --------------------------------------
    -- 3.5.7  Floating Point Definition --
    --------------------------------------

    --  FLOATING_POINT_DEFINITION ::=
    --    digits static_EXPRESSION [REAL_RANGE_SPECIFICATION]

    --  Note: In Ada-83, the EXPRESSION must be a SIMPLE_EXPRESSION

    --  The caller has checked that the initial token is DIGITS

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn floating_point_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let digits_loc = s.get_token_loc();
            s.scan(); // 跳过 DIGITS
            let expr_node = s.expression_no_right_paren();

            if matches!(s.get_token(), Token::Delta) {
                s.error_msg("DELTA must come before DIGITS".to_string());
                s.scan(); // 跳过 DELTA
                let delta_expression = s.expression_no_right_paren();
                let real_range_specification = s.real_range_specification_opt();
                s.new_node(
                    AstNode::DecimalFixedPointDefinition {
                        delta_expression,
                        digits_expression: expr_node,
                        real_range_specification,
                    },
                    digits_loc,
                )
            } else {
                let real_range_specification = s.real_range_specification_opt();
                s.new_node(
                    AstNode::FloatingPointDefinition {
                        digits_expression: expr_node,
                        real_range_specification,
                    },
                    digits_loc,
                )
            }
        })
    }

    /*
    -------------------------------------
    -- 3.5.7  Real Range Specification --
    -------------------------------------

    --  REAL_RANGE_SPECIFICATION ::=
    --    range static_SIMPLE_EXPRESSION .. static_SIMPLE_EXPRESSION

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn real_range_specification_opt(&mut self) -> NodeId {
        self.scope_exec(|s| {
            if matches!(s.get_token(), Token::Range) {
                let range_sloc = s.get_token_loc();
                s.scan(); // 跳过 RANGE
                let low_bound = s.expression_no_right_paren();
                s.check_simple_expression(low_bound);
                s.t_dot_dot(); // 检查 ..
                let high_bound = s.expression_no_right_paren();
                s.check_simple_expression(high_bound);
                s.new_node(AstNode::RealRangeSpecification { low_bound, high_bound }, range_sloc)
            } else {
                NodeId::EMPTY
            }
        })
    }

    /*
    -----------------------------------
    -- 3.5.9  Fixed Point Definition --
    -----------------------------------

    --  FIXED_POINT_DEFINITION ::=
    --    ORDINARY_FIXED_POINT_DEFINITION | DECIMAL_FIXED_POINT_DEFINITION

    --  ORDINARY_FIXED_POINT_DEFINITION ::=
    --    delta static_EXPRESSION REAL_RANGE_SPECIFICATION

    --  DECIMAL_FIXED_POINT_DEFINITION ::=
    --    delta static_EXPRESSION
    --      digits static_EXPRESSION [REAL_RANGE_SPECIFICATION]

    --  The caller has checked that the initial token is DELTA

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn fixed_point_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let delta_loc = s.get_token_loc();
            s.scan(); // 跳过 DELTA
            let delta_node = s.expression_no_right_paren();

            if matches!(s.get_token(), Token::Digits) {
                s.scan(); // 跳过 DIGITS
                let expr_node = s.expression_no_right_paren();
                let real_range_specification = s.real_range_specification_opt();
                s.new_node(
                    AstNode::DecimalFixedPointDefinition {
                        delta_expression: delta_node,
                        digits_expression: expr_node,
                        real_range_specification,
                    },
                    delta_loc,
                )
            } else {
                if !matches!(s.get_token(), Token::Range) {
                    s.error_msg("range must be given for fixed-point type".to_string());
                    s.t_range(); // 检查 RANGE
                }
                let real_range_specification = s.real_range_specification_opt();
                s.new_node(
                    AstNode::OrdinaryFixedPointDefinition {
                        delta_expression: delta_node,
                        real_range_specification,
                    },
                    delta_loc,
                )
            }
        })
    }

    /*
    --------------------------------------------
    -- 3.5.9  Ordinary Fixed Point Definition --
    --------------------------------------------

    --  Parsed by P_Fixed_Point_Definition (3.5.9)

    -------------------------------------------
    -- 3.5.9  Decimal Fixed Point Definition --
    -------------------------------------------

    --  Parsed by P_Decimal_Point_Definition (3.5.9)

    ------------------------------
    -- 3.5.9  Digits Constraint --
    ------------------------------

    --  DIGITS_CONSTRAINT ::=
    --    digits static_EXPRESSION [RANGE_CONSTRAINT]

    --  Note: in Ada 83, the EXPRESSION must be a SIMPLE_EXPRESSION

    --  The caller has checked that the initial token is DIGITS
     */
    // [x]
    pub fn digits_constraint(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let constr_sloc = s.get_token_loc();
            s.scan(); // 跳过 DIGITS
            let digits_expression = s.expression_no_right_paren();
            let range_constraint = if matches!(s.get_token(), Token::Range) {
                s.range_constraint()
            } else {
                NodeId::EMPTY
            };
            s.new_node(
                AstNode::DigitsConstraint {
                    digits_expression,
                    range_constraint,
                },
                constr_sloc,
            )
        })
    }

    /*
    -----------------------------
    -- 3.5.9  Delta Constraint --
    -----------------------------

    --  DELTA CONSTRAINT ::= DELTA STATIC_EXPRESSION [RANGE_CONSTRAINT]

    --  Note: this is an obsolescent feature in Ada 95 (I.3)

    --  Note: in Ada 83, the EXPRESSION must be a SIMPLE_EXPRESSION

    --  The caller has checked that the initial token is DELTA

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn delta_constraint(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let constr_sloc = s.get_token_loc();
            s.scan(); // 跳过 DELTA
            let delta_expression = s.expression_no_right_paren();
            let range_constraint = if matches!(s.get_token(), Token::Range) {
                s.range_constraint()
            } else {
                NodeId::EMPTY
            };

            s.new_node(
                AstNode::DeltaConstraint {
                    delta_expression,
                    range_constraint,
                },
                constr_sloc,
            )
        })
    }

    /*
    --------------------------------
    -- 3.6  Array Type Definition --
    --------------------------------

    --  ARRAY_TYPE_DEFINITION ::=
    --    UNCONSTRAINED_ARRAY_DEFINITION | CONSTRAINED_ARRAY_DEFINITION

    --  UNCONSTRAINED_ARRAY_DEFINITION ::=
    --    array (INDEX_SUBTYPE_DEFINITION {, INDEX_SUBTYPE_DEFINITION}) of
    --      COMPONENT_DEFINITION

    --  INDEX_SUBTYPE_DEFINITION ::= SUBTYPE_MARK range <>

    --  CONSTRAINED_ARRAY_DEFINITION ::=
    --    array (DISCRETE_SUBTYPE_DEFINITION {, DISCRETE_SUBTYPE_DEFINITION}) of
    --      COMPONENT_DEFINITION

    --  DISCRETE_SUBTYPE_DEFINITION ::=
    --    DISCRETE_SUBTYPE_INDICATION | RANGE

    --  COMPONENT_DEFINITION ::=
    --    [aliased] SUBTYPE_INDICATION

    --  The caller has checked that the initial token is ARRAY

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn array_type_definition(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let array_loc = s.get_token_loc();
            s.scan(); // 跳过 ARRAY
            s.t_left_paren(); // 检查 (

            let scan_state = s.save_scan_state();
            while s.get_token().is_token_class_desig() || matches!(s.get_token(), Token::Dot | Token::Apostrophe) {
                s.scan();
            }

            s.scan(); // 跳过可能的 RANGE 或者 <> （<> 的情况通常是漏写了 RANGE）

            let mut subs_list = Vec::new();
            let is_unconstrained = if (matches!(s.get_prev_token(), Token::Range)
                && matches!(s.get_token(), Token::Box))
                || matches!(s.get_prev_token(), Token::Box)
            {
                s.restore_scan_state(scan_state);
                loop {
                    subs_list.push(s.subtype_mark_resync()?);
                    s.t_range(); // 检查 RANGE
                    s.t_box(); // 检查 <>
                    if matches!(s.get_token(), Token::RightParen | Token::Of) {
                        break;
                    }
                    s.t_comma(); // 检查 ,
                }
                true
            } else {
                s.restore_scan_state(scan_state);
                loop {
                    subs_list.push(s.discrete_subtype_definition());
                    if !s.comma_present() {
                        break;
                    }
                }
                false
            };

            s.t_right_paren(); // 检查 )
            s.t_of(); // 检查 OF
            let comp_def_sloc = s.get_token_loc();

            let aliased_present = if matches!(s.get_token(), Token::Aliased) {
                s.scan(); // 跳过 ALIASED
                true
            } else {
                false
            };

            let subtype_indication = s.subtype_indication()?;

            let component_definition = s.new_node(
                AstNode::ComponentDefinition {
                    subtype_indication,
                    aliased_present,
                },
                comp_def_sloc,
            );

            if is_unconstrained {
                Ok(s.new_node(
                    AstNode::UnconstrainedArrayDefinition {
                        subtype_marks: subs_list,
                        component_definition,
                    },
                    array_loc,
                ))
            } else {
                Ok(s.new_node(
                    AstNode::ConstrainedArrayDefinition {
                        discrete_subtype_definitions: subs_list,
                        component_definition,
                    },
                    array_loc,
                ))
            }
        })
    }

    /*
    -----------------------------------------
    -- 3.6  Unconstrained Array Definition --
    -----------------------------------------

    --  Parsed by P_Array_Type_Definition (3.6)

    ---------------------------------------
    -- 3.6  Constrained Array Definition --
    ---------------------------------------

    --  Parsed by P_Array_Type_Definition (3.6)

    --------------------------------------
    -- 3.6  Discrete Subtype Definition --
    --------------------------------------

    --  DISCRETE_SUBTYPE_DEFINITION ::=
    --    discrete_SUBTYPE_INDICATION | RANGE

    --  Note: the discrete subtype definition appearing in a constrained
    --  array definition is parsed by P_Array_Type_Definition (3.6)

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn discrete_subtype_definition(&mut self) -> NodeId {
        self.discrete_range()
    }

    /*
    -------------------------------
    -- 3.6  Component Definition --
    -------------------------------

    --  For the array case, parsed by P_Array_Type_Definition (3.6)
    --  For the record case, parsed by P_Component_Declaration (3.8)

    -----------------------------
    -- 3.6.1  Index Constraint --
    -----------------------------

    --  Parsed by P_Index_Or_Discriminant_Constraint (3.7.1)

    ---------------------------
    -- 3.6.1  Discrete Range --
    ---------------------------

    --  DISCRETE_RANGE ::= discrete_SUBTYPE_INDICATION | RANGE

    --  The possible forms for a discrete range are:

        --   Subtype_Mark                           (SUBTYPE_INDICATION, 3.2.2)
        --   Subtype_Mark range Range               (SUBTYPE_INDICATION, 3.2.2)
        --   Range_Attribute                        (RANGE, 3.5)
        --   Simple_Expression .. Simple_Expression (RANGE, 3.5)

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn discrete_range(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let (expr_node, nodes_created) = s.scope_exec_without_commit(|s| s.simple_expression_or_range_attribute());

            if matches!(s.expr_form, ExprForm::RangeAttr) {
                // Range_Attribute
                s.scope_commit_nodes(nodes_created);
                expr_node
            } else if matches!(s.get_token(), Token::Range) {
                // Subtype_Mark range Range
                if !matches!(s.expr_form, ExprForm::SimpleName) {
                    s.error_msg("range must be preceded by subtype mark".to_string());
                }
                return s
                    .subtype_indication_preparsed(expr_node, nodes_created)
                    .expect("调用链上看只要调constraint_opt的token == Token::Range即可，这里是成立的");
            } else if matches!(s.get_token(), Token::DotDot) {
                // Simple_Expression .. Simple_Expression
                s.scope_commit_nodes(nodes_created);
                let range_sloc = s.get_token_loc();
                let low_bound = expr_node;
                s.scan(); // 跳过 ..
                let high_bound = s.expression();
                s.check_simple_expression(high_bound);
                s.new_node(AstNode::Range { low_bound, high_bound }, range_sloc)
            } else if matches!(s.expr_form, ExprForm::SimpleName) {
                // Subtype_Mark
                s.scope_commit_nodes(nodes_created);
                expr_node
            } else {
                // 错误情况，此时expr_node必然非SimpleName，只能期望 .. 了
                s.scope_commit_nodes(nodes_created);
                s.t_dot_dot();
                expr_node
            }
        })
    }

    /*
    ----------------------------
    -- 3.7  Discriminant Part --
    ----------------------------

    --  DISCRIMINANT_PART ::=
    --    UNKNOWN_DISCRIMINANT_PART
    --  | KNOWN_DISCRIMINANT_PART

    --  A discriminant part is parsed by P_Known_Discriminant_Part_Opt (3.7)
    --  or P_Unknown_Discriminant_Part (3.7), since we know which we want.

    ------------------------------------
    -- 3.7  Unknown Discriminant Part --
    ------------------------------------

    --  UNKNOWN_DISCRIMINANT_PART ::= (<>)

    --  If no unknown discriminant part is present, then False is returned,
    --  otherwise the unknown discriminant is scanned out and True is returned.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn unknown_discriminant_part_opt(&mut self) -> bool {
        if !matches!(self.get_token(), Token::LeftParen) {
            return false;
        }

        let scan_state = self.save_scan_state();
        self.scan(); // 跳过 (

        if matches!(self.get_token(), Token::Box) {
            self.scan(); // 跳过 <>
            self.t_right_paren(); // 检查 )
            true
        } else {
            self.restore_scan_state(scan_state);
            false
        }
    }

    /*
    ----------------------------------
    -- 3.7  Known Discriminant Part --
    ----------------------------------

    --  KNOWN_DISCRIMINANT_PART ::=
    --    (DISCRIMINANT_SPECIFICATION {; DISCRIMINANT_SPECIFICATION})

    --  DISCRIMINANT_SPECIFICATION ::=
    --    DEFINING_IDENTIFIER_LIST : SUBTYPE_MARK
    --      [:= DEFAULT_EXPRESSION]
    --  | DEFINING_IDENTIFIER_LIST : ACCESS_DEFINITION
    --      [:= DEFAULT_EXPRESSION]

    --  If no known discriminant part is present, then No_List is returned

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn known_discriminant_part_opt(&mut self) -> Result<Vec<NodeId>, ParseError> {
        self.scope_exec_throw(|s| {
            let mut specification_list = Vec::new();
            if matches!(s.get_token(), Token::LeftParen) {
                s.scan(); // 跳过 (
                s.pragmas_misplaced();

                loop {
                    let ident_sloc = s.get_token_loc();

                    let mut idents = Vec::new();
                    loop {
                        idents.push(s.defining_identifier(IdCheck::CommaColon)?);
                        if !s.comma_present() {
                            break;
                        }
                    }

                    s.t_colon(); // 检查 :

                    let mut num_idents = idents.len();
                    let scan_state = if num_idents > 1 {
                        s.save_scan_state()
                    } else {
                        ScanState::default()
                    };

                    let mut first_time = true;
                    for ident in idents {
                        let discriminant_type = if matches!(s.get_token(), Token::Access) {
                            s.access_definition()?
                        } else {
                            let node = s.subtype_mark();
                            s.no_constraint()?;
                            node
                        };

                        let expression = s.init_expr_opt(true);

                        // NOTE：考虑到rust本身不支持list这样的定义操作，记录idents的链不太具备实用意义
                        specification_list.push(s.new_node(
                            AstNode::DiscriminantSpecification {
                                defining_identifier: ident,
                                discriminant_type,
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

                    if !matches!(s.get_token(), Token::Semicolon) {
                        break;
                    }
                    s.scan(); // 跳过 ;
                    s.pragmas_misplaced();
                }

                s.t_right_paren(); // 检查 )
            }
            Ok(specification_list)
        })
    }

    /*
    -------------------------------------
    -- 3.7  Discriminant Specification --
    -------------------------------------

    --  Parsed by P_Known_Discriminant_Part_Opt (3.7)

    -----------------------------
    -- 3.7  Default Expression --
    -----------------------------

    --  Always parsed (simply as an Expression) by the parent construct

    ------------------------------------
    -- 3.7.1  Discriminant Constraint --
    ------------------------------------

    --  Parsed by P_Index_Or_Discriminant_Constraint (3.7.1)

    --------------------------------------------------------
    -- 3.7.1  Index or Discriminant Constraint (also 3.6) --
    --------------------------------------------------------

    --  DISCRIMINANT_CONSTRAINT ::=
    --    (DISCRIMINANT_ASSOCIATION {, DISCRIMINANT_ASSOCIATION})

    --  DISCRIMINANT_ASSOCIATION ::=
    --    [discriminant_SELECTOR_NAME {| discriminant_SELECTOR_NAME} =>]
    --      EXPRESSION

    --  This routine parses either an index or a discriminant constraint. As
    --  is clear from the above grammar, it is often possible to clearly
    --  determine which of the two possibilities we have, but there are
    --  cases (those in which we have a series of expressions of the same
    --  syntactic form as subtype indications), where we cannot tell. Since
    --  this means that in any case the semantic phase has to distinguish
    --  between the two, there is not much point in the parser trying to
    --  distinguish even those cases where the difference is clear. In any
    --  case, if we have a situation like:

    --     (A => 123, 235 .. 500)

    --  it is not clear which of the two items is the wrong one, better to
    --  let the semantic phase give a clear message. Consequently, this
    --  routine in general returns a list of items which can be either
    --  discrete ranges or discriminant associations.

    --  The caller has checked that the initial token is a left paren

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn index_or_discriminant_constraint(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let constr_sloc = s.get_token_loc();
            s.scan(); // 跳过 (
            let mut constr_list = Vec::new();

            loop {
                if matches!(s.get_token(), Token::Identifier(_)) {
                    let scan_state = s.save_scan_state();
                    s.scan(); // 跳过 identifier

                    if matches!(s.get_token(), Token::Arrow | Token::VerticalBar) {
                        s.restore_scan_state(scan_state);
                        constr_list.push(s.discriminant_association()?);
                        if s.comma_present() {
                            continue;
                        } else {
                            break;
                        }
                    } else {
                        s.restore_scan_state(scan_state);
                    }
                }

                let (expr_node, nodes_created) = s.scope_exec_without_commit(|s| s.expression_or_range_attribute());
                if s.expr_form == ExprForm::RangeAttr {
                    s.scope_commit_nodes(nodes_created);
                    constr_list.push(expr_node);
                } else if matches!(s.get_token(), Token::Range) {
                    if s.expr_form != ExprForm::SimpleName {
                        s.error_msg("subtype mark required before RANGE".to_string());
                    }
                    constr_list.push(s.subtype_indication_preparsed(expr_node, nodes_created)?);
                } else if matches!(s.get_token(), Token::DotDot) {
                    s.scope_commit_nodes(nodes_created);
                    let constr_sloc = s.get_token_loc();
                    let low_bound = expr_node;
                    s.check_simple_expression(low_bound);
                    s.scan(); // 跳过 ..
                    let high_bound = s.expression();
                    s.check_simple_expression(high_bound);
                    constr_list.push(s.new_node(AstNode::Range { low_bound, high_bound }, constr_sloc));
                } else {
                    s.scope_commit_nodes(nodes_created);
                    constr_list.push(expr_node);
                }

                if !s.comma_present() {
                    break;
                }
            }
            s.t_right_paren(); // 检查 )
            Ok(s.new_node(
                AstNode::IndexOrDiscriminantConstraint {
                    constraints: constr_list,
                },
                constr_sloc,
            ))
        })
    }

    /*
    -------------------------------------
    -- 3.7.1  Discriminant Association --
    -------------------------------------

    --  DISCRIMINANT_ASSOCIATION ::=
    --    [discriminant_SELECTOR_NAME {| discriminant_SELECTOR_NAME} =>]
    --      EXPRESSION

    --  This routine is used only when the name list is present and the caller
    --  has already checked this (by scanning ahead and repositioning the
    --  scan).

    --  Error_Recovery: cannot raise Error_Resync;
    */
    // [x]
    pub fn discriminant_association(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let ident_sloc = s.get_token_loc();
            let mut name_list = Vec::new();

            loop {
                name_list.push(s.identifier(IdCheck::VerticalBarArrow)?);
                if !matches!(s.get_token(), Token::VerticalBar) {
                    break;
                }
                s.scan(); // 跳过 |
            }

            s.tf_arrow(); // 检查 =>
            let expression = s.expression();

            Ok(s.new_node(
                AstNode::DiscriminantAssociation {
                    selector_names: name_list,
                    expression,
                },
                ident_sloc,
            ))
        })
    }

    /*
    ---------------------------------
    -- 3.8  Record Type Definition --
    ---------------------------------

    --  RECORD_TYPE_DEFINITION ::=
    --    [[abstract] tagged] [limited] RECORD_DEFINITION

    --  There is no node in the tree for a record type definition. Instead
    --  a record definition node appears, with possible Abstract_Present,
    --  Tagged_Present, and Limited_Present flags set appropriately.

    ----------------------------
    -- 3.8  Record Definition --
    ----------------------------

    --  RECORD_DEFINITION ::=
    --    record
    --      COMPONENT_LIST
    --    end record
    --  | null record

    --  Note: in the case where a record definition node is used to represent
    --  a record type definition, the caller sets the Tagged_Present and
    --  Limited_Present flags in the resulting N_Record_Definition node as
    --  required.

    --  Note that the RECORD token at the start may be missing in certain
    --  error situations, so this function is expected to post the error

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    // [x]
    pub fn record_definition(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let rec_sloc = s.get_token_loc();
            if matches!(s.get_token(), Token::Null) {
                s.scan(); // 跳过 NULL
                s.t_record(); // 检查 RECORD
                s.new_node(
                    AstNode::RecordDefinition {
                        component_list: NodeId::EMPTY,
                        null_present: true,
                        // 以下为 default
                        abstract_present: false,
                        tagged_present: false,
                        limited_present: false,
                    },
                    rec_sloc,
                )
            } else {
                s.scope_stack.push(Scope {
                    etyp: SSEndType::Record,
                    ecol: s.get_start_column(),
                    sloc: rec_sloc,
                    labl: NodeId::ERROR,
                    junk: !matches!(s.get_token(), Token::Record),
                    ..Default::default()
                });
                s.t_record(); // 检查 RECORD

                let component_list = s.component_list();

                s.scope_exec(|s| {
                    while !s.check_end_without_ctx() {
                        let _junk = s.component_list(); // 扫描出垃圾节点
                    }
                    s.scope_clean_up();
                });

                s.new_node(
                    AstNode::RecordDefinition {
                        component_list,
                        null_present: false,
                        // 以下为 default
                        abstract_present: false,
                        tagged_present: false,
                        limited_present: false,
                    },
                    rec_sloc,
                )
            }
        })
    }

    /*
    -------------------------
    -- 3.8  Component List --
    -------------------------

    --  COMPONENT_LIST ::=
    --    COMPONENT_ITEM {COMPONENT_ITEM}
    --  | {COMPONENT_ITEM} VARIANT_PART
    --  | null;

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn component_list(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let comp_list_loc = s.get_token_loc();
            if matches!(s.get_token(), Token::Null) {
                s.scan(); // 跳过 NULL
                s.tf_semicolon(); // 检查 ;

                s.scope_exec(|s| {
                    let _junk = s.pragmas_opt();
                    s.scope_clean_up();
                });

                let node = AstNode::ComponentList {
                    component_items: Vec::new(),
                    variant_part: NodeId::EMPTY,
                    null_present: true,
                };
                return s.new_node(node, comp_list_loc);
            }

            let mut decls_list = s.pragmas_opt();
            // component_items
            if !matches!(s.get_token(), Token::Case) {
                loop {
                    s.component_items_append(&mut decls_list);
                    s.pragmas_opt_append(&mut decls_list);

                    // 到达 record 的结尾或者是 variant_part 的某部分
                    if matches!(s.get_token(), Token::End | Token::Case | Token::When) {
                        break;
                    }

                    // 可能是保留字写错了，检查缩进以及可能identifier后的 : 以及 , 以确定其身份
                    if !matches!(s.get_token(), Token::Identifier(_)) {
                        if s.get_start_column() > s.scope_stack.top().unwrap().ecol
                            && s.is_reserved_identifier(IdCheck::None)
                        {
                            let scan_state = s.save_scan_state();
                            s.scan(); // 跳过当前 token
                            if matches!(s.get_token(), Token::Comma | Token::Colon) {
                                s.restore_scan_state(scan_state);
                                s.scan_reserved_identifier();
                            } else {
                                s.restore_scan_state(scan_state);
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
            }

            // variant_part
            let variant_part = if matches!(s.get_token(), Token::Case) {
                let variant_part = s.variant_part();
                if matches!(s.get_token(), Token::Identifier(_)) {
                    let scan_state = s.save_scan_state();
                    s.scan(); // 跳过 identifier

                    match s.get_token() {
                        Token::Colon => {
                            s.restore_scan_state(scan_state);
                            s.error_msg("component may not follow variant part".to_string());
                            s.scope_exec(|s| {
                                let _junk = s.component_list();
                                s.scope_clean_up();
                            });
                        }
                        Token::Case => {
                            s.restore_scan_state(scan_state);
                            s.error_msg("only one variant part allowed in a record".to_string());
                            s.scope_exec(|s| {
                                let _junk = s.component_list();
                                s.scope_clean_up();
                            });
                        }
                        _ => s.restore_scan_state(scan_state),
                    }
                }
                variant_part
            } else {
                NodeId::EMPTY
            };

            s.new_node(
                AstNode::ComponentList {
                    component_items: decls_list,
                    variant_part,
                    null_present: false,
                },
                comp_list_loc,
            )
        })
    }

    /*
    -------------------------
    -- 3.8  Component Item --
    -------------------------

    --  COMPONENT_ITEM ::= COMPONENT_DECLARATION | ASPECT_CLAUSE

    --  COMPONENT_DECLARATION ::=
    --    DEFINING_IDENTIFIER_LIST : COMPONENT_DEFINITION
    --      [:= DEFAULT_EXPRESSION];

    --  COMPONENT_DEFINITION ::=
    --    [aliased] SUBTYPE_INDICATION

    --  Error recovery: cannot raise Error_Resync, if an error occurs,
    --  the scan is positioned past the following semicolon.

    --  Note: we do not yet allow aspect clauses to appear as component
    --  items, do we need to add this capability sometime in the future ???
    */
    // [x]
    pub fn component_items_append(&mut self, decls: &mut Vec<NodeId>) {
        self.scope_exec(|s| {
            let ident_sloc = s.get_token_loc();
            let mut idents = Vec::new();

            loop {
                // NOTE: 原始逻辑仅检验一次，多次检验就能避免raise Error
                if !matches!(s.get_token(), Token::Identifier(_)) {
                    s.error_msg("component declaration expected".to_string());
                    s.resync_past_semicolon();
                    return;
                }
                idents.push(
                    s.defining_identifier(IdCheck::CommaColon)
                        .expect("前面检验过了必然是 identifier"),
                );
                if !s.comma_present() {
                    break;
                }
            }

            s.t_colon(); // 检查 :

            let mut num_idents = idents.len();
            let scan_state = if num_idents > 1 {
                s.save_scan_state()
            } else {
                ScanState::default()
            };

            let mut first_time = true;
            for ident in idents {
                let has_error = s.scope_exec_with_handler(
                    |s| {
                        if matches!(s.get_token(), Token::Constant) {
                            s.error_msg("constant components are not permitted".to_string());
                            s.scan(); // 跳过 CONSTANT
                        }

                        let compdef_sloc = s.get_token_loc();
                        let aliased_present = matches!(s.get_token(), Token::Aliased) && {
                            s.scan(); // 跳过 ALIASED
                            true
                        };

                        if matches!(s.get_token(), Token::Array) {
                            s.error_msg("anonymous arrays not allowed as components".to_string());
                            return Err(ParseError::Resync);
                        }

                        let subtype_indication = s.subtype_indication()?;

                        let compdef_node = s.new_node(
                            AstNode::ComponentDefinition {
                                subtype_indication,
                                aliased_present,
                            },
                            compdef_sloc,
                        );

                        let expression = s.init_expr_opt(false);

                        decls.push(s.new_node(
                            AstNode::ComponentDeclaration {
                                defining_identifier: ident,
                                component_definition: compdef_node,
                                expression,
                            },
                            ident_sloc,
                        ));

                        Ok(false)
                    },
                    |s, err| match err {
                        ParseError::Resync => {
                            if !matches!(s.get_token(), Token::End) {
                                s.resync_past_semicolon();
                            }
                            true
                        }
                        _ => unreachable!(),
                    },
                );

                // NOTE：逻辑修改 [par-ch3.adb:3060-3070]
                // 出现过一次错误后再循环也只是重复错误，这样做没有什么意义
                // 此外，在第一次错误时，错误信息已经被提供了，实际上再提出
                // 也是完全相同的错误
                if has_error {
                    s.scope_clean_up(); // 此时原来读出的节点也失去意义了
                    return; // 直接退出
                }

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

            s.tf_semicolon(); // 正常的逻辑下尝试跳过 ; 是正确的
        })
    }

    /*
    --------------------------------
    -- 3.8  Component Declaration --
    --------------------------------

    --  Parsed by P_Component_Items (3.8)

    -------------------------
    -- 3.8.1  Variant Part --
    -------------------------

    --  VARIANT_PART ::=
    --    case discriminant_DIRECT_NAME is
    --      VARIANT
    --      {VARIANT}
    --    end case;

    --  The caller has checked that the initial token is CASE

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    // [x]
    pub fn variant_part(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let variant_part_sloc = s.get_token_loc();
            s.scope_stack.push(Scope {
                etyp: SSEndType::Case,
                sloc: variant_part_sloc,
                ecol: s.get_start_column(),
                ..Default::default()
            });

            s.scan(); // 跳过 CASE
            let mut case_node = s.expression();
            if !matches!(s.get_node(case_node).unwrap(), AstNode::Identifier(_)) {
                s.scope_clean_up();
                case_node = NodeId::ERROR;
                s.error_msg("discriminant name expected".to_string());
            }

            s.tf_is(); // 检查 IS
            let mut variants_list = s.pragmas_opt();

            if matches!(s.get_token(), Token::End) {
                s.error_msg("WHEN expected (must have at least one variant)".to_string());
            } else {
                variants_list.push(s.variant());
            }

            loop {
                s.pragmas_opt_append(&mut variants_list);
                if !matches!(s.get_token(), Token::When | Token::If | Token::Others) && s.check_end_without_ctx() {
                    break;
                }
                variants_list.push(s.variant());
            }

            s.new_node(
                AstNode::VariantPart {
                    name: case_node,
                    variants: variants_list,
                },
                variant_part_sloc,
            )
        })
    }

    /*
    --------------------
    -- 3.8.1  Variant --
    --------------------

    --  VARIANT ::=
    --    when DISCRETE_CHOICE_LIST =>
    --      COMPONENT_LIST

    --  Error recovery: cannot raise Error_Resync

    --  The initial token on entry is either WHEN, IF or OTHERS
    */
    // [x]
    pub fn variant(&mut self) -> NodeId {
        self.scope_exec(|s| {
            if matches!(s.get_token(), Token::If) {
                s.t_when();
                s.scan(); // 跳过 IF
            } else {
                s.t_when(); // 检查 WHEN
            }

            let variant_sloc = s.get_prev_token_loc();
            let discrete_choices = s.discrete_choice_list();
            s.tf_arrow(); // 检查 =>
            let component_list = s.component_list();
            s.new_node(
                AstNode::Variant {
                    discrete_choices,
                    component_list,
                },
                variant_sloc,
            )
        })
    }

    /*
    ---------------------------------
    -- 3.8.1  Discrete Choice List --
    ---------------------------------

    --  DISCRETE_CHOICE_LIST ::= DISCRETE_CHOICE {| DISCRETE_CHOICE}

    --  DISCRETE_CHOICE ::= EXPRESSION | DISCRETE_RANGE | others

    --  Note: in Ada 83, the expression must be a simple expression

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn discrete_choice_list(&mut self) -> Vec<NodeId> {
        self.scope_exec_with_handler(
            |s| {
                let mut choices = Vec::new();

                loop {
                    if matches!(s.get_token(), Token::Others) {
                        choices.push(s.new_node(AstNode::OthersChoice, s.get_token_loc()));
                        s.scan(); // 跳过 OTHERS
                    } else {
                        let (expr_node, nodes_created) = s.scope_exec_without_commit(|s| {
                            let (node, nodes_created) =
                                s.scope_exec_without_commit(|s| s.expression_or_range_attribute());
                            let node = s.no_right_paren(node, nodes_created);
                            node
                        });

                        if matches!(s.get_token(), Token::Colon)
                            && matches!(s.get_node(expr_node).unwrap(), AstNode::Identifier(_))
                        {
                            s.remove_nodes_from_table(nodes_created);
                            s.error_msg("label not permitted in this context".to_string());
                            s.scan(); // 跳过 :
                        } else if matches!(s.expr_form, ExprForm::RangeAttr) {
                            s.scope_commit_nodes(nodes_created);
                            choices.push(expr_node);
                        } else if matches!(s.get_token(), Token::DotDot) {
                            s.scope_commit_nodes(nodes_created);
                            let choice_sloc = s.get_token_loc();
                            let low_bound = expr_node;
                            s.check_simple_expression(low_bound);
                            s.scan(); // 跳过 ..
                            let high_bound = s.expression_no_right_paren();
                            s.check_simple_expression(high_bound);
                            choices.push(s.new_node(AstNode::Range { low_bound, high_bound }, choice_sloc));
                        } else if s.expr_form == ExprForm::SimpleName {
                            match s.get_token() {
                                Token::Range => choices.push(s.subtype_indication_preparsed(expr_node, nodes_created)?),
                                token if token.is_token_class_consk() => {
                                    s.scope_commit_nodes(nodes_created);
                                    s.error_msg("the only constraint allowed here is a range constraint".to_string());
                                    s.scope_exec_throw(|s| {
                                        let _junk = s.constraint_opt()?;
                                        s.scope_clean_up();
                                        Ok(())
                                    })?;
                                    choices.push(expr_node);
                                }
                                _ => {
                                    s.scope_commit_nodes(nodes_created);
                                    choices.push(expr_node);
                                }
                            }
                        } else {
                            s.scope_commit_nodes(nodes_created);
                            choices.push(expr_node);
                        }
                    }

                    match s.get_token() {
                        Token::Comma => s.error_msg("\",\" should be \"|\"".to_string()),
                        Token::VerticalBar => {}
                        _ => break,
                    }

                    s.scan(); // 跳过 | 或者 ,
                }

                Ok(choices)
            },
            |s, err| {
                match err {
                    ParseError::Resync => {
                        s.resync_choice();
                        Vec::new() // NOTE: 这里原本是ErrorList，考虑到结果必须非空，也能当做判断依据了
                    }
                    _ => unreachable!(),
                }
            },
        )
    }

    /*
    ----------------------------
    -- 3.8.1  Discrete Choice --
    ----------------------------

    --  Parsed by P_Discrete_Choice_List (3.8.1)

    ----------------------------------
    -- 3.9.1  Record Extension Part --
    ----------------------------------

    --  RECORD_EXTENSION_PART ::= with RECORD_DEFINITION

    --  Parsed by P_Derived_Type_Def_Or_Private_Ext_Decl (3.4)

    ----------------------------------
    -- 3.10  Access Type Definition --
    ----------------------------------

    --  ACCESS_TYPE_DEFINITION ::=
    --    ACCESS_TO_OBJECT_DEFINITION
    --  | ACCESS_TO_SUBPROGRAM_DEFINITION

    --  ACCESS_TO_OBJECT_DEFINITION ::=
    --    access [GENERAL_ACCESS_MODIFIER] SUBTYPE_INDICATION

    --  GENERAL_ACCESS_MODIFIER ::= all | constant

    --  ACCESS_TO_SUBPROGRAM_DEFINITION ::=
    --    access [protected] procedure PARAMETER_PROFILE
    --  | access [protected] function PARAMETER_AND_RESULT_PROFILE

    --  PARAMETER_PROFILE ::= [FORMAL_PART]

    --  PARAMETER_AND_RESULT_PROFILE ::= [FORMAL_PART] RETURN SUBTYPE_MARK

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn access_type_definition(&mut self, header_already_parsed: bool) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let access_loc = s.get_token_loc();
            if !header_already_parsed {
                s.scan(); // 跳过 ACCESS
            }

            let prot_flag = matches!(s.get_token(), Token::Protected);

            // 必然是ACCESS_TO_SUBPROGRAM_DEFINITION
            if prot_flag {
                s.scan(); // 跳过 PROTECTED

                if !matches!(s.get_token(), Token::Procedure | Token::Function) {
                    s.error_msg("FUNCTION or PROCEDURE expected".to_string());
                }
            }

            match s.get_token() {
                Token::Procedure => {
                    s.scan(); // 跳过 PROCEDURE
                    s.check_junk_subprogram_name();
                    let parameter_specifications = s.parameter_profile();
                    Ok(s.new_node(
                        AstNode::AccessProcedureDefinition {
                            parameter_specifications,
                            protected_present: prot_flag,
                        },
                        access_loc,
                    ))
                }
                Token::Function => {
                    s.scan(); // 跳过 FUNCTION
                    s.check_junk_subprogram_name();
                    let parameter_specifications = s.parameter_profile();
                    s.tf_return(); // 检查 RETURN
                    let subtype_mark = s.subtype_mark();
                    Ok(s.new_node(
                        AstNode::AccessFunctionDefinition {
                            parameter_specifications,
                            subtype_mark,
                            protected_present: prot_flag,
                        },
                        access_loc,
                    ))
                }
                token => {
                    let (all_present, constant_present) = match token {
                        Token::All => {
                            s.scan(); // 跳过 ALL
                            (true, false)
                        }
                        Token::Constant => {
                            s.scan(); // 跳过 CONSTANT
                            (false, true)
                        }
                        _ => (false, false),
                    };
                    let subtype_indication = s.subtype_indication()?;

                    Ok(s.new_node(
                        AstNode::AccessToObjectDefinition {
                            subtype_indication,
                            all_present,
                            constant_present,
                        },
                        access_loc,
                    ))
                }
            }
        })
    }

    // [x]
    fn check_junk_subprogram_name(&mut self) {
        if matches!(self.get_token(), Token::Identifier(_) | Token::OperatorSymbol(_)) {
            let scan_state = self.save_scan_state();
            self.scan(); // 跳过多余的名称

            if matches!(self.get_token(), Token::LeftParen | Token::Semicolon) {
                self.error_msg("unexpected subprogram name ignored".to_string());
            } else {
                self.restore_scan_state(scan_state);
            }
        }
    }

    /*
    ---------------------------------------
    -- 3.10  Access To Object Definition --
    ---------------------------------------

    --  Parsed by P_Access_Type_Definition (3.10)

    -----------------------------------
    -- 3.10  General Access Modifier --
    -----------------------------------

    --  Parsed by P_Access_Type_Definition (3.10)

    -------------------------------------------
    -- 3.10  Access To Subprogram Definition --
    -------------------------------------------

    --  Parsed by P_Access_Type_Definition (3.10)

    -----------------------------
    -- 3.10  Access Definition --
    -----------------------------

    --  ACCESS_DEFINITION ::=
    --    access SUBTYPE_MARK

    --  The caller has checked that the next token is ACCESS

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn access_definition(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let access_sloc = s.get_token_loc();
            s.scan(); // 跳过 ACCESS
            let subtype_mark = s.subtype_mark();
            s.no_constraint()?;

            Ok(s.new_node(AstNode::AccessDefinition { subtype_mark }, access_sloc))
        })
    }

    /*
    -----------------------------------------
    -- 3.10.1  Incomplete Type Declaration --
    -----------------------------------------

    --  Parsed by P_Type_Declaration (3.2.1)

    ----------------------------
    -- 3.11  Declarative Part --
    ----------------------------

    --  DECLARATIVE_PART ::= {DECLARATIVE_ITEM}

    --  Error recovery: cannot raise Error_Resync (because P_Declarative_Items
    --  handles errors, and returns cleanly after an error has occurred)
    */
    // [x]
    pub fn declarative_part(&mut self) -> Vec<NodeId> {
        self.scope_exec(|s| {
            s.missing_begin_msg = ErrorMsgId::EMPTY;
            s.sis_entry_active = false;

            let mut decls = Vec::new();
            while !s.declarative_items_append(&mut decls, false) {}

            s.sis_entry_active = false;
            decls
        })
    }

    /*
    ----------------------------
    -- 3.11  Declarative Item --
    ----------------------------

    --  DECLARATIVE_ITEM ::= BASIC_DECLARATIVE_ITEM | BODY

    --  Can return Error if a junk declaration is found, or Empty if no
    --  declaration is found (i.e. a token ending declarations, such as
    --  BEGIN or END is encountered).

    --  Error recovery: cannot raise Error_Resync. If an error resync occurs,
    --  then the scan is set past the next semicolon and Error is returned.
    */
    // [x]
    // [x]
    pub fn declarative_items_append(&mut self, decls: &mut Vec<NodeId>, in_spec: bool) -> bool {
        self.scope_exec_with_handler(
            |s| {
                let mut done = false;
                match s.get_token() {
                    Token::Function => decls.push(s.subprogram(PfRec::DECL_GINS_PBOD_RNAM_STUB)?),
                    Token::For => {
                        let scan_state = s.save_scan_state(); // 位于 FOR
                        s.scan(); // 跳过 FOR

                        if matches!(s.get_token(), Token::Identifier(_)) {
                            s.scan(); // 跳过 identifier
                            if matches!(s.get_token(), Token::In) {
                                s.restore_scan_state(scan_state);
                                return Ok(s.statement_when_declaration_expected(decls, in_spec));
                            }
                        }

                        s.restore_scan_state(scan_state); // 回到 FOR
                        decls.push(s.aspect_clause());
                    }
                    Token::Generic => decls.push(s.generic()?),
                    Token::Identifier(_) => done = s.identifier_declarations_append(decls, in_spec)?,
                    Token::Package => decls.push(s.package(PfRec::DECL_GINS_PBOD_RNAM_STUB)?),
                    Token::Pragma => decls.push(s.pragma()),
                    Token::Procedure => decls.push(s.subprogram(PfRec::DECL_GINS_PBOD_RNAM_STUB)?),
                    Token::Protected => {
                        s.scan(); // 跳过 PROTECTED
                        decls.push(s.protected()?);
                    }
                    Token::Subtype => decls.push(s.subtype_declaration()?),
                    Token::Task => {
                        s.scan(); // 跳过 TASK
                        decls.push(s.task()?);
                    }
                    Token::Type => decls.push(s.type_declaration()?),
                    Token::Use => decls.push(s.use_clause()?),
                    Token::With => {
                        s.error_msg("WITH can only appear in context clause".to_string());
                        return Err(ParseError::Resync);
                    }
                    Token::Begin => {
                        // 此时确定该 begin 块是从属于前面的一个 body 语句的（之前可能被误判为 decl ）
                        if s.sis_entry_active && s.get_start_column() >= s.sis_ecol {
                            if !s.sis_missing_semicolon_message.is_empty() {
                                // 更新错误信息
                                s.set_error_msg(s.sis_missing_semicolon_message, "missing \"is\"".to_string());
                            } else {
                                s.error_msg("\";\" should be IS".to_string());
                            }

                            if let AstNode::SubprogramDeclaration { specification } =
                                s.get_node(s.sis_declaration_node).unwrap()
                            {
                                let specification = *specification;
                                let body_node = s.sis_declaration_node;

                                // 重新构建 decl 部分
                                let body_index = decls.iter().position(|n| *n == body_node).unwrap_or(decls.len() - 1); // 特殊操作，用以匹配 body 的下一个位置
                                let declarations = decls.split_off(body_index + 1);

                                s.scope_stack.push(Scope {
                                    sloc: s.sis_sloc,
                                    etyp: SSEndType::Name,
                                    ecol: s.sis_ecol,
                                    labl: s.sis_labl,
                                    lreq: false,
                                    ..Default::default()
                                });

                                s.sis_entry_active = false;
                                s.scan(); // 跳过 BEGIN
                                let handled_statement_sequence = s.handled_sequence_of_statements();
                                s.end_statements(handled_statement_sequence);

                                *s.get_node_mut(s.sis_declaration_node).unwrap() = AstNode::SubprogramBody {
                                    specification,
                                    declarations,
                                    handled_statement_sequence,
                                    bad_is_detected: false,
                                }
                            } else {
                                unreachable!("只有 subprogram_decl 的情况才有 s.sis_entry_active == true");
                            }

                            done = false;
                        } else {
                            done = true;
                        }
                    }
                    // 我们期望一个 END 以结束一次扫描
                    Token::End => {
                        let scan_state = s.save_scan_state(); // 位于 END
                        s.scan(); // 跳过 END
                        if matches!(s.get_token(), Token::Record) {
                            s.error_msg("no RECORD for this \"end record\"!".to_string());
                            s.scan(); // 跳过 RECORD
                            s.tf_semicolon(); // 检查 ;
                        } else {
                            s.restore_scan_state(scan_state); // 回到 END
                            done = true;
                        }
                    }
                    Token::Abort
                    | Token::Accept
                    | Token::Declare
                    | Token::Delay
                    | Token::Exit
                    | Token::Goto
                    | Token::If
                    | Token::Loop
                    | Token::Null
                    | Token::Requeue
                    | Token::Select
                    | Token::While => {
                        if s.is_reserved_identifier(IdCheck::None) {
                            let scan_state = s.save_scan_state(); // 位于当前 token
                            s.scan(); // 跳过当前 token

                            if !matches!(s.get_token(), Token::Colon | Token::Comma) {
                                s.restore_scan_state(scan_state);
                                return Ok(s.statement_when_declaration_expected(decls, in_spec));
                            } else {
                                // 此时期望为 identifier_declarations
                                s.restore_scan_state(scan_state);
                                s.scan_reserved_identifier();
                                done = s.identifier_declarations_append(decls, in_spec)?;
                            }
                        } else {
                            return Ok(s.statement_when_declaration_expected(decls, in_spec));
                        }
                    }
                    Token::Return => {
                        s.error_msg("misplaced RETURN statement".to_string());
                        return Err(ParseError::Resync);
                    }
                    Token::Private => {
                        if in_spec {
                            done = true;
                        } else {
                            s.error_msg("PRIVATE not allowed in body".to_string());
                            s.scan(); // 跳过 PRIVATE
                        }
                    }
                    Token::Eof => done = true,
                    _ => {
                        if s.is_reserved_identifier(IdCheck::None) {
                            let scan_state = s.save_scan_state(); // 位于当前 token
                            s.scan(); // 跳过当前 token

                            if !matches!(s.get_token(), Token::Colon | Token::Comma) {
                                s.restore_scan_state(scan_state); // 回到当前 token
                                s.set_declaration_expected();
                                return Err(ParseError::Resync);
                            } else {
                                s.restore_scan_state(scan_state);
                                s.scan_reserved_identifier();
                                done = s.identifier_declarations_append(decls, in_spec)?;
                            }
                        } else {
                            s.set_declaration_expected();
                            return Err(ParseError::Resync);
                        }
                    }
                }
                Ok(done)
            },
            |s, err| match err {
                ParseError::Resync => {
                    s.resync_past_semicolon();
                    false
                }
                _ => unreachable!(),
            },
        )
    }

    /*
    ----------------------------------
    -- 3.11  Basic Declarative Item --
    ----------------------------------

    --  BASIC_DECLARATIVE_ITEM ::=
    --    BASIC_DECLARATION | REPRESENTATION_CLAUSE | USE_CLAUSE

    --  Scan zero or more basic declarative items

    --  Error recovery: cannot raise Error_Resync. If an error is detected, then
    --  the scan pointer is repositioned past the next semicolon, and the scan
    --  for declarative items continues.
    */
    // [x]
    pub fn basic_declarative_items(&mut self) -> Vec<NodeId> {
        self.missing_begin_msg = ErrorMsgId::EMPTY;
        self.sis_entry_active = false;

        let mut decls = Vec::new();
        while !self.declarative_items_append(&mut decls, true) {}

        self.sis_entry_active = false;

        for decl in &decls {
            match self.get_node(*decl).unwrap() {
                AstNode::SubprogramBody { .. }
                | AstNode::PackageBody { .. }
                | AstNode::TaskBody { .. }
                | AstNode::ProtectedBody { .. } => {
                    self.error_msg("proper body not allowed in package spec".to_string())
                }
                node if node.is_body_stub() => self.error_msg("body stub not allowed in package spec".to_string()),
                AstNode::AssignmentStatement { .. } => {
                    self.error_msg("assignment statement not allowed in package spec".to_string())
                }
                _ => {}
            }
        }

        decls
    }

    /*
    ----------------
    -- 3.11  Body --
    ----------------

    --  For proper body, see below
    --  For body stub, see 10.1.3

    -----------------------
    -- 3.11  Proper Body --
    -----------------------

    --  Subprogram body is parsed by P_Subprogram (6.1)
    --  Package body is parsed by P_Package (7.1)
    --  Task body is parsed by P_Task (9.1)
    --  Protected body is parsed by P_Protected (9.4)

    ------------------------------
    -- Set_Declaration_Expected --
    ------------------------------
    */
    // [x]
    pub fn set_declaration_expected(&mut self) {
        self.error_msg("declaration expected".to_string());
        if self.missing_begin_msg.is_empty() {
            self.missing_begin_msg = self.get_cur_msg_id();
        }
    }

    /*
    --  Used when scanning statements to skip past a mispaced declaration
    --  The declaration is scanned out and appended to the given list.
    --  Token is known to be a declaration token (in Token_Class_Declk)
    --  on entry, so there definition is a declaration to be scanned.
    */
    // [x]
    pub fn skip_declaration(&mut self, stmt_list: &mut Vec<NodeId>) {
        let _dummy_done = self.declarative_items_append(stmt_list, false);
    }

    /*
    --  Called when a statement is found at a point where a declaration was
    --  expected. The parameters are as described for P_Declarative_Items.
    */
    // [x]
    pub fn statement_when_declaration_expected(&mut self, decls: &mut Vec<NodeId>, in_spec: bool) -> bool {
        if !self.missing_begin_msg.is_empty() {
            if !in_spec {
                return true;
            }
        } else {
            if in_spec {
                self.error_msg("statement not allowed in package spec".to_string());
            } else {
                self.error_msg("statement not allowed in declarative part".to_string());
            }

            self.missing_begin_msg = self.get_cur_msg_id();
        }

        decls.extend(self.sequence_of_statements(SSRec::UNCO));
        false
    }
}
