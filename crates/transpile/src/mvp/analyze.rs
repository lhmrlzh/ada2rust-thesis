use parser::mem::NodeId;
use parser::node::AstNode;
use parser::parser::Parser;

use crate::mvp::mem::{SymbolEntry, SymbolId, TypeDescriptor};

use super::context::SemCtx;

/// 语义分析器：遍历 AST，构建 SemCtx。
///
/// 与生成阶段解耦 —— 这里只做符号定义、类型注册，
/// 不产生任何 TokenStream。所有方法无 self，纯静态。
pub struct SemanticAnalyzer;

impl SemanticAnalyzer {
    /// 入口：分析编译单元，填充 SemCtx
    pub fn analyze(parser: &Parser, ctx: &mut SemCtx, node: NodeId) {
        if node.is_error_or_empty() {
            return;
        }
        match parser.get_node(node).unwrap() {
            AstNode::CompilationUnit { unit, .. } => {
                Self::analyze(parser, ctx, *unit);
            }
            AstNode::SubprogramBody {
                specification,
                declarations,
                ..
            } => {
                Self::analyze_params(parser, ctx, *specification);
                Self::analyze_declarations(parser, ctx, declarations);
            }
            _ => {}
        }
    }

    fn analyze_params(parser: &Parser, ctx: &mut SemCtx, node: NodeId) {
        if node.is_error_or_empty() {
            return;
        }
        let fn_params = match parser.get_node(node).unwrap() {
            AstNode::ProcedureSpecification {
                parameter_specifications,
                ..
            }
            | AstNode::FunctionSpecification {
                parameter_specifications,
                ..
            } => parameter_specifications,
            _ => return,
        };
        for &n in fn_params.iter() {
            if let AstNode::ParameterSpecification {
                defining_identifier, ..
            } = parser.get_node(n).unwrap()
            {
                let name = extract_name(parser, *defining_identifier);
                ctx.symbols.define_symbol(
                    &name,
                    SymbolEntry::Param {
                        name: name.clone(),
                        type_id: SymbolId::EMPTY,
                        default_value: SymbolId::EMPTY,
                    },
                );
            }
        }
    }

    fn analyze_declarations(parser: &Parser, ctx: &mut SemCtx, declarations: &[NodeId]) {
        for &d in declarations {
            Self::analyze_declaration(parser, ctx, d);
        }
    }

    fn analyze_declaration(parser: &Parser, ctx: &mut SemCtx, node: NodeId) {
        if node.is_error_or_empty() {
            return;
        }
        match parser.get_node(node).unwrap() {
            AstNode::FullTypeDeclaration { .. }
            | AstNode::IncompleteTypeDeclaration { .. }
            | AstNode::PrivateTypeDeclaration { .. }
            | AstNode::PrivateExtensionDeclaration { .. } => {
                Self::analyze_type_declaration(parser, ctx, node);
            }
            AstNode::SubtypeDeclaration {
                defining_identifier,
                subtype_indication,
            } => {
                Self::analyze_subtype_declaration(parser, ctx, *defining_identifier, *subtype_indication);
            }
            // 前置声明：只注册符号，不生成代码
            AstNode::SubprogramDeclaration { specification, .. } => {
                let proc_name = match parser.get_node(*specification).unwrap() {
                    AstNode::ProcedureSpecification { defining_unit_name, .. }
                    | AstNode::FunctionSpecification { defining_unit_name, .. } => {
                        extract_name(parser, *defining_unit_name)
                    }
                    _ => return,
                };
                ctx.symbols.define_symbol(
                    &proc_name,
                    SymbolEntry::Function {
                        name: proc_name.clone(),
                        params: Vec::new(),
                        return_type: SymbolId::EMPTY,
                    },
                );
            }
            // 嵌套子程序体：注册函数名 + 递归分析
            AstNode::SubprogramBody {
                specification,
                declarations,
                ..
            } => {
                // 注册函数/过程名到符号表
                let func_name = match parser.get_node(*specification).unwrap() {
                    AstNode::ProcedureSpecification { defining_unit_name, .. }
                    | AstNode::FunctionSpecification { defining_unit_name, .. } => {
                        extract_name(parser, *defining_unit_name)
                    }
                    _ => String::new(),
                };
                if !func_name.is_empty() {
                    ctx.symbols.define_symbol(
                        &func_name,
                        SymbolEntry::Function {
                            name: func_name.clone(),
                            params: Vec::new(),
                            return_type: SymbolId::EMPTY,
                        },
                    );
                }
                Self::analyze_params(parser, ctx, *specification);
                Self::analyze_declarations(parser, ctx, declarations);
            }
            _ => {}
        }
    }

