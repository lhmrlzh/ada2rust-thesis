use std::collections::HashMap;

use parser::mem::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolId(usize);

impl SymbolId {
    pub const EMPTY: Self = SymbolId(usize::MAX);

    pub fn is_empty(&self) -> bool {
        *self == Self::EMPTY
    }
}

/// 描述 Ada 类型在 Rust 侧的表示方式和构造模式。
///
/// 生成阶段根据此描述符选择代码模板：
/// - 原语类型直接映射
/// - 宏生成类型使用 `::from()` 构造 / `.cast()` 转换
#[derive(Debug, Clone)]
pub enum TypeDescriptor {
    /// 直接映射到 Rust 原语类型（如 Character → char）
    Primitive { rust_type: &'static str },
    /// `type T is range L..H` → `define_signed_integer!`
    /// 标准库: Integer, Natural, Positive
    SignedInteger {
        base_type: String,
        low: Option<i64>,
        high: Option<i64>,
        inner: &'static str,
        /// true = 已在 ada_runtime::standard 中定义，不生成宏
        is_predefined: bool,
    },
    /// `type T is mod M` → `define_modular!`
    Modular {
        base_type: String,
        modulus: u128,
        inner: &'static str,
        is_predefined: bool,
    },
    /// `type T is digits D` → `define_floating_point!`
    /// 标准库: Float
    FloatingPoint {
        base_type: String,
        digits: u32,
        inner: &'static str,
        is_predefined: bool,
    },
    /// `type T is (A, B, C)` → `define_enumeration!`
    /// 标准库: Boolean
    Enumeration {
        literals: Vec<String>,
        repr: &'static str,
        is_predefined: bool,
    },
    /// `type T is array (...) of X` → `define_array!`
    /// 标准库: String, WideString
    Array {
        component: Box<TypeDescriptor>,
        index_types: Vec<TypeDescriptor>,
        dim: usize,
        is_predefined: bool,
    },
    /// `type T is record X, Y : Integer; end record;` → `define_record!`
    Record {
        discriminants: Vec<(String, Box<TypeDescriptor>)>,
        components: Vec<(String, Box<TypeDescriptor>)>,
        has_variant_part: bool,
        is_predefined: bool,
    },
    /// type T is null record; → `define_record!` with empty components
    NullRecord,
}

impl TypeDescriptor {
    pub fn is_predefined(&self) -> bool {
        match self {
            Self::Primitive { .. } => true,
            Self::SignedInteger { is_predefined, .. }
            | Self::Modular { is_predefined, .. }
            | Self::FloatingPoint { is_predefined, .. }
            | Self::Enumeration { is_predefined, .. }
            | Self::Array { is_predefined, .. }
            | Self::Record { is_predefined, .. } => *is_predefined,
            Self::NullRecord => false,
        }
    }
}

pub enum SymbolEntry {
    Variable {
        name: String,
        type_id: SymbolId,
        is_const: bool,
    },
    Function {
        name: String,
        params: Vec<SymbolId>,
        return_type: SymbolId,
    },
    Param {
        name: String,
        type_id: SymbolId,
        default_value: SymbolId,
    },
    Type {
        name: String,
        base: NodeId,
        descriptor: TypeDescriptor,
    },
    Expr {
        type_id: SymbolId,
        node_id: NodeId,
    },
}

pub struct SymbolTable {
    scopes: Vec<HashMap<String, SymbolId>>,
    entries: Vec<SymbolEntry>,
}

impl SymbolTable {
    pub fn new() -> Self {
        SymbolTable {
            scopes: vec![HashMap::new()],
            entries: Vec::new(),
        }
    }

    #[inline]
    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    #[inline]
    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    #[inline]
    pub fn get_entry(&self, id: SymbolId) -> Option<&SymbolEntry> {
        self.entries.get(id.0)
    }
    #[inline]
    pub fn get_entry_mut(&mut self, id: SymbolId) -> Option<&mut SymbolEntry> {
        self.entries.get_mut(id.0)
    }
    #[inline]
    pub fn lookup_symbol(&self, name: &str) -> Option<&SymbolEntry> {
        if name.is_empty() {
            return None;
        }

        self.scopes.iter().rev().find_map(|s| {
            if let Some(s) = s.get(name) {
                self.get_entry(*s)
            } else {
                None
            }
        })
    }
    #[inline]
    pub fn lookup_symbol_mut(&mut self, name: &str) -> Option<&mut SymbolEntry> {
        if name.is_empty() {
            return None;
        }

        let id = self
            .scopes
            .iter()
            .rev()
            .find_map(|s| if let Some(s) = s.get(name) { Some(*s) } else { None })?;

        self.get_entry_mut(id)
    }

    /// 在当前作用域顶部插入节点，如果有节点了则修改
    pub fn define_symbol(&mut self, name: &str, entry: SymbolEntry) -> SymbolId {
        if let Some(id) = self.scopes.last().unwrap().get(name).copied() {
            *self.get_entry_mut(id).unwrap() = entry;
            id
        } else {
            let id = SymbolId(self.entries.len());
            self.entries.push(entry);
            self.scopes.last_mut().unwrap().insert(name.to_string(), id);
            id
        }
    }
}
