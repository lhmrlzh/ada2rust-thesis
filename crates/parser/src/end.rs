use lexer::lexer::ScanState;
use lexer::token::Token;

use crate::chapters::ch5::SSRec;
use crate::common::NO_LOC;
use crate::mem::NodeId;
use crate::node::AstNode;
use crate::parser::Parser;
use crate::scope::{SSEndType, Scope};

enum EndActionType {
    AcceptAsScanned,
    InsertAndAccept,
    SkipAndAccept,
    SkipAndReject,
}

struct EndContext {
    end_action: EndActionType,
    end_sloc: usize,
    end_ok: bool,
    end_column: usize,
    end_type: SSEndType,
    end_labl: NodeId,
    end_labl_present: bool,
    syntax_ok: bool,
    token_ok: bool,  // 类型一致
    label_ok: bool,  // 标签一致
    column_ok: bool, // 位置一致
    scan_state: ScanState,
}

impl Default for EndContext {
    fn default() -> Self {
        EndContext {
            end_action: EndActionType::SkipAndReject,
            end_sloc: NO_LOC,
            end_ok: false,
            end_column: NO_LOC,
            end_type: SSEndType::Dummy,
            end_labl: NodeId::EMPTY,
            end_labl_present: false,
            syntax_ok: false,
            token_ok: false,
            label_ok: false,
            column_ok: false,
            scan_state: ScanState::default(),
        }
    }
}

