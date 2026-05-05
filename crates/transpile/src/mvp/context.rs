use parser::mem::NodeId;

use crate::mvp::mem::{SymbolEntry, SymbolTable, TypeDescriptor};

/// 语义上下文：分析阶段的产出，生成阶段的只读输入。
///
/// 所有类型信息通过 `SymbolTable` + `TypeDescriptor` 管理，
/// 不再使用扁平字符串映射。
pub struct SemCtx {
    pub symbols: SymbolTable,
}

impl SemCtx {
    pub fn new() -> Self {
        let mut ctx = Self {
            symbols: SymbolTable::new(),
        };
        ctx.register_standard_types();
        ctx
    }

    /// 查找类型描述符
    pub fn descriptor_of(&self, name: &str) -> Option<&TypeDescriptor> {
        match self.symbols.lookup_symbol(name) {
            Some(SymbolEntry::Type { descriptor, .. }) => Some(descriptor),
            _ => None,
        }
    }

    /// 检查是否为预定义类型（标准库类型，不需要名称映射）
    pub fn is_predefined_type(&self, name: &str) -> bool {
        self.descriptor_of(name).is_some_and(|d| d.is_predefined())
    }

    /// 注册用户定义的类型（分析阶段调用）
    pub fn define_type(&mut self, name: &str, descriptor: TypeDescriptor, base: NodeId) {
        self.symbols.define_symbol(
            name,
            SymbolEntry::Type {
                name: name.into(),
                base,
                descriptor,
            },
        );
    }

    // ── 标准库类型注册 ──────────────────────────

    fn register_standard_types(&mut self) {
        // Character: 直接映射到 Rust char（原语，无包装层）
        self.define_type(
            "Character",
            TypeDescriptor::Primitive { rust_type: "char" },
            NodeId::EMPTY,
        );

        // Boolean: 直接映射到 Rust bool（标准库保留 Ada 语义，运行时可优化）
        self.define_type(
            "Boolean",
            TypeDescriptor::Primitive { rust_type: "bool" },
            NodeId::EMPTY,
        );

        // Integer: define_signed_integer! — ada_runtime::standard::Integer
        self.define_type(
            "Integer",
            TypeDescriptor::SignedInteger {
                base_type: "Integer".into(),
                low: Some(i32::MIN as i64),
                high: Some(i32::MAX as i64),
                inner: "i32",
                is_predefined: true,
            },
            NodeId::EMPTY,
        );
        // Natural: define_subtype! of Integer
        self.define_type(
            "Natural",
            TypeDescriptor::SignedInteger {
                base_type: "Integer".into(),
                low: Some(0),
                high: Some(i32::MAX as i64),
                inner: "i32",
                is_predefined: true,
            },
            NodeId::EMPTY,
        );
        // Positive: define_subtype! of Integer
        self.define_type(
            "Positive",
            TypeDescriptor::SignedInteger {
                base_type: "Integer".into(),
                low: Some(1),
                high: Some(i32::MAX as i64),
                inner: "i32",
                is_predefined: true,
            },
            NodeId::EMPTY,
        );

        // Float: define_floating_point! — ada_runtime::standard::Float
        self.define_type(
            "Float",
            TypeDescriptor::FloatingPoint {
                base_type: "Float".into(),
                digits: 6,
                inner: "f32",
                is_predefined: true,
            },
            NodeId::EMPTY,
        );

        // String: define_array! of Character — ada_runtime::standard::String
        self.define_type(
            "String",
            TypeDescriptor::Array {
                component: Box::new(TypeDescriptor::Primitive { rust_type: "char" }),
                index_types: vec![TypeDescriptor::SignedInteger {
                    base_type: "Integer".into(),
                    low: Some(1),
                    high: None,
                    inner: "i32",
                    is_predefined: true,
                }],
                dim: 1,
                is_predefined: true,
            },
            NodeId::EMPTY,
        );
    }
}
