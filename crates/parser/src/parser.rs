use lexer::lexer::Lexer;
use lexer::lexer::ScanState;
use lexer::token::Token;

use crate::common::NO_LOC;
use crate::error::ParseError;
use crate::mem::{ErrorMsgId, ErrorMsgStore, NodeId, NodeStore};
use crate::node::{AstNode, AstNodeMetadata};
use crate::scope::ScopeStack;

#[derive(PartialEq, PartialOrd, Clone, Copy, Default)]
pub enum ExprForm {
    SimpleName,
    Name,
    Simple,
    RangeAttr,
    #[default]
    NonSimple,
}

pub struct Parser {
    lexer: Lexer,
    pub(crate) scope_stack: ScopeStack,
    pub(crate) node_table: NodeStore,
    node_stack: Vec<Vec<NodeId>>,
    error_msgs: ErrorMsgStore,

    /* Parser 状态变量 */
    pub(crate) num_library_units: u32,
    pub(crate) expr_form: ExprForm,
    pub(crate) last_resync_point: usize,
    // sis_xxx：专门处理 IS 被写为 ; 的错误情况
    pub(crate) sis_entry_active: bool,
    pub(crate) sis_labl: NodeId,
    pub(crate) sis_sloc: usize,
    pub(crate) sis_ecol: usize,
    pub(crate) sis_semicolon_sloc: usize,
    pub(crate) sis_declaration_node: NodeId,
    pub(crate) sis_missing_semicolon_message: ErrorMsgId,
    // missing_begin的错误信息
    pub(crate) missing_begin_msg: ErrorMsgId,
    // 错误信息管理（仅用于临时设置是否启用错误输出）
    pub(crate) error_msg_activate: bool, // 控制是否启用错误输出
    // 注释收集（由 scan() 内部处理，语法规则无感知）
    pub(crate) pending_leading_comments: Vec<String>,
    pub(crate) last_meaningful_line_start: usize,
    pub(crate) last_significant_node_id: NodeId,
}

impl Parser {
    #[inline]
    pub fn scan(&mut self) {
        loop {
            self.lexer.scan();
            let token = self.lexer.get_token();

            if let Token::Comment(text) = token {
                let comment_line = self.lexer.get_current_line_start();
                if comment_line == self.last_meaningful_line_start
                    && !self.last_significant_node_id.is_empty()
                {
                    // 同行注释 → 挂载到上一个节点的 trailing_inline
                    if let Some(meta) = self.node_table.get_metadata_mut(self.last_significant_node_id) {
                        meta.trailing_inline = Some(text.clone());
                    }
                } else {
                    // 独立行注释 → 累积为下一个节点的 leading_comments
                    self.pending_leading_comments.push(text.clone());
                }
                continue;
            }

            // 非注释 token：记录其行号，返回给调用方
            self.last_meaningful_line_start = self.lexer.get_current_line_start();
            return;
        }
    }
    #[inline]
    pub fn save_scan_state(&self) -> ScanState {
        self.lexer.save_scan_state()
    }
    #[inline]
    pub fn restore_scan_state(&mut self, saved_state: ScanState) {
        self.lexer.restore_scan_state(saved_state);
    }
}

impl Parser {
    pub fn new() -> Parser {
        Parser {
            lexer: Lexer::new(),
            scope_stack: ScopeStack::new(),
            node_table: NodeStore::new(),
            node_stack: vec![Vec::new()],
            error_msgs: ErrorMsgStore::new(),
            // Parser 状态变量
            num_library_units: 0,
            expr_form: ExprForm::default(),
            last_resync_point: NO_LOC,
            sis_entry_active: false,
            sis_labl: NodeId::EMPTY,
            sis_sloc: NO_LOC,
            sis_ecol: NO_LOC,
            sis_semicolon_sloc: NO_LOC,
            sis_declaration_node: NodeId::EMPTY,
            sis_missing_semicolon_message: ErrorMsgId::EMPTY,
            missing_begin_msg: ErrorMsgId::EMPTY,
            // 错误信息管理
            error_msg_activate: true, // 默认激活错误信息
            // 注释收集
            pending_leading_comments: Vec::new(),
            last_meaningful_line_start: NO_LOC,
            last_significant_node_id: NodeId::EMPTY,
        }
    }