impl Parser {
    /*
    --  Called when an end sequence is required. In the absence of an error
    --  situation, Token contains Tok_End on entry, but in a missing end
    --  case, this may not be the case. Pop_End_Context is used to determine
    --  the appropriate action to be taken. The returned result is True if
    --  an End sequence was encountered and False if no End sequence was
    --  present. This occurs if the END keyword encountered was determined
    --  to be improper and deleted (i.e. Pop_End_Context set End_Action to
    --  Skip_And_Reject). Note that the END sequence includes a semicolon,
    --  except in the case of END RECORD, where a semicolon follows the END
    --  RECORD, but is not part of the record type definition itself.
    */
    // [x]
    fn check_end(&mut self, ctx: &mut EndContext) -> bool {
        self.scope_exec(|s| {
            if !matches!(s.get_token(), Token::End) {
                ctx.end_type = SSEndType::Dummy;
            } else {
                ctx.scan_state = s.save_scan_state();
                ctx.end_sloc = s.get_token_loc();
                ctx.end_column = s.get_start_column();
                ctx.end_ok = true;
                s.scan(); // 跳过 END

                // span_node 本身在 check_end() 失败的情况下是无效的
                let span_node = s.scope_stack.top().unwrap().node;
                if !span_node.is_empty() {
                    s.set_eloc(span_node, s.get_token_loc());
                }

                match s.get_token() {
                    // 不允许后置名称
                    Token::Case => {
                        ctx.end_type = SSEndType::Case;
                        s.scan(); // 跳过 CASE
                    }
                    Token::If => {
                        ctx.end_type = SSEndType::If;
                        s.scan(); // 跳过 IF
                    }
                    Token::Record => {
                        ctx.end_type = SSEndType::Record;
                        s.scan(); // 跳过 RECORD
                    }
                    Token::Select => {
                        ctx.end_type = SSEndType::Select;
                        s.scan(); // 跳过 SELECT
                    }
                    // 允许后置名称
                    token => {
                        // 检查标签
                        match token {
                            Token::Loop => {
                                ctx.end_type = SSEndType::Loop;
                                s.scan(); // 跳过 LOOP
                            }
                            Token::For | Token::While => {
                                // 暂时接受标签的错误（应该是 LOOP ）
                                if !s.token_is_at_start_of_line() {
                                    ctx.end_type = SSEndType::Loop;
                                    ctx.end_ok = false;
                                    s.scan(); // 跳过 FOR 或者 WHILE
                                } else {
                                    ctx.end_type = SSEndType::Name;
                                }
                            }
                            _ => ctx.end_type = SSEndType::Name,
                        }

                        // 检查名称
                        if matches!(
                            s.get_token(),
                            Token::Identifier(_) | Token::StringLiteral(_) | Token::OperatorSymbol(_)
                        ) {
                            /*  有两种情况：
                                1. 换行后正常的名称
                                    END LOOP
                                    NAME ;
                                2. 换行后有新的语句
                                    END LOOP
                                    NAME := ... ;
                            */
                            let (name_scan_state, name_on_separate_line) = if s.token_is_at_start_of_line() {
                                (s.save_scan_state(), true)
                            } else {
                                (ScanState::default(), false)
                            };

                            ctx.end_labl = s.designator(); // XXX: 这个 end_labl 后续需要丢弃
                            ctx.end_labl_present = true;

                            if name_on_separate_line {
                                // 检查是否匹配情况2
                                if !matches!(s.get_token(), Token::Semicolon)
                                    || !s.same_label(ctx.end_labl, s.scope_stack.top().unwrap().labl)
                                {
                                    s.restore_scan_state(name_scan_state);
                                    s.scope_clean_up();
                                    ctx.end_labl = NodeId::EMPTY;
                                    ctx.end_labl_present = false;
                                }
                            }
                        } else {
                            ctx.end_labl = s.scope_stack.top().unwrap().labl;
                            if !ctx.end_labl.is_error_or_empty() {
                                // 构造一个虚拟的名称
                                match s.get_node(ctx.end_labl).unwrap_or_default() {
                                    AstNode::DefiningProgramUnitName {
                                        name,
                                        defining_identifier,
                                    } => {
                                        let name = *name;
                                        let defining_identifier = *defining_identifier;

                                        let eref = s.new_node(
                                            AstNode::Identifier(s.get_node(defining_identifier).unwrap().get_chars()),
                                            s.get_token_loc(),
                                        );
                                        s.set_comes_from_source(eref, false);

                                        let name = s.copy_name(name);
                                        ctx.end_labl = s.new_node(
                                            AstNode::Designator { name, identifier: eref },
                                            s.get_token_loc(),
                                        );
                                    }
                                    AstNode::DefiningIdentifier(name) | AstNode::Identifier(name) => {
                                        ctx.end_labl = s.new_node(AstNode::Identifier(name.clone()), s.get_token_loc());
                                    }
                                    AstNode::DefiningOperatorSymbol(op_kind) | AstNode::OperatorSymbol(op_kind) => {
                                        ctx.end_labl = s.new_node(AstNode::OperatorSymbol(*op_kind), s.get_token_loc());
                                    }
                                    _ => {}
                                }
                                s.set_comes_from_source(ctx.end_labl, false);
                                ctx.end_labl_present = false;
                            }
                        }
                    }
                }

                /* 除了 END RECORD 以外，其他情况必须检测一个 ; 的结尾
                原因：
                    1. END RECORD ; 自身可以是 record_representation_clause 子句的结尾，
                       而这个结尾的 ; 是在其归约函数中检查的
                */
                if !matches!(ctx.end_type, SSEndType::Record) {
                    if matches!(s.get_token(), Token::Semicolon) {
                        s.t_semicolon(); // 跳过 ;
                    } else if s.token_is_at_start_of_line() || matches!(s.get_token(), Token::Colon | Token::Dot) {
                        s.t_semicolon(); // 检查 ;
                    } else {
                        ctx.end_ok = false;
                    }
                }
            }

            // 弹出当前的end_context
            s.pop_end_context(ctx);

            match ctx.end_action {
                EndActionType::AcceptAsScanned => {
                    while !s.token_is_at_start_of_line()
                        && !matches!(s.get_prev_token(), Token::Record | Token::Semicolon)
                        && !matches!(s.get_token(), Token::End | Token::Eof)
                    {
                        s.scan(); // 跳过 junk
                    }
                    true
                }
                EndActionType::InsertAndAccept => true,
                EndActionType::SkipAndAccept => {
                    s.end_skip();
                    true
                }
                EndActionType::SkipAndReject => {
                    s.end_skip();
                    false
                }
            }
        })
    }

    // check_end函数的包容性其实非常强，只会拒绝有 END 的情况
    // 并且此时会抛弃 END，相当于下次必然接受
    // [x]
    pub fn check_end_without_ctx(&mut self) -> bool {
        self.scope_exec(|s| {
            let ctx = &mut EndContext::default();
            let res = s.check_end(ctx);
            s.scope_clean_up(); // 清理临时节点
            res
        })
    }

    // [x]
    fn same_label(&self, label1: NodeId, label2: NodeId) -> bool {
        let node1 = self.get_node(label1).unwrap_or(&AstNode::Empty);
        let node2 = self.get_node(label2).unwrap_or(&AstNode::Empty);
        match (node1, node2) {
            // Has_Chars的情况
            (label1, label2) if label1.is_has_chars() && label2.is_has_chars() => {
                label1.get_chars() == label2.get_chars()
            }
            // 具有层级结构的情况
            (
                AstNode::SelectedComponent {
                    prefix: p1,
                    selector_name: s1,
                },
                AstNode::SelectedComponent {
                    prefix: p2,
                    selector_name: s2,
                },
            ) => self.same_label(*s1, *s2) && self.same_label(*p1, *p2),
            (
                AstNode::Designator {
                    name: n1,
                    identifier: i1,
                },
                AstNode::DefiningProgramUnitName {
                    name: n2,
                    defining_identifier: d2,
                },
            ) => self.same_label(*i1, *d2) && self.same_label(*n1, *n2),
            // 其余情况
            _ => false,
        }
    }

