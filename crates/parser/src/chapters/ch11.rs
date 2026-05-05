use lexer::token::Token;

use crate::chapters::ch5::SSRec;
use crate::error::ParseError;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::Parser;

impl Parser {
    /*
    ---------------------------------
    -- 11.1  Exception Declaration --
    ---------------------------------

    --  Parsed by P_Identifier_Declaration (3.3.1)

    ------------------------------------------
    -- 11.2  Handled Sequence Of Statements --
    ------------------------------------------

    --  HANDLED_SEQUENCE_OF_STATEMENTS ::=
    --      SEQUENCE_OF_STATEMENTS
    --    [exception
    --      EXCEPTION_HANDLER
    --      {EXCEPTION_HANDLER}]

    --  Error_Recovery : Cannot raise Error_Resync
    */
    // [x]
    pub fn handled_sequence_of_statements(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let handled_stmt_seq_sloc = s.get_token_loc();
            let statements = s.sequence_of_statements(SSRec::EXTM_SREQ);

            let exception_handlers = if matches!(s.get_token(), Token::Exception) {
                s.scan(); // 跳过 EXCEPTION
                s.exception_handlers()
            } else {
                Vec::new()
            };

            s.new_node(
                AstNode::HandledSequenceOfStatements {
                    statements,
                    exception_handlers,
                },
                handled_stmt_seq_sloc,
            )
        })
    }

    /*
    -----------------------------
    -- 11.2  Exception Handler --
    -----------------------------

    --  EXCEPTION_HANDLER ::=
    --    when [CHOICE_PARAMETER_SPECIFICATION :]
    --      EXCEPTION_CHOICE {| EXCEPTION_CHOICE} =>
    --        SEQUENCE_OF_STATEMENTS

    --  CHOICE_PARAMETER_SPECIFICATION ::= DEFINING_IDENTIFIER

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn exception_handler(&mut self) -> NodeId {
        self.scope_exec(|s| {
            let handler_sloc = s.get_token_loc();
            s.t_when(); // 检查 WHEN

            let choice_param_node;
            if let Token::Identifier(name) = s.get_token() {
                let name = name.clone();
                let choice_param_sloc = s.get_token_loc();
                let scan_state = s.save_scan_state();
                s.scan(); // 跳过 identifier

                match s.get_token() {
                    Token::Colon => {
                        s.scan(); // 跳过 :
                        choice_param_node = s.new_node(AstNode::DefiningIdentifier(name), choice_param_sloc)
                    }
                    Token::Others => {
                        s.error_msg("missing \":\"".to_string());
                        choice_param_node = s.new_node(AstNode::DefiningIdentifier(name), choice_param_sloc)
                    }
                    _ => {
                        s.restore_scan_state(scan_state);
                        choice_param_node = NodeId::EMPTY;
                    }
                }
            } else {
                choice_param_node = NodeId::EMPTY;
            }

            let mut exception_choices = Vec::new();

            loop {
                exception_choices.push(s.exception_choice());
                if !matches!(s.get_token(), Token::VerticalBar) {
                    break;
                }
                s.scan(); // 跳过 |
            }

            s.tf_arrow(); // 检查 =>
            let statements = s.sequence_of_statements(SSRec::SREQ_WHTM);
            s.new_node(
                AstNode::ExceptionHandler {
                    exception_choices,
                    choice_parameter: choice_param_node,
                    statements,
                },
                handler_sloc,
            )
        })
    }

    /*
    ------------------------------------------
    -- 11.2  Choice Parameter Specification --
    ------------------------------------------

    --  Parsed by P_Exception_Handler (11.2)

    ----------------------------
    -- 11.2  Exception Choice --
    ----------------------------

    --  EXCEPTION_CHOICE ::= exception_NAME | others

    --  Error recovery: cannot raise Error_Resync. If an error occurs, then the
    --  scan pointer is advanced to the next arrow or vertical bar or semicolon.
    */
    // [x]
    pub fn exception_choice(&mut self) -> NodeId {
        self.scope_exec_with_handler(
            |s| {
                if matches!(s.get_token(), Token::Others) {
                    s.scan(); // 跳过 OTHERS
                    Ok(s.new_node(AstNode::OthersChoice, s.get_prev_token_loc()))
                } else {
                    s.name()
                }
            },
            |s, err| match err {
                ParseError::Resync => {
                    s.resync_choice();
                    NodeId::ERROR
                }
                _ => unreachable!(),
            },
        )
    }

    /*
    ---------------------------
    -- 11.3  Raise Statement --
    ---------------------------

    --  RAISE_STATEMENT ::= raise [exception_NAME];

    --  The caller has verified that the initial token is RAISE

    --  Error recovery: can raise Error_Resync
    */
    // [x]
    pub fn raise_statement(&mut self) -> Result<NodeId, ParseError> {
        self.scope_exec_throw(|s| {
            let raise_loc = s.get_token_loc();
            s.scan(); // 跳过 RAISE

            let name = if !matches!(s.get_token(), Token::Semicolon) {
                s.name()?
            } else {
                NodeId::EMPTY
            };

            s.tf_semicolon(); // 检查 ;
            Ok(s.new_node(AstNode::RaiseStatement { name }, raise_loc))
        })
    }

    /*
    ------------------------------
    -- Parse_Exception_Handlers --
    ------------------------------

    --  This routine scans out a list of exception handlers appearing in a
    --  construct as:

    --    exception
    --      EXCEPTION_HANDLER {EXCEPTION_HANDLER}

    --  The caller has scanned out the EXCEPTION keyword

    --  Control returns after scanning the last exception handler, presumably
    --  at the keyword END, but this is not checked in this routine.

    --  Error recovery: cannot raise Error_Resync
    */
    // [x]
    pub fn exception_handlers(&mut self) -> Vec<NodeId> {
        self.scope_exec(|s| {
            let mut handlers_list = s.pragmas_opt();

            if matches!(s.get_token(), Token::End) {
                s.error_msg("must have at least one exception handler!".to_string());
            } else {
                loop {
                    handlers_list.push(s.exception_handler());
                    if !matches!(s.get_token(), Token::When) {
                        break;
                    }
                }
            }

            handlers_list
        })
    }
}