    pub fn init(&mut self, source: Vec<char>) {
        self.lexer.init(source);
        self.expr_form = ExprForm::default();
    }

    pub fn new_node(&mut self, node: AstNode, sloc: usize) -> NodeId {
        let id = self.node_table.add(node);
        if let Some(scope) = self.node_stack.last_mut() {
            scope.push(id);
        }
        let metadata = self.node_table.get_metadata_mut(id).unwrap();
        metadata.sloc = sloc;
        metadata.leading_comments = std::mem::take(&mut self.pending_leading_comments);
        self.last_significant_node_id = id;
        id
    }

    /// 取出当前未认领的前置注释，作为作用域节点的 trailing_block。
    ///
    /// 在解析到 `end`、`end if`、`end loop` 等闭合标记时调用。
    /// 此时 pending_leading_comments 中残留的注释没有后续节点可认领，
    /// 应归属到外层作用域节点。
    pub fn take_trailing_block(&mut self) -> Vec<String> {
        std::mem::take(&mut self.pending_leading_comments)
    }

    #[inline]
    pub fn scope_enter(&mut self) {
        self.node_stack.push(Vec::new());
    }

    #[inline]
    pub fn scope_commit(&mut self) {
        if let Some(current) = self.node_stack.pop() {
            if let Some(parent) = self.node_stack.last_mut() {
                parent.extend(current);
            }
        }
    }

    #[inline]
    pub fn scope_commit_nodes(&mut self, nodes: Vec<NodeId>) {
        if let Some(parent) = self.node_stack.last_mut() {
            parent.extend(nodes);
        }
    }

    #[inline]
    pub fn scope_pop(&mut self) -> Vec<NodeId> {
        if let Some(current) = self.node_stack.pop() {
            current
        } else {
            Vec::new()
        }
    }

    /// 清空当前作用域并退出
    #[inline]
    pub fn scope_abort(&mut self) {
        if let Some(current) = self.node_stack.pop() {
            for node_id in current {
                self.node_table.remove(node_id);
            }
        }
    }

    /// 清空当前作用域，但不退出
    ///
    /// # Arguments
    ///
    /// - `&mut self` (`undefined`) - Describe this parameter.
    ///
    /// # Examples
    ///
    /// 在返回时返回了一个与前面节点无关的节点，如`NodeId::EMPTY`，一般是额外的异常处理，
    /// 即手动返回一个`NodeId:ERROR`来通知错误的情况，而不是抛出一个`Err(ParseError)`
    /// ```ignore
    /// self.scope_exec(|s| {
    ///     let _expr = s.expression();
    ///     s.scope_clean_up();
    ///     NodeId::EMPTY
    /// })
    /// ```
    #[inline]
    pub fn scope_clean_up(&mut self) {
        if let Some(cur) = self.node_stack.last_mut() {
            for node_id in &*cur {
                self.node_table.remove(*node_id);
            }
            cur.clear();
        }
    }

    /// 在一个scope内执行一个解析函数，自动处理成功/失败时的commit/abort
    /// 提供完整的IDE类型提示和自动补全支持
    ///
    /// # Notice
    /// 对于任何需要使用new_node的函数体，都必须包裹为scope_exec的形式，
    /// 以确保节点能够被正常地放入node栈中管理
    ///
    /// # Example
    /// 1. 用于显式地成功执行一个作用域，并将创建的节点提交到父节点去
    /// ```ignore
    /// self.scope_exec(|s| {
    ///     // parse something, create nodes
    /// })
    /// ```
    /// 2. 用于临时创建一个作用域以清理垃圾
    /// ```ignore
    /// self.scope_exec(|s| {
    ///     let _junk = s.expression();
    ///     s.scope_clean_up();
    /// })
    /// ```
    #[inline]
    pub fn scope_exec<F, T>(&mut self, f: F) -> T
    where
        F: FnOnce(&mut Self) -> T,
    {
        self.scope_enter();
        let result = f(self);
        self.scope_commit();
        result
    }

