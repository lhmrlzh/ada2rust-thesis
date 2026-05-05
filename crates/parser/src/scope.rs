use crate::mem::NodeId;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default, PartialOrd, Ord)]
#[repr(u8)]
pub enum SSEndType {
    #[default]
    Dummy,
    Case,
    If,
    Loop,
    Record,
    Select,
    Name,
    SuspiciousIs,
    BadIs,
}

/// 单个作用域
#[derive(Debug, Clone)]
pub struct Scope {
    pub(crate) etyp: SSEndType,   // 期待的END类型
    pub(crate) lreq: bool,        // 确定标签是否必须出现在结束行，仅在name和suspicious_is下生效
    pub(crate) ecol: usize,       // 预期结束行的绝对行号
    pub(crate) labl: NodeId,      // 作用域的标签，只对LOOP和带BEGIN的块有效
    pub(crate) decl: Vec<NodeId>, // 指向声明列表，只对END [name] 有效
    pub(crate) node: NodeId,      // 语句节点，仅在IF和CASE下生效
    pub(crate) sloc: usize,       // 起始位置
    pub(crate) s_is: usize,       // 可疑的IS位置
    pub(crate) junk: bool,        // 确认该作用域无效，但仍需识别并抛弃（例如无RECORD的record）
}

impl Default for Scope {
    fn default() -> Self {
        Scope {
            etyp: SSEndType::default(),
            lreq: false,
            ecol: 0,
            labl: NodeId::EMPTY,
            decl: Vec::new(),
            node: NodeId::EMPTY,
            sloc: 0,
            s_is: 0,
            junk: false,
        }
    }
}

#[derive(Debug)]
pub struct ScopeStack {
    scopes: Vec<Scope>,
    size: usize,
}

impl ScopeStack {
    pub fn new() -> Self {
        ScopeStack {
            scopes: Vec::new(),
            size: 0,
        }
    }

    /* 节点获取函数 */
    #[inline]
    pub fn get(&self, index: usize) -> Option<&Scope> {
        if index < self.size {
            self.scopes.get(index)
        } else {
            None
        }
    }
    #[inline]
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Scope> {
        if index < self.size {
            self.scopes.get_mut(index)
        } else {
            None
        }
    }
    #[inline]
    pub fn get_discarded(&self, index: usize) -> Option<&Scope> {
        self.scopes.get(index)
    }
    #[inline]
    pub fn get_mut_discarded(&mut self, index: usize) -> Option<&mut Scope> {
        self.scopes.get_mut(index)
    }
    #[inline]
    pub fn top(&self) -> Option<&Scope> {
        if self.size > 0 {
            self.scopes.get(self.size - 1)
        } else {
            None
        }
    }
    #[inline]
    pub fn top_mut(&mut self) -> Option<&mut Scope> {
        if self.size > 0 {
            self.scopes.get_mut(self.size - 1)
        } else {
            None
        }
    }
    /* 节点增删 */
    #[inline]
    pub fn push(&mut self, scope: Scope) {
        if self.size < self.scopes.len() {
            self.scopes[self.size] = scope;
        } else {
            self.scopes.push(scope);
        }
        self.size += 1;
    }
    #[inline]
    pub fn pop(&mut self) {
        if self.size > 0 {
            self.size -= 1;
        }
    }
    #[inline]
    pub fn len(&self) -> usize {
        self.size
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }
    #[inline]
    pub fn clear(&mut self) {
        self.size = 0;
    }
    /* 迭代器相关 */
    #[inline]
    pub fn iter(&self) -> std::slice::Iter<'_, Scope> {
        self.scopes[0..self.size].iter()
    }
    #[inline]
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, Scope> {
        self.scopes[0..self.size].iter_mut()
    }
}

impl Default for ScopeStack {
    fn default() -> Self {
        Self::new()
    }
}

impl std::ops::Index<usize> for ScopeStack {
    type Output = Scope;

    fn index(&self, index: usize) -> &Self::Output {
        // 检查索引有效性
        if index >= self.size {
            panic!("scope stack index out of bounds: {} >= {}", index, self.size);
        }
        &self.scopes[index]
    }
}

impl std::ops::IndexMut<usize> for ScopeStack {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        // 检查索引有效性
        if index >= self.size {
            panic!("scope stack index out of bounds: {} >= {}", index, self.size);
        }
        &mut self.scopes[index]
    }
}

impl IntoIterator for ScopeStack {
    type Item = Scope;
    type IntoIter = std::iter::Take<std::vec::IntoIter<Scope>>;

    fn into_iter(self) -> Self::IntoIter {
        // 只迭代有效scope，丢弃未使用的缓冲空间
        self.scopes.into_iter().take(self.size)
    }
}

impl<'a> IntoIterator for &'a ScopeStack {
    type Item = &'a Scope;
    type IntoIter = std::slice::Iter<'a, Scope>;

    fn into_iter(self) -> Self::IntoIter {
        // 只迭代有效的scope
        self.scopes[0..self.size].iter()
    }
}

impl<'a> IntoIterator for &'a mut ScopeStack {
    type Item = &'a mut Scope;
    type IntoIter = std::slice::IterMut<'a, Scope>;

    fn into_iter(self) -> Self::IntoIter {
        // 只迭代有效的scope
        self.scopes[0..self.size].iter_mut()
    }
}
