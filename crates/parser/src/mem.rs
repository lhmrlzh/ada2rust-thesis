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
    #[cfg(feature = "recycle-nodes")]
    free_list: Vec<usize>, // 被删除的index
    #[cfg(not(feature = "recycle-nodes"))]
    removed_count: usize, // 被删除的节点总数（仅统计用）
}

impl NodeStore {
    #[inline]
    pub fn new() -> Self {
        NodeStore {
            entries: Vec::new(),
            #[cfg(feature = "recycle-nodes")]
            free_list: Vec::new(),
            #[cfg(not(feature = "recycle-nodes"))]
            removed_count: 0,
        }
    }

    /// 添加节点，自动分配ID
    #[inline]
    pub fn add(&mut self, node: AstNode) -> NodeId {
        #[cfg(feature = "recycle-nodes")]
        if let Some(index) = self.free_list.pop() {
            // 重用已删除的ID，generation 已在 remove 时递增过
            self.entries[index].node = node;
            self.entries[index].metadata = AstNodeMetadata::default();
            return NodeId {
                index,
                generation: self.entries[index].generation,
            };
        }

        // 新的ID
        let index = self.entries.len();
        self.entries.push(NodeEntry {
            node,
            metadata: AstNodeMetadata::default(),
            generation: 0,
        });
        NodeId {
            index,
            generation: 0,
        }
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

    /// 删除节点，将index加入free_list（回收版）或递增removed_count（不回收版）
    #[inline]
    pub fn remove(&mut self, id: NodeId) -> bool {
        if self.is_valid(id) {
            self.entries[id.index].generation += 1;
            self.entries[id.index].metadata = AstNodeMetadata::default();

            #[cfg(feature = "recycle-nodes")]
            { self.free_list.push(id.index); }
            #[cfg(not(feature = "recycle-nodes"))]
            { self.removed_count += 1; }

            true
        } else {
            false
        }
    }

    /// 强制清空所有节点
    #[inline]
    pub fn clear(&mut self) {
        self.entries.clear();
        #[cfg(feature = "recycle-nodes")]
        { self.free_list.clear(); }
        #[cfg(not(feature = "recycle-nodes"))]
        { self.removed_count = 0; }
    }

    /// 当前已分配的总槽位数（包括空洞）
    #[inline]
    pub fn total_slots(&self) -> usize {
        self.entries.len()
    }

    /// 实际存活的节点数（排除空洞）
    #[inline]
    pub fn live_count(&self) -> usize {
        #[cfg(feature = "recycle-nodes")]
        { self.entries.len() - self.free_list.len() }

        #[cfg(not(feature = "recycle-nodes"))]
        { self.entries.len() - self.removed_count }
    }

    /// 回收列表中的空洞数
    #[inline]
    pub fn hole_count(&self) -> usize {
        #[cfg(feature = "recycle-nodes")]
        { self.free_list.len() }

        #[cfg(not(feature = "recycle-nodes"))]
        { self.removed_count }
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
    #[inline]
    pub fn len(&self) -> usize {
        self.err_msgs.len()
    }
    #[inline]
    pub fn all(&self) -> &Vec<String> {
        &self.err_msgs
    }
}