    /// 在一个scope内执行一个解析函数，自动处理成功/失败时的commit/abort
    /// 提供完整的IDE类型提示和自动补全支持
    ///
    /// # Notice
    /// 对于任何需要使用new_node的函数体，都必须包裹为scope_exec的形式，
    /// 以确保节点能够被正常地放入node栈中管理
    #[inline]
    pub fn scope_exec_throw<F, T>(&mut self, f: F) -> Result<T, ParseError>
    where
        F: FnOnce(&mut Self) -> Result<T, ParseError>,
    {
        self.scope_enter();
        match f(self) {
            Ok(result) => {
                self.scope_commit();
                Ok(result)
            }
            Err(err) => {
                self.scope_abort();
                Err(err)
            }
        }
    }

    /// 在一个scope内执行一次解析函数，自动处理成功/失败时的commit/abort
    /// 提供完整的IDE类型提示和自动补全支持
    ///
    /// # Notice
    /// 对于任何需要使用new_node的函数体，都必须包裹为scope_exec的形式，
    /// 以确保节点能够被正常地放入node栈中管理，此外handler不应当继续抛出错误，
    /// 以降低代码复杂度
    ///
    /// # Arguments
    ///
    /// - `&mut self` (`undefined`) - Describe this parameter.
    /// - `f` (`F`) - Describe this parameter.
    /// - `h` (`H`) - 异常处理程序，
    ///
    /// # Returns
    ///
    /// - `T where F: FnOnce(&mut Self) -> Result<T, ParseError>, H: FnOnce(&mut Self, ParseError) -> T,` - Describe the return value.
    ///
    /// # Errors
    ///
    /// Describe possible errors.
    ///

    /// 在一个scope内执行一次解析函数，自动处理成功/失败时的commit/abort
    /// 提供完整的IDE类型提示和自动补全支持
    ///
    /// # Notice
    /// 对于任何需要使用new_node的函数体，都必须包裹为scope_exec的形式，
    /// 以确保节点能够被正常地放入node栈中管理，此外handler不应当继续抛出错误，
    /// 以降低代码复杂度
    ///
    /// # Arguments
    ///
    /// - `&mut self` (`undefined`) - Describe this parameter.
    /// - `f` (`F: FnOnce(&mut Self) -> Result<T, ParseError>`) - 正常的程序处理逻辑，返回值为`Result<T, ParseError>`
    /// - `h` (`H: FnOnce(&mut Self, ParseError) -> T`) - 异常处理函数，返回值类型为`T`
    ///
    /// # Returns
    ///
    /// - `T` - 原始程序期待的返回值
    /// ```
    #[inline]
    pub fn scope_exec_with_handler<F, H, T>(&mut self, f: F, h: H) -> T
    where
        F: FnOnce(&mut Self) -> Result<T, ParseError>,
        H: FnOnce(&mut Self, ParseError) -> T,
    {
        self.scope_enter();
        match f(self) {
            Ok(result) => {
                self.scope_commit();
                result
            }
            Err(err) => {
                self.scope_abort();
                h(self, err)
            }
        }
    }

    #[inline]
    pub fn scope_exec_without_commit<F, T>(&mut self, f: F) -> (T, Vec<NodeId>)
    where
        F: FnOnce(&mut Self) -> T,
    {
        self.scope_enter();
        let res = f(self);
        (res, self.scope_pop())
    }

    #[inline]
    pub fn scope_exec_throw_without_commit<F, T>(&mut self, f: F) -> Result<(T, Vec<NodeId>), ParseError>
    where
        F: FnOnce(&mut Self) -> Result<T, ParseError>,
    {
        self.scope_enter();
        match f(self) {
            Ok(result) => Ok((result, self.scope_pop())),
            Err(err) => {
                self.scope_abort();
                Err(err)
            }
        }
    }
    /// 保存当前栈上的节点状态，用于后续的恢复，为了节点安全，
    /// 会清空当前栈上的所有节点
    ///
    /// # Notice
    /// 1. 此方法要求在作用域内操作，以确保作用域存在而不会导致获取作用域的`unwrap()`失败
    /// 2. 此方法使用后必须配对地使用`restore_scope_state()`，否则应当使用`scope_clean_up()`
    ///
    /// # Arguments
    ///
    /// - `&self` (`undefined`) - Describe this parameter.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Describe the return value.
    ///
    /// ```ignore
    /// let state = self.save_scope_state();
    /// // parse speculative content...
    /// self.scope_clean_up();
    /// self.restore_scope_state(state);
    /// ```
    #[inline]
    pub fn save_scope_state(&mut self) -> Vec<NodeId> {
        std::mem::take(self.node_stack.last_mut().unwrap())
    }

