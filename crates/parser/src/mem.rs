use crate::node::{AstNode, AstNodeMetadata};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId {
    index: usize,
    generation: u32, // 版本号，防止用旧的NodeId操作
}

impl NodeId {
    // 两个特殊节点标记
    pub const EMPTY: NodeId = NodeId {
        index: usize::MAX,
        generation: u32::MAX,
    };
    pub const ERROR: NodeId = NodeId {
        index: usize::MAX - 1,
        generation: u32::MAX,
    };

    #[inline]
    pub fn is_empty(self) -> bool {
        self == Self::EMPTY
    }

    #[inline]
    pub fn is_error(self) -> bool {
        self == Self::ERROR
    }

    #[inline]
    pub fn is_error_or_empty(self) -> bool {
        self == Self::EMPTY || self == Self::ERROR
    }

    #[inline]
    pub fn is_valid(self) -> bool {
        !self.is_empty() && !self.is_error()
    }

    #[inline]
    pub fn get_index(&self) -> usize {
        self.index
    }

    #[inline]
    pub fn get_generation(&self) -> u32 {
        self.generation
    }
}

impl Default for NodeId {
    #[inline]
    fn default() -> Self {
        NodeId::EMPTY
    }
}
pub struct NodeEntry {
    node: AstNode,
    metadata: AstNodeMetadata,
    generation: u32, // 当前版本
}

pub struct NodeStore {
    entries: Vec<NodeEntry>,
    free_list: Vec<usize>, // 被删除的index
}

impl NodeStore {
    #[inline]
    pub fn new() -> Self {
        NodeStore {
            entries: Vec::new(),
            free_list: Vec::new(),
        }
    }

    /// 添加节点，自动分配ID
    #[inline]
    pub fn add(&mut self, node: AstNode) -> NodeId {
        let (index, generation) = if let Some(index) = self.free_list.pop() {
            // 重用已删除的ID，递增generation
            let generation = self.entries[index].generation.wrapping_add(1);
            self.entries[index].generation = generation;
            (index, generation)
        } else {
            // 新的ID
            let index = self.entries.len();
            self.entries.push(NodeEntry {
                node,
                metadata: AstNodeMetadata::default(),
                generation: 0,
            });
            (index, 0)
        };

        NodeId { index, generation }
    }

    /// 检查ID是否有效（未被重用）
    #[inline]
    pub fn is_valid(&self, id: NodeId) -> bool {
        self.entries
            .get(id.index)
            .map(|e| e.generation == id.generation)
            .unwrap_or(false)
    }

    /// 获取节点，ID无效时返回None
    #[inline]
    pub fn get(&self, id: NodeId) -> Option<&AstNode> {
        if self.is_valid(id) {
            Some(&self.entries[id.index].node)
        } else {
            match id {
                NodeId::EMPTY => Some(&AstNode::Empty),
                NodeId::ERROR => Some(&AstNode::Error),
                _ => None,
            }
        }
    }
    #[inline]
    pub fn get_mut(&mut self, id: NodeId) -> Option<&mut AstNode> {
        if self.is_valid(id) {
            Some(&mut self.entries[id.index].node)
        } else {
            None
        }
    }
    #[inline]
    pub fn get_metadata(&self, id: NodeId) -> Option<&AstNodeMetadata> {
        if self.is_valid(id) {
            Some(&self.entries[id.index].metadata)
        } else {
            None
        }
    }
    #[inline]
    pub fn get_metadata_mut(&mut self, id: NodeId) -> Option<&mut AstNodeMetadata> {
        if self.is_valid(id) {
            Some(&mut self.entries[id.index].metadata)
        } else {
            None
        }
    }

    /// 删除节点，将index加入free_list
    #[inline]
    pub fn remove(&mut self, id: NodeId) -> Option<AstNode> {
        if self.is_valid(id) {
            let node = std::mem::take(&mut self.entries[id.index].node);
            self.entries[id.index].metadata = AstNodeMetadata::default();
            self.free_list.push(id.index);
            Some(node)
        } else {
            None
        }
    }

    /// 强制清空所有节点
    #[inline]
    pub fn clear(&mut self) {
        self.entries.clear();
        self.free_list.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorMsgId(usize);

impl ErrorMsgId {
    pub const EMPTY: ErrorMsgId = ErrorMsgId(usize::MAX);

    #[inline]
    pub fn is_empty(&self) -> bool {
        *self == Self::EMPTY
    }
}

pub struct ErrorMsgStore {
    err_msgs: Vec<String>,
}

impl ErrorMsgStore {
    #[inline]
    pub fn new() -> Self {
        Self { err_msgs: Vec::new() }
    }
    #[inline]
    pub fn add(&mut self, err_msg: String) -> ErrorMsgId {
        let id = ErrorMsgId(self.err_msgs.len());
        self.err_msgs.push(err_msg);
        id
    }
    #[inline]
    pub fn get(&self, index: ErrorMsgId) -> Option<&String> {
        self.err_msgs.get(index.0)
    }
    #[inline]
    pub fn get_mut(&mut self, index: ErrorMsgId) -> Option<&mut String> {
        self.err_msgs.get_mut(index.0)
    }
    #[inline]
    pub fn last(&self) -> Option<&String> {
        self.err_msgs.last()
    }
    #[inline]
    pub fn last_id(&self) -> ErrorMsgId {
        if !self.err_msgs.is_empty() {
            ErrorMsgId(self.err_msgs.len() - 1)
        } else {
            ErrorMsgId::EMPTY
        }
    }
}