    fn analyze_subtype_declaration(
        parser: &Parser,
        ctx: &mut SemCtx,
        defining_identifier: NodeId,
        subtype_indication: NodeId,
    ) {
        let subtype_name = extract_name(parser, defining_identifier);
        if let AstNode::SubtypeIndication {
            subtype_mark,
            constraint,
        } = parser.get_node(subtype_indication).unwrap()
        {
            let base_name = extract_name(parser, *subtype_mark);
            if let Some(parent_desc) = ctx.descriptor_of(&base_name) {
                let sub_desc = Self::subtype_descriptor_from(parent_desc, parser, *constraint);
                ctx.define_type(&subtype_name, sub_desc, NodeId::EMPTY);
            }
        }
    }

    /// 基于父类型 descriptor 和约束构建子类型 descriptor
    fn augment_with_discriminants(parser: &Parser, mut desc: TypeDescriptor, discr_specs: &[NodeId]) -> TypeDescriptor {
        if let TypeDescriptor::Record { discriminants, .. } = &mut desc {
            for &d in discr_specs {
                if let AstNode::DiscriminantSpecification {
                    defining_identifier,
                    discriminant_type,
                    ..
                } = parser.get_node(d).unwrap()
                {
                    let name = extract_name(parser, *defining_identifier);
                    let ty_name = extract_name(parser, *discriminant_type);
                    discriminants.push((name, Box::new(TypeDescriptor::Primitive { rust_type: "i32" })));
                }
            }
        }
        desc
    }

    fn extract_record_parts(
        parser: &Parser,
        component_list: NodeId,
    ) -> (
        Vec<(String, Box<TypeDescriptor>)>,
        Vec<(String, Box<TypeDescriptor>)>,
        bool,
    ) {
        let mut discrs = Vec::new();
        let mut comps = Vec::new();
        let mut has_variant_part = false;
        if let Some(node) = parser.get_node(component_list) {
            for c in node.child_ids() {
                match parser.get_node(c).unwrap() {
                    AstNode::DiscriminantSpecification {
                        defining_identifier, ..
                    } => {
                        let name = extract_name(parser, *defining_identifier);
                        discrs.push((name, Box::new(TypeDescriptor::Primitive { rust_type: "i32" })));
                    }
                    AstNode::ComponentDeclaration {
                        defining_identifier, ..
                    } => {
                        let name = extract_name(parser, *defining_identifier);
                        comps.push((name, Box::new(TypeDescriptor::Primitive { rust_type: "i32" })));
                    }
                    AstNode::VariantPart { .. } => {
                        has_variant_part = true;
                    }
                    _ => {}
                }
            }
        }
        (discrs, comps, has_variant_part)
    }

    fn subtype_descriptor_from(parent: &TypeDescriptor, parser: &Parser, constraint: NodeId) -> TypeDescriptor {
        let (low, high) = extract_range_from_constraint(parser, constraint);
        match parent {
            TypeDescriptor::SignedInteger { base_type, inner, .. } => TypeDescriptor::SignedInteger {
                base_type: base_type.clone(),
                low,
                high,
                inner,
                is_predefined: false,
            },
            TypeDescriptor::FloatingPoint {
                base_type,
                digits,
                inner,
                ..
            } => TypeDescriptor::FloatingPoint {
                base_type: base_type.clone(),
                digits: *digits,
                inner,
                is_predefined: false,
            },
            other => other.clone(),
        }
    }