    /// 使用提供的节点数组恢复栈顶结构
    ///
    /// # Notice
    /// 1. 此方法要求恢复节点时，栈顶为空（或者你知道自己在做什么！）
    ///
    /// # Arguments
    ///
    /// - `&mut self` (`undefined`) - Describe this parameter.
    /// - `v` (`Vec<NodeId>`) - Describe this parameter.
    ///
    #[inline]
    pub fn restore_scope_state(&mut self, v: Vec<NodeId>) {
        std::mem::replace(self.node_stack.last_mut().unwrap(), v);
    }

    /// 从当前节点表中移除元素，会做两个操作：
    /// 1. 移除当前`self.node_table`上的节点
    /// 2. 尝试移除当前解析栈栈顶的该节点id，避免后续重复删除相同节点
    ///
    /// # Arguments
    ///
    /// - `&mut self` (`undefined`) - Describe this parameter.
    /// - `id` (`NodeId`) - 期望移除的节点id
    ///
    #[inline]
    pub fn remove_node(&mut self, id: NodeId) {
        self.node_table.remove(id);
        // 检查栈上是否有相同节点，反向查找以加快速度
        if let Some(cur) = self.node_stack.last_mut()
            && let Some(idx) = cur.iter().rposition(|node| *node == id)
        {
            cur.remove(idx);
        }
    }

    #[inline]
    pub fn remove_node_from_table(&mut self, id: NodeId) {
        self.node_table.remove(id);
    }

    #[inline]
    pub fn remove_nodes_from_table(&mut self, ids: Vec<NodeId>) {
        for id in ids {
            self.node_table.remove(id);
        }
    }

    /// Arena 总槽位数（含空洞）
    #[inline]
    pub fn arena_total_slots(&self) -> usize {
        self.node_table.total_slots()
    }

    /// Arena 存活节点数
    #[inline]
    pub fn arena_live_count(&self) -> usize {
        self.node_table.live_count()
    }

    /// Arena 空洞数
    #[inline]
    pub fn arena_hole_count(&self) -> usize {
        self.node_table.hole_count()
    }

    // parser自身属性
    #[inline]
    pub fn get_expr_form(&self) -> ExprForm {
        self.expr_form
    }

    // node_stack相关属性
    #[inline]
    pub fn get_node(&self, id: NodeId) -> Option<&AstNode> {
        self.node_table.get(id)
    }
    #[inline]
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut AstNode> {
        self.node_table.get_mut(id)
    }
    #[inline]
    pub fn get_metadata(&self, id: NodeId) -> Option<&AstNodeMetadata> {
        self.node_table.get_metadata(id)
    }
    #[inline]
    pub fn get_metadata_mut(&mut self, id: NodeId) -> Option<&mut AstNodeMetadata> {
        self.node_table.get_metadata_mut(id)
    }