    // [x]
    fn copy_name(&mut self, n: NodeId) -> NodeId {
        self.scope_exec(|s| {
            let node = s.get_node(n).unwrap_or_default();
            match node {
                AstNode::SelectedComponent { prefix, selector_name } => {
                    let (prefix, selector_name) = (*prefix, *selector_name);
                    let prefix = s.copy_name(prefix);
                    let selector_name = s.copy_name(selector_name);
                    s.new_node(AstNode::SelectedComponent { prefix, selector_name }, s.get_token_loc())
                }
                n => s.new_node(AstNode::Identifier(n.get_chars()), s.get_token_loc()),
            }
        })
    }

    /// 用于跳过一个块的END部分，并且该END部分已经被认定为语法上错误，
    /// 结果是将扫描位置放到最可能的合理位置
    ///
    /// 要求：token == Token::End
    ///
    /// # Arguments
    ///
    /// - `&mut self` (&mut Parser) - 语法分析器自身
    // [x]
    fn end_skip(&mut self) {
        self.scan(); // 跳过 END

        // 即漏写了 ; 的情况：
        // END
        // Process_Input;
        if self.token_is_at_start_of_line() {
            return;
        }

        // 此时的情况：
        // END ;
        if matches!(self.get_token(), Token::Semicolon) {
            self.t_semicolon();
            return;
        }

        // 此时必然是同一行
        // 吞掉同一行 END 后的 token
        // END CASE ...
        if matches!(
            self.get_token(),
            // 正常记号
            Token::Case
                | Token::If
                | Token::Loop
                | Token::Record
                | Token::Select
                // 误写的 LOOP 标识
                | Token::While
                | Token::For
                // 运算符
                | Token::Abs
                | Token::And
                | Token::Mod
                | Token::Not
                | Token::Or
                | Token::Xor
        ) {
            self.scan(); // 跳过 END 后的 token

            if self.token_is_at_start_of_line() {
                // 同上，即换行漏写 ;
                return;
            } else if matches!(self.get_prev_token(), Token::Record) {
                // END RECORD 后不接名字，直接返回
                return;
            } else if matches!(self.get_token(), Token::Semicolon) {
                // 当前情况：END XXX ;
                self.t_semicolon(); // 跳过 ;
                return;
            }
        }

        // 检查同一行的标签，例如 END LOOP XXX
        loop {
            if self.token_is_at_start_of_line() {
                return;
            }

            if !matches!(
                self.get_token(),
                Token::Identifier(_) | Token::OperatorSymbol(_) | Token::StringLiteral(_)
            ) {
                break;
            }

            self.scan(); // 跳过名称 token

            // NOTE: 看起来这里这样做是为了避免一种极端情况即
            //      END LOOP Game
            //      . Mod
            //      . XXX
            //      ...
            if self.token_is_at_start_of_line() {
                return;
            } else if matches!(self.get_token(), Token::Dot) {
                self.scan(); // 跳过 .
            }
        }

        // 跳过最后的 ;
        if matches!(self.get_token(), Token::Semicolon) {
            self.t_semicolon(); // 跳过 ;
        } else {
            // 没有分号的情况下必须一路找到一个可行的结束标识
            while !matches!(self.get_token(), Token::End | Token::Eof | Token::Semicolon)
                && !self.token_is_at_start_of_line()
            {
                self.scan();
            }
        }
    }

    /*
    --------------------
    -- End Statements --
    --------------------

    --  This procedure is called when END is required or expected to terminate
    --  a sequence of statements. The caller has already made an appropriate
    --  entry on the scope stack to describe the expected form of the END.
    --  End_Statements should only be used in cases where the only appropriate
    --  terminator is END.

    --  Error recovery: cannot raise Error_Resync;
    */
    // [x]
    pub fn end_statements(&mut self, parent: NodeId) {
        self.scope_exec(|s| {
            let ctx = &mut EndContext::default();
            loop {
                if s.check_end(ctx) {
                    if !parent.is_empty() {
                        s.set_end_label(parent, ctx.end_labl);
                    } else {
                        s.scope_clean_up(); // 清理节点
                    }

                    return;
                }

                let _junk = s.sequence_of_statements(SSRec::NONE);
                s.scope_clean_up(); // 清理垃圾节点以及check_end创建的临时节点
            }
        })
    }

