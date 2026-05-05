use lexer::token::Token;

use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::Parser;

impl Parser {
    /*
    ---------------------
    -- 8.4  Use Clause --
    ---------------------

    --  USE_CLAUSE ::= USE_PACKAGE_CLAUSE | USE_TYPE_CLAUSE

    --  The caller has checked that the initial token is USE

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn use_clause(&mut self) -> Result<NodeId, ParseError> {
        self.scan(); // 跳过 USE
        if matches!(self.get_token(), Token::Type) {
            self.use_type_clause()
        } else {
            Ok(self.use_package_clause())
        }
    }

    /*
    -----------------------------
    -- 8.4  Use Package Clause --
    -----------------------------

    --  USE_PACKAGE_CLAUSE ::= use package_NAME {, package_NAME};

    --  The caller has scanned out the USE keyword

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn use_package_clause(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let use_sloc = s.get_prev_token_loc();
            let mut names = Vec::new();

            if matches!(s.get_token(), Token::Package) {
                s.error_msg("PACKAGE should not appear here".to_string());
                s.scan(); // 跳过 PACKAGE
            }

            loop {
                names.push(s.qualified_simple_name());
                if !matches!(s.get_token(), Token::Comma) {
                    break;
                }
                s.scan(); // 跳过 ,
            }

            s.tf_semicolon(); // 检查 ;
            s.new_node(AstNode::UsePackageClause { names }, use_sloc)
        })
    }

    /*
    --------------------------
    -- 8.4  Use Type Clause --
    --------------------------

    --  USE_TYPE_CLAUSE ::= use type SUBTYPE_MARK {, SUBTYPE_MARK};

    --  The caller has checked that the initial token is USE, scanned it out
    --  and that the current token is TYPE.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn use_type_clause(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec(|s| {
            let use_sloc = s.get_prev_token_loc();
            let mut subtype_marks = Vec::new();

            s.scan(); // 跳过 TYPE

            loop {
                subtype_marks.push(s.subtype_mark());
                let _ = s.no_constraint()?;
                if !matches!(s.get_token(), Token::Comma) {
                    break;
                }
                s.scan(); // 跳过 ,
            }

            s.tf_semicolon(); // 检查 ;
            Ok(s.new_node(AstNode::UseTypeClause { subtype_marks }, use_sloc))
        })
    }

    /*
    -------------------------------
    -- 8.5  Renaming Declaration --
    -------------------------------

    --  Object renaming declarations and exception renaming declarations
    --  are parsed by P_Identifier_Declaration (3.3.1)

    --  Subprogram renaming declarations are parsed by P_Subprogram (6.1)

    --  Package renaming declarations are parsed by P_Package (7.1)

    --  Generic renaming declarations are parsed by P_Generic (12.1)

    ----------------------------------------
    -- 8.5.1  Object Renaming Declaration --
    ----------------------------------------

    --  Parsed by P_Identifier_Declarations (3.3.1)

    ----------------------------------------
    -- 8.5.2  Exception Renaming Declaration --
    ----------------------------------------

    --  Parsed by P_Identifier_Declarations (3.3.1)

    -----------------------------------------
    -- 8.5.3  Package Renaming Declaration --
    -----------------------------------------

    --  Parsed by P_Package (7.1)

    --------------------------------------------
    -- 8.5.4  Subprogram Renaming Declaration --
    --------------------------------------------

    --  Parsed by P_Subprogram (6.1)

    -----------------------------------------
    -- 8.5.2  Generic Renaming Declaration --
    -----------------------------------------

    --  Parsed by P_Generic (12.1)
    */
}