    // metadata 相关属性，注意这些函数不做存在性检查
    #[inline]
    pub fn set_sloc(&mut self, id: NodeId, sloc: usize) {
        self.node_table.get_metadata_mut(id).unwrap().sloc = sloc;
    }
    #[inline]
    pub fn set_eloc(&mut self, id: NodeId, eloc: usize) {
        self.node_table.get_metadata_mut(id).unwrap().eloc = eloc;
    }
    #[inline]
    pub fn set_parent_count(&mut self, id: NodeId, parent_count: usize) {
        self.node_table.get_metadata_mut(id).unwrap().parent_count = parent_count;
    }
    #[inline]
    pub fn set_end_label(&mut self, id: NodeId, end_label: NodeId) {
        self.node_table.get_metadata_mut(id).unwrap().end_label = end_label;
    }
    #[inline]
    pub fn set_comes_from_source(&mut self, id: NodeId, comes_from_source: bool) {
        self.node_table.get_metadata_mut(id).unwrap().comes_from_source = comes_from_source;
    }
    #[inline]
    pub fn set_pragmas_before(&mut self, id: NodeId, pragmas: Vec<NodeId>) {
        self.node_table.get_metadata_mut(id).unwrap().pragmas_before = pragmas;
    }
    #[inline]
    pub fn set_pragmas_after(&mut self, id: NodeId, pragmas: Vec<NodeId>) {
        self.node_table.get_metadata_mut(id).unwrap().pragmas_after = pragmas;
    }
    #[inline]
    pub fn get_sloc(&self, id: NodeId) -> usize {
        self.node_table.get_metadata(id).unwrap().sloc
    }
    #[inline]
    pub fn get_eloc(&self, id: NodeId) -> usize {
        self.node_table.get_metadata(id).unwrap().eloc
    }
    #[inline]
    pub fn get_parent_count(&self, id: NodeId) -> usize {
        self.node_table.get_metadata(id).unwrap().parent_count
    }
    #[inline]
    pub fn get_end_label(&self, id: NodeId) -> NodeId {
        self.node_table.get_metadata(id).unwrap().end_label
    }
    #[inline]
    pub fn get_comes_from_source(&self, id: NodeId) -> bool {
        self.node_table.get_metadata(id).unwrap().comes_from_source
    }
    #[inline]
    pub fn get_pragmas_before(&self, id: NodeId) -> &Vec<NodeId> {
        &self.node_table.get_metadata(id).unwrap().pragmas_before
    }
    #[inline]
    pub fn get_pragmas_after(&self, id: NodeId) -> &Vec<NodeId> {
        &self.node_table.get_metadata(id).unwrap().pragmas_after
    }

    // Error Msgs 相关
    #[inline]
    pub fn set_error_msg(&mut self, id: ErrorMsgId, msg: String) {
        if let Some(message) = self.error_msgs.get_mut(id) {
            *message = msg;
        }
    }
    #[inline]
    pub fn get_error_msg(&self, id: ErrorMsgId) -> Option<&String> {
        self.error_msgs.get(id)
    }
    #[inline]
    pub fn get_cur_msg_id(&self) -> ErrorMsgId {
        self.error_msgs.last_id()
    }
    #[inline]
    pub fn error_count(&self) -> usize {
        self.error_msgs.len()
    }
    #[inline]
    pub fn error_messages(&self) -> &Vec<String> {
        self.error_msgs.all()
    }
    #[inline]
    pub fn enable_error_msg(&mut self) {
        self.error_msg_activate = true;
    }
    #[inline]
    pub fn disable_error_msg(&mut self) {
        self.error_msg_activate = false;
    }

    /// Conditionally store an error message. Controlled by error_msg_activate.
    #[inline]
    pub fn error_msg(&mut self, msg: String) {
        if self.error_msg_activate {
            self.error_msgs.add(msg);
        }
    }

    // lexer 相关属性
    pub fn get_source(&self) -> &Vec<char> {
        self.lexer.get_source()
    }
    #[inline]
    pub fn get_scan_loc(&self) -> usize {
        self.lexer.get_scan_loc()
    }
    #[inline]
    pub fn get_token(&self) -> &Token {
        &self.lexer.get_token()
    }
    #[inline]
    pub fn get_token_loc(&self) -> usize {
        self.lexer.get_token_loc()
    }
    #[inline]
    pub fn get_current_line_start(&self) -> usize {
        self.lexer.get_current_line_start()
    }
    #[inline]
    pub fn get_start_column(&self) -> usize {
        self.lexer.get_start_column()
    }
    #[inline]
    pub fn get_first_non_blank_location(&self) -> usize {
        self.lexer.get_first_non_blank_location()
    }
    #[inline]
    pub fn get_prev_token(&self) -> &Token {
        self.lexer.get_prev_token()
    }
    #[inline]
    pub fn get_prev_token_loc(&self) -> usize {
        self.lexer.get_prev_token_loc()
    }
    #[inline]
    pub fn get_lexer_mut(&mut self) -> &mut Lexer {
        &mut self.lexer
    }
    #[inline]
    pub fn get_token_mut(&mut self) -> &mut Token {
        self.lexer.get_token_mut()
    }
    #[inline]
    pub fn get_prev_token_mut(&mut self) -> &mut Token {
        self.lexer.get_prev_token_mut()
    }
}