    // [x]
    fn evaluate_end_entry(&self, ctx: &mut EndContext, scope: &Scope) {
        ctx.column_ok = ctx.end_column == scope.ecol;
        ctx.token_ok =
            ctx.end_type == scope.etyp || (matches!(ctx.end_type, SSEndType::Name) && scope.etyp >= SSEndType::Name);
        ctx.label_ok = ctx.end_labl_present && (self.same_label(ctx.end_labl, scope.labl) || scope.labl.is_error());
        ctx.syntax_ok = if !ctx.token_ok || !ctx.end_ok {
            false
        } else if ctx.label_ok {
            true
        } else if ctx.end_labl_present {
            // TODO：此处有拼写错误检查，先忽略 [par-endh.adb:701-732]
            false
        } else if matches!(ctx.end_type, SSEndType::Loop) {
            !self.explicit_start_label(scope)
        } else if matches!(ctx.end_type, SSEndType::Name) {
            !self.explicit_start_label(scope) || !scope.lreq
        } else {
            true
        };
    }

    // [x]
    fn explicit_start_label(&self, scope: &Scope) -> bool {
        let l = match self.get_node(scope.labl) {
            Some(l) => l,
            None => return false,
        };

        if l.is_empty() {
            false
        } else if self.get_comes_from_source(scope.labl) {
            true
        } else {
            false
        }
    }

    // [x]
    fn output_end_deleted(&mut self, ctx: &EndContext) {
        match ctx.end_type {
            SSEndType::Loop => self.error_msg("no LOOP for this END LOOP!".to_string()),
            SSEndType::Case => self.error_msg("no CASE for this END CASE!".to_string()),
            SSEndType::If => self.error_msg("no IF for this END IF!".to_string()),
            SSEndType::Record => self.error_msg("no RECORD for this END RECORD!".to_string()),
            SSEndType::Select => self.error_msg("no SELECT for this END SELECT!".to_string()),
            _ => self.error_msg("no BEGIN for this END!".to_string()),
        }
    }

    // [x]
    fn output_end_expected(&mut self, ctx: &mut EndContext, ins: bool) {
        let scope = self.scope_stack.top_mut().unwrap();
        if scope.junk {
            return;
        }

        ctx.end_type = scope.etyp;

        // TODO：有一些确定打印位置的操作，目前先忽略了
        match ctx.end_type {
            SSEndType::Case => self.error_msg("expected END CASE; for CASE!".to_string()),
            SSEndType::If => self.error_msg("expected END IF; for IF!".to_string()),
            SSEndType::Loop => self.error_msg("expected END LOOP; for LOOP!".to_string()),
            SSEndType::Record => self.error_msg("expected END RECORD; for RECORD!".to_string()),
            SSEndType::Select => self.error_msg("expected END SELECT; for SELECT!".to_string()),
            SSEndType::Name => self.error_msg("expected END; for BEGIN!".to_string()),
            _ => {
                if !ins {
                    self.error_msg("expected END; for BEGIN!".to_string());
                } else {
                    scope.etyp = SSEndType::BadIs;
                }
            }
        }
    }

    /*
    --  Output a message just before the current token, complaining that the
    --  END is not of the right form. The message indicates the expected form.
    --  The information for the message is taken from the top entry in the
    --  scope stack. Note that in the case of a suspicious IS, we do not output
    --  the message, but instead simply mark the scope stack entry as a bad IS.
    */
    // [x]
    fn output_end_missing(&mut self, ctx: &mut EndContext) {
        let scope = self.scope_stack.top_mut().unwrap();
        if scope.junk {
            return;
        }

        ctx.end_type = scope.etyp;

        // TODO：有一些确定打印位置的操作，目前先忽略了 [par-endh.adb:880-931]
        match ctx.end_type {
            SSEndType::Case => self.error_msg("missing END CASE; for CASE!".to_string()),
            SSEndType::If => self.error_msg("missing END IF; for IF!".to_string()),
            SSEndType::Loop => self.error_msg("missing END LOOP; for LOOP!".to_string()),
            SSEndType::Record => self.error_msg("missing END RECORD; for RECORD!".to_string()),
            SSEndType::Select => self.error_msg("missing END SELECT; for SELECT!".to_string()),
            SSEndType::Name => self.error_msg("missing END; for BEGIN!".to_string()),
            _ => scope.etyp = SSEndType::BadIs,
        }
    }