    fn analyze_type_declaration(parser: &Parser, ctx: &mut SemCtx, node: NodeId) {
        match parser.get_node(node).unwrap() {
            AstNode::FullTypeDeclaration {
                defining_identifier,
                type_definition,
                discriminant_specifications,
                ..
            } => {
                let type_name = extract_name(parser, *defining_identifier);
                let descriptor = Self::build_type_descriptor(parser, *type_definition);
                // 判别式从 FullTypeDeclaration 层级提取
                let descriptor = Self::augment_with_discriminants(parser, descriptor, discriminant_specifications);
                let type_id = ctx.symbols.define_symbol(
                    &type_name,
                    SymbolEntry::Type {
                        name: type_name.clone(),
                        base: *type_definition,
                        descriptor,
                    },
                );

                // 枚举字面量注册为函数符号
                if let AstNode::EnumerationTypeDefinition { literals } = parser.get_node(*type_definition).unwrap() {
                    for &n in literals.iter() {
                        match parser.get_node(n).unwrap() {
                            AstNode::DefiningIdentifier(name) => {
                                ctx.symbols.define_symbol(
                                    name,
                                    SymbolEntry::Function {
                                        name: name.clone(),
                                        params: Vec::new(),
                                        return_type: type_id,
                                    },
                                );
                            }
                            AstNode::DefiningCharacterLiteral(c) => {
                                let name = format!("'{}'", c);
                                ctx.symbols.define_symbol(
                                    &name,
                                    SymbolEntry::Function {
                                        name: name.clone(),
                                        params: Vec::new(),
                                        return_type: type_id,
                                    },
                                );
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// 从类型定义的 AST 节点构建 TypeDescriptor
    fn build_type_descriptor(parser: &Parser, type_definition: NodeId) -> TypeDescriptor {
        match parser.get_node(type_definition).unwrap() {
            AstNode::EnumerationTypeDefinition { literals } => {
                let lit_names: Vec<String> = literals.iter().copied().map(|n| extract_name(parser, n)).collect();
                TypeDescriptor::Enumeration {
                    literals: lit_names,
                    repr: "u8",
                    is_predefined: false,
                }
            }
            AstNode::SignedIntegerTypeDefinition { low_bound, high_bound } => {
                // 简化：从表达式提取数值，或使用默认值
                let low = parse_int_literal(parser, *low_bound);
                let high = parse_int_literal(parser, *high_bound);
                TypeDescriptor::SignedInteger {
                    base_type: String::new(),
                    low,
                    high,
                    inner: "i32",
                    is_predefined: false,
                }
            }
            AstNode::ModularTypeDefinition { expression } => {
                let modulus = parse_int_literal(parser, *expression).unwrap_or(0) as u128;
                let inner = if modulus <= 256 {
                    "u8"
                } else if modulus <= 65536 {
                    "u16"
                } else if modulus <= 4294967296 {
                    "u32"
                } else {
                    "u64"
                };
                TypeDescriptor::Modular {
                    base_type: String::new(),
                    modulus,
                    inner,
                    is_predefined: false,
                }
            }
            AstNode::ConstrainedArrayDefinition {
                discrete_subtype_definitions,
                component_definition,
            } => {
                let dim = discrete_subtype_definitions.len();
                TypeDescriptor::Array {
                    component: Box::new(TypeDescriptor::Primitive { rust_type: "i32" }),
                    index_types: vec![TypeDescriptor::Primitive { rust_type: "i32" }; dim],
                    dim,
                    is_predefined: false,
                }
            }
            AstNode::RecordDefinition { null_present: true, .. } => TypeDescriptor::NullRecord,
            AstNode::RecordDefinition { component_list, .. } => {
                let (discrs, comps, has_variant_part) = Self::extract_record_parts(parser, *component_list);
                TypeDescriptor::Record {
                    discriminants: discrs,
                    components: comps,
                    has_variant_part,
                    is_predefined: false,
                }
            }
            _ => TypeDescriptor::Primitive { rust_type: "todo" },
        }
    }
}

/// 从 constraint 节点提取 range (low, high)
fn extract_range_from_constraint(parser: &Parser, constraint: NodeId) -> (Option<i64>, Option<i64>) {
    match parser.get_node(constraint).unwrap() {
        AstNode::RangeConstraint { range_expression } => match parser.get_node(*range_expression).unwrap() {
            AstNode::Range { low_bound, high_bound } => (
                parse_int_literal(parser, *low_bound),
                parse_int_literal(parser, *high_bound),
            ),
            _ => (None, None),
        },
        _ => (None, None),
    }
}

/// 从字面量节点提取整数值（简化版，后续可扩展）
fn parse_int_literal(parser: &Parser, node: NodeId) -> Option<i64> {
    match parser.get_node(node).unwrap() {
        AstNode::IntegerLiteral(lit) => parse_ada_int(lit),
        AstNode::OpMinus { right_opnd } => {
            if let Some(v) = parse_int_literal(parser, *right_opnd) {
                Some(-v)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn parse_ada_int(lit: &str) -> Option<i64> {
    if lit.contains('#') {
        let hash_pos = lit.find('#')?;
        let base_str = &lit[..hash_pos];
        let num_str = &lit[hash_pos + 1..lit.len() - 1];
        let base = u32::from_str_radix(base_str, 10).ok()?;
        i64::from_str_radix(num_str, base).ok()
    } else {
        lit.replace('_', "").parse().ok()
    }
}

fn extract_name(parser: &Parser, node: NodeId) -> String {
    match parser.get_node(node).unwrap() {
        AstNode::Identifier(name) | AstNode::DefiningIdentifier(name) => name.clone(),
        _ => String::new(),
    }
}