    /*
    --  Pop_End_Context is called after processing a construct, to pop the
    --  top entry off the end stack. It decides on the appropriate action to
    --  to take, signalling the result by setting End_Action as described in
    --  the global variable section.
    */
    // [x]
    fn pop_end_context(&mut self, ctx: &mut EndContext) {
        // check_end() 中未找到 END 的情况
        if ctx.end_type == SSEndType::Dummy {
            self.output_end_missing(ctx);
            self.scope_stack.pop();
            ctx.end_action = EndActionType::InsertAndAccept;
            return;
        }

        // 顶层的 END 必须是最外层
        if matches!(self.get_token(), Token::Eof | Token::With | Token::Separate)
            && ctx.end_type >= SSEndType::Name
            && (!ctx.end_labl_present || self.same_label(ctx.end_labl, self.scope_stack[0].labl))
            && self.scope_stack.len() > 1
        {
            // 回退到 END 的位置，相当于补充了一个 END，并确保外层不会缺少 END 符号
            self.restore_scan_state(std::mem::take(&mut ctx.scan_state));
            self.output_end_expected(ctx, true);
            self.scope_stack.pop();
            ctx.end_action = EndActionType::InsertAndAccept;
            return;
        }

        // 正常的评估过程
        self.evaluate_end_entry(ctx, self.scope_stack.top().unwrap());

        // 语法上没有错误
        if ctx.syntax_ok {
            if ctx.end_labl_present && matches!(self.get_token(), Token::End) {
                let scan_state = self.save_scan_state();
                let end_loc = self.get_token_loc();
                let mut dup_found = false;
                self.scan(); // 跳过 END

                if matches!(self.get_token(), Token::Identifier(_) | Token::OperatorSymbol(_)) {
                    let nxt_labl = self.designator();

                    // 检查是否重复了一遍 end label ;
                    if matches!(self.get_token(), Token::Semicolon)
                        && self.same_label(ctx.end_labl, nxt_labl) // 标签名一致
                        && ctx.end_column == self.get_start_column() // 缩进一致
                        && (self.scope_stack.len() == 1 // 当前为顶层
                            || !self.explicit_start_label(self.scope_stack.get(self.scope_stack.len() - 2).unwrap()) // 外层没有显式 label
                            || !self.same_label( // 内外层标签名不一致
                                ctx.end_labl,
                                self.scope_stack.get(self.scope_stack.len() - 2).unwrap().labl,
                            ))
                    {
                        self.t_semicolon();
                        self.error_msg("duplicate end line ignored".to_string());
                        dup_found = true;
                    }
                }

                if !dup_found {
                    self.restore_scan_state(scan_state);
                }
            }

            self.scope_stack.pop();
            ctx.end_action = EndActionType::AcceptAsScanned;
            return;
        }

        self.restore_scan_state(ctx.scan_state.clone());

        let pretty_good = (ctx.token_ok && (ctx.column_ok || ctx.label_ok))
            || matches!(self.scope_stack.top().unwrap().etyp, SSEndType::Record);

        // 此时我们期望 ctx.end_ok == true，用以匹配外层的 end 结构
        // 即当前层级的 end 被我们认为不匹配（或者是遗漏）
        let mut scope_iter_rev = self.scope_stack.iter().rev();
        scope_iter_rev.next(); // 跳过当前域级别
        for scope in scope_iter_rev {
            self.evaluate_end_entry(ctx, scope);
            let outer_match = if ctx.syntax_ok {
                if pretty_good {
                    ctx.label_ok && ctx.column_ok
                } else {
                    ctx.label_ok || ctx.column_ok
                }
            } else {
                false
            };

            if outer_match {
                self.output_end_missing(ctx);
                self.scope_stack.pop();
                ctx.end_action = EndActionType::InsertAndAccept;
                return;
            }
        }

        if pretty_good
            || ctx.end_column <= self.scope_stack.top().unwrap().ecol
            || (ctx.end_type == self.scope_stack.top().unwrap().etyp && ctx.end_type == SSEndType::Loop)
        {
            self.output_end_expected(ctx, false);
            self.scope_stack.pop();
            ctx.end_action = EndActionType::SkipAndAccept;
        } else {
            // 此时 END 的层级太深，并且语义上无法确定其属于哪一层，只能丢弃
            self.output_end_deleted(ctx);
            ctx.end_action = EndActionType::SkipAndReject;
        }
    }
}
